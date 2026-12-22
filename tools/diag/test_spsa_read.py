"""The verdict on a tune (tools/spsa_read.py), on figures either side of each line.

    python tools/diag/test_spsa_read.py
"""

from __future__ import annotations

import contextlib
import io
import json
import math
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import spsa_read  # noqa: E402
from harness import Refused  # noqa: E402
from spsa_read import Rule  # noqa: E402

LINE = spsa_read.familywise_line(4)
SCHEDULE = spsa_read.Schedule(6000, 0.601, 0.102, 600.0, 0.00155, {name: (0, 100) for name in "abcd"})


def figures(at=2000, z=(0, 0, 0, 0), excess=0.0, faults=None, gain=1.0, window=1000, ceiling=6000, **place) -> dict:
    """The runner's `spsa read`. `place` puts coordinate `a` near a bound."""
    a = {"distance_to_bound": 50, "outward_z": 0.0, **place}
    read = {"elo": gain, "null_sd": 2.0, "span": [0, at]}
    return {"schema": spsa_read.RUNNER_SCHEMA, "window": [at - window, at], "planned_iterations": ceiling,
            "completed_iterations": at, "run_status": "running", "excess": excess, "max_abs_z": max(map(abs, z)),
            "coordinate_se_elo": 1.25, "elo_per_unit_score": 695 / 60, "faults": faults or {"engine_a": 0},
            "gain": {"since_start": read, "window": read}, "integrity": {"worst_deviation": 0.0, "tolerance": 1e-6},
            "coordinates": [{"name": name, "z": value, "elo_across_perturbation": value, "start": 50, "centre": 50.4,
                             "value": 50, "perturbation": 10, "clamp_share": 0.0,
                             **(a if name == "a" else {"distance_to_bound": 50, "outward_z": 0.0})}
                            for name, value in zip("abcd", z)]}


class TheVerdict(unittest.TestCase):
    def verdict(self, rule=Rule(), accepted=None, **stated) -> str:
        return spsa_read.judge(figures(**stated), SCHEDULE, rule, accepted)["verdict"]

    def test_the_familywise_line(self):
        for n, line in ((8, 2.73), (15, 2.93), (29, 3.13), (49, 3.28)):
            self.assertAlmostEqual(spsa_read.familywise_line(n), line, places=2)

    def test_quiet_and_live(self):
        self.assertEqual(self.verdict(), "STOP_QUIET")
        self.assertEqual(self.verdict(z=(0, LINE + 0.01, 0, 0)), "CONTINUE")
        self.assertEqual(self.verdict(z=(0, LINE - 0.01, 0, 0)), "STOP_QUIET")
        self.assertEqual(self.verdict(excess=2 * math.sqrt(8) + 0.01), "CONTINUE")
        self.assertEqual(self.verdict(excess=2 * math.sqrt(8) - 0.01), "STOP_QUIET")

    def test_checkpoints(self):
        live = {"z": (0, 5, 0, 0)}
        self.assertEqual(self.verdict(at=2500), "INTERIM")
        self.assertEqual(self.verdict(at=1000), "INTERIM")
        self.assertEqual(self.verdict(at=3000, **live), "CONTINUE")
        self.assertEqual(self.verdict(at=6000, **live), "STOP_CEILING")
        self.assertEqual(self.verdict(at=6000), "STOP_QUIET")

    def test_no_quiet_stop_before_the_registered_iteration(self):
        rule = Rule(quiet_from=4000)
        self.assertEqual(self.verdict(rule, at=3000), "CONTINUE")
        self.assertEqual(self.verdict(rule, at=4000), "STOP_QUIET")
        self.assertEqual(self.verdict(Rule(quiet_from=9000), at=6000), "STOP_QUIET")

    def test_rails(self):
        high = LINE + 0.1
        self.assertEqual(self.verdict(z=(high, 0, 0, 0), distance_to_bound=9, outward_z=high), "STOP_RAIL")
        self.assertEqual(self.verdict(z=(high, 0, 0, 0), distance_to_bound=11, outward_z=high), "CONTINUE")
        self.assertEqual(self.verdict(z=(-high, 0, 0, 0), distance_to_bound=9, outward_z=-high), "CONTINUE")
        named = spsa_read.judge(figures(z=(2.1, 0, 0, 0), distance_to_bound=9, outward_z=2.1), SCHEDULE, Rule())
        self.assertEqual((named["verdict"], named["rail_candidates"]), ("STOP_QUIET", ["a"]))

    def test_a_narrow_range_has_two_near_ends(self):
        inward = {"distance_to_bound": 5, "perturbation": 10, "z": -4.0, "outward_z": -4.0}
        self.assertEqual(spsa_read.outward(inward, 0, 12), 4.0)
        self.assertEqual(spsa_read.outward(inward, 0, 100), -4.0)

    def test_faults(self):
        self.assertEqual(self.verdict(faults={"engine_a": 1}, distance_to_bound=0, outward_z=9.0), "FAULT")
        self.assertEqual(self.verdict(at=2500, faults={"engine_a": 1}), "FAULT")
        self.assertEqual(self.verdict(faults={"engine_a": 2}, accepted={"faults": {"engine_a": 2}}), "STOP_QUIET")
        self.assertEqual(self.verdict(faults={"engine_a": 3}, accepted={"faults": {"engine_a": 2}}), "FAULT")

    def test_figures_of_another_tune(self):
        for stated, reason in (({"ceiling": 5000}, "different tunes"), ({"window": 500}, "not the window")):
            with self.assertRaisesRegex(Refused, reason):
                self.verdict(**stated)

    def test_the_forecast_floor(self):
        # The recorded floors of a quiet read at 2,000 for the next 2,000 iterations,
        # at a mean squared score of 11.6.
        for r_end, floors in ((0.0031, (3.6, 5.0, 6.9, 9.0)), (0.00155, (1.8, 2.5, 3.5, 4.5))):
            schedule = spsa_read.Schedule(6000, 0.601, 0.102, 600.0, r_end, {})
            factor = spsa_read.forecast_factor(schedule, range(1000, 2000), range(2000, 4000), 11.6, 695 / 60)
            for n, floor in zip((8, 15, 29, 49), floors):
                self.assertAlmostEqual(2 * factor * math.sqrt(2 * n), floor, places=1)

    def test_a_forecast_is_scored_against_both_errors(self):
        made = [{"at": 200, "forecast": {"segment": [200, 400], "elo": elo, "sd": 1.0}} for elo in (13.0, 15.0)]
        later = {"at": 300, "forecast": {"segment": [300, 600], "elo": 1.0, "sd": 1.0}}
        gain = lambda low, high: {"elo": 10.0, "null_sd": 2.0}
        near, far = (spsa_read.score_forecasts([record, later], 400, gain) for record in made)
        self.assertEqual([len(near), near[0]["within_two_sd"], far[0]["within_two_sd"]], [1, True, False])
        self.assertIn("may be used", spsa_read.forecast_status(near * 3))
        self.assertIn("1 of 3", spsa_read.forecast_status(near))
        self.assertIn("outside", spsa_read.forecast_status([*near * 2, *far]))


