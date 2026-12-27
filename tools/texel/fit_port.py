#!/usr/bin/env python3
"""One static fit of the classical evaluation, from the rows to the vector.

Builds the tuner, then in order, each step logged under `--out` with its exit
status and any failure stopping the run:

1. the seeds' vector, and `bake_params.py --check` on it: the bake reproduces
   the weight list from the seeds;
2. `--verify` on the fit rows and the validation rows: the trace rebuilds every
   row within its truncations;
3. with `--null-walk`, the null refit, whose walked coordinates the fit then
   freezes;
4. the fit of each arm asked for (or with `--grid` the prior's grid): the
   link with the seeds, the free coordinates, the checks, the integer vector
   and the reports.

A corpus directory (`--corpus`, as extract.py publishes one) gives the fit
rows (`train.csv`) and the validation rows (`validation.csv`), each with its
`.starts` beside it; its `test.csv` is never opened, hashed or passed on.

`run.json` records the inputs' and the tuner's hashes, the revision, every
command with its exit status, and each fit's report.

Usage:
    python tools/texel/fit_port.py (--corpus DIR | <fit rows> [<validation rows>])
        --out DIR [--split-field N] [--arm linear|joint|king|all] [--null-walk]
        [--null-seed S] [--with-endgame] [--grid [--lambdas L,...]]
        [--tuner-arg=--l2 --tuner-arg=1e-7 ...]

`--tuner-arg` passes an option of the fit itself (its optimiser, its prior, the
cell floor) to the tuner's `--fit` and `--grid`, and to no other step.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TUNER_MANIFEST = ROOT / "tools" / "texel-tuner" / "Cargo.toml"
TUNER = ROOT / "tools" / "texel-tuner" / "target" / "release" / "rarog-texel.exe"
BAKE = ROOT / "tools" / "texel" / "bake_params.py"


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest().upper()


class Run:
    def __init__(self, out: Path) -> None:
        self.out = out
        self.steps: list[dict] = []

    def step(self, name: str, command: list[str]) -> int:
        """Runs `command` with its output in `<name>.log`; its exit status."""
        log = self.out / f"{name}.log"
        print(f"[{name}] {' '.join(command)}")
        start = time.monotonic()
        with log.open("w", encoding="utf-8") as stream:
            status = subprocess.run(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT).returncode
        seconds = round(time.monotonic() - start, 1)
        self.steps.append({"step": name, "command": command, "exit": status, "log": str(log),
                           "seconds": seconds})
        print(f"[{name}] exit {status} in {seconds} s")
        return status

    def record(self, extra: dict) -> None:
        (self.out / "run.json").write_text(json.dumps(extra | {"steps": self.steps}, indent=2) + "\n",
                                           encoding="utf-8")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


def main() -> int:
    command = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    command.add_argument("rows", nargs="*", type=Path, help="fit rows, then validation rows unless --split-field")
    command.add_argument("--corpus", type=Path, help="a corpus directory: train.csv fits, validation.csv validates, test.csv is never read")
    command.add_argument("--grid", action="store_true", help="the prior's grid instead of one fit")
    command.add_argument("--lambdas", help="the grid's strengths, comma-separated")
    command.add_argument("--plan", choices=("e84", "neutral"),
                         help="run a registered plan's cells instead of --arm")
    command.add_argument("--out", type=Path, required=True)
    command.add_argument("--split-field", type=int)
    command.add_argument("--arm", choices=("linear", "joint", "king", "all"), default="linear")
    command.add_argument("--null-walk", action="store_true")
    command.add_argument("--null-seed", type=int, default=1)
    command.add_argument("--with-endgame", action="store_true")
    command.add_argument("--tuner-arg", action="append", default=[], help="passed to every --fit and --grid")
    args = command.parse_args()
    if args.corpus is not None:
        if args.rows or args.split_field is not None:
            command.error("--corpus takes no row files and no --split-field")
        args.rows = [args.corpus / "train.csv", args.corpus / "validation.csv"]
        for path in args.rows:
            if not path.is_file():
                command.error(f"the corpus has no {path.name}")
    if (args.split_field is None) != (len(args.rows) == 2) or len(args.rows) > 2:
        command.error("give two row files, or one with --split-field, or --corpus")
    args.out.mkdir(parents=True, exist_ok=False)
    run = Run(args.out.resolve())
    rows = [str(path.resolve()) for path in args.rows]
    split = ["--split-field", str(args.split_field)] if args.split_field is not None else []
    endgame = ["--with-endgame"] if args.with_endgame else []
    record = {
        "revision": git("rev-parse", "HEAD"),
        "dirty": bool(git("status", "--porcelain", "--untracked-files=no")),
        "inputs": {str(path): sha256(path) for row in rows
                   for path in (Path(row), Path(row).with_suffix(".starts")) if path.exists()},
        "corpus": str(args.corpus.resolve()) if args.corpus else None,
        "arm": args.arm,
        "null_walk": args.null_walk,
        "with_endgame": args.with_endgame,
    }

    def finish(status: int) -> int:
        record["status"] = "PASS" if status == 0 else "FAIL"
        run.record(record)
        print(f"{record['status']}: {args.out / 'run.json'}")
        return status

    if run.step("build", ["cargo", "build", "--release", "--manifest-path", str(TUNER_MANIFEST)]):
        return finish(1)
    record["tuner_sha256"] = sha256(TUNER)
    tuner = [str(TUNER)]

    seeds = run.out / "seeds.txt"
    if run.step("seeds", tuner + ["--vector", str(seeds)]):
        return finish(1)
    if run.step("bake-check", [sys.executable, str(BAKE), str(seeds), "--check"]):
        return finish(1)

    verify_rows = [rows[0]] if split else rows
    for index, path in enumerate(verify_rows):
        if run.step(f"verify-{index}", tuner + ["--verify", path]):
            return finish(1)

    if args.plan == "e84":
        return finish(plan_e84(run, record, tuner, rows, split, endgame, args))
    if args.plan == "neutral":
        return finish(plan_neutral(run, record, tuner, rows, [*split, *endgame], args.tuner_arg, seeds))

    arms = ["linear", "joint", "king"] if args.arm == "all" else [args.arm]
    reports = {}
    for arm in arms:
        freeze = []
        if args.null_walk:
            null_out = run.out / f"null-{arm}"
            status = run.step(f"null-{arm}", tuner + ["--fit", *rows, *split, *endgame, "--arm", arm,
                                                       "--null", str(args.null_seed), "--out", str(null_out),
                                                       *args.tuner_arg])
            if status:
                return finish(1)
            freeze = ["--freeze", str(null_out / "walked.txt")]
        fit_out = run.out / arm
        if args.grid:
            lambdas = ["--lambdas", args.lambdas] if args.lambdas else []
            status = run.step(f"grid-{arm}", tuner + ["--grid", *rows, *split, *endgame, "--arm", arm,
                                                       "--out", str(fit_out), *freeze, *lambdas, *args.tuner_arg])
            report = fit_out / "grid.txt"
        else:
            status = run.step(f"fit-{arm}", tuner + ["--fit", *rows, *split, *endgame, "--arm", arm,
                                                      "--out", str(fit_out), *freeze, *args.tuner_arg])
            report = fit_out / "report.txt"
        reports[arm] = report.read_text(encoding="utf-8").splitlines() if report.exists() else []
        record["reports"] = reports
        if status:
            return finish(1)
        if not args.grid:
            record[f"vector_{arm}_sha256"] = sha256(fit_out / "vector.txt")
    return finish(0)


# RAR-E84's cells: the walk, then each cell under its prior. The joint cells
# take the king arm's best prior for king danger, so they run last.
E84_WALK_L2 = "1e-8"
E84_WEAK = "0,1e-10,3e-10,1e-9,3e-9"
E84_KING = "0,1e-9,1e-8,1e-7"


def plan_e84(run: Run, record: dict, tuner: list[str], rows: list[str], split: list[str],
             endgame: list[str], args) -> int:
    """RAR-E84's fit: the null-refit walk on the linear arm at lambda 1e-8,
    frozen in every cell; L7 and L8; Lb, the best of the weak priors; K, the
    king arm's best prior; and J7, J8 and Jb, the joint arm with L7's, L8's or
    Lb's prior on the linear weights and K's on king danger's. Each cell's
    integer vector is `<cell>/vector.txt`."""
    common = [*rows, *split, *endgame, *args.tuner_arg]
    walk = run.out / "walk"
    if run.step("walk", tuner + ["--fit", *common, "--arm", "linear", "--l2", E84_WALK_L2,
                                 "--null", str(args.null_seed), "--out", str(walk)]):
        return 1
    freeze = ["--freeze", str(walk / "walked.txt")]
    record["walked"] = sum(1 for line in (walk / "walked.txt").read_text(encoding="utf-8").splitlines()
                           if line.split("#")[0].strip())
    cells: dict[str, dict] = {}

    def fit(name: str, arm: str, l2: str, l2_king: str | None = None) -> bool:
        out = run.out / name
        king = ["--l2-king", l2_king] if l2_king is not None else []
        status = run.step(name, tuner + ["--fit", *common, "--arm", arm, "--l2", l2, *king,
                                         "--out", str(out), *freeze])
        cells[name] = {"arm": arm, "l2": l2, "l2_king": l2_king, "exit": status,
                       "vector_sha256": sha256(out / "vector.txt") if (out / "vector.txt").exists() else None,
                       "report": (out / "report.txt").read_text(encoding="utf-8").splitlines()
                       if (out / "report.txt").exists() else []}
        record["cells"] = cells
        return status == 0

    def grid(name: str, arm: str, lambdas: str, king: bool) -> str | None:
        """The grid's best lambda, its vector copied to `<name>/vector.txt`."""
        out = run.out / name
        prior = ["--grid-prior", "king"] if king else []
        status = run.step(name, tuner + ["--grid", *common, "--arm", arm, "--lambdas", lambdas, *prior,
                                         "--out", str(out), *freeze])
        best = (out / "best.txt").read_text(encoding="utf-8").strip() if (out / "best.txt").exists() else None
        if best is not None:
            folder = out / f"{'l2-king' if king else 'l2'}-{best}"
            (out / "vector.txt").write_bytes((folder / "vector.txt").read_bytes())
        cells[name] = {"arm": arm, "grid": lambdas, "grid_prior": "king" if king else "linear",
                       "best": best, "exit": status,
                       "vector_sha256": sha256(out / "vector.txt") if best is not None else None,
                       "report": (out / "grid.txt").read_text(encoding="utf-8").splitlines()
                       if (out / "grid.txt").exists() else []}
        record["cells"] = cells
        return best if status == 0 else None

    if not (fit("L7", "linear", "1e-7") and fit("L8", "linear", "1e-8")):
        return 1
    weak = grid("Lb", "linear", E84_WEAK, king=False)
    king = grid("K", "king", E84_KING, king=True)
    if weak is None or king is None:
        return 1
    ok = all([fit("J7", "joint", "1e-7", king), fit("J8", "joint", "1e-8", king),
              fit("Jb", "joint", weak, king)])
    summary = [f"walk at lambda {E84_WALK_L2}: {record['walked']} coordinates frozen in every cell"]
    for name, cell in cells.items():
        gain = next((line for line in cell["report"] if "held-out gain" in line), "")
        prior = cell.get("l2") or f"best of {cell['grid']} on the {cell['grid_prior']} prior: {cell['best']}"
        summary.append(f"{name} ({cell['arm']}, {prior}{', king ' + cell['l2_king'] if cell.get('l2_king') else ''}): "
                       f"{gain.split('; ')[-1] if gain else 'see its grid'}")
    (run.out / "cells.txt").write_text("\n".join(summary) + "\n", encoding="utf-8")
    print("\n".join(summary))
    return 0 if ok else 1


