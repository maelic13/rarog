"""The search record's checks and counts (tools/search_tables.py).

    python tools/diag/test_search_tables.py
"""

from __future__ import annotations

import contextlib
import io
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

import numpy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import search_risk  # noqa: E402
import search_shapes  # noqa: E402
import search_tables  # noqa: E402
from search_tables import read_record  # noqa: E402

#: One search: node 2 cut by reverse futility, a quiescence node, then node 1
#: with a pruned move, a searched one and its own lines.
RECORD = """\
G id=0 up=0 fen=4k3/8/8/8/8/8/4P3/4K3_w_-_-_0_1 depth=2
N id=2 up=2 key=0000000000000040 ply=1 kind=H d0=1 alpha=-1 beta=0 check=0 r50=0 razor=0 rfp=1 nmp=n pc=n smallpc=n searched=0 handed=0 exit=rfp value=30 nodes=0
Q id=3 up=3 key=0000000000000080 ply=2 pv=0 alpha=-1 beta=0 check=0 r50=0 s=5 stand=5 refined=0 exit=standpat value=5 nodes=0
M id=1 up=1 move=e2e3 rank=2 qrank=2 kind=q check=0 cs=0 gain=0 d=2 a=0 see=0 pd=0 prune=quietfut end=pruned
C id=1 up=1 src=node ply=0 depth=2 value=30 s=20 raw=21 cv=-100 bonus=4 excl=- stm=w queen=0 pawnkey=00 minorkey=00 npwkey=00 npbkey=00 prev=- cont2=0.0 cont4=0.0 cont6=0.0 mat=1.0.0.0.0.0.0.0.0.0
C id=4 up=0 src=node ply=1 depth=1 value=1 s=0 raw=0 cv=0 bonus=0 excl=- stm=b queen=0 pawnkey=00 minorkey=00 npwkey=00 npbkey=00 prev=1.20 cont2=0.0 cont4=0.0 cont6=0.0 mat=1.0.0.0.0.0.0.0.0.0
H id=1 up=1 stm=w depth=2 ply=0 check=0 pawnkey=00 h1=- h2=- h3=- h4=- h5=- h6=- quiets=e2e4,P,e2,e4,0,0,0,0,0,0,0,10,1 captures= qgen=1 cgen=1 best=e2e4
S id=1 up=1 ply=0 d=2 move=e2e4 ttv=10 ttd=1 ttb=l bar=8 xd=0 xv=5 ext=1
N id=1 up=1 key=0000000000000000 ply=0 kind=root d0=2 alpha=-5 beta=5 check=0 r50=0 razor=0 rfp=0 nmp=0 pc=0 smallpc=0 searched=1 handed=2 exit=loop value=3 nodes=9
R id=4 up=0 depth=2 score=3 best=e2e4 share=1000 effort=9 nodes=9 fail_low=0 fail_high=0 width=5 width_last=5 stopped=0 ms=0
"""


def lines(text: str = RECORD) -> list[str]:
    return text.splitlines()


class Counts(unittest.TestCase):
    def test_a_whole_record_passes_and_is_counted(self):
        summary = read_record(lines())
        self.assertEqual(summary.errors, [])
        self.assertEqual(dict(summary.lines), {"G": 1, "N": 2, "M": 1, "Q": 1, "C": 2, "H": 1, "S": 1, "R": 1})
        self.assertEqual(dict(summary.exits), {"rfp": 1, "loop": 1})
        self.assertEqual((summary.reached["rfp"], summary.fired["rfp"]), (2, 1))
        self.assertEqual((summary.reached["nmp"], summary.fired["nmp"]), (1, 0))

    def test_runs_appended_to_one_file_read_as_two(self):
        summary = read_record(lines(RECORD + RECORD))
        self.assertEqual((summary.errors, summary.runs, summary.lines["N"]), ([], 2, 4))

    def test_the_report_gives_the_shares(self):
        text = search_tables.report(read_record(lines()))
        self.assertIn("reverse futility    100.00%    50.00%", text)
        self.assertIn("checks passed", text)


