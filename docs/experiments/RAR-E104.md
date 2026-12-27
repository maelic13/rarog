# RAR-E104 — A table of material pairs, fitted on what the result says beyond the searched score and scaled to the gate's time control: an SPRT against the base — stopped unresolved at 39,322 games, −0.2 ± 1.9 Elo; −1.0 ± 7.9 over 2,000 at `10+0.1` (2026-12-26)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-26 by the agent (PLAN E2.2.3), after
  the reads below and before the candidate is compiled, run or read. The
  maintainer lifted the leaf's hold on 2026-12-26 for one form of the
  engine's own with its gate; the SPRT is the agent's run on that word, and
  the maintainer may stop and resume it.
- **Why:** PLAN's retry trigger for a table family asks for cells that gain
  0.1% of loss or more, held out, when fitted on top of the searched score
  over 100,000 games or more. It had not been read. Read now for the seven
  families of RAR-E94, it fires for one, material pairs. What the other six
  add to the release's evaluation, the search already supplies.
- **The reads behind it** (zero games of their own;
  `local/analysis/artifacts/e2-pawn-table-2026-12-26/`, made by
  `pawn_table.py`, `families.py` and `material.py` there). Rows are
  positions of the 620,000 self-play games behind `hce-v7` (8,000 nodes a
  move, an engine with the release's bench), four a game among the plies
  scored within 1,000 centipawns, each with the score its search gave in
  play, turned back to evaluation units. The loss is the cross-entropy of
  the game's result; errors are by games.
  1. *Each family over the controls.* The controls are the searched score
     with a slope and a side-to-move term by phase, the material difference
     by phase and one table a piece. A family is added to them, each cell
     in two halves by phase. Fitted on 157,129 games, read on 52,377
     others, at the best of three ridges:

     | Family | Cells | Gain over the controls, % of loss |
     |---|---|---|
     | Placement by offsets from both kings | 2,368 | +0.021 ± 0.008 |
     | **Material pairs** | 596 | **+0.206 ± 0.026** |
     | Pawn neighbourhoods | 347 | +0.022 ± 0.007 |
     | Passed pawns | 416 | +0.010 ± 0.005 |
     | Mobility | 66 | −0.001 ± 0.004 |
     | King pressure | 24 | +0.007 ± 0.005 |
     | Threats | 118 | +0.028 ± 0.009 |

     The controls gain 0.139 ± 0.026% over the score alone. The pawn
     family was read first, alone, on eight positions a game at a weaker
     ridge: −0.049 ± 0.015%.
  2. *Material pairs alone beside the score,* the model the engine would
     play: the score's slope, the side-to-move term and the table, nothing
     else free. Fitted on 418,400 games and read on 194,959 others:
     **+0.384 ± 0.017%**, 23 errors from zero. Fitted on 209,506 and read
     on 208,894: +0.332 ± 0.016%.
  3. *At the gate's time control.* Positions the release's engine searched
     in games at `3+0.03`: 22,279 games of RAR-E92's, RAR-E98's and
     RAR-E102's matches, and RAR-M103's 20,000 against Basilisk 1.13.0.
     With the table fitted on the first 209,506 games fixed in evaluation
     units, the whole of it reads worse than none (−0.108 ± 0.057% and
     −0.220 ± 0.068%). The
     multiple of it those rows ask for is **0.377 ± 0.027** and **0.379 ±
     0.037**; at the fitted multiple it gains +0.098 ± 0.020% and +0.061 ±
     0.027% on the third of the games held out.
- **Candidate:** for a material, White's cells less Black's, the two
  halves mixed by the material's phase, added to both halves of the
  evaluation as the imbalance is. Nothing where the material has a value
  function or a scaling rule of its own.
  - *A side's cells:* for each two kinds of its own men, a kind with itself
    included, the cell of their two counts; and for each kind of its own
    with each kind of the other side's, the cell of those two counts. Pawns
    count to 8, the other kinds to 2. 624 cells, 596 of them seen.
  - *The values:* read 2's fit repeated on all 613,359 games at its ridge
    (1e-5), times the multiple read 3 gives for that table on its 42,279
    games together, 0.386 ± 0.023, taken as **0.39**; in eighths of an
    evaluation unit. The ridge, the rows and the rounding were fixed before
    this fit and this multiple were computed.
  - *What it says,* in evaluation units, a pawn being 128 in the middlegame
    and 213 in the endgame: a minor for three pawns with every other man on, +48; a queen
    against two rooks, +24; the bishop pair, +7 against bishop and knight
    and +16 against two knights; the exchange, +3 to +10, and +16 when it
    costs a pawn; a pawn up with every man on, −8; a pawn up in a bishop,
    knight or pawn ending of four against three, +11 to +18.
  - A constant table in a module of its own, computed once a material in
    the material table.
- **Baseline:** `rarog-e2base-pext-pgo.exe`, a PGO gate build of the
  branch's engine, `bench 13` 1,951,663, SHA-256 `F3633158…0360519A`.
- **Binary:** a PGO `pext` build by `tools/build_test.py` from a commit of
  the candidate, its hash and bench recorded before the first game.
- Disposition: inconclusive — stopped by the maintainer before a bound (2026-12-26): Elo −0.2 ± 1.9 over 39,322 games at `3+0.03` and −1.0 ± 7.9 over 2,000 at `10+0.1`; the table stays out.
- **Kind:** a playing-strength gate. It claims strength, so it takes the
  default bracket.
- **The gate (frozen):** SPRT `[0,3]` nElo, the pinned Colosseum CLI,
  `3+0.03`, one thread, Hash 64, the paired book, no adjudication, no
  tables, capped at **40,000 pairs**,
  `local/tools/results/rar-e104-material-pairs`, on an idle host. **H1
  accepts the table. H0 rejects it. At the cap it is unresolved** and
  stays out.
- **The budget.** By RAR-M10 a true +4 nElo is accepted in about 47,000
  games; the cap's 80,000 are about 14 hours. The run is interrupted and
  resumed at its recorded seed as the machine allows; nothing is read from
  it between.

## Before the first game, zero games

- `bench 13` of the candidate and PLAN's explosion read.
- **RAR-E103's veto:** the build searches the release's 100,000 kept roots
  to 200,000 nodes; if its own searched score reads the results two of its
  errors or more worse than the release's, no game is played and the table
  is rejected.
- The tests pinned to the release's values that the table makes fail are
  named and left unedited; they change only with an accepted table, in a
  commit of their own.

## What is known against it

- RAR-E102's term was chosen the same way, by what the result says beyond
  the searched score, and lost its gate. RAR-E103's loss after the search
  did not order the known candidates.
- The multiple falls with the depth of the search: 1 at 8,000 nodes a
  move, 0.39 at about 160,000 (RAR-E102's games). At a longer control it is likely smaller
  still, so a gain at the gate's control need not hold there.
- A material's phase is fixed, so its two halves are not told apart; only
  their mix at that phase is fitted and used.
- The fit knows no scale factor: in the engine the endgame half of the
  table is scaled with the rest. Its rows also include the materials with
  a value function or a scaling rule, where the engine adds nothing.

## The four questions

- **Mechanism.** After its search the engine still misjudges some
  materials by an amount the results show. With the table it trades toward
  the materials that score. Evidence: the reads; against: the points
  above.
- **Interactions.** The lazy exit and the initiative read the halves with
  the table in them, and the search's margins read the value. The table
  moves only when a capture or a promotion changes the material.
- **Invariants.** Zero for level material; the same for both colours with
  the sign turned; a function of the material alone; nothing where the
  material has knowledge of its own; no cost at a node beyond one addition.
- **Falsifier.** The SPRT, and before it the veto.

## PRE-REGISTERED PREDICTION (frozen 2026-12-26)

80% bands.

| Reading | Prediction |
|---|---|
| The explosion read finds nothing | 0.9 |
| The veto does not fire | 0.85 |
| The build's own searched score reads better than the release's | 0.7 |
| The table's true worth | −0.5 Elo [−4, +3] |
| The SPRT ends at H1 | 0.15 |
| At H0 | 0.65 |
| At the cap | 0.2 |

- *Basis:* the first read of this kind to be repeated on fresh games, on a
  second time control and against a second opponent. Against it, the
  calibration of RAR-E102: a candidate chosen by a read that has not
  ordered candidates of known strength is forecast at zero or below.
- *Most likely failure:* H0 with an estimate between −3 and 0.

**Stop rule:** the veto, the SPRT's bounds or its cap. Nothing is changed
after a game is seen.

## AMENDMENT 1 — 2026-12-26, the candidate as built, before its first game

`local/analysis/artifacts/e2-pawn-table-2026-12-26/`: the recipe is
`rar-e104-material-pairs.patch`, the table as fitted `baked/`.

- **The build:** `rarog-pairs-pext-pgo.exe`, `bench 13` 2,099,910, SHA-256
  `9B7B8CC1…6641E33B`, a clean tree.
- **The table in the engine is the fit's:** a test in the module holds nine
  materials to the values the fit's own arithmetic gives them, each with
  its mirror; it fails when two indices of a cell are swapped.
- **The explosion read: no finding.** No position costs over 10 million
  nodes against the base's one; the largest is 7.2 million against 10.0.
  Nodes to depth 12 ×0.996 in total, ×0.957 by geometric mean.
- **Confined:** over about 182,000 positions of played games and the
  parity fixture, by each tree's own evaluator. No static value changes at
  level material (19,172 positions) or where the material has a value
  function or a scaling rule of its own (16,712). Elsewhere no value moves
  against the table's sign, and none of the 17,059 where the table rounds
  to zero moves; 118,902 move by at most the table's value, 8,836 with a
  table value do not move, and 1,091 move by more. The last two are not
  split by cause: a small value can round away in the search's units, an
  ending's scale can take the endgame half, and the initiative's cap and
  the scale factor's side both read the half the table moves.
- **RAR-E103's veto does not fire:** on that record's 100,000
  kept roots of 6,662 games, each searched to 200,000 nodes, the build's
  own searched score reads the results better than the release's, by
  0.00119 ± 0.00048 nats a root (0.24% of the loss), 2.5 of its errors
  on the better side. The four builds of known strength read worse, by
  1.3 to 5.7 errors. The build's move differs from the release's at
  30.0% of the roots; no search failed.
- **Tests that fail, left unedited:** three pinned to the release's values
  (`classical_parity`'s fixture rows, 3,244 of 6,151 differ; the two
  pinned-tree tests of the search), and in the `texel` build the test that
  every weight moves a fixture value. Every other test passes, the trace's
  rebuild of the halves among them; format, lints and the comment check
  pass.
- **A correction to the registration's text:** read 3's two samples are
  22,279 and 20,000 games, 42,279 together, as written; the fit of the
  multiple groups five pairs of them as one game each, their offsets in
  their files being equal. It moves nothing that is quoted.
- **The command** (seed 2026122604):
  `python tools/colosseum.py sprt tools/test_engines/rarog-pairs-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 2099910 --bench-b 1951663 --name-a pairs --name-b e2base --max-pairs 40000 --seed 2026122604 --dir local/tools/results/rar-e104-material-pairs`;
  its dry run passed every check.

The gate and the predictions stand.

## AMENDMENT 2 — 2026-12-26, the SPRT stopped on the maintainer's word; a read at `10+0.1` registered before its first game

- **The stop.** The maintainer stopped the SPRT on 2026-12-26 at 20:17,
  before a bound or the cap, to give the host's hours to RAR-E105: the
  registered stop rule was left on their word. The runner stopped at a
  committed game and reports, over 39,322 paired games, **Elo −0.2 ± 1.9,
  nElo −0.3 ± 3.4**, W/D/L 10,087/19,127/10,108, pentanomial
  `[322, 4747, 9568, 4678, 346]`, LLR −1.79 in [−2.94, 2.94], no fault and
  no time loss. The candidate searched 2.473M nodes a second against the
  base's 2.494M and to depth 22.41 against 22.50.
- **What the stop is:** unresolved. Neither bound was reached, so the
  table is neither accepted nor rejected, and it stays out.
- **A read at the longer control, registered here.** It answers one
  question of the maintainer's: whether the table reads far from zero at
  `10+0.1`, where the multiple it asks for is expected to be smaller than
  at the gate's control (*What is known against it*). A fixed read of
  2,000 games, the two binaries of the gate, `10+0.1`, one thread, Hash
  64, the paired book, no adjudication, no tables, seed 2026122605,
  `local/tools/results/rar-e104-pairs-ltc`, on an idle host. About 2,000
  games resolve 8 Elo.
- **Use, frozen.** The read accepts nothing: by PLAN's rule 10 a change
  enters by gaining at a registered gate, and a fixed read is not one. If
  the runner's interval lies wholly above zero, the maintainer is told and
  decides whether a gate at `10+0.1` is registered, as an experiment of
  its own. Otherwise nothing follows it. Either way the table stays out
  and this record closes inconclusive.
- **Prediction (frozen 2026-12-26):** Elo −1 [−8, +6], an 80% band; the
  interval wholly above zero 0.03, wholly below zero 0.05. *Basis:* the
  stop's estimate, and a multiple that falls with the depth of the search.
- **The command** (seed 2026122605):
  `python tools/colosseum.py match tools/test_engines/rarog-pairs-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 2099910 --bench-b 1951663 --name-a pairs --name-b e2base --tc 10+0.1 --games 2000 --seed 2026122605 --dir local/tools/results/rar-e104-pairs-ltc`;
  its dry run passed every check.

## RESULT — 2026-12-26: inconclusive, the table stays out

- **The gate** (amendment 2): the table of material pairs at 0.39
  (`rarog-pairs-pext-pgo.exe`, bench 2,099,910) against the release's
  engine (`rarog-e2base-pext-pgo.exe`, bench 1,951,663) at `3+0.03`,
  stopped by the maintainer before a bound: **Elo −0.2 ± 1.9, nElo −0.3 ±
  3.4 over 39,322 games**, LLR −1.79 in [−2.94, 2.94], no fault.
- **The read at `10+0.1`:** the same two binaries, 2,000 games, **Elo −1.0
  ± 7.9, nElo −2.0 ± 15.2**, W/D/L 484/1,026/490, pentanomial
  `[16, 219, 528, 229, 8]`, no fault and no time loss; depth 29.31 against
  29.39, 2.483M nodes a second against 2.499M. The interval does not lie
  above zero, so by the frozen use nothing follows it.
- **Disposition:** inconclusive. The SPRT reached neither bound, so the
  table is neither accepted nor rejected. It stays out: the maintainer
  keeps a form with its constants only on a gain (2026-12-26).
  `local/tools/results/rar-e104-material-pairs`,
  `local/tools/results/rar-e104-pairs-ltc`.

## Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The explosion read finds nothing | 0.9 | nothing |
| The veto does not fire | 0.85 | it did not |
| The build's own searched score reads better than the release's | 0.7 | better, by 2.5 errors |
| The table's true worth | −0.5 Elo [−4, +3] | −0.2 ± 1.9 |
| The SPRT ends at H1 / H0 / the cap | 0.15 / 0.65 / 0.2 | none: stopped at LLR −1.79 |
| The read at `10+0.1` | −1 Elo [−8, +6] | −1.0 ± 7.9 |
| Its interval wholly above zero | 0.03 | no |

- The forecast of zero or below for a candidate chosen by a read that has
  not ordered candidates of known strength held a fourth time.
- **What the reads were worth.** The table gained +0.384 ± 0.017% of loss
  held out on top of the searched score, +0.06% to +0.10% at the gate's
  control at its fitted multiple, and its build's own searched score read
  the results 2.5 errors better than the release's. In games it read level
  at both controls. So the leaf's trigger for a table family, 0.1% of loss
  held out, fired on a table that gains nothing measurable, and RAR-E103's
  veto passing with a margin is no forecast of a gain. A second family
  that fires the same trigger is forecast at zero.
- The table costs 0.6% to 0.8% of the nodes a second.
