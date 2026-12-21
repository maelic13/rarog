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
        if ";" in literal:
            value, count = literal.strip("[]").split(";")
            vector[name] = [int(value.replace("_", ""))] * int(count)
        else:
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

    def test_a_repeated_default_is_written_out_once_its_values_differ(self):
        text = read_params()
        vector = seeds(text)
        vector["family_scale"] = list(range(1000, 1013))
        baked = bake_params.bake(text, vector)
        self.assertEqual(seeds(baked)["family_scale"], vector["family_scale"])

    def test_a_vector_missing_a_field_is_refused(self):
        text = read_params()
        vector = seeds(text)
        del vector["tempo"]
        with self.assertRaises(SystemExit):
            bake_params.bake(text, vector)

    def test_a_vector_without_a_tune_only_coordinate_keeps_the_files(self):
        text = read_params()
        vector = seeds(text)
        for name in bake_params.TUNE_ONLY:
            del vector[name]
        self.assertEqual(bake_params.bake(text, vector), text)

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