class Checks(unittest.TestCase):
    def assertFails(self, text: str, expected: str) -> None:
        errors = read_record(lines(text)).errors
        self.assertTrue(any(expected in error for error in errors), errors)

    def test_up_without_its_node_line(self):
        without = "\n".join(line for line in lines() if not line.startswith("N id=1 "))
        self.assertFails(without, "up=1 names no N or Q line")

    def test_node_id_twice_and_a_search_id_going_back(self):
        self.assertFails(RECORD.replace("Q id=3 up=3", "Q id=2 up=2"), "node id 2 twice")
        self.assertFails(RECORD + "G id=2 up=0 fen=x\n", "G id 2 is below an earlier 4")
        self.assertFails(RECORD + "G id=9 up=0 fen=x\nS id=8 up=0 ply=0 d=1 move=a2a3 ttv=0 ttd=0 ttb=l bar=0 "
                         "xd=0 xv=0 ext=0\n", "S id 8 is not above the G line's 9")

    def test_each_line_type_misses_a_field(self):
        for tag in search_tables.REQUIRED:
            source = next(line for line in lines() if line.startswith(tag + " "))
            name = sorted(search_tables.REQUIRED[tag] - {"id", "up"})[0]
            cut = " ".join(word for word in source.split() if not word.startswith(name + "="))
            self.assertFails(RECORD.replace(source, cut), f"{tag} line lacks {name}")
        self.assertFails(RECORD.replace(" ext=1", ""), "S line lacks ext|multicut")

    def test_unknown_lines_values_and_a_record_cut_at_the_front(self):
        self.assertFails(RECORD + "Z id=9 up=0\n", "not a record line")
        self.assertFails(RECORD.replace("exit=rfp", "exit=why"), "exit=why")
        self.assertFails(RECORD.replace("rfp=1", "rfp=2"), "rfp=2")
        self.assertFails(RECORD.replace("rfp=1", "rfp=1 rfp=1"), "a field twice")
        self.assertFails("".join(RECORD.splitlines(keepends=True)[1:]), "no G line with id=0")

    def test_the_command_fails_on_a_bad_record(self):
        with tempfile.TemporaryDirectory() as folder:
            record = pathlib.Path(folder, "record.txt")
            for text, status in ((RECORD, 0), (RECORD + "Z id=9 up=0\n", 1)):
                record.write_text(text, encoding="ascii")
                with mock.patch.object(sys, "argv", ["search_tables.py", str(record)]), \
                        contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(search_tables.main(), status)


#: One tagged search: an off-principal priced node with a searched quiet, a
#: searched capture and a checking move, and an unpriced node.
PRICED = """\
G id=0 up=0 tag=7 fen=x
M id=1 up=1 move=e2e3 rank=1 qrank=1 kind=q check=0 cs=0 gain=0 gain10=0 d=3 a=10 see=0 red_d=1 red_v=30 re_d=2 re_v=5 v=5 end=searched
M id=1 up=1 move=d4e5 rank=2 kind=c check=0 cs=1 gain=781 gain10=781 d=3 a=10 see=0 zw_d=2 zw_v=-4 v=-4 end=searched
M id=1 up=1 move=b2b7 rank=3 qrank=2 kind=q check=1 cs=0 gain=0 gain10=0 d=3 a=10 see=0 red_d=1 red_v=50 v=50 end=searched
N id=1 up=1 key=00 ply=1 kind=H d0=3 d1=3 alpha=10 beta=11 check=0 r50=0 stored=0 s=100 raw=100 e=120 ps=-90 pcheck=0 imp0=1 imp1=1 priced=1 razor=0 rfp=1 nmp=0 pc=0 smallpc=0 best=b2b7 brank=3 bkind=q searched=3 handed=3 exit=loop value=50 nodes=9
N id=2 up=2 key=00 ply=2 kind=L d0=1 alpha=-1 beta=0 check=0 r50=0 s=40 e=40 ps=-30 pcheck=0 afternull=1 razor=0 rfp=1 nmp=n pc=n smallpc=n searched=0 handed=0 exit=rfp value=30 nodes=0
"""


