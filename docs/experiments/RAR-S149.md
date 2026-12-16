# RAR-S149 — E.17: the fit of the ported search, one rule 7c run over 160 of its constants, the evaluation-coupled margins and the reductions, history and ordering amounts beside them, after its zero-game reads — REGISTERED 2026-12-14, before the tune build and any reading; the surface amended the same evening, before any reading

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before the tune build exists and
  before any reading. The zero-game reads and a smoke of 120 games (read for
  faults only) are the agent's; the tune is the maintainer's, on their go.
- Disposition: accepted — the reads are done (2026-12-14): 159 coordinates live, rule 8's sweep opens the tune, the smoke clean; the tune started 2026-12-14, the maintainer's, and stopped quiet at its first checkpoint, 2,000 iterations, on 2026-12-16 (no fault, no rail; its own read of its gain +30.0 Elo, null SD 7.2, which is not a gate). Theta's audit and the explosion read were read on 2026-12-16: seven full-step movers, no rail; nothing unfinished but two iteration jumps by clause (b) of PLAN's contract, which the seeds make a ply later, ruled not an explosion by the maintainer the same day; the gate and the `10+0.1` read, RAR-S150 (E.17.2), passed on 2026-12-16 (+29.3 ± 4.9 Elo at `3+0.03`; +61.6 ± 15.2 nElo at `10+0.1` against −13), and theta is baked (`d47bfec`, `bench 13` 1,951,663).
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

## Readings (2026-12-14, before any game of the tune)

- **The binary:** `tools/test_engines/rarog-e17fit-tune.exe`, built from a
  clean tree at `476c656` (the amendment's commit; engine source as
  registered), `id name Rarog dev-20261214-476c6568`, SHA-256
  `513798D8D96D8C29E57F73DFEE90CAA1E0B8A0D39452C95A99118767CE866859`,
  `bench 13` 2,817,446. Its listing holds the 160 names among 268 spin
  options. The first build, at `6448bcd`, was replaced unread.
- **Read 1, the wire** (`local/analysis/artifacts/e171-2026-12-14/`,
  `surface.py wire`, `wire.json`): **159 of 160 move the bench.**
  `MpCheckSee` moved it on neither side and is dropped by the rule; the
  surface is **159 coordinates**. All 320 readings finished, none a
  runaway; they lie from 0.61 to 1.25 of the seed's count. `QsSee` moves
  the bench on one side only. All 65 margins are live.
  *Off the surface* (75 options read the same way, reported only):
  `TtCutoffMaxRule50` and `TtMoveHistoryFill` move nothing. **Three
  declared ranges reach a value that ends the engine:** `McpDivisor` at 1
  divides by zero when the node is improving; `AlphaRaiseMinDepth` at 1
  and `AlphaRaiseReduction` at 5 take the depth below zero (an index out
  of bounds). None of the three is on the surface, so the tune cannot set
  them; E.10's registration narrows the ranges before it reads them.
- **The surface files:** `tools/spsa_configs/config_e17fit.json` (159
  coordinates), `fixed_e17fit.json` (Hash 64, Threads 1, MultiPV 1) and
  `colosseum/e17fit.tune.toml`, `e17fit.run.toml` from
  `spsa_config_to_colosseum.py e17fit --rule7c --ceiling 6000`, whose
  `--check` passes and which names no coordinate short of two steps of
  room. One perturbation passes a quarter of its seed by its declared
  range, not by coarseness: `LowPlyHistoryFill`, 105 in 0 to 300.
