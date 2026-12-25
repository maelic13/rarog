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
        # position, quiet, reduced depth, s + gain - alpha, first search > alpha;
        # the checking quiet is in neither move table
        self.assertEqual(columns(collector.move), [(7, 1, 1, 90, 1), (7, 0, 2, 871, 0)])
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
