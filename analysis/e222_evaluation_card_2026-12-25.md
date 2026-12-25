# E2.2.2 — The evaluation's card: families in table forms of Rarog's own, fitted from zero

Written 2026-12-25 on the branch `e2-own-forms`. Zero games. No evaluation
code changes with this card. It follows `analysis/e20_card_2026-12-24.md`,
section 6, PLAN's step E2.2 and Phase E2's rules: the terms and their
forms are chosen anew, a form of the donor's stays where it is essential
and is named as kept (rule 7), the weights are fitted on Rarog's own games
from a start that holds no donor value (rule 4), and the source is judged
as original enough, not at any cost (rule 8). The maintainer ruled on
2026-12-25 that the forms are built whatever the choice of target reads.

**What it freezes:** the families and each one's form as a shape; the
test a form passes before it is built; what stays the port's and is
named; how the forms are built beside the port, fitted and read, and
where the rewrite stops; the finishing tune's size; a prediction. As for
the search (`analysis/e231_search_card_2026-12-25.md`), a form's last
detail (what indexes a cell, its ranges and caps, mirroring, the side of
view) is fixed in a **form note** in the commit that adds it, written
against the code and reviewed before its fit.

Two drafts were reviewed against the source and the evidence the same
day (`local/analysis/artifacts/e222-eval-card-2026-12-25/review-1.md`: 15
false statements, 12 gaps, 15 ambiguities; `review-2.md`: 9 new false
statements and 3 gaps in the second). This is the text after both. The
largest changes: the drafts' tables for pawns, the king, threats and
pieces could not say what the port's families say, so this card defines
only the three families of tiers 1 and 2 and gives the others as
candidates, each to be defined by its note and to pass a test before it
is built; the rewrite has a stopping rule in place of "all nine
families"; and the ladder is read against the right reference.

## 1. What was read

Three reads were made for this card, each zero games. They are recorded
as RAR-E94 (the first two) and RAR-M106, and none had a prediction frozen.
Evidence: `local/analysis/artifacts/e222-eval-card-2026-12-25/`
(`map-results.md`, `ladder-results.md`, `facts-evaluation.md`) and
`local/analysis/artifacts/e222-conversion-2026-12-25/`.

### 1.1 Where the present evaluation misjudges

On the 194,444 held-out rows of the fit's corpus (`hce-v7-tb`, positions
of the port's own 640,000 games), the evaluation's predicted result
against the game's result, repeated on 600,000 train rows:

- **Material is under-weighted against the rest.** At equal material the
  side the evaluation favours scores 1.6 points of percentage less than
  predicted; a side one or two pawn units up scores 1.7 and 2.5 more.
- **The exchange is under-rated:** the side with a rook for a minor scores
  3.0 points more than predicted (3.1 on the second sample).
- **It is over-confident in piece endings** (its favourite 0.5 to 1.1
  points short in minor, rook, queen, and rook-and-minor endings) and
  under-confident in pawn endings (0.8 over). In the band of phase 9 to
  16 its prediction is about 13% too sharp: a link linear in the phase
  does not fit the middle.
- **Tempo should depend on the phase:** about 16 to 20 search units more
  than the present 19 above phase 8, and nothing more in endings.
- **Simple added terms explain little.** Thirty-five plain features fitted
  to the results on top of the evaluation win back 0.002 to 0.004 nats a
  row of its loss of 0.4667.

### 1.2 How far forms fitted from zero get

A ladder: each rung adds one family of table forms to those below it and
is fitted from zero as a logistic regression on the game's result, on 1.2
million train rows, read on the held-out rows (cross-entropy, nats a row,
errors by bootstrap over games). The present evaluation through its link
reads 0.46670 ± 0.00172 on the same rows.

| Rung | Weights | Held-out loss | Gain over the rung below | Of the way from rung 2 to the present evaluation |
|---|---|---|---|---|
| 1 material | 12 | 0.51220 | | |
| 2 placement, one table a piece | 748 | 0.49256 | 0.01964 ± 0.00061 | 0% |
| 3 placement with offsets from both kings | 5,452 | 0.48445 | 0.00812 ± 0.00037 | 31% |
| 4 material pairs | 6,648 | 0.47946 | 0.00498 ± 0.00026 | 51% |
| 5 pawn neighbourhoods | 7,906 | 0.47563 | 0.00383 ± 0.00029 | 65% |
| 6 passed pawns | 8,740 | 0.47221 | 0.00342 ± 0.00020 | 79% |
| 7 mobility | 8,872 | 0.47085 | 0.00136 ± 0.00016 | 84% |
| 8 king pressure | 8,920 | 0.47033 | 0.00053 ± 0.00008 | 86% |
| 9 threats | 9,144 | 0.46805 | 0.00228 ± 0.00016 | 95% |
| 10 scale by kind of ending | 9,151 | 0.46719 | 0.00086 ± 0.00011 | 98% |

