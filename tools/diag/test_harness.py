"""Every refusal of tools/harness.py, colosseum.py, build_test.py, datagen.py and spsa_surface.py, watched as it fires.

    python tools/diag/test_harness.py

A guard nobody has seen fail is a comment. Each case breaks one input. The first
part needs no engine and no runner. The second, `LiveDryRuns`, resolves every mode
on the staged runner with builds of this project and plays nothing; it is skipped
where they are not staged.
"""

from __future__ import annotations

import contextlib
import copy
import io
import json
import os
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

TOOLS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
import build_test  # noqa: E402
import colosseum  # noqa: E402
import datagen  # noqa: E402
import harness  # noqa: E402
import spsa_surface  # noqa: E402
from harness import Build, Refused  # noqa: E402

PROJECT = {"busy_processes": ["engine*"], "tune_fixed_options": {"Hash": "64", "Threads": "1"}}


def build(**changes) -> Build:
    fields = {"path": pathlib.Path("x.exe"), "sha256": "A" * 64, "tier": "pext", "pgo": True, "kind": "release",
              "arm": None, "git_sha": "abc123", "git_dirty": False, "compiler": "cc 1", "bench_nodes": 100}
    return Build(**{**fields, **changes})


class FakeRunner:
    """Answers each command by its first word."""

    def __init__(self, **answers):
        self.answers = answers

    def json(self, args):
        return self.answers[args[0].replace("-", "_")]


class Case(unittest.TestCase):
    def refuses(self, reason: str):
        return self.assertRaisesRegex(Refused, reason)


class Sidecars(Case):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.engine = pathlib.Path(folder.name) / "engine-v1.2-dev.exe"
        self.engine.write_bytes(b"program")
        self.stated = {"schema_version": 3, "engine": self.engine.name, "binary_sha256": harness.sha256(self.engine),
                       "tier": "pext", "pgo": True, "kind": "release", "arm": {"option": "PAGES", "state": "ON"},
                       "git_sha": "abc123", "git_dirty": False, "compiler": "cc 1", "verification": "bench",
                       "bench_nodes": 100, "something_else": 1}

    def read(self, **changes) -> Build:
        harness.sidecar_path(self.engine).write_text(json.dumps({**self.stated, **changes}), encoding="utf-8")
        return harness.read_sidecar(self.engine)

    def test_a_good_one_is_read(self):
        self.assertEqual(self.read().bench_nodes, 100)
        self.assertIn("PAGES=ON", self.read().flavor)

    def test_schema_2_is_read(self):
        old = {"schema_version": 2, "compiler": None, "rustc": "rustc 1"}
        self.assertEqual((self.read(**old, flavor="pext-pgo").kind, self.read(**old, flavor="pext-pgo").pgo),
                         ("release", True))
        self.assertEqual((self.read(**old, flavor="pext-nopgo").pgo, self.read(**old, flavor="a-tune").kind),
                         (False, "tune"))
        self.assertEqual(self.read(**old, flavor="a-tune").compiler, "rustc 1")

    def test_the_name_keeps_its_dots(self):
        self.assertEqual(harness.sidecar_path("a/engine-v1.2.exe").name, "engine-v1.2.json")
        self.assertEqual(harness.sidecar_path("a/engine-v1.2").name, "engine-v1.2.json")

    def test_refusals(self):
        with self.refuses("no sidecar"):
            harness.read_sidecar(self.engine)
        for changes, reason in (({"binary_sha256": "B" * 64}, "another binary"), ({"engine": "other.exe"}, "names other"),
                                ({"verification": "build-only"}, "never run"), ({"schema_version": 1}, "schema 1")):
            with self.subTest(reason), self.refuses(reason):
                self.read(**changes)

    def test_the_registration(self):
        harness.check_build(build(), 100, "abc")
        harness.check_build(build(git_dirty=True), 100, allow_dirty=True)
        for broken, bench, revision, reason in ((build(git_dirty=True), 100, "", "uncommitted"),
                                                (build(), 101, "", "wrong fingerprint"),
                                                (build(), 100, "def", "wrong revision")):
            with self.subTest(reason), self.refuses(reason):
                harness.check_build(broken, bench, revision)

    def test_the_arms(self):
        harness.check_arms(build(), build(sha256="B" * 64))
        for changes, reason in (({"tier": "avx2"}, "built differently"), ({"pgo": False}, "built differently"),
                                ({"kind": "tune"}, "built differently"), ({"compiler": "cc 2"}, "different compilers")):
            with self.subTest(changes), self.refuses(reason):
                harness.check_arms(build(), build(**changes))


