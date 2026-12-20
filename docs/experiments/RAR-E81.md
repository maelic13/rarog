# RAR-E81 — King safety as a bounded curve over ring and flank attacks: does it say more about results than the port's king danger, refitted with the same freedom? — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.8, the survey's
  F3), before any loss on either corpus was computed. Zero games, no engine
  code, minutes; nothing is timed.
- **Kind:** a static screen. Evidence layer: held-out loss against game
  results. It is not Elo, accepts nothing and lands nothing.
- Disposition: observation — read 2026-12-20: the survey's inputs as 14 plain
  linear terms gain **+0.140% ± 0.012** of held-out loss over the refitted
  control, at the line, and go to E.9.4.1 as a family; the bounded curve
  gains +0.015% ± 0.005 and is carried nowhere.
- **Research question:** the survey of 2026-12-16 found an engine that adds up
  simple inputs about the king (the squares of its two rings attacked by each
  kind of man, the flank's squares attacked and defended once and twice,
  shelter and storm) and passes the sum through a bounded S-curve, for +9.6
  over its own earlier form. Rarog plays Stockfish 11's danger: other inputs,
  squared, with no upper bound. Does either half of that idea, the inputs or
  the curve, carry something Rarog's form lacks?
- **What it is for:** whether E.9 takes a second king-safety form into its
  joint fit (E.9.1, E.9.2) or extra king inputs into its linear terms
  (E.9.4.1). Both cost sessions. A miss closes F3.
- **Hypothesis:** the curve caps what a very large danger can claim, and the
  rings see pressure before a check exists.
  *Competing:* (1) any form gains once it is fitted on results, so a gain over
  the unfitted port says nothing (RAR-E73: a refit of Rarog's old index gained
  on its corpus and moved away from the donor's signal); (2) the inputs gain
  because they count active pieces, which a linear term can do; (3) the
  donor's signal sits in its safe checks and attacker weights (RAR-E72), which
  the survey's inputs do not hold.

## The comparison

Every position keeps the port's value but for the danger penalty, which is
taken out and replaced by the arm's, tapered by the port's own phase and
endgame scale. The slope from score to result is free and linear in the
phase, and the tempo free, in every arm.

| Arm | Map | Inputs | Own parameters |
|---|---|---|---:|
| **Control:** `square, port` | the port's: squared in the middlegame half, linear in the endgame half, none below zero (the port's own starts at 100) | the port's 18 | 20 |
| `square, port + linear` | the same | the port's, and 14 of the survey's as plain linear terms | 48 |
| `curve, port` | a bounded S-curve, its height and offset by half | the port's 18 | 22 |
| `square, union` | the control's | the port's and the survey's, 32 | 34 |
| `curve, survey` | the S-curve | the survey's 15, the port's shelter among them | 19 |
| `curve, union` | the S-curve | all 32 | 36 |

`square, survey` is fitted and reported and decides nothing. The survey's form
is written from its description in `analysis/hce_field_survey_2026-12-16.md`:
its source is AGPL, was not opened for this and gives no code and no constant.

- **The control is the point:** the port's own form refitted on the same rows
  by the same method. This answers competing explanation (1). The port as it
  is, its slope and tempo alone fitted, is reported beside it. The linear arm
  answers (2).
- **Fit:** cross-entropy by L-BFGS, three starts an arm, the best by the
  fitting half's loss.

## Inputs

- **Deciding corpus:** RAR-S149's 60,000 games at `3+0.03`
  (`local/tools/results/rar-s149-fit/games.pgn`, `2E9BD206…CA5F83`). Both sides play
  today's evaluation; only search constants differ. Rows by RAR-E74's filter
  (from ply 16, the side to move not in check, the move played neither a
  capture nor a promotion), at most 16 a game drawn by a seed: 957,743, of
  which 874,424 reach the king term (`8711B58C…5D59BE`).
- **Split:** pairs with an even number fit (436,676 rows), odd ones report
  (437,748 rows, 15,000 pairs). Each pair has its own opening and the halves
  share none.
