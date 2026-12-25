"""Read a search record (`RecordFile`): check it, count it, and fit its tables.

    python tools/search_tables.py RECORD [--tables FOLDER] [--bootstrap 200]

A record is the text a `search-record` build writes; tools/search_record_format.txt
lists its lines and fields. The check: every line is one of the eight types with its
required fields; every `up` that is not 0 names an `N` or `Q` line of the same run;
node ids are unique and above the id of the search's `G` line; `G` and `R` ids never
go back. A `G` line with `id=0` starts a new run, so appended runs read as one record.
The exit status is 1 when a check fails.

With `--tables` the record must have been priced and tagged (tools/search_record_run.py):
the tables are written to FOLDER as tables.txt and tables.rs. Positions of odd tag are
fitted on; positions of even tag are held out. Needs numpy.

  ERR[class][d]  P(value >= beta) = 1 / (1 + exp(-(e - beta - m) / w)) at priced nodes
                 off the principal variation, not in check, by depth 1..12 and by class
                 (H searched to fail high, L the rest)
  MQ[l], MC[l]   the same for a move's first, null-window search passing alpha, against
                 x = s + gain - alpha at reduced depth 0..12, quiets and captures that
                 give no check
  w1             half the spread from the 16th to the 84th percentile of s + s of the
                 parent, neither in check nor after a null move
  L[d][n], KIND  -log2 of how often a move raised alpha when searched in full, in 1/64
  RANK[d][i]     the move count below which the best quiet fell, by share of nodes

Beside each logistic table tables.txt prints the same fit on the samples within 600 of 0,
and observed against fitted rates, to show how well the curve describes them. Neither
goes into tables.rs.
"""

from __future__ import annotations

import argparse
import array
import collections
import dataclasses
import math
import pathlib
import sys
from typing import Iterable

RULES = ("razor", "rfp", "nmp", "pc", "smallpc")
RULE_NAMES = {
    "razor": "razoring",
    "rfp": "reverse futility",
    "nmp": "null move",
    "pc": "ProbCut",
    "smallpc": "table ProbCut",
}
EXITS = ("draw", "mdp", "ttcut", "tb", "razor", "rfp", "nmp", "probcut", "smallpc", "multicut", "stop", "loop")
QUIESCENCE_EXITS = ("draw", "ttcut", "standpat", "loop")

REQUIRED = {
    "G": "fen",
    "N": "key ply kind d0 alpha beta check r50 razor rfp nmp pc smallpc searched handed exit value nodes",
    "M": "move kind check gain d a see end",
    "S": "ply d move ttv ttd ttb bar xd xv",
    "Q": "key ply pv check alpha beta r50 exit value nodes",
    "H": "stm depth ply check pawnkey h1 h2 h3 h4 h5 h6 quiets captures qgen cgen best",
    "C": "src ply depth value s raw cv bonus excl stm queen pawnkey minorkey npwkey npbkey "
         "prev cont2 cont4 cont6 mat",
    "R": "depth score best share effort nodes fail_low fail_high width width_last stopped ms",
}
REQUIRED = {tag: frozenset(("id up " + names).split()) for tag, names in REQUIRED.items()}

#: Errors kept with their text; the rest are only counted.
SHOWN = 20

#: From this size on a value is a tablebase or mate score.
DECISIVE = 31507
#: The least samples a cell is fitted from.
CELL = 400
DEPTHS = range(1, 13)
LENGTHS = range(0, 13)
RANKS = 32
SHARES = (0.90, 0.95, 0.98, 0.99, 0.995)
KINDS = ("principal", "stored H", "stored L", "H", "L")
#: A split is taken where it lowers the held-out log-loss by this share or more.
SPLIT_GAIN = 0.01
#: The reach of the second fit printed beside each table, to show what the far
#: samples do. It is not one of the card's tables.
INNER = 600
#: The bins of the observed against fitted rates.
BINS = (-100_000, -1000, -400, -150, -75, 0, 75, 150, 400, 1000, 100_000)


