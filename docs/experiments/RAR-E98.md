# RAR-E98 — A step against the static fit: the port's weights moved away from RAR-E84's shortest refit by its own length (2 × port − L7), 6,000 games against 2.9.0 — −34.2 ± 5.2 Elo: the port stands at a top along this direction (2026-12-26)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.3), before
  the vector is made or built and before any game. The match is the agent's
  run on the maintainer's word of that day.
- **The order, for the record.** The vector, its build and the two
  zero-game reads below were made by a helper while this registration was
  being written: the vector at 23:27, the build at 23:30, the commit of the
  registration at 23:30, the loss and the explosion read at 23:31. The
  author of the predictions had seen none of those readings when they were
  frozen, and no game had been played.
- **Why:** four static fits of the port's form stand on one line: the
  further a fit goes toward the best prediction of results, the more it
  loses (L7 −10.8 ± 7.2 at 0.43% less loss, L8 −13.3 ± 7.4 at 0.73%, Lb
  −21.7 ± 7.8 at 1.03%, RAR-E84; RAR-E92 −24.9 ± 7.9 at 1.37%). A line
  through the port fits them; a curve with its top at the port fits worse,
  since the shortest step already loses 11. If strength falls in a straight
  line toward the static optimum, the port is not at a top along that
  direction, and a step the other way gains. Nobody has tried one. The
  idea is an adversarial review's of the evaluation's plan
  (`local/analysis/artifacts/e2-adversarial-2026-12-25/review-2.md`).
- **Candidate:** every weight `2 × port − L7`, where L7 is RAR-E84's fit of
  the linear weights under its strongest prior
  (`local/tools/results/rar-e84-fit/L7`): the port's vector moved by L7's
  step, reversed. Whole numbers. A weight the evaluation cannot take
  mirrored (a divisor at zero, a value past its declared bound) is held at
  the nearest valid value and listed; every weight L7 did not move stays
  the port's.
- **Baseline:** the release 2.9.0,
  `D:\chess\engines\rarog\rarog-2.9.0-windows-x64-pext.exe`, SHA-256
  `EDD4076D…0A4AAEFA`.
- **Binary:** a PGO `pext` build by `tools/build_test.py` from a commit of
  the baked vector on this branch's engine source (`bench 13` 1,951,663),
  its hash and bench recorded before the match, its recipe a patch.
- Disposition: rejected — played 2026-12-26: −34.2 ± 5.2 Elo over 6,000 games, no fault, where L7's step toward the fit read −10.8 ± 7.2; by the frozen rule the port stands at a top along the static fits' direction and steps along it are closed in both senses.
- **Kind:** a strength question read at a fixed length. It accepts
  nothing: a gain goes to a second read and then to a registered gate.
- **Whose weights these are.** They derive from the port's values, so this
  is not the phase's route of weights fitted from zero (rule 4). It is the
  route the maintainer opened on 2026-12-25: an upgrade of the present
  form that gains is welcome and makes the engine less the donor's.
- **Conditions:** 6,000 games at `3+0.03`, one thread, Hash 64, the paired
  book, no adjudication, no tables, the pinned Colosseum CLI's automatic
  placement, seed 2026122541, `local/tools/results/rar-e98-mirror`, on an
  idle host. A 95% interval of about ±5.6 Elo.

## Before the match, zero games

- The candidate's loss on `hce-v7-tb`'s validation rows beside the port's
  and L7's: it should be worse than the port by about what L7 is better. A
  diagnostic; it ranks nothing.
- PLAN's explosion read, with nodes to depth 12 beside the port's. A
  finding is reported before the match and does not stop it.

## Use, frozen

- **+5 Elo or more:** a second read, 10,000 games on seed 2026122542. If
  the 16,000 games together keep the interval above zero, a gate is
  registered for it as a strength change and the maintainer is told.
- **−5 or less:** the port stands at a top, or on a ridge, along the
  static fits' direction. Steps along it are closed in both senses, and
  RAR-E99's coordinates of that kind are expected to read quiet.
- **Between:** not settled by this read; RAR-E99 lets games choose the
  step.

## The four questions

- **Mechanism.** The port's weights were set by games in another search at
  other controls. Nothing makes them best here, and the static fits give a
  direction along which strength moves by a known slope. Evidence: the
  four points above. Against: they come from one fit under different
  priors and need not lie along one direction, and a loss that flattens
  out near the port would fit the same points; then this step loses.
- **Interactions.** The search's margins were fitted to the port's values
  (RAR-S149); RAR-E95 shows that the pair's distance does not depend on
  that fit. The step sharpens what the static fit softened, the king's
  danger and material among it, so the tree may grow: the explosion read.
- **Invariants.** The form is unchanged; only weights move, inside their
  bounds.
