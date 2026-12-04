# RAR-M94 — The 2.8.0 release reads: the release head against Rarog 2.7.0 at 3+0.03, 10+0.1 and four threads — REGISTERED 2026-12-03, before the build and before any game; PLAYED 2026-12-04: +83.0, +67.9, +96.6; the rule passes

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-03 by the agent, before the arm is
  built and before any game; the build and the games are the maintainer's
  command (`local/analysis/artifacts/rel280/run_rel280.ps1`), on their word
  of 2026-12-03 to cut 2.8.0 now, unscheduled and without a roadmap step
  (PLAN, *Next release*, the holds and section 4).
- **Kind:** the release rule's reads (PLAN section 4). 2.4.0's rule, which
  2.5.0 and 2.6.0 met against their predecessors (RAR-M64 to RAR-M66,
  RAR-M76), proposed for 2.8.0 against 2.7.0 in section 4 and adopted here
  unchanged. Evidence layer: game strength, head to head.
- **What it is for:** the cut. A pass lets the maintainer tag 2.8.0 by
  PROCESS *Release*, and read 1 gives the changelog its one rounded
  strength line. A failure is reported with the read that failed and what
  it says, and the cut is the maintainer's decision again, as 2.7.0's was
  (RAR-M87).
- **Baseline / candidate:** B, Rarog 2.7.0, `3c57a89` (the `v2.7.0` tag).
  A, the release head: `f7ee461`'s engine inputs, the tree `master` holds
  since PR #32 and the branch `release-2.8.0` holds with documentation
  changes only. The release commit after these reads changes the version
  string alone, as 2.6.0's did after RAR-M76.
