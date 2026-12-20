"""Tests for endgame_game_audit.py, on games and tables made in memory."""

from __future__ import annotations

import importlib.util
import io
import pathlib
import unittest

import chess
import chess.pgn

ROOT = pathlib.Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location(
    "endgame_game_audit", ROOT / "tools" / "diag" / "endgame_game_audit.py"
)
assert SPEC and SPEC.loader
audit = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(audit)


class FakeTables:
    """WDL by position (the four FEN fields that define it); KeyError elsewhere.

    DTZ likewise, from `dtz`; a position without one has no DTZ table.
    """

    def __init__(self, values, dtz=None):
        self.values = values
        self.dtz = dtz or {}
        self.probes = 0

    def probe_wdl(self, board):
        self.probes += 1
        return self.values[board.epd()]

    def probe_dtz(self, board):
        return self.dtz[board.epd()]


def game_of(fen, moves, result, white="Us", black="Them", number="1"):
    pgn = (f'[Event "t"]\n[White "{white}"]\n[Black "{black}"]\n[Result "{result}"]\n'
           f'[GameNumber "{number}"]\n[SetUp "1"]\n[FEN "{fen}"]\n\n{moves} {result}\n')
    return chess.pgn.read_game(io.StringIO(pgn))


def epd_after(fen, *sans):
    board = chess.Board(fen)
    for san in sans:
        board.push_san(san)
    return board.epd()


# White: king e6, rook a1, pawn e5; Black: king e8, rook h8. Not a real verdict
# anywhere below: the fake tables say what the test needs.
START = "4k2r/8/4K3/4P3/8/8/8/R7 w - - 0 1"


class SignatureTests(unittest.TestCase):
    def test_stronger_side_first_whatever_the_colours(self):
        white_up = chess.Board("4k2r/8/4K3/4P3/8/8/8/R7 w - - 0 1")
        black_up = chess.Board("r7/8/8/8/4p3/4k3/8/4K2R w - - 0 1")
        self.assertEqual(audit.signature(white_up), ("KRP-KR", chess.WHITE))
        self.assertEqual(audit.signature(black_up), ("KRP-KR", chess.BLACK))

    def test_equal_material_names_white_and_bishop_before_knight(self):
        level = chess.Board("4k2r/4p3/8/8/8/8/4P3/R3K3 w - - 0 1")
        self.assertEqual(audit.signature(level), ("KRP-KRP", chess.WHITE))
        minors = chess.Board("4k1b1/8/8/8/8/8/8/1N2K3 w - - 0 1")
        self.assertEqual(audit.signature(minors), ("KB-KN", chess.BLACK))

    def test_ending_class_reads_bishop_colours(self):
        opposite = chess.Board("4kb2/4p3/8/8/8/8/4P3/4KB2 w - - 0 1")
        same = chess.Board("2b1k3/4p3/8/8/8/8/4P3/4KB2 w - - 0 1")
        self.assertEqual(audit.ending_class(opposite), "bishops, opposite colours")
        self.assertEqual(audit.ending_class(same), "bishops, one colour")
        self.assertEqual(audit.ending_class(chess.Board("4k3/4p3/8/8/8/8/4P3/4K3 w - - 0 1")), "pawns only")
        self.assertEqual(audit.ending_class(chess.Board("4k1b1/8/8/8/8/8/8/R3K3 w - - 0 1")), "R v B")
        self.assertIsNone(audit.ending_class(chess.Board("4k1br/8/8/8/8/8/8/R3K3 w - - 0 1")))


