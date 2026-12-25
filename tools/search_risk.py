"""The measured chance that a rule of the search is wrong, fitted on a priced record.

    python tools/search_tables.py risk RECORD [QUESTION ...] [--out FILE]

For each question a logistic model P(miss) = 1 / (1 + exp(-score)) is fitted on the
positions of odd tag, over the nodes or moves at which the rule's contracts hold.
Inputs come from a fixed menu and are added greedily while the log-loss on the
positions of even tag falls by 1% of itself or more. The coefficients are rounded to
whole 1/64 and everything below is read with the rounded ones.

A rule fires when score <= LEVEL - LEVEL_D * d, score in 1/64. The two levels are
found on the odd positions, in the depth band 1 to 3 and in the band 6 to 12 (the
pruning depth for a move, whose low band takes depth 0 too), twice: where the form
saves the same work as the port's rules it replaces, and where it fires as often.
Work is, for a node, the nodes under the cuts that were right (the subtree, less a
null search the margin gate would not have run; the null move's also less its own
search) and, for a move, the nodes of the moves dropped, a move's full re-search at
a priced node included. Misses, their size, work and agreement are then read on the
even positions, with standard errors by bootstrap over positions.

`reduction` and `reduction-all` fit the same model to "will this move raise alpha",
on the moves no rule would prune and on every reduced move, and report how the
port's r lies against its score. Needs numpy.
"""

from __future__ import annotations

import argparse
import dataclasses
import math
import pathlib
import sys
import warnings

from search_tables import DECISIVE, Columns, sigmoid

#: The share of its own value the held-out log-loss must fall by for an input to enter.
GAIN = 0.01
#: The quantiles of the fitting half a gap's two knots are chosen from.
KNOT_QUANTILES = (2, 5, 10, 20, 30, 40, 50, 60, 70, 80, 90, 95, 98)
#: The fewest firings a depth band is judged on.
JUDGED = 200

COLUMNS = ("pos", "d", "y", "port", "gap", "shallow", "improving", "oppw", "cv", "ttm", "ttcap", "stored",
           "classh", "pcap", "rank", "zdiff", "zdev", "see", "check", "verdict", "r", "cut", "nodes",
           # The work a cut here would save, whether the null move or ProbCut
           # would have cut anyway, and how far a wrong cut falls short.
           "work", "anyway", "short")

#: An input's name, its column and the unit its coefficient is per.
INPUTS = {
    "gap": ("gap", 64),
    "shallow": ("shallow", 64),
    "depth": ("d", 1),
    "improving": ("improving", 1),
    "opponent_worsening": ("oppw", 1),
    "correction": ("cv", 131072 * 16),
    "table_move": ("ttm", 1),
    "table_capture": ("ttcap", 1),
    "stored_line": ("stored", 1),
    "class_H": ("classh", 1),
    "last_capture": ("pcap", 1),
    "rank": ("rank", 4),
    "standing": (None, 64),
    "exchange": ("see", 64),
    "gives_check": ("check", 1),
    "verdict_high": ("verdict", 1),
}
NODE_MENU = ("gap", "depth", "improving", "opponent_worsening", "correction", "table_move", "table_capture",
             "stored_line", "class_H", "last_capture")
MOVE_MENU = NODE_MENU + ("rank", "standing", "exchange")


@dataclasses.dataclass(frozen=True)
class Question:
    name: str
    asks: str
    replaces: str
    menu: tuple
    #: The column of the depth bands; None where the rule has no depth.
    bands: tuple | None = ((1, 3), (4, 6), (7, 12))
    #: What a firing saves: "cut" the nodes under a right cut, "drop" the nodes of
    #: a dropped move, None where the record counts none.
    work: str | None = "cut"


