"""Games on the pinned Colosseum CLI, refused when they could not be believed afterwards.

    python tools/colosseum.py sprt A B --max-pairs 12000 --bench-a N --bench-b N --dir RUN
    python tools/colosseum.py match A B --games 2000 ...      an interval; decides nothing
    python tools/colosseum.py calibrate A ...                 the null pair
    python tools/colosseum.py gauntlet FIELD.toml --cycles 200 --dir RUN
    python tools/colosseum.py spsa ENGINE --surface NAME --ceiling 6000 --bench-a N --dir RUN

The runner plays, scores and reports. This tool holds the conditions every
measurement shares, checks what the runner resolved them to, and before a game
is played refuses a busy host, a runner that is not the pinned one, and an
engine whose sidecar does not say what the registration expects. It writes a
manifest beside the run's results: the inputs with their hashes, then the
runner's own report. `--dry-run` does all of that and plays nothing. The same
command resumes an interrupted run at its recorded seed.

A foreign engine has no sidecar: `--foreign-b SHA256` names it by its hash, in a
match only. A gauntlet's field is a TOML file:

    format = "gauntlet"          # the first engine against the others; or "round-robin"
    [[engine]]
    path = "tools/test_engines/x.exe"
    label = "x"
    bench = 1951663              # our build, with its sidecar; a foreign engine
    [[engine]]                   # has sha256 = "..." instead
    path = "D:/chess/engines/y.exe"
    label = "y"
    sha256 = "..."
    rating = 3443                # held fixed; leave it out to have it rated
    threads_option = "Max CPUs"  # default "Threads"; "" for an engine with none
    options = ["Move Overhead=10"]

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import datetime
import json
import os
import pathlib
import random
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass, field

import spsa_surface
from harness import (MACOS, ROOT, TOOLS, Build, Refused, Runner, assert_idle, check_arms, check_build, check_faults,
                     check_pondering, core_count, host_load, inspect_engine, load_json, load_project, pinned_cli,
                     read_sidecar, run_stats, run_tool, sha256)

# Normalized Elo at alpha = beta = 0.05.
BRACKETS = {"default": (0, 3), "removal": (-5, 0), "notworse": (-10, 0), "repair": (-5, 5), "wide": (0, 10)}
VERDICTS = {
    "sprt": {0: "H1 accepted", 1: "H0 accepted", 4: "cap reached, inconclusive"},
    "calibrate": {0: "pass", 1: "fail", 4: "inconclusive"},
}
# The production shape of a tune: its first read, the reads after it, their window.
TUNE_SHAPE = {"first": 2000, "every": 1000, "window": 1000, "games_per_iteration": 30, "concurrency": 15}
PAUSED = 6


@dataclass(frozen=True)
class Limit:
    """One side's time control: a clock, a time a move or a node budget."""

    text: str
    options: dict[str, int]
    resolved: dict

    @staticmethod
    def clock(text: str) -> Limit:
        found = re.fullmatch(r"(?:(\d+)/)?(\d+(?:\.\d+)?)(?:\+(\d+(?:\.\d+)?))?", text)
        if not found:
            raise Refused(f"no time control in {text!r}; write 3+0.03, or 40/10+0.1 for a cyclic one")
        moves, base, increment = found[1], round(1000 * float(found[2])), round(1000 * float(found[3] or 0))
        options = {"base-ms": base, "increment-ms": increment}
        if not moves:
            return Limit(text, options, {"Increment": {"base_ms": base, "inc_ms": increment}})
        return Limit(text, {"moves-per-period": int(moves), **options},
                     {"MovesPerPeriod": {"moves": int(moves), "period_ms": base, "inc_ms": increment}})

    @staticmethod
    def nodes(count: int) -> Limit:
        return Limit(f"{count} nodes a move", {"nodes": count}, {"Nodes": {"nodes": count}})

    @staticmethod
    def movetime(ms: int) -> Limit:
        return Limit(f"{ms} ms a move", {"movetime-ms": ms}, {"PerMove": {"ms": ms}})

    def args(self, prefix: str = "") -> list[str]:
        return [text for name, value in self.options.items() for text in (f"--{prefix}{name}", str(value))]


@dataclass
class Side:
    path: pathlib.Path
    label: str
    options: dict[str, str]
    limit: Limit
    threads: int
    threads_option: str = "Threads"
    build: Build | None = None  # None for a foreign engine
    foreign_sha256: str = ""
    rating: float | None = None

    @property
    def settings(self) -> dict[str, str]:
        threads = {self.threads_option: str(self.threads)} if self.threads_option else {}
        return {**threads, **self.options}


@dataclass
class Plan:
    """One run: its sides, the runner's arguments and what they must resolve to."""

    mode: str
    sides: list[Side]
    args: list[str]
    expected: dict[str, object]
    notes: list[str] = field(default_factory=list)


