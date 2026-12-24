#!/usr/bin/env python3
"""How often engines choose the same move: the community's similarity test, on our own positions.

    python tools/similarity.py positions --source NAME=games.pgn ... --out SET.jsonl
    python tools/similarity.py run ARM ... --out NAME [--engines a,b] [--limit 200]
    python tools/similarity.py report NAME-ARM --engine KEY

`positions` draws one position a game from finished games and freezes them with a
manifest. `run` gives every position to every engine of the panel
(tools/similarity_panel.json) in each arm named, one arm after another, and writes one
line per engine and position under NAME-ARM; the same command resumes it. A timed arm is
played twice, since an engine's agreement with itself is then the most a pair can show. `report` counts the agreement of every pair and applies
the reading rule of analysis/similarity_test_2026-12-22.md, which owns the method. An engine
named in `--beside` is read against the panel and gives the unrelated pairs none of its own:
a build that is there to be compared, such as one that separates an engine's parts.

The arms:

    d1     go depth 1
    t100   go depth 50, 100 ms, stop: the community's own setting, so it is timed
    nodes  go nodes 200000: the same answer on any host

Every search follows a `ucinewgame`, on one thread, in a process pinned to a physical
core of its own; macOS cannot pin one, and the manifest says so. An engine that crashes,
overruns or answers with an illegal move has a fault recorded for that position, and a
position without a move agrees with nothing.

The runner's `suite` command searches a position set too, but it cannot stop a search
after 100 ms, reports no depth or nodes, and ends its run at an engine's first fault.
"""

from __future__ import annotations

import argparse
import collections
import concurrent.futures
import contextlib
import ctypes
import datetime
import io
import json
import math
import os
import pathlib
import queue
import random
import re
import statistics
import subprocess
import sys
import threading
import time
from dataclasses import dataclass

import chess
import chess.pgn
import numpy

import harness
from harness import TOOLS, WINDOWS, Refused, run_tool, sha256

PANEL = TOOLS / "similarity_panel.json"
POSITIONS = TOOLS / "similarity_positions_v1.jsonl"
RESAMPLES = 2000
START_SECONDS = 60
CAN_PIN = WINDOWS or hasattr(os, "sched_setaffinity")
GIVE_UP = 5  # faults in a row after which an engine is not playing the arm at all


@dataclass(frozen=True)
class Arm:
    go: str
    timeout: float  # seconds to `bestmove`, after the `stop` where there is one
    stop_after: float | None = None
    raw_band: float | None = 60.0  # the percentage that is in the band whatever the spread

    @property
    def timed(self) -> bool:
        return self.stop_after is not None


ARMS = {"d1": Arm("go depth 1", 20), "t100": Arm("go depth 50", 10, 0.1), "nodes": Arm("go nodes 200000", 30, None, None)}


# --- the positions -----------------------------------------------------------

FIRST_PLY, LAST_PLY, FEWEST_PIECES = 16, 120, 8


def refusal(board: chess.Board) -> str | None:
    """The first rule a position fails."""
    if board.is_check():
        return "in check"
    if chess.popcount(board.occupied) < FEWEST_PIECES:
        return "seven pieces or fewer"
    if board.legal_moves.count() < 2:
        return "under two legal moves"
    return None


def draw(job: tuple[str, str]) -> tuple[str, int, str]:
    """(the rule failed or "", ply, FEN) of the one position drawn from a game. The
    draw depends on the key alone, so on neither the order nor the worker."""
    text, key = job
    board = chess.pgn.read_game(io.StringIO(text)).end().board()
    plies = board.ply()
    first = plies - len(board.move_stack)
    low, high = max(FIRST_PLY, first), min(LAST_PLY, plies)
    if low > high:
        return "no ply in the range", plies, ""
    ply = random.Random(key).randint(low, high)
    for _ in range(plies - ply):
        board.pop()
    return refusal(board) or "", ply, board.fen()


def split_games(path: pathlib.Path) -> list[str]:
    text = path.read_text(encoding="utf-8", errors="replace")
    return [("[Event " + part) for part in re.split(r"(?m)^\[Event ", text)[1:]]


