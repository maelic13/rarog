#!/usr/bin/env python3
"""Bake a complete weight vector (`name index value` lines, as the tuner's
`vector.txt` and the `tune` build's `dumpeval` write it) into the classical
evaluation's weight list, `src/eval/classical/params.rs`.

Each field's default is rewritten number by number in place: every comma,
space, line break and line ending stays, a value that does not change keeps
its own text, and a changed one is written plainly (with `_` groups where the
old one had them). So the seeds' own vector reproduces the file byte for
byte, which `--check` asserts. A field written `[v; n]` stays so while its
values are all equal, and is written out in full otherwise, sixteen values a
line past sixteen.

The relational cells' tables may be left out of a vector (one written before
they were weights), and so may a coordinate only the `tune` build has: the
file's values stay. `--cells` writes a cell table, the
tuner's `cells.tsv` (`family cell half value`), into them, each value rounded
half away from zero: the values the cells take over a surface whose cells are
zero. Without a vector it changes only those cells.

Usage:
    python tools/texel/bake_params.py [<vector.txt>] [--cells cells.tsv] [--params FILE] [--check]

`--check` writes nothing: it exits 1 if baking would change the file.
"""

from __future__ import annotations

import argparse
import math
import re
import sys
from pathlib import Path

PARAMS_RS = Path(__file__).resolve().parents[2] / "src" / "eval" / "classical" / "params.rs"
NUMBER = re.compile(r"-?\d[\d_]*")
# Tune coordinates only the `tune` build and the tests have: a vector from
# the tuner leaves them out, and the file's values stay.
TUNE_ONLY = {"endgame_half_scale"}
# The relational families the engine builds, by the screen's letter.
CELL_TABLES = {
    "A": "pawn_pair_own",
    "B": "pawn_pair_enemy",
    "E": "mobility_queenless",
    "G": "king_flank_counts",
    "I": "passed_blocker",
}


def load_vector(path: Path) -> dict[str, list[int]]:
    """A complete vector: each field's values by index, none missing."""
    fields: dict[str, dict[int, int]] = {}
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        parts = line.split()
        if len(parts) != 3:
            raise SystemExit(f"{path}:{number}: expected `name index value`")
        name, index, value = parts[0], int(parts[1]), int(parts[2])
        if index in fields.setdefault(name, {}):
            raise SystemExit(f"{path}:{number}: {name}[{index}] given twice")
        fields[name][index] = value
    vector = {}
    for name, values in fields.items():
        if sorted(values) != list(range(len(values))):
            raise SystemExit(f"{path}: {name} has gaps in its indices")
        vector[name] = [values[i] for i in range(len(values))]
    return vector


def field_spans(text: str) -> dict[str, tuple[int, int, int]]:
    """Each field's `[...]` default: name -> (start, end, declared length)."""
    pattern = re.compile(r"(?m)^[ \t]*([a-z_0-9]+): (\d+) = (\[)")
    spans = {}
    for match in pattern.finditer(text):
        start = match.start(3)
        depth = 0
        for end in range(start, len(text)):
            depth += {"[": 1, "]": -1}.get(text[end], 0)
            if depth == 0:
                break
        else:
            raise SystemExit(f"field {match.group(1)}: unclosed default")
        if text[end + 1] != ";":
            raise SystemExit(f"field {match.group(1)}: the default is not a literal")
        if match.group(1) in spans:
            raise SystemExit(f"field {match.group(1)} declared twice")
        spans[match.group(1)] = (start, end + 1, int(match.group(2)))
    return spans


def current_values(text: str) -> dict[str, list[int]]:
    """The file's own defaults, field by field."""
    vector = {}
    for name, (start, end, length) in field_spans(text).items():
        literal = text[start:end]
        repeat = re.fullmatch(r"\[\s*(-?\d[\d_]*)\s*;\s*(\d+)\s*\]", literal)
        if repeat:
            vector[name] = [int(repeat.group(1).replace("_", ""))] * int(repeat.group(2))
        else:
            vector[name] = [int(n.replace("_", "")) for n in NUMBER.findall(literal)]
        if len(vector[name]) != length:
            raise SystemExit(f"field {name}: {len(vector[name])} values, declared {length}")
    return vector


def load_cells(path: Path) -> dict[str, dict[int, int]]:
    """A cell table: each cell table's indices and values, rounded."""
    cells: dict[str, dict[int, int]] = {}
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or lines[0].split() != ["family", "cell", "half", "value"]:
        raise SystemExit(f"{path}: not a cell table (family cell half value)")
    for number, line in enumerate(lines[1:], 2):
        if not line.strip():
            continue
        parts = line.split()
        if len(parts) != 4:
            raise SystemExit(f"{path}:{number}: expected `family cell half value`")
        family, cell, half, value = parts
        if family not in CELL_TABLES:
            raise SystemExit(f"{path}:{number}: family {family} is not built in the engine")
        if half not in ("mg", "eg"):
            raise SystemExit(f"{path}:{number}: half {half} is neither mg nor eg")
        if not cell.isdigit():
            raise SystemExit(f"{path}:{number}: cell {cell} is not a cell number")
        index = 2 * int(cell) + (half == "eg")
        number_value = float(value)
        rounded = int(math.copysign(math.floor(abs(number_value) + 0.5), number_value))
        table = cells.setdefault(CELL_TABLES[family], {})
        if index in table:
            raise SystemExit(f"{path}:{number}: {family} cell {cell} {half} given twice")
        table[index] = rounded
    return cells


