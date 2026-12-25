# RAR-E97 — What a tune by games gives back to weights fitted on positions: RAR-E90's 58 evaluation coordinates tuned on RAR-E92's candidate, one rule 7c run, then the return over 3,000 games — REGISTERED 2026-12-25, before the tune build; WITHDRAWN 2026-12-25, never started

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.3, before
  tier 1), before the tune build and any reading. The tune and its return
  read are the agent's runs on the maintainer's word of that day; the
  maintainer may stop the tune at any checkpoint.
- **Why:** the evaluation's card sizes a finishing tune that must give
  back 15 to 25 Elo and plans it last, after every form. Whether a tune of
  evaluation constants can give anything back to statically fitted weights
  is unknown: the one such tune on record started from weights that games
  had already set and found nothing (RAR-E90, −0.9 ± 4.6). The question
  can be read now, on RAR-E92's candidate, with no form built. An
  adversarial review asked for it before the tiers
  (`local/analysis/artifacts/e2-adversarial-2026-12-25/review-1.md`).
- **Baseline:** RAR-E92's candidate (`analysis/arm_patches/rar-e92-neutral-fit.patch`
  on the engine source as at `a56803f`), 24.9 ± 7.9 Elo below 2.9.0.
- **Binary:** a `tune` build of it, pext without PGO; at its defaults
  `bench 13` must read **2,565,706**; its hash is recorded before any
  reading, and the tune and the return read use this one file.
- Disposition: withdrawn — 2026-12-25, never started: twelve of its 58 coordinates left the code after RAR-E90 and three have seeds a tune build cannot range, and a tune that starts 25 Elo below the release lands nowhere; RAR-E99, a tune from the port along the static fits' directions, takes its place.
- **Kind:** a tune that lands nowhere. It prices a method; the vector is
  not baked whatever it reads.
- **Surface (frozen): RAR-E90's 58 coordinates,** the names of its
  registration, each seeded at the candidate build's default, with
  RAR-E90's half-range about the new seed, clipped to the option's declared
  range, and RAR-E90's step rule. One thing differs from RAR-E90: the
  start. A coordinate whose seed sits on a declared bound is named and
  stays.
- **The run (frozen):** a wire read (every option accepted, `bench 13`
  moves at a seed plus and minus its step) and a smoke of 4 iterations
  read for faults only; then rule 7c's shape unchanged: `3+0.03`, 30 games
  an iteration on 15 slots, checkpoints at 2,000 iterations and every
  1,000, ceiling 6,000, the pinned Colosseum CLI, seed 2026122531,
  `local/tools/results/rar-e97-tune`. Quiet stops it and theta is that
  checkpoint's rounded centres; a centre at a rail with its z outward past
  the line stops it for a new registration.
- **The return read:** theta against the seeds on the tune build, 3,000
  games at `3+0.03`, seed 2026122532, `local/tools/results/rar-e97-return`.

## Use, frozen

- **+13 Elo or more:** a tune by games gives back half or more of what a
  static fit loses. The evaluation's forms go on, each fit followed by a
  tune of this kind, and the card's finishing tune is planned at this size.
- **Under +8:** no tune of this kind closes the gap. An evaluation fitted
  on positions and then tuned cannot meet the phase's budget by this
  route, and the maintainer is asked where the budget goes before any tier
  is built.
- **Between:** not settled; reported as read.

A true return of 20 reads under +13 about once in twenty-five; a true
return of 3 reads at +8 or more about once in ten.

## The four questions

- **Mechanism.** Games set the port's weights; a fit on positions moves
  them to where results are predicted best, which the search punishes. A
  tune by games moves along 58 directions back toward what plays. Evidence
  that the room is there: the 24.9 Elo itself. Evidence against: the
  directions are 58 and the difference between the two vectors is spread
  over 764 weights; a scale in two halves with the tempo spans under a
  tenth of it (the review's count).
- **Interactions.** No search coordinate is in the surface (PLAN's rule 2);
  the lazy gate is among the 58 and changes a node's cost, which the clock
  prices.
- **Invariants.** Each option inside its declared range; the explosion
  read under theta before the return read.
- **Falsifier.** The return read.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| Quiet at the first checkpoint | 0.4 |
| The tune's own read of its gain at the stop | +10 Elo [0, +20] |
| **The return read** | **+6 Elo** [−2, +14] |
| +13 or more | 0.12 |
| Under +8 | 0.6 |

- *Basis:* RAR-E90 at weights set by games (−0.9 ± 4.6, its own read
  +10.9 not borne out by RAR-E89's like case); here the start is 25 below,
  so there is room that RAR-E90 lacked.
- *Most likely failure:* the tune's own read is positive and the return
  read is not, as in RAR-E89.

**Stop rule:** one tune, one return read. Nothing is added after a game of
the return read is seen.

## WITHDRAWN 2026-12-25, never started

No build was read for it and no game was played, so no prediction above
was exposed and none is calibrated.

- **Its surface no longer exists as registered.** Twelve of RAR-E90's 58
  coordinates, the eleven family scales and the endgame half's scale, left
  the code after RAR-E90 closed, and three of the others have a seed of
  zero or below in the candidate (`EvComplexity0` −7, `EvComplexity3` −30,
  `EvPassedWeightOffset` 0), which a `tune` build cannot give a range.
  Forty-three would remain, none of them a scale.
- **Its question moved.** A tune that starts 25 Elo below the release
  lands nowhere whatever it returns. RAR-E95 then showed the search's fit
  is not what a static fit loses to, and the reads since found no loss on
  positions that sees it. RAR-E99 asks what a tune by games can do with
  the static fits from the port itself, where a gain can land.

**Retry trigger:** a set of weights fitted from zero that reads within 10
Elo of the release and is meant to ship; its finishing tune is then
registered on its own numbers.
