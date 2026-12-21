# RAR-E86 — The relational cluster in games: five families' cells fitted with every present weight held, read as a dose against the seeds, then gated — REGISTERED 2026-12-21; READ 2026-12-21: every cell past the time line, no game played

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent (PLAN E.9.4.3), before
  the tuner can fit a cluster with an empty control, before any fit of the
  cells and before the engine carries them. The runs are the agent's, by the
  maintainer's delegation of 2026-12-20; the maintainer may stop any of them.
- **Baseline / candidates:** the base is the head E.9.4.2 leaves, the switch
  off, `bench 13` 1,951,663. Every candidate is that tree with the switch on
  and a fitted table baked, built from its own commit.
- **Binaries:** PGO `pext` builds by `tools/build_test.ps1`, `rustc 1.100.1`.
- Disposition: no-change — read 2026-12-21, no game played: the four cells pass the field filter, the parity check, the explosion read and the tree read, and every cell is past the time line of −0.9% nodes a second, before the one change allowed (C5 −2.22%, CP −2.14%, CQ −1.88%) and after it (C5 −2.54%, CP −1.05%, CQ −1.55%), so by the frozen rule none is played.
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

## RESULT 1 — the fit and the reads before any game (2026-12-21): every cell is past the time line

No game has been played. Evidence layers: held-out loss for the fit and the
field filter; node counts for the explosion and tree reads; nodes a second
for the time.

**The fit.** The tuner at `8eaefab` (`--screen-cluster --held`, SHA-256
`196B8F4A…3DD998`), on `hce-v7-tb`, every present weight at the seeds.

| Cell | Gain out of fold, bound | Validation gain | Priors | Cells free, held | Field rows |
|---|---|---|---|---|---|
| C5 | +0.406%, +0.385 | **+0.428%** | A 1e-11, B 1e-10, E 1e-10, G 1e-8, I 1e-11 | 1,552, 438 | +0.370% ± 0.032 |
| C5s | +0.354%, +0.338 | **+0.351%** | each times 100 | 1,552, 438 | +0.302% ± 0.023 |
| CP | +0.249%, +0.229 | **+0.265%** | A 1e-11, B 1e-10 | 1,396, 422 | +0.254% ± 0.029 |
| CQ | +0.173%, +0.164 | **+0.181%** | E 1e-10, G 1e-8, I 1e-11 | 156, 16 | +0.123% ± 0.014 |

A's and I's priors sit at the grid's weak edge. A prior 100 times stronger
costs C5 an eighth of its gain: C5s is not a much shorter step.
**The field filter passes all four.** CQ reads −0.106% ± 0.023 on the
field's rows with 45 pawns of material or more, and gains below.

**The builds.** The base is the head with the switch off, built at `11f8bca`
(`rarog-e94base-pext-pgo.exe`, `DB439C84…`, `bench 13` 1,951,663). The
switch is the cargo feature `relational` (E.9.4.2). Each cell's rounded table
is baked in a throwaway worktree at that commit and built with the feature:

| Cell | Binary | `bench 13` | Tree to depth 12: total, geometric mean | Over 10 million nodes |
|---|---|---:|---|---:|
| base | `DB439C84…` | 1,951,663 | | 1 |
| C5 | `91C79588…` | 2,724,338 | ×0.971, ×0.958 | 1 |
| C5s | `1E6B69E0…` | 2,237,259 | ×0.964, ×0.990 | 1 |
| CP | `F04FDE2A…` | 1,817,918 | ×0.997, ×0.951 | 1 |
| CQ | `09CF6A26…` | 2,104,007 | ×0.990, ×0.977 | 0 |

- **Parity:** the tuner of each candidate's own tree rebuilds every row of
  train and validation within its bound with the table baked; the rows reach
  594 of A's 594 cell slots, 1,176 of B's 1,224, all of E's 76 and G's 8,
  and 84 of I's 88.
- **The explosion read: no finding in any cell.** Nothing unfinished at
  depth 20, and no cell has more positions over 10 million nodes than the
  base.
- **The tree read flags no cell.** The bench's larger counts do not carry to
  the 280 positions.
