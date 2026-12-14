"""Tests for tb_activation.py: the clock it holds a move to, and what it reports.

The clock's expected values are the reference table of the engine's own test
(`src/search/timeman/tests.rs`), read from there, and the parameters are read
from `src/search/params.rs`: a clock changed in the engine and not here fails.
"""

import pathlib
import re
import sys
import tempfile
import unittest

import chess
import chess.syzygy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import tb_activation

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIXTURE_TABLES = ROOT / "tests" / "fixtures" / "syzygy"


def reference_games():
    """(name, Move Overhead, ponder, rows) for each game of the engine's table
    that runs on a clock; nodes-as-time games are left out."""
    text = (ROOT / "src" / "search" / "timeman" / "tests.rs").read_text(encoding="utf-8")
    table = text[text.index("fn games()"):text.index("fn the_bounds_equal_the_reference")]
    table = re.sub(r"\s+", "", table).replace("_", "")
    games = []
    for name, options, rows in re.findall(
            r'\("([^"]+)",(DEFAULT|options\([^)]*\)),vec!\[(.*?)\],?\)(?=,\(|,?\]\})', table):
        nodestime, overhead, ponder = ("0", "10", "false") if options == "DEFAULT" else \
            re.fullmatch(r"options\((\d+),(\d+),(\w+),?\)", options).groups()
        if nodestime != "0":
            continue
        moves = re.findall(
            r"go\((W|B),(\d+),\[(\d+),(\d+)\],\[(\d+),(\d+)\],(\d+),(\d+),(\w+),(\w+),(\d+),?\)", rows)
        games.append((name, int(overhead), ponder == "true", moves))
    return games


class ClockTests(unittest.TestCase):
    def test_the_bounds_are_the_engines_on_its_own_table(self):
        rows = kinds = 0
        for name, overhead, ponder, moves in reference_games():
            adjust = None
            for us, ply, white, black, winc, binc, togo, _, optimum, maximum, _ in moves:
                ours, theirs, inc = (white, black, winc) if us == "W" else (black, white, binc)
                if optimum == "NB":
                    continue
                with self.subTest(game=name, ply=ply):
                    opt, most, adjust = tb_activation.bounds_ms(
                        int(ours), int(inc), int(theirs), int(ply), int(togo), adjust, overhead)
                    self.assertEqual((opt + (opt // 4 if ponder else 0), most), (int(optimum), int(maximum)))
                rows += 1
                kinds |= (1 if togo == "0" else 2) | (4 if adjust is None else 8)
        # Sudden death and moves to go both, so a parser that lost rows shows.
        self.assertGreaterEqual(rows, 19)
        self.assertEqual(kinds & 3, 3)

    def test_the_adjustment_is_the_games_first(self):
        _, _, first = tb_activation.bounds_ms(60000, 600, 60000, 0, 0, None)
        self.assertEqual(tb_activation.bounds_ms(1000, 600, 1000, 2, 0, first)[2], first)

    def test_a_missing_parameter_is_refused(self):
        text = tb_activation.PARAMS_RS.read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "params.rs"
            path.write_text(text.replace("tm_max_time_share =", "tm_other ="), encoding="utf-8")
            with self.assertRaises(SystemExit):
                tb_activation.clock_parameters(path)


def game(result, termination, moves, fen="4k3/8/8/8/8/8/8/3QK3 w - - 0 1"):
    return (f'[White "own"]\n[Black "other"]\n[Result "{result}"]\n[FEN "{fen}"]\n[SetUp "1"]\n'
            f'[Termination "{termination}"]\n\n{moves} {result}\n\n')


class ReportTests(unittest.TestCase):
    def analyse(self, pgn, own=frozenset({"own"}), base=3000):
        with tempfile.TemporaryDirectory() as tmp:
            (pathlib.Path(tmp) / "games.pgn").write_text(pgn, encoding="utf-8")
            with chess.syzygy.open_tablebase(str(FIXTURE_TABLES)) as tables:
                return tb_activation.analyse(pathlib.Path(tmp), tables, base, 30, 10, set(own))

    def test_a_clean_win_not_won_is_named(self):
        moves = "1. Qd2 {s=20000 d=9 t=20ms h=-1ms n=900} Ke7 {s=-20000 d=9 t=15ms h=0ms n=900}"
        own = self.analyse(game("1/2-1/2", "threefold", moves))["sides"]["own"]
        self.assertEqual((own["tb_root_moves"], own["won_positions_games"]), (1, 1))
        self.assertEqual(len(own["unconverted_games"]), 1)
        won = self.analyse(game("1-0", "checkmate", moves))["sides"]["own"]
        self.assertEqual((won["won_positions_converted"], won["unconverted_games"]), (1, []))

    def test_the_maximum_holds_only_the_side_with_this_clock(self):
        _, maximum, _ = tb_activation.bounds_ms(3000, 30, 3000, 0, 0, None)
        for spent, flagged in ((maximum + 6, 0), (maximum + 7, 1)):
            moves = f"1. Qd2 {{t={spent}ms}} Ke7 {{t=2500ms}}"
            sides = self.analyse(game("1-0", "checkmate", moves))["sides"]
            self.assertEqual(len(sides["own"]["past_maximum_tb"]), flagged)
            self.assertEqual(sides["other"]["past_maximum_tb"], [])

    def test_a_move_longer_than_its_clock_is_reported(self):
        moves = "1. Qd2 {t=20ms} Ke7 {t=215ms}"
        sides = self.analyse(game("1-0", "time forfeit", moves), base=200)["sides"]
        self.assertEqual([m["spent"] for m in sides["other"]["past_clock"]], [215])
        self.assertEqual((sides["other"]["lowest_clock_ms"], sides["own"]["lowest_clock_ms"]), (0, 180))

    def test_a_move_without_its_time_is_refused(self):
        with self.assertRaises(SystemExit):
            self.analyse(game("1-0", "checkmate", "1. Qd2 {s=20000 d=9} Ke7 {t=1ms}"))

    def test_an_unknown_side_is_refused(self):
        with self.assertRaises(SystemExit):
            self.analyse(game("1-0", "checkmate", "1. Qd2 {t=1ms} Ke7 {t=1ms}"), own={"nobody"})


if __name__ == "__main__":
    unittest.main()