- **Simple tables fitted from zero reach the loss of the present
  evaluation with its game-tuned weights:** rung 10 is 0.00049 ± 0.00057
  from it, not told from zero.
- **They do not reach the port's own forms fitted the same way.** RAR-E92
  fitted the port's forms from zero and read a loss 1.37% below the
  present evaluation's, on the tuner's rows. If that carries to these rows
  (an inference: the two row sets and losses differ), the ladder's tables
  stand about 1.4% of loss behind the reference of section 5. The ladder's
  pawn, king, threat and piece tables are simpler than what the port's
  families express, which section 3 answers.
- *Of four ways to let placement know where the kings are,* offsets from
  both kings carried most from zero (0.00812 over one table a piece;
  tables by both kings' zones 0.00472; by whether the opponent has a queen
  0.00222; by the own king's wing nothing). On top of the present
  evaluation, beyond what refitting one table a piece gains there, the
  offsets add 0.00103 ± 0.00019 and the queen split 0.00027 ± 0.00012.
  PLAN's lead for a split by the opponent's queen is read by this: it
  helps, by a quarter of what the offsets do. Whether the corpus fills its
  queenless cells was not read.
- *On top of the present evaluation* each family gains less than from
  zero (offsets 0.00355, material pairs 0.00247, pawn neighbourhoods
  0.00143, passed pawns 0.00142, threats 0.00099, mobility 0.00042, king
  pressure 0.00011), and side to move with material alone gain 0.00102:
  much of each is the present weights refitted to results.
- **Loss is not Elo here.** The port's own form refitted lowered its loss
  by 1.37% and lost 24.9 ± 7.9 Elo (RAR-E92). The ladder orders what is
  built and judges nothing.

### 1.3 The endings a piece up that were not won

PLAN's lead (RAR-M103, RAR-M105) dissolves into two things, neither a form
for this card. The record's counts reproduce exactly (526 of 6,196 for
Rarog and 248 of 5,114 for Basilisk 1.13.0).

- **Thrown wins are few.** By the six-man tables, read at each failed
  game's first table position, Rarog gave away 27 won endings of its 526
  failures and Basilisk 10 of 248; two thirds of both engines' failures
  were drawn when the tables first saw them. Winning every one would have
  added about 0.5 Elo in that match (inferred, not measured). Rarog's 27
  throwing moves were made with 104 to 301 ms on the clock: a lead for the
  clock, untested.
- **Rarog arrives in dead endings a piece up twice as often:** rook and
  minor against rook without pawns 141 times against Basilisk's 67. Both
  engines score those endings alike, about +0.7. Why Rarog goes there more
  is not shown, and games that never reach six men (119 of the 526) are
  out of the tables' sight.

### 1.4 What PLAN asked of this card and it did not do

- *Each candidate timed on a build first* (RAR-E86): no form is built, so
  the timing moves to each tier, before its fit (section 4).
- *The shape each term's value should take:* a table assumes none; the
  question fell away with the choice of tables.
- *Candidates ranked by what each explains for the time it costs:* ranked
  by loss only (1.2); the time is the tiers' to read.

## 2. The present evaluation, as read

A fact sheet from the source, by one reader, nothing built or run
(`facts-evaluation.md`).

- **990 numbers:** 764 that RAR-E92 fitted by the tuner's Newton step, 32
  one at a time, 12 set, and 182 that are the form (among them the 168 of
  the specialised endings).
- **By family:** piece-square tables 416; mobility 132; shelter and storm
  61; material and imbalance 57; threats 34; pieces 28; king danger 27;
  passed pawns 26; pawns 20; initiative 9; scale factors 5; space 3;
  tempo 1.
- **All ten value endings and all twelve scaling rules came with the
  port.** Built here are the bitbase for king and pawn against king and
  the level of the corner table (RAR-E82). E2.0's card says "Rarog's own
  drives kept"; the present code shows no such drive (why was not traced).
