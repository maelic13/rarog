# RAR-E99 — A tune from the port along the static fits' directions: games choose the sign and the size of each step — REGISTERED 2026-12-25, before the tune build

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
- Disposition: open — registered 2026-12-25, not started.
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
