#!/usr/bin/env python3
"""Stockfish's tablebase prober as a second answer key for Rarog's.

A test of `tests/syzygy_golden.rs` writes sampled positions with Rarog's answers
(`cargo test --test syzygy_golden written_for -- --ignored`, with the tables'
folders in RAROG_SYZYGY_PATH and the folder to write in RAROG_SYZYGY_DUMP). This builds `driver.cpp` against one
Stockfish revision and has it read the same files: its WDL result and its
distance to zeroing of every position must be Rarog's. `rate` times the same
prober on the positions the probe bench wrote.

The revision comes from a clone, `local/donors/stockfish` unless `--clone` names
another, is unpacked and built under
`local/tools/syzygy_oracle/`, and is never tracked. The build has no profile
and no network: the evaluation is linked but never called.

Usage:
  python tools/syzygy_oracle/oracle.py build [--cxx g++] [--clone <folder>]
  python tools/syzygy_oracle/oracle.py check <SyzygyPath> <folder of files> [--selected]
  python tools/syzygy_oracle/oracle.py rate <SyzygyPath> <file>

`--selected` is for a choice of tables beside a complete set of the smaller
ones (RAROG_SYZYGY_MEN): what a pawn promotes to may be missing there.

Exit status is 0 when every answer agrees, 1 on a difference, 2 when something
could not be run.
"""

import argparse
import concurrent.futures
import hashlib
import io
import os
import pathlib
import platform
import shutil
import subprocess
import sys
import tarfile

ROOT = pathlib.Path(__file__).resolve().parents[2]
DRIVER = pathlib.Path(__file__).with_name("driver.cpp")
REVISION = "feb944e2"
CLONE = ROOT / "local" / "donors" / "stockfish"
WORK = ROOT / "local" / "tools" / "syzygy_oracle" / REVISION
PROGRAM = WORK / ("driver.exe" if os.name == "nt" else "driver")
STAMP = WORK / "build.txt"

X64 = ("-DUSE_POPCNT -DUSE_PEXT -DUSE_AVX2 -DUSE_SSE41 -DUSE_SSSE3 -DUSE_SSE2 "
       "-mavx2 -mbmi -mbmi2 -mpopcnt -msse4.1 -mssse3").split()
ARM64 = ["-DUSE_POPCNT", "-DUSE_NEON=8"]


def machine_flags():
    if platform.machine().lower() in ("arm64", "aarch64"):
        return ARM64
    return X64


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def build(cxx, clone):
    """Unpack the revision, compile every source but its `main` with the
    driver, and record what was built."""
    compiler = shutil.which(cxx)
    if compiler is None:
        sys.exit(f"no compiler {cxx}: name one with --cxx")
    archive = subprocess.run(
        ["git", "-C", str(clone), "-c", "core.autocrlf=false", "archive", REVISION, "src"],
        check=True, capture_output=True).stdout
    source, objects = WORK / "src", WORK / "obj"
    for folder in (source, objects):
        shutil.rmtree(folder, ignore_errors=True)
    objects.mkdir(parents=True)
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(WORK, filter="data")
    files = [path for folder in ("", "syzygy", "nnue", "nnue/features")
             for path in sorted((source / folder).glob("*.cpp")) if path.name != "main.cpp"]
    flags = ["-std=c++17", "-O3", "-DNDEBUG", "-DIS_64BIT", "-DNNUE_EMBEDDING_OFF", "-pthread",
             "-flto", *machine_flags()]

    def compile_one(path):
        target = objects / (path.relative_to(source).as_posix().replace("/", "-") + ".o") \
            if path.is_relative_to(source) else objects / "driver.o"
        subprocess.run([compiler, *flags, "-I", str(source), "-c", str(path), "-o", str(target)],
                       check=True)
        return str(target)

    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        linked = list(pool.map(compile_one, [*files, DRIVER]))
    static = ["-static"] if os.name == "nt" else []
    subprocess.run([compiler, *flags, *static, *linked, "-o", str(PROGRAM)], check=True)
    version = subprocess.run([compiler, "--version"], check=True, capture_output=True, text=True)
    STAMP.write_text(f"driver.cpp {digest(DRIVER)}\nStockfish {REVISION}\n"
                     f"{version.stdout.splitlines()[0]}\n{' '.join(flags)}\n", encoding="utf-8")
    print(STAMP.read_text(encoding="utf-8"), end="")


def require_build():
    if not PROGRAM.is_file() or not STAMP.is_file():
        sys.exit("no driver yet: run `oracle.py build` first")
    if STAMP.read_text(encoding="utf-8").splitlines()[0] != f"driver.cpp {digest(DRIVER)}":
        sys.exit("driver.cpp has changed since the build: run `oracle.py build`")


def check(tables, folder, selected):
    """Every file through the driver, the largest first on whichever process is
    free. Returns the exit status: only a `selected` set may lack tables, so that
    Stockfish has no distance for a position."""
    files = sorted(folder.glob("*.txt"), key=lambda path: -path.stat().st_size)
    if not files:
        sys.exit(f"no position files in {folder}")

    def run(path):
        return path, subprocess.run([str(PROGRAM), "check", tables, str(path)],
                                    capture_output=True, text=True)

    totals, broken = [0, 0, 0, 0], 0
    with concurrent.futures.ThreadPoolExecutor(max(1, (os.cpu_count() or 2) - 2)) as pool:
        for path, done in pool.map(run, files):
            lines = done.stdout.splitlines()
            for line in lines:
                if line.startswith("DIFFERENCE"):
                    print(line)
            summary = lines[-1] if lines else ""
            if done.returncode not in (0, 1) or not summary.startswith("positions "):
                broken += 1
                print(f"{path.name}: exit {done.returncode}: {done.stderr.strip()}")
                continue
            counts = [int(part.split()[-1]) for part in summary.split(", ")]
            totals = [a + b for a, b in zip(totals, counts)]
    print(f"{len(files)} files, {totals[0]} positions, {totals[1]} with en passant, "
          f"{totals[2]} differences, {totals[3]} without a distance, {broken} files not read")
    return 2 if broken else 1 if totals[2] or (totals[3] and not selected) else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    command = commands.add_parser("build")
    command.add_argument("--cxx", default="g++")
    command.add_argument("--clone", type=pathlib.Path, default=CLONE)
    for name in ("check", "rate"):
        command = commands.add_parser(name)
        command.add_argument("tables")
        command.add_argument("positions", type=pathlib.Path)
        if name == "check":
            command.add_argument("--selected", action="store_true")
    args = parser.parse_args()
    if args.command == "build":
        build(args.cxx, args.clone)
        return 0
    require_build()
    if args.command == "check":
        return check(args.tables, args.positions, args.selected)
    return subprocess.run([str(PROGRAM), "rate", args.tables, str(args.positions)]).returncode


if __name__ == "__main__":
    sys.exit(main())