class RunnerAndHost(Case):
    def test_the_pin(self):
        with tempfile.TemporaryDirectory() as folder:
            cli, pin = pathlib.Path(folder) / "cli", pathlib.Path(folder) / "pin.json"
            with self.refuses("no runner pin"):
                harness.read_pin(pin)
            pin.write_text('{"builds": {}}', encoding="utf-8")
            with self.refuses("pins no runner"):
                harness.read_pin(pin)
            builds = {harness.this_platform(): {"sha256": "A" * 64}}
            pin.write_text(json.dumps({"builds": builds, "version": "x 9.9.9", "revision": "r"}), encoding="utf-8")
            with self.refuses("no runner at"):
                harness.pinned_cli(cli=cli, pin=pin)
            cli.write_bytes(b"another build")
            with self.refuses("not the pinned"):
                harness.pinned_cli(cli=cli, pin=pin)

    def test_the_repositorys_pin_covers_both_systems(self):
        pin = json.loads(harness.PIN.read_text(encoding="utf-8"))
        self.assertLessEqual({"windows-x64", "linux-x64"}, set(pin["builds"]))
        for stated in pin["builds"].values():
            self.assertRegex(stated["sha256"] + stated["archive_sha256"], r"^[0-9A-F]{128}$")

    def test_versions_compare_by_number(self):
        self.assertLess(harness.version_tuple("cli 0.9.0 (x)"), harness.version_tuple("0.10.0"))

    def state(self, mean: float, processes=(), allow=False):
        runner = FakeRunner(host_load=(0, {"report": {"cpus": [{"mean": mean}, {"mean": mean}]}}))
        with mock.patch.object(harness, "running_processes", return_value=list(processes)):
            return harness.assert_idle(runner, PROJECT, allow=allow)

    def test_an_idle_host(self):
        self.assertFalse(self.state(0.05, [(1, "editor")]).waived)
        self.assertTrue(self.state(0.5, allow=True).waived)
        with self.refuses("50% busy"):
            self.state(0.5)
        with self.refuses(r"Engine-A \(9\)"):
            self.state(0.0, [(9, "Engine-A")])
        with self.refuses("read no CPU"):
            harness.assert_idle(FakeRunner(host_load=(0, {"report": {"cpus": []}})), PROJECT)

    def test_this_process_is_listed_and_does_not_count(self):
        self.assertIn(os.getpid(), [pid for pid, _ in harness.running_processes()])
        self.assertFalse([line for line in harness.busy_processes(["*"]) if f"({os.getpid()})" in line])

    def test_waiting_for_quiet(self):
        loads, clock = iter([0.5, 0.0, 0.5, 0.0, 0.0, 0.0]), iter(range(0, 1000, 30))
        def runner(args):
            return 0, {"report": {"cpus": [{"mean": next(loads)}]}}
        fake = mock.Mock(json=runner)
        with mock.patch.object(harness, "running_processes", return_value=[]):
            harness.wait_quiet(fake, PROJECT, seconds=60, clock=lambda: next(clock))
            self.assertEqual(list(loads), [], "the break in the quiet started the wait again")
            busy = FakeRunner(host_load=(0, {"report": {"cpus": [{"mean": 0.9}]}}))
            ticks = iter(range(0, 10**6, 60))
            with self.refuses("was not quiet"):
                harness.wait_quiet(busy, PROJECT, max_minutes=3, clock=lambda: next(ticks))


