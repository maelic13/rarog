"""Tests for tools/spsa_read.py: rule 7c's verdict on the runner's `spsa read`.

The figures (z, excess, gain, clamp counts, the journal's replay) are the
pinned runner's and are tested there and in E.18's parity read; here the
runner's reads are written by hand for synthetic runs, so every verdict, rail
and record rule is exercised on figures chosen to sit either side of its line.
Rarog's finished tunes, where they are on disk with the runner staged, are
read through the runner itself and pinned to their recorded reads."""

from __future__ import annotations

import importlib.util
import json
import math
import pathlib
import random
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]
RESULTS = ROOT / "local" / "tools" / "results"


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    assert spec.loader
    sys.modules[name] = module  # dataclasses resolve their module by name
    spec.loader.exec_module(module)
    return module


sr = load("spsa_read", ROOT / "tools" / "spsa_read.py")
GAMMA = 0.102


class StatisticTests(unittest.TestCase):
    def test_familywise_lines(self):
        for n, line in ((8, 2.73), (15, 2.93), (29, 3.13), (49, 3.28)):
            self.assertAlmostEqual(sr.familywise_line(n), line, places=2)

    def test_forecast_floor_matches_the_recorded_shape(self):
        # B.5.6 forecast.txt: the floor of a quiet read at 2,000 for the next
        # 2,000 iterations at a mean D^2 of 11.6.
        elo = sr.elo_per_d(30)
        for r_end, floors in ((0.0031, (3.6, 5.0, 6.9, 9.0)), (0.00155, (1.8, 2.5, 3.5, 4.5))):
            schedule = sr.Schedule(6000, 0.601, GAMMA, 600.0, r_end)
            factor = sr.forecast_factor(schedule, range(1000, 2000), range(2000, 4000), 11.6, elo)
            for n, floor in zip((8, 15, 29, 49), floors):
                self.assertAlmostEqual(2 * factor * math.sqrt(2 * n), floor, places=1)

    def test_rounding_is_the_runners(self):
        for value, expected in ((2.5, 3), (-2.5, -3), (2.4999, 2), (-0.5, -1), (7.945, 8)):
            self.assertEqual(sr.round_half_away(value), expected)

    def test_a_forecast_is_scored_against_the_combined_sd(self):
        # A gain read 3 Elo from its forecast: outside twice the forecast's own
        # SD of 1, inside twice the combined SD once the gain read's noise counts.
        def reads(lo, hi):
            return {"gain": {"window": {"elo": 10.0, "null_sd": 2.0, "span": [lo, hi]}}}
        near = {"at": 200, "forecast": {"segment": [200, 400], "elo": 13.0, "sd": 1.0}}
        far = {"at": 200, "forecast": {"segment": [200, 400], "elo": 15.0, "sd": 1.0}}
        later = {"at": 400, "forecast": {"segment": [400, 600], "elo": 1.0, "sd": 1.0}}
        scored = sr.score_forecasts(reads, [near, far, later], 400)
        self.assertEqual(len(scored), 2)            # the segment not yet played is not scored
        self.assertAlmostEqual(scored[0]["combined_sd"], math.sqrt(5.0), places=2)
        self.assertTrue(scored[0]["within_two_sd"])       # outside twice its own SD, inside the combined
        self.assertFalse(scored[1]["within_two_sd"])


# --------------------------------------------------------------------------
# synthetic runs: the run's files, and the runner's reads written by hand

NO_FAULTS = {"engine_a": 0, "engine_b": 0, "time_losses_a": 0, "time_losses_b": 0, "infrastructure": 0}


