# RAR-P78 — Three boards on one tree: Codex's `board-performance`, Gemini's board in `board-v2-engine` and their combination, pooled PGO read against `e4-rebuild`

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-11 by the agent at the maintainer's
  request, before any pool below was built and before any pooled read.
  The reads run on the maintainer's idle host. Zero games.
- **Kind:** performance qualification of behaviour-neutral board changes.
  Evidence layer: nodes a second on `bench 13` and on the frozen game
  positions; none is Elo.
- Disposition: open
- **Research question:** two agents rebuilt the board from `e4-rebuild` at
  `70bd065`: Codex tuned the existing board (`board-performance`), Gemini
  wrote a new one (`board-v2`, `ec758f4`). Which is fastest in the engine,
  by how much, and does a combination beat both?
- **The arms, every one at `bench 13` 4,391,755 / EBF 2.341:**

  | Arm | Revision | What it is |
  |---|---|---|
  | base | `70bd065` (`e4-rebuild`) | the board of the day |
  | base+rows | `f9b2fec` (`board-base-rows`, local) | the base with Codex's prepared quiet-history rows (`976b062`), the one change in either branch that is not board code; attribution only |
  | Codex | `b6e8228` (`board-performance`, engine source `a667bb6`) | as delivered; its rows included |
  | Gemini | `702e57d` (`board-v2-engine`, local) | `ec758f4` repaired and used: the null-move gate's capture test (`5da7d79`), the exchange test's king recapture after a discovered check (`41e7e4e`), the search's generation order (`a70e0b5`), both kings' blockers and the check squares cached on the board and read by the evaluation and the search (`51ecaad`), the type bitboards read for both colours (`6cc0c3b`), Codex's rows (`e25548c`) and the diagnostic counter (`702e57d`) |
  | combined | `db12e61` (`board-combined`, local) | Gemini with Codex's packed slider writes (`a667bb6`'s dense emission) |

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
- Result: (appended after the reads)
- **PREDICTION CALIBRATION (append after exposure):**
- Artifacts: `local/analysis/artifacts/rar-p78/`.