def choose(drawn, count: int) -> tuple[list[dict], collections.Counter]:
    """The first `count` positions that pass every rule, and what each rule rejected.
    `drawn` gives (source, game number, draw())."""
    kept, rejected, seen = [], collections.Counter(), set()
    for source, game, (failed, ply, fen) in drawn:
        same = " ".join(fen.split()[:4])
        if not failed and same in seen:
            failed = "duplicate"
        if failed:
            rejected[failed] += 1
            continue
        seen.add(same)
        kept.append({"id": len(kept) + 1, "source": source, "game": game, "ply": ply, "fen": fen})
        if len(kept) == count:
            break
    return kept, rejected


def positions(args) -> int:
    if args.out.exists():
        raise Refused(f"{args.out} exists; a frozen set is not drawn twice")
    sources, games = [], []
    for given in args.source:
        name, _, path = given.partition("=")
        texts = split_games(pathlib.Path(path))
        sources.append({"name": name, "path": path, "sha256": sha256(path), "games": len(texts)})
        games += [(name, number, text) for number, text in enumerate(texts, 1)]
    random.Random(args.seed).shuffle(games)
    with concurrent.futures.ProcessPoolExecutor(args.jobs) as pool:
        def drawn():
            for start in range(0, len(games), 1000):
                batch = games[start:start + 1000]
                keys = [(text, f"{args.seed}:{name}:{number}") for name, number, text in batch]
                for (name, number, _), answer in zip(batch, pool.map(draw, keys, chunksize=25)):
                    yield name, number, answer
        kept, rejected = choose(drawn(), args.count)
    if len(kept) < args.fewest:
        raise Refused(f"{len(kept)} positions survive, under {args.fewest}")
    args.out.write_bytes("".join(json.dumps(row) + "\n" for row in kept).encode("ascii"))
    pieces = [sum(c.isalpha() for c in row["fen"].split()[0]) for row in kept]
    manifest = {
        "set": args.out.name, "sha256": sha256(args.out), "positions": len(kept), "seed": args.seed,
        "rule": f"one ply a game, uniform over {FIRST_PLY}..{LAST_PLY} as far as the game went; not in check; "
                f"{FEWEST_PIECES} pieces or more; two legal moves or more; no FEN twice by its first four fields",
        "sources": sources, "games_available": len(games), "games_drawn": len(kept) + sum(rejected.values()),
        "rejected": dict(rejected.most_common()),
        "kept_by_source": dict(collections.Counter(row["source"] for row in kept).most_common()),
        "ply_quartiles": statistics.quantiles([row["ply"] for row in kept], n=4),
        "piece_quartiles": statistics.quantiles(pieces, n=4)}
    write_json(manifest_path(args.out), manifest)
    print(json.dumps(manifest, indent=2))
    return 0


def manifest_path(path: pathlib.Path) -> pathlib.Path:
    return path.with_name(path.name + ".manifest.json")


def write_json(path: pathlib.Path, value) -> None:
    """Whole or not at all: an interrupted write leaves the old file."""
    part = path.with_name(path.name + ".part")
    part.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    os.replace(part, path)


def load_positions(path: pathlib.Path) -> list[dict]:
    stated, digest = harness.load_json(manifest_path(path))["sha256"], sha256(path)
    if stated != digest:
        raise Refused(f"{path.name} is {digest}, not the {stated} of its manifest")
    return read_lines(path)


def read_lines(path: pathlib.Path) -> list[dict]:
    """A JSONL file's rows. A last line cut short by a kill is not a row."""
    if not path.exists():
        return []
    rows = path.read_bytes().split(b"\n")
    return [json.loads(row) for row in rows[:-1]]


# --- one engine --------------------------------------------------------------


class EngineFault(Exception):
    """What an engine did instead of answering; its text is what is recorded."""


def affinity(handle: int = -1, cpus: set[int] | None = None) -> set[int]:
    """Windows: the CPUs a process may run on, after setting them where given. -1 is this process."""
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    process, mask, system = ctypes.c_void_p(handle), ctypes.c_size_t(), ctypes.c_size_t()
    if cpus is not None and not kernel.SetProcessAffinityMask(process, ctypes.c_size_t(sum(1 << cpu for cpu in cpus))):
        raise Refused(f"a process could not be pinned to CPU {sorted(cpus)}: error {ctypes.get_last_error()}")
    if not kernel.GetProcessAffinityMask(process, ctypes.byref(mask), ctypes.byref(system)):
        raise Refused(f"a process's CPUs could not be read: error {ctypes.get_last_error()}")
    return {cpu for cpu in range(64) if mask.value >> cpu & 1}