def columns(samples) -> list[tuple]:
    return list(zip(*samples.data))


class Samples(unittest.TestCase):
    def test_a_priced_node_gives_the_samples_of_every_table(self):
        collector = search_tables.Collector()
        self.assertEqual(read_record(lines(PRICED), collector).errors, [])
        # position, class H, depth, e - beta, value >= beta, the improving flags
        self.assertEqual(columns(collector.err), [(7, 1, 3, 109, 1, 1, 1)])
        # position, quiet, depth searched, pruning depth (-1: no rule ran),
        # s + gain - alpha, first search > alpha; the checking quiet is in neither
        self.assertEqual(columns(collector.move), [(7, 1, 1, -1, 90, 1), (7, 0, 2, -1, 871, 0)])
        # a move raises alpha by the value it got, not by its first search's
        self.assertEqual(columns(collector.rate), [(7, 3, 1, 3, 0), (7, 3, 2, 3, 0), (7, 3, 3, 3, 1)])
        self.assertEqual(columns(collector.rank), [(7, 3, 1, 3)])
        self.assertEqual(columns(collector.spread), [(7, 10, 0), (7, 10, 1)])

    def test_nodes_the_tables_must_not_see(self):
        for change in (("exit=loop", "exit=stop"), ("kind=H d0=3", "kind=pv d0=3"), ("beta=11", "beta=31600"),
                       ("d1=3", "d1=13")):
            collector = search_tables.Collector()
            read_record(lines(PRICED.replace(*change)), collector)
            self.assertEqual(len(collector.err), 0, change)


    def test_nodes_in_check_or_decisive_are_in_neither_l_nor_rank(self):
        for change in (("check=0 r50=0 stored=0", "check=1 r50=0 stored=0"), ("beta=11", "beta=31600"),
                       ("alpha=10", "alpha=-31600"), ("value=50", "value=31600")):
            collector = search_tables.Collector()
            read_record(lines(PRICED.replace(*change)), collector)
            self.assertEqual((len(collector.rate), len(collector.rank)), (0, 0), change)

    def test_the_pruning_depth_is_clamped_and_the_rules_window_is_read(self):
        text = PRICED.replace("see=0 red_d=1 red_v=30", "see=0 pd=-2 red_d=1 red_v=30")
        text = text.replace("see=0 zw_d=2", "see=0 pd=15 zw_d=2").replace("beta=11 check=0", "beta=11 beta_adj=12 check=0")
        collector = search_tables.Collector()
        self.assertEqual(read_record(lines(text), collector).errors, [])
        self.assertEqual([row[3] for row in columns(collector.move)], [0, 12])
        self.assertEqual([row[3] for row in columns(collector.err)], [108])


def rule_record(tag: int) -> str:
    """Three priced nodes, two priced moves and a priced quiescence item, one search."""
    base = tag * 10
    node = ("N id={id} up={id} key=00 ply=1 kind=H d0=3 d1=3 alpha=0 beta=1 check=0 r50=0 priced=1 razor={razor} "
            "rfp={rfp} nmp=0 pc=0 smallpc=0 rfp_g={gate} searched=2 handed=2 exit=loop value={value} nodes=9\n")
    move = ("M id={id} up={id} move=e2e3 rank=2 kind=q check=0 cs=0 gain=0 d=3 a=10 see=0 pd=1 {rest} "
            "end=searched\n")
    return (f"G id=0 up=0 tag={tag} fen=x\n"
            + move.format(id=base + 1, rest="would=hist+quietsee quietsee_g=1,12,0 red_v=5")
            + move.format(id=base + 1, rest="would=quietsee quietsee_g=1,30,0 zw_v=20")
            + node.format(id=base + 1, razor=0, rfp=1, gate="1,40,30", value=50)
            + node.format(id=base + 2, razor=1, rfp=1, gate="1,90,30", value=-5)
            + node.format(id=base + 3, razor=0, rfp=0, gate="0,500,30", value=-5)
            + f"Q id={base + 4} up={base + 4} key=00 ply=2 pv=0 alpha=10 beta=11 check=0 r50=0 priced=1 exit=loop "
            "value=30 nodes=1 moves=e4d5,10,c,0,0,100,100,0,fut+see,30,0/1/2,1/7/8,0/1/2,1/3/4\n")


