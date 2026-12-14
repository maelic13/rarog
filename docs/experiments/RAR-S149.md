# RAR-S149 — E.17: the fit of the ported search, one rule 7c run over 160 of its constants, the evaluation-coupled margins and the reductions, history and ordering amounts beside them, after its zero-game reads — REGISTERED 2026-12-14, before the tune build and any reading; the surface amended the same evening, before any reading

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before the tune build exists and
  before any reading. The zero-game reads and a smoke of 120 games (read for
  faults only) are the agent's; the tune is the maintainer's, on their go.
- Disposition: open — registered and amended before any reading; nothing read yet.
- **Kind:** PLAN E.17.1's reads and E.17.2's one tune (rule 7b: a fit before
  the gate, argued below). It accepts nothing: theta is gated against the
  seeds (PROCESS, *SPSA go/no-go procedure*, step 9) under a registration
  of its own, after the explosion read.
- **Card:** [`analysis/e171_margin_fit_2026-12-14.md`](../../analysis/e171_margin_fit_2026-12-14.md):
  the hypotheses, the interaction map and the census that chose the surface.
- **Baseline:** `search-rebuild`, engine source as at `4a93977`,
  `bench 13` **2,817,446**. No engine source changes for this registration.
- **Why a fit before a gate (rule 7b):** every constant of the port is
  Stockfish `feb944e2`'s, fitted on a network's output at long controls;
  the evaluation is hand-crafted. On the oracle's trees the null move's
  entry holds at 0.43 of the network's rate and the LMR alpha-evaluation
  clamp at 0.67 (RAR-O15's zero-game read), and by material band the
  median |evaluation| is 341, 199 and 185 (low, middle, high) where the
  network's is 228, 302 and 357: one scale cannot match both ends. The
  gate E.17.3 (E.4.4.5 until 2026-12-14) would otherwise measure seeds
  fitted to another evaluation.

## What is not claimed

RAR-O15 read the common scale flat from 861 to 1448, so a common misfit of
all margins against the evaluation's size is not where a gain is. The
28 Elo to the pre-rebuild head (RAR-S148) is not this fit's target and is
not taken as caused by the margins: on the cyclic controls the port reads
+14.6 ± 9.8 and +6.3 ± 11.5 over the same head (RAR-R46), and a clock
alone was worth +30.0 ± 8.8 at `3+0.03` on the old kernel (RAR-R34). Read 4
below looks at the clock on games already played.

## Amendment, 2026-12-14, before any reading: the surface widened

The first registration (`6448bcd`) held 66 evaluation-coupled margins. A
tune build was made from it and read for nothing but its `bench 13`
(2,817,446). Before any reading the surface is widened to every
continuous constant of the search but the clock's, **160 coordinates**,
for three reasons.

1. *Where a first fit's gain was.* RAR-S128's own cross-fitted read by
   group (`analysis/d7_audit_2026-11-19.md`): move-loop pruning +20,
   history updates +15, the wrapper +14, reverse futility +5, move
   ordering +4, the singular family +4, late-move reductions +3, of +67.
   History updates, ordering and reductions are a third of it, and no
   margin.
2. *The port's other constants are as unfitted as its margins,* and were
   fitted for searches several times longer.
3. *The price is small.* An iteration costs the same games at any count.
   The floor of a coordinate at 2,000 iterations was 3.9 Elo at 69 and 4.7
   at 230 (RAR-S145, RAR-S128).

PLAN asked the question of this step the same evening (*the order*: is a
surface of margins alone too narrow). The margins stay as registered but
for `AspDelta`, which the coarseness rule below puts out with the other
seeds under 8. Read 2's and read 3's five coordinates change with it.

## Surface (frozen): 160 coordinates

Rule: every constant of the search that is an amount, not a ply or a
count, and is not fixed below for a stated cause. Seeds are the tune
binary's defaults, ranges its declared ones, the step a sixteenth of the
range and at least 1.

<!-- surface -->
**The 65 evaluation-coupled margins:** in score units, converting into or
out of them, or multiplying a score margin inside its own formula.

- The evaluation's growth with material: `EvalMaterialDiv`.
- The correction's weights: `CorrPawnWeight`, `CorrMinorWeight`,
  `CorrNonPawnWeight`, `CorrCont2Weight`, `CorrCont4Weight`,
  `CorrCont6Weight`; its updates: `CorrUpdateMinor`, `CorrUpdateNonPawn`,
  `CorrUpdateCont2`, `CorrUpdateCont4`, `CorrUpdateCont6`,
  `CorrUpdateBestMove`, `CorrUpdateNoBestMove`, `MulticutCorr`; its
  consumers: `LmrCorrDiv`, `FutCorrDiv`, `SeCorrDiv`.
- Before the moves: `HindsightEvalSum`; `EvalDiffMin`, `EvalDiffMax`,
  `EvalDiffOffset`, `EvalDiffMain`, `EvalDiffPawn`; `RazorMargin`;
  `FutMultBase`, `FutMultMax`, `FutMultNoTtHit`, `FutImproving`,
  `FutOppWorsening`; `NmpFailHighBonus`, `NmpDepthMul`, `NmpImproving`,
  `NmpBase`, `NmpREvalDiv`, `NmpNearMiss`; `ProbcutMargin`,
  `ProbcutImproving`, `SmallProbcutMargin`.
- The move loop: `CapFutBase`, `CapFutLmrDepth`, `CapFutHist`;
  `QuietFutBase`, `QuietFutLmrDepth`, `QuietFutAboveAlpha`; `SeBetaDepth`,
  `SeBetaTtPv`, `SeDoublePv`, `SeDoubleQuietTt`, `SeDoubleTtMoveHist`,
  `SeDoubleDeep`, `SeTripleBase`, `SeTriplePv`, `SeTripleQuietTt`,
  `SeTripleTtPv`, `SeTripleDeep`; `LmrAlphaEvalMin`, `LmrAlphaEvalMax`,
  `LmrDeeperMargin`, `LmrShallowerMargin`.
- After the moves: `FlEvalMargin`, `FlParentEvalMargin`.
- Quiescence: `QsFutilityMargin`.
- The root: `AspDeltaMssDiv`, `AspGrowth`.

**The 95 beside them:** reductions, history amounts and ordering.

- Late-move reductions: `LmrTableScale`, `LmrNotImproving`, `LmrBase`,
  `LmrPvNode`, `LmrTtPv`, `LmrTtPvBase`, `LmrTtPvPvNode`,
  `LmrTtPvAboveAlpha`, `LmrTtPvDeepTt`, `LmrTtPvDeepTtCut`, `LmrOffset`,
  `LmrMoveCount`, `LmrCutNode`, `LmrCutNodeNoTtMove`, `LmrTtCapture`,
  `LmrCutoffCnt`, `LmrCutoffCntMany`, `LmrCutoffCntAllNode`, `LmrTtMove`,
  `StatScoreCaptureValue`, `StatScoreCaptureHist`, `StatScoreCont0`,
  `StatScoreCont1`, `LmrStatScore`, `LmrAllNodeMul`, `LmrAllNodeBase`,
  `LmrContBonus`, `LmrHistDivBase`, `FullNoTtMove`, `FullReduceOne`,
  `FullReduceTwo`.
- The table cutoff's history amounts: `TtCutoffQuietBonus`,
  `TtCutoffPrevMalus`.
- Move-loop pruning by history and exchange: `CapSeeDepth`, `CapSeeHist`,
  `QuietHistCont0`, `QuietHistCont1`, `QuietHistPawn`, `QuietContPrune`,
  `QuietHistMain`, `QuietSee`.
- Multi-cut's history: `MulticutTtMoveHist`, `MulticutTtMoveHistDepth`.
- After the moves: `TtMoveHistBonus`, `TtMoveHistMalus`, `FlBase`,
  `FlStatDiv`, `FlDepth`, `FlDepthMax`, `FlLateMove`, `FlEvalBelow`,
  `FlParentEvalBelow`, `FlBonusDepth`, `FlBonusOffset`, `FlCont`,
  `FlPawn`, `FlCaptureBonus`.
- Quiescence: `QsSee`.
- History updates: `StatsBonusDepth`, `StatsBonusOffset`,
  `StatsBonusMax`, `StatsBonusTtMove`, `StatsBonusPrevStat`,
  `StatsMalusDepth`, `StatsMalusOffset`, `StatsMalusMax`,
  `StatsBonusCountDiv`, `StatsQuietMalusDecay`, `StatsCaptureBonus`,
  `StatsPrevMalus`, `StatsCaptureMalus`; `ContWeight1`, `ContWeight2`,
  `ContWeight3`, `ContWeight4`, `ContWeight6`; `Cmhc1`, `Cmhc2`, `Cmhc3`,
  `Cmhc4`, `Cmhc5`; `ContNearBonus`; `QuietLowPly`, `QuietCont`,
  `QuietPawnBonus`, `QuietPawnMalus`.
- The picker: `MpThreat`, `MpLowPly`, `MpCheckSee`, `MpCheckBonus`,
  `MpGoodCaptureSeeDiv`, `MpQuietSortLimit`, `MpGoodQuietThreshold`.
- The histories between searches: `LowPlyHistoryFill`,
  `MainHistoryDecay`.
<!-- /surface -->

**Fixed, each for its reason** (the card's census has the arithmetic):

- *Gauges, one member fixed of each set that only acts as a product:*
  `HceScale` at 1024 (RAR-O15; multiplying the evaluation divides the
  margins); `CorrEvalDiv` (the six weights and the four divisors);
  `StatScoreMain` (the five history-score weights and their three
  consumers); `LmrAllNodeDepthMul` (with `LmrAllNodeMul` and
  `LmrAllNodeBase`); `FlMain` and `FlBonusMax` (the fail-low bonus's
  scale, amount and shares); `StatsQuietBonus` and `StatsQuietMalus` (the
  bonus and the malus against their shares); `Cmhc0` (the continuation
  weights against the six multipliers). A gauge left in costs readings,
  not Elo; others may be hidden.
- *Redundant factors:* `CorrUpdateScale` multiplies what
  `CorrUpdateBestMove` and `CorrUpdateNoBestMove` multiply, apart from one
  clamp; `MulticutCorrScale` likewise beside `MulticutCorr`.
- *Tied pairs:* `FutReturnBeta` and `FutReturnEval`, `QsStandPatValue` and
  `QsStandPatBeta`, `QsFailHighValue` and `QsFailHighBeta` each sum to
  1024. Moved apart they scale the returned value, and a fail high can
  then return below beta. One weight a pair needs an engine change.
- *Too coarse, a seed under 8, whose two steps pass a quarter of it:*
  `FutMultDepth`, `LmrAlphaEvalMul`, `SeDoubleBase`, `AspDelta`,
  `LmrHistDivMul`, `MpCaptureMvv`, `MpMainHist`, `MpPawnHist`,
  `MainHistoryFill`.
- *Under a unit of score:* `CorrContNone`, `CorrectionHistoryFill`,
  `ContCorrHistoryFill`.
- *The evaluation's own shape:* `EvalMaterialPawn` (a third of
  `EvalMaterialDiv`'s reach inside the same term) and `EvalRule50Div`
  (the standing contract on the halfmove clock states its bound from 189).
- *A guard in the lost tail:* `NmpMinBeta`.
- *Plies and counts,* which a fit moves by whole units: every depth
  threshold, depth offset, move count and extension, the null move's
  reduction base and divisor, `TtCutoffMaxRule50`, `FlLateMoveCount`, the
  root's averaging weights. E.10's, by a read a value.
- *Starting values that act only until a table fills:*
  `CaptureHistoryFill`, `PawnHistoryFill`, `ContinuationHistoryFill`,
  `TtMoveHistoryFill`.
- *The table's four constants and the clock's:* E.10's; the clock needs a
  longer control. The clock's two slopes on a falling score are literals
  in `manager.rs`, in no build's options.

Rule 2: evaluation and search coordinates never share a tune,
`EvalMaterialDiv` excepted as the wrapper pair was in PROCESS's block. It
leaks the gauge: across its range the evaluation's size moves by +14% and
−7% at middle material (+22% and −11% with every piece on), inside
RAR-O15's flat span; its travel is reported as that figure.

## Binary

`./tools/build_test.ps1 -Suffix e17fit -Tune` from a clean tree at this
registration's commit: `tools/test_engines/rarog-e17fit-tune.exe`, pext
without PGO. Its `bench 13` at its defaults must read **2,817,446** and
its listing must hold the 160 names with their defaults and ranges. Its
SHA-256 is recorded before any reading; every read below and the tune use
this one file.

## Read 1: the wire (frozen)

`bench 13` at each seed plus and minus its perturbation (two steps, or the
room it has), a fresh process each, 120 seconds at most. The fixed
constants that are tune options are read the same way and reported; they
stay fixed.

- An option the binary does not list or refuses stops everything.
- A coordinate of the 160 whose two readings both equal 2,817,446 is
  dropped and named: no decision of the bench moves with it.
- A reading that passes 120 seconds is a runaway tree. It is named, and
  RAR-R45's growth read is run at that setting before the smoke.

## Read 2: PLAN rule 8's curvature sweep (frozen)

Five coordinates at 0.5x, 0.75x, 1x, 1.5x and 2x the seed, rounded half to
even: `NmpBase` (the entry furthest from the network's rate),
`SeBetaDepth` (the singular margin, swept in both earlier fits),
`EvalMaterialDiv` (the one evaluation-side coordinate), `LmrTableScale`
(every late-move reduction) and `StatsBonusDepth` (the history update a
best move earns). At each,
`bench 13` and WAC solved at 100,000 nodes
(`local/tools/diag/fixed_budget_probe.py`). The floor is the range of WAC
at the seed and one unit either side of each coordinate, read first.
*Flat:* the five points' range within the floor. *Curved:* otherwise, and
the maximum only at interior points. *Monotone:* otherwise.

**Rule.** Any curved coordinate opens the tune. Flat or monotone on all
five: by PLAN's stop rule E.17 closes `NO_CHANGE` with no run.

**Said before the reading:** this instrument cannot carry that verdict,
and the agent will not close on it alone. WAC counts tactics found at a
fixed budget, which a pruning margin moved toward "prune less" raises or
leaves, so a surface with a real gain in games can read monotone. And
"curved" fires by chance: with no effect at all, a line whose range
passes the floor has its maximum inside in three cases of five. If the
rule closes the step, the agent stops and brings the maintainer reads 2
and 3 together.

## Read 3: move quality at a fixed budget (frozen; tests a better sweep)

The same five coordinates and points. 2,000 positions from RAR-M96's
`3+0.03` games, one a game at a random ply from 16 on, more than one legal
move, the mover's reported |score| under 600, seed 20261214. At each point
the tune binary searches each position to 100,000 nodes from a cleared
table and plays a move. A reference scores the moves: Stockfish with its
network, a fixed node budget on the position after each move played at any
point and after its own choice; the loss of a move is the reference's best
of those less the move's own value, in the reference's centipawns, capped
at 300. A point's score is its mean loss.

- *Floor:* the standard error of the paired difference between two
  points, by bootstrap over positions; and the mean loss at the seed
  against one unit either side, as rule 8 asks.
- *Use:* whether a sweep by move quality separates points that WAC cannot.
  It is the better instrument if it separates the extremes of more of the
  five coordinates, at two standard errors, than WAC does at its floor. If
  so it is proposed for E.10's block sweeps. It accepts nothing and, alone,
  opens or closes nothing here.
- *Limits, known now:* a fixed budget hides nothing of a margin's effect on
  depth but sees no clock; a cleared table hides gains made through the
  table between moves; the reference prefers what a network prefers.
- If the reference or the positions cannot be had tonight, the read is
  dropped and said to be, and nothing waits for it.

## Read 4: the clock on games already played (frozen)

RAR-S148's `games` leg (2,000 games, tables on) and RAR-M96's read 1
(2,000 games), the port against the pre-rebuild head at `3+0.03`. For each
side of each game: the time used through its twentieth move and through
its fortieth, and the time a move by ten-move bands.

- **Rule.** If the port's mean time through move 20 differs from the
  head's by 15% or more of the head's, in both sets, the clock is a
  rival explanation of the first rank for the 28 Elo, and a clock
  diagnostic is prepared for the maintainer under its own registration.
  It does not hold the tune: both arms of every tune pair use one clock.
- Otherwise the clock is not shown to differ in shape, and the cyclic
  controls' result stays unexplained.

## Read 5: the smoke (frozen)

4 iterations of 30 games on the same surface converted for a ceiling of 4
(`e17smoke`, `-AllowShortRun -FirstCheckpoint 4 -Window 4`), seed 7, on an
idle host. Read for its exit, faults, refused options and clamped first
arms only. It replaces PROCESS's sensitivity pilot: 128 iterations
resolve no coordinate of 160 (the floor at 2,000 was 3.9 to 4.7 Elo and
grows as the square root), so the pilot's one use left is the run proved
end to end. A time loss or a fault stops the hand-over until explained.

## The run (frozen)

- **Rule 7c's shape, unchanged:** Colosseum `spsa`, 30 games an iteration
  on 15 slots, **`3+0.03`**, Hash 64, one thread, the UHO book, no
  adjudication, no tables; perturbation two steps, graded by room; `r_end`
  0.00155; checkpoints at 2,000 and every 1,000, read by
  `tools/spsa_read.py`; ceiling **6,000 iterations (180,000 games)**.
- **Why this shape for seeds that may be far off:** RAR-S128 travelled
  56.8 Elo in its first 2,000 iterations on this shape, its two furthest
  coordinates by a fifth of their value, with no rail. A perturbation of
  two steps is 19% of a seed, and the floor it gave was 3.9 Elo at 69
  coordinates and 4.7 at 230.
- **Why `3+0.03`:** the port's gain with time is not shown. It is ahead
  of the old head at 25 ms a move and at 250 on the cyclic controls and
  behind at 61 and 209 on the increment ones (RAR-R46, RAR-S148,
  RAR-M96; the last on the old board), which sorts by the clock's kind
  and not by time. Nearly every
  margin is stated per ply of depth. `10+0.1` costs 3.4 times the hours.
  The long control is protected at the gate instead (below).
- **Seed** 2026121501; directory `local/tools/results/rar-s149-fit`; group
  `e17fit`; the driver
  `local/analysis/artifacts/e171-2026-12-14/run_s149.ps1` (RAR-S145's: the
  binary's SHA-256 checked, a start refused for a busy host retried once a
  minute, no fixed fault limit).
- **The test at each checkpoint:** rule 7c's, at the familywise 5% line
  for the surface's final count. Quiet stops the tune, and theta is that
  checkpoint's rounded centres. A centre within one perturbation of a
  bound with its z outward past the line stops for a new registration of
  that range. Faults stop for the maintainer.
- **Stop conditions beyond rule 7c, frozen:** none. The maintainer may
  stop at any checkpoint.

## How theta is gated (E.17.2; its registration is written at the stop)

1. *Audit:* `tools/spsa_theta_audit.py`, each full-step mover given a line.
2. *Explosions, before any gate game* (PLAN, *Standing contracts*): the
   tune binary under theta on RAR-R45's 280 positions by its frozen rule,
   and `bench 13`'s dearest position. A finding is carded before the gate.
3. *The gate:* theta against the seeds on the tune binary at `3+0.03`.
   Where the tune's own read of its gain is +10 Elo or more, 6,000 games,
   passing when the 95% interval excludes zero; otherwise the `[0,3]`
   SPRT. The read chooses the instrument before any gate game.
4. *The long control:* 2,000 games of theta against the seeds at `10+0.1`
   on the tune binary. Below −13 nElo the fit is not baked and the
   maintainer decides; the seeds were fitted long and the tune plays
   short. About 75 minutes.
5. H0 at the gate leaves the seeds and closes E.17 `NO_CHANGE`.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14, before any reading)

- *Wire:* at least 150 of the 160 move the bench, 0.8; all 65 margins
  do, 0.8. No runaway reading, 0.7.
- *Sweep on WAC:* the floor 3 to 8, 0.7; at least one curved, 0.7; flat or
  monotone on all five, 0.3. `NmpBase` not curved, 0.6.
- *Move quality:* it separates the extremes of at least two of the five
  and of more than WAC does, 0.5. `NmpBase` better below its seed than
  above, 0.6.
- *The clock:* the port's time through move 20 is under the head's, 0.7;
  by 15% or more in both sets, 0.4.
- *Smoke:* no fault, no refused option, no clamped arm, 0.9.
- *Tune:* live at 2,000, 0.75; stopped by 4,000, 0.5; a rail stop, 0.2.
  The gain of theta over the seeds, as the gate reads it, **+20 Elo, 80%
  band [+6, +45]**; +10 or more, 0.75; under +5, 0.12. The gate passes,
  0.8. `10+0.1` reads above −13 nElo, 0.8. The tune's own read of its
  gain has a null SD near 12 at this count and is not predicted apart.
  *Had the surface stayed at the 66 margins* (the first registration's
  figure, kept): +14, band [+4, +32].
- *Movers:* `NmpBase` ends below 368, 0.65; `EvalMaterialDiv` ends below
  90649, 0.55; at least four of the seventeen correction coordinates move
  a full step, 0.5; more full-step movers outside the 65 margins than
  among them, 0.55.
- *Basis:* the non-scale part of an unfitted donor surface gave about +32
  over 228 coordinates of every kind (RAR-S128 less RAR-S129's pair); a
  fitted search under a wholly new evaluation gave +5.9 ± 3.4 (RAR-S146);
  the common scale is already at its flat optimum (RAR-O15). In that fit
  history updates, ordering and reductions carried about a third of the
  gain by its own cross-fitted read. PLAN's planning prior of +56.8 to
  +138.6 held scale misfits this surface does not have, and the agent's
  centre is well under it.
- *Most likely failure:* a quiet stop at 2,000 with a gain the gate cannot
  bank, because Stockfish's constants, fitted far more finely than any donor's
  before them, are already near enough for this evaluation.
- *What would make the agent recommend stopping:* a quiet read at 2,000
  with the tune's own gain under +4; a rail on `EvalMaterialDiv`, which
  says the evaluation's shape is the question and E.9.5's; time losses
  the host does not explain.
- Not Elo: bench nodes, WAC, mean loss and time shares explain and
  screen; the gate measures.