@contextlib.contextmanager
def driver_on(cpus: list[int]):
    """Keep the driver's own threads off the engines' cores, for one arm: what it starts
    afterwards inherits its CPUs, the runner's reading of the host among it."""
    if not CAN_PIN or not cpus:
        yield
        return
    before = affinity() if WINDOWS else os.sched_getaffinity(0)
    affinity(cpus=set(cpus)) if WINDOWS else os.sched_setaffinity(0, cpus)
    try:
        yield
    finally:
        affinity(cpus=before) if WINDOWS else os.sched_setaffinity(0, before)


class Engine:
    """One UCI process. `command` is its argument list, `options` what it is sent."""

    def __init__(self, command: list[str], options: dict[str, str], cpu: int | None = None,
                 folder: pathlib.Path | None = None, started=lambda pid: None):
        hidden = {"creationflags": subprocess.CREATE_NO_WINDOW} if WINDOWS else {}
        before = None
        if cpu is not None and not WINDOWS:  # a child takes the affinity of the thread that starts it
            before = os.sched_getaffinity(0)
            os.sched_setaffinity(0, {cpu})
        try:
            self.process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                            stderr=subprocess.DEVNULL, cwd=folder, **hidden)
        finally:
            if before is not None:
                os.sched_setaffinity(0, before)
        started(self.process.pid)
        self.lines: queue.SimpleQueue = queue.SimpleQueue()
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()
        try:
            if cpu is not None and WINDOWS:
                affinity(int(self.process._handle), {cpu})
            self.send("uci")
            said = self.until("uciok", START_SECONDS)
            self.name = next((line[8:].strip() for line in said if line.startswith("id name ")), "")
            offered = {match[1] for line in said if (match := re.match(r"option name (.+?) type ", line))}
            if unknown := sorted(set(options) - offered):
                raise EngineFault(f"does not offer the option {', '.join(unknown)}")
            for name, value in options.items():
                self.send(f"setoption name {name} value {value}")
            self.ready()
        except BaseException:
            self.close()
            raise

    def _read(self) -> None:
        for line in self.process.stdout:
            self.lines.put((time.perf_counter(), line.decode("utf-8", errors="replace").strip()))
        self.lines.put((time.perf_counter(), None))

    def send(self, line: str) -> None:
        try:
            self.process.stdin.write(line.encode() + b"\n")
            self.process.stdin.flush()
        except OSError:
            raise EngineFault("crashed") from None

    def next_line(self, timeout: float) -> tuple[float, str]:
        try:
            at, line = self.lines.get(timeout=max(timeout, 0)) if timeout > 0 else self.lines.get_nowait()
        except queue.Empty:
            raise EngineFault("overran") from None
        if line is None:
            raise EngineFault("crashed")
        return at, line

    def until(self, word: str, seconds: float) -> list[str]:
        deadline, said = time.perf_counter() + seconds, []
        while True:
            _, line = self.next_line(deadline - time.perf_counter())
            said.append(line)
            if line.split(" ", 1)[0] == word:
                return said

    def ready(self) -> None:
        self.send("isready")
        self.until("readyok", START_SECONDS)

    def search(self, fen: str, arm: Arm) -> dict:
        """The engine's move for one position, and what its search was."""
        self.send("ucinewgame")
        self.ready()
        self.send(f"position fen {fen}")
        said, answer = [], {}
        began = time.perf_counter()
        self.send(arm.go)
        if arm.timed:
            time.sleep(arm.stop_after)
            while not self.lines.empty() and not (said and said[-1][1].startswith("bestmove")):
                said.append(self.next_line(0))
            if not (said and said[-1][1].startswith("bestmove")):
                self.send("stop")
                answer["stop_ms"] = round(1000 * (time.perf_counter() - began), 2)
        deadline = time.perf_counter() + arm.timeout
        while not (said and said[-1][1].startswith("bestmove")):
            said.append(self.next_line(deadline - time.perf_counter()))
        at, last = said[-1]
        answer["ms"] = round(1000 * (at - began), 2)
        for figure in ("depth", "nodes"):
            found = (re.search(rf" {figure} (\d+)", line) for _, line in reversed(said) if line.startswith("info "))
            answer[figure] = next((int(match[1]) for match in found if match), None)
        return answer | judge(fen, last)

    def close(self) -> None:
        self.process.kill()
        self.process.wait()
        self.reader.join()
        self.process.stdout.close()
        try:
            self.process.stdin.close()
        except OSError:  # what was still unsent has nobody to go to
            pass


