# RAR-E105 — After the search, do the evaluation's own terms say more about the result weighed by context than added? A combiner over the term groups, read without games — both rules hold: +0.232 ± 0.009% of loss over the table held out, +0.110 ± 0.012% at `3+0.03` (2026-12-26)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-26 by the agent (PLAN E2.2.3), on
  the maintainer's word of the same day: this read is the leaf's last, and
  a combiner that passes it is built and gated. The tools are written; no
  row is extracted, nothing of it is built, fitted or read before this
  registration.
- **Why:** every form read on top of the searched score so far gives one
  value to one feature: the seven table families of RAR-E94, of which
  material pairs alone fires the leaf's trigger (RAR-E104, at its gate) and
  the other six add 0.03% of loss or less, and RAR-E102's scale. The
  evaluation adds its terms. Not read: whether the result depends on the
  terms together, mobility by the kings' danger, passed pawns by what is
  left on the board, beyond what the search already supplies.
- **The form read, a combiner.**
  - *Inputs,* 39 numbers of a position, all the evaluation's own, from its
    trace: the two halves, White less Black, of ten groups of its terms
    (material and placement, imbalance, pawns, king shelter, mobility,
    pieces, threats, passed pawns, space, the rest) and of the kings'
    penalties; each king's danger index; each side's counts of the five
    kinds; the two scale factors; the phase; the complexity the initiative
    reads; the side to move.
  - *One hidden layer* of 8, 16 or 32 units and one output in evaluation
    units, at most 1,312 weights. The value is the output less the output
    for the position with the colours exchanged, so a mirrored position
    gets the opposite value.
  - Zero where the engine plays a specialised ending or takes the lazy
    exit.