MOVE_BANDS = ((0, 3), (4, 6), (7, 12))
QUESTIONS = {q.name: q for q in (
    Question("static-cut", "value below beta", "reverse futility", NODE_MENU),
    Question("static-cut-gated", "value below beta, at nodes with no table move or a capture",
             "reverse futility, its table-move gate kept", NODE_MENU),
    Question("static-drop", "value above alpha", "razoring", NODE_MENU),
    Question("null", "the null search does not cut, or cuts wrongly", "the null move's gate", NODE_MENU),
    Question("probcut", "a shallow cut's value below beta", "ProbCut's gate on the table value",
             NODE_MENU + ("shallow",)),
    Question("table-probcut", "value below beta", "the table's ProbCut", NODE_MENU + ("shallow",)),
    Question("cutoff", "value on the other side of the stored verdict", "the cutoff's node test and next probe",
             NODE_MENU + ("shallow", "verdict_high")),
    Question("quiet", "a quiet's first search beats alpha", "count limit, history, quiet futility, quiet exchange",
             MOVE_MENU, MOVE_BANDS, "drop"),
    Question("capture", "a capture's or check's first search beats alpha", "capture futility, capture exchange",
             MOVE_MENU + ("gives_check",), MOVE_BANDS, "drop"),
    Question("quiescence", "a capture's value beats alpha", "count, futility and first exchange test",
             ("gap", "correction", "table_move", "table_capture", "stored_line", "last_capture", "rank", "exchange"),
             None, None),
    Question("reduction", "a reduced move's full result beats alpha (moves no rule would prune)",
             "the late move reduction", MOVE_MENU + ("gives_check",)),
    Question("reduction-all", "a reduced move's full result beats alpha (every reduced move)",
             "the late move reduction", MOVE_MENU + ("gives_check",)),
)}


