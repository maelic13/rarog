"""What tools/openings.py keeps and what it leaves out, with an engine of a page.

    python tools/diag/test_openings.py

The stand-in scores a position by the CRC of its FEN and by how many searches it
has made since `ucinewgame`, so a book shows whether the engine was made to forget.
"""

from __future__ import annotations

import contextlib
import io
import json
import pathlib
import random
import sys
import tempfile
import textwrap
import unittest
import zlib

import chess

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import openings  # noqa: E402
from harness import Refused, sha256  # noqa: E402
from openings import Plies, RandomBook, SampleBook, Search, Source  # noqa: E402

STUB = textwrap.dedent('''
    import sys, zlib
    searches, fen = 0, ""
    for line in sys.stdin:
        words = line.split()
        if words[0] == "uci":
            print("id name Stand-in 1\\nuciok")
        elif words[0] == "isready":
            print("readyok")
        elif words[0] == "ucinewgame":
            searches = 0
        elif words[0] == "position":
            fen = " ".join(words[2:6])
        elif words[0] == "go":
            score = zlib.crc32(fen.encode()) % 401 - 200 + searches % 3
            searches += 1
            shown = f"mate {score}" if score % 10 == 7 else f"cp {score}"
            print(f"info depth 1 score cp 0 nodes 9\\ninfo depth 2 score {shown} nodes 90")
            print(f"info depth 3 score cp 0 upperbound nodes 99\\nbestmove 0000")
        sys.stdout.flush()
''')


def scored(key: str, before: int) -> int | None:
    """What the stand-in should be read as saying after `before` searches."""
    score = zlib.crc32(key.encode()) % 401 - 200 + before % 3
    return None if score % 10 == 7 else score


def game_text(moves: list[chess.Move], tags: str = "") -> str:
    board = chess.Board()
    return f'[Event "test"]\n[Result "*"]\n{tags}\n{board.variation_san(moves)} *\n\n' if moves else (
        f'[Event "test"]\n[Result "*"]\n{tags}\n*\n\n')


def random_moves(seed: int, plies: int) -> list[chess.Move]:
    chance, board = random.Random(seed), chess.Board()
    for _ in range(plies):
        board.push(chance.choice(list(board.legal_moves)))
    return list(board.move_stack)


def keys_of(moves: list[chess.Move]) -> list[str]:
    """The position after each number of plies, by a FEN's first four fields."""
    board, keys = chess.Board(), []
    for move in [*moves, None]:
        keys.append(" ".join(board.fen().split()[:4]))
        if move:
            board.push(move)
    return keys


