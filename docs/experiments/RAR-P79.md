# RAR-P79 — Codex's board on `master`: the kept board of the three-board comparison, carried to `master` alone and read for speed there

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-12 by the agent at the maintainer's
  request, before any pool below was built and before any pooled read.
  The reads run on the maintainer's idle host. Zero games.
- **Kind:** performance qualification of a behaviour-neutral board change.
  Evidence layer: nodes a second on `bench 13`; none is Elo.
- Disposition: withdrawn — closed unread by the maintainer 2026-12-13, before
  any pool was built: the board is rebuilt from nothing on `search-rebuild`
  (PLAN E.15.8), so Codex's board does not go to `master` alone.
- **Why:** three boards were rebuilt from `e4-rebuild` at `70bd065` and
  read against it in RAR-P78 (recorded on `e4-rebuild`): Codex's
  `board-performance` read +3.34% and Gemini's rebuilt board +3.21%,
  tied with each other by that read's frozen rule, and the maintainer
  kept Codex's on 2026-12-12 for its smaller change and fewer `unsafe`
  blocks. The maintainer asked for it on `master` in its own pull
  request rather than with Phase E's work.
- **The change:** `board-speed`, Codex's thirty commits
  (from `70bd065` to b6e8228, nine of them engine code) carried onto `master`
  at `23b60bc` in their order. One conflict: `master` keeps no
  piece-square sum on the board (E.4.4.3 added it on `e4-rebuild`), so
  the fused capture's four piece-square lines are dropped and its key
  flag is `master`'s `UNMAKE_RECOMPUTES_KEYS`; nothing else differs
  from b6e8228's engine source. `bench 13` reads **3,694,298 / EBF
  2.324**, `master`'s fingerprint, in a plain PEXT build.
- **Qualification before the read:** the suites in every configuration
  and the lints, the tablebase tests with the 3-6-man set and the
  same-output check with tables loaded against `master` (RAR-P78's
  method), and the fingerprint on the `avx2`, `sse42` and `base` tiers.
- **PRE-REGISTERED PREDICTION (frozen now):** the PEXT read +3.0%
  [+1.5%, +4.5%] over `master`; the `avx2` read +2.0% [+1.0%, +3.0%].
  `master`'s evaluation is not the port, so the board's share of the
  node, and with it the gain, may differ from RAR-P78's; no read of it
  on `master` exists.
- **The reads, PROCESS's method:** four PGO builds an arm from clean
  trees (`tools/nps_build_pool.ps1 -ExpectFingerprint 3694298`),
  `master` at `23b60bc` against `board-speed`, step 1 on `pext` and on
  `avx2`, step 2 where step 1 lands between its thresholds.
- **Decision rule, frozen:** PROCESS's speed rule on the `pext` read;
  the `avx2` read must not fail the no-regression rule (−0.5%). Both
  passing, the change is handed to the maintainer as a pull request.
- Result: none. Nothing was built or read. The branch is deleted; its tip
  `3b7b58f` is in `search-rebuild`, and b6e8228 is in RAR-P78's bundle.