def judge(fen: str, line: str) -> dict:
    """The move of a `bestmove` line in standard notation, or the fault it is."""
    word = (line.split() + [""])[1]
    try:
        move = chess.Board(fen).parse_uci(word)
    except ValueError:
        return {"move": None, "fault": f"illegal move {word!r}"}
    return {"move": move.uci()} if move else {"move": None, "fault": f"no move: {word!r}"}


# --- a run -------------------------------------------------------------------


@dataclass
class Session:
    arm: Arm
    positions: list[dict]
    out: pathlib.Path
    stop: threading.Event
    ours: set  # every process this run started

    def play(self, key: str, command: list[str], options: dict[str, str], turn: int, cpu: int | None) -> dict:
        """Every position not yet answered, by one engine. Returns what the manifest says of it."""
        path = answers_path(self.out, key, turn)
        done = read_lines(path)
        with path.open("wb") as stream:  # again without a last line cut short
            stream.writelines(json.dumps(row).encode() + b"\n" for row in done)
        answered, engine, name, in_a_row = {row["id"] for row in done}, None, "", 0
        began = time.perf_counter()
        try:
            with path.open("ab") as stream:
                for position in self.positions:
                    if position["id"] in answered:
                        continue
                    if self.stop.is_set():
                        return {"state": "stopped", "name": name}
                    if engine is None:
                        engine = Engine(command, options, cpu, self.out, self.ours.add)
                        name = engine.name
                    try:
                        answer = engine.search(position["fen"], self.arm)
                    except EngineFault as fault:
                        answer = {"move": None, "fault": str(fault)}
                        engine.close()
                        engine = None
                    stream.write(json.dumps({"id": position["id"], **answer}).encode() + b"\n")
                    stream.flush()
                    in_a_row = 0 if answer["move"] else in_a_row + 1
                    if in_a_row == GIVE_UP:
                        return {"state": f"gave up after {GIVE_UP} faults in a row, the last: {answer['fault']}", "name": name}
            return {"state": "complete", "name": name, "seconds": round(time.perf_counter() - began)}
        except EngineFault as fault:
            return {"state": f"did not start: {fault}", "name": name}
        finally:
            if engine is not None:
                engine.close()


def answers_path(out: pathlib.Path, key: str, turn: int) -> pathlib.Path:
    return out / (f"{key}.jsonl" if turn == 1 else f"{key}.pass{turn}.jsonl")


def engine_cpus(physical: list[int], arm: Arm, jobs: int) -> list[int]:
    """The CPUs the engines run on, one a physical core. The first core, where the
    system's interrupts go, is used only when every core is asked for. A timed arm takes
    at most half the cores, and every other one, so that both halves of the chip share it."""
    most = len(physical) // 2 if arm.timed else len(physical)
    jobs = jobs or min(most, len(physical) - 1) or 1
    if not 1 <= jobs <= most:
        raise Refused(f"{jobs} engines at once; this arm allows {most} on {len(physical)} physical cores")
    spare = physical[1:] if jobs < len(physical) else physical
    return (spare[::2] if 2 * jobs <= len(spare) + 1 else spare)[:jobs]


def load_panel(path: pathlib.Path, wanted: str = "") -> dict[str, dict]:
    engines = harness.load_json(path)["engines"]
    keys = wanted.split(",") if wanted else list(engines)
    if missing := [key for key in keys if key not in engines]:
        raise Refused(f"{path.name} has no engine {', '.join(missing)}")
    return {key: engines[key] for key in keys}


def check_panel(engines: dict[str, dict]) -> None:
    for key, engine in engines.items():
        if not pathlib.Path(engine["path"]).is_file():
            raise Refused(f"{key}: no engine at {engine['path']}")
        if (digest := sha256(engine["path"])) != engine["sha256"]:
            raise Refused(f"{key}: {engine['path']} is {digest}, not the panel's {engine['sha256']}")


def strangers(patterns: list[str], ours: set) -> list[str]:
    return [other for other in harness.busy_processes(patterns) if int(re.search(r"\((\d+)\)$", other)[1]) not in ours]


def watch(patterns: list[str], session: Session, found: list[str], finished: threading.Event) -> None:
    """Stop the run when another harness, engine or build appears."""
    while not finished.wait(10):
        if others := strangers(patterns, session.ours):
            found += others
            session.stop.set()
            return


