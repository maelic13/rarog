"""The similarity test's position rules, its count, its reading rule and its driver (tools/similarity.py).

    python tools/diag/test_similarity.py

The driver is watched against a stand-in engine that answers, waits for `stop`,
crashes, hangs or lies, as its first argument tells it.
"""

from __future__ import annotations

import collections
import contextlib
import io
import json
import os
import pathlib
import sys
import tempfile
import threading
import unittest
from unittest import mock

import chess
import numpy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import similarity  # noqa: E402
from harness import WINDOWS, Refused  # noqa: E402
from similarity import Arm, Engine, EngineFault  # noqa: E402

START = chess.STARTING_FEN
STAND_IN = '''
import sys, time
kind, trigger = sys.argv[1], (sys.argv + [""])[2]
fen = ""
for line in sys.stdin:
    word = line.split()[0]
    if word == "uci":
        print("id name Stand-in\\noption name Hash type spin default 1 min 1 max 9\\nuciok")
    elif word == "isready":
        print("readyok")
    elif word == "position":
        fen = line
    elif word == "go":
        print("info depth 3 nodes 40 pv e2e4\\ninfo depth 4 currmove e2e4")
        bad = trigger in fen
        if bad and kind == "crash":
            sys.exit(1)
        if bad and kind == "hang":
            continue
        if kind != "wait":
            print("bestmove", {"illegal": "e2e5", "none": "(none)"}.get(kind, "e2e4") if bad else "e2e4")
    elif word == "stop" and kind == "wait":
        print("info depth 9 nodes 900\\nbestmove d2d4 ponder d7d5")
    sys.stdout.flush()
'''


def affinity(process=None) -> set[int]:
    """The CPUs a process may run on; this one's without an argument."""
    if WINDOWS:
        return similarity.affinity(int(process._handle) if process else -1)
    return os.sched_getaffinity(process.pid if process else 0)


def game(moves: str, fen: str = "", name: str = "x") -> str:
    head = f'[Event "{name}"]\n[Result "*"]\n' + (f'[SetUp "1"]\n[FEN "{fen}"]\n' if fen else "")
    return f"{head}\n{moves} *\n\n"


