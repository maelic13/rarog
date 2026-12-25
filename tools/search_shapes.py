"""The shapes of a priced search record: what the port's rules cost, the curves, the fits.

    python tools/search_tables.py shapes RECORD OUT.txt [--reference UNPRICED]

Reads a priced, tagged record and writes seven tables; `--only` picks some. Positions
of odd tag are the fitting half, of even tag the held-out half. One process, one
thread; needs numpy.
"""

from __future__ import annotations

import os

for _name in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "NUMEXPR_NUM_THREADS"):
    os.environ[_name] = "1"

import argparse
import array
import collections
import pathlib
import warnings

import numpy as np

import search_tables
from search_tables import DECISIVE, Bins, Four, sigmoid

NONE = -1_000_000_000
# The port's constants at their defaults (src/search/params.rs).
RAZOR_MARGIN = 346
NMP_MIN_BETA = -2028
PROBCUT_MIN_DEPTH = 3
SMALL_PROBCUT_DEPTH = 4
CAP_FUT_MAX_DEPTH = 8
QUIET_FUT_MAX_DEPTH = 12
TT_MAX_RULE50 = 96
QS_MOVE_COUNT = 2

KIND = {"L": 0, "H": 1, "pv": 2, "root": 2}
EXIT = {name: i for i, name in enumerate(search_tables.EXITS)}
BOUND = {"n": 0, "u": 1, "l": 2, "e": 3}
MOVE_KIND = {"q": 0, "c": 1, "p": 2, "-": 3}
MOVE_RULES = ("count", "capfut", "capsee", "hist", "quietfut", "quietsee")
Q_RULES = ("count", "fut", "see_alpha", "see")
NODE_COLUMNS = ("pos", "d0", "d1", "dm", "kind", "check", "s", "e", "beta", "alpha", "value", "exit", "stored", "ttm",
                "ttv", "ttb", "ttd", "r50", "officer", "mate", "follow", "razor", "rfp", "nmp", "pc", "smallpc",
                "nmp_cut", "pc_cut", "ttcut", "tried", "mc")
MOVE_COLUMNS = ("node", "kind", "check", "cs", "gain", "d", "a", "pd", "would", "first", "v", "depth")
Q_COLUMNS = ("pos", "nodecheck", "index", "alpha", "kind", "check", "recap", "gain10", "see", "prune", "value")


# --- reading -----------------------------------------------------------------


def parse(path: str) -> dict:
    nodes = {name: array.array("i") for name in NODE_COLUMNS}
    moves = {name: array.array("i") for name in MOVE_COLUMNS}
    qs = {name: array.array("i") for name in Q_COLUMNS}
    position, pending, count = 0, {}, 0
    positions, attempted = 0, set()
    said = {"n": -1, "0": 0, "1": 1}

    def add(columns, values):
        for column, value in zip(columns.values(), values, strict=True):
            column.append(value)

    with open(path, encoding="ascii") as record:
        for line in record:
            tag = line[0]
            if tag not in "GMNQS":
                continue
            f = dict(word.split("=", 1) for word in line.split()[1:])
            if tag == "G":
                position, pending = int(f["tag"]), {}
                positions = max(positions, position)
                attempted.clear()
            elif tag == "S":
                attempted.add(f["up"])
            elif tag == "M":
                pending.setdefault(f["up"], []).append(f)
            elif tag == "Q":
                if "priced" not in f:
                    continue
                for index, item in enumerate((f.get("moves") or "").split(";"), 1):
                    if not item:
                        continue
                    p = item.split(",")
                    prune = 0
                    if p[8] != "-":
                        for rule in p[8].split("+"):
                            if rule in Q_RULES:
                                prune |= 1 << Q_RULES.index(rule)
                    add(qs, (position, int(f["check"]), index, int(p[1]), MOVE_KIND[p[2]], int(p[3]), int(p[4]),
                             int(p[6]), int(p[7]), prune, NONE if p[9] == "-" else int(p[9])))
            else:
                mine = pending.pop(f["id"], [])
                if "priced" not in f:
                    continue
                check = int(f["check"])
                ttcut = {"h": 1, "l": 2}.get(f.get("ttcut"), 0)
                add(nodes, (position, int(f["d0"]), int(f.get("d1", -1)), int(f.get("dm", -1)), KIND[f["kind"]],
                            check, int(f.get("s", NONE)), int(f.get("e", NONE)),
                            int(f.get("beta_adj", f["beta"])), int(f.get("alpha_adj", f["alpha"])),
                            int(f["value"]), EXIT[f["exit"]], int(f.get("stored", 0)),
                            MOVE_KIND[f.get("ttm", "-")], int(f.get("ttv", NONE)), BOUND[f.get("ttb", "n")],
                            int(f.get("ttd", -99)), int(f["r50"]), int(f.get("officer", 0)), int(f.get("mate", 0)),
                            int(f.get("follow", 0)), said[f["razor"]], said[f["rfp"]], said[f["nmp"]], said[f["pc"]],
                            said[f["smallpc"]],
                            # What the port did: a search run outside its gate is not a cut.
                            -1 if f.get("nmp_gate") == "0" else int(f.get("nmp_cut", -1)),
                            int("pc_cut" in f and f.get("pc_gate") != "0"), ttcut,
                            int(f["id"] in attempted), int("mc_cut" in f or f["exit"] == "multicut")))
                for m in mine:
                    if m["end"] != "searched":
                        continue
                    would = 0
                    for rule in m.get("would", "").split("+"):
                        if rule:
                            would |= 1 << MOVE_RULES.index(rule)
                    first = m.get("red_v", m.get("zw_v"))
                    depth = m.get("red_d", m.get("zw_d"))
                    add(moves, (count, MOVE_KIND[m["kind"]], int(m["check"]), int(m["cs"]), int(m["gain10"]),
                                int(m["d"]), int(m["a"]), int(m.get("pd", NONE)), would,
                                NONE if first is None else int(first), int(m["v"]),
                                NONE if depth is None else int(depth)))
                count += 1

    out = {"positions": positions}
    for prefix, columns in (("n_", nodes), ("m_", moves), ("q_", qs)):
        for name, column in columns.items():
            out[prefix + name] = np.frombuffer(column, dtype=np.int32).copy()
    return out