- **The lazy exit's share** on `bench 13`, counted in `diag` builds
  (`11f8bca`): 7.84% of 931,409 evaluations on the base, 7.46% of 1,145,632
  on C5. Under the 2-point line.

**Time** (amendments 1 and 2): the base's pool against each cell's, four PGO
builds an arm, 200 game positions at 186,000 nodes from a cold state, two
cycles, the host quiet: at most 1.6% mean load outside the run, with one
burst to 36% in the first cycle of the zero-cell read, whose two cycles
agree within 0.1%.

| Arm against the base | Nodes a second | 95% interval | Positions on another tree |
|---|---|---|---:|
| C5 | **−2.22%** | −2.54 to −1.89 | 193 |
| CP | **−2.14%** | −2.62 to −1.66 | 183 |
| CQ | **−1.88%** | −2.22 to −1.54 | 194 |
| The feature on, every cell zero (read after the three) | **−1.25%** | −1.64 to −0.86 | 0 |

- **Every cell is past the line of −0.9%.** By amendment 2 none is played
  as built, and no family's removal brings the five inside: each half alone
  is past it.
- **The halves do not add.** The pawn pairs alone and the piece terms alone
  each cost about 2 points, and all five cost 2.2. The last row says why:
  a build with the feature on and every cell at zero, which searches the
  base's own tree on all 200 positions, already pays 1.25 points. The
  families' own code is the rest, 0.6 to 1.0 a cell by difference, each
  difference uncertain by about 0.5.
- **The instrument, checked after the three reads:** two of RAR-E84's
  candidates, the same code as their base with other constants, read −0.55%
  and −0.48% on the same read, one build an arm, which is one build's
  offset. A changed evaluation alone does not move this read by 2 points.
- *Not shown:* where the zero-cell build pays. The cell tables sit in the
  weight list, and the compiler orders its fields; that is the first
  suspect and no more.

**Calibration so far.** The three validation gains are inside their bands
(+0.43, +0.26 and +0.18 against +0.5, +0.3 and +0.2). All four cells pass
the field filter (0.75 each). The explosion read finds nothing (0.85). The
time is a miss in magnitude: −2.22% against −0.4% with a band to −1.0, and
"inside the line" was given 0.8. *Which assumption failed:* that the cost is
the families' counted lookups. More than half of it is paid with no cell
set.

**Artifacts.** `local/tools/results/rar-e86-fit/` (each cell's
`cluster-held.txt`, cells and rounded table);
`local/analysis/artifacts/e93-cycle1-2026-12-20/` (`fit_e86.ps1`,
`cand_e86.ps1`, `nps_e86.ps1`, `nps_cell_e86.ps1`, `nps_null_e86.ps1`,
`nps_zero_e86.ps1`, their `e86.*` logs, the pools `e86-pool-*` and the reads
`e86-nps*`).

## AMENDMENT 3 — 2026-12-21, after every time read above, before any game and before the engine changes

**The one change is the implementation's.** The card allows one change
before the time line closes the leaf, and names it as the dearest family
taken out. The reads name no family: the feature's presence costs more than
any family's code. So the one change is a rework of the feature's form,
handed to the implementer on 2026-12-21, with these lines:

1. The off build keeps its instructions and `bench 13` 1,951,663, so the
   base and its pool stand.
2. Each cell is built again from the same rounded table. No cell is fitted
   again, since no table changes. A rebuilt cell must reproduce its
   `bench 13` above; the explosion, tree and parity reads then stand, the
   trees being the same.