- **Binaries / compiler / PGO identity:**
  - A: `tools/test_engines/rarog-rel280-pext-pgo.exe`, built by the driver
    with `tools/build_test.ps1 -Suffix rel280` (`cargo xtask build --tier
    pext`, PGO on `bench 13`) from a clean checkout of `release-2.8.0`,
    rustc 1.100.1. The driver refuses the build unless its sidecar says
    clean, `bench 13` is **3,694,298**, and `git diff f7ee461 <sidecar sha>`
    is empty over the engine inputs (`src`, `Cargo.toml`, `Cargo.lock`,
    `build.rs`, `rust-toolchain.toml`, `.cargo`, `vendor`, `xtask`). Its
    SHA-256 is recorded in the result and repeated by each manifest.
  - B: `tools/test_engines/rarog-v270-pext-pgo.exe`, SHA-256
    `9B68BD10F532F6AEB1078255975AFD98FC9DED7D21127DDD40A0138D32FCD62A`,
    `id name Rarog 2.7.0`, `bench 13` 9,077,016, rustc 1.100.0, the same
    wrapper on a `v2.7.0` worktree (RAR-S140's B arm). Both `pext-pgo`;
    RAR-P74 found 1.100.0 and 1.100.1 emit the same instructions.
- **Research question:** does the release head meet 2.4.0's release rule
  against 2.7.0?
- **Hypothesis:** yes, by a wide margin. RAR-M90 read the adopted kernel
  +78.3 [+60.6, +96.4] head to head at `3+0.03`; RAR-S136 read it +67.0 ±
  8.1 at `10+0.1` and +73.3 ± 8.1 at four threads against the classic
  kernel, whose line 2.7.0 is.
- **Competing hypotheses / what moved since:** the kernel's repairs after
  its adoption (D.6.7's ply cap, RAR-S138, nElo −11.6 ± 15.2 and kept;
  D.6.29's stalemate, RAR-S139), the clock refit on Rarog (RAR-R35: −2.3
  [−11.2, +6.7] at `3+0.03`, +3.6 [−4.2, +11.5] at `10+0.1`), D.12.5's
  faster exchange test and unmake, D.21's removals and D.13's shared
  correction tables (four threads only). RAR-M93 read the `d9` head level
  with the adopted kernel against Stockfish 16 HCE (−101.1 against
  −100.6), so none of them is expected to move a read by more than its
  interval. 2.7.0 left about 5% of its clock unspent (RAR-M87); the clock
  since is Rarog's own fit.
- **Interacting mechanisms:** the clock at `10+0.1` (D.11.3.4 fitted it
  there); thread scaling at four threads (RAR-M82's placement, D.13).
- **Reads** (Colosseum CLI 0.5.0, pinned, `match`, UHO_Lichess_4852_v1 in
  random order, no adjudication, margin 20 ms, through
  `tools/colosseum.ps1`, which refuses a busy host, a binary whose bench
  is not the registered one and a run past its fault ceiling):
  1. **STC:** `match-fixed.toml`, `3+0.03`, Hash 64, one thread,
     concurrency 14, **2,000 games**, seed **2026120352**,
     `tools/results/rar-m94-stc`.
  2. **LTC:** `match-fixed-ltc.toml`, `10+0.1`, otherwise as read 1,
     **1,000 games**, seed **2026120353**, `tools/results/rar-m94-ltc`.
  3. **4T:** `match-fixed.toml` at `3+0.03`, `Threads 4` on both sides,
     Hash 64, three slots of four cores on the explicit placement list
     `2,4,6,8,16,18,20,22,24,26,28,30` (one logical CPU per physical core,
     RAR-M82; RAR-S136's four-thread shape), **1,000 games**, seed
     **2026120354**, `tools/results/rar-m94-4t`.
  The sizes are RAR-M76's: at the expected effect each interval is about
  ±10 (read 1) and ±15 (reads 2 and 3), well inside the rule's margins.
  The seeds occur in no earlier registration, driver or run directory
  (checked 2026-12-03).
- **Reading:** Colosseum's report for each match (Elo with its interval,
  nElo, W-D-L, pentanomial, faults, time losses), trusted as reported.
- **Registered rule (2.4.0's):** read 1 at least **+40 Elo** with its 95%
  lower bound above **+25**; reads 2 and 3 with their 95% lower bounds
  above **0**. Both sides are Rarog, so an engine fault or a time loss
  above the wrapper's ceiling voids a read, which is played again with the
  same seed after the cause is found, not read.
- **Stop rule:** each read once, to its fixed length, no early stop, no
  extension. The tablebase activation read (RAR-S144) plays first in the
  same driver; its failure stops the driver before these reads, because a
  defect blocks the release whatever they say.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-03, before the build and any
  game):**
  - Read 1, STC: **+78**, 80% band **[+60, +96]**. Basis: RAR-M90's +78.3
    head to head, and RAR-M93's meter unchanged since.
  - Read 2, LTC: **+72**, 80% band **[+48, +96]**. Basis: RAR-S136's +67.0
    against the classic kernel at `10+0.1`, and the clock fit's +3.6 there.
  - Read 3, 4T: **+80**, 80% band **[+50, +110]**. Basis: RAR-S136's +73.3
    against the classic kernel at four threads, with D.13's shared tables
    since (its own gate did not resolve, so no amount is added for it);
    wide, because RAR-M76's four-thread prediction missed by 55.
  - The rule passes on all three: probability **0.95**.
  - Most likely failure mode: none of the three under its line; the most
    likely surprise is read 2 under its band, if the clock at `10+0.1`
    loses what RAR-R35 could not resolve.
- **Falsification criteria:** the rule as registered; any read outside its
  band is a calibration miss, recorded with the assumption that failed.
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
- **Result (played 2026-12-03 23:27 to 2026-12-04 01:17 UTC by the
  maintainer through the driver; each manifest: repository `d1b22e0`
  clean, host idle at the start (3.9%, 0.0%, 2.1%), both registered
  binaries by SHA-256, `git_sha`, rustc 1.100.1, `pext-pgo` and `bench`,
  exit 0, status completed, the pentanomial recount of `games.pgn`
  agreeing, 0 faults, 0 time losses, no abnormal games):** Colosseum's
  reports, trusted as reported:
  1. **STC** (`local/tools/results/colosseum_match_rar-m94-stc_20261204_002743.manifest.txt`,
     `games.pgn` `EA6BAFC1…`): **+83.0 ± 9.0 Elo**, nElo +146.2 ± 15.2,
     W-D-L 755-959-286, pentanomial [7, 96, 387, 441, 69], 1,000 pairs.
  2. **LTC** (`local/tools/results/colosseum_match_rar-m94-ltc_20261204_004910.manifest.txt`,
     `games.pgn` `FDE24D32…`): **+67.9 ± 11.6 Elo**, nElo +129.9 ± 21.5,
     W-D-L 336-521-143, pentanomial [1, 53, 216, 212, 18], 500 pairs.
  3. **4T** (`local/tools/results/colosseum_match_rar-m94-4t_20261204_012715.manifest.txt`,
     explicit placement, `games.pgn` `210BC969…`): **+96.6 ± 12.3 Elo**,
     nElo +177.9 ± 21.5, W-D-L 389-493-118, pentanomial [0, 43, 178, 244,
     35], 500 pairs.
  Context, not judged: at `3+0.03` the head searches 1.98M nodes a second
  against 2.7.0's 2.02M and goes 1.6 plies deeper (16.30 against 14.66
  mean); at four threads 8.54M against 8.32M, 4.3 times its one-thread
  rate, so the placement held. The head's `harness_hold_ms` is larger
  (STC p999 261 ms against 108, LTC 848 against 332); it is the charged
  time less the last `info` line's and counts the iteration the kernel's
  driver discards, as in RAR-S136 and RAR-M90, not a hold.
- Disposition: accepted — the release rule passes on all three: STC
  +83.0 with its lower bound +74.0 (rule: at least +40, lower bound above
  +25); LTC lower bound +56.3 and 4T lower bound +84.3 (rule: above 0).
  The release head qualifies as 2.8.0 against 2.7.0; the tag is the
  maintainer's.
- **PREDICTION CALIBRATION (appended after exposure):** STC predicted +78
  in [+60, +96]: hit (+83.0). LTC +72 in [+48, +96]: hit (+67.9); the
  surprise named, read 2 under its band, did not come. 4T +80 in [+50,
  +110]: hit (+96.6), on the high side, as RAR-M76's four-thread read
  was against its predecessor. The rule passes (0.95): yes. RAR-M95's
  possible drop since the `d9` head is not seen here: +83.0 against
  RAR-M90's +78.3 [+60.6, +96.4] for the adopted kernel against 2.7.0.
- **Retry trigger:** `closed` once read; the release itself is the
  maintainer's.
- **Artifacts:** the driver and its log in
  `local/analysis/artifacts/rel280/`; runs and manifests under
  `tools/results/` (`rar-m94-stc`, `rar-m94-ltc`, `rar-m94-4t`).