class Rules(unittest.TestCase):
    def collect(self, name: str, text: str | None = None) -> list[tuple]:
        collector = search_tables.RuleSamples(name)
        summary = read_record(lines(text or rule_record(1)), collector)
        self.assertEqual(summary.errors, [])
        return columns(collector.samples)

    def test_a_node_rule_counts_in_turn_only_where_no_earlier_rule_fired(self):
        # position, depth, gap, margin, alone, open, turn, miss
        self.assertEqual(self.collect("rfp"), [(1, 3, 40, 30, 1, 1, 1, 0), (1, 3, 90, 30, 1, 0, 0, 1)])

    def test_move_and_quiescence_rules(self):
        self.assertEqual(self.collect("quietsee"), [(1, 3, 12, 0, 1, 0, 0, 0), (1, 3, 30, 0, 1, 1, 1, 1)])
        self.assertEqual(self.collect("qsee"), [(1, 0, 3, 4, 1, 0, 0, 1)])
        self.assertEqual(self.collect("qfut"), [(1, 0, 7, 8, 1, 1, 1, 1)])
        self.assertEqual(self.collect("qcount"), [])

    def test_the_level_that_fires_as_often(self):
        gaps = numpy.array([1, 2, 3, 4, 5])
        self.assertEqual(search_tables.level_for(gaps, 2), 4)
        # Three gaps tie at 1: one firing is nearer two than four are.
        self.assertEqual(search_tables.level_for(numpy.array([1, 1, 1, 5]), 2), 2)
        self.assertIsNone(search_tables.level_for(gaps, 0))

    def test_the_report_reads_the_level_on_the_even_positions(self):
        collector = search_tables.RuleSamples("rfp")
        read_record(lines(rule_record(1) + rule_record(2)), collector)
        text = search_tables.rule_report(collector, 60)
        self.assertIn("level from positions of odd tag", text)
        self.assertIn("in turn", text)
        self.assertIn("at 60:", text)

    def test_the_sub_command_runs(self):
        with tempfile.TemporaryDirectory() as folder:
            record = pathlib.Path(folder, "record.txt")
            record.write_text(rule_record(1) + rule_record(2), encoding="ascii")
            for name in ("rfp", "nmp", "quietsee", "qfut"):
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(search_tables.rule_main([str(record), name]), 0, name)