- **Rows.** Each a position with the score its search gave in play, turned
  back to evaluation units, and the game's result: among the plies scored
  within 1,000 centipawns, no mate score, the mover not in check.
  - *Fitted on:* the 620,000 self-play games behind `hce-v7` (8,000 nodes a
    move, an engine with the release's bench), four positions a game. A
    tenth of the games is held to choose the combiner's width and start.
  - *Read on:* the 360,000 games of
    `tools/texel/data/selfplay-290-n8000-unplayed-g360000` (the release's
    engine, 8,000 nodes a move, the openings of the book no earlier run
    played), four a game. No fit has read a position of them.
  - *At the gate's time control:* positions the release's engine searched
    in games at `3+0.03`, eight a game: the matches of RAR-E92, RAR-E98 and
    RAR-E102, RAR-M103's 20,000 games against Basilisk 1.13.0, and
    RAR-E104's games once its SPRT has ended.
- **The models,** each the cross-entropy of the game's result, errors by
  games.

  | Model | What is free |
  |---|---|
  | Score | The searched score's slope and a side-to-move term, by phase |
  | Table | Score, and RAR-E104's table of material pairs at its ridge |
  | Linear | Table, held, and a weight of its own for each group's half: 22 |
  | Combiner | Table, held, and the combiner |

  The table and the slopes are fitted first and held, so what the linear
  weights and the combiner gain is not material counted again and is, if
  anything, understated. Six combiners are fitted, three widths from two
  starts; the one with the least loss on the held tenth is read.
- **Tools and evidence:**
  `local/analysis/artifacts/e2-combiner-2026-12-26/`: `rows.py` (the
  positions), `groups/` (the evaluation's trace through the `texel`
  feature, built outside the tree; it fails unless the groups rebuild both
  halves of every row), `combine.py` (the fits and the doses; it fails
  unless the two tools agree on every row's phase and side to move),
  `run_read.py` (the whole read).
- Disposition: observation — read 2026-12-26: the terms taken together say more than added, +0.232 ± 0.009% of loss over the table held out and +0.110 ± 0.012% at `3+0.03`; the combiner goes to a build.
- **Kind:** an observation, zero games. It accepts nothing. Loss is not
  Elo.

## Use, frozen

The combiner goes to a build and a gate when both hold.

1. *At 8,000 nodes, on the games read:* its gain over the table is 0.1% of
   the table's loss or more, and more than two of its errors above zero.
   This is the leaf's trigger for a table family, taken over the table at
   its gate.
2. *At the gate's time control:* fitted on two of the `3+0.03` games in
   three, the multiple of the combiner those rows ask for is more than two
   of its errors above zero, and on the third game the combiner at that
   multiple gains over the table at its own multiple by more than two
   errors.

- **Both hold:** the combiner at that multiple is registered as a
  candidate before it is compiled, with the four questions, the form it
  takes in the engine and its cost a node, and goes by RAR-E103's veto to
  an SPRT `[0,3]` against the engine that then stands.
- **Either fails:** nothing is built. E2.2.3 has no further candidate and
  the phase closes on what RAR-E104 decides.
- The linear weights are read to say how much of a gain is the groups
  given new weights and how much their combination. They are no
  candidate.

## What is known against it

- RAR-E102's term was chosen by a read of this kind and lost its gate;
  RAR-E104's is at its gate and undecided at this registration.
- The multiple of a term fitted at 8,000 nodes falls with the depth of
  the search: RAR-E104's table is taken at 0.39 for `3+0.03`.
- The groups enter White less Black. What each side has of its own is
  seen for material, the danger index and the scale factor alone.
- A hidden layer cannot be listed as a table can: what it says is read
  from its values on positions, not from its weights.
- It costs time at every whole evaluation, which a table computed once a
  material does not; a gate would pay that.
- The games read share their book with the games fitted on, opening for
  opening different.

## PRE-REGISTERED PREDICTION (frozen 2026-12-26)

80% bands, in percent of the loss it is taken over.

| Reading | Prediction |
|---|---|
| The table over the score, on the games read (RAR-E104 read +0.384 ± 0.017 on other rows) | +0.38 [+0.33, +0.43] |
| The linear weights over the table | +0.02 [0.00, +0.06] |
| The combiner over the table | +0.06 [+0.02, +0.14] |
| Rule 1 holds | 0.2 |
| The combiner gains over the linear weights by more than two errors | 0.6 |
| Rule 2 holds, should rule 1 | 0.6 |
| The combiner goes to a build | 0.12 |
| The table's multiple on the `3+0.03` rows (RAR-E104: 0.386 ± 0.023) | 0.39 [0.33, 0.45] |

- *Basis:* six families of single features added 0.03% or less each to
  the searched score; the one that added more is material, which the
  table here already holds.
- *Most likely failure:* the combiner gains a few hundredths of a percent,
  under the trigger.

**Stop rule:** six fits, one choice among them on the held tenth, one read
of the games held out and one of the `3+0.03` rows. Nothing is changed
after a held-out row is read. A defect one of the tools' own checks finds
is repaired and named in the result.

**The command:**
`python local/analysis/artifacts/e2-combiner-2026-12-26/run_read.py`, on an
idle host after RAR-E104's SPRT has ended.

## RESULT — 2026-12-26: both rules hold, the combiner goes to a build

`local/analysis/artifacts/e2-combiner-2026-12-26/`: `fit.log`, `dose.log`,
`model/`; one run, no defect found by the tools' own checks.

- **Rows.** Fitted on 2,443,633 positions of 613,311 games, a tenth of the
  games held to choose; read on 1,419,131 positions of 356,173 games, the
  whole evaluation played on 1,337,392 of them, the lazy exit on 55,999
  and a specialised ending on 25,740. The groups rebuild both halves of
  every row.
- **Chosen:** 32 wide, the second start. On the held tenth the six read
  0.40547 and 0.40549 (8 wide), 0.40537 and 0.40525 (16), 0.40518 and
  0.40513 (32), the table 0.40615 and the linear weights 0.40595.
- **On the games held out,** in percent of the loss each is taken over:

  | Reading | Gain | Errors from zero |
  |---|---|---|
  | The table over the score | +0.360 ± 0.012 | 29.4 |
  | The linear weights over the table | +0.028 ± 0.003 | 8.6 |
  | **The combiner over the table** | **+0.232 ± 0.009** | 26.7 |
  | The combiner over the linear weights | +0.204 ± 0.008 | 25.6 |

  **Rule 1 holds.** The combiner's value is 30.4 units in mean size where
  it plays, over 67.5 on a tenth of the rows.
- **At `3+0.03`:** 652,778 positions of 81,604 games. The rows ask for
  0.498 ± 0.015 of the table and **0.445 ± 0.014 of the combiner**. On the
  third of the games held out the table at its multiple gains +0.108 ±
  0.011% over the score, and the combiner at its multiple **+0.110 ±
  0.012%** over that, 9.6 errors; the whole combiner reads worse than
  none, −0.159%. **Rule 2 holds.**
- **A check added after the read** (`link_check.py`, `link-check.log`;
  it could speak against the combiner, not for it). The registered models
  give the searched score one slope by phase, so a gain could be the shape
  of that link and nothing about the position. With the score given ten
  odd functions of itself by phase, the link gains +0.356% over the score,
  the table +0.330% over the link, and the combiner as fitted, at a
  multiple of 0.994, +0.219 ± 0.009% over both. With the static value
  given the same functions (+0.023%), the combiner still gains +0.190 ±
  0.008%. So the gain is neither the link's shape nor a function of the
  static value alone.
- **Disposition:** an observation. By the frozen use the combiner is
  registered as a candidate before it is compiled.

## Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The table over the score | +0.38 [+0.33, +0.43] | +0.360 |
| The linear weights over the table | +0.02 [0.00, +0.06] | +0.028 |
| The combiner over the table | +0.06 [+0.02, +0.14] | **+0.232**, above the band |
| Rule 1 holds | 0.2 | it holds |
| The combiner over the linear weights by more than two errors | 0.6 | yes, 25.6 |
| Rule 2 holds, should rule 1 | 0.6 | it holds |
| The combiner goes to a build | 0.12 | it does |
| The table's multiple on the `3+0.03` rows | 0.39 [0.33, 0.45] | 0.498 ± 0.015, above the band |

- **The miss is in magnitude, and its cause is the basis.** Six families
  of single features adding 0.03% or less were taken to say that little
  is left after the search. They say that about features taken one at a
  time; the terms taken together hold four times what the forecast gave
  them, and nearly all of it is their combination, not new weights.
- The table's multiple was forecast from RAR-E104's rows. These differ:
  eight positions a game, the mover not in check, and RAR-E104's own
  39,322 games among them. The band belonged to other rows.
- **What the read does not say.** Loss is not Elo: the table gains
  +0.108% on these `3+0.03` rows and read level in 39,322 games.