# --- the sides ---------------------------------------------------------------


def parse_options(items: list[str]) -> dict[str, str]:
    options = {}
    for item in items:
        name, separator, value = item.partition("=")
        if not separator:
            raise Refused(f"an option is NAME=VALUE, not {item!r}")
        options[name.strip()] = value.strip()
    return options


def find_engine(text: str) -> pathlib.Path:
    path = pathlib.Path(text)
    path = path if path.is_absolute() or path.is_file() else ROOT / path
    if not path.is_file():
        raise Refused(f"no engine at {text}")
    return path.resolve()


def identify(side: Side, bench: int | None, foreign: str, args: argparse.Namespace) -> None:
    """Bind a side to its sidecar and the registered fingerprint, or to a hash."""
    if foreign:
        side.foreign_sha256 = sha256(side.path)
        if side.foreign_sha256 != foreign.upper():
            raise Refused(f"{side.label} is {side.foreign_sha256}, not the registered {foreign.upper()}")
        return
    if bench is None:
        raise Refused(f"{side.label} needs its registered bench fingerprint")
    side.build = read_sidecar(side.path)
    check_build(side.build, bench, args.expect_revision, args.allow_dirty)


def check_options(runner: Runner, side: Side) -> str:
    """Every option is one the engine has; the runner would refuse it only after
    the host had been taken. Returns the name the engine gives itself."""
    engine = inspect_engine(runner, side.path)
    known = {name.lower() for name in engine["options"]}
    if missing := [name for name in side.settings if name.lower() not in known]:
        raise Refused(f"{side.label} has no option {', '.join(missing)}")
    if tables := side.options.get("SyzygyPath"):
        if not any(next(pathlib.Path(folder).glob("*.rtbw"), None) for folder in tables.split(os.pathsep)):
            raise Refused(f"no tablebases in {tables}; {side.label} would play without them and not say so")
    return engine["name"]


def two_sides(args: argparse.Namespace) -> list[Side]:
    limits = [side_limit(args.tc, args.nodes, args.movetime)]
    limits.append(side_limit(args.tc_b, args.nodes_b, args.movetime_b, limits[0]))
    if set(limits[0].resolved) != set(limits[1].resolved):
        raise Refused(f"the sides play different kinds of control: {limits[0].text} and {limits[1].text}")
    shared = {"Hash": str(args.hash), **parse_options(args.option)}
    names = [args.name_a, args.name_b]
    if names[0] == names[1]:
        raise Refused(f"both arms are named {names[0]}; the reports could not tell them apart")
    engines, threads = [args.engine_a, args.engine_b], [args.threads, args.threads_b or args.threads]
    own = [parse_options(args.option_a), parse_options(args.option_b)]
    return [Side(find_engine(engines[i]), names[i], {**shared, **own[i]}, limits[i], threads[i]) for i in (0, 1)]


def side_limit(tc: str | None, nodes: int | None, movetime: int | None, default: Limit | None = None) -> Limit:
    given = [limit for limit in (tc and Limit.clock(tc), nodes and Limit.nodes(nodes),
                                 movetime and Limit.movetime(movetime)) if limit]
    if len(given) > 1:
        raise Refused(f"one control a side, not {' and '.join(limit.text for limit in given)}")
    return given[0] if given else default or Limit.clock("3+0.03")


def check_kinds(mode: str, sides: list[Side]) -> list[str]:
    """Which builds of ours a mode plays; the notes the manifest keeps."""
    notes = []
    for side in sides:
        if side.build is None:
            if mode not in ("match", "gauntlet"):
                raise Refused(f"{side.label} is foreign, and nothing describes its build: it plays in a match or a field")
            notes.append(f"{side.label} is foreign: its build and compiler are not compared")
            continue
        kind = side.build.kind
        if kind in ("diag", "profile"):
            raise Refused(f"{side.label} is a {kind} build, which is not measured in games")
        if mode == "spsa" and kind != "tune":
            raise Refused(f"{side.label} is a {side.build.flavor} build; a tune needs a tune build")
        if mode == "gauntlet" and kind != "release":
            raise Refused(f"{side.label} is a {kind} build; a field takes release builds")
        if kind == "release" and not side.build.pgo:
            if mode != "match":
                raise Refused(f"{side.label} was built without a profile; only a match plays such a build")
            notes.append(f"{side.label} was built without a profile")
    return notes


