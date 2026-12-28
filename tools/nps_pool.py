"""A pool of builds of one revision, for a speed read (tools/nps.py).

    python tools/nps_pool.py build DIR --bench N [--revision SHA] [--builds 4] [-- build arguments]
    python tools/nps_pool.py adopt DIR ENGINE ENGINE ... --bench N

`build` runs the project's build command (tools/project.json, `pool_build_command`)
once a build, in this checkout, or for another revision in a worktree of its own
that is removed afterwards. Every build must come from a clean tree, bench the
registered fingerprint, and agree with the others in all but its bytes. Two files
of the same bytes are one build, so they are refused. DIR/pool.json describes the
pool, with the network its builds carry when RAROG_EVALFILE named one.
"""

from __future__ import annotations

import argparse
import contextlib
import datetime
import json
import pathlib
import subprocess
import sys
import tempfile

from diag.code_compare import InputError, stamp_free_hash
from harness import (ROOT, Build, Refused, check_build, load_json, load_project, network_to_embed, read_sidecar, run_tool,
                     sidecar_path)


@contextlib.contextmanager
def source_tree(revision: str | None):
    """This checkout, or a worktree of `revision` that goes away again."""
    if not revision:
        yield ROOT
        return
    with tempfile.TemporaryDirectory(prefix="pool-") as folder:
        tree = pathlib.Path(folder).resolve() / "t"  # short: some linkers have a limit
        subprocess.run(["git", "-C", str(ROOT), "worktree", "add", "--detach", str(tree), revision], check=True)
        try:
            yield tree
        finally:
            subprocess.run(["git", "-C", str(ROOT), "worktree", "remove", "--force", str(tree)], check=False)


def build_pool(directory: pathlib.Path, count: int, revision: str | None, extra: list[str], arm: str) -> list[Build]:
    template = load_project()["pool_build_command"]
    option, _, state = arm.partition("=")
    network_to_embed()  # a wrong one is refused before a worktree is made
    builds = []
    with source_tree(revision) as tree:
        for number in range(1, count + 1):
            before = set(directory.glob("*.json"))
            places = {"python": sys.executable, "root": str(ROOT), "source": str(tree), "out_dir": str(directory),
                      "suffix": f"{directory.name}-{number}", "arm_option": option, "arm_state": state}
            command = [part.format(**places) for part in template] + extra
            print(f"Build {number} of {count}: {subprocess.list2cmdline(command)}", flush=True)
            if status := subprocess.run(command, cwd=tree).returncode:
                raise Refused(f"build {number} failed (exit {status})")
            made = set(directory.glob("*.json")) - before
            if len(made) != 1:
                raise Refused(f"build {number} left {len(made)} sidecars in {directory}, not one")
            builds.append(read_sidecar(directory / load_json(made.pop())["engine"]))
    return builds


def describe(directory: pathlib.Path, builds: list[Build], bench: int) -> dict:
    """pool.json, once the builds are proved to be several of one thing."""
    if len(builds) < 2:
        raise Refused("one build has no spread; a pool needs at least two")
    for build in builds:
        check_build(build, bench)
    if len({build.sha256 for build in builds}) != len(builds):
        raise Refused("two builds of the pool have the same bytes: they are one build")
    shared = {}
    for name in ("git_sha", "compiler", "tier", "pgo", "kind", "arm"):
        values = [getattr(build, name) for build in builds]
        if any(value != values[0] for value in values):
            raise Refused(f"the builds differ in their {name}: {values}")
        shared[name] = values[0]
    networks = [build.network["name"] if build.network else None for build in builds]
    if len(set(networks)) != 1:
        raise Refused(f"the builds carry different networks: {networks}")
    if builds[0].network:
        shared["network"] = builds[0].network
    try:
        images = {stamp_free_hash(build.path.read_bytes(), build.path.name) for build in builds}
    except InputError:
        images = set()  # a program of a form that tool does not read
    paths = [build.path.relative_to(directory, walk_up=True) if sys.version_info >= (3, 12) else build.path
             for build in builds]
    return {"schema_version": 1, "name": directory.name, **shared, "bench_nodes": bench,
            "images": len(images) or None,  # different programs once the linker's stamps are left out
            "git_tree": load_json(sidecar_path(builds[0].path)).get("git_tree"),
            "created_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
            "builds": [{"path": path.as_posix(), "sha256": build.sha256} for path, build in zip(paths, builds)]}


def main(argv: list[str] | None = None) -> int:
    argv = sys.argv[1:] if argv is None else argv
    argv, extra = (argv[:argv.index("--")], argv[argv.index("--") + 1:]) if "--" in argv else (argv, [])
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    build, adopt = commands.add_parser("build"), commands.add_parser("adopt")
    for command in (build, adopt):
        command.add_argument("directory", type=pathlib.Path, metavar="DIR")
        command.add_argument("--bench", type=int, required=True, help="the registered bench fingerprint")
    build.add_argument("--revision", help="default: this checkout")
    build.add_argument("--builds", type=int, default=4)
    build.add_argument("--arm", default="", metavar="OPTION=STATE", help="for a build command that takes one")
    adopt.add_argument("engines", nargs="+", type=pathlib.Path)
    args = parser.parse_args(argv)

    directory = args.directory.resolve()
    if (directory / "pool.json").is_file():
        raise Refused(f"{directory} is a pool already")
    if args.command == "build" and any(directory.glob("*.json")):
        raise Refused(f"{directory} holds builds of an earlier try; empty it, adopt them, or name another directory")
    directory.mkdir(parents=True, exist_ok=True)
    builds = (build_pool(directory, args.builds, args.revision, extra, args.arm) if args.command == "build"
              else [read_sidecar(engine) for engine in args.engines])
    pool = describe(directory, builds, args.bench)
    (directory / "pool.json").write_text(json.dumps(pool, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{len(builds)} builds of {pool['git_sha'][:9]}, {pool['images'] or 'an unknown number of'} image(s), "
          f"{builds[0].flavor}, bench {args.bench}: "
          f"{directory / 'pool.json'}")
    return 0


if __name__ == "__main__":
    run_tool(main)
