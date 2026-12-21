# RAR-E85 — The relational forms' static screen: six families that cost next to no time, read on cycle 1's corpus over the surface it leaves — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.9.4.1), before
  the instrument exists and before the corpus is extracted. Zero games, no
  engine code. The card is `analysis/e941_relational_forms_2026-12-20.md`,
  reviewed independently before this registration.
- **Kind:** a static screen. Evidence layer: held-out loss against game
  results. It chooses what is built and accepts no strength.
- Disposition: open — registered 2026-12-20; read after E.9.3's first cycle.
- **Research question:** does any of six relational families, fitted on game
  results as a correction to the surface cycle 1 leaves, predict held-out
  results better by enough to be worth building?
- **Hypothesis and competitors:** the card's. The leading competitor is that
  the existing terms hold most of what a pair table can say, so the nets are
  refits of old values.

## Conditions

- **Rows:** the corpus of E.9.3's first cycle, Syzygy-relabelled, train and
  validation; the rows the tuner's model uses. Its test split is not read.
- **Surface:** the values the head holds after cycle 1's gates: a landed
  vector, or the seeds when none landed. Every weight outside a read's
  control and family is held at it, in both arms.
- **Link:** K linear in the phase, fitted once at the surface on validation,
  held (RAR-E83).
- **The unit** is the game's start: folds, the least count and the bootstrap
  all draw starts.
- **Instrument:** the tuner's trace with each family's counts as further
  columns, and a screen driver in the tools. Its revision, the tuner's hash
  and `--verify` on train and validation are recorded before any read.

## The families and their controls

A control is the group of existing slots freed alone and again with the
family. Only slots the fitting manifest holds free and linear enter one.

| | Family | Cells a half | Control |
|---|---|---:|---|
| A | Two own pawns: file distance 0 to 2, both relative ranks, the left pawn's file folded | 348 | `pawn_connected`, `pawn_isolated`, `pawn_backward`, `pawn_doubled`, `psq_pawn_mg`, `psq_pawn_eg` |
| B | An own and an enemy pawn, the same index | 432 | `pawn_weak_lever`, `pawn_weak_unopposed`, `pawn_backward`, `passed_rank_mg`, `passed_rank_eg`, `psq_pawn_mg`, `psq_pawn_eg` |
| E | The knight's, bishop's and rook's mobility with both queens off | 38 | the eight `mobility_*` tables |
| F | `threat_by_minor` and `threat_by_rook` for a victim its side defends | 10 | `threat_by_minor_*`, `threat_by_rook_*`, `hanging`, `restricted_piece`, `threat_by_king` |
| G | The king's flank: squares attacked, attacked twice, defended, defended twice | 4 | `flank_attacks`, `pawnless_flank`, and the king danger's weights and constant |
| I | The man ahead of a passed pawn, by kind and colour and the pawn's rank 4 to 7 | 44 | `passed_rank_mg`, `passed_rank_eg`, `passed_free`, `passed_defended`, `passed_file` |

- E's tables are fitted with each piece's cells summing to zero by train-row
  count in each half; the chosen table feeds the king danger, through the
  trace's own derivative.
- A cell seen in fewer than 2,000 train rows or 1,000 starts stays at zero.

## The model and the statistic

- **Both arms** carry a free constant for White, a nuisance and never a slot,
  and the control with the grid's weakest prior.
- **The prior** on a family's cells pulls toward zero; its strength is chosen
  from 1e-11, 1e-10, 1e-9, 1e-8 and 1e-7 by the out-of-fold loss. A family
  at an edge of the grid is flagged.
- **Folds:** five, by the hash of the start.
- **A net** is the out-of-fold loss with the control freed alone, less the
  loss with the control and the family freed, on the train rows, in percent
  of the first. The validation net is reported beside it.
- **The bound** is the net less z standard deviations of a bootstrap over
  starts (2,000 resamples, seed 9485): z is 2.64 for a family, one-sided
  0.025 over the six, and 1.96 for the cluster.

## The rule, frozen

1. **Method gates, on the surface, before any family is read.** A failed
   gate returns the screen to research.
   - The model reproduces the tuner's own change of the played value when a
     control is moved: mean absolute error at most 0.25 units of the score,
     and the path (full, lazy, ending) changes on at most 1% of rows.
   - `king_protector` and `pawn_connected`, each removed from the surface and
     offered as a family, are recovered at 90% or more of their cost.
   - Family A with its counts permuted across rows reads a net under 0.002%
     in size, its bound not above zero, alone and over its control.
   - A duplicate of a control term reads a net under 0.001% in size.
   - Wherever the engine counts the same thing, the screen's counts equal
     the engine's on every row.
2. **A family passes** at a net of 0.025% or more with its bound above zero.
3. **The cluster.** The passing families are fitted together over the union
   of their controls. It is **admitted** at a joint net of 0.10% or more with
   its bound above zero, and when the fitted cluster also predicts RAR-E83's
   field rows better than the surface (above zero, the link fitted for
   each). *Why 0.10%:* the standing line (RAR-E72, RAR-E81).
