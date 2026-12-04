"""Select the tracked parity fixture from the candidate pool.

The fixture must execute every line and take every branch of Stockfish 11's
evaluation that the whole pool does (gcov, instantiations pooled, assertion
lines left out). A base set is taken by rule, then each line or branch the
base misses gets a witness found by bisection over the rest of the pool.

The base, in the pool's order:
  b0        every 5th position of B.0's corpus;
  game      up to 4 per material signature and strong colour for the
            signatures the synthetic set names, and every 300th of the rest;
  syn, clu  up to 8 per source tag, the first and then evenly spaced;
  fam, man  every 12th of the written-out family, every crafted position.

usage: select_fixture.py <coverage build dir> <pool prefix> <out prefix>
The coverage build is `build_terms.sh <clone> <dir> coverage`'s
`<dir>/cov/src`; gcov is `GCOV` in the environment, or the one on PATH.
Writes <out>.fens, <out>.src and <out>.log. Deterministic.
"""

import os
import re
import shutil
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

OBJECTS = ["sf11_terms", "pawns", "material", "endgame", "bitbase"]
FILES = ["evaluate.cpp", "pawns.cpp", "material.cpp", "endgame.cpp", "bitbase.cpp"]
SOURCE = re.compile(r"^\s*(-|#####|=====|\d+\*?):\s*(\d+):(.*)$")
BRANCH = re.compile(r"^branch\s+(\d+)\s+(never executed|taken (\d+))")

Item = tuple[str, int, int]  # file, line, branch index (-1 for the line itself)


class Coverage:
    """The coverage build, run over one list of positions at a time."""

    def __init__(self, build: Path, scratch: str) -> None:
        self.build = build
        self.listing = Path(scratch + ".select-tmp.fens").resolve()
        self.table = Path(scratch + ".select-tmp.tsv").resolve()
        gcov = os.environ.get("GCOV") or shutil.which("gcov")
        assert gcov, "no gcov: set GCOV or put MinGW64's bin on PATH"
        self.gcov = gcov
        assert (build / "sf11_terms_cov.exe").is_file(), build

    def reached(self, fens: list[str]) -> set[Item]:
        """Every line run and branch taken by the evaluation over `fens`."""
        for stale in list(self.build.glob("*.gcda")) + list(self.build.glob("*.gcov")):
            stale.unlink()
        self.listing.write_text("\n".join(fens) + "\n", encoding="ascii", newline="\n")
        subprocess.run(
            [str(self.build / "sf11_terms_cov.exe"), str(self.listing), str(self.table), "0"],
            cwd=self.build, check=True, capture_output=True,
        )
        for name in OBJECTS:
            subprocess.run(
                [self.gcov, "-b", "-c", f"sf11_terms_cov-{name}.gcda"],
                cwd=self.build, check=True, capture_output=True,
            )
        done: set[Item] = set()
        for name in FILES:
            lines: dict[int, int] = defaultdict(int)
            branches: dict[tuple[int, int], int] = defaultdict(int)
            text: dict[int, str] = {}
            number = 0
            with open(self.build / f"{name}.gcov", encoding="utf-8", errors="replace") as handle:
                for raw in handle:
                    source = SOURCE.match(raw)
                    if source:
                        number = int(source.group(2))
                        text.setdefault(number, source.group(3))
                        count = source.group(1).rstrip("*")
                        if count.isdigit():
                            lines[number] += int(count)
                        continue
                    branch = BRANCH.match(raw)
                    if branch and number:
                        taken = int(branch.group(3)) if branch.group(3) else 0
                        branches[(number, int(branch.group(1)))] += taken
            done.update((name, number, -1) for number, count in lines.items() if count)
            done.update(
                (name, number, index)
                for (number, index), count in branches.items()
                if count and "assert" not in text[number]
            )
        return done

    def clean(self) -> None:
        for path in (self.listing, self.table):
            path.unlink(missing_ok=True)


def base_selection(tags: list[str]) -> list[int]:
    by_tag: dict[str, list[int]] = defaultdict(list)
    for index, tag in enumerate(tags):
        by_tag[tag].append(index)
    synthetic = {tag.split(":")[1] for tag in by_tag if tag.startswith("syn:")}
    chosen: set[int] = set()
    chosen.update(by_tag["b0"][::5])
    other_games: list[int] = []
    for tag, indices in by_tag.items():
        kind = tag.split(":")[0]
        if kind == "game":
            if tag.split(":")[2] in synthetic:
                chosen.update(indices[:4])
            else:
                other_games.extend(indices)
        elif kind in ("syn", "clu"):
            step = max(1, len(indices) // 8)
            chosen.update(indices[::step][:8])
        elif kind == "fam":
            chosen.update(indices[::12])
        elif kind == "man":
            chosen.update(indices)
    chosen.update(sorted(other_games)[::300])
    return sorted(chosen)


def main() -> int:
    build, pool_prefix, out_prefix = Path(sys.argv[1]).resolve(), sys.argv[2], sys.argv[3]
    fens = [fen for fen in Path(pool_prefix + ".fens").read_text(encoding="ascii").split("\n") if fen]
    tags = [tag for tag in Path(pool_prefix + ".src").read_text(encoding="ascii").split("\n") if tag]
    assert len(fens) == len(tags), (len(fens), len(tags))
    coverage = Coverage(build, out_prefix)
    log: list[str] = []

    target = coverage.reached(fens)
    chosen = base_selection(tags)
    log.append(f"pool {len(fens)} positions, {len(target)} lines and branches reached")
    log.append(f"base selection {len(chosen)} positions")
    have = coverage.reached([fens[index] for index in chosen])
    assert have <= target
    rounds = 0
    while have != target:
        rounds += 1
        item = min(target - have)
        chosen_set = set(chosen)
        candidates = [index for index in range(len(fens)) if index not in chosen_set]
        # The pool reaches the item and the chosen positions do not, so a
        # witness is among the candidates: keep the half that reaches it.
        while len(candidates) > 1:
            half = candidates[: len(candidates) // 2]
            if item in coverage.reached([fens[index] for index in half]):
                candidates = half
            else:
                candidates = candidates[len(candidates) // 2 :]
        witness = candidates[0]
        assert item in coverage.reached([fens[witness]]), (item, fens[witness])
        chosen.append(witness)
        chosen.sort()
        have = coverage.reached([fens[index] for index in chosen])
        log.append(
            f"witness {rounds}: {item[0]}:{item[1]}"
            + (f" branch {item[2]}" if item[2] >= 0 else " line")
            + f" <- {tags[witness]} {fens[witness]}; {len(target - have)} left"
        )
        print(log[-1], flush=True)

    Path(out_prefix + ".fens").write_text(
        "\n".join(fens[index] for index in chosen) + "\n", encoding="ascii", newline="\n"
    )
    Path(out_prefix + ".src").write_text(
        "\n".join(tags[index] for index in chosen) + "\n", encoding="ascii", newline="\n"
    )
    log.append(f"fixture {len(chosen)} positions, coverage equal to the pool's after {rounds} witnesses")
    Path(out_prefix + ".log").write_text("\n".join(log) + "\n", encoding="ascii", newline="\n")
    coverage.clean()
    print(log[0], log[1], log[-1], sep="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