class Faults(Case):
    GAMES = {"ours": 1000, "theirs": 1000}

    def check(self, faults=(), infrastructure=0, **limits):
        groups = [{"engine": engine, "termination": how, "kind": "k", "phase": "play", "scored_as": "loss", "games": games}
                  for engine, how, games in faults]
        report = {"faults": {"faults": groups, "infrastructure_faults": infrastructure}}
        return harness.check_faults(report, {"theirs"}, self.GAMES, **limits)

    def test_within_the_rule(self):
        self.assertEqual(self.check(), [])
        self.assertEqual(len(self.check([("ours", "TimeForfeit", 5), ("theirs", "EngineCrash", 10)])), 2)

    def test_void(self):
        for faults, reason in (([("ours", "EngineCrash", 1)], "void: ours: k in play, EngineCrash"),
                               ([("ours", "TimeForfeit", 6)], "over 0.5%"), ([("theirs", "EngineCrash", 11)], "over 1.0%"),
                               ([("nobody", "TimeForfeit", 1)], "does not name")):
            with self.subTest(reason), self.refuses(reason):
                self.check(faults)
        with self.refuses("of its own"):
            self.check(infrastructure=1)
        with self.refuses("over 0%"):
            self.check([("ours", "TimeForfeit", 1)], time_loss_percent=0)

    def test_pondering(self):
        report = {"pondering": [{"engine": "ours", "early_bestmoves": 0}, {"engine": "theirs", "early_bestmoves": 3}]}
        harness.check_pondering(report, {"theirs"})
        harness.check_pondering({}, set())
        with self.refuses("while pondering"):
            harness.check_pondering(report, set())


class Sides(Case):
    def test_controls(self):
        self.assertEqual(colosseum.Limit.clock("3+0.03").resolved, {"Increment": {"base_ms": 3000, "inc_ms": 30}})
        self.assertEqual(colosseum.Limit.clock("40/10").resolved,
                         {"MovesPerPeriod": {"moves": 40, "period_ms": 10000, "inc_ms": 0}})
        self.assertEqual(colosseum.Limit.nodes(5).args("a-"), ["--a-nodes", "5"])
        with self.refuses("no time control"):
            colosseum.Limit.clock("fast")
        with self.refuses("one control a side"):
            colosseum.side_limit("3+0.03", 1000, None)

    def side(self, options=None, limit="3+0.03", threads=1, **changes):
        made = None if changes.pop("foreign", False) else build(**changes)
        return colosseum.Side(pathlib.Path("x"), "x", options or {"Hash": "64"}, colosseum.Limit.clock(limit), threads,
                              build=made)

    def test_what_may_meet(self):
        other = {"sha256": "B" * 64}
        self.assertEqual(colosseum.check_two_arms("sprt", [self.side(), self.side(**other)]), [])
        self.assertEqual(colosseum.check_two_arms("calibrate", [self.side(), self.side()]), [])
        for changed in ({"options": {"Hash": "32"}}, {"limit": "6+0.06"}, {"threads": 4}):
            colosseum.check_two_arms("match", [self.side(), self.side(**changed)])
        tune = {"kind": "tune", "pgo": False}
        self.assertTrue(colosseum.check_two_arms("sprt", [self.side(**tune), self.side({"X": "1"}, **tune)]))
        self.assertTrue(colosseum.check_two_arms("match", [self.side(pgo=False), self.side(pgo=False, **other)]))
        self.assertTrue(colosseum.check_two_arms("match", [self.side(), self.side(foreign=True)]))

    def test_what_may_not(self):
        other, tune = {"sha256": "B" * 64}, {"kind": "tune", "pgo": False}
        for mode, a, b, reason in (
            ("sprt", self.side(), self.side(), "null pair"),
            ("sprt", self.side(), self.side(foreign=True), "is foreign"),
            ("sprt", self.side(pgo=False), self.side(pgo=False, **other), "without a profile"),
            ("match", self.side(**tune), self.side(**tune), "measures nothing"),
            ("match", self.side(**tune), self.side(**tune, **other), "two different tune builds"),
            ("match", self.side(**tune), self.side(foreign=True), "only against itself"),
            ("match", self.side(kind="diag"), self.side(foreign=True), "diag build"),
            ("match", self.side(kind="profile"), self.side(kind="profile", **other), "profile build"),
            ("match", self.side(), self.side(tier="avx2"), "built differently"),
        ):
            with self.subTest(reason, mode=mode), self.refuses(reason):
                colosseum.check_two_arms(mode, [a, b])
        with self.refuses("takes release builds"):
            colosseum.check_kinds("gauntlet", [self.side(**tune)])
        with self.refuses("needs a tune build"):
            colosseum.check_kinds("spsa", [self.side()])

    def test_identity(self):
        args = mock.Mock(expect_revision="", allow_dirty=False)
        with tempfile.TemporaryDirectory() as folder:
            engine = pathlib.Path(folder) / "e"
            engine.write_bytes(b"x")
            side = colosseum.Side(engine, "e", {}, colosseum.Limit.nodes(1), 1)
            with self.refuses("registered bench"):
                colosseum.identify(side, None, "", args)
            with self.refuses("not the registered"):
                colosseum.identify(side, None, "c" * 64, args)
            colosseum.identify(side, None, harness.sha256(engine).lower(), args)

    def test_options(self):
        with self.refuses("NAME=VALUE"):
            colosseum.parse_options(["Hash"])
        answer = {"inspection": {"name": "E", "options": [{"kind": "spin", "name": "Hash"}]}}
        with self.refuses("no option Threads"):
            colosseum.check_options(FakeRunner(engine=(0, answer)), self.side())
        answer["inspection"]["options"] += [{"kind": "spin", "name": "Threads"}, {"kind": "string", "name": "SyzygyPath"}]
        with self.refuses("no tablebases in"):
            colosseum.check_options(FakeRunner(engine=(0, answer)), self.side({"SyzygyPath": "nowhere"}))