class AuditGameTests(unittest.TestCase):
    def test_a_move_that_gives_the_win_away_is_a_discard_of_the_mover(self):
        tables = FakeTables({
            chess.Board(START).epd(): 2,                 # White to move wins
            epd_after(START, "Ra7"): 0,                  # after it, Black to move draws
            epd_after(START, "Ra7", "Rh6+"): 0,
        })
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2"), tables)
        self.assertEqual(len(rec["events"]), 1)
        event = rec["events"][0]
        self.assertEqual((event["engine"], event["family"], event["kind"], event["half_points"]),
                         ("Us", "KRP-KR", "WD", 1))
        self.assertEqual(event["move"], "a1a7")
        self.assertEqual(event["fen"], START)
        self.assertIsNone(rec["undropped"])
        self.assertEqual(rec["families"]["KRP-KR"]["entry"], 1)
        self.assertEqual(rec["families"]["KRP-KR"]["plies"], 3)
        self.assertEqual(rec["classes"], {"R v R": 3})

    def test_a_kept_win_is_no_discard_and_a_cursed_win_is_a_draw(self):
        kept = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): -2,
            epd_after(START, "Ra7", "Rh6+"): 2,
        })
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1-0"), kept)
        self.assertEqual(rec["events"], [])
        cursed = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): -1,                 # a blessed loss: a draw
            epd_after(START, "Ra7", "Rh6+"): 1,
        })
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2"), cursed)
        self.assertEqual([e["kind"] for e in rec["events"]], ["WD"])

    def test_the_defender_losing_a_draw_is_charged_to_the_defender(self):
        tables = FakeTables({
            chess.Board(START).epd(): 0,
            epd_after(START, "Ra7"): 0,
            epd_after(START, "Ra7", "Rh6+"): 2,          # Black's move lost it
        })
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1-0"), tables)
        self.assertEqual([(e["engine"], e["kind"], e["half_points"]) for e in rec["events"]],
                         [("Them", "DL", 1)])

    def test_a_draw_with_the_win_still_on_the_board_is_undropped(self):
        tables = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): -2,
            epd_after(START, "Ra7", "Rh6+"): 2,
        })
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2"), tables)
        self.assertEqual(rec["events"], [])
        self.assertEqual((rec["undropped"]["family"], rec["undropped"]["engine"]), ("KRP-KR", "Us"))

    def test_positions_without_a_table_have_occurrence_and_no_verdict(self):
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2"), FakeTables({}))
        self.assertEqual(rec["events"], [])
        self.assertIsNone(rec["families"]["KRP-KR"]["entry"])
        big = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1"
        tables = FakeTables({})
        rec = audit.audit_game(game_of(big, "1. e4 e5", "1/2-1/2"), tables)
        self.assertEqual((rec["families"], rec["classes"], tables.probes), ({}, {}, 0))

    def test_a_position_whose_own_table_is_missing_has_no_verdict(self):
        class Installed(FakeTables):
            wdl = {"KRvKR": None}           # what python-chess keys its tables by

        position = chess.Board(START)       # KRPvKR: a probe could answer by a capture
        tables = Installed({position.epd(): 2})
        self.assertIsNone(audit.probe(position, tables))
        self.assertEqual(tables.probes, 0)
        Installed.wdl = {"KRPvKR": None}
        self.assertEqual(audit.probe(position, tables), 1)

    def test_the_move_that_lets_the_counter_run_out_is_the_discard(self):
        late = START.replace(" 0 1", " 60 70")
        after = epd_after(late, "Ra7")
        values = {chess.Board(late).epd(): 2, after: -2}
        # 39 plies to a pawn move or a capture, 60 played: still a win.
        # After the move 40 are needed with 61 played: it has run out.
        ran_out = FakeTables(values, dtz={chess.Board(late).epd(): 39, after: -40})
        rec = audit.audit_game(game_of(late, "70. Ra7", "1/2-1/2"), ran_out)
        self.assertEqual([(e["engine"], e["kind"], e["half_points"]) for e in rec["events"]],
                         [("Us", "WD", 1)])
        self.assertIsNone(rec["undropped"])
        in_time = FakeTables(values, dtz={chess.Board(late).epd(): 39, after: -38})
        rec = audit.audit_game(game_of(late, "70. Ra7", "1/2-1/2"), in_time)
        self.assertEqual(rec["events"], [])
        self.assertEqual(rec["undropped"]["engine"], "Us")

    def test_a_move_on_the_counters_last_ply_gives_nothing_away(self):
        last = START.replace(" 0 1", " 99 90")
        after = epd_after(last, "Ra7")
        # The table calls the move a draw thrown to a loss; the game is over.
        tables = FakeTables({chess.Board(last).epd(): 0, after: 2}, dtz={after: 1})
        rec = audit.audit_game(game_of(last, "90. Ra7", "1/2-1/2"), tables)
        self.assertEqual(rec["events"], [])
        self.assertIsNone(rec["undropped"])
        # Without the counter the same move is a discard.
        early = FakeTables({chess.Board(START).epd(): 0, epd_after(START, "Ra7"): 2}, dtz={after: 1})
        rec = audit.audit_game(game_of(START, "1. Ra7", "1/2-1/2"), early)
        self.assertEqual([(e["engine"], e["kind"]) for e in rec["events"]], [("Us", "DL")])

    def test_entry_and_exported_verdicts_ignore_the_counter(self):
        late = START.replace(" 0 1", " 80 70")
        tables = FakeTables({chess.Board(late).epd(): 2}, dtz={chess.Board(late).epd(): 39})
        rec = audit.audit_game(game_of(late, "", "1/2-1/2"), tables, keep_positions=True)
        self.assertEqual(rec["families"]["KRP-KR"]["entry"], 1)
        self.assertEqual(rec["positions"][0][1], 1.0)
        self.assertEqual(rec["first_verdict"], 1)
        self.assertIsNone(rec["undropped"])

    def test_checkmate_needs_no_table(self):
        fen = "7k/8/5K2/8/8/8/8/R7 w - - 0 1"
        mating = "7k/8/6K1/8/8/8/8/R7 w - - 0 1"
        tables = FakeTables({chess.Board(mating).epd(): 2})
        rec = audit.audit_game(game_of(mating, "1. Ra8#", "1-0"), tables)
        self.assertEqual(rec["events"], [])
        self.assertEqual(tables.probes, 1)
        self.assertEqual(audit.signature(chess.Board(fen))[0], "KR-K")


