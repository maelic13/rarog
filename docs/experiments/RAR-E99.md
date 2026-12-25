# RAR-E99 — A tune from the port along the static fits' directions: games choose the sign and the size of each step — REGISTERED 2026-12-25, before the tune build; DEFERRED 2026-12-26, never started

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.3), before
  the tune build exists and before any reading. The tune and its return
  read are the agent's runs on the maintainer's word of that day; the
  maintainer may stop the tune at any checkpoint.
- **Why:** every static fit of the evaluation has moved the port's weights
  in a direction that predicts results better and plays worse (RAR-E84,
  RAR-E92), by a steady slope. A fit therefore knows a direction that
  matters to games and has its sign wrong, or its size. The one tune of
  evaluation constants here scaled whole families and found nothing
  (RAR-E90). This tune starts at the port and lets games choose a step,
  either way, along each of those directions: what a scale cannot reach,
  since a direction moves the inside of a table. The idea is an
  adversarial review's
  (`local/analysis/artifacts/e2-adversarial-2026-12-25/review-2.md`).
- **Baseline:** the port's evaluation, the release's, with the search as
  fitted. Every coordinate starts at 0, so at the start the engine is
  2.9.0 and `bench 13` reads 1,951,663.
- **Coordinates, about twenty-three.** A coordinate is the size of a step
  along a whole vector of differences from the port, in thousandths:
  - the difference of RAR-E84's Lb from the port, by family and by half
    (placement, mobility, pawns, shelter and storm, pieces, threats, passed
    pawns, each for the middlegame and the endgame): about fourteen; at
    1000 a coordinate is Lb's whole difference for its family and half, at
    −1000 its mirror image;
  - the king-danger weights' difference of RAR-E84's arm K from the port:
    one;
  - the tempo, in the middlegame and in the endgame: two;
  - the scale of endings with few pawns, by the stronger side's pawn count
    and by whether the men are equal: about six, each a multiplier on the
    present rule's result that starts at no change. RAR-M106 and a read of
    27,000 games' results against the searched score say a pawn of score is
    worth less there than the present single line gives.

  **The exact list, each coordinate's range and step, is frozen by an
  amendment when the tune build exists and before its first game.**
- **Binary:** a `tune` build in which these options and their tables of
  differences exist; the normal build is untouched. Two proofs before any
  game: every coordinate at 0 reads `bench 13` **1,951,663**; the linear
  families at 1000 and the rest at 0 read **2,121,607**, RAR-E84's count
  for Lb.
- Disposition: deferred — 2026-12-26, never started: a review before the build computed that the tune reads each linear coordinate at about one standard error in 60,000 games and would stop quiet with the gain there; the direction is searched by matches (RAR-E101) on its build.
- **Kind:** a tune of the evaluation's weights from the release. Theta is
  judged against the port and, if it gains, goes to a registered gate.
- **Whose weights these are.** As RAR-E98: derived from the port's, the
  route the maintainer opened on 2026-12-25 (an upgrade of the present
  form that gains), not the route of weights fitted from zero.
- **The run (frozen):** a wire read (every option accepted; each
  coordinate at plus and minus one step moves `bench 13`, one that does
  not is named and stays) and a smoke of 4 iterations read for faults
  only; then rule 7c's shape unchanged: `3+0.03`, 30 games an iteration on
  15 slots, checkpoints at 2,000 iterations and every 1,000, ceiling
  6,000, the pinned Colosseum CLI, seed 2026122551,
  `local/tools/results/rar-e99-directions`. Quiet stops it and theta is
  that checkpoint's rounded centres; a centre at a rail with its z outward
  past the line stops it for a new registration.
- **The return read:** theta against all zeros on the tune build, 6,000
  games at `3+0.03`, seed 2026122552, after PLAN's explosion read under
  theta.

## Use, frozen

- **The return read's interval above zero:** theta is baked and a gate is
  registered for it as a strength change, at `3+0.03` and at `10+0.1`,
  and the maintainer is told.
- **The return read at +3 or below with the tune quiet at its first
  checkpoint:** games find nothing along the static fits' directions from
  the port; no further fit or tune of the present form's weights is
  planned on this ground.
- **Otherwise:** reported as read; a second run is a new registration.

## The four questions

- **Mechanism.** RAR-E98's, with games choosing each family's step in
  place of one mirrored step for all. For the endings' scale: the present
  rule is one line in the pawn count for every kind of ending.
- **Interactions.** No search coordinate is in the surface (PLAN's rule
  2). Directions overlap where families share positions; SPSA moves them
  together.
- **Invariants.** At zero the release's values; each option inside its
  declared range; the explosion read under theta.
- **Falsifier.** The return read.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| Both proofs of the build hold | 0.85 |
| Quiet at the first checkpoint | 0.35 |
| The tune's own read of its gain at the stop | +8 Elo [0, +18] |
| **The return read** | **+4 Elo** [−3, +11] |
| Its interval above zero | 0.3 |
| At least one difference coordinate ends on the far side of zero from the static fit, by two of its steps | 0.5 |

- *Basis:* RAR-S150 for what a first tune of constants never fitted here
  can give (29.3 on the search); RAR-E90 for a tune of this evaluation
  that found nothing; the static fits' slope for there being a direction.
