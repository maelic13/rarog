# RAR-E101 — Further along the direction away from the static fit: the step at twice and three times L7's length, each 6,000 games on one tune build against its own zeros — not played: RAR-E98 read below zero (2026-12-26)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-26 by the agent (PLAN E2.2.3), while
  RAR-E98 was playing and before its result; two passing lines of its
  running count had been seen (after 40 and after about 420 of 6,000
  games) and nothing was taken from them. The matches are the agent's runs
  on the maintainer's word of 2026-12-25.
- **Why:** RAR-E98 reads one point, the port's weights moved by L7's
  length away from the static fit. If it gains, the line through RAR-E84's
  fits says a longer step gains more, until the line bends. A review
  before the build computed that RAR-E99's tune would read this direction
  no better in 60,000 games than one match does in 6,000, and would move
  along it by a quarter of L7's length. So the direction is searched by
  matches.
- **The instrument:** RAR-E99's `tune` build, `rarog-e99dir-tune.exe`, the
  same binary on both sides: one side at every step 0 (the release's
  values, `bench 13` 1,951,663), the other at an arm's steps through its
  options. Its four proofs (RAR-E99, Amendment 1) are made before any
  game.
- **Arms:**
  - **2:** the ten linear steps at −2000 and both tempo steps at −14: the
    port's weights less twice L7's difference.
  - **3:** the ten at −3000 and both tempo steps at −21.
- **Which arm plays, by RAR-E98's result (frozen before it):**
  - RAR-E98's estimate above zero: arm 2 plays.
  - Arm 3 plays if arm 2's estimate is at or above RAR-E98's.
  - RAR-E98's estimate at or below zero: no arm plays, and the direction
    is closed (−5 or less) or unsupported (between).
- **What goes to a gate:** the point with the highest estimate among
  RAR-E98's and the arms played; within 2 Elo the shorter step. It is
  baked into a PGO gate build and plays an SPRT `[0,3]`, capped at 10,000
  pairs, against a gate build of the base (`rarog-e2base-pext-pgo.exe`,
  `bench 13` 1,951,663), registered under its own number before its first
  game. That SPRT takes the place of RAR-E98's second read (its Amendment
  1).
- Disposition: withdrawn — 2026-12-26, not played: by its own rule no arm plays where RAR-E98's estimate is at or below zero, and it read −34.2 ± 5.2; the direction is closed.
- **Kind:** a strength question read at fixed lengths. It accepts nothing;
  the gate accepts.
- **Conditions:** each arm 6,000 games at `3+0.03`, one thread, Hash 64,
  the paired book, no adjudication, no tables, the pinned Colosseum CLI,
  seeds 2026122571 (arm 2) and 2026122572 (arm 3),
  `local/tools/results/rar-e101-arm2` and `-arm3`, on an idle host. About
  ±5.6 Elo each.
- **A caution on comparing.** RAR-E98 is a PGO gate build against the
  release; the arms are a tune build against itself. Both sides of an arm
  share one binary, so an arm's read is fair in itself, but an arm and
  RAR-E98 are not read under the same conditions. The gate settles it.

## Before each arm, zero games

`bench 13` under the arm's options (a fingerprint that they took) and
PLAN's explosion read under them; a finding is reported and does not stop
the arm.

## The four questions

- **Mechanism.** RAR-E98's.
- **Interactions.** A longer step sharpens threats and the king's danger
  further; the tree may grow: the explosion read.
- **Invariants.** The form is unchanged; every weight stays inside what
  the evaluation can take at three times the step (checked at four and at
  five times for RAR-E99's ranges).
- **Falsifier.** The arms.

## PRE-REGISTERED PREDICTION (frozen 2026-12-26, before RAR-E98's result)

80% bands.

| Reading | Prediction |
|---|---|
| Arm 2 plays | 0.65 |
| Arm 2, where it plays | +5 Elo [−7, +17] |
| Arm 3 plays | 0.3 |
| A point of this direction reaches H1 at its gate | 0.2 |

- *Basis:* RAR-E98's own prediction (+4, with 0.38 for +5 or more); the
  line says twice the gain at twice the step; every fit of this
  evaluation moved by anything but games has lost, which holds the centre
  down.
- *Most likely failure:* RAR-E98 reads near zero and nothing here plays.

**Stop rule:** at most two arms, each once. Nothing is added after a game
of an arm is seen.

## NOT PLAYED — 2026-12-26, by its own rule

RAR-E98 read −34.2 ± 5.2 Elo. Its estimate is at or below zero, so no arm
plays, and at −5 or less the direction is closed. No tune build was made
for it and no prediction but the first line was exposed: "arm 2 plays",
given 0.65, did not happen.

*Calibration.* The same error as RAR-E98's: the chance that the step away
from the fit would read above zero was put at two in three on a line
through points that all lay on the other side.
