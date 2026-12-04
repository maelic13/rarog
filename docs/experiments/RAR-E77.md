# RAR-E77 — Rule 8's unfitted paired run: the port of `sf_11`'s evaluation in the compact kernel against Rarog 2.8.0 at `3+0.03`

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-04 (PLAN E.4.4.4, its first read),
  before any game of the port on the clock. The instrument and the
  registration are the agent's; the match is the maintainer's, about half
  an hour (RAR-O14's 2,000 games took 34 minutes).
- **Kind:** the cluster's paired run (PLAN rule 8): the only screen that
  clears a cluster for its fit. It accepts nothing and lands no code; the
  unit lands only by E.4.4.5's gate. Evidence layer: Elo in games on the
  clock.
- Disposition: observation — played 2026-12-04: **+79.4 ± 10.3 Elo** for the port over 2.8.0 at `3+0.03`, at or above +25, so the unit is cleared for its fit (use 1).
- **Research question:** the rebuild was decided on RAR-O13's equal-node
  read and kept by RAR-O14's (+79.0 ± 10.8 Elo at equal nodes for the
  function the port computes). Does the port, unfitted and at its own
  speed, keep a gain above E.0's +25 floor in play at the rated control?
- **What the reading is for, frozen now:** whether the unit is cleared
  for its fit (E.4.4.4's Syzygy screen, sweep and tune), and the unfitted
  figure the gate's registration (E.4.4.5) re-bases its prior on.
- **Baseline / candidate:**
  - *Base, `v280`:* the last accepted head, the 2.8.0 release (`23b60bc`,
    tag `v2.8.0`), `tools/build_test.ps1 -Suffix e444base -SourceRoot` on a
    worktree of the tag, a clean tree; `id name Rarog 2.8.0`; `bench 13`
    **3,694,298**; `tools/test_engines/rarog-e444base-pext-pgo.exe`,
    SHA-256 `39E06ADAECC1C74DEF6243A6C4D4DF77A4E53E38ADF15ED4F3FFCAA002FDB832`.
    A rebuild, not the release's own file.
  - *Candidate, `e444port`:* `e4-rebuild` at `57a56d8`, whose engine source
    is `e4fa8c1`'s (the port since E.4.4.2, `2a827c5`, with E.4.4.3's kept
    piece-square sum), `tools/build_test.ps1 -Suffix e444port`, a clean
    tree; `id name Rarog dev-20261204-57a56d83`; `bench 13` **4,391,755**;
    `tools/test_engines/rarog-e444port-pext-pgo.exe`, SHA-256
    `3B96A5EA7E5C238D6E44DF18F74A7A3D78B7F926F4B44A16E23E5590CF02FCBF`.
  - Both `pext-pgo` (`cargo xtask build --tier pext`), `rustc 1.100.1`,
    their sidecars beside them.
- **Hypothesis:** the evaluation's gain at equal nodes carries to the
  clock, with the port's node rate added: it is 2.4% above the head's on
  the game positions and 1.0% on `bench 13` before E.4.4.3's repair, which
  added 1.91% on `bench 13` (RAR-P75, RAR-P76), so about 3 to 4% in all.
- **Competing hypotheses:**
  - *The node budget differs.* RAR-O14 played 186,000 nodes a move (about
    127,000 used); `3+0.03` gives the kernel about 66 ms a move. An
    evaluation's advantage over another need not be the same at another
    depth.
  - *The clock prices what equal nodes does not.* The port's trees in
    decided endings are up to 26 times the head's at depth 14 (RAR-P75's
    tail); at equal nodes both sides get the budget, and on the clock the
    time manager spends a move's time where it would spend it anyway, so
    this should be priced alike, but it has not been read on the clock.
  - *The unfitted surface.* The kernel's margins were fitted on Rarog's
    evaluation; the scale 684/1024 was K-matched on values that read the
    halfmove clock; `LazyMargin` is the donor's 1400. All three are
    unchanged from RAR-O14's arm, so they move the read only through the
    node budget and the clock. One thing did change since RAR-O14: the
    draw verdict is the port's own (E.4.4.2), which cut `bench 13` by 12%
    through stalemated bare kings the old verdict did not call.