class Folder(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.root = pathlib.Path(cls.folder.name)
        cls.stub = cls.root / "stub.py"
        cls.stub.write_text(STUB, encoding="utf-8")
        cls.search = Search((sys.executable, str(cls.stub)), 50, 1, 60)

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()


class RandomOpenings(Folder):
    def test_the_book_is_the_seeds_alone(self):
        want = RandomBook(100, 7, Plies(2, 5), self.search, 5000)
        lines, counts = openings.random_book(want, 1)
        self.assertEqual((lines, counts), openings.random_book(want, 3))
        # The same book, filled here by the rule.
        kept, seen, repeated, outside = [], set(), 0, 0
        for number in range(counts["tried"]):
            key = " ".join(openings.random_opening(7, number, want.plies).fen().split()[:4])
            score = scored(key, number % openings.CANDIDATES_A_TASK)
            if key in seen:
                repeated += 1
            elif score is None or abs(score) > 60:
                outside += 1
            else:
                kept.append(key)
            seen.add(key)
        self.assertEqual(kept, lines)
        self.assertEqual((repeated, outside), (counts["repeated"], counts["out_of_band"]))
        self.assertGreater(repeated, 0)

    def test_the_range_of_plies(self):
        boards = [openings.random_opening(1, number, Plies(8, 12)) for number in range(200)]
        self.assertEqual({len(board.move_stack) for board in boards}, set(range(8, 13)))
        # Each number has a stream of its own.
        self.assertGreater(len({board.fen() for board in boards}), 190)

    def test_a_band_nothing_enters_ends(self):
        never = Search(self.search.command, 50, 1, -1)
        with self.assertRaisesRegex(Refused, "0 of 5 positions after 70 candidates"):
            openings.random_book(RandomBook(5, 7, Plies(8, 12), never, 70), 1)

    def test_the_end_of_a_game_is_not_an_opening(self):
        mate = chess.Board()
        for san in ("f3", "e5", "g4", "Qh4#"):
            mate.push_san(san)
        self.assertEqual(openings.candidate(mate), openings.Candidate(None, "game_over"))

    def test_an_engine_that_dies_is_said(self):
        dead = Search((sys.executable, "-c", "print('id name x')"), 50, 1, 60)
        with self.assertRaisesRegex(Refused, "went away"):
            openings.random_book(RandomBook(5, 7, Plies(8, 12), dead, 70), 1)


class SampledPositions(Folder):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.games = {number: random_moves(number, 30) for number in range(60)}
        cls.first, cls.second = cls.root / "first.pgn", cls.root / "second.pgn"
        # A byte order mark, a variation, and games that cannot give a start.
        broken = game_text(random_moves(900, 20)).replace("5. ", "5. Kxe8 ", 1)
        variation = game_text(cls.games[0]).replace("2. ", "(1. a3 {[%csl Rc4]} a6) 2. ", 1)
        cls.first.write_text("\ufeff" + variation + "".join(game_text(cls.games[n]) for n in range(1, 40)) + broken
                             + game_text(random_moves(901, 9)) + game_text([], '[FEN "4k3/8/8/8/8/8/8/4K2R w K - 0 1"]\n'),
                             encoding="utf-8")
        # The second file repeats ten games of the first.
        cls.second.write_text("".join(game_text(cls.games[n]) for n in range(30, 60)), encoding="utf-8")
        cls.sources = [Source.read(cls.first), Source.read(cls.second)]

    def test_one_position_a_game_inside_the_range(self):
        want = SampleBook(68, 3, Plies(10, 20), None, [40, 28])
        lines, counts = openings.sample_book(want, self.sources, 1)
        self.assertEqual((lines, counts), openings.sample_book(want, self.sources, 3))
        self.assertEqual(([count["kept"] for count in counts], len(set(lines))), ([40, 28], 68))
        self.assertEqual({name: counts[0][name] for name in ("unreadable", "short", "set_up")},
                         {"unreadable": 1, "short": 1, "set_up": 1})
        by_game = {number: [key in lines for key in keys_of(moves)] for number, moves in self.games.items()}
        for number, held in by_game.items():
            with self.subTest(game=number):
                self.assertFalse(any(held[:10] + held[21:]))
                self.assertLessEqual(sum(held), 1 + (30 <= number < 40))

    def test_the_shares(self):
        _, counts = openings.sample_book(SampleBook(20, 3, Plies(10, 20), None, [1, 3]), self.sources, 1)
        self.assertEqual([count["kept"] for count in counts], [5, 15])
        _, counts = openings.sample_book(SampleBook(24, 3, Plies(10, 20), None, None), self.sources, 1)
        self.assertEqual([count["kept"] for count in counts], [14, 10])  # 43 games and 30
        with self.assertRaisesRegex(Refused, "first.pgn cannot give its share: 40 of 41"):
            openings.sample_book(SampleBook(42, 3, Plies(10, 20), None, [41, 1]), self.sources, 1)

    def test_the_files(self):
        out = self.root / "book.epd"
        with contextlib.redirect_stdout(io.StringIO()):
            openings.main(["sample", str(self.first), str(self.second), "--count", "20", "--seed", "3",
                           "--plies", "10", "20", "--jobs", "1", "--out", str(out)])
        lines = out.read_bytes().decode("ascii").split("\n")
        self.assertEqual((len(lines), lines[-1]), (21, ""))
        record = json.loads(out.with_suffix(".manifest.json").read_text(encoding="utf-8"))
        self.assertEqual((record["seed"], record["plies"], record["book"]["sha256"]), (3, [10, 20], sha256(out)))
        self.assertEqual([(source["sha256"], source["games"]) for source in record["sources"]],
                         [(sha256(self.first), 43), (sha256(self.second), 30)])
        with self.assertRaisesRegex(Refused, "needs --engine, --nodes and --band"):
            openings.main(["sample", str(self.first), "--count", "20", "--seed", "3", "--plies", "10", "20",
                           "--band", "50", "--out", str(self.root / "other.epd")])

    def test_the_band(self):
        lines, counts = openings.sample_book(SampleBook(10, 3, Plies(10, 20), self.search, None), self.sources, 1)
        self.assertTrue(all(any(self.search.inside(scored(key, before)) for before in range(3)) for key in lines))
        self.assertGreater(sum(count["out_of_band"] for count in counts), 0)


if __name__ == "__main__":
    unittest.main()