- **Read 2, rule 8's sweep** (`sweep.py`; raw results in
  `local/tools/results/e171-sweep-2026-12-14/`). Floor **9** (WAC's range
  over the seed and one unit either side of each coordinate). `bench 13`
  and WAC solved of 300, at 0.5x, 0.75x, 1x, 1.5x, 2x:

  | Coordinate | 0.5x | 0.75x | 1x | 1.5x | 2x | Shape |
  |---|---|---|---|---|---|---|
  | `NmpBase` 368 | 2,343,413 / 251 | 2,357,066 / 245 | 2,817,446 / 242 | 2,762,409 / 241 | 2,858,521 / 232 | monotone |
  | `SeBetaDepth` 947 | 2,813,820 / 242 | 3,250,912 / 246 | 2,817,446 / 242 | 2,716,138 / 241 | 2,555,324 / 247 | flat |
  | `EvalMaterialDiv` 90649 | 2,618,565 / 240 | 2,209,654 / 244 | 2,817,446 / 242 | 2,346,527 / 248 | 2,234,835 / 250 | monotone |
  | `LmrTableScale` 2872 | 4,085,822 / 247 | 3,539,515 / 250 | 2,817,446 / 242 | 1,146,699 / 220 | 477,103 / 201 | curved |
  | `StatsBonusDepth` 133 | 2,642,590 / 244 | 3,003,888 / 242 | 2,817,446 / 242 | 2,404,164 / 245 | 2,120,657 / 243 | flat |

  **By the rule a curved coordinate opens the tune.**
- **Read 3, move quality** (`mq.py`; `local/tools/results/e171-mq-2026-12-14/`).
  *Deviation, found before any reading:* one of the 2,000 games has no
  eligible ply, so the set is 1,999 positions. Reference: Stockfish 19,
  200,000 nodes a value, 5,651 values. Mean loss at the seed 17.99
  centipawns; 2.69 distinct moves a position over the 31 points. Mean
  loss less the seed's, with the paired standard error:

  | Coordinate | 0.5x | 0.75x | 1.5x | 2x | 0.5x less 2x |
  |---|---|---|---|---|---|
  | `NmpBase` | +1.49 ± 0.81 | +1.60 ± 0.89 | +0.50 ± 0.83 | −0.39 ± 0.78 | +1.88 ± 0.84 |
  | `SeBetaDepth` | −0.06 ± 0.83 | +0.24 ± 0.73 | −0.10 ± 0.85 | +1.06 ± 0.84 | −1.11 ± 0.87 |
  | `EvalMaterialDiv` | +0.88 ± 0.81 | +0.89 ± 0.93 | −0.76 ± 0.81 | +0.22 ± 0.85 | +0.66 ± 0.84 |
  | `LmrTableScale` | +2.05 ± 0.81 | +0.02 ± 0.74 | +1.77 ± 1.00 | +4.66 ± 1.09 | −2.61 ± 1.03 |
  | `StatsBonusDepth` | +0.84 ± 0.86 | −0.26 ± 0.80 | +0.93 ± 0.85 | +0.71 ± 0.80 | +0.12 ± 0.83 |

  One unit either side of a seed: at most 0.42 ± 0.81. It separates the
  extremes of **two of the five** at two standard errors (`NmpBase`,
  `LmrTableScale`); WAC separates three at its floor (`NmpBase` 19,
  `EvalMaterialDiv` 10, `LmrTableScale` 46, against 9). **By the frozen
  criterion it is not the better instrument,** and it is not proposed for
  E.10 on this evidence.
  What it shows all the same:
  1. *The floor of any fixed-budget read is the search's own.* One unit
     of `NmpBase` changes the move played on 414 of 1,999 positions, and
     one unit of `StatsBonusDepth` on 596. The standard error of a paired
     difference is 0.7 to 0.9 centipawns whether the change is one unit
     or a doubling, so a read of this kind resolves only what passes
     about 1.7 centipawns at this many positions.
  2. *No point reads better than a seed by two standard errors.* The
     nearest is `EvalMaterialDiv` at 1.5x, −0.76 ± 0.81.
  3. *It disagrees with WAC on the null move.* WAC solves more as
     `NmpBase` falls (251 at half, 232 at twice); the moves played are
     worse there (+1.49 and +1.60) and no worse at twice. And on
     `LmrTableScale` it finds both ends worse, where WAC only counts the
     reductions' cost.