- **Interacting mechanisms / consumers:** every consumer of the static
  evaluation in the kernel: the static-evaluation margins (reverse
  futility, razoring, futility, ProbCut, null-move gating), the
  correction tables trained on the evaluation's errors, the
  transposition table's stored raw evaluations, the wrapper's damping by
  the halfmove clock, the draw verdict (the port's own since E.4.4.2) and
  the time manager's stability signals. The fit (the sweep and the tune
  after this read) exists to refit them.
- **Exposure before this prediction:** RAR-O14 (+79.0 ± 10.8 at equal
  nodes, the `clock0` bridge against the head, non-PGO both); RAR-O13's
  clock read for `sf_16` through the bridge (+68.8 ± 10.4, with 9% fewer
  nodes a move); RAR-P75 and RAR-P76's node rates. No game of the port has
  been scored. The smoke below was read for its exit and fault lines
  only; its score was not looked at.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-04, before any game):** Elo
  of the port over 2.8.0 at `3+0.03`: **+85**, 80% band **[+72, +98]**.
  P(at or above +25) above 0.99; P(above RAR-O14's +79.0) 0.7.

  Basis: RAR-O14's +79.0 (standard error about 5.5) for the same function
  at equal nodes, plus the port's node rate, about 3.5% above the head's,
  at 1.7 to 2 Elo a 1% (RAR-M92's slope and the three speed passes),
  about +6. RAR-O13's clock calibration warns that the slope's share came
  in smaller than the full slope, so the centre adds +6, not +7. The band
  holds this match's own standard error (about 5.5), RAR-O14's, and about
  4 more for the transfer from equal nodes to the clock. Expected
  diagnostics: depth without mate scores within 0.3 plies of the base's;
  the port's nodes a second in the games 2% to 5% above the base's; no
  time losses on either side. Most likely failure: a reading under the
  band, from a cost on the clock that the node reads do not see, most
  likely the port's time in decided endings.
- **Falsification criteria:** the prediction misses if the reading lies
  outside its band.
- **Cheapest prior falsifier:** RAR-O14 at equal nodes (passed, +79.0);
  the port's cost against the bridge (RAR-P75: 15.4% faster, so the cost
  premise held).
- **Registered gate and stop rule:** no gate. One fixed match of 2,000
  games, no early stop, no extension, no re-run on the same instrument. A
  run whose record shows faults beyond Colosseum's allowance or an
  abnormal game is not read: it goes to the maintainer with its record.
- **Use of the reading, frozen now** (E.0's +25 floor, applied on the
  clock where the unit is played): the point estimate decides and its
  interval is reported beside it.
  1. At or above **+25**: the unit is cleared for its fit. E.4.4.4
     continues with the Syzygy screen and rule 4's sweep, then one
     registered tune, and this figure is the unfitted unit's prior that
     E.4.4.5's registration re-bases on.
  2. Under +25: the unit is not cleared. The rebuild is not indicated at
     the rated control, and the unit returns to the maintainer with the
     packet's alternatives (E.4.0): the fit argued without the paired
     run's clearance, or E.4 as repairs.
  3. Within one standard error of +25: reported as at the threshold, for
     the maintainer's decision.
  4. A negative point estimate: also a rejected cluster for PLAN rule 6.

  It accepts no change and lands no code.
- **Full conditions:** Colosseum CLI 0.5.0 as pinned (`81EA6CBA…` at
  `8fa63cc`), `-Mode match` with `tools/colosseum/match-fixed.toml`: 2,000
  games, `3+0.03` with a 20 ms margin, Hash 64, one thread, 14 at a time,
  placement automatic with a core of headroom, one engine process a slot,
  the UHO_Lichess_4852_v1 book in random order, no adjudication, **seed
  2026120417**, the port as arm A so the report reads the port over the
  base. Directory `local/tools/results/rar-e77-paired`. Rule 7 names
  fastchess with `-use-affinity`; Colosseum has been the main harness since
  2026-10 (`docs/rules/measurement.md`), and its automatic placement is the
  pinned equivalent.

  The driver `local/analysis/artifacts/e444-2026-12-04/run_e77.ps1` checks
  both SHA-256s, refuses a directory that already holds games and runs
  the match through `tools/colosseum.ps1` (`-Mode match -Games 2000 -Seed
  2026120417 -ExpectBench 4391755,3694298`). A start refused for a busy
  host before any game is tried again once a minute, ten times; nothing
  else is retried. Its `-DryRun` passed every preflight on 2026-12-04, the
  host at 1%: the runner pinned, both fingerprints as registered, the
  build flavour and compiler equal, the resolved configuration Rarog's
  policy in every checked field. A 4-game smoke under other arm names
  (`local/analysis/artifacts/e444-2026-12-04/smoke`, seed 7) ended with
  exit 0, no fault and no abnormal game; it was read for those lines only.
  The maintainer's command, from any directory in PowerShell 7 on the
  machine's own terminal:
  `pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e444-2026-12-04\run_e77.ps1`.
- **Result (played 2026-12-04 17:07–17:30 local by the maintainer through
  `run_e77.ps1`, exit 0, from the registration commit `6bc774d`, the tree
  clean):** manifest
  `local/tools/results/colosseum_match_rar-e77-paired_20261204_170750.manifest.txt`,
  the host 1.0% busy at start, both SHA-256s and both fingerprints as
  registered. The manifest's own lines: `run_status: completed`,
  `scored_games: 2000`, `completed_pairs: 1000 (2000 paired games)`,
  `pentanomial: 13, 135, 358, 378, 116 (recount of games.pgn agrees)`,
  `faults: time: 0-0; other: 0-0; 0 of 20 allowed`,
  `time_losses: e444port 0, v280 0`, `engine_faults: none`,
  `infra_faults: 0`. Colosseum's report at the run's end (its log, the port
  as engine A): `score 1224.5/2000 (61.2%)`, `W/D/L 836/777/387`,
  **`Elo +79.4 +/- 10.3; nElo +121.3 +/- 15.2 over 2000 paired games`**,
  `abnormal games: none`. The port over 2.8.0, 95% interval: **+79.4 ± 10.3
  Elo**, +121.3 ± 15.2 nElo; the pentanomial is the port's, LL to WW.
  Its search lines: the port 131,921 nodes a move, 66.4 ms a move, 1.99M
  nodes a second, depth without mate scores 17.09 over 134,226 moves; 2.8.0
  128,158 nodes a move, 67.2 ms, 1.91M, 16.77 over 134,635. The harness's
  rates are 14 games at a time and not a timed read: the port's is 4.1%
  above the base's, and it is 0.32 plies deeper.
- **The frozen use, applied as written:** the point estimate, +79.4, is at
  or above +25 by about ten standard errors (one is about 5.3), so not
  within one of the threshold (use 3) and not negative (use 4). **Use 1:**
  the unit is cleared for its fit. E.4.4.4 continues with the Syzygy screen
  and rule 4's sweep, and **+79.4 ± 10.3 is the unfitted unit's figure**
  that E.4.4.5's registration re-bases its prior on.
- **PREDICTION CALIBRATION (appended after exposure):** +79.4 against
  **+85 [+72, +98]**: a **hit**, 5.6 below the centre. At or above +25 as
  stated (above 0.99); above RAR-O14's +79.0 by point estimate (stated
  0.7), by 0.4, not resolved. The diagnostics: the node rate 4.1% above the
  base's (2% to 5% expected) and no time loss, as stated; depth 0.32 plies
  above the base's, just outside the 0.3 expected. What did not show is the
  node rate's share: the centre added +6 for it to the equal-node figure,
  and the clock read equals the equal-node read (+79.4 against +79.0).
  The two reads cannot say whether the rate's share came in small, as
  RAR-O13's clock calibration had warned, or the move from equal nodes to
  the clock cost what the rate gave. A miss in magnitude inside the band;
  the confidence was about right.
- **Retry trigger:** none on this instrument; the fitted unit is read by
  E.4.4.5's gate.