4. **Admitted:** E.9.4.1 closes with a handoff to E.9.4.2 of the passing
   families and their tables. **Not admitted:** E.9.4 closes `NO_CHANGE`,
   E.9.4.2 and E.9.4.3 are dropped, and each passing family goes to Phase
   H's list with its table.
5. **Before any game of the built cluster** (E.9.4.3): the lazy exit's share
   with the cluster on, and the time line of the card (−0.9% of pooled nodes
   a second, one change, one more read).

**Stop rule:** one run, never repeated on the same rows and surface. No
family, cell, line or control is added after a net is seen. A defect of the
instrument is fixed, recorded, and the whole run repeated.

## PRE-REGISTERED PREDICTION (frozen 2026-12-20)

| Reading | Prediction |
|---|---|
| Every method gate passes | 0.7 |
| A passes; B; E; F; G; I | 0.6; 0.5; 0.35; 0.3; 0.4; 0.35 |
| Families passing | 3 of 6, 80% band 1 to 4 |
| The joint net of the passing families | +0.12%, 80% band +0.04 to +0.30 |
| A cluster is admitted | 0.5 |
| The gate, if a cluster is built | +2 Elo, 80% band −3 to +7; passes `[0,3]` 0.25 |

- *Basis:* Basilisk's nets on the same forms (pawn pairs by file the
  largest), its gate at +1.5 ± 3.1 for a dearer cluster, RAR-E81's flank
  signal, and RAR-E83's lesson that a static gain appears easily.
- *Most likely failure:* the nets shrink over a surface the cycle has just
  fitted, and the joint net lands under the line.
- *Expected Elo of the screen itself:* none.

## AMENDMENT 1 — 2026-12-21, before the instrument exists and before any read

Three shapes, settled with the implementer before any count is built.

- **A has 297 cells a half, not 348.** The table respects the file mirror: a
  pair and its mirror image share a cell. By file distance: 60 on one file,
  129 on neighbouring files, 108 two files apart. The 348 above folded the
  left pawn's file, which puts a pair and its mirror in different cells.
- **B has 612 cells a half, not 432,** for the same reason: the own pawn's
  file folded to a to d; the enemy pawn on the same file, or one or two
  files toward the centre or toward the edge; both ranks in the owner's
  view. That is 144, 252 and 216. Each side's pairs are counted in its own
  view.
- **I's eleven kinds** are the enemy's pawn, knight, bishop, rook, queen and
  king and the own knight, bishop, rook, queen and king. The port never
  counts a pawn with an own pawn ahead as passed, and counts one blocked by
  an enemy pawn in its supported-lever case. The term is added outside the
  passer's bonus and is not halved for a candidate.

Also fixed, as the registration left them open: F's defended victim is one
whose square its own side attacks; G's fourth count is the squares of the
flank and camp its side attacks twice.

The least count, the prior, the lines and the predictions stand. More cells
in A and B make the least count bind on more of them and change no line.

## AMENDMENT 2 — 2026-12-21, after the method gates ran on RAR-S149's rows and before any registered read

**Gate 1 is restated.** As registered it asked a mean absolute error of at
most 0.25 units between the model and the evaluator when a control is moved.
That line was Basilisk's, in its centipawns, and cannot hold here: the
evaluator truncates in the taper, the danger map and its divisions, so a
rounded, moved vector differs from the model by the changed remainders. On
RAR-S149's rows the instrument (`3161be3`) read 0.457 with family A's control
moved and 0.371 with E's, six rows and none on another path.

Gate 1 now asks what `--verify` asks at the seeds: **at the moved, rounded
vector every row's model value lies within that row's counted truncation
bound of the evaluator's, and at most 1% of rows take another path.** The
mean difference is printed and decides nothing. The model is the tuner's own,
so a comparison of the two would compare a thing with itself.

*What was seen when this was written:* gate 1's two values above; gates 2 to
5 passing on those rows (`king_protector` recovered at 105% and
`pawn_connected` at 117%, the refit beating the old values; the permuted and
the duplicated family reading nothing; the counts equal on every row); and,
from the implementer's unregistered timing runs on the same rows, family G
at +0.054% ± 0.0065 and family F at +0.011%. Those rows are not this
record's corpus. No family, cell, control, line or prediction changes.

## EXPOSURE NOTE — 2026-12-21, before the registered read

After amendment 2 the implementer's development run of all six families
reached the agent: RAR-S149's rows, the seeds as the surface, unregistered.
Nets out of fold, with the bound in brackets: A +0.056% (+0.032), B +0.051%
(+0.024), E +0.019% (+0.008), F +0.011% (+0.005), G +0.054% (+0.038), I
+0.012% (+0.003). On those rows A, B and G would pass and the other three
would not.

It is recorded because it was seen. The registered read is on cycle 1's
corpus over the surface the cycle leaves, with every family, line, control
and prediction as frozen above. The prediction table is scored as written,
against the registered read alone.