class Resolved(Case):
    """The runner's own dry run against what was asked for."""

    WANTED = {"openings/order": "Random", "engine/options": {"Hash": "64"}, "design": {"elo0": 0, "elo1": 3},
              "adjudication": {"draw": None}, "sides/1/label": "b"}
    GOOD = {"openings": {"order": "Random"}, "engine": {"options": {"Hash": {"kind": "string", "value": "64"}}},
            "design": {"elo0": 0.0, "elo1": 3.0}, "adjudication": {"draw": None}, "sides": [{"label": "a"}, {"label": "b"}]}

    def test_agreement(self):
        self.assertEqual(colosseum.policy_violations(self.GOOD, self.WANTED), [])

    def test_each_field_is_checked(self):
        for path, value in ((("openings", "order"), "Sequential"), (("engine", "options", "Hash", "value"), "32"),
                            (("design", "elo1"), 5.0), (("adjudication", "draw"), {"moves": 8}), (("sides",), [])):
            with self.subTest(path):
                broken = place = copy.deepcopy(self.GOOD)
                for key in path[:-1]:
                    place = place[key]
                place[path[-1]] = value
                self.assertEqual(len(colosseum.policy_violations(broken, self.WANTED)), 1)

    def dry(self, status=0, **document):
        plan = colosseum.Plan("match", [], ["match"], self.WANTED)
        answer = {"resolved_configuration": self.GOOD, "run_directory": {"outcome": "start"}, **document}
        with tempfile.TemporaryDirectory() as folder:
            return colosseum.dry_run(FakeRunner(match=(status, answer)), plan, pathlib.Path(folder) / "dry.json")

    def test_dry_runs(self):
        self.dry()
        with self.refuses("refused the dry run"):
            self.dry(status=2)
        with self.refuses("would refuse the run directory: another run /seed"):
            self.dry(run_directory={"outcome": "refused", "reason": "another run",
                                    "differences": [{"pointer": "/seed"}]})
        with self.refuses("more threads than CPUs"):
            self.dry(thread_warnings=[{"engine": "a"}])
        with self.refuses("not the one asked for"):
            self.dry(resolved_configuration={**self.GOOD, "openings": {}})


