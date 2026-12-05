# RAR-S146 — E.4.4.4: RAR-S145's theta against its seeds, the `[0,3]` nElo SPRT on one tune build (PROCESS, SPSA step 9)

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-05, before any game of these arms;
  the gate is the maintainer's run.
- Disposition: accepted — H1 2026-12-05 after 14,156 games, theta over the seeds +5.9 ± 3.4 Elo; the fit is kept and baked after the stall's repair.
- **Kind:** the fit's gate, as PROCESS's SPSA step 9 states it: theta
  against the seeds on the tune binary. The maintainer chose it on
  2026-12-05, after RAR-S145 stopped, in place of RAR-S145's registered
  use (theta baked straight into E.4.4.5's unit gate), so that keeping the
  fit is decided apart from the port's own gain and before anything is
  baked. Evidence layer: Elo in games on the clock.
- **Research question:** does the margin block's theta (RAR-S145, stopped
  quiet at 2,000 iterations) beat the seeds the port played RAR-E77 with?
- **What the reading is for, frozen now:** whether theta is baked (after
  the stall's card and repair, E.4.4.4) or the unit keeps its seeds and
  the margins wait for E.10.
- **Arms:** one binary on both sides,
  `tools/test_engines/rarog-e444block-tune.exe` (`b4e1924`, `tune`, pext
  without PGO, SHA-256 `D13F7B3D…6C16A0C`, `bench 13` 4,391,755 at its
  defaults). Arm A, `e444theta`: the 69 options of
  `local/tools/results/rar-s145-block/theta-2000.txt` (SHA-256
  `32B23B30…9AFF1CF0`), the table below. Arm B, `e444seeds`: the build's
  defaults. Why one tune build and not two PGO builds: PGO trains on
  `bench 13`, and with theta baked 99% of that run is bench position 15's
  runaway pawn ending (895.6 million of 900.9 million nodes), so the theta
  build's profile would be skewed against ordinary positions. One binary
  carries no build offset and no profile difference; both arms play at the
  non-PGO speed. The wrapper allows this since `81f812b`.
- **Hypothesis:** the margins refitted to the port's evaluation are worth
  a few Elo over the seeds fitted on Rarog's old one.
- **Competing hypotheses:** (1) *the tune's own read overstates:* +6.4 Elo
  with a null SD of 4.0, a read of the tune's gradients, not of games;
  (2) *fitted around the tail:* the three full-step movers each cut bench
  position 15's tree about a thousandfold (RAR-S145's tail read), so part
  of theta may answer the decided-ending explosion rather than the
  evaluation; under the clock that tail costs little at one thread; (3)
  *no effect:* the last window was quiet (sum z² − n = +7.6, 0.6 SD).
- **Interacting mechanisms / consumers:** every margin the block holds
  (razoring, reverse futility, null move, ProbCut, the singular search,
  move-loop futility, LMR's corrections, the correction tables' limits,
  quiescence's exchange scale, the root window, the wrapper and
  `LazyMargin`); the decided-ending tail (D.19, bench positions 15 and 39);
  the clock.
