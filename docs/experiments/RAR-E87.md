# RAR-E87 — The evaluation tune's zero-game reads: the wire of every coordinate and rule 8's sweep of five — REGISTERED 2026-12-21; READ 2026-12-21: all 58 live, one of five curved

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent (PLAN E.9.5), before
  the tune build carries an evaluation option and before any reading. Zero
  games. The card is `analysis/e95_eval_tune_surface_2026-12-21.md`.
- **Kind:** a zero-game screen. Evidence layer: `bench 13` nodes at a fixed
  depth and WAC solved at 100,000 nodes. Neither is Elo. It decides whether
  E.9.5's tune is prepared and which coordinates it holds; it accepts
  nothing.
- Disposition: observation — read 2026-12-21, zero games: 58 of 58 coordinates move the bench and none runs away; the floor is 8; the mobility scale reads curved, by one solve past the floor (251 at 0.75 against 242 to 245 elsewhere), and the king's scale, the tempo, the lazy gate and the endgame half's scale monotone, so by the frozen rule the tune's preparation opens.
- **Research question:** is each coordinate of the card's surface live in a
  search, and does any of five show curvature at a fixed budget?
- **Hypothesis and competitors:** the card's.

## Binary

`./tools/build_test.ps1 -Suffix e95sweep -Tune` from a clean tree at the
commit that adds the options: pext without PGO. Its `bench 13` at its
defaults must read **1,951,663**, and its listing must hold an `Ev` option
for each coordinate of the card's table with the seed as its default. Its
SHA-256 is recorded before any reading, and every read below uses that one
file. If E.9.4 has landed a cell by then, the head and its fingerprint are
that head's, and each landed family's scale joins the wire read.

## Read 1: the wire (frozen)

`bench 13` at each seed plus and minus its perturbation (two steps of a
sixteenth of the range, or the room it has), a fresh process each, 120
seconds at most.

- An option the binary does not list or refuses stops everything.
- A coordinate whose two readings both equal the fingerprint is dropped and
  named: a lever that moves no decision of two million nodes is not found by
  60,000 games.
- A reading past 120 seconds is a runaway tree. It is named, and RAR-R45's
  growth read is run at that setting before any smoke.

## Read 2: PLAN rule 8's curvature sweep (frozen)

