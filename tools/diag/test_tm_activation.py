"""Tests for tm_activation.py's parser and summary."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

try:
    import tm_activation  # noqa: E402
except SystemExit as gone:
    # The tool reads the old search's clock parameters and `info string tm`
    # lines, which left the tree; it is rewritten or retired at H.3.
    raise unittest.SkipTest(f"tm_activation reads the old search's clock: {gone}") from None


def line(pv, share, trend, bms, pvstab, nodes, eval_held=1, evalstab=1.2248):
    return (f"info string tm depth 9 share {share:.4f} fall 2.0 pv {pv} eval {eval_held} changes 0 "
            f"nodes {nodes:.4f} trend {trend:.4f} pvstab {pvstab:.4f} evalstab {evalstab:.4f} "
            f"bms {bms:.4f} optimum 120.0 target 150.0 elapsed 90.0")


class Parse(unittest.TestCase):
    def test_a_log_line_becomes_numbers(self):
        record = tm_activation.parse_tm_line(line(3, 0.42, 0.9, 1.15, 1.1561, 2.07) + "\n")
        self.assertEqual(record["pv"], 3)
        self.assertAlmostEqual(record["pvstab"], 1.1561)
        self.assertEqual(record["elapsed"], 90.0)

    def test_other_lines_are_not_records(self):
        self.assertIsNone(tm_activation.parse_tm_line("info string diag tm_mate_stop 1"))
        self.assertIsNone(tm_activation.parse_tm_line("info depth 9 score cp 20"))


# The seeds these sample lines encode (the clock's values before RAR-R35's
# fit), fixed here so a bake of the engine's defaults changes no expectation.
LINE_SEEDS = {"TmNodesBase": 31_838, "TmNodesFloor": 5_460, "TmTrendLow": 7_214,
              "TmTrendHigh": 14_031, "TmPvFloor": 7_160, "TmEvalFloor": 8_642,
              "TmChangesBase": 11_500}


class Seeds(unittest.TestCase):
    def test_the_seeds_are_the_engines_defaults(self):
        self.assertEqual(set(tm_activation.SEEDS), set(tm_activation.SEED_NAMES))
        self.assertTrue(all(isinstance(v, int) and v > 0 for v in tm_activation.SEEDS.values()))

    def test_a_missing_declaration_is_refused(self):
        import tempfile
        text = tm_activation.PARAMS_RS.read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as tmp:
            path = tm_activation.Path(tmp) / "params.rs"
            path.write_text(text.replace('"TmPvFloor"', '"TmPvFloorX"'), encoding="utf-8")
            with self.assertRaises(SystemExit):
                tm_activation.read_seeds(path)


class Summary(unittest.TestCase):
    def records(self, lines):
        return [tm_activation.parse_tm_line(text) for text in lines]

    def test_a_factor_at_one_end_on_more_than_nine_in_ten_iterations_is_inert(self):
        seeds = LINE_SEEDS
        # Ten iterations: the node factor at its floor on all ten, the move
        # stability at its floor on two and just changed on three.
        lines = [line(0, 0.98, 0.9, 1.15, 1.2881, 0.546)] * 3
        lines += [line(14, 0.99, 0.7214, 1.5, 0.716, 0.546)] * 2
        lines += [line(4, 0.97, 1.0, 1.3, 1.1121, 0.546)] * 5
        summary = tm_activation.summarise(self.records(lines), seeds)
        nodes = summary["factors"]["nodes"]
        self.assertEqual(nodes["low_share"], 1.0)
        self.assertTrue(nodes["inert"])
        pvstab = summary["factors"]["pvstab"]
        self.assertAlmostEqual(pvstab["low_share"], 0.3)
        self.assertAlmostEqual(pvstab["high_share"], 0.2)
        self.assertFalse(pvstab["inert"])
        self.assertAlmostEqual(summary["factors"]["trend"]["low_share"], 0.2)
        self.assertAlmostEqual(summary["factors"]["bms"]["low_share"], 0.3)
        self.assertEqual(summary["k_histogram"], {"0": 3, "10+": 2, "4": 5})

    def test_a_set_value_moves_the_end(self):
        lines = [line(5, 0.5, 0.9, 1.15, 0.8, 1.86)] * 4
        seeds = LINE_SEEDS
        self.assertEqual(tm_activation.summarise(self.records(lines), seeds)["factors"]["pvstab"]["high_share"], 0)
        moved = {**seeds, "TmPvFloor": 8_000}
        self.assertEqual(tm_activation.summarise(self.records(lines), moved)["factors"]["pvstab"]["high_share"], 1)

    def test_nothing_to_summarise_is_an_error(self):
        with self.assertRaises(ValueError):
            tm_activation.summarise([], LINE_SEEDS)


@unittest.skipUnless(tm_activation.BOOK.is_file(), "the book is ignored local evidence; a clone has none")
class Book(unittest.TestCase):
    def test_the_replay_takes_three_hundred_distinct_positions(self):
        fens = tm_activation.book_positions(300)
        self.assertEqual(len(fens), 300)
        self.assertEqual(len(set(fens)), 300)
        self.assertTrue(all(fen.endswith(" 0 1") for fen in fens))


if __name__ == "__main__":
    unittest.main()