class SummaryTests(unittest.TestCase):
    def records(self):
        thrown = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): 0,
            epd_after(START, "Ra7", "Rh6+"): 0,
        })
        kept = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): -2,
            epd_after(START, "Ra7", "Rh6+"): 2,
        })
        return [
            audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2", number="1"), thrown),
            audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1-0", number="2"), kept),
            audit.audit_game(game_of(START, "1. Ra7 Rh6+", "*", number="3"), kept),
        ]

    def test_a_family_is_counted_once_a_game_and_discards_by_engine(self):
        report = audit.summarize(self.records())
        self.assertEqual((report["games"], report["games_reaching"]), (2, 2))
        row = report["families"]["KRP-KR"]
        self.assertEqual((row["games"], row["plies"], row["max_game_plies"]), (2, 6, 3))
        self.assertEqual(row["entry"], {"win": 2})
        self.assertEqual(row["entry_results"]["win"], {"D": 1, "W": 1})
        self.assertEqual(row["discards"], {"Us": {"WD": 1, "half_points": 1}})
        self.assertEqual(report["engines"]["Us"], {"games": 2, "games_with_verdict": 2, "net_half_points": 1,
                                                   "discards": 1, "half_points": 1})
        self.assertEqual(report["engines"]["Them"], {"games": 2, "games_with_verdict": 2})
        self.assertEqual(report["classes"]["R v R"], {"games": 2, "plies": 6})

    def test_the_net_charges_the_side_whose_result_fell_short_of_the_first_verdict(self):
        lost = FakeTables({
            chess.Board(START).epd(): 0,                 # a draw at the first verdict
            epd_after(START, "Ra7"): 0,
            epd_after(START, "Ra7", "Rh6+"): 2,
        })
        report = audit.summarize([audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1-0"), lost)])
        self.assertEqual(report["engines"]["Them"]["net_half_points"], 1)
        self.assertNotIn("net_half_points", report["engines"]["Us"])

    def test_positions_are_kept_only_on_request_with_white_verdicts_and_loud_marks(self):
        tables = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): -2,
            epd_after(START, "Ra7", "Rh6+"): 2,
        })
        game = game_of(START, "1. Ra7 Rh6+", "1-0")
        self.assertEqual(audit.audit_game(game, tables)["positions"], [])
        rows = audit.audit_game(game, tables, keep_positions=True)["positions"]
        self.assertEqual([(r[1], r[2], r[3], r[4], r[6]) for r in rows],
                         [(1.0, "KRP-KR", "w", 0, 0), (1.0, "KRP-KR", "w", 0, 1), (1.0, "KRP-KR", "w", 1, 2)])
        self.assertEqual(rows[0][0], START)

    def test_the_report_does_not_depend_on_the_order_of_games(self):
        records = self.records()
        self.assertEqual(audit.summarize(records), audit.summarize(list(reversed(records))))

    def test_positions_to_move_are_counted_by_engine_and_verdict(self):
        report = audit.summarize(self.records())
        # Game 1: White moves from a win, Black from a draw. Game 2: White
        # moves from a win, Black from a loss, which holds nothing to discard.
        self.assertEqual(report["families"]["KRP-KR"]["to_move"],
                         {"Us": {"win": 2, "draw": 0}, "Them": {"win": 0, "draw": 1}})


