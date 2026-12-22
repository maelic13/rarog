"""A speed read of two pools of builds, by the runner, with one rule for its verdict.

    python tools/nps.py read --base POOL --cand POOL --out DIR [--no-regression]
    python tools/nps.py extend DIR            when the verdict is EXTEND
    python tools/nps.py loaded --base POOL --cand POOL --out DIR
    python tools/nps.py report DIR            decide a kept read again

`read` searches the project's game positions one engine at a time, each in a
fresh process, two cycles and then six. It decides every speed change. `loaded`
fills the host with engines, as a gate does, and times each by its CPU time; it is
for a change to memory traffic, beside the ordinary read.

    gain            two cycles: ACCEPT at +0.9% or more, NO_CHANGE at +0.1% or less,
                    otherwise EXTEND; six: ACCEPT at +0.5% or more with the lower
                    bound above 0, otherwise NO_CHANGE
    no regression   two cycles: PASS at -0.1% or more, FAIL at -0.9% or less,
                    otherwise EXTEND; six: FAIL at -0.5% or less with the upper
                    bound below 0, otherwise PASS
    loaded          MET at +1.0% or more with the lower bound above 0, or NOT_MET.
                    A memory change stays when the ordinary read accepts it, or when
                    this is MET and the ordinary read is above -0.5% with its upper
                    bound at 0 or more

The interval is Welch's on the builds' medians. REPEAT comes before any of these: a
read whose cycles or builds disagree is not judged. Its repeat, into another
directory, names it with --repeat-of, so that a build that is slow twice is told
from one that was unlucky.

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import json
import pathlib
import statistics
import subprocess
from dataclasses import dataclass, field

from harness import (MACOS, ROOT, Refused, Runner, core_count, inspect_engine, load_json, load_project, physical_cores, pinned_cli,
                     run_tool, sha256, wait_quiet)

DISTURBED = 1.0  # percent off its arm's median, for a cycle or a build
ABSORBED = 2  # disturbed cycles of six that an arm's medians absorb
ORDINARY = ["--state", "cold", "--cold-init-depth", "1", "--nodes", "186000"]
LOADED = ["--state", "session", "--warmup", "0", "--nodes", "150000", "--count-positions", "200"]


# --- the rule ----------------------------------------------------------------


@dataclass
class Read:
    form: str  # gain, no-regression or loaded
    cycles: int
    difference: float
    low: float
    high: float
    disturbed: dict[str, list[int]]
    slow_builds: dict[str, float]  # build to its percentage off its arm's median build
    faults: list[str] = field(default_factory=list)  # what makes it no speed read at all
    notes: list[str] = field(default_factory=list)


def from_result(result: dict, form: str) -> Read:
    """The runner's figures, and which cycles and builds disagree."""
    cycles, estimate = result["cycles"], result["contrasts"][0]["estimate"]
    if "welch" not in estimate:
        raise Refused("the runner gave no interval: an arm needs at least two builds")
    disturbed: dict[str, list[int]] = {}
    for index, arm in enumerate(arm["arm"] for arm in result["arms"]):
        rates = [row["arms"][index]["rate_nps"] for row in result["cycle_table"]]
        if cycles == 2:
            off = [1] if abs(rates[1] / rates[0] - 1) * 100 > DISTURBED else []
        else:
            middle = statistics.median(rates)
            off = [cycle for cycle, rate in enumerate(rates) if abs(rate / middle - 1) * 100 > DISTURBED]
        disturbed[arm] = [cycle + 1 for cycle in off]
    slow = {}
    for arm in result["arms"]:
        middle = statistics.median(build["cycle_median_nps"] for build in arm["builds"])
        for build in arm["builds"]:
            if abs(off := 100 * (build["cycle_median_nps"] / middle - 1)) > DISTURBED:
                slow[f"{arm['arm']}: {build['build']}"] = round(off, 2)
    read = Read(form, cycles, estimate["difference_percent"], estimate["welch"]["low_percent"],
                estimate["welch"]["high_percent"], disturbed, slow)
    if result["divergence"]["tree_check"]:
        read.faults = [f"arm {arm['arm']}: {arm['repeats_differing']} searches differ between its own builds"
                       for arm in result["divergence"]["arms"] if arm["repeats_differing"]]
        if differing := result["contrasts"][0]["positions_differing"]:
            read.notes.append(f"the arms search {differing} positions differently: the read compares node rates, "
                              "not one engine's speed")
    return read