class Tunes(Case):
    KNOB = {"value": 100, "min_value": 50, "max_value": 150, "step": 10}

    def surface(self, fixed=None, clock=None, **knobs):
        with tempfile.TemporaryDirectory() as folder:
            place = pathlib.Path(folder)
            for name, content in (("config", knobs), ("fixed", fixed), ("clock", clock)):
                if content is not None:
                    (place / f"{name}_s.json").write_text(json.dumps(content), encoding="utf-8")
            return spsa_surface.load_surface("s", PROJECT, place)

    def test_the_perturbation(self):
        surface = self.surface(roomy=self.KNOB, tight={**self.KNOB, "value": 135}, edge={**self.KNOB, "value": 148})
        self.assertEqual([knob.perturbation for knob in surface.coordinates], [20, 15, 10])
        self.assertLessEqual(surface.coordinates[0].c_end(6000) * 6000**0.102, 20)
        text = spsa_surface.tune_file(surface, 6000)
        self.assertEqual(text.count("[[parameters]]"), 3)
        self.assertIn('name = "roomy"\ninitial = 100\nmin = 50\nmax = 150\nc_end = 8.2349\n', text)

    def test_the_files_beside_it(self):
        self.assertEqual(self.surface(a=self.KNOB).fixed, {"Hash": "64", "Threads": "1"})
        self.assertEqual(self.surface(fixed={"MultiPV": 1}, a=self.KNOB).fixed,
                         {"Hash": "64", "Threads": "1", "MultiPV": "1"})
        self.assertEqual(self.surface(clock={"base_ms": 10000, "increment_ms": 100}, a=self.KNOB).clock, (10000, 100))
        with self.refuses("not base_ms"):
            self.surface(clock={"base": 1}, a=self.KNOB)
        with self.refuses("no surface"):
            spsa_surface.load_surface("none", PROJECT, pathlib.Path("."))
        with self.refuses("has no coordinate"):
            self.surface()
        with self.refuses("has seed 200"):
            self.surface(a={**self.KNOB, "value": 200})

    def test_the_surface_against_the_engine(self):
        option = {"kind": "spin", "name": "a", "default": 100, "min": 0, "max": 200}
        spsa_surface.check_surface(self.surface(a=self.KNOB), {"a": option}, 6000)
        spsa_surface.check_surface(self.surface(a={**self.KNOB, "value": 110, "engine_default": 100}), {"a": option}, 6000)
        for knob, engine, ceiling, reason in ((self.KNOB, {}, 6000, "no spin option"),
                                              (self.KNOB, {"a": {**option, "kind": "check"}}, 6000, "no spin option"),
                                              (self.KNOB, {"a": {**option, "default": 90}}, 6000, "has the default 90"),
                                              (self.KNOB, {"a": {**option, "max": 120}}, 6000, "outside the engine's"),
                                              ({**self.KNOB, "step": 1}, {"a": option}, 10**8, "rounds to nothing")):
            with self.subTest(reason), self.refuses(reason):
                spsa_surface.check_surface(self.surface(a=knob), engine, ceiling)

    def stopped(self, record: dict, *files: str):
        with tempfile.TemporaryDirectory() as folder:
            run = pathlib.Path(folder)
            (run / "spsa-read.jsonl").write_text(json.dumps(record) + "\n", encoding="utf-8")
            for name in files:
                (run / name).touch()
            args = mock.Mock(dir=run, ceiling=4000, pause_at=None, quiet_from=0)
            colosseum.tune(FakeRunner(), mock.Mock(args=[]), args, [], run / "log", mock.Mock())

    def test_a_stopped_tune_is_never_extended(self):
        self.stopped({"at": 2000, "verdict": "CONTINUE"})
        self.stopped({"at": 2000, "verdict": "FAULT"}, "faults-accepted.json")
        for record, files in (({"at": 2000, "verdict": "STOP_QUIET"}, []), ({"at": 2000, "verdict": "FAULT"}, []),
                              ({"at": 2000, "verdict": "CONTINUE"}, ["theta-2000.txt"])):
            with self.subTest(record, files=files), self.refuses("never extended"):
                self.stopped(record, *files)