- **It costs 22.7% of the search's time,** 79 ns a node (RAR-P82): the
  attack maps 8.7%, the king 2.9%, threats 1.7%, passed pawns 1.5%. A
  percent of speed is about 2 Elo at `3+0.03`.
- **The tuner's Newton step is dense.** Its largest fit on record freed
  about 1,840 weights (RAR-E85); by its own arithmetic 5,000 free weights
  need about 13 GB and 10,000 about 51 GB. It has a first-order path that
  no registered fit has used.
- The standing contract that the classical evaluation changes only by a
  registered unit holds; each tier below is registered before its fit.

## 3. The families

**The shape.** A family's own form is a table: a cell for each state of
what the family looks at, the cell's weight in two halves blended by the
phase. A family of that shape is linear in its weights, and the tuner
fits it exactly. The ideas stay: a pawn can be isolated, a king exposed.
What changes is that the port names each idea, gives it a term and adds
the terms, where a table gives a weight to each *state*, the ideas
together, and so also holds how they combine.

**The test a form passes before it is built: it can say what the port's
family says.** The form's cells are fitted by least squares to the
port's family's own contribution on the train rows, the two halves
apart, and the fit is read on the validation rows. A form is not built
if it explains less than 95% of the variance of that contribution, or
less than 80% of any one term of the family on the rows where that term
is active (a term active in 2,000 rows or more): its note adds the state
it lacks, or the family keeps the port's form and is named. The cells
are then fitted from zero on results like every other weight; the test
only shows that the table is not a poorer language than the terms it
replaces. **The family's note fixes the test's target before its figure
is read:** which of the trace's slots are the family, and what stands
for it where the trace does not hold the family apart (the danger index
is traced as one penalty that mixes in mobility and shelter; some of
the passed pawn's terms are traced as constants). A family whose target
cannot be written is not replaced. The test needs a tool that the tools'
sub-step writes.

**Defined here** are F1, F2 and F9, the families of tiers 1 and 2: each
can say what it replaces by construction (F1 holds a table by square;
a table by two counts holds any quadratic of them). **F3 to F8 are
candidates:** the row gives the direction, the family's note defines the
form when its tier is reached, and two reviews showed that the rows as
written do not yet say every term of the port's (the danger index's
attackers by kind and checks by kind, a pawn's lever, an outpost's rank,
the squares a threat restricts). Their weights are not counted until a
note has defined them; a joint table of every state named for F4 alone
would be tens of thousands of cells, so a note also chooses which states
combine and which add.

| # | Family | What a cell is indexed by (the note fixes ranges, caps, mirroring) | The port's numbers it stands for | Weights, about |
|---|---|---|---|---|
| F1 | Material and placement | for each kind of man: its square; its offset in files and ranks from its own king; its offset from the enemy king; seen from its owner's side, not mirrored left to right | the piece-square tables; for pawns, shelter and storm once F6 is own too | 5,400 |
| F2 | Material pairs | a pair of kinds of men and their two counts, own with own and own with the opponent's, pieces counted to 2 and pawns to 8; kept in the material table | the imbalance's two forms, the bishop pair | 1,200 |
| F3 | Pawn states (candidate) | for each pawn: its rank; how many pawns support it; whether it stands beside one; whether its neighbouring files hold a pawn of its own at all, and one that can still come up beside it; whether an enemy pawn blocks it, opposes it, attacks it or attacks its stop square; whether it is doubled; kept in the pawn table | isolated, backward, doubled, connected, lever and weak-unopposed terms | by its note |
| F4 | Passed pawns (candidate) | rank; the state of the path ahead; whether a pawn supports it; whether a rook or queen stands behind it; each king's distance to the squares ahead | the rank table and its formulas of kings and path | by its note |
| F5 | Mobility (candidate) | kind of piece and the number of squares it attacks that hold no man of its own and that no enemy pawn attacks | the port's tables, whose shape this keeps: kept as an idea, with an area of Rarog's definition | 130 |
| F6 | King pressure (candidate) | the enemy men that attack the squares beside the king, by kind; the safe checks they have, by kind; the squares there that only the king defends; the own pawns before the king | the danger index and its square; with F1's pawn offsets, shelter and storm | by its note |
| F7 | Threats (candidate) | kind of attacker; kind of victim; whether the victim is defended; the threats a pawn's push or a safe move would make; whose move it is | the threat rows, the hanging and restricted men, the threats by push and on the queen | by its note |
| F8 | Men and pawns (candidate) | kind of man and its rank; whether a pawn supports it; whether an enemy pawn can still attack it; whether a pawn stands before it; for a bishop the own pawns on its colour; for a rook its file's state and whether it is shut in by its king | outposts, the minor behind a pawn, the bishop's pawns, rooks on files, the trapped rook | by its note |
| F9 | Tempo and scale | tempo in two halves; a factor on the endgame half by kind of ending (pawn, minor, rook, queen, rook and minor, opposite bishops alone, other) and by how many pawns the stronger side has | the tempo; the scale factors and their pawn count; the initiative; space | 15 |

