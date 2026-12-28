"""A self-play corpus for a static fit: one fixed-node game an opening, in the runner.

    python tools/datagen.py ENGINE --bench N --book BOOK --seed S --games 20000 --dir RUN
    python tools/datagen.py ENGINE ... --start 20001 --games 160000 --dir RUN2

The games of a run are RUN/games.pgn, described by RUN/games.manifest.json. A
seed gives the book one order, and --start and --games take a segment of it, so
that a pilot and its continuation never play an opening twice. --in-order takes a
book that is already in the order it should be played.

--soft-nodes S ends each search with the first finished iteration at or past S
nodes, through the engine's SoftNodeLimit, so that its last score is exact and can
be a label. --nodes stays the hard cap: a search that reaches it stops inside an
iteration, and its last score may be a bound. tools/pack_games.py drops those labels.

Games end by the rules alone: ending them by score leaves a corpus short of the
endings a fit needs. Fixed nodes make a game the same however busy the host is, so
the runner pins nothing and fills the logical CPUs. The same command resumes an
interrupted run.

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import subprocess

from harness import (Refused, check_build, check_faults, engine_options, load_json, load_project, pinned_cli, read_sidecar,
                     run_stats, run_tool, sha256)

SCHEMA = "colosseum-datagen-v1"


def node_budget(report: dict, nodes: int, excess: dict) -> dict:
    """Both sides' largest search against the budget. An engine looks at its count
    every so many nodes; the project states how far its own may run over."""
    sides = [side["node_budget"] for side in report["telemetry"]["engines"]]
    largest, limit = max(side["max_nodes"] for side in sides), nodes + max(excess["nodes"], excess["percent"] * nodes / 100)
    if any(side["budget"] != nodes for side in sides) or largest > limit:
        raise Refused(f"a search reported {largest} nodes on a budget of {nodes}, over the {limit:.0f} allowed")
    return {"budget": nodes, "largest": largest, "allowed": int(limit)}


def check_soft_limit(report: dict, soft: int, hard: int) -> None:
    """Refuse a run whose typical search ended at the hard cap: the soft limit did
    not act, or left too little room. The budget's guard passes both."""
    for side in report["telemetry"]["engines"]:
        median = side["nodes"]["median"]
        if median >= hard:
            raise Refused(f"{side['engine']}'s median search took {median:.0f} nodes, the hard cap of {hard}: the soft "
                          f"limit of {soft} did not end it, so most moves have no exact score")