def run(args) -> int:
    return max(run_arm(args, name) for name in args.arm)


def run_arm(args, arm_name: str) -> int:
    arm, project, runner = ARMS[arm_name], harness.load_project(), harness.pinned_cli()
    passes = args.passes or (2 if arm.timed else 1)
    engines = load_panel(args.panel, args.engines)
    if deaf := [key for key, engine in engines.items() if arm_name in engine.get("ignores", [])]:
        print(f"left out, they ignore this arm's limit: {', '.join(deaf)}")
        engines = {key: engine for key, engine in engines.items() if key not in deaf}
    check_panel(engines)
    chosen = load_positions(args.positions)[:args.limit or None]
    physical = harness.physical_cores(runner) if CAN_PIN else list(range(harness.core_count(runner)))
    cpus = engine_cpus(physical, arm, args.jobs)
    print(f"{now()} arm {arm_name}: {len(engines)} engines, {passes} pass(es), {len(cpus)} at once; waiting for an idle host", flush=True)
    state = harness.assert_idle(runner, project, allow=True) if args.allow_busy else \
        harness.wait_quiet(runner, project, seconds=10, max_busy_percent=15)

    out = (project["results_dir"] / f"{args.out}-{arm_name}").resolve()
    out.mkdir(parents=True, exist_ok=True)
    fixed = {"arm": arm_name, "go": arm.go, "stop_after_ms": arm.stop_after and 1000 * arm.stop_after,
             "positions": args.positions.name, "positions_sha256": sha256(args.positions), "count": len(chosen)}
    manifest = harness.load_json(out / "manifest.json") if (out / "manifest.json").exists() else fixed | {"engines": {}, "sessions": []}
    if other := [key for key in fixed if manifest[key] != fixed[key]]:
        raise Refused(f"{out} holds another run: its {', '.join(other)} differ")
    for key, engine in engines.items():
        entry = manifest["engines"].setdefault(key, {**engine, "passes": {}})
        if any(entry[field] != engine[field] for field in ("sha256", "options")):
            raise Refused(f"{out} holds {key} with another binary or other options")
    record = {"began": now(), "runner": runner.version, "tool_sha256": sha256(__file__), "pinned": CAN_PIN,
              "engine_cpus": cpus if CAN_PIN else None, "engines_at_once": len(cpus),
              "host_busy_percent": round(state.busy_percent, 1), "busy_waived": state.waived, "busy_reasons": state.reasons}
    manifest["sessions"].append(record)
    write_json(out / "manifest.json", manifest)

    session = Session(arm, chosen, out, threading.Event(), {os.getpid()})
    finished, found, free = threading.Event(), [], queue.SimpleQueue()
    for cpu in cpus:
        free.put(cpu if CAN_PIN else None)
    patterns = [] if args.allow_busy else project["busy_processes"]
    threading.Thread(target=watch, args=(patterns, session, found, finished), daemon=True).start()

    def task(key: str, turn: int) -> tuple[str, int, dict]:
        cpu = free.get()
        try:
            engine = engines[key]
            return key, turn, session.play(key, [engine["path"], *engine.get("arguments", [])], engine["options"], turn, cpu)
        finally:
            free.put(cpu)

    with driver_on([cpu for cpu in physical if cpu not in cpus]), concurrent.futures.ThreadPoolExecutor(len(cpus)) as pool:
        tasks = [pool.submit(task, key, turn) for turn in range(1, passes + 1) for key in engines]
        try:
            for done in concurrent.futures.as_completed(tasks):
                key, turn, said = done.result()
                manifest["engines"][key]["passes"][str(turn)] = said
                write_json(out / "manifest.json", manifest)
                print(f"{now()} {key} pass {turn}: {said['state']} ({said.get('seconds', '-')} s)", flush=True)
        except BaseException:
            session.stop.set()
            raise
        finally:
            finished.set()
    record |= {"ended": now(), "stopped_for": found}
    write_json(out / "manifest.json", manifest)
    if found:
        raise Refused(f"stopped, what is complete is kept: {', '.join(found)} appeared")
    return 0 if all(p["state"] == "complete" for e in manifest["engines"].values() for p in e["passes"].values()) else 1


def now() -> str:
    return datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


# --- the report --------------------------------------------------------------


