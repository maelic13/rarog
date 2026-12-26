# RAR-E102 — A scale for endings where the side ahead has one to three pawns: four cells on the general scale factor, an SPRT against the base — REGISTERED 2026-12-26, before the candidate is built

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-26 by the agent (PLAN E2.2.3), after
  the read of played games below and before the candidate is compiled, run
  or read. The SPRT is the agent's run on the maintainer's word of
  2026-12-25; the maintainer may stop and resume it.
- **Why:** every change of this evaluation's weights by a static fit has
  lost, in both senses (RAR-E84, RAR-E92, RAR-E98). What a static read
  says the evaluation lacks, the search mostly supplies. One thing is
  still there after the search: where the side ahead has few pawns, a pawn
  of the engine's searched score is worth fewer points of the game than
  elsewhere. The present rule, `min(factor, 36 + 7 × pawns)`, is one line
  in the pawn count for every kind of ending. RAR-M106 saw the same from
  the other side: Rarog arrives in drawn endings a piece up twice as often
  as its sibling.
- **The read behind it** (zero games of its own;
  `local/analysis/artifacts/e2-method-reads-2026-12-25/e102-thin-read.md`,
  made by `e102_thin_read.py` beside it). Roots of games already played at
  `3+0.03` where the release's evaluation searched: seven matches of
  2026-12-25, and RAR-M103's games as a second sample. A root is kept
  where the general scale branch acts, found with the evaluator itself.
  The slope of the game's result on the searched score, against one
  reference, pieces equal with four pawns or more: **3.34 ± 0.04** (26,835
  roots of 8,388 games; second sample 3.27 ± 0.05).

  | The side ahead | Slope, first sample | Second sample | Cell, in 128ths |
  |---|---|---|---|
  | Pieces equal, 1 pawn | 1.79 ± 0.13 (1,724 roots of 712 games) | 1.93 ± 0.12 | **−59** |
  | Pieces equal, 2 pawns | 2.43 ± 0.06 (8,267 of 3,172) | 2.36 ± 0.07 | **−35** |
  | Pieces equal, 3 pawns | 2.93 ± 0.05 (11,487 of 5,216) | 2.91 ± 0.06 | **−16** |
  | Pieces not equal, 1 pawn | 2.64 ± 0.13 (5,690 of 2,015) | 2.14 ± 0.09 | **−27** |

  A cell is the class's slope over the reference, less one, in 128ths,
  from the first sample at phase 21 of 128 or less. Every cell is more
  than five of its errors from zero and the second sample agrees in sign.
- **Candidate:** on the general branch of the scale factor, the present
  rule's result times `(128 + cell) / 128`, the cell chosen by the pawns
  of the side ahead and by whether the pieces are equal, as the table.
  Elsewhere, and in every ending with a rule of its own, nothing changes.
  - **Where a cell acts,** by a rule frozen before the read: a cell whose
    slope is also under the reference by two of its errors at phase 22 to
    64, on 300 roots or more, acts at every phase, where the taper of the
    endgame half fades it. Three cells do (2.18 ± 0.20, 2.42 ± 0.10, 2.72 ±
    0.20). "Pieces equal, 1 pawn" has 47 roots there and acts only at
    phase 21 or less; one exchange across that bound steps the endgame
    half's share of the score from 0.556 to 0.300.
  - Four named constants beside the scale factor's code.
- **Baseline:** `rarog-e2base-pext-pgo.exe`, a PGO gate build of the
  branch's engine made the same night, `bench 13` 1,951,663, SHA-256
  `F3633158…0360519A`.
- **Binary:** a PGO `pext` build by `tools/build_test.py` from a commit of
  the candidate, its hash and bench recorded before the first game.
- Disposition: open — registered 2026-12-26, not played.
- **Kind:** a playing-strength gate. It claims strength, so it takes the
  default bracket.
- **The gate (frozen):** SPRT `[0,3]` nElo, the pinned Colosseum CLI,
  `3+0.03`, one thread, Hash 64, the paired book, no adjudication, no
  tables, capped at **40,000 pairs**,
  `local/tools/results/rar-e102-thin-endings`, on an idle host. **H1
  accepts the term. H0 rejects it. At the cap it is unresolved** and
  stays out.