class Gates(unittest.TestCase):
    #: A priced node with a move past the count limit, and one quiescence node.
    RECORD = """\
G id=0 up=0 tag=1 fen=x
M id=1 up=1 move=e2e3 rank=3 kind=q check=0 cs=0 gain=0 d=3 a=10 see=0 count_g=1,3,3 hist_g=1,5,4 would=hist red_v=5 end=searched
M id=1 up=1 move=a2a3 rank=4 kind=q check=0 cs=0 gain=0 d=3 a=10 see=0 count_g=1,4,3 hist_g=1,4,4 would=count red_v=5 end=searched
N id=1 up=1 key=00 ply=1 kind=H d0=3 d1=3 alpha=10 beta=11 check=0 r50=0 priced=1 razor=0 rfp=1 nmp=0 nmp_gate=0 nmp_cut=1 pc=0 smallpc=0 rfp_g=1,40,30 nmp_g=1,-50,-20 razor_g=1,3,3 searched=2 handed=2 exit=loop value=50 nodes=9
Q id=2 up=2 key=00 ply=2 pv=0 alpha=10 beta=11 check=0 r50=0 priced=1 exit=loop value=30 nodes=1 moves=e4d5,10,c,0,0,100,100,0,fut,30,0/1/2,1/9/8,1/1/8,0/3/4;e1e2,10,q,0,0,0,0,0,fut,-,1/1/2,1/9/8,1/9/8,0/0/4
"""

    def planted(self, text: str) -> search_tables.Planted:
        planted = search_tables.Planted()
        self.assertEqual(read_record(lines(text), planted).errors, [])
        return planted

    def test_the_recorded_gaps_and_margins_reproduce_the_rules(self):
        counts = self.planted(self.RECORD).counts
        # lines where the contracts held, the port fired, the threshold holds,
        # disagreements, firings outside the contracts
        self.assertEqual(counts["rfp"], [1, 1, 1, 0, 0])
        self.assertEqual(counts["razor"], [1, 0, 0, 0, 0])
        self.assertEqual(counts["count"], [2, 1, 1, 0, 0])
        self.assertEqual(counts["hist"], [2, 1, 1, 0, 0])
        self.assertEqual(counts["qfut"], [2, 2, 2, 0, 0])
        self.assertIn("every rule reproduces", search_tables.planted_report(self.planted(self.RECORD)))

    def test_a_margin_that_does_not_give_the_rule_is_named(self):
        planted = self.planted(self.RECORD.replace("rfp_g=1,40,30", "rfp_g=1,20,30"))
        self.assertEqual(planted.counts["rfp"][3], 1)
        self.assertIn("DOES NOT REPRODUCE", search_tables.planted_report(planted))

    def test_a_gated_search_reads_the_gate_where_it_ran_outside_it(self):
        collector = search_tables.RuleSamples("nmp")
        read_record(lines(self.RECORD), collector)
        # the gate did not pass, so nothing fired; the search cut a node above
        # beta; reverse futility had fired before it
        self.assertTrue(collector.free)
        self.assertEqual(columns(collector.samples), [(1, 3, -50, -20, 0, 0, 0, 0)])


def risk_record(nodes: int = 24_000) -> str:
    """Priced nodes whose chance of failing low follows a known model: the gap
    clipped to 200 either way, the depth and the flag of improving."""
    generator = numpy.random.default_rng(11)
    out = []
    for index in range(nodes):
        if index % 600 == 0:
            out.append(f"G id=0 up=0 tag={1 + index // 600} fen=x")
        number = index % 600 + 1
        gap = int(generator.integers(-500, 500))
        depth = int(generator.integers(1, 13))
        improving, worsening = (int(v) for v in generator.integers(0, 2, 2))
        score = 0.5 - 1.5 * max(-200, min(200, gap)) / 64 - 0.2 * depth - 1.0 * improving
        low = generator.random() < 1 / (1 + numpy.exp(-score))
        fired = int(gap >= 30 * depth)
        out.append(f"N id={number} up={number} key=00 ply=1 kind=H d0={depth} d1={depth} alpha=0 beta=1 check=0 r50=0"
                   f" stored=0 mate=0 cv=0 ttm=- s={gap + 1} e={gap + 1} imp0={improving} imp1={improving}"
                   f" oppw={worsening} priced=1 razor=0 rfp={fired} nmp=0 pc=0 smallpc=0 searched=0 handed=0"
                   f" exit=loop value={-20 if low else 20} nodes=1")
    return "\n".join(out) + "\n"