# RAR-E92's fit from the neutral start.
NEUTRAL_ROUNDS = 6
NEUTRAL_GAIN = 1e-5
NEUTRAL_SHARE = "4"
NEUTRAL_L2 = "1e-9"
NEUTRAL_GRID = "1e-10,3e-10,1e-9,3e-9,1e-8"


def plan_neutral(run: Run, record: dict, tuner: list[str], rows: list[str], which: list[str],
                 fitting: list[str], seeds: Path) -> int:
    """The whole arm from the neutral start, under the link the seeds fit. A
    round, on the rows whose start's number the share divides: the Newton step
    from the last round's vector (the first from the neutral start), its prior
    centred on the neutral start, then the one-at-a-time step. A round traces
    the rows again, so that the branches the weights choose are the last
    vector's. Then the prior's grid on every fit row; its best vector is
    `<out>/vector.txt`, read against the seeds by `--blend`. `which` says which
    rows count and goes to every step that reads them; `fitting` goes to the
    fits alone."""
    link = ["--link-from", str(seeds)]
    start = neutral = run.out / "neutral.txt"
    if run.step("neutral", tuner + ["--neutral", str(neutral)]):
        return 1
    whole = ["--arm", "whole", "--prior-centre", str(neutral), "--l2-king", "0"]
    rounds: list[dict] = []
    record["rounds"] = rounds
    for number in range(1, NEUTRAL_ROUNDS + 1):
        fitted, stepped = run.out / f"round{number}-newton", run.out / f"round{number}-step"
        if run.step(f"round{number}-newton", tuner + [
                "--fit", *rows, *which, *fitting, *link, *whole, "--seeds", str(start), "--l2", NEUTRAL_L2,
                "--start-share", NEUTRAL_SHARE, "--out", str(fitted)]):
            return 1
        if run.step(f"round{number}-step", tuner + [
                "--coordinates", *rows, *which, *link, "--weights", str(fitted / "vector.txt"),
                "--start-share", NEUTRAL_SHARE, "--out", str(stepped)]):
            return 1
        start = stepped / "vector.txt"
        said = (stepped / "report.txt").read_text(encoding="utf-8").splitlines()[-1]
        rounds.append({"round": number, "report": said, "loss": float(said.split("->")[1].split(";")[0])})
        print(f"round {number}: {said}", flush=True)
        if number > 1 and rounds[-2]["loss"] - rounds[-1]["loss"] < NEUTRAL_GAIN:
            break
    grid = run.out / "grid"
    if run.step("grid", tuner + ["--grid", *rows, *which, *fitting, *link, *whole, "--seeds", str(start),
                                 "--lambdas", NEUTRAL_GRID, "--out", str(grid)]):
        return 1
    best = (grid / "best.txt").read_text(encoding="utf-8").strip()
    vector = run.out / "vector.txt"
    vector.write_bytes((grid / f"l2-{best}" / "vector.txt").read_bytes())
    record |= {"best_l2": best, "vector_sha256": sha256(vector),
               "grid": (grid / "grid.txt").read_text(encoding="utf-8").splitlines()}
    # The seeds and the vector on the same rows, paired.
    return run.step("beside-the-seeds", tuner + ["--blend", str(seeds), str(vector), "1", *rows, *which,
                                                 "--vector-out", str(run.out / "blend-check.txt")])


if __name__ == "__main__":
    sys.exit(main())