def main(argv: list[str] | None = None) -> int:
    project = load_project()
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("engine", type=pathlib.Path)
    parser.add_argument("--bench", type=int, required=True, help="the registered bench fingerprint")
    parser.add_argument("--book", type=pathlib.Path, required=True)
    parser.add_argument("--seed", type=int, required=True, help="of the book's order")
    parser.add_argument("--start", type=int, default=1, help="the first opening, counted from 1 in that order")
    parser.add_argument("--games", type=int, required=True)
    parser.add_argument("--dir", type=pathlib.Path, required=True)
    parser.add_argument("--nodes", type=int, default=8000, help="a move; with --soft-nodes, the hard cap")
    parser.add_argument("--soft-nodes", type=int, metavar="S",
                        help="end a search with the first finished iteration at or past S nodes")
    parser.add_argument("--hash", type=int, default=16, metavar="MB")
    parser.add_argument("--concurrency", type=int, default=max(1, (os.cpu_count() or 3) - 2))
    parser.add_argument("--in-order", action="store_true", help="play the book as it stands")
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args(argv)
    if args.soft_nodes is not None and not 0 < args.soft_nodes < args.nodes:
        raise Refused(f"a soft limit of {args.soft_nodes} nodes does not lie below the hard cap of {args.nodes}")

    runner, build = pinned_cli(), read_sidecar(args.engine)
    check_build(build, args.bench)
    if build.kind != "release" or not build.pgo:
        raise Refused(f"{build.path.name} is a {build.flavor} build; labels come from a release build")
    # The runner plays on when an engine lacks an option it is given.
    if args.soft_nodes is not None and "SoftNodeLimit" not in engine_options(runner, build.path):
        raise Refused(f"{build.path.name} has no option SoftNodeLimit")
    book, run = args.book.resolve(), args.dir.resolve()
    openings = runner.json(["book", "stats", "--json", book])[1]["report"]
    if openings["rejected"] or openings["duplicates"]:
        raise Refused(f"{book.name} has {openings['rejected']} unreadable and {openings['duplicates']} repeated openings")

    command = ["tournament", "run", "--format", "round-robin", "--engine", build.path, "--engine", build.path,
               "--label", "A", "--label", "B", "--games-per-pair", 1, "--cycles", args.games, "--nodes", args.nodes,
               "--option", f"Hash={args.hash}", "--option", "Threads=1", "--book", book, "--book-order",
               "sequential" if args.in_order else "random", "--book-start", args.start - 1, "--seed", args.seed,
               "--concurrency", args.concurrency, "--placement", "off", "--engine-processes", "per-slot",
               "--max-engine-faults", 0, "--progress-every", 2000, "--progress-min-secs", 60, "--dir", run]
    if args.soft_nodes is not None:
        command += ["--option", f"SoftNodeLimit={args.soft_nodes}"]
    command = list(map(str, command))
    # The runner refuses a segment that runs past the book, and says so here.
    status, dry = runner.json([*command, "--dry-run", "--json"])
    if status != 0:
        raise Refused(f"the runner refused the dry run (exit {status}): {json.dumps(dry)[:600]}")
    limit = f"{args.nodes} nodes" if args.soft_nodes is None else f"{args.soft_nodes} nodes, at most {args.nodes},"
    print(f"Openings {args.start} to {args.start + args.games - 1} of {openings['usable']}, {limit} a move")
    if args.dry_run:
        print("Every check passed; nothing was played.")
        return 0

    manifest = run / "games.manifest.json"
    if manifest.is_file():
        raise Refused(f"{run} holds a finished corpus")
    record = run / "run-record.json"
    if not record.is_file() or load_json(record)["status"] != "completed":
        status = subprocess.run([str(runner.path), *command]).returncode
        if status != 0:
            raise Refused(f"the runner exited {status}; the same command resumes {run}")
    report, games = run_stats(runner, run), run / "games.pgn"
    if report["games"] != args.games:
        raise Refused(f"{run} holds {report['games']} scored games, not {args.games}")
    check_faults(report, set(), {"A": args.games, "B": args.games}, time_loss_percent=0)
    if args.soft_nodes is not None:
        check_soft_limit(report, args.soft_nodes, args.nodes)
    document = {
        "schema": SCHEMA,
        "engine": {"path": str(build.path), "sha256": build.sha256, "git_sha": build.git_sha,
                   "git_dirty": build.git_dirty, "bench_nodes": build.bench_nodes, "compiler": build.compiler},
        "book": {"path": str(book), "sha256": sha256(book), "openings": openings["usable"], "seed": args.seed,
                 "order": "as it stands" if args.in_order else "random", "start": args.start,
                 "end": args.start + args.games - 1},
        "games": args.games, "nodes_per_move": args.nodes, "soft_nodes_per_move": args.soft_nodes,
        "hash_mb": args.hash, "threads": 1,
        "adjudication": "none", "terminations": report["terminations"]["overall"],
        "node_budget": node_budget(report, args.nodes, project["node_budget_excess"]),
        "runner": {"version": runner.version, "sha256": runner.sha256, "config_sha256": dry["config_sha256"]},
        "output": {"path": str(games), "bytes": games.stat().st_size, "sha256": sha256(games)},
    }
    manifest.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{args.games} games: {games}, described by {manifest.name}")
    return 0


if __name__ == "__main__":
    run_tool(main)
