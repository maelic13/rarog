# RAR-E86 — The relational cluster in games: five families' cells fitted with every present weight held, read as a dose against the seeds, then gated — REGISTERED 2026-12-21

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent (PLAN E.9.4.3), before
  the tuner can fit a cluster with an empty control, before any fit of the
  cells and before the engine carries them. The runs are the agent's, by the
  maintainer's delegation of 2026-12-20; the maintainer may stop any of them.
- **Baseline / candidates:** the base is the head E.9.4.2 leaves, the switch
  off, `bench 13` 1,951,663. Every candidate is that tree with the switch on
  and a fitted table baked, built from its own commit.
- **Binaries:** PGO `pext` builds by `tools/build_test.ps1`, `rustc 1.100.1`.
- Disposition: open — registered 2026-12-21; its fit waits for the tuner and its games for E.9.4.2's build.
- **Research question:** do the five families RAR-E85 admitted (two own
  pawns, an own and an enemy pawn, mobility with the queens off, the king's
  flank as counts, the man ahead of a passed pawn) make the engine stronger
  at `3+0.03` when their cells are fitted on game results and nothing else
  moves?
- **Hypothesis:** the forms hold strength the present surface cannot express,
  and cells fitted with the present weights held carry it into play.
  *Competing:* (1) RAR-E84's finding carries over: from seeds set by games,
  a step toward the results' optimum loses, and cells fitted alone take the
  travel the freed control took in the screen, in another form; (2) the
  strength is in one group, the pawn pairs or the piece terms, and the other
  dilutes it; (3) the code's time eats a small gain.

## What changes against the card's plan, and why

The card fitted the cells with their control freed under the weakest prior.
RAR-E85's read showed what that fit is: 281 existing slots moved by 131 units
root-mean-square, and the cells without that travel worse than the seeds on
the field's rows. RAR-E84 played such travel at three lengths and each lost.
So here **every present weight is held at the seeds and only cells are
free.** The screen's vector is not played.

## The fit

The tuner's cluster fit with an empty control, at the commit that adds it,
recorded with the binary's hash. Rows: `tools/texel/data/hce-v7-tb`, train
and validation; the test split is read by nothing here. Link: K linear in
the phase, fitted once at the seeds, held. Folds, the least count (2,000
train rows, 1,000 starts) and the bootstrap as in RAR-E85. E's tables keep
their zero sum by row count.

| Cell | Families free | Prior on the cells |
|---|---|---|
| C5 | A, B, E, G, I | each family's, chosen on the folds from RAR-E85's grid |
| C5s | A, B, E, G, I | each of C5's priors made 100 times stronger |
| CP | A, B | chosen on the folds |
| CQ | E, G, I | chosen on the folds |

Each table is rounded to integers. Once the engine carries the cells, each
rounded table is loaded into the real evaluator and `--verify` must pass on
train and validation with it.

## Before any game