def encode(rows: list[dict], count: int) -> numpy.ndarray:
    """One number a move, by position; -1 where there is none."""
    moves = numpy.full(count, -1, dtype=numpy.int32)
    for row in rows:
        if row["move"]:
            move = chess.Move.from_uci(row["move"])
            moves[row["id"] - 1] = move.from_square | move.to_square << 6 | (move.promotion or 0) << 12
    return moves


def agreement(a: numpy.ndarray, b: numpy.ndarray) -> tuple[int, int]:
    """(positions with the same move, positions both answered)"""
    both = (a >= 0) & (b >= 0)
    return int((both & (a == b)).sum()), int(both.sum())


def percent(a: numpy.ndarray, b: numpy.ndarray) -> float:
    same, both = agreement(a, b)
    return 100 * same / both if both else math.nan


def interval(a: numpy.ndarray, b: numpy.ndarray, seed: int = 1) -> tuple[float, float]:
    """95%, by a bootstrap over positions."""
    both = (a >= 0) & (b >= 0)
    same = (a == b)[both].astype(numpy.float32)
    picks = numpy.random.default_rng(seed)
    shares = [same[picks.integers(0, len(same), len(same))].mean() for _ in range(RESAMPLES)]
    low, high = numpy.percentile(shares, [2.5, 97.5])
    return 100 * float(low), 100 * float(high)


def verdict(share: float, deviations: float, raw_band: float | None) -> str:
    if deviations >= 5 or raw_band is not None and share >= raw_band:
        return "in the derivative band"
    return "inside the unrelated range" if deviations < 3 else "raised, not in the band"


def table(head: list[str], rows: list[list]) -> list[str]:
    return ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)] + ["| " + " | ".join(map(str, row)) + " |" for row in rows] + [""]