class IdSet:
    """The node ids of one run, a bit each."""

    def __init__(self) -> None:
        self.bits = bytearray()

    def add(self, number: int) -> bool:
        """Adds `number`; False when it was there already."""
        byte, bit = divmod(number, 8)
        if byte >= len(self.bits):
            self.bits.extend(bytes(byte + 1 - len(self.bits) + len(self.bits) // 2))
        new = not self.bits[byte] & 1 << bit
        self.bits[byte] |= 1 << bit
        return new


@dataclasses.dataclass
class Summary:
    runs: int = 0
    priced: int = 0
    lines: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    exits: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    fired: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    reached: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    errors: list = dataclasses.field(default_factory=list)
    error_count: int = 0

    def fail(self, where: str, what: str) -> None:
        self.error_count += 1
        if len(self.errors) < SHOWN:
            self.errors.append(f"{where}: {what}")


class Reader:
    """Takes a record a line at a time."""

    def __init__(self) -> None:
        self.summary = Summary()
        self.number = 0
        self._start_run()

    def _start_run(self) -> None:
        self.nodes = IdSet()
        self.waiting: dict[int, int] = {}
        self.search_id = 0
        self.last_id = 0

    def _end_run(self) -> None:
        for up, number in sorted(self.waiting.items(), key=lambda item: item[1]):
            self.summary.fail(f"line {number}", f"up={up} names no N or Q line")

    def read(self, line: str) -> tuple[str, dict[str, str]] | None:
        """Checks one line and returns its tag and fields, where it is a record line."""
        self.number += 1
        where = f"line {self.number}"
        words = line.split()
        if not words:
            self.summary.fail(where, "empty line")
            return None
        tag, pairs = words[0], [word.split("=", 1) for word in words[1:]]
        if tag not in REQUIRED or any(len(pair) != 2 for pair in pairs):
            self.summary.fail(where, "not a record line")
            return None
        fields = dict(pairs)
        if len(fields) != len(pairs):
            self.summary.fail(where, f"{tag} line has a field twice")
        missing = REQUIRED[tag] - fields.keys()
        if tag == "S" and not fields.keys() & {"ext", "multicut"}:
            missing |= {"ext|multicut"}
        if missing:
            self.summary.fail(where, f"{tag} line lacks {' '.join(sorted(missing))}")
        try:
            number, up = int(fields["id"]), int(fields["up"])
        except (KeyError, ValueError):
            self.summary.fail(where, f"{tag} line has no whole-number id and up")
            return None
        if tag == "G" and number == 0:
            self._end_run()
            self._start_run()
            self.summary.runs += 1
        self.summary.lines[tag] += 1
        self._check_ids(where, tag, number, up)
        if tag == "N":
            self._count_node(where, fields)
        elif tag == "Q" and fields.get("exit") not in QUIESCENCE_EXITS:
            self.summary.fail(where, f"Q line has exit={fields.get('exit')}")
        return tag, fields

    def _check_ids(self, where: str, tag: str, number: int, up: int) -> None:
        if tag in ("G", "R"):
            if number < self.last_id:
                self.summary.fail(where, f"{tag} id {number} is below an earlier {self.last_id}")
            self.last_id = number
            if tag == "G":
                self.search_id = number
            if up:
                self.summary.fail(where, f"{tag} line has up={up}")
        elif number <= self.search_id:
            self.summary.fail(where, f"{tag} id {number} is not above the G line's {self.search_id}")
        if tag in ("N", "Q"):
            if up != number:
                self.summary.fail(where, f"{tag} line has up={up}, not its id {number}")
            if number > 0 and not self.nodes.add(number):
                self.summary.fail(where, f"node id {number} twice")
            self.waiting.pop(number, None)
        elif tag not in ("G", "R") and up:
            if up != number:
                self.summary.fail(where, f"{tag} line has up={up}, not its node's id {number}")
            self.waiting.setdefault(up, self.number)

    def _count_node(self, where: str, fields: dict[str, str]) -> None:
        exit_name = fields.get("exit")
        if exit_name not in EXITS:
            self.summary.fail(where, f"N line has exit={exit_name}")
        self.summary.exits[exit_name] += 1
        self.summary.priced += "priced" in fields
        for rule in RULES:
            said = fields.get(rule)
            if said not in ("n", "0", "1"):
                self.summary.fail(where, f"N line has {rule}={said}")
            self.summary.reached[rule] += said in ("0", "1")
            self.summary.fired[rule] += said == "1"

    def done(self) -> Summary:
        self._end_run()
        if not self.summary.runs:
            self.summary.fail("record", "no G line with id=0: not a whole run")
        return self.summary


def read_record(lines: Iterable[str], collector: "Collector | None" = None) -> Summary:
    reader = Reader()
    for line in lines:
        parsed = reader.read(line)
        if collector is not None and parsed is not None and not reader.summary.error_count:
            collector.take(*parsed)
    return reader.done()


def report(summary: Summary) -> str:
    out = [f"runs {summary.runs}, searches {summary.lines['G']}", "", "lines"]
    out += [f"  {tag}  {summary.lines[tag]:>12,}" for tag in REQUIRED]
    nodes = summary.lines["N"]
    if nodes:
        out += ["", f"how the {nodes:,} sampled main-search nodes ended ({summary.priced:,} priced)"]
        out += [f"  {name:<10} {summary.exits[name]:>12,}  {100 * summary.exits[name] / nodes:6.2f}%"
                for name in EXITS if summary.exits[name]]
        out += ["", "rules before the move loop, as shares of the sampled main-search nodes",
                "  fired: the rule's condition held; for the null move and ProbCut that starts",
                "  their searches, and the ends above say where they cut",
                f"  {'':<18} {'reached':>8}  {'fired':>8}"]
        out += [f"  {RULE_NAMES[rule]:<18} {100 * summary.reached[rule] / nodes:7.2f}%  "
                f"{100 * summary.fired[rule] / nodes:7.2f}%" for rule in RULES]
    if summary.error_count:
        out += ["", f"{summary.error_count:,} check failures"]
        out += [f"  {error}" for error in summary.errors]
    else:
        out += ["", "checks passed"]
    return "\n".join(out)


# --- the samples -------------------------------------------------------------


class Columns:
    """Named whole-number columns of one kind of sample."""

    def __init__(self, *names: str) -> None:
        self.names = names
        self.data = [array.array("i") for _ in names]

    def add(self, *values: int) -> None:
        for column, value in zip(self.data, values, strict=True):
            column.append(value)

    def __len__(self) -> int:
        return len(self.data[0])

    def arrays(self):
        import numpy

        return {name: numpy.array(column, dtype=numpy.int64) for name, column in zip(self.names, self.data)}


class Collector:
    """The samples of the tables, taken from a record's lines."""

    def __init__(self) -> None:
        #: ERR: a priced node, its class (1 for H), depth, gap, outcome and improving flags.
        self.err = Columns("pos", "high", "d", "g", "y", "imp0", "imp1")
        #: MQ and MC: a move's first search, its reduced depth, x and outcome.
        self.move = Columns("pos", "quiet", "l", "x", "y")
        #: w1: a node's and its parent's evaluations summed.
        self.spread = Columns("pos", "sum", "after_null")
        #: L and KIND: a move searched in full.
        self.rate = Columns("pos", "d", "n", "kind", "y")
        #: RANK: the best quiet's move count.
        self.rank = Columns("pos", "d", "imp", "rank")
        self.position: int | None = None
        self.positions: set[int] = set()
        self.moves: dict[str, list[dict[str, str]]] = {}
        self.untagged = 0

    def take(self, tag: str, fields: dict[str, str]) -> None:
        if tag == "G":
            self.moves.clear()
            if "tag" in fields:
                self.position = int(fields["tag"])
                self.positions.add(self.position)
            else:
                self.position = None
                self.untagged += 1
        elif tag == "M":
            self.moves.setdefault(fields["up"], []).append(fields)
        elif tag == "N":
            moves = self.moves.pop(fields["id"], [])
            if self.position is not None:
                self._node(fields, moves)

    def _node(self, f: dict[str, str], moves: list[dict[str, str]]) -> None:
        position = self.position
        quiet_node = f["check"] == "0" and "s" in f
        s = int(f["s"]) if quiet_node else 0
        if quiet_node and "ps" in f and f.get("pcheck") == "0":
            parent = int(f["ps"])
            if abs(s) < DECISIVE and abs(parent) < DECISIVE:
                self.spread.add(position, s + parent, int("afternull" in f))
        if "priced" not in f:
            return

        if (f["kind"] in ("H", "L") and quiet_node and "e" in f and "d1" in f
                and f["exit"] in ("loop", "multicut")):
            d, e, beta, value = int(f["d1"]), int(f["e"]), int(f["beta"]), int(f["value"])
            if d in DEPTHS and max(abs(e), abs(beta), abs(value)) < DECISIVE:
                self.err.add(position, int(f["kind"] == "H"), d, e - beta, int(value >= beta),
                             int(f.get("imp0", "0")), int(f.get("imp1", "0")))

        stored = f.get("stored") == "1"
        if f["kind"] in ("pv", "root"):
            kind = 0
        elif f["kind"] == "H":
            kind = 1 if stored else 3
        else:
            kind = 2 if stored else 4

        for m in moves:
            if m["end"] != "searched":
                continue
            alpha, d = int(m["a"]), int(m["d"])
            if abs(alpha) >= DECISIVE:
                continue
            if d in DEPTHS:
                self.rate.add(position, d, min(int(m["rank"]), RANKS), kind, int(int(m["v"]) > alpha))
            first = m.get("red_v", m.get("zw_v"))
            if first is None or not quiet_node or m["check"] != "0":
                continue
            quiet = m["kind"] == "q"
            if not quiet and m["cs"] != "1":
                continue
            first_value = int(first)
            if max(abs(first_value), abs(s)) >= DECISIVE:
                continue
            reduced = int(m.get("red_d", m.get("zw_d")))
            self.move.add(position, int(quiet), min(max(reduced, 0), 12),
                          s + int(m["gain10"]) - alpha, int(first_value > alpha))

        if f["check"] == "0" and f.get("bkind") == "q" and "imp1" in f:
            best = next((m for m in moves if m["move"] == f["best"]), None)
            if best is not None and int(best["d"]) in DEPTHS:
                self.rank.add(position, int(best["d"]), int(f["imp1"]), int(f["brank"]))


# --- the logistic fit --------------------------------------------------------


class Cell:
    """The samples of one cell, ready to be fitted under any weighting of positions."""

    def __init__(self, x, y, position) -> None:
        import numpy

        self.size = len(x)
        self.values, self.where = numpy.unique(x, return_inverse=True)
        self.y = y.astype(float)
        self.position = position

    def fit(self, weights=None, start=None) -> tuple[float, float] | None:
        """(m, w) by maximum likelihood; None where there is no rising curve to find."""
        import numpy

        each = None if weights is None else weights[self.position]
        n = numpy.bincount(self.where, weights=each, minlength=len(self.values)).astype(float)
        hits = self.y if each is None else self.y * each
        k = numpy.bincount(self.where, weights=hits, minlength=len(self.values))
        total, won = n.sum(), k.sum()
        if not 0 < won < total:
            return None
        x = self.values.astype(float)
        mean = (n * x).sum() / total
        deviation = math.sqrt((n * (x - mean) ** 2).sum() / total)
        if deviation == 0:
            return None
        t = (x - mean) / deviation

        def likelihood(beta) -> float:
            z = beta[0] + beta[1] * t
            return float((k * z - n * numpy.logaddexp(0, z)).sum())

        beta = numpy.array([math.log(won / (total - won)), 1.0])
        if start is not None:
            m, w = start
            beta = numpy.array([(mean - m) / w, deviation / w])
        best = likelihood(beta)
        for _ in range(100):
            p = 1 / (1 + numpy.exp(-numpy.clip(beta[0] + beta[1] * t, -50, 50)))
            residual, curve = k - n * p, n * p * (1 - p)
            gradient = numpy.array([residual.sum(), (residual * t).sum()])
            hessian = numpy.array([[curve.sum(), (curve * t).sum()],
                                   [(curve * t).sum(), (curve * t * t).sum()]])
            try:
                step = numpy.linalg.solve(hessian, gradient)
            except numpy.linalg.LinAlgError:
                return None
            # Halve a step that loses likelihood: Newton overshoots on a flat curve.
            for _ in range(40):
                trial = likelihood(beta + step)
                if trial >= best - 1e-9:
                    break
                step /= 2
            beta, best = beta + step, max(trial, best)
            if numpy.abs(step).max() < 1e-7:
                break
        slope = beta[1] / deviation
        if slope <= 0:
            return None
        intercept = beta[0] - beta[1] * mean / deviation
        return float(-intercept / slope), float(1 / slope)


def borrow(fitted: dict[int, tuple], rows: Iterable[int]) -> tuple[dict[int, tuple], dict[int, int]]:
    """Each row's pair, and the row it came from: its own, else the next shallower
    fitted row's, else (below the first fitted one) the next deeper."""
    pairs, source = {}, {}
    for row in rows:
        shallower = [r for r in fitted if r <= row]
        deeper = [r for r in fitted if r > row]
        if shallower or deeper:
            chosen = max(shallower) if shallower else min(deeper)
            pairs[row], source[row] = fitted[chosen], chosen
    return pairs, source


def smooth(pairs: dict[int, tuple], source: dict[int, int]) -> dict[int, tuple[int, int]]:
    """w non-decreasing in the row and at least 1; m its least-squares line over the
    rows that have their own fit; both whole."""
    import numpy

    own = sorted(row for row in pairs if source[row] == row)
    if len(own) >= 2:
        slope, intercept = numpy.polyfit(own, [pairs[row][0] for row in own], 1)
    else:
        slope, intercept = 0.0, pairs[own[0]][0]
    out, width = {}, 0.0
    for row in sorted(pairs):
        width = max(width, pairs[row][1])
        out[row] = (round(float(intercept + slope * row)), max(1, round(width)))
    return out


@dataclasses.dataclass
class Table:
    raw: dict[int, tuple[float, float]]
    source: dict[int, int]
    smoothed: dict[int, tuple[int, int]]
    count: dict[int, int]


class Family:
    """The cells of one table, by row (a depth or a reduced depth)."""

    def __init__(self, data, mask, row_name: str, x_name: str, rows: range, position) -> None:
        self.rows = rows
        self.cells = {}
        for row in rows:
            chosen = mask & (data[row_name] == row)
            if chosen.any():
                self.cells[row] = Cell(data[x_name][chosen], data["y"][chosen], position[chosen])
        self.start: dict[int, tuple] = {}

    def table(self, weights=None) -> Table | None:
        fitted = {}
        for row, cell in self.cells.items():
            if cell.size >= CELL:
                pair = cell.fit(weights, self.start.get(row))
                if pair is not None:
                    fitted[row] = pair
        if not fitted:
            return None
        if weights is None:
            self.start = dict(fitted)
        raw, source = borrow(fitted, self.rows)
        count = {row: self.cells[row].size if row in self.cells else 0 for row in self.rows}
        return Table(raw, source, smooth(raw, source), count)


def log_loss(data, mask, row_name: str, x_name: str, table: Table, key: str):
    """Each masked sample's loss under the table's pairs, raw or smoothed."""
    import numpy

    pairs = getattr(table, key)
    lookup = numpy.zeros((max(pairs) + 1, 2))
    for row, pair in pairs.items():
        lookup[row] = pair
    rows = data[row_name][mask]
    m, w = lookup[rows, 0], lookup[rows, 1]
    z = numpy.clip((data[x_name][mask] - m) / w, -30, 30)
    y = data["y"][mask]
    return numpy.logaddexp(0, z) - y * z


def calibration(x, y, pair: tuple[float, float]) -> list[str]:
    """Each bin's observed pass rate beside the rate the pair gives its samples."""
    import numpy

    m, w = pair
    fitted = 1 / (1 + numpy.exp(-numpy.clip((x - m) / w, -50, 50)))
    out = []
    for low, high in zip(BINS, BINS[1:]):
        chosen = (x >= low) & (x < high)
        if chosen.any():
            out.append(f"    [{low:>7}, {high:>7})  {int(chosen.sum()):>9,}  observed {y[chosen].mean():.4f}"
                       f"  fitted {fitted[chosen].mean():.4f}")
    return out


def split_gain(data, groups: list, coarse: list, position, held, draws) -> dict | None:
    """The held-out log-loss of one table set per `coarse` mask against one per finer
    `groups` mask, each fitted on the other half. `groups` is a list of (coarse index,
    mask); a sample belongs to one mask of each list."""
    import numpy

    out = {}
    for key in ("smoothed", "raw"):
        losses = []
        for masks in (coarse, [mask for _, mask in groups]):
            total = numpy.zeros(len(data["y"]))
            for mask in masks:
                table = Family(data, mask & ~held, "d", "g", DEPTHS, position).table()
                if table is None:
                    return None
                total[mask & held] = log_loss(data, mask & held, "d", "g", table, key)
            losses.append(numpy.bincount(position[held], weights=total[held], minlength=draws.shape[1]))
        without, with_ = losses
        gain = (without.sum() - with_.sum()) / without.sum()
        spread = [(d @ without - d @ with_) / (d @ without) for d in draws if d @ without > 0]
        samples = int(held.sum())
        out[key] = (without.sum() / samples, with_.sum() / samples, float(gain),
                    float(numpy.std(spread)) if spread else float("nan"))
    return out


# --- the other statistics ----------------------------------------------------


def weighted_quantiles(values, weights, shares) -> list[float]:
    """For each share, the smallest value at or below which it lies."""
    import numpy

    order = numpy.argsort(values, kind="stable")
    running = numpy.cumsum(weights[order])
    return [float(values[order][min(numpy.searchsorted(running, share * running[-1] - 1e-9), len(order) - 1)])
            for share in shares]


def half_spread(sums, weights) -> float:
    low, high = weighted_quantiles(sums, weights, (0.16, 0.84))
    return (high - low) / 2


def rate_bits(raised: float, moves: float) -> float:
    """-log2 of the share of moves that raised alpha, in 1/64; half a move where none did."""
    share = raised / moves if raised else 0.5 / (moves + 1)
    return -64 * math.log2(share)


def rate_table(n, k):
    """L[d][n] from the counts, and which cells took the plane in log d and log n."""
    import numpy

    bits = numpy.full((13, RANKS + 1), numpy.nan)
    own = [(d, rank) for d in DEPTHS for rank in range(1, RANKS + 1) if n[d, rank] >= CELL]
    for d, rank in own:
        bits[d, rank] = rate_bits(k[d, rank], n[d, rank])
    planed = numpy.zeros((13, RANKS + 1), dtype=bool)
    if len(own) >= 3:
        design = numpy.array([[1.0, math.log(d), math.log(rank)] for d, rank in own])
        plane = numpy.linalg.lstsq(design, numpy.array([bits[d, rank] for d, rank in own]), rcond=None)[0]
        for d in DEPTHS:
            for rank in range(1, RANKS + 1):
                if n[d, rank] < CELL:
                    bits[d, rank] = max(0.0, float(plane @ (1.0, math.log(d), math.log(rank))))
                    planed[d, rank] = True
    return bits, planed


def rank_table(data, weights, position):
    """RANK[d][i] at each share, with the depth each row was read from."""
    out, source, count = {}, {}, {}
    for improving in (0, 1):
        fitted = {}
        for d in DEPTHS:
            chosen = (data["d"] == d) & (data["imp"] == improving)
            count[d, improving] = int(chosen.sum())
            if count[d, improving] >= CELL:
                fitted[d] = tuple(weighted_quantiles(data["rank"][chosen], weights[position[chosen]], SHARES))
        rows, source_of = borrow(fitted, DEPTHS)
        for d, values in rows.items():
            out[d, improving], source[d, improving] = values, source_of[d]
    return out, source, count


# --- the tables --------------------------------------------------------------


@dataclasses.dataclass
class Tables:
    text: str
    source: str


def fit_tables(collector: Collector, replicates: int, record: str, seed: int = 1) -> Tables:
    import numpy

    ids = sorted(collector.positions)
    dense = numpy.zeros(max(ids) + 1, dtype=numpy.int64)
    dense[ids] = numpy.arange(len(ids))
    held_position = numpy.array([number % 2 == 0 for number in ids])
    generator = numpy.random.default_rng(seed)

    def draws(chosen) -> numpy.ndarray:
        """`replicates` resamplings of the chosen positions, as weights of all positions."""
        pool = numpy.flatnonzero(chosen)
        out = numpy.zeros((replicates, len(ids)))
        for row in out:
            row[:] = numpy.bincount(generator.choice(pool, len(pool)), minlength=len(ids))
        return out

    fitting_draws, held_draws = draws(~held_position), draws(held_position)
    ones = numpy.ones(len(ids))

    def load(columns: Columns):
        data = columns.arrays()
        position = dense[data.pop("pos")]
        return data, position, held_position[position]

    out = [f"record {record}",
           f"positions {len(ids)}: {int((~held_position).sum())} fitted on, {int(held_position.sum())} held out",
           f"standard errors: {replicates} bootstrap resamplings of positions, seed {seed}", ""]
    source = [f"// Written by tools/search_tables.py from {record}. Do not edit.", ""]

    def pairs_block(title: str, family: Family, row_label: str, inner: Family) -> Table | None:
        table = family.table()
        if table is None:
            out.append(f"{title}: no cell can be fitted")
            return None
        spread = [family.table(weights) for weights in fitting_draws]
        near = inner.table()
        out.append(title)
        out.append(f"  {row_label:>3} {'nodes':>9} {'from':>4} {'m raw':>8} {'se':>6} {'w raw':>8} {'se':>6}"
                   f" {'m':>6} {'se':>6} {'w':>6} {'se':>6} | within {INNER}: {'m':>6} {'w':>6} {'left out':>8}")
        for row in family.rows:
            if row not in table.raw:
                continue
            errors = [float(numpy.std([getattr(t, key)[row][i] for t in spread if t is not None and row in
                                       getattr(t, key)])) for key, i in
                      (("raw", 0), ("raw", 1), ("smoothed", 0), ("smoothed", 1))]
            (m, w), (ms, ws) = table.raw[row], table.smoothed[row]
            line = (f"  {row:>3} {table.count[row]:>9,} {table.source[row]:>4} {m:8.1f} {errors[0]:6.1f}"
                    f" {w:8.1f} {errors[1]:6.1f} {ms:>6} {errors[2]:6.1f} {ws:>6} {errors[3]:6.1f}")
            if near is not None and row in near.raw and table.count[row]:
                left_out = 1 - near.count[row] / table.count[row]
                line += f" |              {near.raw[row][0]:6.0f} {near.raw[row][1]:6.0f} {100 * left_out:7.1f}%"
            out.append(line)
        out.append("")
        return table

    def rust_pairs(table: Table | None, rows: range) -> str:
        pairs = table.smoothed if table else {}
        values = [pairs.get(max(row, rows.start), (0, 1)) for row in range(13)]
        return "[" + ", ".join(f"({m}, {w})" for m, w in values) + "]"

    # ERR, and the splits it may take.
    err, position, held = load(collector.err)
    fitting = ~held
    everything = numpy.ones(len(position), dtype=bool)
    out += [f"ERR samples: {len(position):,} priced nodes, {int(fitting.sum()):,} fitted on",
            "  a row with fewer than 400 nodes takes the next shallower row (from);",
            "  m and w are the raw pairs, then w made non-decreasing and m its line, whole;",
            f"  'within {INNER}' is the same fit without the samples farther than {INNER} from 0, not the card's", ""]

    def both_reaches(data, mask, row_name, x_name, rows, position) -> tuple[Family, Family]:
        near = mask & (numpy.abs(data[x_name]) <= INNER)
        return (Family(data, mask, row_name, x_name, rows, position),
                Family(data, near, row_name, x_name, rows, position))

    def err_block(title: str, mask) -> Table | None:
        whole, near = both_reaches(err, mask, "d", "g", DEPTHS, position)
        return pairs_block(title, whole, "d", near)

    pooled = err_block("ERR, one table for both classes", fitting)
    classes = [err_block(f"ERR class {name}", fitting & (err["high"] == high)) for high, name in ((0, "L"), (1, "H"))]
    for high, name, table in ((0, "L", classes[0]), (1, "H", classes[1])):
        for d in (1, 8):
            chosen = fitting & (err["high"] == high) & (err["d"] == d)
            if table is None or not chosen.any():
                continue
            out.append(f"  ERR class {name}, depth {d}, against its raw pair")
            out += calibration(err["g"][chosen], err["y"][chosen], table.raw[d])
    out.append("")

    out.append("splits: held-out log-loss without and with, and the relative gain (taken at 1% or more)")
    out.append(f"  {'split':<34} {'tables':<8} {'without':>9} {'with':>9} {'gain':>8} {'se':>7}")
    gains = {}

    def split(name: str, coarse: list, groups: list) -> None:
        result = split_gain(err, groups, coarse, position, held, held_draws)
        if result is None:
            out.append(f"  {name:<34} cannot be fitted")
            return
        for key, (without, with_, gain, error) in result.items():
            out.append(f"  {name:<34} {key:<8} {without:9.5f} {with_:9.5f} {100 * gain:7.2f}% {100 * error:6.2f}%")
        gains[name] = result["smoothed"][2]

    by_class = [err["high"] == 0, err["high"] == 1]
    split("class (H, L)", [everything], [(0, mask) for mask in by_class])
    for flag, what in (("imp0", "two plies back"), ("imp1", "widened")):
        split(f"improving {what}, alone", [everything], [(0, err[flag] == value) for value in (0, 1)])
        split(f"improving {what}, within class", by_class,
              [(high, mask & (err[flag] == value)) for high, mask in enumerate(by_class) for value in (0, 1)])
    out.append("")
    class_passes = gains.get("class (H, L)", 0) >= SPLIT_GAIN
    chosen = classes if class_passes else [pooled, pooled]
    source += [f"/// (m, w) by class (0 L, 1 H) and depth; entry 0 repeats depth 1. {'Split' if class_passes else 'One table for both'}.",
               "pub const ERR: [[(i32, i32); 13]; 2] = ["]
    source += [f"    {rust_pairs(table, DEPTHS)}," for table in chosen]
    source += ["];", ""]

    # The move tables.
    move, position, held = load(collector.move)
    for quiet, name, what in ((1, "MQ", "quiets"), (0, "MC", "captures")):
        mask = ~held & (move["quiet"] == quiet)
        whole, near = both_reaches(move, mask, "l", "x", LENGTHS, position)
        table = pairs_block(f"{name}, {what} that give no check: {int(mask.sum()):,} moves fitted on",
                            whole, "l", near)
        for reduced in (0, 1, 3):
            chosen = mask & (move["l"] == reduced)
            if table is None or not chosen.any():
                continue
            out.append(f"  {name}[{reduced}] against its raw pair")
            out += calibration(move["x"][chosen], move["y"][chosen], table.raw[reduced])
        out.append("")
        source += [f"/// (m, w) of x = s + gain - alpha for {what}, by reduced depth.",
                   f"pub const {name}: [(i32, i32); 13] = {rust_pairs(table, LENGTHS)};", ""]

    # w1.
    spread, position, held = load(collector.spread)
    for label, mask in (("after no null move", ~held & (spread["after_null"] == 0)), ("all", ~held)):
        sums, where = spread["sum"][mask], position[mask]
        if not len(sums):
            out.append(f"w1, {label}: no sample")
            continue
        value = half_spread(sums, ones[where])
        error = float(numpy.std([half_spread(sums, w[where]) for w in fitting_draws]))
        out.append(f"w1 = {value:.1f} (se {error:.1f}), {label}: {len(sums):,} parent and child pairs")
        if label != "all":
            source += ["/// Half the spread of s + the parent's s.", f"pub const W1: i32 = {round(value)};", ""]
    out.append("")

    # L and KIND.
    rate, position, held = load(collector.rate)
    keep = ~held
    cell, kind = rate["d"][keep] * (RANKS + 1) + rate["n"][keep], rate["kind"][keep]
    y, where = rate["y"][keep].astype(float), position[keep]

    def counts(weights):
        each = weights[where]
        size = 13 * (RANKS + 1)
        n = numpy.bincount(cell, weights=each, minlength=size).reshape(13, RANKS + 1)
        k = numpy.bincount(cell, weights=each * y, minlength=size).reshape(13, RANKS + 1)
        return n, k, numpy.bincount(kind, weights=each, minlength=5), numpy.bincount(kind, weights=each * y, minlength=5)

    n, k, kind_n, kind_k = counts(ones)
    bits, planed = rate_table(n, k)
    resampled = [counts(w) for w in fitting_draws]
    tables = numpy.array([rate_table(r[0], r[1])[0] for r in resampled])
    out.append(f"L[d][n], 1/64 bit, {int(keep.sum()):,} moves fitted on; * from the plane (under {CELL} moves)")
    shown = (1, 2, 3, 4, 6, 8, 12, 16, 24, 32)
    out.append("  d \\ n " + "".join(f"{rank:>11}" for rank in shown))
    for d in DEPTHS:
        cells = []
        for rank in shown:
            if math.isnan(bits[d, rank]):
                cells.append(f"{'-':>11}")
                continue
            error = float(numpy.nanstd(tables[:, d, rank]))
            cells.append(f"{bits[d, rank]:5.0f}{'*' if planed[d, rank] else ' '}{error:4.0f} ")
        out.append(f"  {d:<6}" + "".join(cells))
    out.append(f"  cells: {int(sum(1 for d in DEPTHS for r in range(1, RANKS + 1) if n[d, r] >= CELL))} of "
               f"{12 * RANKS} fitted from their own moves (value, then se)")
    out.append("")
    out.append("KIND, 1/64 bit, by the kind of node")
    values = []
    for index, name in enumerate(KINDS):
        value = rate_bits(kind_k[index], kind_n[index]) if kind_n[index] else 0.0
        errors = [rate_bits(r[3][index], r[2][index]) for r in resampled if r[2][index]]
        values.append(round(value))
        out.append(f"  {name:<10} {value:6.1f} (se {float(numpy.std(errors)) if errors else 0:.1f}), "
                   f"{int(kind_n[index]):,} moves")
    out.append("")
    source += ["/// -log2 of the rate of raising alpha, in 1/64, by depth and move count.",
               f"pub const RATE_BITS: [[i32; {RANKS + 1}]; 13] = ["]
    for d in range(13):
        row = [0 if rank == 0 or math.isnan(bits[max(d, 1), rank]) else round(float(bits[max(d, 1), rank]))
               for rank in range(RANKS + 1)]
        source.append(f"    [{', '.join(map(str, row))}],")
    source += ["];", "", f"/// The same by kind of node: {', '.join(KINDS)}.",
               f"pub const KIND_BITS: [i32; 5] = [{', '.join(map(str, values))}];", ""]

    # RANK.
    rank, position, held = load(collector.rank)
    keep = ~held
    kept = {name: column[keep] for name, column in rank.items()}
    where = position[keep]
    ranks, ranks_from, ranks_count = rank_table(kept, ones, where)
    resampled = [rank_table(kept, w, where)[0] for w in fitting_draws]
    out.append(f"RANK[d][improving], the best quiet's move count at each share; {int(keep.sum()):,} nodes"
               " fitted on (value, then se)")
    out.append(f"  {'d':>3} {'imp':>3} {'nodes':>8} {'from':>4} " + "".join(f"{share:>12}" for share in SHARES))
    for d in DEPTHS:
        for improving in (0, 1):
            if (d, improving) not in ranks:
                continue
            cells = []
            for index in range(len(SHARES)):
                error = float(numpy.std([t[d, improving][index] for t in resampled if (d, improving) in t]))
                cells.append(f"{ranks[d, improving][index]:6.0f}{error:5.1f} ")
            out.append(f"  {d:>3} {improving:>3} {ranks_count[d, improving]:>8,} {ranks_from[d, improving]:>4} "
                       + "".join(cells))
    out.append("")
    source += [f"/// The shares of RANK, in 1/1000.",
               f"pub const RANK_SHARES: [i32; {len(SHARES)}] = [{', '.join(str(round(1000 * s)) for s in SHARES)}];",
               "", "/// The best quiet's move count at each share, by depth and improving.",
               f"pub const RANK: [[[i32; {len(SHARES)}]; 2]; 13] = ["]
    for d in range(13):
        rows = [", ".join(str(round(v)) for v in ranks.get((max(d, 1), i), (0,) * len(SHARES))) for i in (0, 1)]
        source.append(f"    [[{rows[0]}], [{rows[1]}]],")
    source += ["];", ""]

    # The readings beside the registered predictions.
    out.append("readings for the registered predictions")
    family = Family(err, (~held_position[dense[numpy.array(collector.err.data[0])]]) & (err["high"] == 0),
                    "d", "g", DEPTHS, dense[numpy.array(collector.err.data[0])])

    def exponent(table: Table | None) -> float | None:
        if table is None:
            return None
        own = [row for row in table.raw if table.source[row] == row]
        if len(own) < 2:
            return None
        return float(numpy.polyfit(numpy.log(own), [math.log(table.raw[row][1]) for row in own], 1)[0])

    value = exponent(family.table())
    errors = [e for e in (exponent(family.table(w)) for w in fitting_draws) if e is not None]
    out.append(f"  exponent of a power fit to w of class L before smoothing: "
               + (f"{value:.3f} (se {float(numpy.std(errors)):.3f})" if value is not None else "none"))
    for name, gain in gains.items():
        out.append(f"  {name}: gain {100 * gain:.2f}%, passes the 1% test: {'yes' if gain >= SPLIT_GAIN else 'no'}")
    return Tables("\n".join(out) + "\n", "\n".join(source))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("record", help="a file a search-record build wrote")
    parser.add_argument("--tables", type=pathlib.Path, help="fit the tables of a priced record into this folder")
    parser.add_argument("--bootstrap", type=int, default=200)
    args = parser.parse_args()
    collector = Collector() if args.tables else None
    try:
        with open(args.record, encoding="ascii", errors="replace") as record:
            summary = read_record(record, collector)
    except OSError as error:
        print(f"cannot read {args.record}: {error}", file=sys.stderr)
        return 2
    print(report(summary))
    if summary.error_count:
        return 1
    if collector is not None:
        if collector.untagged or not collector.positions or not len(collector.err):
            print("no tables: every G line needs a tag and the record priced nodes", file=sys.stderr)
            return 1
        tables = fit_tables(collector, args.bootstrap, pathlib.Path(args.record).name)
        args.tables.mkdir(parents=True, exist_ok=True)
        (args.tables / "tables.txt").write_text(tables.text, encoding="ascii", newline="\n")
        (args.tables / "tables.rs").write_text(tables.source, encoding="ascii", newline="\n")
        print(tables.text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
