# RAR-R45 — E.16.6: the decided-ending stall on the ported search, and whether a bench position runs away — REGISTERED 2026-12-14, before any run

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14 by the agent, before a search of either
  read. Zero games, the agent's, about half an hour on an idle host.
- **Kind:** node counts at one thread, deterministic, run 16 at a time (counts,
  not timings). Evidence layer: nodes and unfinished depths. Not Elo.
- Disposition: open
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

## RESULT — appended after the reads

## PREDICTION CALIBRATION — appended after the reads