class Risk(unittest.TestCase):
    def test_the_planted_model_and_its_levels_are_recovered(self):
        samples = search_risk.Samples(["static-cut"])
        self.assertEqual(read_record(risk_record().splitlines(), samples).errors, [])
        data = samples.data["static-cut"].arrays()
        y = data["y"].astype(float)
        train = data["pos"] % 2 == 1
        depth = data["d"].astype(float)
        low, high = search_risk.choose_knots(data["gap"][train].astype(float), depth[train], y[train])
        self.assertAlmostEqual(low, -200, delta=40)
        self.assertAlmostEqual(high, 200, delta=40)
        menu = search_risk.NODE_MENU
        inputs = search_risk.build_inputs(data, menu, {"gap": (low, high)}, 1)
        model = search_risk.select(inputs, y, train, ~train)
        self.assertEqual(sorted(model.names), ["depth", "gap", "improving"])
        weights = dict(zip(["constant"] + model.names, model.weights))
        self.assertAlmostEqual(weights["gap"], -96, delta=10)
        self.assertAlmostEqual(weights["depth"], -13, delta=3)
        self.assertAlmostEqual(weights["improving"], -64, delta=10)
        score = model.score(inputs)
        level, slope = search_risk.seed_levels(score, data["d"], data["port"] == 1, train, ((1, 3), (4, 6), (7, 12)))
        form = score <= level - slope * data["d"]
        for first, last in ((1, 3), (6, 12)):
            band = train & (data["d"] >= first) & (data["d"] <= last)
            self.assertAlmostEqual(form[band].mean(), (data["port"] == 1)[band].mean(), delta=0.02)

    def test_the_level_can_weigh_each_firing_by_what_it_saves(self):
        values = numpy.array([1.0, 2.0, 3.0, 4.0])
        # One heavy sample: half the weight lies at or below 1, though a quarter of the samples.
        weight = numpy.array([5, 1, 2, 2])
        self.assertEqual(search_risk.quantile_level(values, 0.5, weight), 1.0)
        self.assertEqual(search_risk.quantile_level(values, 0.5), 2.0)
        score = numpy.arange(100.0)
        depth = numpy.ones(100)
        port = score >= 50
        level, slope = search_risk.seed_levels(score, depth, port, depth > 0, ((1, 3),),
                                               weight=numpy.where(score >= 50, 1.0, 3.0))
        # The port's firings weigh a quarter of all, and each of the form's three:
        # seventeen of them are nearest.
        self.assertEqual((level, slope), (16, 0))

    def test_the_sub_command_reports_every_question(self):
        with tempfile.TemporaryDirectory() as folder:
            record, out = pathlib.Path(folder, "record.txt"), pathlib.Path(folder, "risk.txt")
            record.write_text(risk_record(6_000), encoding="ascii")
            with contextlib.redirect_stdout(io.StringIO()):
                status = search_risk.main([str(record), "static-cut", "static-cut-gated", "quiet", "--bootstrap",
                                           "5", "--out", str(out)])
            self.assertEqual(status, 0)
            written = out.read_text(encoding="ascii")
            for expected in ("static-cut:", "static-cut-gated:", "knots", "calibration", "seed by work saved",
                             "seed by firing share", "work saved, thousands", "size of the misses", "form-port",
                             "too few to fit"):
                self.assertIn(expected, written)


class Shapes(unittest.TestCase):
    def test_the_sub_command_writes_the_cost_coverage_and_reduction_tables(self):
        with tempfile.TemporaryDirectory() as folder:
            record, out = pathlib.Path(folder, "record.txt"), pathlib.Path(folder, "shapes.txt")
            text = PRICED.replace("check=0 r50=0 stored=0", "check=0 r50=0 officer=1 stored=0 ttv=40 ttb=l ttd=2")
            text = text.replace("N id=1 ", "S id=1 up=1 ply=1 d=3 move=e2e3 ttv=40 ttd=2 ttb=l bar=8 xd=1 xv=50 "
                                "ext=0 multicut=1\nN id=1 ")
            record.write_text(text, encoding="ascii")
            with contextlib.redirect_stdout(io.StringIO()):
                status = search_shapes.main([str(record), str(out), "--only", "167", "--bootstrap", "5",
                                             "--reference", str(record)])
            self.assertEqual(status, 0)
            written = out.read_text(encoding="ascii")
            for heading in ("1. WHAT THE PORT'S RULES COST", "multi-cut", "6. DEPTH COVERAGE", "7. r - r_pre"):
                self.assertIn(heading, written)


