#!/usr/bin/env python3
"""Record Rarog's searches over a set of positions with a `search-record` build.

    python tools/search_record_run.py ENGINE OUT.txt [--count 2000] [--nodes 200000]
        [--processes 8] [--option NAME=VALUE ...]

Each position is searched to the node budget after a `ucinewgame`, on one thread, and its
`G` line carries the position's `id` (`RecordTag`). The positions are split into blocks,
one engine process each, and the parts are joined in position order into OUT: one run a
process. OUT.manifest.json names the binary, its hash, its `bench 13`, the positions and
the options. The engine's defaults hold unless `--option` changes one. The searches are
not timed; the driver refuses only while a match runner is running.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import hashlib
import json
import pathlib
import re
import subprocess

from harness import TOOLS, Refused, busy_processes, run_tool, sha256
from similarity import Engine, EngineFault

POSITIONS = TOOLS / "similarity_positions_v1.jsonl"
MATCH_RUNNERS = ["colosseum-cli*", "cutechess*", "fastchess*"]
SEARCH_SECONDS = 900


def read_positions(path: pathlib.Path, count: int) -> list[dict]:
    with path.open(encoding="utf-8") as lines:
        positions = [json.loads(line) for line in lines if line.strip()]
    if len(positions) < count:
        raise Refused(f"{path} holds {len(positions)} positions, not {count}")
    return positions[:count]


def blocks(items: list, parts: int) -> list[list]:
    """`items` in `parts` runs of neighbours, sizes within one of each other."""
    size, extra = divmod(len(items), parts)
    out, at = [], 0
    for part in range(parts):
        step = size + (part < extra)
        out.append(items[at:at + step])
        at += step
    return [block for block in out if block]


def bench(engine: pathlib.Path) -> int:
    """`bench 13`, with standard input closed after the command: `quit` would cut it short."""
    done = subprocess.run([str(engine)], input="bench 13\n", capture_output=True, text=True)
    found = re.findall(r"Nodes searched\s*:\s*(\d+)", done.stdout + done.stderr)
    if done.returncode or not found:
        raise Refused(f"{engine} did not finish its bench (exit {done.returncode})")
    return int(found[-1])


def record_block(engine: pathlib.Path, part: pathlib.Path, block: list[dict], nodes: int,
                 options: dict[str, str]) -> None:
    part.unlink(missing_ok=True)
    process = Engine([str(engine)], {**options, "RecordFile": str(part)}, folder=part.parent)
    try:
        for position in block:
            process.send("ucinewgame")
            process.send(f"setoption name RecordTag value {position['id']}")
            process.ready()
            process.send(f"position fen {position['fen']}")
            process.send(f"go nodes {nodes}")
            said = process.until("bestmove", SEARCH_SECONDS)
            if complaint := next((line for line in said if "Cannot open" in line), None):
                raise Refused(complaint)
        process.send("quit")
        if process.process.wait(SEARCH_SECONDS):
            raise Refused(f"the engine left with status {process.process.returncode}")
    finally:
        process.close()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("engine", type=pathlib.Path)
    parser.add_argument("out", type=pathlib.Path)
    parser.add_argument("--positions", type=pathlib.Path, default=POSITIONS)
    parser.add_argument("--count", type=int, default=2000)
    parser.add_argument("--nodes", type=int, default=200_000)
    parser.add_argument("--processes", type=int, default=8)
    parser.add_argument("--option", action="append", default=[], metavar="NAME=VALUE")
    args = parser.parse_args()
    options = dict(option.split("=", 1) for option in args.option)
    if running := busy_processes(MATCH_RUNNERS):
        raise Refused(f"a match is running: {', '.join(running)}")

    engine, out = args.engine.resolve(), args.out.resolve()
    positions = read_positions(args.positions, args.count)
    manifest = {
        "engine": engine.name, "binary_sha256": sha256(engine), "bench_nodes": bench(engine),
        "positions": args.positions.name, "positions_sha256": sha256(args.positions),
        "count": len(positions), "nodes": args.nodes, "processes": args.processes, "options": options,
    }
    split = blocks(positions, args.processes)
    parts = [out.with_name(f"{out.name}.part{index}") for index in range(len(split))]
    with concurrent.futures.ThreadPoolExecutor(len(split)) as pool:
        jobs = [pool.submit(record_block, engine, part, block, args.nodes, options)
                for part, block in zip(parts, split)]
        for job in jobs:
            try:
                job.result()
            except EngineFault as fault:
                raise Refused(f"the engine {fault}") from None

    digest = hashlib.sha256()
    with out.open("wb") as whole:
        for part in parts:
            with part.open("rb") as piece:
                while chunk := piece.read(1 << 22):
                    whole.write(chunk)
                    digest.update(chunk)
            part.unlink()
    manifest |= {"record": out.name, "record_bytes": out.stat().st_size, "record_sha256": digest.hexdigest().upper()}
    out.with_name(out.name + ".manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(json.dumps(manifest, indent=2))
    return 0


if __name__ == "__main__":
    run_tool(main)
