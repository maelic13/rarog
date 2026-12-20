# RAR-E81 — King safety as a bounded curve over ring and flank attacks: does it say more about results than the port's king danger, refitted with the same freedom? — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.8, the survey's
  F3), before any loss on either corpus was computed. Zero games, no engine
  code, minutes; nothing is timed.
- **Kind:** a static screen. Evidence layer: held-out loss against game
  results. It is not Elo, accepts nothing and lands nothing.
- Disposition: open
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
