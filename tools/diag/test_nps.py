"""The speed read's rule and the pool's refusals (tools/nps.py, tools/nps_pool.py).

    python tools/diag/test_nps.py
"""

from __future__ import annotations

import copy
import json
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import harness  # noqa: E402
import nps  # noqa: E402
import nps_pool  # noqa: E402
from harness import Refused  # noqa: E402


def result(change=0.0, low=None, high=None, cycles=2, rates=None, builds=None, differing=0, arms_differ=0) -> dict:
    """The part of the runner's result.json the rule reads. `rates` and `builds`
    are arm A's, as percentages off a level; arm B's are even."""
    level = lambda offs: [1e6 * (1 + off / 100) for off in offs]
    rows = {"A": level(rates or [0] * cycles), "B": level([0] * cycles)}
    medians = {"A": level(builds or [0] * 4), "B": level([0] * 4)}
    return {
        "cycles": cycles,
        "arms": [{"arm": arm, "builds": [{"build": f"{arm}{i}", "cycle_median_nps": rate}
                                         for i, rate in enumerate(medians[arm])]} for arm in "AB"],
        "cycle_table": [{"arms": [{"arm": arm, "rate_nps": rows[arm][i]} for arm in "AB"]} for i in range(cycles)],
        "contrasts": [{"estimate": {"difference_percent": change,
                                    "welch": {"low_percent": change - 0.3 if low is None else low,
                                              "high_percent": change + 0.3 if high is None else high}},
                       "positions_differing": arms_differ}],
        "divergence": {"tree_check": True, "arms": [{"arm": "A", "repeats_differing": differing},
                                                    {"arm": "B", "repeats_differing": 0}]}}


class TheRule(unittest.TestCase):
    def verdict(self, form, **figures):
        return nps.decide(nps.from_result(result(**figures), form))[0]

    def test_a_gain(self):
        for change, expected in ((0.9, "ACCEPT"), (0.89, "EXTEND"), (0.11, "EXTEND"), (0.1, "NO_CHANGE")):
            self.assertEqual(self.verdict("gain", change=change), expected)
        for change, low, expected in ((0.5, 0.1, "ACCEPT"), (0.49, 0.1, "NO_CHANGE"), (0.8, -0.1, "NO_CHANGE")):
            self.assertEqual(self.verdict("gain", change=change, low=low, cycles=6), expected)

    def test_no_regression(self):
        for change, expected in ((-0.1, "PASS"), (-0.11, "EXTEND"), (-0.89, "EXTEND"), (-0.9, "FAIL")):
            self.assertEqual(self.verdict("no-regression", change=change), expected)
        for change, high, expected in ((-0.5, -0.1, "FAIL"), (-0.5, 0.1, "PASS"), (-0.49, -0.1, "PASS")):
            self.assertEqual(self.verdict("no-regression", change=change, high=high, cycles=6), expected)

    def test_loaded(self):
        for change, low, expected in ((1.0, 0.1, "MET"), (0.99, 0.5, "NOT_MET"), (1.5, -0.1, "NOT_MET")):
            self.assertEqual(self.verdict("loaded", change=change, low=low, cycles=6), expected)

    def test_what_is_not_judged(self):
        good = {"change": 5.0}
        self.assertEqual(self.verdict("gain", rates=[0, 1.01], **good), "REPEAT")
        self.assertEqual(self.verdict("gain", rates=[0, 0.99], **good), "ACCEPT")
        self.assertEqual(self.verdict("gain", cycles=6, rates=[0, 0, 0, 0, 2, -2], **good), "ACCEPT")
        self.assertEqual(self.verdict("gain", cycles=6, rates=[0, 0, 0, 2, 2, -2], **good), "REPEAT")
        self.assertEqual(self.verdict("gain", builds=[0, 0, 0, -1.1], **good), "REPEAT")
        self.assertEqual(self.verdict("gain", builds=[0, 0, 0, -0.9], **good), "ACCEPT")
        self.assertEqual(self.verdict("gain", differing=1, **good), "REPEAT")

    def test_arms_on_different_trees_are_named(self):
        self.assertIn("one engine's speed", nps.from_result(result(arms_differ=3), "gain").notes[0])

    def test_a_repeat(self):
        read = lambda slow: nps.from_result(result(builds=[0, 0, 0, -3] if slow == 3 else [-3, 0, 0, 0] if slow == 0
                                                   else None), "gain")
        self.assertIn("chance", nps.after_repeat(read(None), read(3)))
        self.assertIn("Rebuild", nps.after_repeat(read(3), read(3)))
        self.assertIn("maintainer", nps.after_repeat(read(0), read(3)))
        disturbed = nps.from_result(result(rates=[0, 3]), "gain")
        self.assertIn("void again", nps.after_repeat(disturbed, read(3)))
        self.assertIn("void again", nps.after_repeat(disturbed, disturbed))
        self.assertIn("for its cycles", nps.after_repeat(read(None), disturbed))

    def test_one_build_gives_no_interval(self):
        single = result()
        del single["contrasts"][0]["estimate"]["welch"]
        with self.assertRaisesRegex(Refused, "no interval"):
            nps.from_result(single, "gain")