3. Each rebuilt cell's pool is read once by amendment 1's read (seeds
   2026122161 to 2026122164; C5s is C5's code and is read with it). A cell
   inside −0.9% is played, in the registered order.
4. No fix, or every cell past the line again: E.9.4 closes `NO_CHANGE`. No
   further change is made.

The cells, the line, the games and the gate are unchanged.

## RESULT 2 — the one change and the second time read (2026-12-21): every cell past the line again, no game

**The change.** The implementer's rework, `6a40fcd` and `fc5ebec`: the cells
have their own table, a family whose cells are all zero compiles to no code,
and each cell's two halves are read in one load. *The cause it removes:* the
tables sat in the weight list and were read at a run-time index, so no
family could fold away and every relational build ran all five. Checked by
the agent on plain builds with `tools/diag/code_compare.py`: the off build
at `11f8bca` against the off build at `fc5ebec`, and that against a
relational build with every cell zero, each **the same instructions**, and
`bench 13` 1,951,663 on all three. The base and its pool stand.

**The cells again.** Built at `fc5ebec` from the same rounded tables, each
reproduces its `bench 13` of RESULT 1 (2,724,338, 2,237,259, 1,817,918 and
2,104,007) and passes the parity check, so the trees and the reads made on
them stand. Binaries `2C5DF13B…` (C5), `7481AD6F…` (C5s), `2FD4A074…` (CP),
`C1CC7DCB…` (CQ).

**The second time read**, amendment 1's, each cell's new pool against the
base's:

| Cell | Before the change | After it | 95% interval |
|---|---|---|---|
| C5 | −2.22% | **−2.54%** | −3.26 to −1.82 |
| CP | −2.14% | **−1.05%** | −1.54 to −0.56 |
| CQ | −1.88% | **−1.55%** | −1.99 to −1.11 |

C5's second cycle ran while the agent's own session answered the maintainer
(load outside the run up to 67%, both arms 0.8% lower); its two cycles read
−2.47% and −2.60%.

**By the frozen rule (amendment 3, item 4)** every cell is past the line
again. **No cell is played**, no dose read, gate or longer read exists, and
no further change is made. The engine is unchanged.

**What the reads support.**
- The form's cost is gone: a cell no longer pays for the families it does
  not hold, and the halves now add, 1.05 and 1.55 against 2.54 for all five.
- **The families' own code costs about 2.5% of the node.** The card priced
  the five at 0.3%. At the 2 Elo a percent this control has measured three
  times, that is about 5 Elo for C5, 2 for the pawn pairs and 3 for the
  piece terms, owed before the cells' values earn anything; an inference,
  not a measurement.
- CP is the nearest, and its interval holds the line. The rule reads the
  point estimate, which is past it.
- *Not explained:* before the change a build with every cell zero ran the
  same five families' code and read −1.25%, half of what C5 reads with its
  values in.
- **Whether these cells gain in games is not known.** The time line decided
  before any game could.

**Calibration.** The time: −0.4% predicted with a band to −1.0, and −2.5%,
−1.05% and −1.55% read; a miss in magnitude on every cell, and the band's
0.8 for "inside the line" was wrong. The dose read's and the gate's
predictions are not scored: nothing was played.

**Postmortem.** *What was believed:* the card priced each pair table at
0.2 ns, from a pawn-table miss every 35 nodes, and a mobility table chosen
once an evaluation at nothing. *What was wrong:* the pairs visit 30 to 40
pawn pairs a side on each miss, and the piece terms add a branch and loads
inside the piece loop on a node already bound by memory. *The amendments:*
2 and 3 were written after the first time read. They kept the registered
cells and the one change the card allows, and changed nothing the games
would have been judged by; with or without them no game was owed.

**Lesson, conditional.** A static screen admits a form by its loss alone and
its time is known only once it is built. A form's time is to be read on a
build of its code before its registration prices it: forms chosen for
costing next to nothing, priced at 0.9 ns together, cost about eight times
that, nearly three times their budget.

**Retry trigger** (ledger, section 9): a relational family again only with a
build already read inside −0.9% against the head, as its own registration.
The pawn pairs are nearest at −1.05%. The values would then be fitted by
games, on E.9.5's surface or after it, not by a static fit (RAR-E84).

**Artifacts.** As RESULT 1's, and the second builds' `e86.cand.*r.*` logs,
pools `e86-pool-{c5r,cpr,cqr}`, reads `e86-nps-{c5r,cpr,cqr}` and the
instruction comparison in `e86-compare/`. The candidates' commits lived in
throwaway worktrees and are not kept; each table's bytes are, and
`tools/texel/bake_params.py --cells` rebuilds a candidate from one.
