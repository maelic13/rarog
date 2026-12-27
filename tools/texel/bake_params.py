#!/usr/bin/env python3
"""Bake a complete weight vector (`name index value` lines, as the tuner's
`vector.txt` and the `tune` build's `dumpeval` write it) into the classical
evaluation's weight list, `src/eval/classical/params.rs`.

Each field's default is rewritten number by number in place: every comma,
space, line break and line ending stays, a value that does not change keeps
its own text, and a changed one is written plainly (with `_` groups where the
old one had them). So the seeds' own vector reproduces the file byte for
byte, which `--check` asserts. A field written `[v; n]` stays so while its
values are all equal, and is written out in full otherwise, in lines of at
most 100 columns. Every field is one flat array; a nested one is refused.

Usage:
    python tools/texel/bake_params.py <vector.txt> [--params FILE] [--check]

`--check` writes nothing: it exits 1 if baking would change the file.
"""

from __future__ import annotations

import argparse
import re
import sys
import textwrap
from pathlib import Path

PARAMS_RS = Path(__file__).resolve().parents[2] / "src" / "eval" / "classical" / "params.rs"
NUMBER = re.compile(r"-?\d[\d_]*")
REPEAT = re.compile(r"\[\s*(-?\d[\d_]*)\s*;\s*(\d[\d_]*)\s*\]")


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


def number_text(value: int, old: str) -> str:
    """`value` as `old` would write it: unchanged text when the value is."""
    if int(old.replace("_", "")) == value:
        return old
    if "_" in old and abs(value) >= 1000:
        return f"{value:_}"
    return str(value)


def written_out(values: list[int], newline: str) -> str:
    """`values` as a literal of the weight list's own layout."""
    lines = textwrap.wrap(", ".join(map(str, values)) + ",", width=92)
    return "[" + newline + "".join(" " * 8 + line + newline for line in lines) + " " * 4 + "]"


def bake_literal(name: str, literal: str, length: int, values: list[int], newline: str) -> str:
    if len(values) != length:
        raise SystemExit(f"{name}: the vector has {len(values)} values, the field {length}")
    if literal.count("[") != 1:
        raise SystemExit(f"{name}: a nested default")
    repeat = REPEAT.fullmatch(literal)
    if repeat:
        if int(repeat.group(2).replace("_", "")) != length:
            raise SystemExit(f"{name}: the default repeats {repeat.group(2)} times, the field holds {length}")
        if len(set(values)) > 1:
            return written_out(values, newline)
        return literal[:repeat.start(1)] + number_text(values[0], repeat.group(1)) + literal[repeat.end(1):]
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
    """`text` with every field of `vector` baked; every field must be named."""
    spans = field_spans(text)
    missing = sorted(set(spans) - set(vector))
    unknown = sorted(set(vector) - set(spans))
    if missing or unknown:
        raise SystemExit(f"the vector does not match the weight list: missing {missing}, unknown {unknown}")
    newline = "\r\n" if "\r\n" in text else "\n"
    out, last = [], 0
    for name, (start, end, length) in sorted(spans.items(), key=lambda item: item[1][0]):
        out.append(text[last:start])
        out.append(bake_literal(name, text[start:end], length, vector[name], newline))
        last = end
    out.append(text[last:])
    return "".join(out)


def main() -> int:
    command = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    command.add_argument("vector", type=Path)
    command.add_argument("--params", type=Path, default=PARAMS_RS)
    command.add_argument("--check", action="store_true", help="exit 1 if baking would change the file")
    args = command.parse_args()
    # newline="" keeps each "\r\n" as it is.
    with args.params.open(encoding="utf-8", newline="") as stream:
        text = stream.read()
    baked = bake(text, load_vector(args.vector))
    changed = baked != text
    if args.check:
        print("the vector is the file's" if not changed else "baking would change the file")
        return 1 if changed else 0
    with args.params.open("w", encoding="utf-8", newline="") as stream:
        stream.write(baked)
    print(f"baked {args.vector} into {args.params}: {'changed' if changed else 'unchanged'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