1. **The field filter** (RAR-E83's rule 2): each cell against the seeds on
   RAR-E83's field rows, the link fitted for each. A cell that predicts them
   worse by 2 standard errors or more is not played. RAR-E84 showed that a
   pass says nothing about strength; a fail still drops a cell.
2. **Time** (the card's budget): pooled nodes a second, C5's build against
   the base, by PROCESS's method. A point estimate past −0.9% allows one
   change, the dearest family by the profile taken out and the cells fitted
   again, and one more read; past the line again, E.9.4 closes `NO_CHANGE`.
3. **Every candidate is built** from a commit of its baked table, and its
   `bench 13` recorded. No build runs once games have started.
4. **The explosion read** on RAR-R45's 280 positions, by the rule the
   maintainer accepted for this session on 2026-12-20: a finding is a
   position unfinished at depth 20 within 30 million nodes, or over three
   more positions than the seeds costing over 10 million nodes. A finding is
   recorded and reported to the maintainer and does not stop the games.
5. **The tree read** from the same searches, and the lazy exit's share in
   searches with the switch off and on (RAR-E85's rule 5): nodes to depth 12
   past ±5% in total or a geometric mean outside 0.95 to 1.05 flags a
   candidate, as does a move of the share by 2 points. A flag rejects
   nothing (PROCESS, *Evaluation change under a fitted search*, inside
   Phase E).

## The games (frozen)

Each through `tools/colosseum.ps1` on the pinned Colosseum CLI 0.6.0, one
thread, Hash 64, `3+0.03`, a 20 ms margin, 14 games at a time, the UHO book
in random order, no adjudication, no tables, `-ExpectBench` on both arms, the
base's binary as the base arm.

**A. The dose read.** C5, C5s, CP and CQ, in that order, each against the
base: a fixed match of **3,000 games** (seeds 2026122131 to 2026122134,
directories `local/tools/results/rar-e86-dose-<cell>`). A 95% interval is
about ±7 Elo. It decides only what is gated.

**B. What is gated.** The cell with the highest point estimate, if that
estimate is above zero. With none above zero nothing is gated.

**C. The gate.** That cell against the base: SPRT `[0,3]` nElo, normalized
pentanomial GSPRT, α = β = 0.05, cap **20,000 pairs** (seed 2026122140,
`local/tools/results/rar-e86-gate`). *Cap check (RAR-M10):* a true +4 Elo
reaches the upper bound in about 23,000 games, inside the cap. Bounds, cap,
book and adjudication never change after games.
- H1: the cell lands, its table baked and the switch on, as an engine commit.
- H0 or the cap: nothing lands. One gate; no second cell is gated.

**D. The longer control.** A landed cell against the base, 1,000 games at
`10+0.1` (`match-fixed-ltc.toml`, seed 2026122150). A negative read reopens
the landing for the maintainer.

**Uses.** A landed cell is the head E.9.5 starts from, with a scale for each
landed family on its surface. With nothing gated, or H0, E.9.4 closes
`NO_CHANGE`, the switch's code leaves the tree (PLAN, E.9.4.3), and the
families go to Phase H's list with their tables. The margin block is not
run on a failed gate: the card closed it, and a block is the maintainer's
to order.

**Stop rule:** each fit, each match and the gate once. No cell, prior, size
or line is added after a game is seen. A fault of the harness is handled by
PROCESS's *Harness* policy, by reference.

## PRE-REGISTERED PREDICTION (frozen 2026-12-21)

| Reading | Prediction, 80% band |
|---|---|
| Validation gain over the seeds, the cells alone: C5; CP; CQ | +0.5% [0.3, 0.9]; +0.3% [0.15, 0.6]; +0.2% [0.1, 0.4] |
| Each cell passes the field filter | 0.75 each |
| Nodes a second, C5 against the base | −0.4% [−1.0, 0.0]; inside the line 0.8 |
| The explosion read finds nothing in any cell | 0.85 |
| Dose read, Elo over the base: C5 | −4 [−14, +5] |
| C5s | −2 [−9, +5] |
| CP | −3 [−12, +5] |
| CQ | −1 [−9, +6] |
| A cell reads above zero and is gated | 0.55 |
| The gate, if played, reads H1 | 0.2 |
| A cell lands | 0.12, about +4 Elo if it does |

- *Basis:* RAR-E84, where a results fit of this evaluation lost at every
  length, the shortest by 10.8 ± 7.2; Basilisk's gate of such forms at
  +1.5 ± 3.1; RAR-E85's nets, which are real over a freed control and say
  nothing of the sign in play. With four cells near −3 each, one reads above
  zero by chance about half the time.
- *Most likely failure:* every cell reads within its ±7 of zero, the best is
  noise, and the gate ends at H0.
- *Evidence layers:* held-out loss chooses the priors and nothing else; the
  dose read chooses the gated cell; only the gate accepts.

## AMENDMENT 1 — 2026-12-21, while the first candidate is being built and before any timed read

**Time is read on game positions at a fixed budget.** *Before any game*,
item 2, says "by PROCESS's method", and the card named the two-step read of
`bench 13`. A cell's build searches another tree than the base, and by that
tool's own rule arms at different fingerprints are no speed read on a bench
to a fixed depth. The deciding read is therefore the runner's game-position
read (PROCESS, *Common commands*): two pools of four PGO builds, C5's and
the base's, on `tools/nps_positions_v1.jsonl`, 186,000 nodes a position from
a cold state, two cycles, one thread, Hash 64, seed 2026122135. The line
stays −0.9% on its point estimate, and the prediction stands. The bench read
is not run: nothing would use it.

*Seen when this was written:* C5's fit (validation gain +0.43%) and its
field filter (+0.370% ± 0.032, a pass). No build of a cell has run and no
speed has been read.

## AMENDMENT 2 — 2026-12-21, after C5's time read and before any other, and before any game

**What was seen.** C5's pool against the base's, by amendment 1's read:
**−2.22%** nodes a second (95% interval −2.54 to −1.89; the cycles agree
within 0.1%; on the 7 positions of 200 where both arms search the same tree
−1.8% ± 0.9). Past the line. The card's estimate was 0.3%; my prediction
−0.4% with a band to −1.0 is a miss in magnitude. Nothing else of a cell's
time is known, and no game has been played.

**What the registration left unsaid.** *Before any game*, item 2, prices C5
alone and closes E.9.4 on it, though CP and CQ are cells of their own with
their own code: a build whose cells of a family are zero carries none of
that family's code. Settled here, before any of their time is read:

1. **The line holds cell by cell.** A cell is played only if its own pool of
   four PGO builds reads inside −0.9% against the base by amendment 1's
   read. C5 is not played as it stands, nor C5s, which is the same code.
2. **CP and CQ are read next** (seeds 2026122136 and 2026122137). They are
   also the profile the card asks for: the family code is inlined into the
   evaluation, where a sampling profile cannot name it.
3. **The one change the card allows** is taken only if those reads say one
   family's removal can bring the five inside the line. Where they cannot
   name the family, builds of C5 with one family's cells zero are read the
   same way. The reduced cell and its stronger-prior twin are then fitted
   again, read once, and played only inside the line.
4. E.9.4 closes `NO_CHANGE` when no cell is inside the line, when none of
   those played reads above zero, or when the gate reads H0.

*Why this and not the card's letter:* the card had one cluster, and
"past the line again, `NO_CHANGE`" ended it. This registration made the pawn
pairs and the piece terms cells before any time was read; dropping a cell
that is inside the budget because another is not would discard a registered
candidate for no measured cause. The line itself, the cells, the games and
the gate are unchanged. It is written after C5's read, and says so.
