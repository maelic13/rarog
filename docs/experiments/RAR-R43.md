# RAR-R43 — The decided-ending stall beside Stockfish and Reckless on 788 endings to depth 22, Rarog's own levers on the same read, and `bench 13` with a node limit a position — READ 2026-12-07

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-07 by the agent, on the maintainer's
  question after RAR-S147's H0: do Stockfish and Reckless have the stall,
  and is a repair worth a step. Not registered before the counts: a
  zero-game card, an observation recorded after them, with no prediction,
  as RAR-R41 and RAR-R42.
- Disposition: observation — Stockfish 11, 16 (hand-crafted) and 19 finish depth 22 on all 788 endings inside 30 million nodes; Reckless leaves 78 unfinished, Rarog under theta 234 (135 at depth 18). The correction's weight in depth at half takes Rarog's 135 to 7, RAR-S147's caps to 22, both to 0. No repair is chosen here, and no cost in games is shown.
- **Kind:** node counts at one thread, deterministic for Rarog, run 16 at a
  time (counts, not timings). Evidence layer: nodes and unfinished
  depths. Not Elo. Another engine's count is a prior about the mechanism,
  never evidence about Rarog's tree; Rarog's evidence is its own arms.
- **Earlier answers on this class:** D.9.3
  (`analysis/d9_tablebase_policy_2026-11-25.md`), RAR-R41 (its addendum ran
  Stockfish 19 and Reckless on one position) and RAR-R42 (Rarog alone, to
  depth 14).
- **Use:** whether the stall's repair moves forward in PLAN, and what
  `bench 13` takes when theta is baked (E.4.4.4).

## Method

- **The read** (`donor_stall.py`): the 788 endings of
  `tools/books/endgame_cohort_v1.epd` (479 wins, 304 draws, 5 cursed, three
  to six men) and RAR-R42's four roots; a fresh process each, one thread,
  Hash 64, no tables, `go nodes 30000000`, stopped once depth 22 is
  complete. A depth is unfinished when the budget ends before its exact
  line; a line at or past the budget is the one printed at the stop and
  does not count. A depth is each engine's own unit, so five are read.
- **Engines:** Rarog's `rarog-e444block-tune.exe` (`D13F7B3D…`, `bench 13`
  4,391,755) at its seeds and under RAR-S145's theta; Stockfish 11's
  release (`271B62DC…`), Stockfish 16 with `Use NNUE=false` (`041396A4…`,
  RAR-M89's), Stockfish 19's release (`45BC8E49…`), Reckless's
  development build of `8d7d1dd8` (`427673F9…`).
- **Levers** (`levers.py`): `rarog-e444reach-tune.exe` (`633977A9…`), all
  under theta. `caps`: `KExtensionReach` 2, the repair RAR-S147 rejected; 8
  in the other arms, where it binds nothing. `corr-half`: the options'
  minimum, half of each seed, on the four weights of the correction's size
  in depth (`KLmrCorrection` 4626, `KFdsCorrection` 2775,
  `KDoubleCorrection` 8, `KTripleCorrection` 7) and the two limits of its
  tables (`KCorrKeyedMax` 3438, `KCorrContMax` 3737): D.9.3's lever.
- **`bench 13` with a limit** (`bench_cap_patch.py`, `bench_cap_read.py`): an
  exported copy of the head with a node limit on each bench position, never
  committed, built `--release --features tune`.
- **Checks:** no search ended by itself before depth 22 and no watchdog
  fired; Rarog's depth-14 counts, 11 and 8, are RAR-R42's; the levers'
  `theta` arm equals the block build's on all 792 positions, node for node.

## Results

Endings unfinished of 788, by depth:

| Arm | 14 | 16 | 18 | 20 | 22 | Deepest line |
|---|---:|---:|---:|---:|---:|---:|
| Rarog, seeds | 11 | 89 | 165 | 224 | 248 | 163 |
| Rarog, theta | 8 | 64 | 135 | 193 | 234 | 162 |
| Stockfish 11 | 0 | 0 | 0 | 0 | 0 | 62 |
| Stockfish 16, hand-crafted | 0 | 0 | 0 | 0 | 0 | 41 |
| Stockfish 19 | 0 | 0 | 0 | 0 | 0 | 65 |
| Reckless `8d7d1dd8` | 0 | 5 | 15 | 37 | 78 | 115 |
| Rarog, theta, `caps` | 0 | 0 | 22 | 75 | 130 | 124 |
| Rarog, theta, `corr-half` | 0 | 2 | 7 | 33 | 68 | 169 |
| Rarog, theta, `caps` and `corr-half` | 0 | 0 | 0 | 1 | 17 | 120 |

Stockfish's dearest ending took 5.2, 16.6 and 6.5 million nodes to depth 22
(versions 11, 16 and 19). Of theta's 135 at depth 18, 131 are won endings
and 4 draws.

`bench 13`, seeds: 4,391,755 without a limit and with one of 1 or 2 million
nodes a position, since the largest position is 831,333. Under theta:
900,908,018 without one (RAR-S145); **5,913,290** at 1 million, twice alike,
positions 15 and 39 at the limit; 7,618,458 at 2 million, the same two;
9,934,493 at 5 million, position 15 alone.

## Reading

- **The stall is not a property every engine shares.** Three Stockfish
  versions do not show it on this read, one of them on the evaluation the
  port is taken from; Reckless does, later and less often. D.9.3's "both
  donors share in kind" holds for single deep roots, not for this
  population.
- **It is larger than RAR-R42's depth 14 showed:** 8 of 788 there, 135 at
  depth 18.
- **The correction's weight in depth is the stronger of the two levers read
  here, and the two add.** That agrees with D.9.3, which read the same
  lever on the old evaluation, and it puts the caps as a partial repair.
- **What RAR-S147 priced:** a repair that takes 135 to 22 at depth 18 read
  −2.3 ± 4.1 Elo at `3+0.03`. Those caps also change ordinary trees, so
  it does not separate what ending the stall is worth from what the caps
  cost elsewhere.
- **Not shown:** that `corr-half` keeps its strength. It moves six
  coordinates RAR-S145 fitted to within about 5% of their seeds (the two
  small integers excepted) and D.9.3 read `bench 13` at −28% with it, on
  the old evaluation. Its price is a game read, unplayed.
- **A limit on the bench** bounds a runaway on any position and leaves
  play, and today's fingerprint, as they are. Removing position 15 alone
  would not: position 39 reaches the limit too.

## Files

`local/analysis/artifacts/e444-stall-donors-2026-12-07/` (ignored): the
scripts named above, `donors.json`, `levers.json`, `bench_cap.json`, their
logs, `engines.sha256` and `files.sha256`.