- **The budget.** A gain of the size expected, about 1.5 Elo, is near the
  upper bound of the bracket; by RAR-M10 a true +4 nElo is accepted in
  about 47,000 games, and this may need the cap's 80,000, about 14 hours.
  The run is interrupted and resumed at its recorded seed as the machine
  allows; nothing is read from it between.

## Before the first game, zero games

`bench 13` of the candidate; PLAN's explosion read; the tests pinned to
the release's values that the term makes fail, named and left unedited
(they change only with an accepted term, in a commit of their own).

## What is known against it

- "Pieces not equal, 1 pawn" is the least settled cell: the samples ask
  for −27 and −44. It pools a minor up (−30 ± 7) with the exchange up (−19
  ± 10).
- "Pieces not equal, 2 pawns" is left out: the first sample asks for
  nothing, the second for −19 ± 4.
- A slope after the search also holds how the rest of each game was
  played, by engines without tables. A better slope is not Elo.

## The four questions

- **Mechanism.** With the scale lower, a side ahead keeps pawns on or
  avoids the exchange that leads into these endings, and a side behind
  heads for them. Evidence: the read. Against: the points above.
- **Interactions.** The search's margins read the scaled value. Moving
  between cells, by a pawn or a piece leaving, steps the value as the
  present rule's cells already do.
- **Invariants.** The general branch only; the same for both colours; a
  factor never above the present rule's.
- **Falsifier.** The SPRT.

## PRE-REGISTERED PREDICTION (frozen 2026-12-26)

80% bands.

| Reading | Prediction |
|---|---|
| The explosion read finds nothing | 0.8 |
| The term's true worth | +1.5 Elo [−1.5, +4.5] |
| The SPRT ends at H1 | 0.3 |
| At H0 | 0.3 |
| At the cap | 0.4 |

- *Basis:* the read, clear in three cells and repeated on a second
  sample; against it, every change of this evaluation made on evidence
  other than games has lost.
- *Most likely failure:* the cap, with a point estimate near +1.

**Stop rule:** the SPRT's bounds or its cap. Nothing is changed after a
game is seen.

## AMENDMENT 1 — 2026-12-26, the candidate as built, before its first game

`local/analysis/artifacts/e2-method-reads-2026-12-25/`: the recipe is
`rar-e102-thin-endings.patch`.

- **The build:** `rarog-thin4-pext-pgo.exe`, `bench 13` 2,215,054, SHA-256
  `94048890…74FB92F3`, a clean tree.
- **The explosion read: no finding.** Two positions cost over 10 million
  nodes against the base's one (the rule allows three more); the largest
  is 20.3 million against 10.0. Nodes to depth 12 ×1.025 in total, ×1.023
  by geometric mean.
- **Confined:** over about 178,000 positions no static value changes
  unless one side is in a cell. Format, lints and the comment check pass.
- **Tests that fail, left unedited:** three pinned to the release's
  values (`classical_parity`'s fixture rows, 1,607 of 6,151 differ; the
  two pinned-tree tests of the search), and in the `texel` build the
  test that every weight moves a fixture value, where three single-unit
  changes no longer show; that one needs new fixture positions if the
  term lands.
- **Three corrections to the registration's text.**
  1. The present rule adds a constant 3 after `min(factor, 36 + 7 ×
     pawns)`. The cells cut the `min` alone, as registered, and the 3 is
     added after; in effect they act as about −56, −34, −17 and −28.
  2. So the step at the bounded cell is 0.595 to 0.340 of the endgame
     half's share, not 0.556 to 0.300.
  3. Of the seven matches of the first sample, six are RAR-E84's and
     RAR-E88's of 2026-12-21; only RAR-E92's is of 2026-12-25.
- **The command** (seed 2026122581):
  `python tools/colosseum.py sprt tools/test_engines/rarog-thin4-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 2215054 --bench-b 1951663 --name-a thin4 --name-b e2base --max-pairs 40000 --seed 2026122581 --dir local/tools/results/rar-e102-thin-endings`;
  its dry run passed every check.

The gate and the predictions stand.
