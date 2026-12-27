"""Tests for bake_params.py on the real weight list."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bake_params


def read_params() -> str:
    with bake_params.PARAMS_RS.open(encoding="utf-8", newline="") as stream:
        return stream.read()


def seeds(text: str) -> dict[str, list[int]]:
    """The file's own defaults, read token by token."""
    vector = {}
    for name, (start, end, length) in bake_params.field_spans(text).items():
        literal = text[start:end]
        vector[name] = [int(n.replace("_", "")) for n in bake_params.NUMBER.findall(literal)]
        assert len(vector[name]) == length, name
    return vector


class BakeTests(unittest.TestCase):
    def test_the_seeds_reproduce_the_file_byte_for_byte(self):
        text = read_params()
        self.assertEqual(bake_params.bake(text, seeds(text)), text)

    def test_one_changed_value_changes_one_number(self):
        text = read_params()
        vector = seeds(text)
        vector["outpost"] = [vector["outpost"][0] + 7, vector["outpost"][1]]
        vector["known_win"] = [12_345]
        baked = bake_params.bake(text, vector)
        self.assertNotEqual(baked, text)
        self.assertEqual(seeds(baked)["outpost"], vector["outpost"])
        self.assertIn("known_win: 1 = [12_345];", baked)
        # Everything else, line endings included, is untouched.
        self.assertEqual(baked.count("\r\n"), text.count("\r\n"))
        self.assertEqual(len(baked.splitlines()), len(text.splitlines()))
        rest = {name: values for name, values in seeds(baked).items() if name not in ("outpost", "known_win")}
        self.assertEqual(rest, {name: values for name, values in seeds(text).items() if name in rest})

    def test_a_vector_missing_a_field_is_refused(self):
        text = read_params()
        vector = seeds(text)
        del vector["tempo"]
        with self.assertRaises(SystemExit):
            bake_params.bake(text, vector)

    def test_a_repeated_default_is_kept_while_equal_and_written_out_otherwise(self):
        anchor = "    known_win: 1 = "
        text = read_params()
        self.assertEqual(text.count(anchor), 1)
        text = text.replace(anchor, "    cells: 5000 = [0; 5000];\r\n" + anchor)
        vector = {**seeds(read_params()), "cells": [0] * 5000}
        self.assertEqual(bake_params.bake(text, vector), text)
        self.assertIn("cells: 5000 = [-3; 5000];", bake_params.bake(text, {**vector, "cells": [-3] * 5000}))
        vector["cells"] = [(i * 37) % 2001 - 1000 for i in range(5000)]
        baked = bake_params.bake(text, vector)
        self.assertEqual(seeds(baked), vector)
        # Its lines fit, the file stays CRLF, and what was written bakes again
        # number by number.
        self.assertEqual(baked.count("\r\n"), baked.count("\n"))
        table = baked[baked.index("cells: 5000"):baked.index("known_win: 1 = ")]
        self.assertLessEqual(max(map(len, table.splitlines())), 100)
        self.assertEqual(bake_params.bake(baked, vector), baked)
        vector["cells"][4999] += 1
        self.assertEqual(seeds(bake_params.bake(baked, vector)), vector)

    def test_a_default_of_another_shape_is_refused(self):
        for literal in ("[0; 3]", "[[0; 2]; 2]", "[[0, 0], [0, 0]]"):
            with self.assertRaises(SystemExit, msg=literal):
                bake_params.bake(f"    cells: 4 = {literal};\n", {"cells": [1, 1, 1, 1]})

    def test_a_vector_file_round_trips(self):
        text = read_params()
        vector = seeds(text)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "vector.txt"
            path.write_text("".join(f"{name} {i} {v}\n" for name, values in vector.items()
                                    for i, v in enumerate(values)), encoding="utf-8")
            self.assertEqual(bake_params.load_vector(path), vector)


if __name__ == "__main__":
    unittest.main()
