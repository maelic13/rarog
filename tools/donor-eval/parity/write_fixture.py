"""Write the evaluation port's tracked parity fixture, or check it.

  write_fixture.py write <parity.tsv> <terms.tsv> <tags.src> <out.tsv>
      <parity.tsv> is the bridge's `donor-parity` table over the selected
      positions (a `clock0` build), <terms.tsv> the terms harness's over the
      same list at clock 0, <tags.src> each position's source. Two programs
      built from the tag by different routes must agree on every value, or
      nothing is written. A row of the fixture is
          FEN <TAB> value <TAB> path <TAB> source
      with the value from the side to move in the donor's units and the path
      `full`, `lazy` (the lazy exit) or `endgame` (a specialised value
      function). Line endings are the tree's, CRLF.
  write_fixture.py check <fixture.tsv> <parity.tsv>
      A `donor-parity` table made again against the tracked fixture: the
      same positions in the same order with the same values. Exit 1 on any
      difference.

The engine departs from the donor in one ending, and both commands apply it:
a bishop and a knight against a bare king are worth 4,800 less (RAR-E82).
"""

import sys
from collections import Counter

HEADER = [
    "# eval-parity-v1: FEN<TAB>value<TAB>path<TAB>source",
    "# value: from the side to move, in evaluation units, at halfmove clock 0",
    "# path: full, lazy (the lazy exit) or endgame (a specialised value function)",
    "# source: b0 (a position corpus), game (games), syn and clu (random placements of a material signature), fam and man (written out)",
    "# a bishop and a knight against a bare king: the engine's own level, below every win with one man more",
]


KBNK_LOWERED = 4800


def engine_value(fen: str, donor: int) -> int:
    """The engine's value where the donor gives `donor`."""
    men = sorted(man for man in fen.split()[0] if man.isalpha())
    if men not in (sorted("KBNk"), sorted("kbnK")):
        return donor
    return donor - KBNK_LOWERED if donor > 0 else donor + KBNK_LOWERED


def read_parity(path: str) -> list[tuple[str, int]]:
    with open(path, encoding="ascii", newline="") as handle:
        rows = [line.split("\t") for line in handle.read().splitlines() if line]
    assert all(len(row) == 2 for row in rows), f"{path}: not FEN<TAB>value"
    return [(fen, int(value)) for fen, value in rows]


def read_fixture(path: str) -> list[tuple[str, int]]:
    with open(path, encoding="ascii", newline="") as handle:
        lines = [line for line in handle.read().splitlines() if line and not line.startswith("#")]
    rows = [line.split("\t") for line in lines]
    assert all(len(row) == 4 for row in rows), f"{path}: not a fixture"
    return [(row[0], int(row[1])) for row in rows]


def write(parity_path: str, terms_path: str, tags_path: str, out_path: str) -> int:
    parity = read_parity(parity_path)
    with open(terms_path, encoding="ascii", newline="") as handle:
        lines = handle.read().splitlines()
    header, terms = lines[0].split("\t"), [line.split("\t") for line in lines[1:]]
    assert header[:4] == ["fen", "value", "specialised", "lazy"], header[:4]
    with open(tags_path, encoding="ascii") as handle:
        tags = [line.strip() for line in handle if line.strip()]
    if not len(parity) == len(terms) == len(tags):
        print(f"row counts differ: parity {len(parity)}, terms {len(terms)}, tags {len(tags)}")
        return 1

    rows: list[str] = []
    seen: set[str] = set()
    paths: Counter[str] = Counter()
    kinds: Counter[str] = Counter()
    for (fen, value), term, tag in zip(parity, terms, tags, strict=True):
        fields = fen.split()
        problem = None
        if term[0] != fen:
            problem = f"the tables name different positions: {term[0]}"
        elif term[1] == "check":
            problem = "in check"
        elif int(term[1]) != value:
            problem = f"the bridge says {value}, the harness {term[1]}"
        elif len(fields) != 6 or fields[4] != "0":
            problem = "the halfmove clock is not 0"
        elif fen in seen:
            problem = "listed twice"
        elif "\t" in tag or not tag:
            problem = f"bad source tag {tag!r}"
        if problem:
            print(f"refused: {problem}: {fen}")
            return 1
        seen.add(fen)
        special, lazy = term[2] == "1", term[3] == "1"
        assert not (special and lazy), fen
        path = "endgame" if special else "lazy" if lazy else "full"
        paths[path] += 1
        kinds[tag.split(":")[0]] += 1
        rows.append(f"{fen}\t{engine_value(fen, value)}\t{path}\t{tag}")

    with open(out_path, "w", encoding="ascii", newline="\r\n") as handle:
        handle.write("\n".join(HEADER + rows) + "\n")
    print(
        f"fixture: {len(rows)} positions; "
        + ", ".join(f"{name} {paths[name]}" for name in ("full", "lazy", "endgame"))
        + "; "
        + ", ".join(f"{name} {count}" for name, count in sorted(kinds.items()))
    )
    return 0


def check(fixture_path: str, parity_path: str) -> int:
    fixture, parity = read_fixture(fixture_path), read_parity(parity_path)
    if len(fixture) != len(parity):
        print(f"row counts differ: fixture {len(fixture)}, table {len(parity)}")
        return 1
    different = 0
    for (fen, value), (other_fen, other_value) in zip(fixture, parity, strict=True):
        if fen != other_fen or value != engine_value(other_fen, other_value):
            different += 1
            if different <= 10:
                print(f"differs: fixture {value} {fen} | table {other_value} {other_fen}")
    print(f"checked {len(fixture)} positions: {different} differ")
    return int(different > 0)


def main() -> int:
    if len(sys.argv) == 6 and sys.argv[1] == "write":
        return write(*sys.argv[2:6])
    if len(sys.argv) == 4 and sys.argv[1] == "check":
        return check(sys.argv[2], sys.argv[3])
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main())