- **Second corpus,** where the opponent's evaluation is another: RAR-M99's
  6,000 games at `3+0.03`, 85,251 rows (`34AC76A2…65E2E9`). Nothing is fitted on it.
- **Instrument:** `local/analysis/artifacts/e8king-2026-12-20/` (ignored):
  `instrument.py` `9AB500E4…EBEAF0` on a throwaway worktree of `4d556c5`, whose king
  term writes out its inputs; `rows.py` `3719C89D…740431`, `fit.py` `3D47CD67…176D46`,
  `wires.py` `E2CCFB91…EE6C0C`.

**Wires, read before this registration, no loss shown:** the port's value is
rebuilt exactly on every row of both corpora, and its danger to 1.25 of its
units, the integer divisions; a colour flip swaps the two kings' inputs and
negates the value on 9,874 positions; 71,818 ring counts of pawns and knights
equal python-chess's; the gradients equal finite differences to 1e-4; the three
starts of every arm end within 1e-7 of one another; every game replays to its
result.

**What the read can see.** On another run's 6,000 games with made-up results,
drawn from a known king term: from a true square every other arm reads at or
below the control, and from a true curve `curve, port` reads +0.077% ± 0.022.

## The rule, frozen

A gain is the control's held-out loss less the arm's, in percent of the
control's, with a standard error from 1,000 resamples of pairs.

1. **The line:** +0.10% at 4 standard errors or more, on all the deciding
   corpus's report rows; and above zero on the second corpus. *Why 0.10%:* it
   is about the least static gain that has paid in games. RAR-E61's cycle cut
   the loss by 0.10% and read +6.7 ± 3.7 Elo; Basilisk's cut of 0.057% read
   −0.5 ± 1.9 (a prior). It is RAR-E72's line too.
2. **No arm reaches it:** F3 closes and goes to no later step.
3. **One or more do:** the cheapest is carried, in the table's order, unless a
   dearer one that also reaches it beats it by another 0.10% at 4 standard
   errors. `square, port + linear` goes to E.9.4.1 as a family of linear terms;
   any other to E.9.1 and E.9.2 as a candidate form of the joint fit. Nothing
   is built in E.8, and only a gate accepts.
4. The bands by phase and the second corpus's sizes are reported and decide
   nothing more.

**Stop rule:** one run. No arm, input, filter or line is added after a loss is
seen. A defect of the script is fixed, recorded, and the whole run repeated.

## PRE-REGISTERED PREDICTION (frozen 2026-12-20)

| Reading | Prediction, 80% band |
|---|---|
| The refitted control under the port as it is | 0.15% [0.05, 0.40] |
| `square, port + linear` | +0.07% [+0.02, +0.15] |
| `curve, port` | +0.01% [−0.02, +0.05] |
| `square, union` | +0.05% [+0.01, +0.12] |
| `curve, survey` | −0.10% [−0.30, +0.03] |
| `curve, union` | +0.06% [+0.01, +0.14] |
| An arm is carried | 0.22; one with the curve, 0.10 |

- *Basis:* the survey's inputs overlap the port's and lack safe checks, the
  donor's largest input (RAR-E72); what they add is mostly activity; and the
  port's square seldom runs far, since the king it describes is soon lost.
- *Most likely failure:* the linear terms pass the line because they mend
  Stockfish's game-tuned weights toward this corpus, and not because of the
  king.

## RESULT — read 2026-12-20: the linear terms reach the line, the curve does not

Run from the registration commit `3d8f7c1` with `fit.py` at its registered
hash, both commands at exit 0. The fit was suspended for two hours while the
maintainer used the PC and went on from where it stood; a suspended process
computes nothing, so the numbers are those of one unbroken run. The three
starts of every arm ended within 1.4e-8 of one another.

The deciding corpus's report half (`own.json` `DE9286A8…105090`) is 437,748 rows
in 15,000 pairs, the control's loss 0.527652; the second corpus
(`other.json` `38BFC78B…FBC063`) is 85,251 rows in 3,000 pairs.