def simulate(directory: pathlib.Path, *, gradients, starts, bounds, c0, ceiling=3000, completed=None,
             games=6, seed=57001, faults=None, overlap=0, clamped=None):
    """Write the files a tune leaves that the reader reads besides the runner's
    read: the schedule, the resolved games an iteration, games.jsonl and the
    runner's history with its clamp counts (`clamped[i]`, the share of
    iterations with an arm of i clamped). Each game is won by the plus side
    with probability 0.3 + b and lost with 0.3 - b, b = 0.5 * sum(g_i * sign_i)."""
    rng = random.Random(seed)
    completed = ceiling if completed is None else completed
    n = len(gradients)
    schedule = sr.Schedule(ceiling, 0.601, GAMMA, ceiling / 10.0, 0.00155)
    centres = [list(map(float, starts))]
    games_out = []
    for k in range(completed):
        delta = [rng.choice((-1, 1)) for _ in range(n)]
        bias = 0.5 * sum(g * d for g, d in zip(gradients, delta))
        win, loss = 0.3 + bias, 0.3 - bias
        score = 0
        for game in range(games):
            u = rng.random()
            result = "plus" if u < win else "minus" if u < win + loss else "draw"
            score += (result == "plus") - (result == "minus")
            plus_white = game % 2 == 0
            white_result = {"plus": "WhiteWin" if plus_white else "BlackWin",
                            "minus": "BlackWin" if plus_white else "WhiteWin", "draw": "Draw"}[result]
            games_out.append({"game": {"iteration": k, "white": "a" if plus_white else "b",
                                       "result": white_result, "sample": "official", "scorable": True}})
        r = schedule.ratio(k)
        centres.append([min(max(centres[-1][i] + c0[i] * schedule.perturbation_factor(k) * r * score * delta[i],
                                bounds[i][0]), bounds[i][1]) for i in range(n)])
    names = [f"K{i}" for i in range(n)]
    plan = {
        "schedule": {"iterations": ceiling, "alpha": 0.601, "gamma": GAMMA, "stability_constant": ceiling / 10.0},
        "r_end": 0.00155,
        "knobs": [{"name": names[i], "min": bounds[i][0], "max": bounds[i][1], "c0": c0[i],
                   "c_end": c0[i] * ceiling ** -GAMMA} for i in range(n)],
    }
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "spsa-schedule.json").write_text(json.dumps(plan), encoding="utf-8")
    (directory / "resolved-config.json").write_text(json.dumps({"settings": {"games_per_iteration": games}}),
                                                    encoding="utf-8")
    with (directory / "games.jsonl").open("w", encoding="utf-8") as handle:
        for item in games_out:
            handle.write(json.dumps(item) + "\n")
    shares = clamped or [0.0] * n
    history = {"report": {"run_status": "completed" if completed == ceiling else "stopped",
                          "completed_iterations": completed, "planned_iterations": ceiling, "overlap": overlap,
                          "knobs": names,
                          "rows": [{"iteration": k, "centers": c, "clamped_at_min": [0] * n,
                                    "clamped_at_max": [int(round(s * k)) for s in shares]}
                                   for k, c in enumerate(centres)]}}
    (directory / "history.json").write_text(json.dumps(history), encoding="utf-8")
    (directory / "faults.json").write_text(json.dumps(faults or NO_FAULTS), encoding="utf-8")
    (directory / "reads").mkdir(exist_ok=True)
    return directory


