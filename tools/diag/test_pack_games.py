"""What tools/pack_games.py writes, byte for byte, and what it refuses.

    python tools/diag/test_pack_games.py

The expected bytes are written out from the format's own source, which the tool's
docstring cites, and not computed by the tool.
"""

from __future__ import annotations

import contextlib
import io
import json
import pathlib
import sys
import tempfile
import unittest
from collections import Counter
from unittest import mock

import chess

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import pack_games  # noqa: E402
from harness import Refused, sha256  # noqa: E402
from pack_games import Fault, Labels, decode_game, extract, pack_game  # noqa: E402

EXACT, PRINTED = Labels(8000, False), Labels(8000, True)
A1, B1, E1, G1, H1, A8, E8, H8 = 0, 1, 4, 6, 7, 56, 60, 63


def game_text(moves: str, result: str, fen: str = chess.STARTING_FEN, notes: list[str] | None = None,
              budget: int = 8000, shown: str | None = None) -> str:
    """A game as the runner writes it; a ply's note is its score and nodes."""
    sans = moves.split()
    notes = notes or ["s=0 n=7000"] * len(sans)
    body = " ".join(f"{san} {{{note.split()[0]} d=9 t=8ms h=1ms {note.split()[1]}}}" for san, note in zip(sans, notes))
    return (f'[Event "test"]\n[Result "{result}"]\n[Termination "normal"]\n[SetUp "1"]\n[FEN "{fen}"]\n'
            f'[WhiteNodeBudget "{budget}"]\n[BlackNodeBudget "{budget}"]\n\n{body} {shown or result}\n\n')


def words(packed: bytes) -> list[tuple[int, int]]:
    """The plies' moves and scores."""
    return [(int.from_bytes(packed[at:at + 2], "little"), int.from_bytes(packed[at + 2:at + 4], "little", signed=True))
            for at in range(32, len(packed) - 4, 4)]


