"""Build a Rarog test engine and write the sidecar that binds it to its source.

    python tools/build_test.py SUFFIX                     a gate build: PGO, the pext tier
    python tools/build_test.py SUFFIX --tune              the parameters as UCI options, no profile
    python tools/build_test.py SUFFIX --features diag     an arm behind a Cargo feature
    python tools/build_test.py SUFFIX --source TREE       another worktree, with this script

With RAROG_EVALFILE naming a network file, the build carries that network, and its
name and sidecar say which.

`cargo xtask build` builds, names the file and says where it is. The engine is
copied to tools/test_engines (or --out) as rarog-<suffix>-<kind of build>, run once
through `bench 13`, and described in <name>.json (tools/harness.py, `Build`). A
build from uncommitted changes is marked so, and the measuring tools refuse it.

A tune build has no profile, so it plays only against itself. --native is for this
CPU alone and read slower than the pext tier (RAR-P51).
"""

from __future__ import annotations

import argparse
import datetime
import json
import os
import pathlib
import re
import shutil
import subprocess

from harness import (ROOT, WINDOWS, Refused, check_embedded, load_project, network_to_embed, run_tool, sha256,
                     sidecar_path, this_platform)

ARM64 = this_platform().endswith("arm64")  # which has one tier, so xtask takes no name for it


def output(*command: str, cwd: pathlib.Path) -> str:
    return subprocess.run(command, cwd=cwd, capture_output=True, text=True, check=True).stdout.strip()


def xtask_build(arguments: list[str], source: pathlib.Path) -> pathlib.Path:
    """Build, showing cargo's output; the file is the one xtask names, never a guess."""
    process = subprocess.Popen(["cargo", "xtask", "build", *arguments], cwd=source, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
    built = None
    for line in process.stdout:
        print(line, end="", flush=True)
        built = line[6:].strip() if line.startswith("Built ") else built
    if process.wait() or not built:
        raise Refused(f"cargo xtask build {' '.join(arguments)} failed (exit {process.returncode})")
    return source / built


def bench(engine: pathlib.Path) -> int:
    """The fingerprint. Standard input is closed after the command, not `quit`, which would cut the bench short."""
    done = subprocess.run([str(engine)], input="bench 13\n", capture_output=True, text=True)
    found = re.findall(r"Nodes searched\s*:\s*([\d,]+)", done.stdout + done.stderr)
    if done.returncode or not found:
        raise Refused(f"{engine.name} did not finish its bench (exit {done.returncode})")
    return int(found[-1].replace(",", ""))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("suffix")
    parser.add_argument("--tune", action="store_true")
    parser.add_argument("--no-pgo", action="store_true")
    parser.add_argument("--native", action="store_true")
    parser.add_argument("--tier", default="arm64" if ARM64 else "pext",
                        help="as xtask names them, or universal, the released file")
    parser.add_argument("--features", default="", help="comma-separated, beside those --tune implies")
    parser.add_argument("--source", type=pathlib.Path, default=ROOT)
    parser.add_argument("--out", type=pathlib.Path, default=load_project()["test_engines_dir"])
    args = parser.parse_args()
    features = [name for name in args.features.split(",") if name]
    if {"tune", "texel"} & set(features):
        raise Refused("--tune is the tune build, and `texel` bypasses the evaluation's caches")
    if args.tune and args.native:
        raise Refused("a tune build is of a tier, not of this CPU")
    network = network_to_embed()
    source = args.source.resolve()
    pgo = not (args.tune or args.no_pgo)
    kind = "tune" if args.tune else "diag" if "diag" in features else "release"
    arguments = ["--native"] if args.native else ["--universal"] if args.tier == "universal" else \
        [] if ARM64 else ["--tier", args.tier]
    arguments += [] if pgo else ["--nopgo"]
    if every := (["tune"] if args.tune else []) + features:
        arguments += ["--features", ",".join(every)]
    if not pgo:
        # Cargo would hand back the last plain build; a pool wants a real one.
        os.utime(source / "src" / "lib.rs")
    built = xtask_build(arguments, source)
    if network:
        check_embedded(built, network)

    tier = "native" if args.native else args.tier
    name = "tune" if args.tune else f"{tier}-{'pgo' if pgo else 'nopgo'}"
    name += f"-net-{network['name']}" if network else ""
    args.out.mkdir(parents=True, exist_ok=True)
    engine = args.out / f"rarog-{args.suffix}-{name}{'.exe' if WINDOWS else ''}"
    # Written anew: an engine linked from elsewhere keeps its bytes there.
    engine.unlink(missing_ok=True)
    shutil.copy2(built, engine)
    os.chmod(engine, 0o755)
    sidecar = {
        "schema_version": 3, "engine": engine.name, "binary_sha256": sha256(engine),
        "tier": tier, "pgo": pgo, "kind": kind,
        "arm": {"option": "features", "state": ",".join(features)} if features else None,
        **({"network": network} if network else {}),
        "build_command": f"cargo xtask build {' '.join(arguments)}",
        "git_sha": output("git", "rev-parse", "HEAD", cwd=source),
        "git_tree": output("git", "rev-parse", "HEAD^{tree}", cwd=source),
        "git_dirty": bool(output("git", "status", "--porcelain", cwd=source)),
        "compiler": output("rustc", "-V", cwd=source),
        "verification": "bench", "bench_depth": 13, "bench_nodes": bench(engine),
        "built_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    }
    path = sidecar_path(engine)
    path.unlink(missing_ok=True)
    path.write_text(json.dumps(sidecar, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{engine}: bench {sidecar['bench_nodes']}{', FROM UNCOMMITTED CHANGES' if sidecar['git_dirty'] else ''}")
    return 0


if __name__ == "__main__":
    run_tool(main)
