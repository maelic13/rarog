# RAR-P78 — Three boards on one tree: Codex's `board-performance`, Gemini's board in `board-v2-engine` and their combination, pooled PGO read against `e4-rebuild`

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-11 by the agent at the maintainer's
  request, before any pool below was built and before any pooled read.
  The reads run on the maintainer's idle host. Zero games.
- **Kind:** performance qualification of behaviour-neutral board changes.
  Evidence layer: nodes a second on `bench 13` and on the frozen game
  positions; none is Elo.
- Disposition: accepted — both new boards are faster than the base on
  speed alone (Codex +3.34%, Gemini +3.21%); between them the frozen rule
  reads a tie (Gemini +0.33% [+0.15%, +0.52%]), the game positions +0.92%
  for Gemini; the combination adds nothing. The maintainer keeps Codex's
  board (2026-12-12); its two owed checks passed.
- **Research question:** two agents rebuilt the board from `e4-rebuild` at
  `70bd065`: Codex tuned the existing board (`board-performance`), Gemini
  wrote a new one (`board-v2`, ec758f4). Which is fastest in the engine,
  by how much, and does a combination beat both?
- **The arms, every one at `bench 13` 4,391,755 / EBF 2.341:**

  | Arm | Revision | What it is |
  |---|---|---|
  | base | `70bd065` (`e4-rebuild`) | the board of the day |
  | base+rows | f9b2fec (`board-base-rows`, local) | the base with Codex's prepared quiet-history rows (976b062), the one change in either branch that is not board code; attribution only |
  | Codex | b6e8228 (`board-performance`, engine source a667bb6) | as delivered; its rows included |
  | Gemini | 702e57d (`board-v2-engine`, local) | ec758f4 repaired and used: the null-move gate's capture test (5da7d79), the exchange test's king recapture after a discovered check (41e7e4e), the search's generation order (a70e0b5), both kings' blockers and the check squares cached on the board and read by the evaluation and the search (51ecaad), the type bitboards read for both colours (6cc0c3b), Codex's rows (e25548c) and the diagnostic counter (702e57d) |
  | combined | db12e61 (`board-combined`, local) | Gemini with Codex's packed slider writes (a667bb6's dense emission) |