class TheBytes(unittest.TestCase):
    def test_a_whole_game(self):
        packed, _, _ = pack_game(game_text("e4 e5", "1-0", notes=["s=25 n=7456", "s=-30 n=7001"]), EXACT)
        self.assertEqual(packed.hex(" ", 4), " ".join((
            "ffff0000 0000ffff",                    # the men, a1 the lowest bit
            "16422561 00000000 88888888 9ecaade9",  # rooks that may castle are 6
            "40000100 00000200",                    # White to move, no square, clocks 0 and 1, White won
            "0c071900", "34091e00",                 # e2e4 +25; e7e5, -30 for Black
            "00000000")))

    def test_rights_square_and_clocks_of_a_start(self):
        # Only White's queen's rook and Black's king's rook may castle, and
        # Black may take on e3; the fullmove number is over a byte.
        fen = "r3k2r/8/8/8/3pP3/8/8/R3K2R b Qk e3 0 300"
        packed, _, _ = pack_game(game_text("Kd7", "0-1", fen), EXACT)
        self.assertEqual(packed[8:12], bytes((0x56, 0x83, 0xB0, 0xED)))
        self.assertEqual(packed[24:32], bytes((0x80 | 20, 0, 0x2C, 0x01, 0, 0, 0, 0)))
        # The square is written only where the capture is legal, as the split's key has it.
        packed, _, _ = pack_game(game_text("Kd7", "0-1", fen.replace("3pP3", "4P3")), EXACT)
        self.assertEqual(packed[24], 0x80 | 64)

    def test_special_moves(self):
        castles = "r3k2r/8/8/8/8/8/8/R3K2R {} KQkq - 0 1"
        cases = [
            (castles.format("w"), "O-O", E1 | H1 << 6 | 0x8000), (castles.format("w"), "O-O-O", E1 | A1 << 6 | 0x8000),
            (castles.format("b"), "O-O", E8 | H8 << 6 | 0x8000), (castles.format("b"), "O-O-O", E8 | A8 << 6 | 0x8000),
            ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", "exd6", 36 | 43 << 6 | 0x4000),
            ("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", "dxe3", 27 | 20 << 6 | 0x4000)]
        for index, piece in enumerate("NBRQ"):
            cases += [("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", f"a8={piece}", 48 | A8 << 6 | 0xC000 | index << 12),
                      ("4k3/8/8/8/8/8/p7/1N2K3 b - - 0 1", f"axb1={piece}", 8 | B1 << 6 | 0xC000 | index << 12)]
        for fen, san, expected in cases:
            with self.subTest(fen=fen, san=san):
                packed, _, _ = pack_game(game_text(san, "1-0", fen), EXACT)
                self.assertEqual(words(packed)[0][0], expected)
                start, plies, _ = decode_game(packed)
                self.assertEqual(start.fen(), fen)
                self.assertEqual(plies[0].move, chess.Board(fen).parse_san(san))

    def test_scores(self):
        cases = [("s=25 n=7999", 25, -25), ("s=#5 n=100", 32762, -32762), ("s=#-4 n=100", -32763, 32763),
                 ("s=-20000 n=9", -20000, 20000), ("s=25 n=8000", -32768, -32768), ("s=#5 n=8017", -32768, -32768)]
        for note, white, black in cases:
            with self.subTest(note=note):
                packed, _, tally = pack_game(game_text("e4 e5", "1-0", notes=[note, note]), EXACT)
                self.assertEqual([score for _, score in words(packed)], [white, black])
                self.assertEqual(tally.counts["plies_at_cap"], 2 * (white == -32768))
        packed, _, _ = pack_game(game_text("e4 e5", "1-0", notes=["s=25 n=8000", "s=25 n=8000"]), PRINTED)
        self.assertEqual([score for _, score in words(packed)], [25, -25])

    def test_results_and_ends(self):
        for moves, result, code, end in (("f3 e5 g4 Qh4#", "0-1", 0, "Checkmate"),
                                         ("Nf3 Nf6 Ng1 Ng8 Nf3 Nf6 Ng1 Ng8", "1/2-1/2", 1, "Threefold")):
            packed, _, tally = pack_game(game_text(moves, result), EXACT)
            self.assertEqual((packed[30], tally.ends), (code, Counter([end])))


class TheFaults(unittest.TestCase):
    def test_a_game_that_is_not_whole(self):
        good = game_text("e4 e5", "1-0")
        cases = {
            "no result": good.replace("1-0", "*"),
            "no result: ''": good.replace('[Result "1-0"]\n', ""),
            "the moves end in": game_text("e4 e5", "1-0", shown="0-1"),
            "ply 1 has no score": good.replace("e4 {s=0 d=9 t=8ms h=1ms n=7000}", "e4"),
            "ply 2 has no score": good.replace("e5 {s=0 d=9 t=8ms h=1ms n=7000}", "e5"),
            "without its score or nodes": good.replace(" n=7000", "", 1),
            "belongs to no move": good.replace("e5 ", "e?5 "),
            "illegal san": good.replace("e5 ", "e4 "),
            "text after": good.replace(" e5", "\n\ne5"),
            "node budget": game_text("e4 e5", "1-0", budget=8001),
            "no search prints": game_text("e4", "1-0", notes=["s=20001 n=1"]),
            "cannot hold": game_text("e4", "1-0", notes=["s=#0 n=1"]),
            "not a start": game_text("Kd1", "1-0", "8/8/8/8/8/8/8/4K3 w - - 0 1"),
        }
        pack_game(good, EXACT)
        for reason, text in cases.items():
            with self.subTest(reason=reason), self.assertRaisesRegex(Fault, reason.replace("?", r"\?")):
                pack_game(text, EXACT)