def write_read(directory: pathlib.Path, lo: int, hi: int, z, *, excess=None, gain=(0.0, 3.0),
               window_gain=(0.0, 3.0), centres=None, faults=None, deviation=0.0, window=None, names=None,
               values=None):
    """The runner's `spsa read --json --from lo --to hi` of a synthetic run."""
    plan = json.loads((directory / "spsa-schedule.json").read_text(encoding="utf-8"))
    history = json.loads((directory / "history.json").read_text(encoding="utf-8"))["report"]
    knobs = plan["knobs"]
    at_centres = centres or history["rows"][hi]["centers"]
    coordinates = []
    for i, knob in enumerate(knobs):
        centre = float(at_centres[i])
        perturbation = knob["c0"] * hi ** -GAMMA
        coordinates.append({
            "name": (names or [k["name"] for k in knobs])[i], "z": z[i], "elo_across_perturbation": 0.0,
            "centre": centre, "value": (values or {}).get(i, sr.round_half_away(centre)),
            "start": float(history["rows"][0]["centers"][i]), "perturbation": perturbation,
            "distance_to_bound": min(centre - knob["min"], knob["max"] - centre), "outward_z": 0.0,
            "clamp_share": 0.0,
        })
    n = len(knobs)
    report = {
        "type": "spsa-read", "run_directory": str(directory),
        "report": {
            "run_status": history["run_status"], "schema": "colosseum-spsa-read-v1",
            "window": window or [lo, hi], "completed_iterations": history["completed_iterations"],
            "planned_iterations": plan["schedule"]["iterations"], "coordinate_count": n,
            "games_per_iteration": 6, "elo_per_unit_score": 695 / 12, "coordinate_se_elo": 1.5,
            "max_abs_z": max(abs(x) for x in z),
            "excess": sum(x * x for x in z) - n if excess is None else excess,
            "excess_in_sd": 0.0,
            "gain": {"segment": 500, "null_reps": 3, "null_seed": 1, "null_stream": "spsa-read-null",
                     "since_start": {"span": [0, hi], "elo": gain[0], "null_sd": gain[1]},
                     "window": {"span": [lo, hi], "elo": window_gain[0], "null_sd": window_gain[1]}},
            "coordinates": coordinates,
            "faults": faults or json.loads((directory / "faults.json").read_text(encoding="utf-8")),
            "integrity": {"compared": ["checkpoint"], "worst_deviation": deviation, "tolerance": 1e-6},
        },
    }
    (directory / "reads" / f"read-{lo}-{hi}.json").write_text(json.dumps(report), encoding="utf-8")


QUIET = dict(gradients=[0.0, 0.0, 0.0, 0.0], starts=[50, 50, 50, 50], bounds=[(0, 100)] * 4, c0=[8.0] * 4)
LIVE = dict(gradients=[0.12, 0.0, 0.0, 0.0], starts=[30, 50, 50, 50], bounds=[(0, 100)] * 4, c0=[8.0] * 4)


def at_bound(directory, centre, bounds=(0, 100)):
    """Coordinate 0's centre at `centre` from iteration 2,000 on, the others mid-range."""
    history = json.loads((directory / "history.json").read_text(encoding="utf-8"))
    for row in history["report"]["rows"][2000:]:
        row["centers"][0] = centre
    (directory / "history.json").write_text(json.dumps(history), encoding="utf-8")
    plan = json.loads((directory / "spsa-schedule.json").read_text(encoding="utf-8"))
    plan["knobs"][0]["min"], plan["knobs"][0]["max"] = bounds
    (directory / "spsa-schedule.json").write_text(json.dumps(plan), encoding="utf-8")


class SyntheticRunTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def make(self, name, spec=QUIET, **extra):
        return simulate(self.root / name, **spec, **extra)

    def read(self, directory, at=2000, **kw):
        run = sr.load_run(directory, cli=None, history_json=directory / "history.json")
        reads = sr.Reads(directory, None, 3, directory / "reads")
        return run, sr.read(run, reads, at, **kw)

    def test_a_quiet_window_stops(self):
        directory = self.make("quiet")
        write_read(directory, 1000, 2000, [0.5, -1.1, 0.3, 1.0])
        _, result = self.read(directory)
        self.assertFalse(result["live"])
        self.assertEqual(result["verdict"], "STOP_QUIET")
        self.assertEqual([c["theta"] for c in result["coordinates"]],
                         [sr.round_half_away(c["centre"]) for c in result["coordinates"]])

    def test_a_coordinate_past_the_line_continues_to_the_ceiling(self):
        directory = self.make("live", LIVE)
        line = sr.familywise_line(4)
        write_read(directory, 1000, 2000, [line + 0.5, 0.1, -0.2, 0.0], gain=(9.0, 2.0))
        write_read(directory, 2000, 3000, [line + 0.5, 0.1, -0.2, 0.0])
        write_read(directory, 1500, 2500, [line + 0.5, 0.1, -0.2, 0.0])
        _, first = self.read(directory)
        self.assertEqual(first["verdict"], "CONTINUE")
        self.assertEqual(first["over_line"], ["K0"])
        self.assertEqual(first["gain"], {"elo": 9.0, "null_sd": 2.0, "span": [0, 2000], "null_reps": 3})
        self.assertEqual(first["forecast"]["segment"], [2000, 3000])
        self.assertGreater(first["forecast"]["elo"], 0)
        self.assertIsNotNone(first["floor"]["forecast_two_sd_elo"])
        self.assertAlmostEqual(first["floor"]["coordinate_elo"], round(line * 1.5, 2))
        _, ceiling = self.read(directory, 3000)
        self.assertEqual(ceiling["verdict"], "STOP_CEILING")
        # No segment follows the ceiling, so no forecast floor is claimed there.
        self.assertIsNone(ceiling["floor"]["forecast_two_sd_elo"])
        self.assertIn("the ceiling is reached", sr.render(ceiling))
        self.assertEqual(self.read(directory, 2500)[1]["verdict"], "INTERIM")

    def test_the_excess_alone_makes_a_window_live(self):
        directory = self.make("excess")
        write_read(directory, 1000, 2000, [1.9, -1.9, 1.9, -1.9])     # 10.4 against the line 5.66
        _, result = self.read(directory)
        self.assertEqual(result["over_line"], [])
        self.assertTrue(result["live"])
        self.assertEqual(result["verdict"], "CONTINUE")

    def test_an_outward_push_past_the_line_is_a_rail(self):
        line = sr.familywise_line(4)
        for name, centre, push in (("max", 98.0, line + 0.5), ("min", 2.0, -(line + 0.5))):
            directory = self.make(f"rail-{name}")
            at_bound(directory, centre)
            write_read(directory, 1000, 2000, [push, 0.0, 0.0, 0.0])
            _, result = self.read(directory)
            with self.subTest(bound=name):
                self.assertEqual(result["rails"], ["K0"])
                self.assertEqual(result["verdict"], "STOP_RAIL")

    def test_a_weak_outward_push_is_a_candidate_and_stops_nothing(self):
        directory = self.make("candidate")
        at_bound(directory, 98.0)
        write_read(directory, 1000, 2000, [2.2, 0.0, 0.0, 0.0])     # under the line 2.49
        _, result = self.read(directory)
        self.assertEqual(result["rails"], [])
        self.assertEqual(result["rail_candidates"], ["K0"])
        self.assertEqual(result["verdict"], "STOP_QUIET")

    def test_an_inward_push_near_a_bound_is_no_rail(self):
        directory = self.make("inward")
        at_bound(directory, 98.0)
        write_read(directory, 1000, 2000, [-(sr.familywise_line(4) + 0.5), 0.0, 0.0, 0.0])
        _, result = self.read(directory)
        self.assertEqual(result["rails"], [])
        self.assertEqual(result["rail_candidates"], [])
        self.assertEqual(result["verdict"], "CONTINUE")

    def test_near_both_bounds_of_a_narrow_range_either_push_is_outward(self):
        # A perturbation of about 3.7 against a range of 5: the centre is near both.
        directory = self.make("narrow")
        at_bound(directory, 2.5, bounds=(0, 5))
        write_read(directory, 1000, 2000, [-(sr.familywise_line(4) + 0.5), 0.0, 0.0, 0.0])
        self.assertEqual(self.read(directory)[1]["rails"], ["K0"])

    def test_faults_stop_the_read(self):
        directory = self.make("fault", faults=dict(NO_FAULTS, time_losses_a=1))
        write_read(directory, 1000, 2000, [0.0] * 4)
        self.assertEqual(self.read(directory)[1]["verdict"], "FAULT")

    def test_an_overlapped_tunes_clamps_are_the_runners_count(self):
        directory = self.make("overlap", overlap=2, clamped=[0.25, 0.0, 0.0, 0.005])
        write_read(directory, 1000, 2000, [0.0] * 4)
        run, result = self.read(directory)
        self.assertEqual(run.overlap, 2)
        self.assertEqual(result["overlap"], 2)
        self.assertAlmostEqual(result["coordinates"][0]["arm_clamped_share"], 0.25)
        self.assertEqual(result["clamped_over_one_percent"], ["K0"])

    def test_the_runners_read_is_checked_before_it_is_used(self):
        directory = self.make("checks")
        cases = {
            "replay": dict(deviation=1e-3),
            "window": dict(window=[999, 2000]),
            "names": dict(names=["K0", "K1", "K2", "X"]),
            "centre": dict(centres=[51.0, 50.0, 50.0, 50.0]),
            "rounding": dict(values={0: 7}),
        }
        for name, change in cases.items():
            write_read(directory, 1000, 2000, [0.0] * 4, **change)
            with self.subTest(check=name), self.assertRaises(sr.ReadError):
                self.read(directory)

    def test_a_partial_iteration_is_refused(self):
        directory = self.make("short", completed=2000)
        lines = (directory / "games.jsonl").read_text(encoding="utf-8").splitlines()
        (directory / "games.jsonl").write_text("\n".join(lines[:-1]) + "\n", encoding="utf-8")
        with self.assertRaisesRegex(sr.ReadError, "scored games"):
            sr.load_run(directory, cli=None, history_json=directory / "history.json")

    def test_a_read_past_the_completed_iterations_is_refused(self):
        directory = self.make("midrun", LIVE, completed=2200)
        write_read(directory, 1000, 2000, [0.0] * 4)
        write_read(directory, 1200, 2200, [0.0] * 4)
        self.assertEqual(self.read(directory)[1]["verdict"], "STOP_QUIET")
        self.assertEqual(self.read(directory, 2200)[1]["verdict"], "INTERIM")
        with self.assertRaises(sr.ReadError):
            self.read(directory, 2300)

    def test_the_record_is_kept_once_and_scores_its_forecast(self):
        directory = self.make("record", LIVE)
        line = sr.familywise_line(4)
        write_read(directory, 1000, 2000, [line + 0.5, 0.0, 0.0, 0.0])
        write_read(directory, 2000, 3000, [line + 0.5, 0.0, 0.0, 0.0], window_gain=(1.0, 2.0))
        _, first = self.read(directory)
        self.assertEqual(sr.record(directory, first), "recorded")
        self.assertEqual(sr.record(directory, first), "already recorded")
        with self.assertRaisesRegex(sr.ReadError, "different read"):
            sr.record(directory, dict(first, verdict="STOP_QUIET"))
        reads = sr.Reads(directory, None, 3, directory / "reads")
        scored = sr.score_forecasts(reads, sr.load_records(directory), 3000)
        self.assertEqual([s["segment"] for s in scored], [[2000, 3000]])
        self.assertEqual(scored[0]["gain_read"], 1.0)
        self.assertIn("1 of 3", sr.forecast_status(scored))
        written = sr.write_theta(directory, self.read(directory, 3000)[1])
        text = written[0].read_text(encoding="utf-8")
        self.assertIn("setoption name K0 value", text)
        self.assertEqual(len(text.splitlines()), 4)


