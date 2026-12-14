# RAR-R45 — E.16.6: the decided-ending stall on the ported search, and whether a bench position runs away — REGISTERED 2026-12-14, READ 2026-12-14

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14 by the agent, before a search of either
  read. Zero games, the agent's, about half an hour on an idle host.
- **Kind:** node counts at one thread, deterministic, run 16 at a time (counts,
  not timings). Evidence layer: nodes and unfinished depths. Not Elo.
- Disposition: observation — the stall is gone: none of 788 endings is unfinished at depth 22, where the compact kernel left 248. Position 15 is the dearest of `bench 13`, 15.1%, and no runaway; at depth 19 position 9 takes 26.7%, so by the rule I recommended a node limit a bench position; the maintainer decided against one, 2026-12-14.
- **Use:** E.16.6's question, whether the stall that E.4.4.4 could not repair is
  gone with the compact kernel or is the board's or the evaluation's; and what to
  recommend to the maintainer on the question left open, whether `bench 13` keeps
  position 15 and whether a bench position needs a node limit.
- **Arm:** `search-rebuild` at the commit that adds this record, `pext` PGO,
  `bench 13` 2,817,446. Its SHA-256 is recorded with the result.
- **Earlier answers:** RAR-R43, whose instrument this is. On the same read the
  compact kernel left 248 of 788 endings unfinished at its seeds and 234 under
  RAR-S145's theta; Stockfish 11, 16 (hand-crafted) and 19 left none. RAR-R42,
  RAR-S147.
- **Method.**
  1. *The endings:* RAR-R43's `donor_stall.py`, unchanged but for the arm: the 788
     endings of `tools/books/endgame_cohort_v1.epd` and four roots, a fresh
     process each, one thread, Hash 64, no tables, `go nodes 30000000`, stopped
     once depth 22 is complete.
  2. *The bench:* its 40 positions in order in one process, Hash 64, one
     `ucinewgame`, `go depth` 13, 16 and 19, the nodes of each position. At depth
     13 their sum must be 2,817,446, or the read does not count.
- **Competing explanations, and what tells them apart:** the stall was the
  kernel's extensions and corrections (then it is gone here: the search is
  another, the board and the evaluation are the ones that stalled), or it is the
  evaluation's, whose weights are Stockfish 11's (then it stays).
- **PRE-REGISTERED PREDICTION (frozen 2026-12-14):**
  - Endings unfinished at depth 22: **0** [0, 4]; P(none) 0.7. At depth 14 and
    18: none.
  - Nodes to depth 22: median 300,000 [200,000, 450,000], the dearest ending 8
    million [3, 30].
  - Bench position 15 reaches depth 22: 0.95. Its share of `bench 13`: 1% [0.2,
    4]. The largest share of any position at depth 13: 12% [7, 20].
  - *Basis:* three Stockfish versions left none, one of them on this evaluation;
    the port's tree equals the reference's. *Most likely failure:* a few endings
    where the evaluation is flat and the newer search's reductions are deeper.
- **Decision rule, frozen:** at most 8 of 788 unfinished at depth 22 and none at
  14 reads as no stall, and the question closes; more is carded before E.17. No
  bench position over a quarter of the nodes at any of the three depths, and I
  recommend keeping the 40 positions and no limit; otherwise a limit.
- **Stop rule:** one run of each. No repair is chosen here.

## RESULT — read 2026-12-14

The arm is `bd611e7`, `pext` PGO, SHA-256 `16AD749C…A8D1DC`. The bench read's sum
at depth 13 is 2,817,446, so it counts.

**The endings.** Unfinished of 788: **none** at depth 14, 18 or 22, and none of
the four roots. Nodes to depth 22: median 349,138, nine in ten under 1.61
million, the dearest three 14.3, 15.0 and 21.9 million. No watchdog and no early
end; the deepest line is 78 plies, where the compact kernel's was 163. Bench
position 15 reaches depth 22 in 810,365 nodes, position 39 in 349,140.

**The bench by position,** Hash 64, the table carried from position to position:

| Depth | Nodes | Dearest | Position 15 | Position 9 | Median position |
|---|---:|---|---:|---:|---:|
| 13 | 2,817,446 | 15, 15.1% | 424,343 | 54,071 | 54,378 |
| 16 | 9,307,490 | 15, 7.9% | 736,841 | 525,012 | 214,540 |
| 19 | 32,477,986 | 9, **26.7%** | 883,632 | 8,674,932 | 533,523 |