def decide(read: Read) -> tuple[str, str]:
    """The verdict and its reason."""
    if read.faults:
        return "REPEAT", "; ".join(read.faults)
    allowed = 0 if read.cycles == 2 else ABSORBED
    if any(len(cycles) > allowed for cycles in read.disturbed.values()):
        return "REPEAT", f"cycles over {DISTURBED:g}% off: {read.disturbed}"
    if read.slow_builds:
        return "REPEAT", f"builds over {DISTURBED:g}% off their arm's median: {read.slow_builds}"
    change, low, high = read.difference, read.low, read.high
    if read.form == "loaded":
        return ("MET" if change >= 1.0 and low > 0 else "NOT_MET"), "the loaded half of the rule for memory changes"
    if read.form == "gain":
        if read.cycles == 2:
            return ("ACCEPT" if change >= 0.9 else "NO_CHANGE" if change <= 0.1 else "EXTEND"), "two cycles"
        return ("ACCEPT" if change >= 0.5 and low > 0 else "NO_CHANGE"), "six cycles"
    if read.cycles == 2:
        return ("PASS" if change >= -0.1 else "FAIL" if change <= -0.9 else "EXTEND"), "two cycles"
    return ("FAIL" if change <= -0.5 and high < 0 else "PASS"), "six cycles"


def after_repeat(read: Read, earlier: Read) -> str:
    """What a second read says of the first one."""
    if not read.slow_builds:
        if decide(read)[0] == "REPEAT":
            return "void again, so neither read decides; it goes to the maintainer"
        if earlier.slow_builds:
            return "no build is slow this time: the earlier one was chance, and this read decides"
        return "the earlier read was void for its cycles or searches; this read decides"
    if set(read.slow_builds) == set(earlier.slow_builds):
        return f"slow again: {', '.join(read.slow_builds)}. Rebuild it and read again"
    return "another build is slow: this change is not decided by these reads; it goes to the maintainer"


# --- a read on disk ----------------------------------------------------------


def load_pool(directory: pathlib.Path) -> dict:
    """pool.json and its builds, each still the file it was."""
    path = directory / "pool.json"
    if not path.is_file():
        raise Refused(f"no pool.json in {directory}; python tools/nps_pool.py makes one")
    pool = load_json(path)
    for build in pool["builds"]:
        engine = (directory / build["path"]).resolve()
        if not engine.is_file() or sha256(engine) != build["sha256"]:
            raise Refused(f"{engine} is not the build {path} lists")
        build["path"] = str(engine)
    return pool


def runner_args(stated: dict, runner: Runner, project: dict) -> list[str]:
    """The same command for the first cycles and for the ones added later."""
    base, cand = ([build["path"] for build in load_pool(pathlib.Path(stated[arm]))["builds"]] for arm in ("base", "cand"))
    loaded = stated["form"] == "loaded"
    positions = project["loaded_positions" if loaded else "nps_positions"]
    place = ROOT / positions["path"]
    if sha256(place) != positions["sha256"].upper():
        raise Refused(f"{place} is not the position set this project names")
    args = ["nps", base[0], "--against", cand[0], "--positions-file", str(place), "--seed", str(stated["seed"]),
            *(LOADED if loaded else ORDINARY)]
    args += [text for engine in base[1:] for text in ("--a-build", engine)]
    args += [text for engine in cand[1:] for text in ("--b-build", engine)]
    for name, value in project["nps_options"].items():
        args += ["--option", f"{name}={value}"]
    for arm, letter in (("base", "a"), ("cand", "b")):
        args += [text for option in stated[f"{arm}_options"] for text in (f"--{letter}-option", option)]
    if loaded:
        # Two cores stay free, and the arms change places on pairs of the others.
        count = (core_count(runner) - 2) // 2 * 2
        args += ["--loaded", str(count)]
        if not MACOS:
            args += ["--cores", ",".join(map(str, physical_cores(runner)[-count:]))]
    return args


def play(directory: pathlib.Path, cycles: int, project: dict) -> Read:
    stated, runner = load_json(directory / "read.json"), pinned_cli()
    args = runner_args(stated, runner, project)
    # Windows scans a program it has not run before; one short start gets that done.
    for arm in ("base", "cand"):
        for build in load_pool(pathlib.Path(stated[arm]))["builds"]:
            inspect_engine(runner, build["path"])
    print("Waiting for a quiet minute")
    wait_quiet(runner, project)
    status = subprocess.run([str(runner.path), *args, "--cycles", str(cycles), "--dir", str(directory / "run")]).returncode
    if status != 0:
        raise Refused(f"the runner exited {status}; the same command goes on with {directory}")
    return report(directory)