class CommandLineTests(unittest.TestCase):
    """The reader as the wrapper runs it: --record, theta at a stop only."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def invoke(self, directory, *extra):
        return subprocess.run([sys.executable, str(ROOT / "tools" / "spsa_read.py"), str(directory),
                               "--history-json", str(directory / "history.json"),
                               "--reads-dir", str(directory / "reads"), *extra], capture_output=True, text=True)

    def read(self, directory, *extra):
        process = self.invoke(directory, "--at", "2000", "--record", "--json", *extra)
        self.assertEqual(process.returncode, 0, process.stderr)
        return json.loads(process.stdout)

    def test_theta_is_written_at_a_stop_and_by_the_maintainer_only(self):
        line = sr.familywise_line(4)
        quiet = simulate(self.root / "quiet", **QUIET)
        write_read(quiet, 1000, 2000, [0.0] * 4)
        self.assertEqual(self.read(quiet)["verdict"], "STOP_QUIET")
        self.assertTrue((quiet / "theta-2000.txt").is_file())
        rail = simulate(self.root / "rail", **QUIET)
        at_bound(rail, 98.0)
        write_read(rail, 1000, 2000, [line + 0.5, 0.0, 0.0, 0.0])
        self.assertEqual(self.read(rail)["verdict"], "STOP_RAIL")
        self.assertFalse((rail / "theta-2000.txt").exists())
        live = simulate(self.root / "live", **LIVE)
        write_read(live, 1000, 2000, [line + 0.5, 0.0, 0.0, 0.0])
        self.assertEqual(self.read(live)["verdict"], "CONTINUE")
        self.assertFalse((live / "theta-2000.txt").exists())
        self.assertEqual(self.read(live, "--write-theta")["record"], "already recorded")
        self.assertTrue((live / "theta-2000.txt").is_file())

    def test_the_maintainer_accepts_a_fault_after_its_checkpoint(self):
        one_forfeit = dict(NO_FAULTS, engine_a=1, time_losses_a=1)
        run = simulate(self.root / "forfeit", **QUIET, faults=one_forfeit)
        write_read(run, 1000, 2000, [0.0] * 4)

        def accept(reason):
            return subprocess.run([sys.executable, str(ROOT / "tools" / "spsa_read.py"), str(run),
                                   "--accept-faults", reason], capture_output=True, text=True)

        # Nothing to accept before the checkpoint has read the fault.
        self.assertEqual(accept("one time forfeit during a host update").returncode, 2)
        self.assertEqual(self.read(run)["verdict"], "FAULT")
        self.assertFalse((run / "theta-2000.txt").exists())
        self.assertEqual(self.read(run)["record"], "already recorded")
        # The reason is required, in words.
        self.assertEqual(accept("ok").returncode, 2)
        self.assertFalse((run / sr.ACCEPT_FILE).exists())
        accepted = accept("one time forfeit at iteration 19 during a host update; it moves no centre by 0.01 step")
        self.assertEqual(accepted.returncode, 0, accepted.stderr)
        acceptance = json.loads((run / sr.ACCEPT_FILE).read_text(encoding="utf-8"))
        self.assertEqual(acceptance["faults"], one_forfeit)
        self.assertEqual(acceptance["at"], 2000)
        # The same checkpoint now reads its real verdict, recorded after the FAULT.
        after = self.read(run)
        self.assertEqual(after["verdict"], "STOP_QUIET")
        self.assertIn("fault acceptance", after["record"])
        self.assertIn("host update", after["faults_accepted"]["reason"])
        self.assertTrue((run / "theta-2000.txt").is_file())
        self.assertEqual([r["verdict"] for r in sr.load_records(run)], ["FAULT", "STOP_QUIET"])
        self.assertIn("accepted by the maintainer", (run / "spsa-read.txt").read_text(encoding="utf-8"))
        self.assertEqual(self.read(run)["record"], "already recorded")
        # A read that is not a FAULT leaves nothing to accept.
        self.assertEqual(accept("a second acceptance with nothing new to accept").returncode, 2)
        # A fault beyond the accepted counts is a FAULT again.
        write_read(run, 1000, 2000, [0.0] * 4, faults=dict(one_forfeit, engine_a=2, time_losses_a=2))
        again = sr.read(sr.load_run(run, cli=None, history_json=run / "history.json"),
                        sr.Reads(run, None, 3, run / "reads"), 2000)
        self.assertEqual(again["verdict"], "FAULT")
        self.assertEqual(again["faults_unaccepted"], {"engine_a": 2, "time_losses_a": 2})
        self.assertIsNone(again["faults_accepted"])

    def test_a_read_between_checkpoints_is_not_recorded(self):
        # The wrapper takes the record's last line as the tune's state, and
        # the first three recorded forecasts decide whether it may be used.
        live = simulate(self.root / "peek", **LIVE, completed=2500)
        write_read(live, 1500, 2500, [0.0] * 4)
        process = self.invoke(live, "--record", "--json")
        self.assertEqual(process.returncode, 0, process.stderr)
        result = json.loads(process.stdout)
        self.assertEqual(result["at"], 2500)
        self.assertEqual(result["verdict"], "INTERIM")
        self.assertIn("not recorded", result["record"])
        self.assertFalse((live / "spsa-read.jsonl").exists())
        self.assertFalse((live / "theta-2500.txt").exists())

    def test_an_error_exits_2(self):
        directory = simulate(self.root / "bad", **QUIET)
        write_read(directory, 1000, 2000, [0.0] * 4, deviation=0.5)
        process = self.invoke(directory, "--at", "2000")
        self.assertEqual(process.returncode, 2)
        self.assertIn("replay disagrees", process.stderr)


# --------------------------------------------------------------------------
# Rarog's finished Colosseum tunes, read through the pinned runner where both
# are on disk (local/tools/results is not in Git and CI stages no runner, so
# CI skips these)

RECORDED = {
    # At iteration 2,000 with the production checkpoints (window 1,000, first
    # 2,000): max |z|, the familywise line, excess SD, the coordinates over
    # the line and the verdict. Read 2026-11-13 by this reader's predecessor
    # (analysis/spsa_method_adoption_2026-11-13.md) and RAR-S149's on
    # 2026-12-16; they pin it.
    "b27all-spsa": (2.57, 3.42, 1.4, [], "STOP_QUIET"),
    "b33m-spsa-1": (2.22, 3.19, -1.2, [], "STOP_QUIET"),
    "b33m-spsa-2": (2.02, 3.19, 0.3, [], "STOP_QUIET"),
    "b33r-spsa-1": (3.70, 3.19, 0.8, ["CoreSingularMargin"], "FAULT"),
    "b43-spsa-1": (2.79, 2.91, 1.4, [], "STOP_QUIET"),
    "c10-long": (3.50, 3.42, 1.9, ["QsDeltaMargin"], "CONTINUE"),
    "d14-spsa-block1": (2.28, 2.88, 0.4, [], "STOP_QUIET"),
    "rar-e24-block": (2.69, 3.12, 0.6, [], "STOP_QUIET"),
    "rar-e25-block": (2.90, 3.12, 2.2, [], "STOP_CEILING"),
    "rar-r21-fit": (2.49, 2.93, 0.8, [], "STOP_QUIET"),
    "rar-s149-fit": (3.24, 3.60, 1.4, [], "STOP_QUIET"),
}


@unittest.skipUnless(sr.DEFAULT_CLI.is_file() and all((RESULTS / run).is_dir() for run in RECORDED),
                     "the recorded tunes or the staged runner are not on disk")
class RecordedTuneTests(unittest.TestCase):
    def test_the_recorded_reads_at_2000(self):
        for name, (max_z, line, excess, over, verdict) in RECORDED.items():
            directory = RESULTS / name
            run = sr.load_run(directory, cli=sr.DEFAULT_CLI)
            result = sr.read(run, sr.Reads(directory, sr.DEFAULT_CLI, 3), 2000)
            with self.subTest(run=name):
                self.assertAlmostEqual(result["max_abs_z"], max_z, places=2)
                self.assertAlmostEqual(result["familywise_line"], line, places=2)
                self.assertAlmostEqual(result["excess_sd"], excess, places=1)
                self.assertEqual(result["over_line"], over)
                self.assertEqual(result["verdict"], verdict)


if __name__ == "__main__":
    unittest.main()