- **Read 4, the clock** (`clock_read.py`, `clock_read.txt`). The rule
  fires. Time used through each side's twentieth move, mean: RAR-M96's
  games, the port 1,877 ms and the head 2,388; RAR-S148's, 1,816 and
  2,392: the port **21% and 24% under the head.** Through move 40: 3,301
  against 3,731, and 3,237 against 3,753. Mean time a move by ten-move
  bands in RAR-S148's games: the port 92, 89, 77, 63, 50, 39, the head
  126, 113, 79, 55, 40, 30. In shares of the 3,000 ms base the port's
  first twenty moves take 0.61 to 0.63 and the head's 0.80; RAR-R34's
  kept clock took 0.75 against 0.60 and read +30.0 ± 8.8 Elo. **The clock
  is a rival explanation of the first rank,** and the diagnostic is
  registered as RAR-R49, the maintainer's match. It does not hold the
  tune.
- **Read 5, the smoke** (`smoke/`, `smoke.log`; seed 7, exit 0): 4 of 4
  iterations, 120 games, faults `time: 0-0; other: 0-0`, `clamped none`,
  the 159 options verified against the binary and accepted. About 4,440
  games an hour on 15 slots, which states the hours: **about 13.5 to the
  2,000 checkpoint,** 6.8 for each 1,000 after, 40.5 to the ceiling.
- **Dry run of the tune's command** (`dryrun_tune.log`, exit 0): the
  runner pinned, the fingerprint as registered, the surface verified at
  159 coordinates for the 6,000 ceiling, the resolved configuration the
  policy's in every checked field, `3+0.03`, 15 slots, no adjudication,
  seed 2026121501.

### Calibration of the reads' predictions (appended after the readings)

- *Wire:* at least 150 of 160, 0.8: 159, a hit. All 65 margins live, 0.8:
  a hit. No runaway, 0.7: a hit.
- *Sweep on WAC:* the floor 3 to 8, 0.7: 9, a miss by one. At least one
  curved, 0.7: one, a hit. `NmpBase` not curved, 0.6: monotone, a hit.
- *Move quality:* the extremes of at least two and of more than WAC,
  0.5: two against three, a miss. `NmpBase` better below its seed than
  above, 0.6: a miss in sign. What failed: the agent took the rule
  furthest from the network's rate as the one most misfit, and took a
  paired read over 2,000 positions to be finer than a count over 300. A
  rate unlike the network's is not a misfit, and the search re-rolls a
  fifth of its moves at any change.
- *The clock:* the port under the head through move 20, 0.7: a hit; by
  15% or more in both sets, 0.4: observed.
- *Smoke:* clean, 0.9: a hit.
- *What the reads change in the agent's expectation, said after
  exposure and changing no frozen figure:* on five coordinates the seeds
  sit at or near the best point at a fixed budget. That is the failure
  the registration named most likely. The agent would now put the gain
  of theta near +15 rather than +20; the frozen prediction stands and is
  scored as written.

### Addendum to read 3, registered 2026-12-14 before it is read: the unit

The read's unit has no rate to Elo. One more configuration gives it a
scale in the engine's own doublings: the seeds at 200,000 nodes on the
same 1,999 positions, the reference valuing any new move, the mean loss
compared with the seeds' at 100,000. *Use:* to state what a read of this
kind can resolve, for the answer on E.10's sweeps; it decides nothing
here. *Predicted:* the loss falls by 1.5 centipawns, band [0.5, 3.0]; so
one standard error of a paired difference stands for a third to a whole
doubling of the budget.

### Addendum's result (read 2026-12-14, after its registration's commit `181576c`)

`mq_unit.py`: the seeds at 200,000 nodes lose **15.71** centipawns a move
against 18.00 at 100,000, **−2.29 ± 0.76** paired; 413 of 1,999 moves
changed; 28 new reference values. Predicted −1.5 [0.5, 3.0]: inside.
One standard error of a paired difference in read 3, about 0.8, is then
0.35 of a doubling of the budget, about 45 Elo at 120 to 135 a doubling
(RAR-M97, RAR-M92): on 2,000 positions the read resolves only what two
of those pass. To resolve 10 Elo at two standard errors it needs
150,000 to 180,000 positions. An inference from one doubling, not a measurement of
Elo.

## Handed to the maintainer (2026-12-14)