def report(directory: pathlib.Path) -> Read:
    stated = load_json(directory / "read.json")
    read = from_result(load_json(directory / "run" / "result.json"), stated["form"])
    if all(load_json(pathlib.Path(stated[arm]) / "pool.json").get("images") == 1 for arm in ("base", "cand")):
        read.notes.append("each pool is one image: the interval holds the processes' noise, not a build's luck")
    verdict, reason = decide(read)
    lines = [f"{stated['label']} ({stated['form']}, {read.cycles} cycles)",
             f"cand over base: {read.difference:+.2f}% [{read.low:+.2f}, {read.high:+.2f}], Welch 95%",
             f"disturbed cycles: {read.disturbed}", *read.notes, f"{verdict}: {reason}"]
    if stated.get("repeat_of"):
        lines.append(after_repeat(read, from_result(load_json(pathlib.Path(stated["repeat_of"]) / "run" / "result.json"),
                                                    stated["form"])))
    if verdict == "EXTEND":
        lines.append(f"next: python tools/nps.py extend {directory}")
    text = "\n".join(lines)
    (directory / "verdict.txt").write_text(text + "\n", encoding="utf-8", newline="\n")
    print(text)
    return read


def start(args: argparse.Namespace, form: str) -> pathlib.Path:
    """Write what is read, or find it written by the command being repeated."""
    pools = {arm: load_pool(getattr(args, arm).resolve()) for arm in ("base", "cand")}
    same = {build["sha256"] for build in pools["base"]["builds"]} == {build["sha256"] for build in pools["cand"]["builds"]}
    if same and args.base_option == args.cand_option and not args.null:
        raise Refused("one pool with one set of options on both arms is a null read; --null says that is meant")
    for key in ("tier", "pgo", "kind", "compiler"):
        if pools["base"][key] != pools["cand"][key] and not args.across_builds:
            raise Refused(f"the pools differ in their {key}: {pools['base'][key]} and {pools['cand'][key]}; "
                          "--across-builds says that is what is read")
    stated = {"form": form, "label": args.label or args.out.name, "base": str(args.base.resolve()),
              "cand": str(args.cand.resolve()), "base_options": args.base_option, "cand_options": args.cand_option,
              "seed": args.seed, "repeat_of": str(args.repeat_of.resolve()) if args.repeat_of else None}
    if args.repeat_of:
        earlier = load_json(args.repeat_of.resolve() / "read.json")
        if other := [key for key in ("form", "base", "cand", "base_options", "cand_options") if earlier[key] != stated[key]]:
            raise Refused(f"{args.repeat_of} is no earlier try of this read: it differs in {', '.join(other)}")
    out, path = args.out.resolve(), args.out.resolve() / "read.json"
    if path.is_file() and load_json(path) != stated:
        raise Refused(f"{out} holds another read")
    out.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(stated, indent=1) + "\n", encoding="utf-8", newline="\n")
    return out


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("read", "loaded"):
        command = commands.add_parser(name)
        command.add_argument("--base", type=pathlib.Path, required=True, metavar="POOL")
        command.add_argument("--cand", type=pathlib.Path, required=True, metavar="POOL")
        command.add_argument("--out", type=pathlib.Path, required=True, metavar="DIR")
        command.add_argument("--label", default="")
        command.add_argument("--seed", type=int, default=1)
        command.add_argument("--base-option", action="append", default=[], metavar="NAME=VALUE")
        command.add_argument("--cand-option", action="append", default=[], metavar="NAME=VALUE")
        command.add_argument("--repeat-of", type=pathlib.Path, metavar="DIR")
        command.add_argument("--null", action="store_true", help="one pool on both arms, to read the instrument")
        command.add_argument("--across-builds", action="store_true", help="compilers, tiers or profiles are compared")
        if name == "read":
            command.add_argument("--no-regression", action="store_true", help="a change that should cost nothing")
    for name in ("extend", "report"):
        commands.add_parser(name).add_argument("directory", type=pathlib.Path)
    args = parser.parse_args(argv)
    if args.command == "report":
        report(args.directory.resolve())
    elif args.command == "extend":
        directory = args.directory.resolve()
        verdict, _ = decide(from_result(load_json(directory / "run" / "result.json"),
                                        load_json(directory / "read.json")["form"]))
        if verdict != "EXTEND":
            raise Refused(f"{directory} reads {verdict}; only a read that says EXTEND gets more cycles")
        play(directory, 6, load_project())
    else:
        form = "loaded" if args.command == "loaded" else "no-regression" if args.no_regression else "gain"
        play(start(args, form), 6 if form == "loaded" else 2, load_project())
    return 0


if __name__ == "__main__":
    run_tool(main)