- **Where the arms are (added 2026-12-13):** their branches were deleted
  that day. The commits above written without code marks are on no branch;
  `local/refs/boards-2026-12-11.bundle` holds all of them on `master` at
  `23b60bc` (SHA-256 prefix `c244058c68c5…`; a restore into an empty
  repository gave every branch's tree back). The kept board, Codex's, is in
  `search-rebuild` through `3b7b58f`.
- **Equivalence, before the read:** Gemini's board as delivered searched a
  different tree (`bench 13` 242,470,572). With both engines' lists sorted
  into one canonical order, the delivered board read 811,380 nodes at
  depth 10 against the base's 1,136,825; with the null-move repair and the
  base's exchange test it read 1,136,825, and with its own exchange test
  repaired 97,169,333 at depth 13, equal to the base's. The repaired
  exchange test matches a reference built from attack queries alone on
  every move of 40 to 4,000 random walks a fixture position (a test in the
  tree; it fails with the repair removed). Every arm then reproduces the
  fingerprint, so this is the first case of `docs/rules/gating.md`'s
  repair rule: no strength gate.
- **Screens seen before this registration** (one pinned core,
  alternating PGO builds, 10 to 14 `bench 13` runs each, medians of paired
  ratios against base, about ±0.5% to ±1%): Codex +2.9% to +3.2%;
  Gemini as delivered with its two repairs and the base's order +0.4%,
  with the caches read +2.6%, with the rows +3.2% to +4.2%; base+rows
  +1.6%; Codex without its rows +1.6%. Three additions screened inside the
  noise and were dropped before this registration: Codex's pin tables in
  the evaluation's blocker search, a colour-piece bitboard beside the
  type bitboards on Gemini's board, and the move loop's check hint to
  make. One, not inlining the exchange test, was refused by the PGO
  training guard.
- **PRE-REGISTERED PREDICTION (frozen now), the bench read against base:**
  base+rows +1.5% [+0.5%, +2.5%]; Codex +3.0% [+2.0%, +4.0%]; Gemini +3.5%
  [+2.5%, +4.5%]; combined within ±0.5% of Gemini. Gemini over Codex
  directly +0.4% [−0.6%, +1.4%]: more likely ahead than not, and not
  resolvable by this read with probability about one half.
- **The reads, PROCESS's method** (`tools/nps_build_pool.ps1 -Arch pext
  -Builds 4 -ExpectFingerprint 4391755` from each arm's clean tree,
  `tools/nps_read.py`): Codex and Gemini each against base, step 1, and
  step 2 only if step 1 lands between its thresholds; Codex against
  Gemini and Gemini against combined, both steps, six cycles; base+rows
  against base, step 1; Codex against Gemini on the game positions
  (`--positions tools/nps_positions_v1.jsonl`), step 1.
- **Decision rule, frozen:** a candidate is faster than base by
  PROCESS's speed rule. Between Codex and Gemini the direct read
  decides by step 2's rule (+0.5% or more with the lower bound above
  0); short of it the two are reported as tied on speed, and the choice
  goes to the maintainer with the size and safety of each change beside
  it. The combination is kept over Gemini only by the same rule; short
  of it, Gemini, which has the fewer moving parts. An accept under +1%
  is recorded as possibly code layout (PROCESS).
- **Falsification:** Gemini at or below Codex in the direct read refutes
  the prediction's order; a candidate under +0.9% against base refutes
  its band.
- **Not read here:** tablebase play (`bench` probes none; Gemini's branch
  changed `src/search/tb.rs`), and the tiers without PEXT, where both
  boards run other code. Both are owed before the kept board merges.
- **Conditions:** rustc 1.100.1, `cargo xtask build --tier pext` (PGO on
  `bench 13`), the AMD Ryzen 9 5950X match host, one thread, the
  engine's default Hash of 64 for both sets; the read's own host guard.
- **Result** (read 2026-12-11, 23:14 to 23:42; every cycle started at
  under 1.5% CPU, no disturbed cycle; the pools' manifests name each
  source clean):

  | Read | Cycles | Base level (nps) | Candidate level | Δ | 95% interval | Verdict |
  |---|---|---|---|---|---|---|
  | base → Codex | 2 | 2,703,357 | 2,793,534 | **+3.34%** | +2.43% .. +4.24% | accepted, step 1 |
  | base → Gemini | 2 | 2,713,892 | 2,801,092 | **+3.21%** | +3.06% .. +3.36% | accepted, step 1 |
  | Codex → Gemini | 6 | 2,794,190 | 2,803,548 | **+0.33%** | +0.15% .. +0.52% | under step 2's +0.5%: a tie |
  | Gemini → combined | 6 | 2,800,644 | 2,798,421 | −0.08% | −0.37% .. +0.21% | `NO_CHANGE` |
  | base → base+rows | 2 | 2,712,635 | 2,747,293 | +1.28% | +0.67% .. +1.89% | accepted, step 1 |
  | Codex → Gemini, game positions | 2 | 2,578,845 | 2,602,544 | +0.92% | +0.51% .. +1.33% | at step 1's +0.9% |

  The board alone, by difference: Codex about +2.0% and Gemini about
  +1.9% over the base, the rest of each arm's gain the rows' +1.28%
  (inferred from three reads, not read as such). The Codex pool's
  builds spread wider than the others', hence its interval.
  *The board's own operations* (`cross-engine-board-v3`, Manta's
  512-position corpus and runner at `D:/code/manta`, three alternating
  rounds pinned to CPU 2, the shipping PEXT flags; ns an operation,
  lower is faster; the delivered Gemini board as a fifth arm):

  | Column | Base | Codex | Gemini delivered | Gemini | Combined |
  |---|---:|---:|---:|---:|---:|
  | legal_gen | 62.9 | 53.9 | 41.2 | 40.1 | 35.3 |
  | capture_gen | 19.1 | 12.1 | 13.2 | 12.3 | 11.9 |
  | quiet_gen | 58.5 | 47.7 | 41.3 | 38.2 | 34.4 |
  | staged_gen | 66.1 | 51.9 | 46.4 | 43.6 | 42.0 |
  | make_unmake | 19.8 | 18.5 | 14.5 | 14.5 | 14.4 |
  | see_captures | 13.5 | 13.4 | 9.5 | 9.9 | 9.9 |
  | see_quiets | 19.1 | 18.9 | 14.1 | 14.4 | 14.3 |
  | table_move_test | 7.3 | 7.4 | 3.9 | 3.8 | 3.8 |
  | board_perft | 4.2 | 2.5 | 3.2 | 3.2 | 3.0 |
  | gives_check | 8.0 | 5.9 | 2.0 | 2.7 | 2.7 |
  | child_legal | 99.4 | 92.0 | 77.9 | 76.7 | 71.9 |
  | child_staged | 118.7 | 101.7 | 95.1 | 93.2 | 90.2 |

  The base and Codex generate captures only in `capture_gen` and
  `staged_gen` (871 moves against 927 with every promotion), so those
  columns favour them slightly; the delivered Gemini board's `see_ge0`
  count of 326 against 325 is the exchange defect repaired here.
  A board's operations a third faster move the engine about 2%: the
  board is about a fifth of the node (RAR-P77's 21.04%).
- **PREDICTION CALIBRATION:**
  - Original prediction (unchanged above): base+rows +1.5% [+0.5%,
    +2.5%]; Codex +3.0% [+2.0%, +4.0%]; Gemini +3.5% [+2.5%, +4.5%];
    combined within ±0.5% of Gemini; Gemini over Codex +0.4% [−0.6%,
    +1.4%], unresolvable with probability about one half.
  - Observed: +1.28%, +3.34%, +3.21%, −0.08% and +0.33%: every one
    inside its band. Gemini's level was overestimated by 0.3, Codex's
    underestimated by 0.3; the screens could not order them, and the
    registered read could not either.
  - Mechanism: the speed comes from the board's operations; the
    bench and the game positions agree on the sign and differ in the
    size of Gemini's lead (0.33% and 0.92%).
  - Instrument: no disturbance; the two step-1 reads against base and
    the six-cycle direct read are mutually consistent within their
    intervals (+3.34 − 3.21 = +0.13 against −0.33 direct, the Codex
    interval ±0.9).
- **Decision:** both boards are kept as candidates; which one stays is
  the maintainer's, on the tie, the change's size and its safety. The
  combination is not kept. Tablebase play and the non-PEXT tiers are
  read before the kept board merges.
- **Maintainer decision 2026-12-12:** Codex's board is kept
  (`board-performance`, b6e8228), on the tie, the size of the change
  (868 lines added to `src/` against 3,650) and its `unsafe` (two
  blocks added against twelve).
- **The two checks owed before it merges, read 2026-12-12 on
  b6e8228 against `70bd065`:**
  1. *Tablebases.* With `RAROG_SYZYGY_PATH` at the 3-6-man set, the
     tablebase tests (`multipv_syzygy`, `syzygy_fixture`, `kpk_syzygy`
     and `behaviour_anchors` with its ignored tests included) give the
     same outcomes on both: all seven tablebase tests pass, and the
     three failures, the same on both, are the open evaluation defects
     their ignore lines name (D.6.25, E.8). With the tables loaded, 123
     positions of at most nine men (the frozen game positions) or seven
     (Manta's corpus), each in a fresh process at `go nodes 400000`,
     print identical search output on both pools' first builds, every
     `info` line and the best move; 105 of them hit the tables.
  2. *The tiers without PEXT.* Plain builds of b6e8228 on `avx2`,
     `sse42` and `base` each reproduce 4,391,755 / EBF 2.341; the
     default test build (the magic backend) passes all 544 tests. The
     `avx2` tier read for speed, four PGO builds an arm: **+2.26%**
     [+1.92%, +2.59%] over the base's `avx2` pool, accepted by step 1,
     no disturbed cycle; the PEXT-only pin tables and packed slider
     writes account for the rest of the PEXT tier's +3.34%, inferred.
     The `sse42` and `base` tiers are not read for speed.
- Artifacts: `local/analysis/artifacts/rar-p78/` (pools, reads,
  `micro/`, the `avx2` pools and read).