def report(args) -> int:
    manifest = harness.load_json(args.directory / "manifest.json")
    arm, count, names, rows, twice, out = ARMS[manifest["arm"]], manifest["count"], {}, {}, {}, []
    left_out = []
    for key, engine in manifest["engines"].items():
        first, second = (read_lines(answers_path(args.directory, key, turn)) for turn in (1, 2))
        if len(first) < count:
            left_out.append(f"{engine['name']} ({len(first)} of {count} positions; {engine['passes'].get('1', {}).get('state', 'not run')})")
            continue
        names[key], rows[key] = engine["name"], first
        if len(second) == count:
            twice[key] = second
    if args.engine not in names:
        raise Refused(f"{args.engine} is not among the engines that finished: {', '.join(names)}")
    moves = {key: encode(value, count) for key, value in rows.items()}
    keys = list(names)
    share = {(a, b): percent(moves[a], moves[b]) for a in keys for b in keys}
    family = {key: manifest["engines"][key]["family"] for key in keys}
    pairs = [(a, b) for i, a in enumerate(keys) for b in keys[i + 1:]]
    beside = set(filter(None, args.beside.split(",")))
    if unknown := sorted(beside - set(keys)):
        raise Refused(f"--beside names {', '.join(unknown)}, not among the engines that finished: {', '.join(names)}")
    unrelated = [share[pair] for pair in pairs if family[pair[0]] != family[pair[1]] and not beside.intersection(pair)]
    mean, spread = statistics.mean(unrelated), statistics.stdev(unrelated)

    def reading(a: str, b: str) -> list:
        low, high = interval(moves[a], moves[b])
        away = (share[a, b] - mean) / spread
        return [f"{share[a, b]:.2f}%", f"[{low:.2f}, {high:.2f}]", f"{away:+.2f}", verdict(share[a, b], away, arm.raw_band)]

    out += [f"# Agreement in arm {manifest['arm']}: `{manifest['go']}`", "",
            f"{len(keys)} engines, {count} positions. Unrelated pairs: {len(unrelated)}, mean {mean:.2f}%, standard deviation "
            f"{spread:.2f}, from {min(unrelated):.2f}% to {max(unrelated):.2f}%; 3 deviations above is {mean + 3 * spread:.2f}%, "
            f"5 is {mean + 5 * spread:.2f}%.", ""]
    if beside:
        out += ["Beside the panel, in no unrelated pair: " + ", ".join(names[key] for key in keys if key in beside) + ".", ""]
    if left_out:
        out += ["Left out: " + "; ".join(left_out) + ".", ""]
    head = ["Agreement", "95%", "Deviations", "Reading"]
    others = sorted((key for key in keys if key != args.engine), key=lambda key: -share[args.engine, key])
    out += [f"## {names[args.engine]}", ""] + table(["Against", *head], [[names[key], *reading(args.engine, key)] for key in others])
    near = sorted((p for p in pairs if args.engine not in p and verdict(share[p], (share[p] - mean) / spread, arm.raw_band)
                   != "inside the unrelated range"), key=lambda p: -share[p])
    out += ["## Every other pair above the unrelated range", ""]
    out += table(["Pair", *head], [[f"{names[a]}, {names[b]}", *reading(a, b)] for a, b in near]) if near else ["None.", ""]
    if args.pair:
        out += ["## Named pairs", ""] + table(["Pair", *head], [[f"{names[a]}, {names[b]}", *reading(a, b)]
                                                               for a, b in (pair.split(",") for pair in args.pair) if a in names and b in names])
    out += ["## Each engine's own figures", ""]
    figures = []
    for key in keys:
        faults = collections.Counter(re.sub(r"[ :].*", "", row["fault"]) for row in rows[key] + twice.get(key, []) if row.get("fault"))
        times = [row["ms"] for row in rows[key] if "ms" in row]
        depths, nodes = ([row[figure] for row in rows[key] if row.get(figure) is not None] for figure in ("depth", "nodes"))
        figures.append([names[key], f"{percent(moves[key], encode(twice[key], count)):.2f}%" if key in twice else "–",
                        *(f"{statistics.median(values):.0f}" if values else "–" for values in (depths, nodes, times)),
                        f"{numpy.percentile(times, 99):.0f}" if times else "–",
                        ", ".join(f"{kind} {number}" for kind, number in faults.items()) or "0"])
    out += table(["Engine", "Second pass agrees", "Depth, median", "Nodes, median", "ms, median", "ms, 99th", "Faults"], figures)
    out += ["## Matrix, %", ""] + table(["", *(str(i) for i in range(1, len(keys) + 1))],
                                        [[f"{i} {names[a]}", *("" if a == b else f"{share[a, b]:.1f}" for b in keys)] for i, a in enumerate(keys, 1)])
    (args.directory / "report.md").write_text("\n".join(out), encoding="utf-8")
    lines = ["\t".join(["engine", *keys])] + ["\t".join([a, *(f"{share[a, b]:.4f}" for b in keys)]) for a in keys]
    (args.directory / "matrix.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print("\n".join(out))
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("positions", help="draw and freeze a position set")
    make.add_argument("--source", action="append", required=True, metavar="NAME=PGN")
    make.add_argument("--out", type=pathlib.Path, default=POSITIONS)
    make.add_argument("--count", type=int, default=8000)
    make.add_argument("--fewest", type=int, default=4000, help="refuse a smaller set")
    make.add_argument("--seed", type=int, default=20261222)
    make.add_argument("--jobs", type=int, default=8)
    play = commands.add_parser("run", help="each arm named, for a panel; the same command resumes")
    play.add_argument("arm", nargs="+", choices=ARMS)
    play.add_argument("--out", required=True, metavar="NAME", help="an arm's directory is NAME-ARM, under the project's results unless absolute")
    play.add_argument("--panel", type=pathlib.Path, default=PANEL)
    play.add_argument("--positions", type=pathlib.Path, default=POSITIONS)
    play.add_argument("--engines", default="", metavar="KEY,KEY", help="default: the whole panel")
    play.add_argument("--passes", type=int, default=0, help="default: 2 for a timed arm, 1 for another")
    play.add_argument("--limit", type=int, default=0, help="only the first positions, for a smoke test")
    play.add_argument("--jobs", type=int, default=0, help="engines at once; default: what the arm and the cores allow")
    play.add_argument("--allow-busy", action="store_true", help="run on a busy host, and say so in the manifest")
    read = commands.add_parser("report", help="matrices and the reading rule for one engine")
    read.add_argument("directory", type=pathlib.Path)
    read.add_argument("--engine", required=True, metavar="KEY")
    read.add_argument("--pair", action="append", default=[], metavar="KEY,KEY", help="a pair to print beside the engine's own")
    read.add_argument("--beside", default="", metavar="KEY,KEY", help="engines read against the panel that give its unrelated pairs none")
    args = parser.parse_args(argv)
    return {"positions": positions, "run": run, "report": report}[args.command](args)


if __name__ == "__main__":
    run_tool(main)
