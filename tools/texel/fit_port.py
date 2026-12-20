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
4. the fit of each arm asked for: the link with the seeds, the free
   coordinates, the checks, the integer vector and the reports.

`run.json` records the inputs' and the tuner's hashes, the revision, every
command with its exit status, and each fit's report.

Usage:
    python tools/texel/fit_port.py <fit rows> [<validation rows>] --out DIR
        [--split-field N] [--arm linear|joint|both] [--null-walk] [--null-seed S]
        [--with-endgame] [--tuner-arg=--epochs --tuner-arg=4000 ...]
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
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
        with log.open("w", encoding="utf-8") as stream:
            status = subprocess.run(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT).returncode
        self.steps.append({"step": name, "command": command, "exit": status, "log": str(log)})
        print(f"[{name}] exit {status}")
        return status

    def record(self, extra: dict) -> None:
        (self.out / "run.json").write_text(json.dumps(extra | {"steps": self.steps}, indent=2) + "\n",
                                           encoding="utf-8")


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout.strip()


def main() -> int:
    command = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    command.add_argument("rows", nargs="+", type=Path, help="fit rows, then validation rows unless --split-field")
    command.add_argument("--out", type=Path, required=True)
    command.add_argument("--split-field", type=int)
    command.add_argument("--arm", choices=("linear", "joint", "both"), default="linear")
    command.add_argument("--null-walk", action="store_true")
    command.add_argument("--null-seed", type=int, default=1)
    command.add_argument("--with-endgame", action="store_true")
    command.add_argument("--tuner-arg", action="append", default=[], help="passed to every --fit")
    args = command.parse_args()
    if (args.split_field is None) != (len(args.rows) == 2) or len(args.rows) > 2:
        command.error("give two row files, or one with --split-field")
    args.out.mkdir(parents=True, exist_ok=False)
    run = Run(args.out.resolve())
    rows = [str(path.resolve()) for path in args.rows]
    split = ["--split-field", str(args.split_field)] if args.split_field is not None else []
    endgame = ["--with-endgame"] if args.with_endgame else []
    record = {
        "revision": git("rev-parse", "HEAD"),
        "dirty": bool(git("status", "--porcelain", "--untracked-files=no")),
        "inputs": {path: sha256(Path(path)) for path in rows},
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

    arms = ["linear", "joint"] if args.arm == "both" else [args.arm]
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
        status = run.step(f"fit-{arm}", tuner + ["--fit", *rows, *split, *endgame, "--arm", arm,
                                                  "--out", str(fit_out), *freeze, *args.tuner_arg])
        report = fit_out / "report.txt"
        reports[arm] = report.read_text(encoding="utf-8").splitlines() if report.exists() else []
        record["reports"] = reports
        if status:
            return finish(1)
        record[f"vector_{arm}_sha256"] = sha256(fit_out / "vector.txt")
    return finish(0)


if __name__ == "__main__":
    sys.exit(main())