class SwapTests(unittest.TestCase):
    def thrown(self, number, white="Cand", black="Base"):
        tables = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): 0,
            epd_after(START, "Ra7", "Rh6+"): 0,
        })
        return audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2", white, black, str(number)), tables)

    def test_the_probability_is_exact(self):
        self.assertEqual(audit.swap_probability([]), 1.0)
        self.assertEqual(audit.swap_probability([1, 1, 1, 1, 1]), 1 / 32)
        # +-1 +-1 +-2 gives 4, 2, 2, 0, 0, -2, -2, -4: three of eight reach 2.
        self.assertEqual(audit.swap_probability([1, -1, 2]), 3 / 8)
        # A game where both discard the same holds no margin.
        self.assertEqual(audit.swap_probability([0, 0, 1]), 1 / 2)
        # +-3 +-1 gives 4, 2, -2, -4: two of four reach 2, three of four reach -1.
        self.assertEqual(audit.swap_probability([3, -1]), 1 / 2)
        self.assertEqual(audit.swap_probability([-2, 1]), 3 / 4)

    def test_five_games_one_way_are_flagged_and_four_are_not(self):
        four = audit.summarize([self.thrown(n) for n in range(4)], candidate="Cand")
        self.assertEqual(four["families"]["KRP-KR"]["swap"],
                         {"engine": "Cand", "margin": 4, "games": 4, "probability": 1 / 16})
        self.assertEqual(four["flagged"], [])
        five = audit.summarize([self.thrown(n) for n in range(5)], candidate="Cand")
        self.assertEqual(five["families"]["KRP-KR"]["swap"]["probability"], 1 / 32)
        self.assertEqual(five["flagged"], ["KRP-KR"])

    def test_a_family_the_base_is_behind_in_is_not_the_candidates_flag(self):
        records = [self.thrown(n, white="Base", black="Cand") for n in range(5)]
        self.assertEqual(audit.summarize(records, candidate="Cand")["flagged"], [])
        self.assertEqual(audit.summarize(records)["flagged"], ["KRP-KR"])
        self.assertEqual(audit.summarize(records, candidate="Base")["flagged"], ["KRP-KR"])

    def test_a_line_can_be_moved_and_a_level_family_has_no_swap(self):
        records = [self.thrown(n) for n in range(4)]
        self.assertEqual(audit.summarize(records, candidate="Cand", swap_line=0.1)["flagged"], ["KRP-KR"])
        level = [self.thrown(1), self.thrown(2, white="Base", black="Cand")]
        self.assertIsNone(audit.summarize(level)["families"]["KRP-KR"]["swap"])

    def test_discards_in_one_game_are_one_margin(self):
        # Three half points thrown in a single game: one game's margin, not three events.
        tables = FakeTables({
            chess.Board(START).epd(): 2,
            epd_after(START, "Ra7"): 2,                  # the win handed to Black: two half points
            epd_after(START, "Ra7", "Rh6+"): 0,          # and Black gives one back
        })
        rec = audit.audit_game(game_of(START, "1. Ra7 Rh6+", "1/2-1/2", "Cand", "Base"), tables)
        self.assertEqual([(e["engine"], e["kind"], e["half_points"]) for e in rec["events"]],
                         [("Cand", "WL", 2), ("Base", "WD", 1)])
        swap = audit.summarize([rec], candidate="Cand")["families"]["KRP-KR"]["swap"]
        self.assertEqual(swap, {"engine": "Cand", "margin": 1, "games": 1, "probability": 1 / 2})


if __name__ == "__main__":
    unittest.main()