class Pools(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name).resolve()

    def engine(self, name: str, content: str = "", **changes) -> pathlib.Path:
        engine = self.folder / name
        engine.write_text(content or name, encoding="utf-8")
        stated = {"schema_version": 3, "engine": name, "binary_sha256": harness.sha256(engine), "tier": "pext",
                  "pgo": True, "kind": "release", "arm": None, "git_sha": "abc", "git_tree": "def", "git_dirty": False,
                  "compiler": "cc", "verification": "bench", "bench_nodes": 100}
        harness.sidecar_path(engine).write_text(json.dumps({**stated, **changes}), encoding="utf-8")
        return engine

    def adopt(self, *engines, name="pool") -> pathlib.Path:
        nps_pool.main(["adopt", str(self.folder / name), *map(str, engines), "--bench", "100"])
        return self.folder / name

    def test_a_pool_is_read_back(self):
        pool = nps.load_pool(self.adopt(self.engine("a"), self.engine("b")))
        self.assertEqual([pathlib.Path(build["path"]).name for build in pool["builds"]], ["a", "b"])
        self.assertIsNone(pool["images"], "these files are no programs")
        (self.folder / "b").write_text("rebuilt", encoding="utf-8")
        with self.assertRaisesRegex(Refused, "is not the build"):
            nps.load_pool(self.folder / "pool")

    def test_the_images_of_a_pool_are_counted(self):
        engines = [self.engine(name) for name in "abc"]
        with mock.patch.object(nps_pool, "stamp_free_hash", side_effect=["one", "one", "two"]):
            self.assertEqual(nps.load_pool(self.adopt(*engines))["images"], 2)

    def test_what_is_no_pool(self):
        first = self.engine("a")
        for other, reason in ((self.engine("b", "a"), "same bytes"), (self.engine("c", git_sha="xyz"), "git_sha"),
                              (self.engine("d", compiler="cc 2"), "compiler"), (self.engine("e", pgo=False), "pgo"),
                              (self.engine("f", bench_nodes=101), "wrong fingerprint"),
                              (self.engine("g", git_dirty=True), "uncommitted")):
            with self.subTest(reason), self.assertRaisesRegex(Refused, reason):
                self.adopt(first, other, name=f"with-{other.name}")
        with self.assertRaisesRegex(Refused, "an earlier try"):
            nps_pool.main(["build", str(self.folder), "--bench", "100"])
        with self.assertRaisesRegex(Refused, "at least two"):
            self.adopt(first, name="one")

    def test_the_network_of_a_pool(self):
        carrying = lambda name, network: self.engine(name, network={"name": network, "sha256": network * 5, "path": name})
        pool = nps.load_pool(self.adopt(carrying("a", "one"), carrying("b", "one")))
        self.assertEqual(pool["network"], {"name": "one", "sha256": "one" * 5, "path": "a"})
        for other in (carrying("c", "two"), self.engine("d")):
            with self.subTest(other.name), self.assertRaisesRegex(Refused, "different networks"):
                self.adopt(self.folder / "a", other, name=f"with-{other.name}")
        self.assertNotIn("network", nps.load_pool(self.adopt(self.engine("e"), self.engine("f"), name="none")))

    def test_a_worktree_goes_away_when_a_build_fails(self):
        calls = []
        def run(command, **_):
            calls.append(command)
            return mock.Mock(returncode=0 if command[0] == "git" else 1)
        with mock.patch.object(nps_pool.subprocess, "run", run), \
             mock.patch.object(nps_pool, "load_project", return_value={"pool_build_command": ["build", "{suffix}"]}), \
             self.assertRaisesRegex(Refused, "build 1 failed"):
            nps_pool.main(["build", str(self.folder / "p"), "--bench", "1", "--revision", "abc", "--", "--tier", "avx2"])
        self.assertEqual([call[4] if call[0] == "git" else call for call in calls],
                         ["add", ["build", "p-1", "--tier", "avx2"], "remove"])

    def test_the_command(self):
        base = self.adopt(self.engine("a"), self.engine("b"), name="base")
        cand = self.adopt(self.engine("c"), self.engine("d"), name="cand")
        positions = self.folder / "set.epd"
        positions.write_text("x", encoding="utf-8")
        chosen = {"path": str(positions), "sha256": harness.sha256(positions).lower()}
        project = {"nps_options": {"Hash": "64"}, "nps_positions": chosen, "loaded_positions": chosen}
        parsed = lambda *more: nps.start(mock.Mock(**{**dict(base=base, cand=cand, out=self.folder / "read", label="",
                                                             base_option=[], cand_option=["X=1"], seed=1, repeat_of=None,
                                                             null=False, across_builds=False), **dict(more)}), "gain")
        stated = json.loads((parsed() / "read.json").read_text(encoding="utf-8"))
        text = " ".join(nps.runner_args(stated, mock.Mock(), project))
        self.assertIn("--state cold --cold-init-depth 1 --nodes 186000", text)
        self.assertEqual((text.count("--a-build"), text.count("--b-build"), text.count("--b-option X=1")), (1, 1, 1))
        with mock.patch.object(nps, "physical_cores", return_value=list(range(0, 32, 2))), \
             mock.patch.object(nps, "core_count", return_value=16), mock.patch.object(nps, "MACOS", False):
            text = " ".join(nps.runner_args({**stated, "form": "loaded"}, mock.Mock(), project))
        self.assertIn("--loaded 14 --cores 4,6,8,10,12,14,16,18,20,22,24,26,28,30", text)
        with self.assertRaisesRegex(Refused, "holds another read"):
            parsed(("seed", 2))
        again = ("repeat_of", self.folder / "read"), ("out", self.folder / "again")
        parsed(*again)
        with self.assertRaisesRegex(Refused, "differs in cand_options"):
            parsed(*again, ("cand_option", ["X=2"]))
        with self.assertRaisesRegex(Refused, "null read"):
            parsed(("cand", base), ("cand_option", []))
        changed = copy.deepcopy(project)
        changed["nps_positions"]["sha256"] = "0" * 64
        with self.assertRaisesRegex(Refused, "not the position set"):
            nps.runner_args(stated, mock.Mock(), changed)


if __name__ == "__main__":
    unittest.main()