**By the decision rule:**

- **No stall.** The question E.4.4.4 left is closed: what stalled was the compact
  kernel, since the board's answers and the evaluation's values are the ones it
  had and the search is another. Nothing is carded before E.17.
- **A limit, not a removal.** Position 9, a pawn ending with a bishop, takes over
  a quarter of the nodes at depth 19, so the rule recommends a limit a position.
  One of 1 million nodes leaves today's `bench 13` as it is, since the dearest
  position takes 424,343, and it bounds what a later fit may do, as it did in
  RAR-R43. Position 15's share falls with depth, so nothing here speaks for
  dropping it.

Files: `local/analysis/artifacts/e166-2026-12-14/` (ignored): `stall.py`,
`stall.json`, `bench_positions.py`, `bench.json`, the binary.

**Decided by the maintainer, 2026-12-14:** no node limit in `bench`, against the rule's
recommendation, and position 15 stays. The search is read for explosions by the
addendum's rule before each gate that could bring one back, and a limit is considered
again only if that finds one.

## ADDENDUM — the tree's growth beside two engines, registered 2026-12-14

Asked by the maintainer after the read: does the port still explode the way the
compact kernel did? The 788 endings are the kernel's own bad cases; this reads
ordinary positions, with the kernel and a hand-crafted reference beside the port.

- **Method,** `growth.py`, zero games, node counts: the 40 bench positions and 240
  positions, one from each of 240 of RAR-M96's `10+0.1` games at a random move; a
  fresh process each, one thread, Hash 64, no tables, `go nodes 30000000`, stopped
  at depth 20. Arms: the port (this record's binary), the compact kernel
  (RAR-M96's `e15base`) and Stockfish 16 with its hand-crafted evaluation.
- **Rule, frozen:** an explosion is (a) depth 20 not complete within 30 million
  nodes, or (b) an iteration past depth 10 that costs over 20 times the one before
  it and over 3 million nodes. The port is said not to explode if it has no more of
  either than the reference, within three positions of 280. Depths are not
  comparable between engines; tails and growth within one are.
- **Prediction, frozen:** the port (a) 1 [0, 4], (b) 0 [0, 2]; the kernel (a) 12
  [3, 35]; the reference (a) 1 [0, 5]. The port's growth a ply, depth 12 to 20,
  median 1.50 [1.40, 1.65].

**Read the same day.** By the rule the port does not explode:

| 280 positions, to depth 20 | (a) unfinished | (b) jumps | Nodes, dearest | Growth a ply, median: bench, games |
|---|---:|---:|---:|---|
| The port | **0** | **0** | 5.0 million | 1.53, 1.46 |
| The compact kernel | 22 | 7 | 23.9 million, of the finished | 1.48, 1.44 |
| Stockfish 16, hand-crafted evaluation | 0 | 0 | 9.7 million | 1.49, 1.45 |

The growth a ply is about the same in all three, the kernel's taken over the
positions it finished: what it had was not a wider tree but a few searches that ran
away. The prediction held: the port 0 and 0, the kernel's 22 inside its band, the
reference 0, the port's growth inside its band. Not covered: tables, where the
kernel's search also exploded (D.9.3), which E.16.4 reads; depths past 22; and a
single long re-search, one of which RAR-R46 found on a clock. File: `growth.json`.

## PREDICTION CALIBRATION

| Prediction | Read | |
|---|---|---|
| Unfinished at depth 22: 0 [0, 4] | 0 | hit |
| None at depth 14 or 18 | none | hit |
| Median nodes 300,000 [200,000, 450,000] | 349,138 | hit |
| The dearest 8 million [3, 30] | 21.9 million | inside |
| Position 15 reaches depth 22: 0.95 | yes | hit |
| Position 15's share of `bench 13`: 1% [0.2, 4] | 15.1% | miss |
| The largest share at depth 13: 12% [7, 20] | 15.1% | inside |

The miss is one of magnitude, and the registration gave no basis for that figure.
RAR-R43's counts had one to hand: to depth 22 this root cost the two
hand-crafted Stockfish versions 612,560 and 752,885 nodes, and the port 810,365;
only the version on a network passed it in 144,853.
