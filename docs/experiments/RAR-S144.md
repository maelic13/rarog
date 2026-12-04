# RAR-S144 — The with-tables activation read on the 2.8.0 release head against 2.7.0: RAR-S140's design, the release check — REGISTERED 2026-12-03, before the build and before any game; READ 2026-12-04: passed

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-03 by the agent, before the arm is
  built and before any game; the games are the maintainer's command, the
  first read of `local/analysis/artifacts/rel280/run_rel280.ps1`.
- **Kind:** a correctness read, not a strength result (D.9.4's check, which
  every release head takes before its tag: PLAN's holds, *The 2.8.0
  release*, and E.12.1). Evidence layer: conversions, time losses and
  terminations; Elo is context only.
- **What it is for:** whether the release head converts clean tablebase
  wins and keeps its clock with tables loaded. RAR-S140 passed on the `d9`
  head (2026-11-27); since then D.11.3.4 refitted the clock, D.12.5 and
  D.21 changed the node's work and D.13 the correction tables, so the
  release head takes it again. A pass changes nothing; a failure is a
  defect, reported to the maintainer, and opens a repair before the tag.
- **Arms:** A, `tools/test_engines/rarog-rel280-pext-pgo.exe`, the release
  head as RAR-M94 registers it (`f7ee461`'s engine inputs, `bench 13`
  3,694,298, rustc 1.100.1; its SHA-256 recorded in the result). B,
  `tools/test_engines/rarog-v270-pext-pgo.exe` (SHA-256
  `9B68BD10F532F6AEB1078255975AFD98FC9DED7D21127DDD40A0138D32FCD62A`,
  `id name Rarog 2.7.0`, `bench 13` 9,077,016), RAR-S140's B arm.
- **Conditions:** RAR-S140's, unchanged: Colosseum CLI 0.5.0 (pinned)
  `match` with `tools/colosseum/tb-activation.toml`, the endgame cohort
  (`tools/books/endgame_cohort_v1.epd`, 788 positions, 3 to 6 men), 1,500
  games, `3+0.03`, Hash 64, one thread,
  `SyzygyPath=D:/chess/tablebases/syzygy3456` on both arms,
  `-ExpectBench 3694298,9077016`, seed **2026120351**,
  `tools/results/rar-s144-rel280`.
- **Read:** `tools/diag/tb_activation.py --run tools/results/rar-s144-rel280
  --syzygy D:/chess/tablebases/syzygy3456 --json
  tools/results/rar-s144-rel280/tb_activation.json`, run by the driver with
  the repository's Python (`Get-RarogPython`).
- **Rule (RAR-S140's, fixed here):** the head (`rel280`) passes with no
  unconverted clean tablebase win, no time loss, no fault, every game a
  normal termination, and a tablebase-root share above 95% (below it the
  wire is broken and the read says nothing). Moves over the optimum plus
  the 5 ms box are reported, not judged (RAR-S93). A 2.7.0 failure is
  recorded, not judged.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-03):**
  - Tablebase-root share about 100% for both sides; 0 unconverted clean
    wins on either; 0 time losses, 0 faults; every game normal.
  - Moves over the optimum plus the box under 1% of the head's (RAR-S140:
    0.12%).
  - Pentanomial all draws of pairs, as RAR-S140's [0, 0, 750, 0, 0]: every
    start is decided by the tables for both sides.
  - Probability of a pass: 0.95. Most likely failure: a time loss under
    the refitted clock, which RAR-S140 did not play.
- **Stop rule:** one run of 1,500 games; a failure stops the driver before
  RAR-M94's reads.
- **Amendment, 2026-12-04, before any game:** the first launch stopped at
  the wrapper's preflight with COMPILER MISMATCH (A rustc 1.100.1, B
  1.100.0): no run directory was made and no game played. B is rebuilt
  from the `v2.7.0` tag (`3c57a89`, a clean worktree at
  `D:\code\rarog-v270`) with rustc 1.100.1 by `RUSTUP_TOOLCHAIN`, the
  tag pinning 1.100.0, through `tools/build_test.ps1 -Suffix v270r1
  -SourceRoot D:\code\rarog-v270`: `tools/test_engines/rarog-v270r1-pext-pgo.exe`,
  SHA-256 `ABCD2ABC54F4A794B92879500CD14FFE2E4296C05A80C552D2DA89B2366580A5`,
  `id name Rarog 2.7.0`, `bench 13` 9,077,016, `pext-pgo`, clean. It
  replaces the 1.100.0 build as B; RAR-P74 found the two compilers emit
  the same instructions. A, built by the driver at `2bf32d5`: SHA-256
  `0A3A542D849C724D7E1DCE58A8CAE1BAFD7407A1E5570B0C74F52D9942D4A516`,
  `id name Rarog dev-20261203-2bf32d52`, `bench 13` 3,694,298, engine
  inputs equal to `f7ee461`'s. Nothing else changes: reads, seeds, sizes,
  rules and predictions stand as frozen.
- **Result (played 2026-12-03 23:24:11 to 23:27 UTC by the maintainer,
  the driver's first read; manifest
  `local/tools/results/colosseum_match_rar-s144-rel280_20261204_002411.manifest.txt`,
  repository `d1b22e0` clean, host 2.2% at the start, both registered
  binaries by SHA-256, rustc 1.100.1 and `bench`, 1,500 games, exit 0):**
  - **Colosseum's report:** 750 pairs, pentanomial [0, 0, 750, 0, 0] (the
    recount of `games.pgn` agrees); each side 456 wins as White and 456
    losses as Black, 294 draws each way; terminations Checkmate 912,
    InsufficientMaterial 389, Threefold 118, FiftyMove 56, Stalemate 25;
    time losses 0 and 0; faults none; Elo undefined at zero variance.
  - **`tb_activation.py`** (exit 0, `tb_activation.json`): every game a
    normal termination; tablebase-root moves 25,717 of 25,717 for the
    head and 25,624 of 25,624 for 2.7.0; clean-win games 456 each, all
    456 converted, 0 unconverted; head mean 51.1 ms a tablebase-root move
    (max 132), 2.7.0 42.9 ms (max 170); over the optimum plus the box,
    reported only, the head 82 of 25,717 moves (0.32%) and 2.7.0 3,402
    (13.3%).
  - **Context, not judged:** the head 24.55 plies deep on average against
    2.7.0's 20.14, at 3.23M against 3.40M nodes a second.
- Disposition: accepted — read 2026-12-04: the release head passed; 456
  of 456 clean tablebase wins converted, no time loss or fault, every
  game normal, 100% of its moves from a tablebase root.
- **PREDICTION CALIBRATION (appended after exposure):** every prediction
  held: the share about 100% on both sides, 0 unconverted wins, 0 time
  losses and faults, every game normal, moves over the optimum plus the
  box under 1% (0.32%, against RAR-S140's 0.12% under the clock before
  its refit), and the pentanomial all draws of pairs. The failure named
  most likely, a time loss under the refitted clock, did not occur. The
  pass (0.95): yes.
- **Retry trigger:** `closed` once read.
- **Artifacts:** `tools/results/rar-s144-rel280` with its manifest and
  `tb_activation.json`; the driver's log in
  `local/analysis/artifacts/rel280/`.