class Corpora(Case):
    """tools/datagen.py over a run already played, the runner's answers made up."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.run = pathlib.Path(folder.name)
        (self.run / "book.epd").write_text("book", encoding="utf-8")
        (self.run / "games.pgn").write_text("games", encoding="utf-8")
        (self.run / "run-record.json").write_text('{"status": "completed"}', encoding="utf-8")
        self.commands = []

    def generate(self, *arguments, median: int, largest: int, option: str = "SoftNodeLimit") -> dict:
        cap = int(arguments[arguments.index("--nodes") + 1])
        sides = [{"engine": name, "nodes": {"median": median}, "node_budget": {"budget": cap, "max_nodes": largest}}
                 for name in "AB"]
        report = {"games": 3, "faults": {"infrastructure_faults": 0, "faults": []}, "terminations": {"overall": {}},
                  "telemetry": {"engines": sides}}
        runner = FakeRunner(book=(0, {"report": {"rejected": 0, "duplicates": 0, "usable": 3}}),
                            tournament=(0, {"config_sha256": "C"}), stats=(0, {"report": report}),
                            engine=(0, {"inspection": {"name": "e", "options": [{"name": option}]}}))
        runner.path, runner.version, runner.sha256 = pathlib.Path("runner"), "1", "D"
        answer = runner.json
        runner.json = lambda args: (self.commands.append(list(map(str, args))), answer(args))[1]
        (self.run / "games.manifest.json").unlink(missing_ok=True)
        with mock.patch.object(datagen, "pinned_cli", return_value=runner), \
                mock.patch.object(datagen, "read_sidecar", return_value=build()), \
                contextlib.redirect_stdout(io.StringIO()):
            datagen.main(["x.exe", "--bench", "100", "--book", str(self.run / "book.epd"), "--seed", "1", "--games", "3",
                          "--dir", str(self.run), *arguments])
        return json.loads((self.run / "games.manifest.json").read_text(encoding="utf-8"))

    def test_the_soft_limit_reaches_the_engine_and_the_manifest(self):
        made = self.generate("--nodes", "8000", "--soft-nodes", "2000", median=2600, largest=8010)
        self.assertEqual((made["nodes_per_move"], made["soft_nodes_per_move"]), (8000, 2000))
        played = next(command for command in self.commands if command[0] == "tournament")
        self.assertEqual(played[played.index("SoftNodeLimit=2000") - 1], "--option")
        self.assertEqual(played[played.index("--nodes") + 1], "8000")
        self.commands.clear()
        self.assertIsNone(self.generate("--nodes", "8000", median=8004, largest=8010)["soft_nodes_per_move"])
        self.assertNotIn("SoftNodeLimit", " ".join(sum(self.commands, [])))

    def test_refusals(self):
        for soft in ("8000", "9000", "0"):
            with self.subTest(soft), self.refuses("does not lie below the hard cap"):
                self.generate("--nodes", "8000", "--soft-nodes", soft, median=2600, largest=8010)
        with self.refuses("has no option SoftNodeLimit"):
            self.generate("--nodes", "8000", "--soft-nodes", "2000", median=2600, largest=8010, option="Hash")
        # The option never acted: no search is over the budget, and every one is at it.
        with self.refuses("did not end it"):
            self.generate("--nodes", "8000", "--soft-nodes", "2000", median=8000, largest=8010)
        with self.refuses("over the 10000 allowed"):
            self.generate("--nodes", "8000", "--soft-nodes", "2000", median=2600, largest=10_001)


class Networks(Case):
    """What a build says of the network inside it."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name).resolve()
        self.program = self.folder / "program"
        environment = mock.patch.dict(os.environ)
        environment.start()
        self.addCleanup(environment.stop)
        os.environ.pop(harness.NETWORK_VARIABLE, None)

    WIDTH = 32
    HEADER = b"RAROGNET".ljust(20, b"h") + WIDTH.to_bytes(4, "little") + bytes(104)
    LAYERS = (bytes(range(1, 252)) * 201)[:785 * 2 * WIDTH]

    def network(self, name: str = "") -> pathlib.Path:
        """A network file under its content's name or a wrong one, and the variable that names it."""
        path = self.folder / "written"
        path.write_bytes(self.HEADER + self.LAYERS + b"biases")
        path = path.replace(self.folder / f"{name or harness.sha256(path)[:12].lower()}.net")
        os.environ[harness.NETWORK_VARIABLE] = str(path)
        return path

    def build(self, program: bytes) -> tuple[Build, dict]:
        """The record read back and the sidecar itself, from a build that gives `program`."""
        self.program.write_bytes(program)
        out = self.folder / "out"
        with mock.patch.object(build_test, "xtask_build", return_value=self.program), \
             mock.patch.object(build_test, "bench", return_value=100), \
             mock.patch.object(build_test, "output", return_value="cc 1"), \
             mock.patch.object(sys, "argv", ["build_test.py", "x", "--tier", "pext", "--out", str(out)]), \
             contextlib.redirect_stdout(io.StringIO()):
            build_test.main()
        sidecar, = out.glob("*.json")
        return harness.read_sidecar(out / harness.load_json(sidecar)["engine"]), harness.load_json(sidecar)

    def test_a_build_names_its_network(self):
        path = self.network()
        build, stated = self.build(b"code" + self.LAYERS + b"code")
        self.assertEqual(build.path.stem, f"rarog-x-pext-pgo-net-{path.stem}")
        self.assertEqual(stated["network"], {"name": path.stem, "sha256": harness.sha256(path), "path": str(path)})
        self.assertEqual(build.network, stated["network"])
        self.assertIn(path.stem, build.flavor)

    def test_a_build_without_one_says_nothing(self):
        build, stated = self.build(b"code")
        self.assertEqual((build.path.stem, build.flavor), ("rarog-x-pext-pgo", "pext release, PGO"))
        self.assertEqual(list(stated), ["schema_version", "engine", "binary_sha256", "tier", "pgo", "kind", "arm",
                                        "build_command", "git_sha", "git_tree", "git_dirty", "compiler", "verification",
                                        "bench_depth", "bench_nodes", "built_utc"])

    def test_a_program_that_does_not_hold_it(self):
        self.network()
        for program in (b"code", b"code" + self.LAYERS[:-1] + b"code"):
            with self.subTest(len(program)), self.refuses("does not hold the network"):
                self.build(program)

    def test_a_file_that_changed_during_the_build(self):
        network = self.network()
        stated = harness.network_to_embed()
        network.write_bytes(b"others")
        self.program.write_bytes(b"code others code")
        with self.refuses("changed while"):
            harness.check_embedded(self.program, stated)

    def test_a_file_that_cannot_be_named(self):
        path = self.network("0123456789ab")
        with self.refuses("its content is"):
            harness.network_to_embed()
        for stated, reason in ((path.name, "is relative"), (str(self.folder / "none.net"), "no network at")):
            os.environ[harness.NETWORK_VARIABLE] = stated
            with self.subTest(reason), self.refuses(reason):
                harness.network_to_embed()