class TheSplit(unittest.TestCase):
    def test_it_is_the_corpus_function(self):
        # Starts whose split was read from tools/texel/extract.py on 2026-12-28.
        known = {"4k3/8/8/8/8/8/1P6/4K3 w - - 0 1": "train", "4k3/8/8/8/8/8/3P4/4K3 b - - 0 1": "validation",
                 "4k3/8/8/8/8/8/8/N3K3 w - - 7 9": "test"}
        for fen, name in known.items():
            _, split, tally = pack_game(game_text("Kd7" if " b " in fen else "Ke2", "1-0", fen), EXACT)
            self.assertEqual((extract.split_for_key(" ".join(fen.split()[:4]), 5, 5), tally.splits), (name, Counter([name])))
            self.assertEqual(split, {"train": 0, "validation": 1, "test": 2}[name])


class TheFiles(unittest.TestCase):
    """The commands, on a file of enough games to need several tasks."""

    GAMES = 600

    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.root = pathlib.Path(cls.folder.name)
        cls.games = cls.root / "games.pgn"
        texts = []
        for number in range(cls.GAMES):
            # A different fullmove number tells the games apart.
            fen = f"r3k2r/1p6/8/8/8/8/6P1/R3K2R w KQkq - 0 {number + 1}"
            texts.append(game_text("O-O O-O-O g4 b5", "1/2-1/2", fen, [f"s={number} n=7000", "s=1 n=9000", "s=#3 n=5",
                                                                       "s=2 n=7999"]))
        cls.games.write_text("".join(texts), encoding="utf-8", newline="\n")
        cls.describe()
        cls.pack = cls.root / "one.vf"
        cls.run_tool("pack", cls.games, "--out", cls.pack, "--jobs", 1)

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    @classmethod
    def describe(cls, path: pathlib.Path | None = None, games: int = GAMES):
        path = path or cls.games
        path.with_suffix(".manifest.json").write_text(json.dumps({
            "schema": "colosseum-datagen-v1", "games": games, "nodes_per_move": 8000,
            "engine": {"sha256": "AB", "git_sha": pack_games.git("rev-parse", "HEAD").strip(), "git_dirty": False,
                       "bench_nodes": 1},
            "terminations": {"MaxMoves": games}, "output": {"sha256": sha256(path)}}), encoding="utf-8")

    @staticmethod
    def run_tool(*args) -> str:
        with contextlib.redirect_stdout(io.StringIO()) as shown:
            pack_games.main([str(arg) for arg in args])
        return shown.getvalue()

    def test_the_workers_do_not_show(self):
        other = self.root / "three.vf"
        self.run_tool("pack", self.games, "--out", other, "--jobs", 3)
        for one, three in zip((self.pack, *pack_games.sidecars(self.pack)), (other, *pack_games.sidecars(other))):
            self.assertEqual(one.read_bytes().replace(b"one.", b""), three.read_bytes().replace(b"three.", b""))
        # In the file's order: the first ply of game n scores n - 1.
        data = self.pack.read_bytes()
        self.assertEqual([int.from_bytes(data[at + 34:at + 36], "little") for at in range(0, len(data), 52)],
                         list(range(self.GAMES)))

    def test_the_manifest(self):
        record = json.loads(pack_games.sidecars(self.pack)[1].read_text(encoding="utf-8"))
        self.assertEqual({key: record["counts"][key] for key in ("games", "plies", "results", "mate_scores", "plies_at_cap")},
                         {"games": 600, "plies": 2400, "results": {"1-0": 0, "1/2-1/2": 600, "0-1": 0},
                          "mate_scores": 600, "plies_at_cap": 600})
        self.assertEqual(record["labels"]["reserved_plies"], 600)
        self.assertEqual(record["limits"], {"hard_nodes": 8000, "soft_nodes": None})
        source = pack_games.git("show", "HEAD:src/search/params.rs")
        for name, constant in (("material_divisor", "eval_material_div"), ("rule50_divisor", "eval_rule50_div"),
                               ("pawn", "eval_material_pawn")):
            self.assertIn(f"{constant} = {record['constants']['search_scaling'][name]},", source)

    def test_verify_finds_a_changed_pack(self):
        self.assertIn("600 games, 2400 plies replayed", self.run_tool("verify", self.pack, "--all", "--jobs", 1))
        good = self.pack.read_bytes()
        # Bytes of the last game: a score, a move's target, the result with a draw's
        # count kept, and its castling rook turned into a plain one.
        last = len(good) - 52
        for name, at, value in (("score", last + 34, 7), ("move", last + 41, 0x05), ("start", last + 8, 0x53)):
            with self.subTest(name=name):
                bad = self.root / f"{name}.vf"
                bad.write_bytes(good[:at] + bytes((value,)) + good[at + 1:])
                self.assertNotEqual(bad.read_bytes(), good)
                splits, manifest = pack_games.sidecars(bad)
                splits.write_bytes(pack_games.sidecars(self.pack)[0].read_bytes())
                record = json.loads(pack_games.sidecars(self.pack)[1].read_text(encoding="utf-8"))
                record["pack"]["sha256"] = sha256(bad)
                manifest.write_text(json.dumps(record), encoding="utf-8")
                with self.assertRaisesRegex(Refused, "1 of 600 games"):
                    self.run_tool("verify", bad, "--all", "--jobs", 1)

    def test_a_fault_leaves_nothing(self):
        broken = self.root / "broken.pgn"
        broken.write_text(game_text("e4", "1-0") + game_text("e4", "*") + game_text("d4", "0-1"), encoding="utf-8",
                          newline="\n")
        self.describe(broken, 3)
        with self.assertRaisesRegex(Refused, r"1 faulty games(.|\n)*game 2 .*no result"):
            self.run_tool("pack", broken, "--out", self.root / "faulty.vf", "--jobs", 1)
        self.assertEqual(list(self.root.glob("faulty*")), [])
        # A pack never takes the name of the game file's own manifest.
        with self.assertRaisesRegex(Refused, "broken.manifest.json exists"):
            self.run_tool("pack", broken, "--out", self.root / "broken.vf", "--jobs", 1)
        self.describe(broken, 4)
        with self.assertRaisesRegex(Refused, "holds 3 games"):
            self.run_tool("pack", broken, "--out", self.root / "faulty.vf", "--jobs", 1)