def number_text(value: int, old: str) -> str:
    """`value` as `old` would write it: unchanged text when the value is."""
    if int(old.replace("_", "")) == value:
        return old
    if "_" in old and abs(value) >= 1000:
        return f"{value:_}"
    return str(value)


def bake_literal(name: str, literal: str, length: int, values: list[int], newline: str) -> str:
    if len(values) != length:
        raise SystemExit(f"{name}: the vector has {len(values)} values, the field {length}")
    repeat = re.fullmatch(r"\[\s*(-?\d[\d_]*)\s*;\s*(\d+)\s*\]", literal)
    if repeat:
        if int(repeat.group(2)) != length:
            raise SystemExit(f"{name}: [v; n] with n {repeat.group(2)}, not {length}")
        if len(set(values)) == 1:
            return literal[: repeat.start(1)] + number_text(values[0], repeat.group(1)) + literal[repeat.end(1):]
        if length <= 16:
            return "[" + ", ".join(str(v) for v in values) + "]"
        rows = [", ".join(str(v) for v in values[i:i + 16]) + "," for i in range(0, length, 16)]
        return "[" + newline + "".join(" " * 8 + row + newline for row in rows) + " " * 4 + "]"
    numbers = list(NUMBER.finditer(literal))
    if len(numbers) != length:
        raise SystemExit(f"{name}: the default holds {len(numbers)} numbers, the field {length}")
    out, last = [], 0
    for match, value in zip(numbers, values):
        out.append(literal[last:match.start()])
        out.append(number_text(value, match.group()))
        last = match.end()
    out.append(literal[last:])
    return "".join(out)


def bake(text: str, vector: dict[str, list[int]]) -> str:
    """`text` with every field of `vector` baked; every field must be named,
    the relational cells' tables all or none, a tune-only coordinate either."""
    spans = field_spans(text)
    missing = set(spans) - set(vector)
    cells = set(CELL_TABLES.values())
    if missing <= cells | TUNE_ONLY and (missing & cells) in (set(), cells):
        vector = {**current_values(text), **vector}
        missing = set()
    unknown = sorted(set(vector) - set(spans))
    if missing or unknown:
        raise SystemExit(f"the vector does not match the weight list: missing {sorted(missing)}, unknown {unknown}")
    newline = "\r\n" if "\r\n" in text else "\n"
    out, last = [], 0
    for name, (start, end, length) in sorted(spans.items(), key=lambda item: item[1][0]):
        out.append(text[last:start])
        out.append(bake_literal(name, text[start:end], length, vector[name], newline))
        last = end
    out.append(text[last:])
    return "".join(out)


def with_cells(vector: dict[str, list[int]], cells: dict[str, dict[int, int]]) -> dict[str, list[int]]:
    """`vector` with the cells of a cell table written over its own."""
    vector = {name: list(values) for name, values in vector.items()}
    for name, table in cells.items():
        for index, value in table.items():
            if index >= len(vector[name]):
                raise SystemExit(f"{name}[{index}] is past the table's {len(vector[name])}")
            vector[name][index] = value
    return vector


def main() -> int:
    command = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    command.add_argument("vector", type=Path, nargs="?")
    command.add_argument("--cells", type=Path, help="a cell table to write into the relational cells")
    command.add_argument("--params", type=Path, default=PARAMS_RS)
    command.add_argument("--check", action="store_true", help="exit 1 if baking would change the file")
    args = command.parse_args()
    # newline="" keeps each "\r\n" as it is.
    with args.params.open(encoding="utf-8", newline="") as stream:
        text = stream.read()
    if args.vector is None and args.cells is None:
        command.error("give a vector, --cells, or both")
    vector = current_values(text) if args.vector is None else load_vector(args.vector)
    if args.cells is not None:
        if args.vector is not None and not set(CELL_TABLES.values()) <= set(vector):
            vector = {**current_values(text), **vector}
        vector = with_cells(vector, load_cells(args.cells))
    baked = bake(text, vector)
    changed = baked != text
    if args.check:
        print("the vector is the file's" if not changed else "baking would change the file")
        return 1 if changed else 0
    with args.params.open("w", encoding="utf-8", newline="") as stream:
        stream.write(baked)
    source = " and ".join(str(p) for p in (args.vector, args.cells) if p is not None)
    print(f"baked {source} into {args.params}: {'changed' if changed else 'unchanged'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
