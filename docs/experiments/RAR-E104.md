# RAR-E104 — A table of material pairs, fitted on what the result says beyond the searched score and scaled to the gate's time control: an SPRT against the base — REGISTERED 2026-12-26, before the candidate is compiled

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
- Disposition: open — registered 2026-12-26, before the candidate is compiled.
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