def staged() -> dict[str, list[Build]]:
    """This project's clean builds by kind, newest first; none without a runner."""
    if not harness.CLI.is_file():
        return {}
    found: dict[str, list[Build]] = {}
    folder = harness.load_project()["test_engines_dir"]
    for sidecar in sorted(folder.glob("*.json"), key=lambda path: path.stat().st_mtime, reverse=True):
        for engine in (sidecar.with_suffix(""), sidecar.with_suffix(".exe")):
            with contextlib.suppress(Refused, KeyError, TypeError):
                made = harness.read_sidecar(engine)
                if not made.git_dirty and (made.pgo or made.kind == "tune"):
                    found.setdefault(made.kind, []).append(made)
        if len(found.get("release", [])) >= 6 and found.get("tune"):
            break
    return found


BUILDS = staged()
PAIR = next(((a, b) for a in BUILDS.get("release", []) for b in BUILDS["release"]
             if a.sha256 != b.sha256 and (a.compiler, a.tier) == (b.compiler, b.tier)), None)


@unittest.skipUnless(PAIR and BUILDS.get("tune"), "needs the staged runner, two release builds and a tune build")
class LiveDryRuns(Case):
    @classmethod
    def setUpClass(cls):
        folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(folder.cleanup)
        cls.folder = pathlib.Path(folder.name)
        project = {**harness.load_project(), "results_dir": cls.folder / "results"}
        # The host's load is read once, not once a case.
        state = harness.assert_idle(harness.pinned_cli(), project, allow=True)
        for name, value in (("load_project", project), ("assert_idle", state)):
            patch = mock.patch.object(colosseum, name, return_value=value)
            patch.start()
            cls.addClassCleanup(patch.stop)

    def dry(self, mode: str, *args) -> str:
        with contextlib.redirect_stdout(io.StringIO()):
            colosseum.main([mode, *map(str, args), "--dir", str(self.folder / "run"), "--dry-run"])
        manifests = sorted((self.folder / "results").glob("*.manifest.txt"), key=lambda path: path.stat().st_mtime_ns)
        return manifests[-1].read_text(encoding="utf-8")

    def arms(self):
        a, b = PAIR
        return [a.path, b.path, "--bench-a", a.bench_nodes, "--bench-b", b.bench_nodes]

    def test_a_gate_in_each_bracket(self):
        for bracket, (low, high) in colosseum.BRACKETS.items():
            self.assertIn(f"[{low}, {high}] nElo", self.dry("sprt", *self.arms(), "--max-pairs", 100, "--bracket", bracket))

    def test_matches(self):
        for control in (["--nodes", 20000], ["--nodes", 20000, "--nodes-b", 30000], ["--movetime", 100],
                        ["--tc", "10+0.1", "--tc-b", "20+0.2"], ["--tc", "40/10+0.1"], ["--ponder"],
                        ["--threads", 1, "--threads-b", 4, "--hash", 256]):
            with self.subTest(control):
                self.assertIn("nothing", self.dry("match", *self.arms(), *control) + "nothing")
        foreign = self.dry("match", PAIR[0].path, PAIR[1].path, "--bench-a", PAIR[0].bench_nodes, "--foreign-b",
                           PAIR[1].sha256)
        self.assertIn("base is foreign", foreign)

    def test_a_null_pair(self):
        self.assertIn("null-b", self.dry("calibrate", PAIR[0].path, "--bench-a", PAIR[0].bench_nodes))

    def test_a_field(self):
        field = self.folder / "field.toml"
        rows = [f"[[engine]]\npath = '{made.path}'\nlabel = 'e{i}'\n" for i, made in enumerate((*PAIR, PAIR[0]))]
        field.write_text(rows[0] + f"bench = {PAIR[0].bench_nodes}\n" + rows[1] + f"bench = {PAIR[1].bench_nodes}\n"
                         + "rating = 3000\n" + rows[2] + f"sha256 = '{PAIR[0].sha256}'\nrating = 3010\n", encoding="utf-8")
        self.assertIn("4 cycles, 16 games", self.dry("gauntlet", field, "--cycles", 4))
        field.write_text(rows[0] + rows[1], encoding="utf-8")
        with self.refuses("needs bench"):
            self.dry("gauntlet", field, "--cycles", 4)

    def test_a_tune(self):
        made = BUILDS["tune"][0]
        options = harness.engine_options(harness.pinned_cli(), made.path)
        plain = harness.engine_options(harness.pinned_cli(), PAIR[0].path)
        knobs = {name: {"value": option["default"], "min_value": option["default"] - 4, "max_value": option["default"] + 4,
                        "step": 1} for name, option in options.items() if option["kind"] == "spin" and name not in plain
                 and option["min"] <= option["default"] - 4 and option["default"] + 4 <= option["max"]}
        (self.folder / "config_t.json").write_text(json.dumps(dict(list(knobs.items())[:3])), encoding="utf-8")
        tune = [made.path, "--bench-a", made.bench_nodes, "--surface", "t", "--surfaces", self.folder, "--ceiling", 6000]
        self.assertIn("read at 2000, 3000, 4000, 5000, 6000", self.dry("spsa", *tune))
        with self.refuses("has the shape"):
            self.dry("spsa", *tune, "--first", 3000)
        with self.refuses("needs a tune build"):
            self.dry("spsa", PAIR[0].path, "--bench-a", PAIR[0].bench_nodes, *tune[3:])

    def test_refusals(self):
        for changes, reason in ((["--games", 3], "even number"), (["--name-a", "base"], "both arms are named"),
                                (["--option", "NoSuchOption=1"], "no option NoSuchOption"),
                                (["--nodes", 9, "--movetime", 9], "one control a side"),
                                (["--movetime-b", 100], "different kinds of control"),
                                (["--book", "none.epd"], "no opening book"), (["--concurrency", 99], "99 game slots need"),
                                (["--expect-revision", "0000000"], "wrong revision")):
            with self.subTest(reason), self.refuses(reason):
                self.dry("match", *self.arms(), *changes)
        with self.refuses("are for a match"):
            self.dry("sprt", *self.arms(), "--max-pairs", 10, "--nodes", 1000)


if __name__ == "__main__":
    unittest.main()