The driver `local/analysis/artifacts/e171-2026-12-14/run_s149.ps1` (`-Run
tune`, the default) checks the binary's SHA-256, passes no fixed fault
limit and retries a start refused for a busy host once a minute. It
plays to the 2,000 checkpoint and reads there (`tools/spsa_read.py`);
the same command goes on, or resumes after one Ctrl+C.

`pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e171-2026-12-14\run_s149.ps1`

## The tune's first checkpoint: stopped quiet at 2,000 iterations (read 2026-12-16)

The maintainer paused the tune on 2026-12-15 at 1,529 iterations and
resumed it that evening (a first start at 22:54 local time was
interrupted after two iterations; the start of 22:56 ran to the
checkpoint, reached at 01:54 on 2026-12-16). The driver's manifest
(`local/tools/results/colosseum_spsa_rar-s149-fit_20261215_225633.manifest.txt`):

`checkpoint  2000:  STOP_QUIET; max |z| 3.2391 (line 3.5965); excess 1.412 SD; gain 29.96 (null SD 7.16); forecast 4.79 +/- 3.4`

- **The ruling, by the frozen test:** quiet, so the tune stops and theta
  is this checkpoint's rounded centres,
  `local/tools/results/rar-s149-fit/theta-2000.txt`. No coordinate of the
  159 is over the familywise line; the largest are `QsFutilityMargin`
  (z −3.24), `LmrTtPvBase` (+3.14) and `FutImproving` (−2.93). The summed
  excess is +25.2 against a line of 35.7.
- **The run:** 60,000 games in 12.69 hours of play by the runner's
  elapsed time; no fault, no time loss, no rail, no rail candidate, no arm clamped on
  over 1% of iterations.
- **The floor:** no coordinate above 4.1 Elo across a perturbation; the
  forecast for iterations 2,000 to 4,000 is at most +4.8 ± 3.4 Elo.
- **The tune's own read of its gain since iteration 0:** +30.0 Elo, null
  SD 7.2. It is the tune's cross-fitted estimate, not a match, and
  accepts nothing.
- **What it chooses, by the frozen rule of *How theta is gated*:** the
  read is +10 Elo or more, so the gate is 6,000 games of theta against
  the seeds, passing when the 95% interval excludes zero. The agent's
  stop recommendation (a quiet read at 2,000 with the tune's own gain
  under +4) did not fire.
- **Prediction, scored so far.** Live at 2,000 (0.75): no, quiet, a miss.
  Stopped by 4,000 (0.5): yes. A rail stop (0.2): no. `NmpBase` ends
  below 368 (0.65): no, 383. `EvalMaterialDiv` ends below 90,649 (0.55):
  no, 92,840. The named failure was a quiet stop at 2,000 with a gain the
  gate cannot bank: the stop happened; whether the gain banks is the
  gate's. The counts of full-step movers are the audit's.

Owed, in the registered order (E.17.2): theta's audit, the explosion
read before any gate game, the gate's registration and its 6,000 games,
then 2,000 games at `10+0.1`.

## Theta's audit and the explosion read (2026-12-16): a finding, carded before any gate game