class Positions(unittest.TestCase):
    def test_each_rule_refuses_and_only_then(self):
        for fen, expected in (
                (START, None),
                ("rnbqkbnr/ppp1pppp/8/1B1p4/4P3/8/PPPP1PPP/RNBQK1NR b KQkq - 1 2", "in check"),
                ("4k3/8/8/8/8/8/PPPPP3/4K3 w - - 0 40", "seven pieces or fewer"),
                ("4k3/8/8/8/8/8/PPPPPP2/4K3 w - - 0 40", None),
                ("k7/2Q5/8/8/8/P1P5/PPP5/K7 b - - 0 40", "under two legal moves")):
            self.assertEqual(similarity.refusal(chess.Board(fen)), expected, fen)

    def test_the_ply_is_the_games_own_and_inside_the_range(self):
        shuffle = " ".join(f"{n}. {w} {b}" for n, (w, b) in enumerate([("Nf3", "Nf6"), ("Ng1", "Ng8")] * 40, 1))
        plies = {similarity.draw((game(shuffle), f"{key}"))[1] for key in range(400)}
        self.assertEqual((min(plies), max(plies)), (16, 120))
        late = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 50"  # starts at ply 98
        self.assertEqual({similarity.draw((game("50. e4 e5", late), f"{key}"))[1] for key in range(50)}, {98, 99, 100})
        self.assertEqual(similarity.draw((game("1. e4 e5"), "1"))[0], "no ply in the range")

    def test_a_draw_repeats_and_names_the_position_at_its_ply(self):
        text = game("9. Nf3 Nf6 10. Ng1 Ng8", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 9")
        failed, ply, fen = similarity.draw((text, "k"))
        self.assertEqual((failed, ply, fen), similarity.draw((text, "k")))
        self.assertEqual(chess.Board(fen).ply(), ply)

    def test_the_choice_counts_what_it_rejects(self):
        again = START.replace("0 1", "7 30")  # the same first four fields
        other = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"
        drawn = [("a", 1, ("", 20, START)), ("a", 2, ("in check", 20, "x x x x")), ("b", 1, ("", 90, again)),
                 ("b", 2, ("", 30, other)), ("b", 3, ("", 31, "not read"))]
        kept, rejected = similarity.choose(iter(drawn), 2)
        self.assertEqual([(row["id"], row["source"], row["game"]) for row in kept], [(1, "a", 1), (2, "b", 2)])
        self.assertEqual(rejected, collections.Counter({"in check": 1, "duplicate": 1}))

    def test_games_split_on_the_tag_and_not_on_the_text(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "g.pgn"
            path.write_text(game("1. e4 {see [Event here}") + game("1. d4"), encoding="utf-8")
            self.assertEqual(len(similarity.split_games(path)), 2)

    def test_the_frozen_set_is_its_manifests(self):
        rows = similarity.load_positions(similarity.POSITIONS)
        stated = json.loads(similarity.manifest_path(similarity.POSITIONS).read_text(encoding="utf-8"))
        self.assertEqual([row["id"] for row in rows], list(range(1, stated["positions"] + 1)))
        self.assertEqual(len({" ".join(row["fen"].split()[:4]) for row in rows}), len(rows))
        self.assertEqual(len({(row["source"], row["game"]) for row in rows}), len(rows))
        for row in rows[::40]:
            board = chess.Board(row["fen"])
            self.assertIsNone(similarity.refusal(board))
            self.assertTrue(16 <= row["ply"] == board.ply() <= 120)

    def test_a_changed_set_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "set.jsonl"
            path.write_text('{"id": 1}\n', encoding="utf-8")
            similarity.manifest_path(path).write_text('{"sha256": "00"}', encoding="utf-8")
            self.assertRaisesRegex(Refused, "not the 00", similarity.load_positions, path)


class TheCount(unittest.TestCase):
    def rows(self, *moves):
        return [{"id": i, "move": move} for i, move in enumerate(moves, 1)]

    def test_a_position_without_a_move_agrees_with_nothing(self):
        a = similarity.encode(self.rows("e2e4", None, None, "g1f3", "a7a8q"), 6)
        b = similarity.encode(self.rows("e2e4", None, "d2d4", "g1h3", "a7a8n"), 6)
        self.assertEqual(similarity.agreement(a, b), (1, 3))
        self.assertEqual(similarity.agreement(a, a), (3, 3))
        self.assertAlmostEqual(similarity.percent(a, b), 100 / 3)

    def test_the_interval_holds_the_share_and_narrows(self):
        picks = numpy.random.default_rng(3)
        a = picks.integers(0, 2, 4000).astype(numpy.int32)
        b = numpy.zeros(4000, dtype=numpy.int32)
        share, (low, high) = similarity.percent(a, b), similarity.interval(a, b)
        self.assertTrue(low < share < high)
        self.assertAlmostEqual(high - low, 2 * 1.96 * 100 * (0.25 / 4000) ** 0.5, delta=0.3)

    def test_the_reading_rule(self):
        for share, away, raw, expected in (
                (50, 2.99, 60, "inside the unrelated range"), (50, 3, 60, "raised, not in the band"),
                (59.99, 4.99, 60, "raised, not in the band"), (50, 5, 60, "in the derivative band"),
                (60, 1, 60, "in the derivative band"), (60, 1, None, "inside the unrelated range")):
            self.assertEqual(similarity.verdict(share, away, raw), expected)
        self.assertEqual({name: arm.raw_band for name, arm in similarity.ARMS.items()}, {"d1": 60, "t100": 60, "nodes": None})


class WithAStandIn(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.out = pathlib.Path(folder.name)
        (self.out / "engine.py").write_text(STAND_IN, encoding="utf-8")


class TheDriver(WithAStandIn):
    QUICK, STOPPED = Arm("go nodes 5", 2), Arm("go depth 50", 2, 0.1)

    def command(self, *kind):
        return [sys.executable, str(self.out / "engine.py"), *kind]

    def engine(self, *kind, **options):
        engine = Engine(self.command(*kind), options)
        self.addCleanup(engine.close)
        return engine

    def test_an_answer_and_its_figures(self):
        engine = self.engine("answer", Hash="4")
        self.assertEqual(engine.name, "Stand-in")
        answer = engine.search(START, self.QUICK)
        self.assertEqual((answer["move"], answer["depth"], answer["nodes"]), ("e2e4", 4, 40))
        self.assertNotIn("stop_ms", answer)

    def test_the_timed_arm_stops_after_its_wait(self):
        answer = self.engine("wait").search(START, self.STOPPED)
        self.assertEqual((answer["move"], answer["nodes"]), ("d2d4", 900))
        self.assertTrue(100 <= answer["stop_ms"] <= answer["ms"])
        self.assertNotIn("stop_ms", self.engine("answer").search(START, self.STOPPED))

    def test_what_is_no_answer(self):
        self.assertEqual(self.engine("illegal").search(START, self.QUICK)["fault"], "illegal move 'e2e5'")
        self.assertIsNone(self.engine("none").search(START, self.QUICK)["move"])
        self.assertRaisesRegex(EngineFault, "crashed", self.engine("crash").search, START, self.QUICK)
        self.assertRaisesRegex(EngineFault, "overran", self.engine("hang").search, START, Arm("go nodes 5", 0.2))
        self.assertRaisesRegex(EngineFault, "does not offer the option Threads", Engine, self.command("answer"), {"Threads": "1"})

    @unittest.skipUnless(similarity.CAN_PIN, "this system cannot pin a process")
    def test_an_engine_is_pinned_and_the_driver_is_not_moved(self):
        engine = Engine(self.command("answer"), {}, cpu=1)
        self.addCleanup(engine.close)
        self.assertEqual(affinity(engine.process), {1})
        self.assertGreater(len(affinity()), 1)

    def test_castling_is_one_move_however_it_is_written(self):
        fen = "4k2r/8/8/8/8/8/PPPPPP2/R3K2R w KQk - 0 1"
        self.assertEqual(similarity.judge(fen, "bestmove e1h1"), similarity.judge(fen, "bestmove e1g1"))

    def play(self, session_positions, *kind, key="x", stopped=False):
        session = similarity.Session(self.QUICK, session_positions, self.out, threading.Event(), set())
        if stopped:
            session.stop.set()
        return session.play(key, self.command(*kind), {}, 1, None), similarity.read_lines(self.out / f"{key}.jsonl")

    def test_a_fault_is_one_positions_and_the_run_goes_on(self):
        rows = [{"id": i, "fen": START.replace("0 1", f"{i} 60")} for i in range(1, 5)]
        for kind, fault in (("crash", "crashed"), ("illegal", "illegal move 'e2e5'")):
            said, answers = self.play(rows, kind, "- 2 60", key=kind)
            self.assertEqual(said["state"], "complete")
            self.assertEqual([(row["id"], row["move"], row.get("fault")) for row in answers],
                             [(1, "e2e4", None), (2, None, fault), (3, "e2e4", None), (4, "e2e4", None)])

    def test_an_engine_that_never_answers_is_given_up(self):
        said, answers = self.play([{"id": i, "fen": START} for i in range(1, 50)], "illegal")
        self.assertIn("gave up", said["state"])
        self.assertEqual(len(answers), similarity.GIVE_UP)

    def test_a_run_resumes_after_a_line_cut_short(self):
        rows = [{"id": i, "fen": START} for i in range(1, 4)]
        self.assertEqual(self.play(rows, "answer", stopped=True)[0]["state"], "stopped")
        (self.out / "x.jsonl").write_bytes(b'{"id": 1, "move": "a2a3"}\n{"id": 2, "mo')
        self.assertEqual([row["move"] for row in self.play(rows, "answer")[1]], ["a2a3", "e2e4", "e2e4"])


class TheRun(unittest.TestCase):
    def test_a_timed_arm_takes_half_the_cores_and_a_free_one_is_left(self):
        cores = list(range(0, 32, 2))
        self.assertEqual(similarity.engine_cpus(cores, similarity.ARMS["t100"], 0), [2, 6, 10, 14, 18, 22, 26, 30])
        self.assertEqual(similarity.engine_cpus(cores, similarity.ARMS["d1"], 0), cores[1:])
        self.assertEqual(similarity.engine_cpus(cores, similarity.ARMS["d1"], 16), cores)
        self.assertRaisesRegex(Refused, "allows 8", similarity.engine_cpus, cores, similarity.ARMS["t100"], 9)
        self.assertRaisesRegex(Refused, "allows 16", similarity.engine_cpus, cores, similarity.ARMS["nodes"], 17)

    def test_another_binary_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "e.exe"
            path.write_bytes(b"x")
            self.assertRaisesRegex(Refused, "not the panel's", similarity.check_panel, {"e": {"path": str(path), "sha256": "0"}})
            self.assertRaisesRegex(Refused, "no engine at", similarity.check_panel, {"e": {"path": str(path) + "2", "sha256": "0"}})

    def test_somebody_elses_process_is_a_stranger_and_ours_is_not(self):
        with mock.patch("harness.running_processes", return_value=[(11, "engine-a"), (12, "engine-b"), (13, "editor")]):
            self.assertEqual(similarity.strangers(["engine*"], {11}), ["engine-b (12)"])

    def test_the_panel_names_a_family_for_each_engine(self):
        for key, engine in similarity.load_panel(similarity.PANEL).items():
            self.assertEqual(set(engine) - {"ignores"}, {"name", "path", "sha256", "family", "options"}, key)
            self.assertLessEqual(set(engine.get("ignores", [])), set(similarity.ARMS), key)
            self.assertEqual(engine["options"]["Hash"], "64", key)
        self.assertRaisesRegex(Refused, "no engine nobody", similarity.load_panel, similarity.PANEL, "nobody")


class TheWholeRun(WithAStandIn):
    """`run` from the command line to the manifest, with a stand-in for the engines and
    for what the runner says of the host, so that it runs on every system."""

    def run_tool(self, *more, arms=("d1",), busy=()):
        cores, state = [0, 1, 2, 3], similarity.harness.HostState(1.0)
        with mock.patch.multiple("harness", pinned_cli=mock.DEFAULT, physical_cores=mock.DEFAULT, core_count=mock.DEFAULT,
                                 wait_quiet=mock.DEFAULT, busy_processes=mock.DEFAULT) as host, \
                contextlib.redirect_stdout(io.StringIO()):
            host["pinned_cli"].return_value.version = "a runner"
            host["physical_cores"].return_value, host["core_count"].return_value = cores, len(cores)
            host["wait_quiet"].return_value, host["busy_processes"].return_value = state, list(busy)
            status = similarity.main(["run", *arms, "--out", str(self.out / "run"), "--panel", str(self.out / "panel.json"),
                                      "--limit", "3", *more])
        return status, json.loads((self.out / f"run-{arms[-1]}" / "manifest.json").read_text(encoding="utf-8"))

    def panel(self, **kinds):
        digest = similarity.sha256(sys.executable)
        (self.out / "panel.json").write_text(json.dumps({"engines": {
            key: {"name": key, "path": sys.executable, "sha256": digest, "family": key, "options": {"Hash": "4"},
                  "arguments": [str(self.out / "engine.py"), *kind], **more} for key, (kind, more) in kinds.items()}}), encoding="utf-8")

    def test_from_the_command_to_the_manifest(self):
        self.panel(good=(["answer"], {}), bad=(["illegal"], {}), deaf=(["answer"], {"ignores": ["d1"]}))
        status, manifest = self.run_tool("--passes", "2")
        self.assertEqual(status, 0)
        self.assertEqual({key: {turn: said["state"] for turn, said in engine["passes"].items()} for key, engine in manifest["engines"].items()},
                         {key: {"1": "complete", "2": "complete"} for key in ("good", "bad")})
        self.assertEqual((manifest["sessions"][0]["pinned"], manifest["sessions"][0]["stopped_for"]), (similarity.CAN_PIN, []))
        self.assertEqual(len(similarity.read_lines(self.out / "run-d1" / "good.pass2.jsonl")), 3)
        self.assertEqual({row["fault"] for row in similarity.read_lines(self.out / "run-d1" / "bad.jsonl")}, {"illegal move 'e2e5'"})
        self.assertEqual(len(self.run_tool("--passes", "2")[1]["sessions"]), 2)
        self.assertRaisesRegex(Refused, "holds another run: its count", self.run_tool, "--limit", "2")

    def test_arms_follow_one_another_and_the_timed_one_is_played_twice(self):
        self.panel(good=(["answer"], {}))
        before = affinity() if similarity.CAN_PIN else None
        status, timed = self.run_tool(arms=("d1", "t100"))
        if similarity.CAN_PIN:  # else the next arm's reading of the host sees the driver's cores alone
            self.assertEqual(affinity(), before)
        first = json.loads((self.out / "run-d1" / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual((status, list(first["engines"]["good"]["passes"]), sorted(timed["engines"]["good"]["passes"])), (0, ["1"], ["1", "2"]))

    def test_a_system_that_cannot_pin_runs_and_says_so(self):
        self.panel(good=(["answer"], {}))
        with mock.patch("similarity.CAN_PIN", False), mock.patch("similarity.affinity", side_effect=AssertionError):
            status, manifest = self.run_tool()
        self.assertEqual((status, manifest["sessions"][0]["pinned"], manifest["sessions"][0]["engine_cpus"]), (0, False, None))


class TheReport(unittest.TestCase):
    def test_pairs_families_and_what_is_left_out(self):
        moves = {"a": ["e2e4"] * 10, "b": ["e2e4"] * 9 + ["d2d4"], "c": ["e2e4"] * 4 + ["a2a3"] * 6,
                 "d": ["e2e4"] * 3 + ["a2a4"] * 7, "short": ["e2e4"]}
        with tempfile.TemporaryDirectory() as folder:
            out = pathlib.Path(folder)
            for key, said in moves.items():
                (out / f"{key}.jsonl").write_text("".join(json.dumps({"id": i, "move": move, "ms": 1.0, "depth": 1, "nodes": 9}) + "\n"
                                                          for i, move in enumerate(said, 1)), encoding="utf-8")
            family = {"a": "one", "b": "one", "c": "two", "d": "three", "short": "four"}
            (out / "manifest.json").write_text(json.dumps({
                "arm": "d1", "go": "go depth 1", "count": 10,
                "engines": {key: {"name": key.upper(), "family": family[key], "passes": {}} for key in moves}}), encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()) as printed:
                similarity.main(["report", folder, "--engine", "a"])
            # Unrelated: a-c 40, a-d 30, b-c 40, b-d 30, c-d 30; a-b is one family.
            self.assertIn("Unrelated pairs: 5, mean 34.00%, standard deviation 5.48", printed.getvalue())
            self.assertIn("| B | 90.00% |", printed.getvalue())
            self.assertIn("Left out: SHORT (1 of 10 positions", printed.getvalue())
            self.assertIn("a\t100.0000\t90.0000\t40.0000\t30.0000", (out / "matrix.tsv").read_text(encoding="utf-8"))
            self.assertRaisesRegex(Refused, "not among", similarity.main, ["report", folder, "--engine", "short"])

    def test_an_engine_beside_the_panel_gives_the_baseline_no_pair(self):
        moves = {"a": ["e2e4"] * 10, "b": ["e2e4"] * 9 + ["d2d4"], "c": ["e2e4"] * 4 + ["a2a3"] * 6,
                 "d": ["e2e4"] * 3 + ["a2a4"] * 7, "e": ["e2e4"] * 8 + ["h2h4"] * 2}
        family = {"a": "one", "b": "one", "c": "two", "d": "three", "e": "four"}
        with tempfile.TemporaryDirectory() as folder:
            out = pathlib.Path(folder)
            for key, said in moves.items():
                (out / f"{key}.jsonl").write_text("".join(json.dumps({"id": i, "move": move}) + "\n" for i, move in enumerate(said, 1)),
                                                  encoding="utf-8")
            (out / "manifest.json").write_text(json.dumps({
                "arm": "d1", "go": "go depth 1", "count": 10,
                "engines": {key: {"name": key.upper(), "family": family[key], "passes": {}} for key in moves}}), encoding="utf-8")

            def printed(*more: str) -> str:
                with contextlib.redirect_stdout(io.StringIO()) as said:
                    similarity.main(["report", folder, "--engine", "a", *more])
                return said.getvalue()

            # With e in the panel its four pairs join: a-e 80, b-e 80, c-e 40, d-e 30.
            self.assertIn("Unrelated pairs: 9, mean 44.44%", printed())
            beside = printed("--beside", "e")
            self.assertIn("Unrelated pairs: 5, mean 34.00%, standard deviation 5.48", beside)
            self.assertIn("Beside the panel, in no unrelated pair: E.", beside)
            self.assertIn("| E | 80.00% |", beside)  # still read, against the five
            self.assertRaisesRegex(Refused, "--beside names x", similarity.main, ["report", folder, "--engine", "a", "--beside", "x"])


if __name__ == "__main__":
    unittest.main()