Five coordinates at 0.5, 0.75, 1, 1.5 and 2 times the seed, rounded half to
even: `EvFamilyScale8` (the king's terms), `EvFamilyScale7` (mobility),
`EvTempo` (the one weight every margin meets), `EvLazyThreshold` (the gate
of the short path) and the endgame half's scale. At each, `bench 13` and WAC
solved at 100,000 nodes (`local/tools/diag/fixed_budget_probe.py`). The
floor is the range of WAC at the seed and one unit either side of each
coordinate, read first. *Flat:* the five points' range within the floor.
*Curved:* otherwise, and the maximum only at interior points. *Monotone:*
otherwise.

**Rule.** Any curved coordinate opens the tune's preparation. Flat or
monotone on all five: by PLAN's rule E.9.5 closes `NO_CHANGE`.

**Said before the reading.** WAC counts tactics found at a fixed budget, and
a larger king term finds more of them, so the king's scale can read monotone
upward with no gain in games; and "curved" fires by chance in three cases of
five once a line passes the floor. If the rule closes the leaf, the agent
brings the maintainer both reads before it is closed.

**Stop rule:** each read once on this binary. No coordinate, point or line
is added after a reading is seen.

## PRE-REGISTERED PREDICTION (frozen 2026-12-21)

| Reading | Prediction |
|---|---|
| Coordinates of the surface that move the bench | 52 of 58, 80% band 46 to 57 |
| No reading runs past 120 seconds | 0.6 |
| The floor, WAC's range | 6, 80% band 3 to 10 |
| At least one of the five curved | 0.8 |
| The king's scale reads monotone, best at 1.5 or 2 | 0.5 |
| `EvLazyThreshold` curved | 0.4 |

- *Basis:* RAR-S149's wire (159 of 160 live, no runaway) and floor (9);
  RAR-S145's sweep, where the lazy gate read curved on another search; the
  rare patterns behind some coordinates (opposite bishops, a pawnless side),
  which 40 positions may not reach.
- *Most likely failure:* a perturbed king danger sends a decided position's
  tree past the limit.
- *Expected Elo:* none; no game is played.

## RESULT — read 2026-12-21, zero games: every coordinate live, one of five curved, the preparation opens

Evidence layer: `bench 13` nodes to a fixed depth and WAC solved at 100,000
nodes. Neither is Elo.

**Binary.** `tools/test_engines/rarog-e95sweep-tune.exe`, built by
`./tools/build_test.ps1 -Suffix e95sweep -Tune` from a clean tree at
`b4e3bfa` (pext, no PGO, `tune`), SHA-256 `FB51475D…6C8F1EC6`, `bench 13`
**1,951,663** at its defaults. Its listing holds 58 `Ev` options with the
seeds as defaults, the card's table whole: `2045818` adds them, and the
endgame half's scale is `EvEndgameHalfScale`. E.9.4 had landed nothing when
the reads ran, so the head is the seeds'. Driver
`local/analysis/artifacts/e95-sweep-2026-12-21/reads.py`; raw results in
`local/tools/results/e95-sweep-2026-12-21/`. The host was also fitting
RAR-E86's cells; neither read is timed.

**Read 1, the wire.** **58 of 58 move the bench**, both readings of each; no
option refused, no reading past 120 seconds. Nothing leaves the surface. The
readings run from 1,822,480 (`EvKingAttackWeight0` at 96) to 3,264,110
(`EvPawnConnectedSupport` at 25); 108 of the 116 are above the seeds' count.

**Read 2, the sweep.** Floor **8**: WAC from 244 to 252 over 11 readings at
the seed and one unit either side.

| Coordinate | 0.5x | 0.75x | 1x | 1.5x | 2x | Shape |
|---|---|---|---|---|---|---|
| `EvFamilyScale8`, the king | 512: 2,091,534 · 236 | 768: 2,180,570 · 246 | 1024: 1,951,663 · 244 | 1536: 2,021,833 · 242 | 2048: 2,479,990 · **250** | monotone |
| `EvFamilyScale7`, mobility | 512: 2,564,558 · 242 | 768: 2,591,371 · **251** | 1024: 1,951,663 · 244 | 1536: 2,340,025 · 245 | 2048: 2,495,857 · 243 | **curved** |
| `EvTempo` | 14: 2,194,350 · **252** | 21: 2,350,037 · 250 | 28: 1,951,663 · 244 | 42: 1,932,956 · 243 | 56: 2,471,472 · 245 | monotone |
| `EvLazyThreshold` | 700: 2,482,920 · 236 | 1050: 2,746,386 · 247 | 1400: 1,951,663 · 244 | 2100: 2,565,211 · 241 | 2800: 2,165,844 · **248** | monotone |
| `EvEndgameHalfScale` | 512: 1,974,576 · **255** | 768: 2,497,739 · 244 | 1024: 1,951,663 · 244 | 1536: 2,002,739 · 237 | 2048: 3,055,935 · 238 | monotone |

Each cell is the value, `bench 13` nodes and WAC solved.

**By the frozen rule** one curved coordinate opens the tune's preparation.

**What the reads support.** Every coordinate reaches the search, and no
setting within two steps of a seed sends a tree away: the surface can be
tuned as it stands. On curvature the instrument says little, as the
registration said it would. The one curved line passes the floor by a single
solve, with its best point 7 above the seed, which is inside the floor
itself; no line's best point is more than 11 above the seed. The largest
contrast is the endgame half's scale, 255 at half against 237 at 1.5. WAC
does not say which way a game goes.

*Seen and not tested:* the seeds' own bench is smaller than 127 of the 136
perturbed readings of the two reads. A tree that small at the seeds may be
the search's fit to this evaluation showing on 40 positions, and it warns
that a candidate's larger `bench 13` says little: RAR-E86's first cell reads
40% more nodes on the bench and 3% fewer on 280 positions to depth 12.

**Calibration.** Coordinates moving the bench: 58 against 52 with a band of
46 to 57, a miss above by one; the rare patterns I expected 40 positions to
miss are all reached. No runaway (0.6): none. Floor 8 against 6 with a band
of 3 to 10: inside. At least one curved (0.8): one. The king's scale
monotone and best at 1.5 or 2 (0.5): yes, at 2. `EvLazyThreshold` curved
(0.4): no, best at 2.

**What follows.** E.9.5's tune is registered on the head E.9.4.3 leaves,
with the surface's file, the converter's check and a smoke; it is the
maintainer's run. The two phase bounds overlap in their ranges and the
engine refuses a crossing, so the tune's registration narrows one.