| Arm over the control | Deciding corpus | SE from zero | Second corpus |
|---|---:|---:|---:|
| `square, port + linear` | **+0.140% ± 0.012** | +11.5 | +0.152% ± 0.032 |
| `curve, port` | +0.015% ± 0.005 | +2.9 | +0.042% ± 0.014 |
| `square, union` | +0.053% ± 0.010 | +5.6 | +0.097% ± 0.024 |
| `curve, survey` | −0.349% ± 0.021 | −16.6 | −0.252% ± 0.060 |
| `curve, union` | +0.062% ± 0.010 | +6.0 | +0.125% ± 0.027 |
| `square, survey`, decides nothing | −0.362% ± 0.021 | −17.2 | −0.268% ± 0.059 |

**The frozen use:** one arm reaches the line, `square, port + linear`, and it
is above zero on the second corpus. **Use 3: the 14 survey inputs go to
E.9.4.1 as a family of linear terms. No form with the curve is carried, and no
other form of king danger goes to E.9.1 or E.9.2.** Nothing is built in E.8.

The deciding gain was computed again by separate code (`recheck.py`
`9ED62AC8…099757`, written after the read, no arm added): +0.1404% ± 0.0125
and +0.1516% ± 0.0318, the errors analytic over pairs.

**By phase** the linear arm gains alike: +0.158% ± 0.026 at phase 96 and over,
+0.163% ± 0.025 from 32 to 95, +0.125% ± 0.016 under 32.

**The refitted control** is 0.380% under the port as it is, more than any arm
adds over it. Results on these games put the port's own 18 king weights far
from where they stand: the constant goes from 37 to 563, the knight defender
from −100 to −4, the blockers from +98 to −39. Whether a static fit may move
them is E.9.1's question, its joint-fit candidate. RAR-E73's warning stands
beside the number: a refit of the old index gained on its own corpus and moved
away from the donor's signal.

**What the read says about the idea**

- *The curve adds next to nothing:* +0.015% on the port's inputs, +0.009% ±
  0.004 on the union. A bound on very large dangers is not what the port lacks.
- *The survey's inputs do not replace the port's:* alone they lose 0.35%. They
  hold no safe checks, the donor's largest input (RAR-E72).
- *They help most outside the square:* +0.053% inside it, +0.140% as plain
  linear terms, which have twice the values to fit.

**What it does not show**

- The linear terms are not king-attack bonuses. Seven of the eight values for a
  piece's attack on the inner ring are negative (a rook's −70 in the middlegame
  half), beside a danger whose constant rose to 1,136 and whose flank defence
  went from the control's −10 to −43. They correct the refitted square and
  cannot be set beside the port's weights as they stand.
- Only the king term was refitted. Mobility, threats and the piece-square
  tables held the port's values, so the family may stand in for weights E.9.3
  will move. The failure the registration named as likeliest is therefore not
  excluded, and both corpora are Rarog's games.
- The gain is held-out loss. It is not Elo, and the terms' time is not priced.

**For E.9.4.1:** the family's kill read is the same 14 inputs as linear terms
over the surface E.9.3's first cycle leaves, with the king danger free beside
them, inside the card's nanosecond budget.

## PREDICTION CALIBRATION

| Reading | Predicted, 80% band | Read | |
|---|---|---:|---|
| The refitted control under the port as it is | 0.15% [0.05, 0.40] | 0.380% | inside, near the top |
| `square, port + linear` | +0.07% [+0.02, +0.15] | +0.140% | inside, near the top |
| `curve, port` | +0.01% [−0.02, +0.05] | +0.015% | inside |
| `square, union` | +0.05% [+0.01, +0.12] | +0.053% | inside |
| `curve, survey` | −0.10% [−0.30, +0.03] | −0.349% | **outside, worse** |
| `curve, union` | +0.06% [+0.01, +0.14] | +0.062% | inside |
| An arm is carried; one with the curve | 0.22; 0.10 | yes; no | |

Five of six bands held. The miss is the survey's inputs alone: the cost of
doing without the port's inputs was put three times too low. The carried arm
was given about one chance in five, so linear terms were undervalued.

**Retry trigger for the curve:** none on the port's form. It returns only if a
later fit leaves a residual at large king dangers, where a bound would act.