class Samples:
    """One pass over a record, for every question asked."""

    def __init__(self, names) -> None:
        self.names = tuple(names)
        self.data = {name: Columns(*COLUMNS) for name in self.names}
        self.position = 0
        self.moves: dict = {}
        #: Deviations of nodes with two quiets or more, on the fitting half.
        self.deviations: list = []
        self.left_out = {"check": 0, "null search not run": 0}

    def add(self, name, **values) -> None:
        row = dict.fromkeys(COLUMNS, 0)
        row.update(values, pos=self.position)
        self.data[name].add(*(row[column] for column in COLUMNS))

    def take(self, tag: str, f: dict) -> None:
        if tag == "G":
            self.moves.clear()
            self.position = int(f.get("tag", "0"))
        elif tag == "M":
            self.moves.setdefault(f["up"], []).append(f)
        elif tag == "N":
            moves = self.moves.pop(f["id"], [])
            if "priced" in f and f["exit"] != "stop":
                self._node(f, moves)
        elif tag == "Q" and "priced" in f and "quiescence" in self.data:
            self._quiet_search(f)

    def _node(self, f: dict, moves: list) -> None:
        alpha = int(f.get("alpha_adj", f["alpha"]))
        beta = int(f.get("beta_adj", f["beta"]))
        value = int(f["value"])
        if max(abs(alpha), abs(beta), abs(value)) >= DECISIVE:
            return
        if f["check"] != "0":
            self.left_out["check"] += 1
            return
        # A node that ended before its evaluation reached no rule.
        if "e" not in f or "d1" not in f:
            return
        e, s = int(f["e"]), int(f["s"])
        d = int(f["d1"])
        kind = f["kind"]
        ttm = f.get("ttm", "-")
        ttv = int(f["ttv"]) if "ttv" in f else None
        node = {
            "improving": int(f["imp0"]), "oppw": int(f["oppw"]), "cv": abs(int(f["cv"])),
            "ttm": int(ttm != "-"), "ttcap": int(ttm in ("c", "p")), "stored": int(f.get("stored", "0")),
            "classh": int(kind == "H"), "pcap": int(f.get("pcap", "0")),
        }
        seek = f.get("mate") == "1"
        depth = 1 <= d <= 12
        sharp = abs(e) < DECISIVE
        # What a cut here would save: the subtree, less a null search the
        # margin gate would not have run.
        null_nodes = int(f.get("nmp_n", "0"))
        work = int(f["nodes"]) - (null_nodes if f.get("nmp_gate") == "0" else 0)
        null_cuts = f.get("nmp_gate") != "0" and f.get("nmp_cut") == "1"
        probcut_cuts = f.get("pc_gate") != "0" and "pc_cut" in f
        cut_row = {"work": work, "anyway": int(null_cuts or probcut_cuts), "short": max(beta - value, 0)}
        if depth and sharp:
            if kind in ("H", "L") and not node["stored"] and not (seek and d >= 6):
                row = dict(node, d=d, y=int(value < beta), port=int(f["rfp"] == "1"), gap=e - beta, **cut_row)
                if "static-cut" in self.data:
                    self.add("static-cut", **row)
                if "static-cut-gated" in self.data and ttm != "q":
                    self.add("static-cut-gated", **row)
            if "static-drop" in self.data and kind == "L" and not seek:
                self.add("static-drop", d=d, y=int(value > alpha), port=int(f["razor"] == "1"), gap=e - beta,
                         **dict(cut_row, short=max(value - alpha, 0)), **node)
            if "null" in self.data and f.get("nmp_g", "0").startswith("1"):
                if "nmp_v" not in f:
                    self.left_out["null search not run"] += 1
                else:
                    cut = int(f.get("nmp_cut", "0"))
                    # The search is the rule's cost, so it is no part of what a
                    # cut saves; a search that does not cut has no shortfall.
                    self.add("null", d=d, y=int(not (cut and value >= beta)), port=int(f["nmp"] == "1"),
                             gap=e - beta, cut=cut, verdict=int(cut and value < beta), nodes=null_nodes,
                             work=int(f["nodes"]) - null_nodes, anyway=int(probcut_cuts),
                             short=max(beta - value, 0) if cut else 0, **node)
            later = dict(node, improving=int(f.get("imp1", f["imp0"])))
            dm = int(f.get("dm", f["d1"]))
            if "probcut" in self.data and "pc_cut" in f and 1 <= dm <= 12:
                self.add("probcut", d=dm, y=int(value < beta), port=int(f.get("pc_gate", "1") == "1"),
                         gap=e - beta, shallow=int(f["pc_value"]) - beta,
                         **dict(cut_row, anyway=int(null_cuts)), **later)
            if "table-probcut" in self.data and f.get("smallpc_g", "0").startswith("1"):
                self.add("table-probcut", d=d, y=int(value < beta), port=int(f["smallpc"] == "1"), gap=e - beta,
                         shallow=ttv - beta, **cut_row, **later)
            if "cutoff" in self.data and "ttc_g" in f and ttv is not None:
                high = ttv >= beta
                _, gap, margin = f["ttc_g"].split(",")
                bound = f["ttb"] in (("l", "e") if high else ("u", "e"))
                if bound and int(f["r50"]) < 96 and int(gap) >= int(margin):
                    sign = 1 if high else -1
                    self.add("cutoff", d=d, y=int(value < beta if high else value >= beta), port=int("ttcut" in f),
                             gap=sign * (e - beta), shallow=sign * (ttv - beta), verdict=int(high),
                             **dict(cut_row, short=max(beta - value if high else value - beta + 1, 0)), **later)
        self._moves(f, moves, s, node)

    def _moves(self, f: dict, moves: list, s: int, node: dict) -> None:
        if not {"quiet", "capture", "reduction", "reduction-all"} & self.data.keys():
            return
        later = dict(node, improving=int(f.get("imp1", f["imp0"])))
        followed = f.get("follow") == "1" and f["kind"] == "pv"
        deviation_taken = False
        for m in moves:
            if m["end"] != "searched":
                continue
            if "qn" in m and not deviation_taken and int(m["qn"]) >= 2:
                deviation_taken = True
                if self.position % 2 == 1:
                    self.deviations.append(int(m["qdev"]))
            alpha = int(m["a"])
            if abs(alpha) >= DECISIVE:
                continue
            capture = m["cs"] == "1"
            quiet = not capture and m["check"] == "0" and m["kind"] == "q"
            move = dict(later, gap=s + int(m["gain10"]) - alpha, rank=min(int(m["rank"]), 64), see=int(m["see"]),
                        check=int(m["check"]))
            if "score" in m and "qn" in m and int(m["qn"]) >= 2 and quiet:
                move.update(zdiff=int(m["score"]) - int(m["qmean"]), zdev=max(int(m["qdev"]), 1))
            would = m.get("would", "").split("+")
            first = m.get("red_v", m.get("zw_v"))
            if "pd" in m and first is not None and "count_g" in m:
                pd = min(max(int(m["pd"]), 0), 12)
                y = int(int(first) > alpha)
                dropped = {"work": int(m["nodes"]), "short": max(int(first) - alpha, 0)}
                if quiet and "quiet" in self.data and not followed:
                    port = any(rule in would for rule in ("count", "hist", "quietfut", "quietsee"))
                    self.add("quiet", d=pd, y=y, port=int(port), **dropped, **move)
                elif (capture or m["check"] == "1") and "capture" in self.data:
                    port = "capfut" in would or "capsee" in would
                    self.add("capture", d=pd, y=y, port=int(port), **dropped, **move)
            if "red_d" in m and "r" in m and 1 <= int(m["d"]) <= 12:
                reduced = dict(move, d=int(m["d"]), y=int(int(m["v"]) > alpha), r=int(m["r"]))
                if "reduction-all" in self.data:
                    self.add("reduction-all", **reduced)
                # The reduction acts on the moves no rule would have pruned.
                if "reduction" in self.data and "would" not in m:
                    self.add("reduction", **reduced)

    def _quiet_search(self, f: dict) -> None:
        if f["check"] != "0" or "s" not in f or not f.get("moves"):
            return
        s, cv = int(f["s"]), abs(int(f.get("cv", "0")))
        ttm = f.get("ttm", "-")
        for index, item in enumerate(f["moves"].split(";"), 1):
            p = item.split(",")
            capture = p[2] == "c" or (p[2] == "p" and (p[5] != "0" or p[0].endswith("q")))
            # The contracts of the count gate: no check, no recapture, a best
            # value that is no loss.
            if not capture or p[9] == "-" or len(p) < 14 or not p[10].startswith("1/"):
                continue
            alpha, value = int(p[1]), int(p[9])
            if max(abs(alpha), abs(value), abs(s)) >= DECISIVE:
                continue
            rules = p[8].split("+")
            self.add("quiescence", y=int(value > alpha), short=max(value - alpha, 0),
                     port=int(any(r in rules for r in ("count", "fut", "see_alpha"))),
                     gap=s + int(p[6]) - alpha, rank=min(index, 64), see=int(p[7]), cv=cv, ttm=int(ttm != "-"),
                     ttcap=int(ttm in ("c", "p")), stored=int(f.get("stored", "0")), pcap=int(f.get("pcap", "0")))