- **Exposure before this prediction:** RAR-S145's reads (the tune's own
  gain, the z test, the audit, the tail read, the bench under theta); the
  wire smokes below, whose scores were read only for the wire. No game of
  these two arms has been played.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-05, before any game):** theta
  over the seeds **+3 Elo, 80% band [−1, +8]** (about +4.6 nElo by
  RAR-E77's ratio of 1.53 nElo an Elo). P(H1) 0.55, P(H0) 0.25, P(the
  cap) 0.2. Basis: the tune's own +6.4 discounted by half for a quiet
  stop's selection and for competing hypothesis (2). Length at the
  expected value about 38,000 games (RAR-M10's drift fit), about 8 hours.
  Expected diagnostics: no time losses beyond the runner's allowance;
  the arms' scores within a few percent of 50% for most of the run. Most
  likely failure: the cap, a true gain near the bracket's midpoint.
- **Falsification criteria:** the prediction misses if the gate's estimate
  lies outside the band.
- **Cheapest prior falsifier:** the tune's own read (+6.4, under +10, which
  is why step 9's instrument is this SPRT and not a fixed 6,000-game read).
- **Registered gate and stop rule:** Colosseum `sprt`,
  `tools/colosseum/sprt-default.toml`: `[0,3]` nElo, pentanomial
  `normalized`, α = β = 0.05, **cap 40,000 pairs (80,000 games)**, about
  twice the expected length, about 18 hours at the tune build's rate;
  `3+0.03` with a 20 ms margin, Hash 64, one thread, 14 at a time, the
  UHO book, no adjudication, seed 2026120519,
  `local/tools/results/rar-s146-theta`, `-CategoricalTuneBuild`. Never
  changed after the first game.
- **Use of the reading, frozen now:**
  1. **H1:** the fit is kept. Theta is baked into the kernel's seeds and
     `LazyMargin` (with the evaluation's `lazy_threshold`) after the
     stall's card and its repair (E.4.4.4), and the unit goes to E.4.4.5
     with it.
  2. **H0:** theta is not baked; the unit goes to E.4.4.5 on its seeds
     and the margins wait for E.10.
  3. **The cap:** unresolved, so not accepted, as H0. A 2,000-game read
     may be registered after it as a measurement only, never as a
     second chance at acceptance.
  4. Faults beyond the runner's allowance or an abnormal game: the run
     goes to the maintainer with its record.
- **Full conditions:** the driver
  `local/analysis/artifacts/e444-2026-12-04/run_s146.ps1` (SHA-256
  `6108d80a…5932c8db87`) checks the binary's and theta's SHA-256, refuses a
  directory that holds games, and retries a start refused for a busy host
  once a minute. Its `-DryRun` passed on 2026-12-05: the runner pinned
  (colosseum-cli 0.5.0, `81EA6CBA…` at `8fa63cc`), both fingerprints
  4,391,755, the categorical waiver recorded, the resolved configuration
  the policy's in every checked field, `elo0` 0, `elo1` 3, `max_pairs`
  40,000, theta's 69 options on arm A only. The maintainer's command:
  `pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e444-2026-12-04\run_s146.ps1`.
- **The wire, proved before the registration** (`docs/rules/measurement.md`: a
  live wire before a null is trusted), throwaway smokes of 30 games in
  `local/analysis/artifacts/e444-2026-12-04/`, read for the wire only:
  - `wire-time`: arm A with `TmSoftLate=1188` (it raises a move's time,
    227 ms to 407 ms on one position directly, and burns the clock early)
    and `KWrapDivisor=17058`: by the runner's own per-colour clocks arm A's
    median move time differs from arm B's the same way in 27 of 30 games,
    and arm A scored 10.5 of 30. The options reach arm A and the results
    are attributed to it.
  - **Found:** the PGN's per-move comments (`s=`, `t=`, `n=`) of a
    one-binary run are attributed to the wrong side in about half the
    slots, consistently within a slot (`wire-s146`, `wire2`, `wire3`,
    `wire-match`, `wire-time`: arm A's marker shows on arm B's moves in 14
    to 16 of 30 games), and RAR-S128's and RAR-S129's categorical reads
    show the same split (per-pair score ratios of both signs, about half
    each, ±0.36). The results and the runner's clocks are right. So no
    per-arm search figure of this run is read from its PGN comments.
    Whether two-build runs share the defect is not shown (RAR-E77's
    per-pair rate ratio reads 153 faster against 148 slower, a test too
    noisy to decide); it is the maintainer's to take to Colosseum.

## Theta (the recipe; rounded centres at iteration 2,000)

| Coordinate | Seed | Theta |
|---|---:|---:|
| `KWrapRawBase` | 16119 | 16578 |
| `KWrapDivisor` | 34115 | 38416 |
| `KOptimismScale` | 48 | 49 |
| `KOptimismOffset` | 79 | 82 |
| `KHindsightRise` | 22 | 21 |
| `KRazorBase16` | 1643 | 1615 |
| `KRazorSquare16` | 1660 | 1665 |
| `KRazorAlphaLimit` | 776 | 679 |
| `KRfpSquare16` | 8812 | 8974 |
| `KRfpImprovement` | 106 | 105 |
| `KRfpLinear16` | 144 | 154 |
| `KRfpCorrection` | 648 | 649 |
| `KRfpUnthreatened16` | 328 | 335 |
| `KRfpConstant16` | 109 | 112 |
| `KNmpDepth16` | 58 | 60 |
| `KNmpTtPv16` | 644 | 611 |
| `KNmpImprovement` | 96 | 93 |
| `KNmpCutoffs16` | 120 | 124 |
| `KNmpBase16` | 2273 | 2101 |
| `KNmpRSurplus` | 1132 | 1099 |
| `KNmpRSurplusCap` | 455 | 437 |
| `KProbcutMargin` | 99 | 95 |
| `KProbcutImproving` | 33 | 32 |
| `KProbcutDepthPer` | 131 | 130 |
| `KProbcutRaise16` | 1316 | 1333 |
| `KProbcutSeeScale` | 2630 | 2568 |
| `KSingularPerPly1024` | 419 | 403 |
| `KSingularPvPerPly1024` | 403 | 408 |
| `KDoublePv16` | 1309 | 1384 |
| `KDoubleNewPv16` | 299 | 307 |
| `KDoubleQuiet16` | 89 | 91 |
| `KDoubleCorrection` | 17 | 17 |
| `KTriplePv16` | 1471 | 1473 |
| `KTripleNewPv16` | 368 | 371 |
| `KTripleQuiet16` | 127 | 120 |
| `KTripleCorrection` | 14 | 15 |
| `KTripleBase16` | 230 | 225 |
| `KLdseMargin` | 10 | 10 |
| `KFpLinear16` | 420 | 426 |
| `KFpHistory16` | 436 | 427 |
| `KFpAboveBeta16` | 491 | 507 |
| `KFpCorrection` | 504 | 492 |
| `KFpConstant16` | 823 | 831 |
| `KBnfpLinear16` | 522 | 537 |
| `KBnfpHistory16` | 577 | 603 |
| `KBnfpConstant16` | 154 | 156 |
| `KLmrCorrection` | 9252 | 8763 |
| `KLmrAlphaGap` | 1136 | 1150 |
| `KLmrAlphaGapMin` | -27 | -27 |
| `KLmrAlphaGapMax` | 37 | 37 |
| `KFdsCorrection` | 5550 | 5584 |
| `KResearchDeeper16` | 358 | 346 |
| `KResearchShallower16` | 60 | 62 |
| `KRewardBelowEvalMargin` | 41 | 39 |
| `KRewardBelowParentMargin` | 58 | 58 |
| `KEvalBonusScale` | 2030 | 2110 |
| `KCorrSlope` | 164 | 173 |
| `KCorrMin` | -1916 | -1833 |
| `KCorrMax` | 1094 | 1122 |
| `KCorrKeyedMax` | 6877 | 6754 |
| `KCorrContMax` | 7475 | 7769 |
| `KQSeeScale` | 321 | 280 |
| `KQSeeCorrectionScale` | 2559 | 2505 |
| `KQSeeCorrectionCap` | 67 | 72 |
| `KWindowBase1024` | 9855 | 10257 |
| `KWindowStability1024` | 421 | 448 |
| `KWindowSquare` | 10747 | 10192 |
| `KWindowStable16` | 81 | 77 |
| `LazyMargin` | 1400 | 1496 |

## Result (2026-12-05)

- **H1 accepted** after 7,078 pairs, 14,156 games, 2.7 hours: LLR +2.95
  against +2.94. Theta over the seeds **+5.9 ± 3.4 Elo**, nElo +9.9 ± 5.7;
  W/D/L 3,919 / 6,558 / 3,679, pentanomial [182, 1,636, 3,233, 1,814, 213]
  (`results.txt`, `run-record.json`, status `completed`). 28 games played
  after the stop are kept as evidence and are outside the sample.
- **Faults:** none; no time loss on either side.
- **Telemetry:** both arms 1.46 M nodes a second at 66 ms a move; the
  per-arm depth and node figures come from the PGN comments, which a
  one-binary run attributes to the wrong side in about half the slots
  (PROCESS, *Harness*), so no per-arm search figure is read from this run.
- **Use (frozen rule 1):** the fit is kept. Theta is baked into the
  kernel's seeds and `LazyMargin` (with the evaluation's
  `lazy_threshold`) after the stall's card and its repair inside E.4.4.4,
  and the unit goes to E.4.4.5 with it.

## Calibration (appended after the reading)

- *+3 Elo, 80% band [−1, +8]:* +5.9, **inside, a hit**; the estimate is
  nearer the tune's own +6.4 than the halved prior, so the discount for a
  quiet stop's selection was larger than the gate shows. *P(H1) 0.55:* a
  hit. *Length about 38,000 games:* 14,156, shorter because the estimate
  lies above the bracket's top. *No time loss; scores near 50%:* both held
  (50.8%).