class Data:
    def __init__(self, arrays: dict) -> None:
        self.positions = arrays["positions"]
        self.n = {name: arrays["n_" + name].astype(np.int64) for name in NODE_COLUMNS}
        self.m = {name: arrays["m_" + name].astype(np.int64) for name in MOVE_COLUMNS}
        self.q = {name: arrays["q_" + name].astype(np.int64) for name in Q_COLUMNS}


# --- position-clustered errors -----------------------------------------------


class Half:
    """One half of the positions and its bootstrap weights."""

    def __init__(self, odd: bool, positions: int, replicates: int, seed: int) -> None:
        self.odd = odd
        self.size = max((positions + int(odd)) // 2, 1)
        generator = np.random.default_rng(seed)
        self.weights = np.stack([np.bincount(generator.integers(0, self.size, self.size), minlength=self.size)
                                 for _ in range(replicates)]).astype(float)

    def has(self, pos):
        return (pos % 2 == 1) == self.odd

    def dense(self, pos):
        return (pos - 1) // 2


def shares(half: Half, pos, group, groups: int, hit):
    """For each group: samples, hits, and the bootstrap standard error of hits/samples."""
    key = half.dense(pos) * groups + group
    n = np.bincount(key, minlength=half.size * groups).reshape(half.size, groups).astype(float)
    k = np.bincount(key, weights=hit.astype(float), minlength=half.size * groups).reshape(half.size, groups)
    rn, rk = half.weights @ n, half.weights @ k
    with np.errstate(invalid="ignore", divide="ignore"):
        spread = np.nanstd(np.where(rn > 0, rk / np.where(rn > 0, rn, 1), np.nan), axis=0) \
            if len(pos) else np.zeros(groups)
    return n.sum(0).astype(int), k.sum(0).astype(int), spread


def rate(k, n) -> str:
    return f"{100 * k / n:6.2f}" if n else "     -"


# --- table 1: what the port's rules cost -------------------------------------


def node_rules(d: Data):
    """(name, depth column, contracts, fired alone, miss) for the rules before the move loop."""
    n = d.n
    check, e, beta, value, alpha = n["check"] == 1, n["e"], n["beta"], n["value"], n["alpha"]
    d1, dm = n["d1"], n["dm"]
    seen = n["exit"] != EXIT["stop"]
    ttv, ttd = n["ttv"], n["ttd"]
    high = ttv >= beta
    bound_ok = np.where(high, n["ttb"] >= 2, (n["ttb"] == 1) | (n["ttb"] == 3))
    cut_gates = seen & (n["kind"] != 2) & (ttv != NONE) & (ttd > d1 - (ttv <= beta)) & bound_ok \
        & (n["r50"] < TT_MAX_RULE50) & (d1 >= 0)
    quiet_tt = np.isin(n["ttm"], (MOVE_KIND["c"], MOVE_KIND["p"], MOVE_KIND["-"]))
    rfp_gates = seen & ~check & (n["stored"] == 0) & (d1 < np.where(n["mate"] == 1, 6, 19)) & (e >= beta) \
        & quiet_tt & (beta > -DECISIVE) & (e < DECISIVE) & (n["rfp"] >= 0)
    rows = [
        ("cutoff, fail high", d1, cut_gates & high, n["ttcut"] == 1, value < beta),
        ("cutoff, fail low", d1, cut_gates & ~high, n["ttcut"] == 2, value >= beta),
        ("razoring", d1, seen & (n["razor"] >= 0) & (n["kind"] == 0) & (n["mate"] == 0), n["razor"] == 1,
         value > alpha),
        ("reverse futility", d1, rfp_gates, n["rfp"] == 1, value < beta),
        ("null move cut", d1, seen & (n["nmp"] >= 0) & (n["kind"] == 1) & (n["officer"] == 1) & (beta >= NMP_MIN_BETA),
         n["nmp_cut"] == 1, value < beta),
        ("ProbCut", dm, seen & (n["pc"] >= 0) & (dm >= PROBCUT_MIN_DEPTH) & (np.abs(beta) < DECISIVE),
         n["pc_cut"] == 1, value < beta),
        ("table ProbCut", dm, seen & (n["smallpc"] >= 0) & (n["ttb"] >= 2) & (ttv != NONE) & (np.abs(ttv) < DECISIVE)
         & (np.abs(beta) < DECISIVE) & (ttd >= dm - SMALL_PROBCUT_DEPTH) & (n["mate"] == 0), n["smallpc"] == 1,
         value < beta),
        # A record that acted on the multi-cut has the node's value at or above
        # beta by construction.
        ("multi-cut", d1, seen & (n["tried"] == 1), n["mc"] == 1, (value < beta) & (n["exit"] != EXIT["multicut"])),
    ]
    return rows


def multicut_shares(d: Data, halves, out) -> None:
    """The share of the deeper priced nodes that the singular search would cut."""
    n = d.n
    base = (n["check"] == 0) & (n["d1"] >= 6) & (n["d1"] <= 12) \
        & np.isin(n["exit"], (EXIT["loop"], EXIT["multicut"]))
    groups = [("class H, all", (n["kind"] == 1)), ("H, ttcut=h", (n["kind"] == 1) & (n["ttcut"] == 1)),
              ("H, smallpc=1", (n["kind"] == 1) & (n["smallpc"] == 1)),
              ("H, nmp_cut=1", (n["kind"] == 1) & (n["nmp_cut"] == 1)),
              ("H, rfp=1", (n["kind"] == 1) & (n["rfp"] == 1)), ("H, pc_cut", (n["kind"] == 1) & (n["pc_cut"] == 1)),
              ("class L, all", (n["kind"] == 0))]
    out.append("\n--- multi-cut: priced nodes not in check, d1 6..12, percent the singular search cuts")
    out.append(f"  {'nodes':<16} {'half':<24} {'n':>9} {'multi-cut%':>10} {'se':>5}")
    for label, group in groups:
        for half_name, half in halves:
            chosen = base & group & half.has(n["pos"])
            count, hits, error = shares(half, n["pos"][chosen], np.zeros(chosen.sum(), dtype=int), 1,
                                        n["mc"][chosen] == 1)
            out.append(f"  {label:<16} {half_name:<24} {count[0]:>9,} {rate(hits[0], count[0]):>10}"
                       f" {100 * error[0]:5.2f}")


def move_rules(d: Data):
    """(name, contracts, fired alone, fired in turn) for the six rules of the move loop."""
    m, n = d.m, d.n
    node = m["node"]
    block = m["pd"] != NONE
    cs, check, would = m["cs"] == 1, m["check"] == 1, m["would"]
    node_check, officer = n["check"][node] == 1, n["officer"][node] == 1
    line = (n["follow"][node] == 1) & (n["kind"][node] == 2)
    quiet = block & ~cs & ~check & ~line
    contracts = {
        "count": ~cs & ~node_check & officer & (block | (would & 1 == 1)),
        "capfut": block & cs & ~check & (m["pd"] < CAP_FUT_MAX_DEPTH),
        "capsee": block & (cs | check),
        "hist": quiet,
        "quietfut": quiet & ~node_check & (m["pd"] < QUIET_FUT_MAX_DEPTH),
        "quietsee": quiet,
    }
    rows = []
    for index, name in enumerate(MOVE_RULES):
        alone = contracts[name] & (would & (1 << index) != 0)
        in_turn = alone & (would & ((1 << index) - 1) == 0)
        rows.append((name, contracts[name], alone, in_turn))
    every = block | (would != 0)
    rows.append(("any of the six", every, every & (would != 0), every & (would != 0)))
    return rows


def depth_group(depth):
    """0 for depths 1..12 in place, 13 for deeper; 0 for depth 0 or less."""
    return np.clip(depth, 0, 13)


def table_one(d: Data, halves, out) -> None:
    n, m, q = d.n, d.m, d.q
    out.append("=" * 100)
    out.append("1. WHAT THE PORT'S RULES COST TODAY")
    out.append("""
contracts  priced nodes or moves at which every gate of the rule but its margin held
fired      the rule's condition held, whatever earlier rules said ("alone")
in turn    fired where no earlier rule would have acted: what the port does today. Node order:
           cutoff, razoring, reverse futility, null cut, ProbCut, table ProbCut, multi-cut. Move order:
           count, capture futility, capture exchange, history, quiet futility, quiet exchange.
miss       the card's: a static or ProbCut or null cut with value < beta; razoring with value >
           alpha; a fail-high cutoff with value < beta, a fail-low one with value >= beta; a move
           whose first, null-window search beat alpha. "v>a": the same moves by their full value.
coverage   fired in turn over contracts.  se: bootstrap over positions, one standard error.
Depth is after hindsight for the first five node rules, after the internal reduction for ProbCut
and the table's ProbCut; 13+ are in the overall row only.""")
    rows = node_rules(d)
    earlier = np.zeros(len(n["pos"]), dtype=bool)
    built = []
    for name, depth, contracts, fired, miss in rows:
        alone = contracts & fired
        in_turn = alone & ~earlier
        earlier |= in_turn
        built.append((name, depth, contracts, alone, in_turn, miss))
    any_turn = np.zeros(len(n["pos"]), dtype=bool)
    any_miss = np.zeros(len(n["pos"]), dtype=bool)
    for name, depth, contracts, alone, in_turn, miss in built:
        if name != "multi-cut":
            any_turn |= in_turn
            any_miss |= in_turn & miss

    for half_name, half in halves:
        out.append(f"\n--- {half_name}: node rules, overall")
        out.append(f"  {'rule':<20} {'contracts':>10} | {'alone':>9} {'miss':>8} {'miss%':>7} {'se':>5} |"
                   f" {'in turn':>9} {'miss':>8} {'miss%':>7} {'se':>5} {'coverage%':>9} {'se':>5}")

        def overall(name, contracts, alone, in_turn, miss):
            part = half.has(n["pos"])
            line = f"  {name:<20} {int((contracts & part).sum()):>10,} |"
            for fired in (alone, in_turn):
                chosen = fired & part
                count, hits, error = shares(half, n["pos"][chosen], np.zeros(chosen.sum(), dtype=int), 1,
                                            miss[chosen])
                line += f" {count[0]:>9,} {hits[0]:>8,} {rate(hits[0], count[0]):>7} {100 * error[0]:5.2f} |"
            chosen = contracts & part
            count, hits, error = shares(half, n["pos"][chosen], np.zeros(chosen.sum(), dtype=int), 1,
                                        in_turn[chosen])
            line = line[:-1] + f"{rate(hits[0], count[0]):>9} {100 * error[0]:5.2f}"
            out.append(line)

        for name, depth, contracts, alone, in_turn, miss in built:
            overall(name, contracts, alone, in_turn, miss)
        contracts_any = np.zeros(len(n["pos"]), dtype=bool)
        for row in built:
            if row[0] != "multi-cut":
                contracts_any |= row[2]
        overall("any node rule", contracts_any, any_turn, any_turn, any_miss)

        out.append(f"\n--- {half_name}: node rules by depth (in turn; the alone rate last)")
        out.append(f"  {'rule':<20} {'d':>3} {'contracts':>10} {'fired':>9} {'miss':>8} {'miss%':>7} {'se':>5}"
                   f" {'coverage%':>9} | {'alone':>9} {'miss%':>7}")
        for name, depth, contracts, alone, in_turn, miss in built:
            part = half.has(n["pos"])
            group = depth_group(depth)
            c_count = np.bincount(group[contracts & part], minlength=14)
            chosen = in_turn & part
            count, hits, error = shares(half, n["pos"][chosen], group[chosen], 14, miss[chosen])
            a_count = np.bincount(group[alone & part], minlength=14)
            a_hits = np.bincount(group[alone & part & miss], minlength=14)
            for level in range(1, 13):
                if not c_count[level]:
                    continue
                out.append(f"  {name:<20} {level:>3} {c_count[level]:>10,} {count[level]:>9,} {hits[level]:>8,}"
                           f" {rate(hits[level], count[level]):>7} {100 * error[level]:5.2f}"
                           f" {rate(count[level], c_count[level]):>9} | {a_count[level]:>9,}"
                           f" {rate(a_hits[level], a_count[level]):>7}")

    multicut_shares(d, halves, out)

    # The move rules.
    node_pos = n["pos"][m["node"]]
    miss = m["first"] > m["a"]
    full_miss = m["v"] > m["a"]
    usable = (m["first"] != NONE)
    rows = move_rules(d)
    for half_name, half in halves:
        part = half.has(node_pos) & usable
        out.append(f"\n--- {half_name}: move rules, overall")
        out.append(f"  {'rule':<16} {'contracts':>11} | {'alone':>10} {'miss':>8} {'miss%':>7} {'se':>5} |"
                   f" {'in turn':>10} {'miss':>8} {'miss%':>7} {'se':>5} {'v>a %':>7} {'coverage%':>9} {'se':>5}")
        for name, contracts, alone, in_turn in rows:
            line = f"  {name:<16} {int((contracts & part).sum()):>11,} |"
            for fired in (alone, in_turn):
                chosen = fired & part
                count, hits, error = shares(half, node_pos[chosen], np.zeros(chosen.sum(), dtype=int), 1,
                                            miss[chosen])
                line += f" {count[0]:>10,} {hits[0]:>8,} {rate(hits[0], count[0]):>7} {100 * error[0]:5.2f} |"
            chosen = in_turn & part
            full = rate(int(full_miss[chosen].sum()), int(chosen.sum()))
            chosen = contracts & part
            count, hits, error = shares(half, node_pos[chosen], np.zeros(chosen.sum(), dtype=int), 1,
                                        in_turn[chosen])
            line = line[:-1] + f"{full:>7} {rate(hits[0], count[0]):>9} {100 * error[0]:5.2f}"
            out.append(line)
        for title, depth, first_level in (("the node's depth", m["d"], 1), ("the pruning depth", m["pd"], 0)):
            out.append(f"\n--- {half_name}: move rules by {title} (in turn)")
            out.append(f"  {'rule':<16} {'depth':>5} {'contracts':>11} {'fired':>10} {'miss':>8} {'miss%':>7}"
                       f" {'se':>5} {'v>a %':>7} {'coverage%':>9}")
            for name, contracts, alone, in_turn in rows:
                # A move dropped by the count limit alone has no pruning depth.
                known = part & (depth != NONE)
                group = depth_group(depth)
                c_count = np.bincount(group[contracts & known], minlength=14)
                chosen = in_turn & known
                count, hits, error = shares(half, node_pos[chosen], group[chosen], 14, miss[chosen])
                full = np.bincount(group[chosen & full_miss], minlength=14)
                for level in range(first_level, 14):
                    if not c_count[level]:
                        continue
                    label = "13+" if level == 13 else str(level)
                    out.append(f"  {name:<16} {label:>5} {c_count[level]:>11,} {count[level]:>10,} {hits[level]:>8,}"
                               f" {rate(hits[level], count[level]):>7} {100 * error[level]:5.2f}"
                               f" {rate(full[level], count[level]):>7} {rate(count[level], c_count[level]):>9}")

    # Quiescence.
    capture = np.isin(q["kind"], (MOVE_KIND["c"], MOVE_KIND["p"])) & (q["value"] != NONE)
    quietish = (q["nodecheck"] == 0) & (q["check"] == 0) & (q["recap"] == 0)
    qs_contracts = {
        "count": capture & quietish,
        "fut": capture & quietish,
        "see_alpha": capture & quietish,
        # In check the test runs once a reply that does not lose is in hand.
        "see": capture & ((q["nodecheck"] == 0) | (q["index"] > 1)),
    }
    miss = q["value"] > q["alpha"]
    out.append("\n--- quiescence's cuts (captures only; quiet moves are cut as the port does)")
    out.append("  in check, the exchange test's contracts are read as: any capture after the first move handed out")
    for half_name, half in halves:
        part = half.has(q["pos"])
        out.append(f"  {half_name}")
        out.append(f"    {'rule':<12} {'contracts':>10} | {'alone':>9} {'miss':>8} {'miss%':>7} {'se':>5} |"
                   f" {'in turn':>9} {'miss':>8} {'miss%':>7} {'se':>5} {'coverage%':>9}")
        any_contracts = np.zeros(len(q["pos"]), dtype=bool)
        entries = []
        for index, name in enumerate(Q_RULES):
            contracts = qs_contracts[name]
            alone = contracts & (q["prune"] & (1 << index) != 0)
            entries.append((name, contracts, alone, alone & (q["prune"] & ((1 << index) - 1) == 0)))
            any_contracts |= contracts
        cut = capture & (q["prune"] != 0)
        entries.append(("any", any_contracts, cut, cut))
        for name, contracts, alone, in_turn in entries:
            line = f"    {name:<12} {int((contracts & part).sum()):>10,} |"
            for fired in (alone, in_turn):
                chosen = fired & part
                count, hits, error = shares(half, q["pos"][chosen], np.zeros(chosen.sum(), dtype=int), 1,
                                            miss[chosen])
                line += f" {count[0]:>9,} {hits[0]:>8,} {rate(hits[0], count[0]):>7} {100 * error[0]:5.2f} |"
            line = line[:-1] + f"{rate(int((in_turn & part).sum()), int((contracts & part).sum())):>9}"
            out.append(line)


# --- table 2: the curve ------------------------------------------------------

GAP_EDGES = (-1200, -800, -500, -300, -200, -120, -60, 0, 60, 120, 200, 300, 500, 800, 1200)
MOVE_EDGES = (-800, -500, -300, -200, -120, -60, 0, 60, 120, 200, 300, 500)


def bin_names(edges):
    return [f"<{edges[0]}"] + [f"{a}..{b}" for a, b in zip(edges, edges[1:])] + [f">={edges[-1]}"]


def binned(half, pos, x, y, edges, out, title_rows) -> None:
    """Shares of y by bin of x, one block of rows: `title_rows` is (label, mask)."""
    names = bin_names(edges)
    out.append(f"  {'row':<8} " + "".join(f"{name:>12}" for name in names))
    which = np.searchsorted(np.array(edges), x, side="right")
    for label, mask in title_rows:
        chosen = mask & half.has(pos)
        if not chosen.any():
            continue
        count, hits, error = shares(half, pos[chosen], which[chosen], len(names), y[chosen])
        out.append(f"  {label:<8} " + "".join(f"{100 * hits[i] / count[i]:11.1f} " if count[i] else f"{'-':>12}"
                                              for i in range(len(names))))
        out.append(f"  {'  se':<8} " + "".join(f"{100 * error[i]:11.1f} " if count[i] else f"{'-':>12}"
                                              for i in range(len(names))))
        out.append(f"  {'  n':<8} " + "".join(f"{count[i]:11,} " if count[i] else f"{0:>12}"
                                             for i in range(len(names))))


def err_population(d: Data):
    n = d.n
    chosen = np.isin(n["kind"], (0, 1)) & (n["check"] == 0) & np.isin(n["exit"], (EXIT["loop"], EXIT["multicut"])) \
        & (n["d1"] >= 1) & (n["d1"] <= 12) & (np.abs(n["e"]) < DECISIVE) & (np.abs(n["beta"]) < DECISIVE) \
        & (np.abs(n["value"]) < DECISIVE)
    return {"pos": n["pos"][chosen], "high": n["kind"][chosen], "d": n["d1"][chosen],
            "x": (n["e"] - n["beta"])[chosen], "y": (n["value"] >= n["beta"])[chosen].astype(np.int64)}


def table_two(d: Data, halves, out) -> None:
    err = err_population(d)
    out.append("\n" + "=" * 100)
    out.append("2. THE CURVE: percent of nodes that failed high by g = e - beta (ERR's population)")
    for half_name, half in halves:
        for high, name in ((0, "L"), (1, "H")):
            out.append(f"\n--- {half_name}, class {name}")
            rows = [(f"d {level}", (err["high"] == high) & (err["d"] == level)) for level in range(1, 13)]
            rows += [(f"d {a}-{b}", (err["high"] == high) & (err["d"] >= a) & (err["d"] <= b))
                     for a, b in ((1, 3), (4, 6), (7, 9), (10, 12))]
            binned(half, err["pos"], err["x"], err["y"], GAP_EDGES, out, rows)


# --- table 3: the two tails --------------------------------------------------

LADDER = (0, 25, 50, 75, 100, 150, 200, 300, 400, 600, 800, 1200)


def ladder(d: Data, halves, out, name, contracts, depth, reach, miss, fired) -> None:
    pos = d.n["pos"]
    for half_name, half in halves:
        out.append(f"\n--- {half_name}: {name}")
        out.append(f"  {'row':<8} " + "".join(f"{'x=' + str(x):>10}" for x in LADDER)
                   + "   | port's margin: mean, p10, p90 of x where it fires (n)")
        for level in list(range(1, 13)) + ["all"]:
            at = contracts & half.has(pos) & ((depth == level) if level != "all" else (depth >= 1) & (depth <= 12))
            if not at.any():
                continue
            # A sample is in every rung up to its reach.
            values, errors, counts = [], [], []
            for x in LADDER:
                chosen = at & (reach >= x)
                count, hits, error = shares(half, pos[chosen], np.zeros(chosen.sum(), dtype=int), 1, miss[chosen])
                values.append(f"{100 * hits[0] / count[0]:9.2f} " if count[0] else f"{'-':>10}")
                errors.append(f"{100 * error[0]:9.2f} " if count[0] else f"{'-':>10}")
                counts.append(f"{count[0]:9,} ")
            port = reach[at & fired]
            where = (f"{port.mean():7.0f} {np.percentile(port, 10):6.0f} {np.percentile(port, 90):6.0f}"
                     f" ({len(port):,})") if len(port) else "       never fires"
            label = f"d {level}"
            out.append(f"  {label:<8} " + "".join(values) + f"  | {where}")
            out.append(f"  {'  se':<8} " + "".join(errors))
            out.append(f"  {'  n':<8} " + "".join(counts))


def table_three(d: Data, halves, out) -> None:
    n = d.n
    rows = {row[0]: row for row in node_rules(d)}
    out.append("\n" + "=" * 100)
    out.append("3. THE TWO TAILS: percent that contradicted the cut, among nodes at least x beyond the bound,"
               " where the rule's contracts hold")
    _, depth, contracts, fired, miss = rows["reverse futility"]
    ladder(d, halves, out, "reverse futility: failed low among nodes with g = e - beta >= x", contracts, depth,
           n["e"] - n["beta"], miss, fired)
    _, depth, contracts, fired, miss = rows["razoring"]
    ladder(d, halves, out, "razoring: value > alpha among nodes with e - alpha <= -x (x = alpha - e)", contracts, depth,
           n["alpha"] - n["e"], miss, fired)
    out.append(f"  razoring's own margin is {RAZOR_MARGIN} * d")


# --- table 4: three fits -----------------------------------------------------


def pav(x, y):
    """The non-decreasing step function of x closest to y by likelihood: block starts and rates."""
    values, where = np.unique(x, return_inverse=True)
    n = np.bincount(where, minlength=len(values)).astype(float)
    k = np.bincount(where, weights=y.astype(float), minlength=len(values))
    stack = []
    for value, total, hits in zip(values, n, k):
        block = [value, total, hits]
        while stack and stack[-1][2] * block[1] >= block[2] * stack[-1][1]:
            start, t, h = stack.pop()
            block = [start, t + block[1], h + block[2]]
        stack.append(block)
    blocks = np.array(stack)
    return blocks[:, 0], blocks[:, 1], blocks[:, 2]


def pav_predict(model, x, smoothed=True):
    starts, total, hits = model
    index = np.clip(np.searchsorted(starts, x, side="right") - 1, 0, len(starts) - 1)
    values = (hits + 0.5) / (total + 1) if smoothed else hits / total
    return values[index]


def losses(p, y):
    p = np.clip(p, 1e-12, 1 - 1e-12)
    return -(y * np.log(p) + (1 - y) * np.log1p(-p))


def cell_fits(x, y, dense_pos, weights):
    """The card's pair and the four numbers of one cell, fitted."""
    two = search_tables.Cell(x, y, dense_pos).fit()
    four = Four(Bins(x, y, dense_pos), weights)
    return two, four, pav(x, y)


def table_four(d: Data, halves, out) -> None:
    err = err_population(d)
    out.append("\n" + "=" * 100)
    out.append("4. THREE FITS OF ERR, each fitted on one half and scored on the other")
    out.append("""
card      1 / (1 + exp(-(g - m) / w)), maximum likelihood, per cell
smoothed  the card's pairs after its smoothing (w non-decreasing, m a line in depth), whole units
four      lo + (hi - lo) / (1 + exp(-(g - m) / w))
steps     non-decreasing step function (pooled adjacent violators) fitted on the fitting half,
          each block's rate read as (k + 1/2) / (n + 1)
bound     the same fitted on the scored half itself: no non-decreasing curve can score below it
log-loss in nats a node; "-four" is a fit's loss less the four-number fit's, with its error over positions.""")
    for fit_index, score_index in ((0, 1), (1, 0)):
        fit_name, fit_half = halves[fit_index]
        score_name, score_half = halves[score_index]
        out.append(f"\n--- fitted on the {fit_name}, scored on the {score_name}")
        models = {}
        for high in (0, 1):
            for level in list(range(1, 13)) + ["all"]:
                in_cell = (err["high"] == high) & ((err["d"] == level) if level != "all" else (err["d"] > 0))
                chosen = in_cell & fit_half.has(err["pos"])
                models[high, level] = cell_fits(err["x"][chosen], err["y"][chosen],
                                                fit_half.dense(err["pos"][chosen]), fit_half.weights)
        smoothed = {}
        for high in (0, 1):
            raw = {level: models[high, level][0] for level in range(1, 13)}
            smoothed[high] = search_tables.smooth(raw, {level: level for level in range(1, 13)})

        names = ("card", "smoothed", "four", "steps", "bound")
        per = {name: np.zeros(len(err["x"])) for name in names}
        one = {name: np.zeros(len(err["x"])) for name in names}
        scored = score_half.has(err["pos"])
        out.append(f"  {'class':<5} {'depth':>5} {'nodes':>8} " + "".join(f"{name:>10}" for name in names)
                   + f" {'card-four':>10} {'se':>8}")

        def position_sums(values, mask):
            return np.bincount(score_half.dense(err["pos"][mask]), weights=values[mask], minlength=score_half.size)

        def row(label, level_label, store, mask):
            count = int(mask.sum())
            line = f"  {label:<5} {level_label:>5} {count:>8,} " + "".join(
                f"{store[name][mask].mean():10.5f}" for name in names)
            difference = store["card"] - store["four"]
            sums = position_sums(difference, mask)
            weights = score_half.weights
            sizes = np.bincount(score_half.dense(err["pos"][mask]), minlength=score_half.size)
            spread = ((weights @ sums) / (weights @ sizes)).std()
            out.append(line + f" {difference[mask].mean():10.5f} {spread:8.5f}")

        for high, name in ((0, "L"), (1, "H")):
            for level in range(1, 13):
                mask = scored & (err["high"] == high) & (err["d"] == level)
                if not mask.any():
                    continue
                x, y = err["x"][mask], err["y"][mask]
                two, four, steps = models[high, level]
                m, w = two
                ms, ws = smoothed[high][level]
                per["card"][mask] = losses(sigmoid((x - m) / w), y)
                per["smoothed"][mask] = losses(sigmoid((x - ms) / ws), y)
                per["four"][mask] = losses(four.predict(x), y)
                per["steps"][mask] = losses(pav_predict(steps, x), y)
                per["bound"][mask] = losses(pav_predict(pav(x, y), x, smoothed=False), y)
                row(name, str(level), per, mask)
            mask = scored & (err["high"] == high)
            row(name, "sum", per, mask)
            x, y = err["x"][mask], err["y"][mask]
            two, four, steps = models[high, "all"]
            one["card"][mask] = losses(sigmoid((x - two[0]) / two[1]), y)
            one["smoothed"][mask] = one["card"][mask]
            one["four"][mask] = losses(four.predict(x), y)
            one["steps"][mask] = losses(pav_predict(steps, x), y)
            one["bound"][mask] = losses(pav_predict(pav(x, y), x, smoothed=False), y)
            row(name, "one", one, mask)
        row("both", "sum", per, scored)
        out.append("  sum: a curve for each depth; one: one curve for all depths of the class")

        out.append(f"\n  the four numbers and the card's pair, fitted on the {fit_name}")
        out.append(f"  {'class':<5} {'depth':>5} {'lo':>7} {'se':>6} {'hi':>7} {'se':>6} {'m':>7} {'se':>6}"
                   f" {'w':>7} {'se':>6} | {'card m':>8} {'card w':>8}")
        for high, name in ((0, "L"), (1, "H")):
            for level in list(range(1, 13)) + ["all"]:
                two, four, _ = models[high, level]
                lo, hi, m, w = four.numbers
                e = four.errors
                out.append(f"  {name:<5} {level!s:>5} {lo:7.3f} {e[0]:6.3f} {hi:7.3f} {e[1]:6.3f} {m:7.1f} {e[2]:6.1f}"
                           f" {w:7.1f} {e[3]:6.1f} | {two[0]:8.1f} {two[1]:8.1f}")
        out.append("\n  does w of the four-number fit grow with depth: the exponent of w = c * d^k over depths 1..12")
        for high, name in ((0, "L"), (1, "H")):
            depths = np.log(np.arange(1, 13))
            widths = np.log([models[high, level][1].numbers[3] for level in range(1, 13)])
            exponent = np.polyfit(depths, widths, 1)[0]
            replicas = np.array([models[high, level][1].replicas[:, 3] for level in range(1, 13)])
            spread = np.std([np.polyfit(depths, np.log(replicas[:, b]), 1)[0] for b in range(replicas.shape[1])])
            midpoint = np.polyfit(np.arange(1, 13), [models[high, level][1].numbers[2] for level in range(1, 13)], 1)
            out.append(f"  class {name}: k = {exponent:.3f} (se {spread:.3f}); "
                       f"w at d 1 / 4 / 8 / 12: " + " / ".join(f"{models[high, level][1].numbers[3]:.0f}"
                                                               for level in (1, 4, 8, 12))
                       + f"; m as a line: {midpoint[1]:.1f} {midpoint[0]:+.2f} * d")


# --- table 5: moves ----------------------------------------------------------


def table_five(d: Data, halves, out) -> None:
    m, n = d.m, d.n
    node = m["node"]
    pos = n["pos"][node]
    s = n["s"][node]
    base = (m["pd"] != NONE) & (n["check"][node] == 0) & (m["first"] != NONE) & (m["check"] == 0) \
        & (np.abs(m["a"]) < DECISIVE) & (np.abs(m["first"]) < DECISIVE) & (np.abs(s) < DECISIVE)
    x = s + m["gain"] - m["a"]
    y = (m["first"] > m["a"]).astype(np.int64)
    level = np.clip(m["pd"], 0, 12)
    out.append("\n" + "=" * 100)
    out.append("5. MOVES: percent whose first, null-window search beat alpha, by x = s + gain - alpha and pruning"
               " depth")
    out.append("  gain: the man taken, the pawn in passing, a promotion's piece less a pawn. Moves the pruning"
               " block saw (not a node's first),\n  out of check, giving no check. The search ran at its reduced"
               " depth, which is not always the pruning depth (last block).")
    for name, mask in (("quiets", base & (m["kind"] == MOVE_KIND["q"]) & (m["cs"] == 0)),
                       ("captures", base & (m["cs"] == 1))):
        for half_name, half in halves:
            out.append(f"\n--- {half_name}: {name}")
            binned(half, pos, x, y, MOVE_EDGES, out,
                   [(f"pd {value}", mask & (level == value)) for value in range(13)] + [("all", mask)])
        for fit_index, score_index in ((0, 1), (1, 0)):
            fit_name, fit_half = halves[fit_index]
            score_name, score_half = halves[score_index]
            out.append(f"\n--- {name}: four numbers fitted on the {fit_name}; log-loss on the {score_name}")
            out.append(f"  {'pd':>3} {'moves':>10} {'rate':>7} {'lo':>7} {'se':>6} {'hi':>7} {'se':>6} {'m':>7}"
                       f" {'se':>6} {'w':>7} {'se':>6} | {'card':>9} {'four':>9} {'steps':>9} {'bound':>9}")
            for value in range(13):
                fit_mask = mask & (level == value) & fit_half.has(pos)
                score_mask = mask & (level == value) & score_half.has(pos)
                if fit_mask.sum() < 400 or not score_mask.any():
                    continue
                two, four, steps = cell_fits(x[fit_mask], y[fit_mask], fit_half.dense(pos[fit_mask]),
                                             fit_half.weights)
                lo, hi, mm, w = four.numbers
                e = four.errors
                held_x, held_y = x[score_mask], y[score_mask]
                card = (f"{losses(sigmoid((held_x - two[0]) / two[1]), held_y).mean():9.5f}" if two else "        -")
                out.append(f"  {value:>3} {int(fit_mask.sum()):>10,} {y[fit_mask].mean():7.4f} {lo:7.4f} {e[0]:6.4f}"
                           f" {hi:7.3f} {e[1]:6.3f} {mm:7.1f} {e[2]:6.1f} {w:7.1f} {e[3]:6.1f} | {card}"
                           f" {losses(four.predict(held_x), held_y).mean():9.5f}"
                           f" {losses(pav_predict(steps, held_x), held_y).mean():9.5f}"
                           f" {losses(pav_predict(pav(held_x, held_y), held_x, smoothed=False), held_y).mean():9.5f}")
    out.append("\n--- searched depth less pruning depth, of the same moves (both halves)")
    difference = np.clip(m["depth"][base] - m["pd"][base], -6, 6)
    counts = np.bincount(difference + 6, minlength=13)
    out.append("  " + "  ".join(f"{value - 6:+d}: {100 * count / counts.sum():.1f}%"
                                for value, count in enumerate(counts) if count))


# --- table 6: coverage -------------------------------------------------------


def table_six(d: Data, out, stride: int, positions: int) -> None:
    n = d.n
    rows = {row[0]: row for row in node_rules(d)}
    _, depth, contracts, _, _ = rows["reverse futility"]
    wanted = contracts & (n["e"] - n["beta"] >= 100)
    err = err_population(d)
    out.append("\n" + "=" * 100)
    out.append(f"6. DEPTH COVERAGE of the priced record (stride {stride}, {positions:,} positions)")
    out.append("  by depth after hindsight; 'fitted' is ERR's population; 'rfp 100' is nodes with g >= 100 where"
               " reverse futility's contracts hold.\n  'stride for 2000' = stride * rfp100 / 2000, assuming the"
               " count is proportional to 1/stride at the same tree.")
    out.append(f"  {'d':>3} {'priced L':>10} {'priced H':>10} {'priced pv':>10} {'fitted L':>10} {'fitted H':>10}"
               f" {'rfp 100':>9} {'stride for 2000':>16} {'or positions at this stride':>28}")
    for level in range(1, 14):
        at = (n["d1"] == level) if level < 13 else (n["d1"] >= 13)
        priced = [int((at & (n["kind"] == kind)).sum()) for kind in (0, 1, 2)]
        fitted = [int(((err["d"] == level) & (err["high"] == high)).sum()) for high in (0, 1)]
        count = int((wanted & at).sum())
        label = "13+" if level == 13 else str(level)
        need = stride * count / 2000
        more = f"{positions * 2000 / count:28,.0f}" if count else f"{'-':>28}"
        out.append(f"  {label:>3} {priced[0]:10,} {priced[1]:10,} {priced[2]:10,} {fitted[0]:10,} {fitted[1]:10,}"
                   f" {count:9,} {need:16.1f} {more}")


# --- table 7: what the reduction gains over its value before pruning ----------


def reductions(path: str) -> dict:
    """(class, depth, rank) to the sum and count of r - r_pre, over the searched
    moves no rule would prune at nodes no rule cut. A priced record gives its
    priced nodes, another all of depth 12 or less."""
    sums = {True: collections.defaultdict(lambda: [0, 0]), False: collections.defaultdict(lambda: [0, 0])}
    pending: dict = {}
    with open(path, encoding="ascii") as record:
        for line in record:
            tag = line[0]
            if tag not in "GMN":
                continue
            f = dict(word.split("=", 1) for word in line.split()[1:])
            if tag == "G":
                pending.clear()
            elif tag == "M":
                pending.setdefault(f["up"], []).append(f)
            else:
                mine = pending.pop(f["id"], [])
                # A search run outside its gate cuts nothing.
                cut = "ttcut" in f or "mc_cut" in f or "1" in (f["razor"], f["rfp"], f["smallpc"]) \
                    or ("pc_cut" in f and f.get("pc_gate") != "0") \
                    or (f.get("nmp_cut") == "1" and f.get("nmp_gate") != "0")
                if cut or f["kind"] not in ("H", "L") or f["check"] != "0" or "excl" in f \
                        or not 1 <= int(f.get("d1", "0")) <= 12:
                    continue
                for m in mine:
                    if m["end"] != "searched" or "r" not in m or "would" in m:
                        continue
                    rank = int(m.get("prank", m["rank"]))
                    cell = sums["priced" in f][f["kind"] == "H", int(m["d"]), rank]
                    cell[0] += int(m["r"]) - int(m["r_pre"])
                    cell[1] += 1
    return dict(sums[True] or sums[False])


def table_seven(record: str, reference: str | None, out) -> None:
    ours = reductions(record)
    theirs = reductions(reference) if reference else None
    out.append("\n" + "=" * 100)
    out.append("7. r - r_pre in 1/1024 ply, mean over the moves no rule would prune at nodes no rule cut"
               " (rank: `prank` where written)")
    if theirs is not None:
        out.append(f"  beside each, {pathlib.Path(reference).name} and this record less it")
    out.append(f"  {'class':<5} {'d':>2} {'rank':>4} {'n':>9} {'mean':>7}"
               + (f" {'ref n':>9} {'ref':>7} {'shift':>7}" if theirs is not None else ""))
    for high, name in ((False, "L"), (True, "H")):
        for depth in (3, 4, 5, 6, 8, 10):
            for rank in (2, 3, 4, 6, 8, 12):
                total, count = ours.get((high, depth, rank), (0, 0))
                if count < 100:
                    continue
                line = f"  {name:<5} {depth:>2} {rank:>4} {count:>9,} {total / count:7.0f}"
                if theirs is not None:
                    other, size = theirs.get((high, depth, rank), (0, 0))
                    if size:
                        line += f" {size:>9,} {other / size:7.0f} {total / count - other / size:+7.0f}"
                out.append(line)


def main(arguments: list[str]) -> int:
    parser = argparse.ArgumentParser(prog="search_tables.py shapes", description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("record")
    parser.add_argument("out")
    parser.add_argument("--reference", help="an unpriced record, for table 7")
    parser.add_argument("--bootstrap", type=int, default=200)
    parser.add_argument("--stride", type=int, default=320, help="the record's stride, for table 6")
    parser.add_argument("--only", default="1234567")
    args = parser.parse_args(arguments)
    # An empty cell has no spread; its row prints a dash.
    warnings.filterwarnings("ignore", message="Degrees of freedom", category=RuntimeWarning)
    d = Data(parse(args.record))
    out = [f"Shapes of {pathlib.Path(args.record).name}; {len(d.n['pos']):,} priced nodes, {len(d.m['node']):,}"
           f" moves at them, {len(d.q['pos']):,} quiescence move items; {args.bootstrap} bootstrap resamplings of"
           " positions.", ""]
    halves = [("fitting half (odd id)", Half(True, d.positions, args.bootstrap, 1)),
              ("held-out half (even id)", Half(False, d.positions, args.bootstrap, 2))]
    for number, table in (("1", table_one), ("2", table_two), ("3", table_three), ("4", table_four),
                          ("5", table_five)):
        if number in args.only:
            table(d, halves, out)
            print("table", number, "done", flush=True)
    if "6" in args.only:
        table_six(d, out, args.stride, d.positions)
    if "7" in args.only:
        table_seven(args.record, args.reference, out)
    pathlib.Path(args.out).write_text("\n".join(out) + "\n", encoding="ascii", newline="\n")
    return 0