class TheRecord(unittest.TestCase):
    """Whole reads of a run directory, with the runner's answers in place of a runner."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.run_dir = pathlib.Path(folder.name)
        knobs = [{"name": name, "min": 0, "max": 100} for name in "abcd"]
        (self.run_dir / "spsa-schedule.json").write_text(json.dumps({"r_end": 0.00155, "knobs": knobs, "schedule": {
            "iterations": 6000, "alpha": 0.601, "gamma": 0.102, "stability_constant": 600.0}}), encoding="utf-8")
        self.stated: dict = {}

    def tool(self, *args) -> dict:
        def answer(command):
            at = command[command.index("--to") + 1] if "--to" in command else 2000
            window = at - command[command.index("--from") + 1] if "--from" in command else 1000
            return 0, {"report": figures(**{"at": at, "window": window, **self.stated})}
        said = io.StringIO()
        with mock.patch.object(spsa_read, "pinned_cli", return_value=mock.Mock(json=answer)), \
             contextlib.redirect_stdout(said):
            spsa_read.main([str(self.run_dir), *map(str, args), "--json"])
        return json.loads(said.getvalue()) if said.getvalue().startswith("{") else {}

    def records(self) -> list[str]:
        return [record["verdict"] for record in spsa_read.load_records(self.run_dir)]

    def test_a_stop_writes_theta_and_the_same_read_adds_nothing(self):
        for _ in range(2):
            self.tool("--at", 2000, "--record")
        self.assertEqual(self.records(), ["STOP_QUIET"])
        self.assertEqual((self.run_dir / "theta-2000.txt").read_text().splitlines()[0], "setoption name a value 50")
        self.assertIn("a = 50", (self.run_dir / "theta-2000.toml").read_text())
        self.stated = {"excess": 1.0}
        with self.assertRaisesRegex(Refused, "another read at 2000"):
            self.tool("--at", 2000, "--record")

    def test_a_live_read_writes_theta_only_when_told(self):
        self.stated = {"z": (0, 5, 0, 0)}
        self.tool("--at", 2000, "--record")
        self.assertFalse(list(self.run_dir.glob("theta-*")))
        self.tool("--at", 2000, "--record", "--write-theta")
        self.assertTrue((self.run_dir / "theta-2000.txt").is_file())

    def test_a_read_between_checkpoints_is_not_kept(self):
        self.assertEqual(self.tool("--at", 2500, "--record")["verdict"], "INTERIM")
        self.assertEqual(self.records(), [])

    def test_accepting_faults(self):
        with self.assertRaisesRegex(Refused, "not a FAULT"):
            self.tool("--accept-faults", "one hold of the system")
        self.stated = {"faults": {"time_losses_a": 1}}
        self.tool("--at", 2000, "--record")
        with self.assertRaisesRegex(Refused, "say what the faults were"):
            self.tool("--accept-faults", "ok")
        self.tool("--accept-faults", "one hold of the system")
        self.tool("--at", 2000, "--record")
        self.assertEqual(self.records(), ["FAULT", "STOP_QUIET"])

    def test_an_earlier_projects_acceptance_is_known(self):
        path = self.run_dir / spsa_read.ACCEPTED
        path.write_text('{"schema": "engine-spsa-faults-accepted-v1", "faults": {}}', encoding="utf-8")
        self.assertEqual(spsa_read.load_accepted(self.run_dir)["faults"], {})
        path.write_text('{"schema": "something"}', encoding="utf-8")
        with self.assertRaisesRegex(Refused, "no acceptance"):
            spsa_read.load_accepted(self.run_dir)

    def test_a_runner_that_cannot_vouch_for_the_run(self):
        for changed, reason in (({"integrity": {"worst_deviation": 1.0, "tolerance": 1e-6}}, "does not replay"),
                                ({"schema": "other"}, "this tool knows")):
            with self.assertRaisesRegex(Refused, reason):
                spsa_read.runner_figures(mock.Mock(json=lambda _: (0, {"report": {**figures(), **changed}})), self.run_dir)
        with self.assertRaisesRegex(Refused, "exited 3"):
            spsa_read.runner_figures(mock.Mock(json=lambda _: (3, {})), self.run_dir)
        with self.assertRaisesRegex(Refused, "first window"):
            self.tool("--at", 500)


if __name__ == "__main__":
    unittest.main()