class FourNumbers(unittest.TestCase):
    def test_the_fit_finds_the_floor_and_the_ceiling(self):
        generator = numpy.random.default_rng(5)
        x = generator.integers(-600, 600, 60_000)
        chance = 0.1 + 0.8 / (1 + numpy.exp(-(x - 50) / 60))
        y = (generator.random(len(x)) < chance).astype(int)
        fit = search_tables.Four(search_tables.Bins(x, y, numpy.zeros(len(x), dtype=int)), numpy.ones((2, 1)))
        lo, hi, m, w = fit.numbers
        self.assertAlmostEqual(lo, 0.1, delta=0.02)
        self.assertAlmostEqual(hi, 0.9, delta=0.02)
        self.assertAlmostEqual(m, 50, delta=5)
        self.assertAlmostEqual(w, 60, delta=6)

    def test_the_generated_tables_hold_four_numbers(self):
        generator = numpy.random.default_rng(7)
        collector = search_tables.Collector()
        collector.positions = {1, 2, 3, 4}
        for index in range(4000):
            position, gap = 1 + index % 4, int(generator.integers(-300, 300))
            passed = int(generator.random() < 1 / (1 + numpy.exp(-gap / 60)))
            collector.err.add(position, index % 8 // 4, 1, gap, passed, 0, 0)
            collector.move.add(position, index % 8 // 4, 1, 2, gap, passed)
        tables = search_tables.fit_tables(collector, 3, "record")
        for name in ("ERR: [[(i32, i32, i32, i32); 13]; 2]", "MQ: [(i32, i32, i32, i32); 13]",
                     "MC: [(i32, i32, i32, i32); 13]"):
            self.assertIn(name, tables.source)
        self.assertIn("four numbers", tables.text)
        self.assertIn("by depth searched", tables.text)


class Fits(unittest.TestCase):
    def test_the_fit_finds_the_curve_the_samples_were_drawn_from(self):
        generator = numpy.random.default_rng(3)
        x = generator.integers(-600, 600, 40_000)
        y = (generator.random(len(x)) < 1 / (1 + numpy.exp(-(x - 80) / 120))).astype(int)
        position = numpy.zeros(len(x), dtype=int)
        m, w = search_tables.Cell(x, y, position).fit()
        self.assertAlmostEqual(m, 80, delta=5)
        self.assertAlmostEqual(w, 120, delta=5)
        self.assertIsNone(search_tables.Cell(x, numpy.ones(len(x)), position).fit())

    def test_a_thin_row_borrows_and_the_widths_do_not_fall(self):
        pairs, source = search_tables.borrow({2: (10.0, 100.0), 4: (30.0, 80.0)}, range(1, 6))
        self.assertEqual(source, {1: 2, 2: 2, 3: 2, 4: 4, 5: 4})
        smoothed = search_tables.smooth(pairs, source)
        self.assertEqual([smoothed[row] for row in range(1, 6)], [(0, 100), (10, 100), (20, 100), (30, 100), (40, 100)])

    def test_a_cell_is_fitted_from_400_samples_on(self):
        # A quarter pass at -100 and three quarters at 100.
        x = numpy.tile(numpy.array([-100] * 4 + [100] * 4), 100)
        y = numpy.tile(numpy.array([0, 0, 0, 1, 0, 1, 1, 1]), 100)
        data = {"d": numpy.repeat([1, 2], [401, 399]), "g": x, "y": y}
        family = search_tables.Family(data, numpy.ones(800, dtype=bool), "d", "g", range(1, 3),
                                      numpy.zeros(800, dtype=int))
        self.assertEqual(family.table().source, {1: 1, 2: 1})

    def test_the_count_that_holds_a_share_of_the_nodes(self):
        ranks = numpy.array([1] * 90 + [2] * 9 + [30])
        ones = numpy.ones(len(ranks))
        self.assertEqual(search_tables.weighted_quantiles(ranks, ones, (0.9, 0.95, 0.99, 0.995)), [1, 2, 2, 30])


if __name__ == "__main__":
    unittest.main()
