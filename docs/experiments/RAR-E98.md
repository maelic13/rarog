# RAR-E98 — A step against the static fit: the port's weights moved away from RAR-E84's shortest refit by its own length (2 × port − L7), 6,000 games against 2.9.0 — REGISTERED 2026-12-25, before the build

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.3), before
  the vector is made or built and before any game. The match is the agent's
  run on the maintainer's word of that day.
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
- Disposition: open — registered 2026-12-25, not played.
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