class TheReader(unittest.TestCase):
    def test_results_come_in_the_tasks_order(self):
        # A full window gives back its oldest task, whatever else is ready.
        pool = mock.Mock(apply_async=lambda function, args: mock.Mock(get=lambda: function(*args)))
        self.assertEqual(list(pack_games.in_order(pool, lambda task: -task, range(7), 3)), [-n for n in range(7)])

    def test_a_games_end_is_found_on_its_own_boundary(self):
        # Kb1 at score 0 and then a move from a1 put four zero bytes across two plies.
        text = game_text("Kb1 Be5", "0-1", "7k/8/8/8/8/8/2K5/b7 w - - 0 1")
        packed, _, _ = pack_game(text, EXACT)
        self.assertNotEqual(packed.index(bytes(4), 32) % 4, 0)
        self.assertEqual(list(pack_games.pack_offsets(packed * 2)), [0, len(packed), 2 * len(packed)])
        with self.assertRaisesRegex(Refused, "ends inside"):
            pack_games.pack_offsets(packed[:-4])

    def test_a_source_that_computes_otherwise_is_refused(self):
        texts = {}

        def source(path: str) -> str:
            return texts.setdefault(path, pack_games.git("show", f"HEAD:{path}"))

        pack_games.engine_constants("HEAD", source)
        texts["src/uci/info.rs"] = texts["src/uci/info.rs"].replace("(100.0 * f64::from(score) / a)", "(score / a)")
        with self.assertRaisesRegex(Refused, "0 matches"):
            pack_games.engine_constants("HEAD", source)

    def test_the_other_count_is_compared(self):
        shown = "Reading from [x]\n\nSummary:\nGames = 599\nPositions = 2396\nBytes per position = 13\n"
        done = mock.Mock(returncode=0, stdout=shown, stderr="")
        with mock.patch.object(pack_games.subprocess, "run", return_value=done):
            self.assertEqual(pack_games.bullet_count(pathlib.Path("tool"), pathlib.Path("x")), (599, 2396))


if __name__ == "__main__":
    unittest.main()