- **Falsifier.** The match.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| The candidate's loss against the port's | 0.5% higher [0.3, 0.8] |
| The explosion read finds nothing | 0.6 |
| **The match** | **+4 Elo** [−7, +13] |
| +5 or more | 0.38 |
| −5 or less | 0.17 |

- *Basis:* the line predicts about +10; a curve peaking at the port about
  −4. The record of this evaluation's weights moved by anything but games
  is of losses only, which holds the centre down.
- *Most likely failure:* the read lands inside ±5 and settles nothing.

**Stop rule:** one match of 6,000 games; the second read only on the
first branch of the use. Nothing else is added after a game is seen.

## Before the match, as read — 2026-12-25

`local/analysis/artifacts/e2-method-reads-2026-12-25/`: `e98_mirror.py`
makes the vector, `rar-e98-mirror.patch` is the recipe.

- **The vector:** 460 of 990 weights moved, L7's 460; root mean square 2.5
  over the arm's 705, the largest 17; five changed sign; none clipped; no
  divisor, cap, factor or piece value among them. The largest:
  `passed_rank_eg[2]` 41 to 24, `pawn_weak_unopposed[1]` 27 to 43,
  `hanging[0]` 69 to 83.
- **The build:** `rarog-e98mirror-pext-pgo.exe`, `bench 13` 2,531,193,
  SHA-256 `851F13BD…C00E49A3`, a clean tree; the unpatched tree read
  1,951,663.
- **Loss on `hce-v7-tb`'s validation rows:** L7 0.489194 (0.428% under the
  port), the port 0.491298, the mirrored vector 0.495720, **0.900 ± 0.028%
  above the port**: twice L7's gain, and above the predicted band of 0.3 to
  0.8.
- **The explosion read: no finding.** No position unfinished, none over 10
  million nodes (the port has one); nodes to depth 12 ×1.034 in total and
  ×0.998 by geometric mean, to depth 16 ×1.050 and ×1.047.

## AMENDMENT 1 — 2026-12-26, while the match plays and before its result

What had been seen: two passing lines of the running count (after 40 and
after about 420 of 6,000 games), from which nothing was taken.

**The first branch of the use.** At +5 Elo or more the second read of
10,000 games is not played. In its place: RAR-E101 searches the direction
further by matches, and the point that reads highest plays an SPRT
`[0,3]`, capped at 10,000 pairs, against a gate build of the base. A fixed
read could only license a gate; the gate decides, and costs about what the
second read would have. The other two branches stand, with RAR-E101's rule
for an estimate above zero inside the middle one.

## RESULT — 2026-12-26: −34.2 ± 5.2 Elo; the port stands at a top along this direction

`local/tools/results/rar-e98-mirror`, manifest
`colosseum_match_rar-e98-mirror_20261225_234317.manifest.txt`; played
2026-12-25 23:43 to 2026-12-26 00:48.

- **The match: −34.2 ± 5.2 Elo** (nElo −58.6 ± 8.8) over 6,000 games:
  1,307 won, 2,797 drawn, 1,896 lost; pentanomial [103, 1010, 1309, 529,
  49]. No fault, no time loss. The host was 0.4% busy before the first
  game. Nodes a second 2.447M against 2.473M, depths alike in every
  fifth. While it played, this session edited files, made commits and ran
  the short document checkers; nothing else ran.
- **By the frozen use, −5 or less:** the port stands at a top along the
  static fits' direction, and steps along it are closed in both senses.
  RAR-E101 plays no arm.
- **Three points on one line through the port:** L7's step toward the fit
  −10.8 ± 7.2 (RAR-E84), the port 0, the same step away from the fit −34.2
  ± 5.2. A parabola through them has its top a quarter of L7's length
  toward the fit, 1.5 Elo above the port: nothing to take. The four fits
  that looked like a straight line all lay on one side.

### Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The candidate's loss against the port's | 0.5% higher [0.3, 0.8] | 0.900 ± 0.028%: above the band |
| The explosion read finds nothing | 0.6 | nothing found |
| The match | +4 Elo [−7, +13] | −34.2 ± 5.2: far below the band |
| +5 or more | 0.38 | no |
| −5 or less | 0.17 | yes |

*Calibration.* The centre came from a line drawn through four fits that
all lay on one side of the port, extrapolated through the one point that
mattered. The port's weights were set by games on a scale no fit here
approaches, and the record of this evaluation's weights moved by anything
but games was of losses only; that should have held the centre at or
below zero and the band far wider on the low side. The loss on the fit's
rows was misjudged too: it is not linear in the step, the mirror image
costs twice what the step gains.

**What follows.** No fit, step or tune of the present form's weights
along a static fit's direction is planned, in either sense. What the
evaluation can still gain is looked for in terms the search does not
already supply, read after the search (RAR-E102 is the first).