# --- the model ----------------------------------------------------------------


def log_loss(score, y):
    import numpy

    return float(numpy.mean(numpy.logaddexp(0, score) - y * score))


def fit_logistic(design, y, start=None):
    """The coefficients of P(y) = logistic(design @ c) by Newton's method."""
    import numpy

    c = numpy.zeros(design.shape[1]) if start is None else start.copy()
    if start is None:
        mean = min(max(float(y.mean()), 1e-6), 1 - 1e-6)
        c[0] = math.log(mean / (1 - mean))
    ridge = numpy.eye(design.shape[1]) * 1e-6
    loss = log_loss(design @ c, y)
    for _ in range(60):
        p = sigmoid(design @ c)
        gradient = design.T @ (y - p) - ridge @ c
        weight = numpy.maximum(p * (1 - p), 1e-9)
        hessian = (design * weight[:, None]).T @ design + ridge
        step = numpy.linalg.solve(hessian, gradient)
        scale = 1.0
        while scale > 1e-4:
            trial = c + scale * step
            better = log_loss(design @ trial, y)
            if better <= loss:
                break
            scale /= 2
        else:
            break
        done = loss - better < 1e-9
        c, loss = trial, better
        if done:
            break
    return c


def choose_knots(x, depth, y):
    """The pair of the fitting half's quantiles at which a clipped gap, beside the
    depth, loses least; None where the gap takes one value."""
    import numpy

    candidates = numpy.unique(numpy.percentile(x, KNOT_QUANTILES).round())
    best = None
    ones = numpy.ones(len(x))
    # A sample of the rows is enough to place two knots.
    step = max(1, len(x) // 200_000)
    for i, low in enumerate(candidates):
        for high in candidates[i + 1:]:
            design = numpy.stack([ones, numpy.clip(x, low, high) / 64, depth], axis=1)[::step]
            c = fit_logistic(design, y[::step])
            loss = log_loss(design @ c, y[::step])
            if best is None or loss < best[0]:
                best = (loss, int(low), int(high))
    return None if best is None else (best[1], best[2])


@dataclasses.dataclass
class Model:
    names: list
    #: Coefficients in whole 1/64, the constant first.
    weights: list
    gains: list
    knots: dict
    losses: tuple

    def score(self, inputs: dict):
        """The score in whole 1/64, as integer arithmetic would give it."""
        import numpy

        total = self.weights[0] + 0 * inputs["gap"]
        for name, weight in zip(self.names, self.weights[1:]):
            total = total + weight * inputs[name]
        return numpy.floor(total + 1e-9)

    def slope_of(self, name: str) -> int:
        return self.weights[1 + self.names.index(name)] if name in self.names else 0


def build_inputs(data: dict, menu, knots: dict, spread_min: int) -> dict:
    """Every input of the menu in its own unit."""
    import numpy

    out = {}
    for name in menu:
        column, unit = INPUTS[name]
        if name == "standing":
            dev = numpy.maximum(data["zdev"], spread_min)
            raw = numpy.where(data["zdev"] > 0, numpy.trunc(64 * data["zdiff"] / numpy.maximum(dev, 1)), 0)
        else:
            raw = data[column].astype(float)
        if name in knots:
            raw = numpy.clip(raw, *knots[name])
        out[name] = raw / unit
    return out


def select(inputs: dict, y, train, held) -> Model:
    """Adds inputs while the held-out log-loss falls by `GAIN` of itself."""
    import numpy

    ones = numpy.ones(len(y))
    chosen, gains = [], []

    def fitted(names, start=None):
        design = numpy.stack([ones] + [inputs[n] for n in names], axis=1)
        c = fit_logistic(design[train], y[train], start)
        return c, log_loss(design[held] @ c, y[held])

    coefficients, loss = fitted([])
    first = loss
    while True:
        best = None
        for name in inputs:
            if name in chosen or not inputs[name][train].any():
                continue
            c, trial = fitted(chosen + [name], numpy.append(coefficients, 0.0))
            if best is None or trial < best[0]:
                best = (trial, name, c)
        if best is None or loss - best[0] < GAIN * loss:
            break
        gains.append((loss - best[0]) / loss)
        loss, name, coefficients = best
        chosen.append(name)
    weights = [int(round(64 * float(v))) for v in coefficients]
    return Model(chosen, weights, gains, {}, (first, loss))


# --- levels and the criterion --------------------------------------------------


def share_of(weight, chosen) -> float:
    total = float(weight.sum())
    return float(weight[chosen].sum()) / total if total else 0.0


def quantile_level(values, share: float, weight=None) -> float:
    """The level at or below which the share of the values lies, each counted by
    its weight, as nearly as their ties allow."""
    import numpy

    if not len(values):
        return 0.0
    order = numpy.argsort(values, kind="stable")
    ordered = values[order]
    running = numpy.cumsum(numpy.ones(len(values)) if weight is None else weight[order].astype(float))
    if share <= 0 or running[-1] <= 0:
        return float(ordered[0]) - 1
    running = running / running[-1]
    level = ordered[min(int(numpy.searchsorted(running, share - 1e-12)), len(values) - 1)]
    first = int(numpy.searchsorted(ordered, level, side="left"))
    at = running[int(numpy.searchsorted(ordered, level, side="right")) - 1]
    below = running[first - 1] if first else 0.0
    if at - share <= share - below:
        return float(level)
    return float(ordered[first - 1]) if first else float(level) - 1


def seed_levels(score, depth, port, train, bands, whole: bool = True, weight=None) -> tuple[float, int]:
    """(LEVEL, LEVEL_D) at which the form's firings weigh as much as the port's in
    the low and in the deep band; weights of one make that as many firings."""
    import numpy

    weight = numpy.ones(len(score)) if weight is None else weight
    low = train & (depth >= bands[0][0]) & (depth <= bands[0][1])
    deep = train & (depth >= 6) & (depth <= 12)
    if not low.any() or not deep.any():
        level = quantile_level(score[train], share_of(weight[train], port[train]), weight[train])
        return math.floor(level) if whole else level, 0
    low_share, deep_share = share_of(weight[low], port[low]), share_of(weight[deep], port[deep])

    def at(slope: int):
        level = quantile_level(score[low] + slope * depth[low], low_share, weight[low])
        return level, share_of(weight[deep], score[deep] + slope * depth[deep] <= level)

    # The deep band's share falls as the slope rises.
    lo, hi = -4096, 4096
    while hi - lo > 1:
        mid = (lo + hi) // 2
        if at(mid)[1] > deep_share:
            lo = mid
        else:
            hi = mid
    slope = min((lo, hi), key=lambda s: abs(at(s)[1] - deep_share))
    level = at(slope)[0]
    return math.floor(level) if whole else level, slope


class Resampled:
    """Shares read by position, with bootstrap weights over positions."""

    def __init__(self, position, replicates: int, seed: int = 1) -> None:
        import numpy

        ids, self.where = numpy.unique(position, return_inverse=True)
        self.size = len(ids)
        generator = numpy.random.default_rng(seed)
        self.weights = numpy.stack([numpy.bincount(generator.integers(0, self.size, self.size), minlength=self.size)
                                    for _ in range(replicates)]).astype(float)

    def ratios(self, numerator, denominator):
        """(value, the resampled values) of sum(numerator) / sum(denominator)."""
        import numpy

        n = numpy.bincount(self.where, weights=numerator, minlength=self.size)
        d = numpy.bincount(self.where, weights=denominator, minlength=self.size)
        with numpy.errstate(invalid="ignore", divide="ignore"):
            return (n.sum() / d.sum() if d.sum() else float("nan")), (self.weights @ n) / (self.weights @ d)


def calibration(chance, y) -> list:
    import numpy

    order = numpy.argsort(chance, kind="stable")
    out = []
    for tenth in numpy.array_split(order, 10):
        if len(tenth):
            out.append(f"    {len(tenth):>10,}  predicted {chance[tenth].mean():8.4f}  observed {y[tenth].mean():8.4f}")
    return out


def answer(question: Question, columns, spread_min: int, replicates: int) -> list:
    import numpy

    data = columns.arrays()
    out = ["", "=" * 100, f"{question.name}: {question.asks}; in place of {question.replaces}"]
    y = data["y"].astype(float)
    train = data["pos"] % 2 == 1
    held = ~train
    if len(y) < 1000 or not train.any() or not held.any() or y[train].min() == y[train].max():
        out.append(f"  {len(y):,} samples: too few to fit")
        return out
    depth = data["d"].astype(float)
    knots = {}
    for name in ("gap", "shallow"):
        if name in question.menu:
            column = data[INPUTS[name][0]].astype(float)
            pair = choose_knots(column[train], depth[train], y[train])
            if pair is not None:
                knots[name] = pair
    inputs = build_inputs(data, question.menu, knots, spread_min)
    model = select(inputs, y, train, held)
    model.knots = knots
    score = model.score(inputs)
    out.append(f"  samples {len(y):,}: fitted on {int(train.sum()):,}, held out {int(held.sum()):,};"
               f" miss share {y[held].mean():.4f} held out")
    out.append("  knots (from the fitting half's quantiles): "
               + ", ".join(f"{name} clipped to [{low}, {high}]" for name, (low, high) in knots.items()))
    out.append(f"  held-out log-loss: constant {model.losses[0]:.5f}, model {model.losses[1]:.5f}")
    out.append("  input                 unit       gain   coefficient (1/64 of score per unit)")
    out.append(f"    {'constant':<20}{'':>7}{'':>9} {model.weights[0]:>8}")
    units = {"gap": "64", "shallow": "64", "correction": "16", "rank": "4", "standing": "1 dev", "exchange": "64"}
    for name, gain, weight in zip(model.names, model.gains, model.weights[1:]):
        out.append(f"    {name:<20}{units.get(name, '1'):>7}{100 * gain:8.2f}% {weight:>8}")
    chance = sigmoid(score / 64)
    out.append("  calibration on the held-out half, by tenth of predicted chance")
    out += calibration(chance[held], y[held])
    if question.name.startswith("reduction"):
        return out + reduction_read(data, score, train, held)
    # The clipped gap gives many samples one score, so a level may not reach the
    # port's share. Then the same is read with ties ordered by the gaps as they are.
    port, firing = data["port"] == 1, numpy.ones(len(y))
    low_end = question.bands[0] if question.bands else (0, 0)
    short_of_share = False
    for first, last in (low_end, (6, 12)):
        band = train & (depth >= first) & (depth <= last)
        if band.any():
            level, slope = rule_seed(question, score, depth, port, train, firing)
            wanted, got = port[band].mean(), (score <= level - slope * depth)[band].mean()
            short_of_share |= abs(got - wanted) > max(0.02, 0.25 * wanted)
    for label, weight in seeds(question, data, y):
        out.append(f"  seed by {label}")
        out += rule_read(question, data, score, train, held, replicates, weight)
    if short_of_share:
        raw = model.slope_of("gap") * data["gap"] / 64.0 + model.slope_of("shallow") * data["shallow"] / 64.0
        tied = score + 0.49 * numpy.tanh(raw / 4096)
        for label, weight in seeds(question, data, y):
            out.append(f"  seed by {label}, ties of the score ordered by the unclipped gaps (not the form above)")
            out += rule_read(question, data, tied, train, held, replicates, weight, ties=True)
    return out


def seeds(question: Question, data: dict, y) -> list:
    """(name, weight of each sample) for each way the levels are set."""
    import numpy

    out = [("firing share", numpy.ones(len(y)))]
    if question.work == "cut":
        out.insert(0, ("work saved", data["work"] * (1 - y)))
    elif question.work == "drop":
        out.insert(0, ("work saved", data["work"].astype(float)))
    return out


def rule_seed(question: Question, score, depth, port, train, weight, ties: bool = False) -> tuple[float, int]:
    if question.bands is None:
        level = quantile_level(score[train], share_of(weight[train], port[train]), weight[train])
        return level if ties else math.floor(level), 0
    return seed_levels(score, depth, port, train, question.bands, not ties, weight)


def sizes(short) -> str:
    """The misses' shortfall: median, share within 10 units, share over 50."""
    import numpy

    if not len(short):
        return "no miss with a size"
    return (f"median {numpy.median(short):.0f}, within 10 {100 * (short <= 10).mean():.0f}%,"
            f" over 50 {100 * (short > 50).mean():.0f}% (n {len(short):,})")


def rule_read(question: Question, data: dict, score, train, held, replicates: int, weight, ties: bool = False) -> list:
    import numpy

    out = []
    y, port, depth = data["y"].astype(float), data["port"] == 1, data["d"]
    level, slope = rule_seed(question, score, depth, port, train, weight, ties)
    form = score <= level - slope * depth
    out.append(f"    LEVEL {level:.0f}, LEVEL_D {slope}: fires where score <= LEVEL - LEVEL_D * d")
    if question.bands is None:
        bands = (("all", numpy.ones(len(y), dtype=bool)),)
    else:
        for low, high in (question.bands[0], (6, 12)):
            mask = train & (depth >= low) & (depth <= high)
            if mask.any():
                out.append(f"      fitting half, depth {low} to {high}: fires port {100 * port[mask].mean():.2f}%,"
                           f" form {100 * form[mask].mean():.2f}%; weighed as seeded port"
                           f" {100 * share_of(weight[mask], port[mask]):.2f}%, form"
                           f" {100 * share_of(weight[mask], form[mask]):.2f}%")
        bands = tuple((f"{low} to {high}", (depth >= low) & (depth <= high)) for low, high in question.bands)
        bands += (("all", numpy.ones(len(y), dtype=bool)),)
    # The work of a firing, and beside it the part the record can tell apart.
    if question.work == "cut":
        work = data["work"] * (1 - y)
        other, other_name = work * (data["anyway"] == 0), "not cut anyway"
    elif question.work == "drop":
        work = data["work"].astype(float)
        other, other_name = work * (1 - y), "of right drops"
    else:
        work = other = None
    head = (f"    {'band':<8} {'samples':>10} | {'port fires':>10} {'miss%':>7} {'se':>5} |"
            f" {'form fires':>10} {'miss%':>7} {'se':>5} | {'form-port':>9} {'se':>5} | {'agree%':>6}  judged")
    out.append("    held-out half: miss share of the firings, of the port's rules and of the form")
    out.append(head)
    worked, sized = [], []
    for label, mask in bands:
        m = mask[held]
        if not m.any():
            continue
        yh, ph, fh = y[held][m], port[held][m], form[held][m]
        sub = Resampled(data["pos"][held][m], replicates)
        p_value, p_boot = sub.ratios(yh * ph, ph.astype(float))
        f_value, f_boot = sub.ratios(yh * fh, fh.astype(float))
        judged = "yes" if ph.sum() >= JUDGED and fh.sum() >= JUDGED else f"no (under {JUDGED})"
        out.append(f"    {label:<8} {int(m.sum()):>10,} | {int(ph.sum()):>10,} {100 * p_value:7.3f}"
                   f" {100 * numpy.nanstd(p_boot):5.3f} | {int(fh.sum()):>10,} {100 * f_value:7.3f}"
                   f" {100 * numpy.nanstd(f_boot):5.3f} | {100 * (f_value - p_value):+9.3f}"
                   f" {100 * numpy.nanstd(f_boot - p_boot):5.3f} | {100 * (ph == fh).mean():6.2f}  {judged}")
        short = data["short"][held][m]
        sized.append(f"    {label:<8} port {sizes(short[ph & (yh == 1) & (short > 0)])};"
                     f" form {sizes(short[fh & (yh == 1) & (short > 0)])}")
        if work is not None:
            wh, oh = work[held][m], other[held][m]
            ratio, ratio_boot = sub.ratios(wh * fh, wh * ph)
            other_ratio, _ = sub.ratios(oh * fh, oh * ph)
            worked.append(f"    {label:<8} {(wh * ph).sum() / 1e3:>12,.0f} {(wh * fh).sum() / 1e3:>12,.0f}"
                          f" {ratio:7.3f} {numpy.nanstd(ratio_boot):6.3f} | {(oh * ph).sum() / 1e3:>12,.0f}"
                          f" {(oh * fh).sum() / 1e3:>12,.0f} {other_ratio:7.3f}")
    if worked:
        out.append(f"    work saved, thousands of nodes; then the part {other_name}")
        out.append(f"    {'band':<8} {'port':>12} {'form':>12} {'f/p':>7} {'se':>6} | {'port':>12} {'form':>12}"
                   f" {'f/p':>7}")
        out += worked
    out.append("    size of the misses, units by which the value fell short (a pawn is 208)")
    out += sized
    if question.name == "null" and not ties:
        cut, wrong, nodes = data["cut"] == 1, data["verdict"] == 1, data["nodes"].astype(float)
        for label, fired in (("port's gate", port), ("form's gate", form)):
            chosen = fired & held
            cuts = int((cut & chosen).sum())
            out.append(f"  {label}: {int(chosen.sum()):,} searches, {cuts:,} cut ({100 * cuts / max(chosen.sum(), 1):.2f}%),"
                       f" {100 * (wrong & chosen).sum() / max(cuts, 1):.3f}% of the cuts below beta;"
                       f" {int(nodes[chosen].sum()):,} nodes in the null searches")
    return out


def reduction_read(data: dict, score, train, held) -> list:
    """How the port's r lies against the model's score: the least-squares line of
    the fitting half, its slope, and the share of r's variance it explains."""
    import numpy

    r, units = data["r"].astype(float), score / 64
    out = [
        "  least squares of the port's r (1/1024 ply) on the score, a line fitted for each set of moves;",
        "  a reduction by surprise needs r to fall as the score, the chance of raising alpha, rises",
        f"    {'moves':<8} {'held out':>10} {'mean r':>7} {'slope':>8} {'falls?':>7} {'R2 fitted':>10}"
        f" {'R2 held out':>12} {'correlation':>12}",
    ]
    for label, mask in (("all", numpy.ones(len(r), dtype=bool)), ("class H", data["classh"] == 1),
                        ("class L", data["classh"] == 0)):
        fit, read = train & mask, held & mask
        if fit.sum() < 1000 or not read.any():
            continue
        design = numpy.stack([numpy.ones(int(fit.sum())), units[fit]], axis=1)
        (base, slope), *_ = numpy.linalg.lstsq(design, r[fit], rcond=None)

        def explained(rows):
            left = r[rows] - base - slope * units[rows]
            return 1 - float((left ** 2).sum()) / float(((r[rows] - r[rows].mean()) ** 2).sum())

        out.append(f"    {label:<8} {int(read.sum()):>10,} {r[read].mean():7.0f} {slope:8.1f}"
                   f" {'yes' if slope < 0 else 'no':>7} {explained(fit):10.5f} {explained(read):12.5f}"
                   f" {numpy.corrcoef(units[read], r[read])[0, 1]:12.4f}")
    return out


def report(samples: Samples, replicates: int) -> str:
    import numpy

    spread_min = int(numpy.percentile(samples.deviations, 5)) if samples.deviations else 1
    out = [f"SPREAD_MIN {spread_min}: the 5th percentile of the quiets' deviation over fitting-half nodes",
           f"priced nodes in check left out: {samples.left_out['check']:,}; nodes where the null gate's contracts"
           f" held and no search ran: {samples.left_out['null search not run']:,}"]
    for name in samples.names:
        out += answer(QUESTIONS[name], samples.data[name], max(spread_min, 1), replicates)
    return "\n".join(out) + "\n"


def main(arguments: list) -> int:
    from search_tables import read_record, report as check_report

    parser = argparse.ArgumentParser(prog="search_tables.py risk", description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("record")
    parser.add_argument("questions", nargs="*", metavar="QUESTION", help="one of " + ", ".join(QUESTIONS))
    parser.add_argument("--out", type=pathlib.Path)
    parser.add_argument("--bootstrap", type=int, default=200)
    args = parser.parse_args(arguments)
    unknown = [name for name in args.questions if name not in QUESTIONS]
    if unknown:
        parser.error("unknown question: " + ", ".join(unknown))
    # A band without firings has no share; its row prints nan.
    warnings.filterwarnings("ignore", category=RuntimeWarning)
    samples = Samples(args.questions or QUESTIONS)
    try:
        with open(args.record, encoding="ascii", errors="replace") as record:
            summary = read_record(record, samples)
    except OSError as error:
        print(f"cannot read {args.record}: {error}", file=sys.stderr)
        return 2
    if summary.error_count:
        print(check_report(summary))
        return 1
    text = f"risk models of {pathlib.Path(args.record).name}\n" + report(samples, args.bootstrap)
    if args.out:
        args.out.write_text(text, encoding="ascii", newline="\n")
    print(text, end="")
    return 0