def check_two_arms(mode: str, sides: list[Side]) -> list[str]:
    """What the two arms may be to each other."""
    a, b = sides
    notes = check_kinds(mode, sides)
    same_settings = (a.settings, a.limit) == (b.settings, b.limit)
    if a.build is None or b.build is None:
        if "tune" in {side.build.kind for side in sides if side.build}:
            raise Refused("a tune build plays only against itself, by its options")
        return notes
    check_arms(a.build, b.build)
    if a.build.kind == "tune":
        if a.build.sha256 != b.build.sha256:
            raise Refused("two different tune builds: a tune build plays only against itself, by its options")
        if same_settings:
            raise Refused("one tune build with one set of options on both sides measures nothing")
        return [*notes, "one tune build on both sides, by its options"]
    if a.build.sha256 == b.build.sha256 and same_settings and mode != "calibrate":
        raise Refused("one binary with one set of options on both sides is a null pair: use calibrate")
    return notes


# --- the plans ---------------------------------------------------------------


def shared_args(args: argparse.Namespace, sides: list[Side], runner: Runner) -> tuple[list[str], dict]:
    """The conditions every run has, as arguments and as they must resolve."""
    cores = max(side.threads for side in sides)
    a_game = 2 * cores if args.ponder else cores
    # The runner keeps a core free for itself and the system, the one with CPU 0.
    games = args.concurrency or max(1, (core_count(runner) - 1) // a_game)
    book = pathlib.Path(args.book).resolve()
    if not book.is_file():
        raise Refused(f"no opening book at {book}; python tools/setup_tools.py stages it")
    command = ["--book", book, "--book-order", "random", "--placement", args.placement, "--engine-processes",
               "per-slot", "--concurrency", games, "--seed", args.seed, "--dir", args.dir]
    command += ["--cores-per-engine" if args.ponder else "--cores-per-game", cores]
    if args.placement == "auto":
        command += ["--headroom-cores", 1]
    if args.ponder:
        command.append("--ponder")
    expected = {
        "adjudication": {"draw": None, "max_moves": None, "resign": None},
        "openings/path": str(book), "openings/order": "Random", "openings/wrap": False,
        "engine_processes": "per-slot", "master_seed": args.seed, "ponder": args.ponder,
        "execution/concurrency": games,
        "execution/allocation/" + ("cores_per_engine" if args.ponder else "cores_per_game"): cores,
        "execution/placement_policy/mode": args.placement if args.placement in ("auto", "off") else "explicit",
    }
    if args.placement == "auto":
        expected["execution/placement_policy/headroom_physical_cores"] = 1
        if cores > 1:
            # Threads that share a core run at about two thirds of their speed.
            expected["execution/placement_policy/siblings"] = "one-logical-cpu-per-core"
    return list(map(str, command)), expected


def plan_two_arm(args: argparse.Namespace, runner: Runner) -> Plan:
    if args.mode == "calibrate":
        args.engine_b, args.bench_b, args.name_a, args.name_b = args.engine_a, args.bench_a, "null-a", "null-b"
        args.foreign_a = args.foreign_b = ""
    sides = two_sides(args)
    for side, bench, foreign in zip(sides, (args.bench_a, args.bench_b), (args.foreign_a, args.foreign_b)):
        identify(side, bench, foreign, args)
    notes = check_two_arms(args.mode, sides)
    common, expected = shared_args(args, sides, runner)
    command, expected = [args.mode, str(sides[0].path), str(sides[1].path), *common], dict(expected)
    for side, letter in zip(sides, "ab"):
        command += [f"--{letter}-label", side.label, f"--{letter}-margin-ms", str(args.margin_ms)]
        command += side.limit.args(f"{letter}-")
        command += [text for item in side.settings.items() for text in (f"--{letter}-option", "=".join(item))]
        arm = f"engine_{letter}"
        expected |= {f"{arm}/executable": str(side.path), f"{arm}/label": side.label,
                     f"{arm}_time_control": {"control": side.limit.resolved, "margin_ms": args.margin_ms},
                     f"{arm}/options": side.settings | ({"Ponder": "True"} if args.ponder else {})}
    if args.mode != "match" and not {"Increment", "MovesPerPeriod"} & set(sides[0].limit.resolved):
        raise Refused(f"{args.mode} plays a clock; fixed nodes and a fixed time a move are for a match")
    if args.mode == "sprt":
        low, high = BRACKETS[args.bracket]
        command += ["--model", "normalized", f"--elo0={low}", f"--elo1={high}", "--alpha", "0.05", "--beta", "0.05",
                    "--max-pairs", str(args.max_pairs)]
        expected["design/max_pairs"] = args.max_pairs
        expected["design/parameters"] = {"model": "normalized", "elo0": low, "elo1": high, "alpha": 0.05, "beta": 0.05}
        notes.append(f"SPRT {args.bracket} [{low}, {high}] nElo, alpha 0.05, beta 0.05, cap {args.max_pairs} pairs")
    else:
        if args.games < 2 or args.games % 2:
            raise Refused("a match has a positive even number of games")
        command += ["--games", str(args.games)]
        notes.append(f"{args.games} games")
    if args.mode == "calibrate":
        command += ["--tolerance-nelo", "5"]
    return Plan(args.mode, sides, command, expected, notes)


def plan_gauntlet(args: argparse.Namespace, runner: Runner) -> Plan:
    field_path = pathlib.Path(args.field).resolve()
    with open(field_path, "rb") as stream:
        event = tomllib.load(stream)
    if unknown := set(event) - {"format", "engine"}:
        raise Refused(f"{field_path.name} has {', '.join(sorted(unknown))}; it takes format and [[engine]]")
    known = {"path", "label", "bench", "sha256", "rating", "threads_option", "options"}
    limit, sides = side_limit(args.tc, args.nodes, args.movetime), []
    for entry in event["engine"]:
        if unknown := set(entry) - known:
            raise Refused(f"{entry.get('label')} has {', '.join(sorted(unknown))}; an engine takes {sorted(known)}")
        if ("bench" in entry) == ("sha256" in entry):
            raise Refused(f"{entry.get('label')} needs bench (our build) or sha256 (a foreign engine), one of them")
        side = Side(find_engine(entry["path"]), entry["label"],
                    {"Hash": str(args.hash), **parse_options(entry.get("options", []))}, limit, args.threads,
                    entry.get("threads_option", "Threads"), rating=entry.get("rating"))
        identify(side, entry.get("bench"), entry.get("sha256", ""), args)
        sides.append(side)
    if len({side.label for side in sides}) != len(sides) or len(sides) < 2:
        raise Refused(f"{field_path.name} needs at least two engines with labels of their own")
    form = event.get("format", "gauntlet")
    common, expected = shared_args(args, sides, runner)
    command = ["tournament", "run", "--format", form, "--cycles", str(args.cycles), "--games-per-pair", "2", *common,
               "--margin-ms", str(args.margin_ms), *limit.args()]
    for number, side in enumerate(sides, 1):
        command += ["--engine", str(side.path), "--label", side.label]
        command += ["--rating", str(side.rating if side.rating is not None else 1500)]
        command += [text for name, value in side.settings.items()
                    for text in ("--engine-option", f"{number}:{name}={value}")]
        if side.rating is not None:
            command += ["--fixed", f"{number}:{side.rating}"]
    pairs = len(sides) - 1 if form == "gauntlet" else len(sides) * (len(sides) - 1) // 2
    for number, side in enumerate(sides):
        launch = f"plan/participants/{number}/participant/launch"
        expected |= {f"{launch}/executable": str(side.path), f"{launch}/label": side.label,
                     f"{launch}/options": side.settings | ({"Ponder": "True"} if args.ponder else {})}
    expected |= {"time_control": {"control": limit.resolved, "margin_ms": args.margin_ms},
                 "plan/design/games_per_pair": 2, "openings/scheduled_openings": pairs * args.cycles}
    return Plan("gauntlet", sides, command, expected,
                [*check_kinds("gauntlet", sides),
                 f"{form}, {args.cycles} cycles, {2 * pairs * args.cycles} games; field {field_path} {sha256(field_path)}"])


def plan_tune(args: argparse.Namespace, runner: Runner, project: dict) -> tuple[Plan, list[int]]:
    shape = {name: getattr(args, name) or value for name, value in TUNE_SHAPE.items()}
    if shape != TUNE_SHAPE and not args.other_shape:
        raise Refused(f"a tune has the shape {TUNE_SHAPE}, not {shape}; --other-shape states that another is registered")
    if not shape["window"] <= shape["first"] <= args.ceiling:
        raise Refused("a tune needs window <= first read <= ceiling")
    args.concurrency = shape["concurrency"]
    surface = spsa_surface.load_surface(args.surface, project, args.surfaces)
    options = {**surface.fixed, **parse_options(args.option)}
    clock = surface.clock or (3000, 30)
    side = Side(find_engine(args.engine_a), "tune", options,
                Limit.clock(f"{clock[0] / 1000:g}+{clock[1] / 1000:g}"), int(options.pop("Threads", 1)))
    identify(side, args.bench_a, "", args)
    check_kinds("spsa", [side])
    spsa_surface.check_surface(surface, inspect_engine(runner, side.path)["options"], args.ceiling)

    # Beside the run directory, under one name, because the runner records the path.
    tune_path = args.dir.with_name(args.dir.name + ".tune.toml")
    text = spsa_surface.tune_file(surface, args.ceiling)
    if args.dir.exists() and tune_path.is_file() and tune_path.read_text(encoding="utf-8") != text:
        raise Refused(f"{surface.path} changed since {args.dir} was started; a tune is one run of one surface")
    tune_path.parent.mkdir(parents=True, exist_ok=True)
    tune_path.write_text(text, encoding="utf-8", newline="\n")

    common, expected = shared_args(args, [side], runner)
    command = ["spsa", str(side.path), "--tune", str(tune_path), "--iterations", str(args.ceiling), "--r-end",
               str(spsa_surface.R_END), "--games-per-iteration", str(shape["games_per_iteration"]), "--margin-ms",
               str(args.margin_ms), *side.limit.args(), *common]
    command += [text for item in side.settings.items() for text in ("--option", "=".join(item))]
    if args.overlap is not None:
        command += ["--overlap", str(args.overlap)]
    expected |= {"settings/iterations": args.ceiling, "settings/games_per_iteration": shape["games_per_iteration"],
                 "r_end": spsa_surface.R_END, "final_window_percent": None, "engine/options": side.settings,
                 "engine_time_control": {"control": side.limit.resolved, "margin_ms": args.margin_ms}}
    if args.overlap is not None:
        expected["settings/overlap"] = args.overlap
    reads = [*range(shape["first"], args.ceiling, shape["every"]), args.ceiling]
    notes = [f"surface {surface.path} {sha256(surface.path)}: {len(surface.coordinates)} coordinates",
             f"tune file {tune_path} {sha256(tune_path)}",
             f"ceiling {args.ceiling}, r_end {spsa_surface.R_END}, read at {', '.join(map(str, reads))} "
             f"over {shape['window']} iterations"]
    if moved := [f"{knob.name} {knob.seed} for {knob.default}" for knob in surface.coordinates
                 if knob.seed != knob.default]:
        notes.append(f"seeds the surface sets off the engine's defaults: {', '.join(moved)}")
    if args.quiet_from:
        notes.append(f"no quiet stop before {args.quiet_from}")
    args.first, args.every, args.window = shape["first"], shape["every"], shape["window"]
    return Plan("spsa", [side], command, expected, notes), reads


# --- what the runner made of it ----------------------------------------------


def look_up(document: dict, pointer: str):
    for key in pointer.split("/"):
        if isinstance(document, list) and int(key) < len(document):
            document = document[int(key)]
        elif isinstance(document, dict) and key in document:
            document = document[key]
        else:
            return None
    return document


def plain(value):
    """An option resolves to {"kind", "value"}; compare its value."""
    if isinstance(value, dict) and set(value) == {"kind", "value"}:
        return str(value["value"])
    return {key: plain(item) for key, item in value.items()} if isinstance(value, dict) else value


def policy_violations(resolved: dict, expected: dict[str, object]) -> list[str]:
    found = ((pointer, plain(look_up(resolved, pointer)), wanted) for pointer, wanted in expected.items())
    return [f"{pointer} is {value}, expected {wanted}" for pointer, value, wanted in found if value != wanted]


def dry_run(runner: Runner, plan: Plan, record: pathlib.Path) -> dict:
    status, dry = runner.json([*plan.args, "--dry-run", "--json"])
    record.write_text(json.dumps(dry, indent=1), encoding="utf-8")
    if status != 0:
        raise Refused(f"the runner refused the dry run (exit {status}): {json.dumps(dry)[:600]}")
    where = dry.get("run_directory") or {}
    if where.get("outcome") == "refused":
        fields = ", ".join(item["pointer"] for item in where.get("differences") or [])
        raise Refused(f"the runner would refuse the run directory: {where.get('reason')} {fields}")
    if violations := policy_violations(dry["resolved_configuration"], plan.expected):
        raise Refused(f"the resolved run is not the one asked for ({record}): {'; '.join(violations)}")
    if warnings := dry.get("thread_warnings"):
        raise Refused(f"an engine has more threads than CPUs: {json.dumps(warnings)}")
    return dry


# --- playing -----------------------------------------------------------------


class Manifest:
    def __init__(self, path: pathlib.Path):
        self.path = path

    def add(self, *lines: str) -> None:
        with open(self.path, "a", encoding="utf-8", newline="\n") as stream:
            stream.writelines(line + "\n" for line in lines)


def now() -> str:
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%SZ")


def describe(plan: Plan, args: argparse.Namespace, runner: Runner, state, dry: dict, dry_path: pathlib.Path,
             names: list[str]) -> list[str]:
    git = subprocess.run(["git", "-C", str(ROOT), "describe", "--always", "--dirty", "--abbrev=40", "--exclude=*"],
                         capture_output=True, text=True)
    resolved = dry["resolved_configuration"]
    lines = [f"mode: {plan.mode}", f"run directory: {args.dir} ({dry['run_directory']['outcome']})", *plan.notes]
    for side, name in zip(plan.sides, names):
        lines += [f"engine {side.label}: {side.path}",
                  f"  sha256 {side.build.sha256 if side.build else side.foreign_sha256}; calls itself {name}",
                  f"  {side.build.flavor}; {side.build.git_sha}{' DIRTY' if side.build.git_dirty else ''}; "
                  f"bench {side.build.bench_nodes}; {side.build.compiler}" if side.build else "  foreign: no sidecar",
                  f"  plays {side.limit.text}; {', '.join(map('='.join, side.settings.items()))}"]
    book = args.book
    return [*lines, f"margin: {args.margin_ms} ms; adjudication: none",
            f"our time losses allowed: {args.max_time_loss_percent}% of an engine's games", f"book: {book} {sha256(book)}",
            f"seed: {args.seed}", f"games at once: {resolved['execution']['concurrency']}",
            f"placement: {json.dumps(resolved['execution']['placement_policy'])}",
            *([f"overlap: {resolved['settings'].get('overlap', 0)}",
               f"first arms outside their range: {json.dumps(dry.get('rail_warnings') or 'none')}"]
              if plan.mode == "spsa" else []),
            f"runner: {runner.version} {runner.sha256}", f"this repository: {git.stdout.strip()}",
            f"host: {state.busy_percent:.1f}% busy{' (WAIVED: ' + '; '.join(state.reasons) + ')' if state.waived else ''}",
            f"configuration: {dry['config_sha256']}; dry run: {dry_path}", *(f"note: {note}" for note in args.note),
            f"command: {subprocess.list2cmdline([str(runner.path), *plan.args])}", f"started: {now()}"]


def play(runner: Runner, command: list[str], log: pathlib.Path, manifest: Manifest) -> int:
    """Run the command, showing and keeping what it prints."""
    process = subprocess.Popen([str(runner.path), *command], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                               text=True, encoding="utf-8", errors="replace")
    try:
        with open(log, "a", encoding="utf-8", newline="\n") as stream:
            for line in process.stdout:
                print(line, end="", flush=True)
                stream.write(line)
        return process.wait()
    except KeyboardInterrupt:
        # The runner got the same interrupt and stops at a committed game.
        process.wait()
        manifest.add(f"interrupted: {now()}; the same command resumes the run")
        raise


def finish(runner: Runner, plan: Plan, args: argparse.Namespace, status: int, manifest: Manifest) -> str:
    """The runner's verdict and report, and whether its faults leave it standing."""
    verdict = VERDICTS.get(plan.mode, {0: "completed"}).get(status)
    manifest.add(f"finished: {now()}, exit {status}, {verdict or 'no outcome'}")
    if status == PAUSED:
        raise Refused(f"stopped at a committed game; the same command resumes {args.dir}")
    if verdict is None:
        raise Refused(f"no outcome: the runner exited {status}; see {args.dir}")
    report = run_stats(runner, args.dir)
    results = args.dir / "results.txt"
    if results.is_file():
        manifest.add("", results.read_text(encoding="utf-8").rstrip(), "")
    manifest.add(*(f"{name}: {sha256(args.dir / name)}" for name in ("result.json", "run-record.json", "games.pgn")
                   if (args.dir / name).is_file()))
    manifest.add(host_load(args.dir))
    foreign = {side.label for side in plan.sides if side.build is None}
    accepted = check_faults(report, foreign, games_by_engine(report), args.max_time_loss_percent)
    check_pondering(report, foreign)
    manifest.add(f"verdict: {verdict}; faults within the rule: {'; '.join(accepted) or 'none'}")
    return verdict


def games_by_engine(report: dict) -> dict[str, int]:
    if tournament := report.get("tournament"):
        return {row["name"]: row["games"] for row in tournament["standings"]}
    return {side["engine"]: side["as_white"]["games"] + side["as_black"]["games"] for side in report["by_colour"]}


def tune(runner: Runner, plan: Plan, args: argparse.Namespace, reads: list[int], log: pathlib.Path,
         manifest: Manifest) -> None:
    """One run, a segment to each checkpoint, read there by tools/spsa_read.py."""
    record = args.dir / "spsa-read.jsonl"

    def completed() -> int:
        if not (args.dir / "checkpoint.json").is_file():
            return 0
        return runner.json(["spsa", "history", str(args.dir), "--json"])[1]["report"]["completed_iterations"]

    def read(at: int, *more: str) -> dict:
        command = [sys.executable, str(TOOLS / "spsa_read.py"), str(args.dir), "--at", str(at), "--window",
                   str(args.window), "--first", str(args.first), "--every", str(args.every), "--record", "--json", *more]
        if args.quiet_from:
            command += ["--quiet-from", str(args.quiet_from)]
        done = subprocess.run(command, capture_output=True, text=True, encoding="utf-8")
        if done.returncode != 0:
            raise Refused(f"tools/spsa_read.py could not read iteration {at}: {done.stderr.strip()}")
        return json.loads(done.stdout)

    recorded = [json.loads(line) for line in record.read_text(encoding="utf-8").splitlines() if line.strip()] \
        if record.is_file() else []
    if recorded:
        last = recorded[-1]
        accepted = last["verdict"] == "FAULT" and (args.dir / "faults-accepted.json").is_file()
        stopped = last["verdict"] != "CONTINUE" or (args.dir / f"theta-{last['at']}.txt").is_file()
        if stopped and not accepted:
            raise Refused(f"{args.dir} ended at iteration {last['at']} with {last['verdict']}; a stopped tune is "
                          "never extended")
    for at in reads:
        done = completed()
        if done > at:
            if at not in [row["at"] for row in recorded]:
                raise Refused(f"the run is past iteration {at}, which was never read")
            continue
        if done < at:
            status = play(runner, [*plan.args, "--stop-after-iteration", str(at)], log, manifest)
            if status != (0 if at == args.ceiling else PAUSED) or completed() != at:
                raise Refused(f"the runner exited {status} at iteration {completed()}, not paused at {at}; see {log}")
        result, verdict = (found := read(at)), found["verdict"]
        if verdict == "CONTINUE" and (args.dir / "STOP").exists():
            result, verdict = read(at, "--write-theta"), "STOP_MAINTAINER"
        manifest.add(f"read at {at}: {verdict}; {json.dumps({key: result.get(key) for key in ('max_abs_z', 'familywise_line', 'excess_sd', 'gain', 'forecast')})}")
        print(f"Iteration {at}: {verdict}")
        if verdict == "CONTINUE" and at == args.pause_at:
            print("Paused as asked. The same command without --pause-at plays on; with a file named STOP in "
                  f"{args.dir} it stops here.")
            return
        if verdict == "FAULT":
            raise Refused(f"the run has faults: {json.dumps(result.get('faults'))}. Once they are explained, python "
                          f"tools/spsa_read.py {args.dir} --accept-faults \"<reason>\" and this command again")
        if verdict == "STOP_RAIL":
            raise Refused(f"{result.get('rails')} push against their range: register it again; no theta")
        if verdict != "CONTINUE":
            print(f"The tune stopped. Theta: {args.dir / f'theta-{at}.txt'}. Its gate decides, not its read.")
            return


# --- the command line --------------------------------------------------------


def parse(argv: list[str] | None, project: dict) -> argparse.Namespace:
    shared = argparse.ArgumentParser(add_help=False)
    shared.add_argument("--dir", type=pathlib.Path, required=True, help="the run directory; an interrupted run resumes")
    shared.add_argument("--seed", type=int, default=0, help="default: random, or the one the run directory recorded")
    shared.add_argument("--margin-ms", type=int, default=20)
    shared.add_argument("--concurrency", type=int, default=0, help="games at once; default: what the cores allow")
    shared.add_argument("--placement", default="off" if MACOS else "auto",
                        help="or a list of logical CPUs, as the runner takes it; macOS cannot pin")
    shared.add_argument("--book", type=pathlib.Path, default=project["book"])
    shared.add_argument("--option", action="append", default=[], metavar="NAME=VALUE", help="for every engine")
    shared.add_argument("--expect-revision", default="", help="the commit every build of ours was made at")
    shared.add_argument("--allow-dirty", action="store_true", help="play a build of uncommitted changes")
    shared.add_argument("--allow-busy", action="store_true", help="play on a busy host, and say so in the manifest")
    shared.add_argument("--max-time-loss-percent", type=float, default=0.5, metavar="P",
                        help="of an engine's games, by one of ours; a clock experiment registers 0")
    shared.add_argument("--note", action="append", default=[], help="a line for the manifest")
    shared.add_argument("--dry-run", action="store_true")
    shared.set_defaults(ponder=False)

    control = argparse.ArgumentParser(add_help=False)
    control.add_argument("--tc", help="3+0.03 (the default) in seconds, or 40/10+0.1")
    control.add_argument("--nodes", type=int, help="nodes a move instead of a clock")
    control.add_argument("--movetime", type=int, metavar="MS", help="a fixed time a move instead of a clock")
    control.add_argument("--hash", type=int, default=64, metavar="MB")
    control.add_argument("--threads", type=int, default=1)
    control.add_argument("--ponder", action="store_true", help="each engine then has cores of its own")

    arm_a = argparse.ArgumentParser(add_help=False)
    arm_a.add_argument("engine_a", metavar="ENGINE")
    arm_a.add_argument("--bench-a", type=int, metavar="NODES", help="the registered bench fingerprint")

    arms = argparse.ArgumentParser(add_help=False)
    arms.add_argument("engine_b", metavar="ENGINE_B")
    arms.add_argument("--bench-b", type=int, metavar="NODES")
    arms.add_argument("--name-a", default="new")
    arms.add_argument("--name-b", default="base")
    arms.add_argument("--foreign-a", default="", metavar="SHA256", help="an engine that is not ours, by its hash")
    arms.add_argument("--foreign-b", default="", metavar="SHA256")

    odds = argparse.ArgumentParser(add_help=False)
    for name in ("tc-b", "nodes-b", "movetime-b", "threads-b"):
        odds.add_argument(f"--{name}", type=str if name == "tc-b" else int, help="when arm B's differs")
    for name in ("option-a", "option-b"):
        odds.add_argument(f"--{name}", action="append", default=[], metavar="NAME=VALUE")

    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    modes = parser.add_subparsers(dest="mode", required=True)
    sprt = modes.add_parser("sprt", parents=[arm_a, arms, odds, control, shared], help="a registered gate")
    sprt.add_argument("--bracket", choices=BRACKETS, default="default")
    sprt.add_argument("--max-pairs", type=int, required=True, help="the registered cap")
    match = modes.add_parser("match", parents=[arm_a, arms, odds, control, shared], help="a fixed length, an interval")
    match.add_argument("--games", type=int, default=2000)
    null = modes.add_parser("calibrate", parents=[arm_a, control, shared], help="one binary against itself")
    null.add_argument("--games", type=int, default=30000)
    null.set_defaults(tc_b=None, nodes_b=None, movetime_b=None, threads_b=None, option_a=[], option_b=[])
    gauntlet = modes.add_parser("gauntlet", parents=[control, shared], help="a field of engines, rated")
    gauntlet.add_argument("field", metavar="FIELD.toml")
    gauntlet.add_argument("--cycles", type=int, required=True, help="game pairs between each two engines")
    spsa = modes.add_parser("spsa", parents=[arm_a, shared], help="one tune, read at checkpoints")
    spsa.add_argument("--surface", required=True, help="as in config_<surface>.json")
    spsa.add_argument("--surfaces", type=pathlib.Path, help="another directory of surfaces")
    spsa.add_argument("--ceiling", type=int, required=True, help="the registered most iterations")
    spsa.add_argument("--quiet-from", type=int, default=0, help="no quiet stop before this iteration")
    spsa.add_argument("--pause-at", type=int, help="a read after which to wait for the maintainer")
    spsa.add_argument("--overlap", type=int, help="default: the runner's for the shape")
    spsa.add_argument("--other-shape", action="store_true", help="the registration states another than the usual one")
    for name in TUNE_SHAPE:
        if name != "concurrency":
            spsa.add_argument(f"--{name.replace('_', '-')}", type=int, default=0)

    args = parser.parse_args(argv)
    args.dir = args.dir.resolve()
    recorded = args.dir / "resolved-config.json"
    if recorded.is_file():
        seed = load_json(recorded)["master_seed"]
        if args.seed not in (0, seed):
            raise Refused(f"{args.dir} was started at seed {seed}, not {args.seed}")
        args.seed = seed
    args.seed = args.seed or random.SystemRandom().randrange(1, 2**31)
    return args


def main(argv: list[str] | None = None) -> int:
    project = load_project()
    args = parse(argv, project)
    runner = pinned_cli()
    state = assert_idle(runner, project, allow=args.allow_busy or args.dry_run)
    reads: list[int] = []
    if args.mode == "spsa":
        plan, reads = plan_tune(args, runner, project)
    else:
        plan = (plan_gauntlet if args.mode == "gauntlet" else plan_two_arm)(args, runner)
    names = [check_options(runner, side) for side in plan.sides]

    results = project["results_dir"]
    results.mkdir(parents=True, exist_ok=True)
    stem = f"colosseum_{plan.mode}_{args.dir.name}_{datetime.datetime.now():%Y%m%d_%H%M%S}"
    dry_path = results / f"{stem}.dry-run.json"
    dry = dry_run(runner, plan, dry_path)
    manifest, log = Manifest(results / f"{stem}.manifest.txt"), results / f"{stem}.log"
    manifest.add(*describe(plan, args, runner, state, dry, dry_path, names))
    print(f"Manifest: {manifest.path}")
    if args.dry_run:
        manifest.add("dry run only: no game was played")
        print("Every check passed; nothing was played.")
        return 0
    if plan.mode == "spsa":
        tune(runner, plan, args, reads, log, manifest)
        return 0
    verdict = finish(runner, plan, args, play(runner, plan.args, log, manifest), manifest)
    print(f"{plan.mode}: {verdict}. Run: {args.dir}")
    return 0


if __name__ == "__main__":
    run_tool(main)