Zero games, the agent's, on an idle host. The tune binary read again
before either read: SHA-256 `513798D8…CE866859`, and its 40 bench
positions at depth 13 under the seeds sum to 2,817,446 (the explosion
read's own check). Theta, `local/tools/results/rar-s149-fit/theta-2000.txt`
(SHA-256 `51EF53BB…3EC68E607`): 159 options, every one accepted by the
binary; the same check refuses an option the binary does not list. The
runner is the pinned 0.5.0 (`81EA6CBA…`). Files:
`local/analysis/artifacts/e172-2026-12-16/` (`audit.txt`, `audit.json`,
`explosion.py`, `explosion.log`, `explosion.json`, `jump_follow.py`,
`jump_follow.log`, `jump_follow.json`).

### The audit

`tools/spsa_theta_audit.py local/tools/results/rar-s149-fit tools/spsa_configs/config_e17fit.json --at 2000`,
exit 0: 159 coordinates over 2,000 iterations, no clamped arm; **seven
full-step movers, no rail, no reversal**; mean z² 1.624 against its
sign-redraw null's 1.002 (95% point 1.196, p 0.0005); 16 coordinates at
|z| ≥ 2. The audit's z is net travel over the root sum of the squared
steps, not the reader's z of the checkpoint above: `QsFutilityMargin`,
the reader's largest, travelled 0.61 of a step. Each line says what the
move shows; none is tested, and the audit changes nothing in theta
(PROCESS, *SPSA go/no-go procedure*, step 9).

| Mover | Group | Seed → theta | Steps | z | What it shows |
|---|---|---:|---:|---:|---|
| `EvalDiffOffset` | margins: quiet ordering from the evaluation's swing | 60 → 51 | −1.65 | −4.33 | The offset added to the swing of the static evaluation before the previous quiet move's main and pawn histories take it falls by 15%; `EvalDiffMin` beside it moves in by 0.75 of a step (−191 → −178). The hand-crafted evaluation's swing is centred elsewhere than the network's: a margin compensating for an input on another scale. |
| `StatsQuietMalusDecay` | history updates | 922 → 1,050 | +1.48 | +3.90 | The malus on each further quiet tried before the best move decayed by 922/1024 a move; theta takes it past 1024, so a quiet tried later is punished more than one tried earlier, up to 1.025^31, about 2.2 times, over the list's 32. A term tuned through its neutral point, not toward off: the mechanism's direction turns. Each update stays bounded by the history's gravity. |
| `StatsPrevMalus` | history updates | 704 → 791 | +1.31 | +3.46 | The penalty on the previous ply's early quiet when it is refuted grows by an eighth. With `StatsMalusMax` (+0.79 of a step) and `QuietPawnMalus` (+0.91) the maluses rise together: refuted quiets are punished harder on this evaluation. |
| `LmrTtPvBase` | reductions | 3,188 → 3,580 | +1.31 | +3.46 | Less reduction for a move at a node that was on a principal variation. `LmrCutNode` (−0.91) and `LmrOffset` (−0.86) move the same way, less reduction at cut nodes and overall: three terms that reduce less, none cancelling another. |
| `FutImproving` | margins: reverse futility | 2,790 → 2,438 | −1.34 | −3.54 | The margin's cut for an improving position shrinks by an eighth, so an improving node is pruned less readily; `FutOppWorsening` stays (−0.12). The fit trusts the hand-crafted evaluation's improving flag less than the network's: a margin compensating for an input whose meaning moved. |
| `CorrUpdateBestMove` | correction updates | 12 → 13 | +1.22 | +3.21 | One unit, a twelfth: the correction learns faster from a fail high with a best move. |
| `CorrCont6Weight` | correction weights | 6,237 → 6,893 | +1.12 | +2.95 | The continuation correction six plies back weighs more, `CorrCont4Weight` beside it (+0.89). The keyed weights do not move as one (pawn −0.19, minor −0.37, non-pawn +0.64), so this is not the fixed gauge `CorrEvalDiv` leaking. With `CorrUpdateBestMove`, the correction is trusted more on this evaluation. |

*The frozen "Movers" predictions, scored:* `NmpBase` ends below 368
(0.65): no, 383, +0.45 of a step. `EvalMaterialDiv` ends below 90,649
(0.55): no, 92,840, +0.26 of a step; by rule 2's figure the
evaluation's size moves −0.3% at middle material and −0.5% with every
piece on, inside RAR-O15's flat span. At least four of the seventeen
correction coordinates move a full step (0.5): no, two. More full-step
movers outside the 65 margins than among them (0.55): no, three outside
(`LmrTtPvBase`, `StatsQuietMalusDecay`, `StatsPrevMalus`) against four
among them. All four missed.

### The explosion read

PLAN's standing contract, by RAR-R45's frozen method: `explosion.py`
runs RAR-R45's `growth.py` search loop unchanged on the same 280
positions, read from its `growth.json` rather than drawn again, for one
arm, the tune binary under theta. The first attempt hung before any
search, every engine idle: theta's 159 options were written before the
engine's option listing was read, and the pipes filled. It was stopped;
the listing is now read to `uciok` first. Nothing else changed.

| 280 positions to depth 20 | (a) unfinished | (b) jumps | Dearest | Growth a ply, median: bench, games |
|---|---:|---:|---|---|
| Theta | **0** | **2** | 10.0 million, bench position 9 | 1.508, 1.465 |
| The seeds (RAR-R45's row) | 0 | 0 | 5.0 million | 1.526, 1.457 |

- **The two jumps.** Bench position 9
  (`5k2/5p1p/p3B1p1/Pp6/1P6/5P1P/4K1P1/8 b - - 0 1`, RAR-R45's pawn
  ending with a bishop): depth 18 costs 3,356,683 nodes after depth 17's
  13,770, 244 times. Game position 85
  (`3N2k1/5p2/3Q2p1/8/6q1/7p/8/1K6 w - - 0 59`): depth 20 costs
  4,736,638 after depth 19's 70,643, 67 times.
- **`bench 13`'s positions under theta,** in one process as RAR-R45 read
  them: at depth 13 they sum to **1,951,663** (the seeds 2,817,446), the
  dearest position 15 at 197,936, **10.1%** (15.1% at the seeds); at
  depth 16 9,371,837, the dearest position 9 at 10.4%; at depth 19
  25,503,901, position 9 at 13.7% (26.7% at the seeds). No position
  near a quarter at any depth, nothing like RAR-S145's 900 million.
- **By the contract's words,** "no iteration that jumps", the two jumps
  are a finding: no gate is registered and no game played; the
  maintainer decides. **By RAR-R45's addendum's own rule,** no more of
  either than the reference within three positions of 280, theta does
  not explode. The two frozen texts disagree; neither is changed here,
  after the reading.

**What the jumps are,** read beside the finding (`jump_follow.py`, the
same search to depth 22, both arms, the tune binary). The seeds' rows to
depth 20 equal RAR-R45's stored ones exactly.

| Nodes at depth | 20 | 21 | 22 |
|---|---:|---:|---:|
| Position 9, the seeds | 4,031,163 | 22,520,178 | 22,576,871 |
| Position 9, theta | 10,027,796 | 10,030,490 | 10,039,858 |
| Position 85, the seeds | 919,059 | 6,734,555 | 7,176,232 |
| Position 85, theta | 6,767,102 | 6,828,466 | 6,839,132 |

The seeds make the same jump one iteration later: position 9's depth 21
costs 18.5 million after 617,463, 30 times, and position 85's 5.8
million after 28,773, 200 times, both over the rule's lines. At depth 22
theta's tree is the smaller on both. On these two positions theta meets
the ending's expensive iteration a ply sooner and then levels off; it
does not run away. Clause (b) reads an iteration against the one before
it, and one made nearly free, 13,770 nodes at depth 17, puts the next
over twenty times; a cut-off at depth 20 then counts whichever arm meets
that iteration first. Untested: whether the seeds trip (b) on other
positions at depth 21 or 22.

**The agent's recommendation.** No runaway is found: nothing
unfinished, the dearest tree a third of the 30 million cap, the seeds
making the same iterations a ply deeper and larger, `bench 13` 31%
smaller with its dearest position at 10.1%. I recommend that the
maintainer rule the finding not an explosion and that the gate is
registered and played as frozen (6,000 games at `3+0.03`, then 2,000 at
`10+0.1`), and that clause (b) is restated prospectively, before E.9's
or E.10's next read, so that it counts only a jump the seeds do not make
within a ply. By the contract a finding also opens the bench node limit
again: the bench under theta gives no reason for one, and I recommend
none. If the maintainer rules it an explosion, theta is not gated as it
stands and the card goes on to what in theta moves these two endings.

**Ruled by the maintainer, 2026-12-16:** not an explosion; the gate and
the `10+0.1` read go ahead as frozen, registered as RAR-S150 before any
game. Whether clause (b) stays or is restated is a separate question for
later reads, open with the maintainer (PLAN, *Holds*); nothing here
changes with it.