F9's factors multiply, so they are not of the shape above: they are
fitted one at a time on the evaluator's own loss, as RAR-E92 fitted the
port's.

**Kept, and named** (rule 7): the phase and its taper; the set values of
the men, which stay in the score and in the phase, the material rules
and the endings that read them, F1's tables being fitted around them as
RAR-E92's were; the lazy exit; the pawnless draw rule and factor; the
ten value endings and twelve scaling rules; the bitbase, which is
Rarog's own. Of a kept form, the weights RAR-E92 fitted are fitted again
in every tier from its neutral start, and the numbers it left as the
form stay: they say what the terms are, or answer positions that few
rows of the fit reach, and they are the donor's. Rule 4's "no donor
value" is therefore true of every fitted weight and not of the kept
forms' numbers, as RAR-E92 said of its own candidate. **Leaving with no
successor:** the initiative and the space term, unless a tier's read
asks for them back.

**Every term of the port's is either named by a family's note as said by
its table, kept and named, or named as leaving.** The review listed the
terms the draft left unsaid (among them the reachable outpost, the king
protector, the long-diagonal bishop, the rook on the queen's file, the
weak queen, the passed pawn's file and free path, the pawnless flank, the
king's distance to its pawns); each family's note goes through the fact
sheet's list for its family and places every one.

## 4. How the forms are built and fitted (E2.2.3)

**Its first sub-step is the tools,** before any form: the baker writes a
table declared as a repeated value; the fit's driver passes an optimiser's
option only to the steps that take it; the tuner's first-order path is
proved (below); the flags reach the neutral start, the link, the
verification and the grid; the cell floor works in a fit and not only in
the screen; and the tests that count weights and options, the sensitivity
test (a weight of a form that is switched off moves no value) and a new
test of the invariants for mixtures are brought along.

- **Beside the port, by family.** Each family has a flag among the
  evaluation's constants, port or own. The normal build folds the flags;
  the tuner's build reads them at run time, so one tuner serves every
  mixture, and the trace gives each form its slots. With every flag at
  port the values are the release's: `tests/classical_parity.rs` passes
  and `bench 13` reads 1,951,663. Where a port's family reads what another
  family computes (the danger index reads the mobility maps and the
  shelter), the port's computation stays as long as any port family reads
  it. Shelter and storm go with F6's flag.
- **F1's sums are kept by the board** as the placement sums are: a move
  updates the mover's two offsets, and a king's move rebuilds the sum of
  every man's offset from that king.
- **The optimiser.** Tier 1 alone frees about 6,200 weights (F1's 5,400
  beside the port's other families), past the 1,840 the Newton step has
  carried. The tuner's first-order path is proved on RAR-E92's
  known-answer rows against the Newton step on the port's form: its
  vector's loss within 0.01% of the Newton step's and RAR-E92's checks all
  passing. If it does not pass, F1's offsets are cut to a window around
  each king small enough for the Newton step on this machine, and the
  window and what the ladder says it costs are stated before the fit.
- **The fit** is RAR-E92's in every other respect: `hce-v7-tb`'s train
  and validation rows, the link fitted with the port's weights and held,
  every weight of every own family from zero, the port's families (where
  a tier still has them) from RAR-E92's neutral start, the best prior on
  validation. A cell seen in fewer than 2,000 train rows or 1,000 games
  stays at zero (RAR-E85's floor).
- **What it is fitted to** is the games' results. This card plans no
  other target. PLAN lets a score of Rarog's own be blended in only if
  its dose read wins; if that is tried it is registered apart, with its
  score and its rule, at tier 1, the first with thousands of cells.
- **Speed.** Each tier's build is timed against the port's by PROCESS's
  speed read before its fit is priced (RAR-E86), with every own weight at
  a small placeholder that is not zero, and again on the fitted build,
  whose values move the lazy exit and the tree. A tier more than 3%
  slower than the port before its fit goes back to its note.

## 5. How it is read, and where it stops

**The reference is RAR-E92's candidate,** the port's forms fitted from
zero by the same method, 24.9 ± 7.9 Elo below 2.9.0. A tier that matches
it has lost nothing by its forms. The method's own cost is the finishing
tune's and the gate's to settle. PLAN's E2.2.3 asked for each tier's dose
read against the port; it is against the reference, which isolates the
forms from the method, and against 2.9.0 once, at the tier the rewrite
stops on.

**Tiers, cumulative.** Tier `k` is a mixture in which the families of
tiers 1 to `k` are own, except any sent back, and the rest the port's,
every weight fitted again.

| Tier | Families that turn own | Why here |
|---|---|---|
| 1 | F1 | the largest step on the ladder, the form that adds most on top of the port's, and 42% of the port's numbers |
| 2 | F2, F9 | where the first read found material, the exchange, the tempo and the endings' scale wanting |
| 3 | F7 | of the small tables, the largest gain on top of the present evaluation |
| 4 | F3, F4 | the pawn table's two |
| 5 | F8 | men and pawns |
| 6 | F6, F5; the initiative and space leave | the king, the family where a table has most to prove |

**Each tier's reads:** the test of section 3 for its families; its loss
on the validation rows beside the reference's and the port's; its speed;
PLAN's explosion read; its agreement with Stockfish 10, 11 and 16
hand-crafted at depth 1 and at 200,000 nodes on RAR-M104's panel; then
3,000 games against the reference at `3+0.03`, RAR-E92's conditions.

**Rules, frozen.** `R(k)` is tier `k`'s Elo against the reference, and
`R(0)` is 0.

- A tier read accepts nothing. It orders and explains.
- A tier is *flagged* when `R(k) − R(k−1)` is −12 or below, or `R(k)` is
  −20 or below. Two 3,000-game reads against one reference differ with a
  95% interval of about ±11, so a tier that changes nothing is flagged
  about once in fifty, and a true loss of 12 half the time.
- A flagged tier of one family sends that family back to the port's form
  for every later tier, named as kept. A flagged tier of two is *read
  apart* first: two mixtures, each the last tier not flagged with one of
  the two, each fitted and played; the family whose mixture is at or
  below the flag's line goes back, both if both are, and if neither is,
  both stay and the tier stands as read.
- After a send-back the next tier is measured from the last tier that
  was not flagged, not from the flagged one.
- Rule 3 of the phase stands: nothing is accepted a family at a time. A
  flag only takes out a family whose cost shows alone at 12 Elo, which
  the whole's gate could not attribute.
- A tier whose mean agreement at 200,000 nodes is more than a point above
  the reference's 62.67% is treated as flagged. (This card's own rule;
  RAR-E92 read the agreement and had none.)

**Where the rewrite stops.** At the first tier, from tier 2 on, that is
not flagged and at which the engine is inside the unrelated range by
RAR-M104's rule in all six cells of the two zero-game arms, the 100 ms
arm is read too and the result is brought to the maintainer with the
source's state by family. Rule 8 is theirs to apply: the later tiers are
built if they judge the evaluation not yet original enough, each on its
note, a flagged one going back as above. The families not reached keep
the port's forms, with fitted weights that never were the donor's, and
are named. PLAN's goal says the evaluation is "rewritten whole"; this
card reads it under rules 7 and 8 and leaves the stop to the maintainer,
and PLAN's step is reworded to say so. E2.5 reads all nine cells.

**The finishing tune's size** (PLAN asks for it before a form is built).
One scale for each family's two halves, own or kept, and the tempo's,
about twenty coordinates, on the fitted evaluation the rewrite stopped
on: one run by PLAN's rule 7c at `3+0.03`, 30 games an iteration, stopped
when quiet, ceiling 6,000 iterations, the scales in 1/1024 over a quarter
either way. Its registration fixes the step and how a scale enters the
code; its return is read as PROCESS reads a tune, the fitted scales
against their seeds on the tune's build. RAR-E90, the one tune of
evaluation constants on record, read −0.9 ± 4.6 on weights already set
by games and left a smaller step untested. To reach the phase's budget
the tune must give back what the stop tier lacks: 15 to 20 Elo if that
tier stands where RAR-E92's candidate does, more if it stands below.
Nothing on record shows a tune returning that; the size is what the
budget needs, not what is expected.

## 6. The four questions, and readiness

- **Mechanism.** No strength is claimed. The claim is rule 1's: forms of
  Rarog's own that do not lose to the same method on the port's forms.
  What says it can hold: a table that can say what the port's family says
  (section 3's test) and is fitted the same way has no reason to be
  weaker, and the offsets from the kings add loss on top of the port's
  forms. What says it may not: every static fit here has lowered the loss
  and lost games, and cells fitted on few rows are where that would show.
- **Competing explanations of a tier that loses:** the form is a poorer
  language (the test of section 3 is there to rule it out beforehand);
  its many cells are fitted on noise (the cell floor and the prior; shown
  by a loss that is better on train and worse on validation); it is
  slower (the speed read); the search's margins meet values they were not
  fitted to (the scale is held by the link; PLAN's prior 7 puts a refit's
  return at about 6 Elo, and RAR-E89 read about 1.7 on a like fit).
- **Interactions.** Families overlap (alone on the ladder their gains sum
  to 0.034, stacked to 0.025), so a family's worth is read in a tier.
  Tiers 1 to 5 carry both F1's pawn offsets and the port's shelter and
  storm. The lazy exit reads the size of the value and stays the port's.
- **Invariants.** With every flag at port, the release's values. For any
  mixture: the evaluation is symmetric under a change of colours, reads
  no clock, allocates nothing, and the trace rebuilds every row within its
  truncations at the fitted vector.
- **Falsifier and stop rule.** A tier's flag. For the method of table
  forms: tier 1 flagged returns this card to research before tier 2, since
  F1 is the form the evidence favours most. Three families sent back end
  the rewrite at the tier then standing. For the whole, E2.2.4's gate
  against the port in one search.
- **The condition that lets a tier be implemented:** this card for tier
  1's family; for each later tier, its family's note with section 3's
  test passed, and the tier before it read.

## 7. PRE-REGISTERED PREDICTION (frozen 2026-12-25, before any form is built)

80% bands; Elo at `3+0.03` over 3,000 games.

| Reading | Prediction |
|---|---|
| The first-order path passes its proof on the known rows | 0.8 |
| Of the candidates F3 to F8 whose tier is reached, those whose first note passes section 3's test | half [a quarter, all] |
| Tier 1's loss against the reference's, on the tuner's validation rows | 0.2% lower [−0.2, 0.7] |
| Tier 1 against the reference, `R(1)` | −4 Elo [−16, +8] |
| Tier 1 is flagged | 0.2 |
| The tier at which the engine is first inside the unrelated range in all six cells | tier 2 or 3, 0.6; later or never, 0.4 |
| Families sent back, of those reached | 1 [0, 3] |
| `R` at the tier the rewrite stops on | −8 Elo [−28, +8] |
| That tier against 2.9.0, before the finishing tune | −32 Elo [−58, −12] |
| Its speed against the port's, on game positions | −1% [−6, +4] |
| The finishing tune returns, against its start | +6 Elo [0, +15] |
| After it, against 2.9.0, inside the phase's budget of 10 Elo | 0.15 |

- *Basis:* RAR-E92 for the method's cost and for what weights of the
  engine's own do to the agreement (inside the range at depth 1, outside
  it by under a point at 200,000 nodes, with every form the port's); the
  ladder for what the forms carry in loss; RAR-E84 and RAR-E88 for how
  little a lower loss has bought in games.
- *Most likely failure:* cells fitted on few rows take values games
  punish, most in F1's offsets.
- *What follows from the last line:* by PLAN's E2.4, a part the phase
  cannot carry inside the budget keeps the donor's form and is named. The
  maintainer has said the forms are built all the same, and what is
  released is theirs to decide on the figures.

## 8. Not known, not verified

- No form here has been built, timed or played. The ladder's features
  were written in Python for that read; the engine's will differ.
- F3 to F8 are not defined here. Their rows are directions that two
  reviews found short of the port's terms; each waits for its note.
- The lines of section 3's test (95% of the family, 80% of a term) are
  judgments; no form has been held against them, and the tool that
  computes the test does not exist.
- The ladder's ridge is not negligible from rung 3 up (rare cells carry
  large weights), and a stronger one was not tried.
- Whether the first-order path fits 6,200 weights on 3.5 million rows in
  acceptable time, and what the trace of that many slots costs in memory,
  is not measured.
- What the board's upkeep of the offsets costs is not measured; section 4
  reads it before tier 1's fit.
- The inference that the ladder stands 1.4% of loss behind the reference
  crosses two row sets and two losses.

## 9. Amendment 1 — 2026-12-25, after an adversarial review

The maintainer asked that the propositions be attacked before they are
built. The review is
`local/analysis/artifacts/e2-adversarial-2026-12-25/review-1.md`. This
amendment is written after reading it and before any form exists.

### What the review showed

- **The card fits every tier by a method known to lose, and tests neither
  of the two causes still open.** Every static fit of the evaluation that
  has been read in games has lost (RAR-E84's three, RAR-E88's two,
  RAR-E89, RAR-E92). The start is excluded (RAR-E84 against RAR-E92), and
  the card plans no other target. Left are the rows (quiet positions both
  players chose, where the search mostly evaluates positions nobody chose)
  and the search, fitted by games to the port's values. The record had the
  first already: Phase C's evaluation predicted its own games' rows better
  than Stockfish's classical one (RAR-E70) and read 99.2 ± 16.6 Elo worse
  inside one search (RAR-O07), and PLAN's F.4.1 plans a refit on
  search-visited data. Section 4 cited none of it.
- **The ladder's headline was not like for like.** On the same rows its
  top rung stands 0.00692 ± 0.00043, 1.50% of loss, behind RAR-E92's
  candidate: 9,151 table weights carry less than the port's forms with 808
  free. Section 1.2 gave this as an inference; it is now computed.
- **The finishing tune is asked for what it may not span, and runs last.**
  It can be read now, on RAR-E92's candidate, with no form built.
- **The tiers leak.** Three tiers that each lose 4 Elo pass the flag rule
  unflagged four times in five: 12 Elo, more than the phase's budget. And
  a tier 3% slower is about 6 Elo, where RAR-E86's line was 0.9%.
- **The stop rule and the form test pull against each other.** The move
  test reads the function, not the form (RAR-M104). A form that must first
  say what the port's family says, and is then fitted on the same rows,
  lands on the function RAR-E92's candidate has, and reads as it does. By
  the similarity instrument's own frozen rule
  (`analysis/similarity_test_2026-12-22.md`, inside below three
  deviations) the review computes that candidate at 1.8 at fixed nodes
  and the release at 3.3; "inside the range of the four unrelated
  engines" is this phase's stricter line. So weights of the engine's own
  may already be what play needs, and the forms would then matter for the
  source alone.

### What changes

1. **No tier is fitted until three reads are in:** RAR-E95 (the same two
   evaluations under a search whose fitted constants are back at their
   seeds), RAR-E96 (the port's and the candidate's loss on positions the
   search visits) and RAR-E97 (RAR-E90's tune on RAR-E92's candidate, and
   what it returns). Each has its use frozen in its record. The tools'
   sub-step and F1's note go on: they serve any fit that follows.
2. **If RAR-E96 finds the rows a cause,** the next fit is of the port's
   form on visited positions, read in games, before any tier; a tier's
   fit then uses such rows.
3. **A tier is read over 10,000 games** against the reference, and the
   one line is cumulative: a tier that stands 8 Elo or more below the
   reference sends back the families that turned own in it (read apart
   where they are two). Section 5's "12 below the tier before" goes.
4. **A tier more than 0.9% slower** than the port before its fit goes
   back to its note, where section 4 said 3%.
5. **The candidate's 100 ms arm is read** (it was not), so that the
   instrument's own rule can be applied to all three arms.
6. **Which line is "original enough" in play is put to the maintainer**
   with those figures: the instrument's own rule, which weights of the
   engine's own may already meet, or section 5's stricter one; and with
   it, whether the phase's 5 to 10 Elo are spent on the evaluation's
   forms at all or on the search, the evaluation keeping the port's forms,
   named, until the network. The maintainer's "go on with new forms
   anyway" stands until they say otherwise; no tier is built before the
   three reads in any case.
7. **For the network's data** (Phase F is generated by this phase's
   head), weights of the engine's own are what matters, and RAR-E92's
   kind of vector gives them with no form written.

### Section 7's prediction, as it now stands

The lines on tiers wait for item 6. The review puts the chance that a
table evaluation fitted this way ends inside the budget at 0.05 where
section 7 says 0.15; the three reads will say more than either figure.