- *Most likely failure:* the tune's own read is positive and the return
  read is not (RAR-E89's case).

**Stop rule:** one tune, one return read. Nothing is added after a game of
the return read is seen.

## AMENDMENT 1 — 2026-12-25, before the tune build and before RAR-E98's result

What had been seen: RAR-E98's zero-game reads, and two passing lines of
its running count (after 40 and after about 420 of its 6,000 games), from
which nothing was taken. Nothing of this tune's build had been compiled.

**The linear directions are L7's, not Lb's.** The harness perturbs every
coordinate by two steps at once and moves one a step or two in 2,000
iterations, so what counts is Elo for a step. RAR-E84 says where play is
sensitive: L7 moved the weights by a root mean square of 2.5 and read
−10.8; Lb moved them by 44.6 and read −21.7. Most of Lb's difference is
directions that games barely feel. A coordinate at 1000 is the whole of
L7's difference from the port for its group; a weight moves by its
difference times the step over 1000, rounded half away from zero, so a
step of −t mirrors +t exactly.

**The surface, 23 coordinates,** all options of the `tune` build alone,
all 0 at the port:

| Coordinate | What it moves | Range | Step |
|---|---|---|---|
| `EvStepPlacementMg`, `EvStepPlacementEg` | placement by square, 108 and 165 weights | −4000 to 4000 | 500 |
| `EvStepMobilityMg`, `EvStepMobilityEg` | mobility, 43 and 32 | −4000 to 4000 | 500 |
| `EvStepThreatsMg`, `EvStepThreatsEg` | threats, 12 and 14 | −4000 to 4000 | 500 |
| `EvStepShelter` | shelter and storm, 35 | −4000 to 4000 | 500 |
| `EvStepPawns` | the pawn terms' two halves and one flank weight, 14 | −4000 to 4000 | 500 |
| `EvStepPieces` | the piece terms' two halves, 19 | −4000 to 4000 | 500 |
| `EvStepPassed` | passed pawns' two halves, 17 | −4000 to 4000 | 500 |
| `EvStepKingDanger` | the king-danger weights along arm K's difference, 17 | −2000 to 2000 | 250 |
| `EvStepTempoMg`, `EvStepTempoEg` | the tempo (28) by phase, in the evaluation's units | −24 to 56; −32 to 32 | 5; 4 |
| `EvStepThinEqual1`, `2`, `3` | the general scale factor times (128 + step) / 128 where the side ahead has 1, 2 or 3 pawns and the pieces are equal | −112 to 48 | 12 |
| `EvStepThinOther1`, `2`, `3` | the same where the pieces are not equal | −112 to 48 | 12 |
| `EvStepExchangeMg`, `EvStepExchangeEg` | a bonus for the side one rook up and one minor down, queens equal | −144 to 432 | 36 |
| `EvStepMinorsMg` | added to a knight's and a bishop's middlegame value in the score | −40 to 160 | 12.5 |
| `EvStepQueenEg` | added to a queen's endgame value in the score | −268 to 132 | 25 |

Every weight L7 moved but the tempo is in exactly one of the first ten
(459 weights). The four material coordinates are terms of the score: the
pieces' values, the phase, the endings' rules and the exchange test are
untouched. A step here is the surface's own field and is not a sixteenth
of the range.

**The proofs before any game, four:** every coordinate at 0 reads `bench
13` 1,951,663; the ten at 1000 with both tempo steps at +7 read RAR-E84's
count for L7, 2,261,020; the ten at −1000 with both tempo steps at −7 read
RAR-E98's build, 2,531,193; the king's at 1000 reads arm K's 2,328,603.

**Where the tune starts, by RAR-E98's result (frozen before it):**

- **+5 Elo or more:** at RAR-E98's engine, the ten at −1000 and both tempo
  steps at −7, the rest at 0. A tune starts at the best state measured.
- **−5 or less:** the ten are left out, fixed at 0, and the surface is the
  other thirteen.
- **Between:** all 23 at 0.

One build serves the three; the surface file names the start.

**If theta gains,** the tempo by phase, the endings' scale and the
material terms need code in the normal build: an engine change of its own
with its own gate.

The predictions stand, with "both proofs" read as all four.

## DEFERRED — 2026-12-26, before the build; nothing of it was run

A review of the frozen surface, before anything was compiled, computed
what the tune can see
(`local/analysis/artifacts/e2-adversarial-2026-12-25/review-3.md`), and
the registration's author's own arithmetic agrees:

- **Each of the ten linear coordinates would read at about one standard
  error in 60,000 games.** All ten at one L7 are worth about 9 Elo; shared
  evenly that is 0.9 each; the perturbation averages half of L7 over 2,000
  iterations; 60,000 games carry 0.9 Elo of error. The checkpoint's test
  would stop the tune quiet about six times in ten with the whole 9 Elo
  there.
- **It would move the ten by about a quarter of L7,** worth +2 to +3 Elo,
  and the second line of the frozen use would then say that games find
  nothing along these directions. That would be false.
- **One match reads the ten's sum as well in 65 minutes.** The 11 hours
  are ten such matches.
- **The four material coordinates have no evidence left:** after the
  search the exchange is worth nothing in the middlegame over 27,000 games,
  and the minors' and the queen's offsets rest on the same static read.
- **The endings' scale is too small for a tune to see** and is better
  read alone at a gate.

So the tune is not run. Its `tune` build is made all the same, as the
instrument of RAR-E101: one binary against itself, one side at zeros. No
prediction above was exposed and none is calibrated.

**Retry trigger:** a best measured point along the direction (RAR-E101)
and the question of which families carry it, with at most five grouped
coordinates and a sum test frozen beside the single ones.

**2026-12-26, after RAR-E98 (−34.2 ± 5.2 Elo).** The retry trigger for the
linear directions cannot fire: there is no better point along them than
the port. By Amendment 1's own rule the ten would have been left out. The
`tune` build was not made; its code is kept as a patch,
`local/analysis/artifacts/e2-method-reads-2026-12-25/e99-tune-build.patch`.
