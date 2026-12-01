# RAR-P67 — D.12.2.2's second form: unmake restores all four derived keys from its record, screen and pooled NPS read — REGISTERED 2026-11-30, before its screen and its pool

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, after the code and
  its deterministic qualification and before any timing of it; the screen
  is the agent's and the read the maintainer's, both on an idle host.
- Disposition: accepted — the resume read on a quiet host (2026-12-01),
  +0.58% (+0.25% .. +0.92%), six cycles, median run spread 0.44%,
  accepted by the frozen two-step rule; under +1%, so possibly code
  layout. Both commits are re-applied (`afb2ca3`, `2a17472`). Deferred
  before it, after three reads that were each noisy (the Result below).
- **Kind:** performance qualification of a behaviour-neutral change (PLAN
  D.12.2.2, its second and last form). Evidence layer: `board_v2`'s
  make/unmake column, then pooled-PGO `bench 13` nodes a second. Not Elo.
- **Why a second form:** the first form (`9f3c512`, RAR-P66) was sized
  without the minor-piece key and was reverted with D.12.6 by RAR-P65's
  rule (`9e4d649`, `afef6aa`, `9a78e04`). The research session sent the
  leaf back once, in the form that keeps the key (2026-11-30); a miss closes
  it.
- **Baseline / candidate:** `9a78e04` (the reverted head) against
  `ce8ec5e`. The leaf is two commits: `51e378c` raises the `UnmakeInfo`
  footprint bound from 24 to 56 bytes and changes no generated code, and
  `ce8ec5e` makes the change. Both read `bench 13` **3,694,298 / EBF 2.324**
  on the PEXT and the magic backend.
- **The baseline's binaries are reused.** `9a78e04`'s engine inputs equal
  `b7c06c0`'s: `git diff --stat b7c06c0 9a78e04 -- src build.rs Cargo.toml
  Cargo.lock benches xtask .cargo rust-toolchain.toml vendor
  tools/nps_build_pool.ps1` is empty (only `tests/see_pins.rs` differs, test
  code). The rules rebuild only when source, features, toolchain or build
  settings change, so the base arm is RAR-P64's `pool-b7c06c0` and the
  screen's `board_v2-b7c06c0.exe`, both built with this toolchain.
- **Build:** the candidate's pool by `tools/nps_build_pool.ps1 -Arch pext
  -Builds 4 -ExpectFingerprint 3694298` in a clean throwaway worktree at
  `ce8ec5e`, `rustc 1.100.0`, MSVC, PGO, into
  `analysis/artifacts/d12-reads-2026-11-30/pool-ce8ec5e`; its screen binary
  `analysis/artifacts/d12-screens-2026-11-30/board_v2-ce8ec5e.exe` (PEXT,
  release profile).

## Mechanism, invariants

Make saves the pawn key, the minor-piece key and both non-pawn keys in the
undo record (32 bytes more, 56 in all: `size_of::<UnmakeInfo>() == 56` on
this target, 13,440 bytes at 240 plies) and unmake restores them, its piece
changes no longer toggling them. Debug builds still toggle them and assert
that the recomputation equals the record; with the stored minor key
corrupted on purpose the assertion fails both tests of
`tests/board_differential.rs`. Debug 562 and release 564 tests pass,
clippy shows no warning.

## Competing explanations

Code placement: PGO builds of one source share a layout, and an accept
under +1% may be layout (PROCESS). The first form's read is no guide in
either direction: RAR-P66's +1.07% stood against a base, `a632ed3`, whose
four builds all read below the four of the commit before it (RAR-P65), and
it lay above its own 0.56% ceiling.

## Exposure, stated

Nothing of this form had been timed when this was written. Seen before:
the first form's screen (`board_v2`'s make/unmake column, clean rounds
+2.22%, +1.57%, +1.61%) and its read, RAR-P66, +1.07% against `a632ed3`.

## Prediction (frozen here, before the screen)

- **Screen:** the make/unmake column gains, +0.5% to +2.5% a round; the
  record is 8 bytes larger than the first form's, which gained 1.6% to 2.2%.
- **Pooled-PGO NPS:** **−0.2% to +0.6%**, most likely about +0.3%. The
  ceiling is D.12.0's 0.78% of the samples, unmake's derived-key work with
  the minor-piece key present (RAR-P63), from which make's four added stores
  are taken. Probability the read accepts: 0.3. Most likely failure: a real
  gain under the read's resolution, so step 2 closes `NO_CHANGE`; next, the
  added stores cancel the saving.

## Rule (frozen here)

- **Screen:** `board_v2`'s make/unmake column, three alternating rounds, each
  run pinned to logical CPU 8 at high priority (affinity read back), as the
  first form's third run. A round whose seven samples on the column spread
  more than 2% is disturbed and repeated. A loss in all three clean rounds
  stops the leaf: `NO_CHANGE`, no pool.
- **Read:** PROCESS's two-step read, `tools/nps_read.py`: step 1 accepts at
  +0.9% or more and closes `NO_CHANGE` at +0.1% or less; between, step 2
  (`--extend`, six cycles in all) accepts at +0.5% or more with the
  interval's lower bound above zero, otherwise `NO_CHANGE`. An accept under
  +1% is recorded as possibly code layout. A disturbed step is repeated by
  the harness's rule.
- **On `NO_CHANGE`:** two plain reverts, `ce8ec5e` then `51e378c`, and
  D.12.2.2 closes `NO_CHANGE`. No third form, no hybrid record, and no
  combined read against `b7c06c0`.

## Amendment before the repeat (2026-11-30, 23:59, committed before it runs)

- **The screen ran and stands:** `board_v2`'s make/unmake column, pinned to
  logical CPU 8 at high priority, every round clean (spreads 1.002, 1.010,
  1.011): **−2.86%, +0.12%, −0.10%**. Not a loss in all three, so the stop
  does not fire (`analysis/artifacts/d12-screens-2026-11-30/screens-p67-pinned.json`).
- **The first read is void and set aside** as
  `analysis/artifacts/d12-reads-2026-11-30/read-RAR-P67-noisy-1/`. Its
  "accepted by step 1" (+1.19%, interval −0.37% .. +2.75%) is not used. The
  ground is the measurement rule's own, not its result: the host was not
  idle. During the read the maintainer typed in both agent sessions, the
  research session sent three messages and ran a shell command (23:56), and
  the harness's CPU figure (0.3% to 1.0%) did not show it. Evidence: the
  median spread of a cycle's three runs within a build was **2.09%** (90th
  percentile 5.34%, maximum 12.37%, 10 of 16 over 2%), against **0.44% to
  0.58%** on tonight's clean reads (RAR-P64's final read, RAR-P65, RAR-P66)
  and **1.40% and 2.63%** on RAR-P64's two disturbed tries; its interval was
  about four times step 1's designed ±0.4%.
- **The noise measure, fixed before the repeat:** the median, over every
  build and cycle, of the spread (largest over smallest, minus one) of a
  cycle's three runs within a build, by
  `analysis/artifacts/d12-reads-2026-11-30/run_spread.py`. A repeat over
  **1.0%** is noisy.
- **The repeat:** the read only, the same pools and steps, with both agent
  sessions and every agent silent until it ends. A clean repeat decides by
  the frozen two-step rule above, whatever it shows. No third read. A noisy
  repeat decides nothing: the leaf is held and the research session told,
  since with nothing else running it would mean the host itself is disturbed.

## Second amendment, before the third and final read (2026-12-01, committed before it runs)

- **The repeat is set aside, unused,** as
  `analysis/artifacts/d12-reads-2026-11-30/read-RAR-P67-noisy-2/` (00:02 to
  00:08, both agent sessions silent, no engine, build or harness process,
  CPU 0.1% to 0.6% before each cycle). It read +0.56%, interval +0.12% ..
  +1.00%, six cycles, the harness's verdict "accepted"; by the measure fixed
  above it is noisy: median run spread **1.0011%**, over the 1.0% limit
  (90th percentile 2.58%, maximum 3.40%, 11 of 48 runs over 2%; by cycle
  0.64%, 1.40%, 1.97%, 1.37%, 0.71%, 0.89%). The limit is not moved.
- **Leads on the host, untested:** `SystemSettings.exe` started at 00:03:14,
  in the noisy cycles, with no one at the PC; the time service logged event
  158 at 00:03:28; Kernel-Power 566, a session state change (probably the
  display going idle), came at 23:58:20, before both RAR-P67 reads, and
  every clean read tonight ran before it.
- **A third and final read:** the same pools and steps, the same noise
  measure and limit (`run_spread.py`, a median over 1.0% is noisy), started
  after `SystemSettings.exe` is gone and the host is quiet, with both
  sessions silent. If clean, it decides by the frozen two-step rule,
  whatever it shows.
- **If it is noisy too:** no fourth read. Two plain reverts, `ce8ec5e` then
  `51e378c`, so the tree holds only accepted code, and D.12.2.2 stays open
  in PLAN, held for a valid read on a quiet host, all three reads on
  record. That is neither `NO_CHANGE` nor an accept.

## Result (2026-12-01)

- **Screen:** passed (the first amendment above).
- **Three reads, none valid** (`run_spread.py`'s median over 1.0% is
  noisy):

  | Read | Time | Delta, 95% interval | Median run spread | Tool's verdict |
  |---|---|---|---|---|
  | `analysis/artifacts/d12-reads-2026-11-30/read-RAR-P67-noisy-1/` | 11-30 23:55 to 23:57 | +1.19%, −0.37% .. +2.75% (2 cycles) | 2.09% | accepted by step 1 |
  | `analysis/artifacts/d12-reads-2026-11-30/read-RAR-P67-noisy-2/` | 12-01 00:02 to 00:08 | +0.56%, +0.12% .. +1.00% (6 cycles) | 1.0011% | accepted |
  | `analysis/artifacts/d12-reads-2026-11-30/read-RAR-P67/` | 12-01 00:41 to 00:47 | +0.76%, +0.42% .. +1.10% (6 cycles) | 1.48% | accepted |

  The third ran with both agent sessions silent, nothing else running,
  host CPU 0.2% to 0.6% before each cycle and `SystemSettings.exe`
  present with all 62 threads suspended (0 ms of CPU over a minute);
  its spread stayed near 1.5% in every cycle (1.63%, 1.80%, 1.73%,
  1.30%, 1.37%, 1.30%), against 0.44% to 0.58% for tonight's clean
  reads before 23:58. None of the tool's verdicts is used. All three
  leaned the candidate's way: an observation, not a result.
- **The host, an untested lead:** the first read's noise is put down to
  the agent sessions, active during it (the first amendment). The second
  and third, with the sessions silent, both came after Kernel-Power event
  566 at 23:58:20, a session state change (probably the display going
  idle); every read before 23:55 was clean once the browser was closed,
  and the harness's CPU figure stayed under 1% throughout.
- **Applied by the second amendment's rule:** no fourth read. `a4de92b`
  reverts `ce8ec5e` and `6c2df60` reverts `51e378c`, so the tree holds
  only accepted code (its engine inputs equal `9a78e04`'s). The pools
  and the screen binaries are kept.
- **Calibration:** none; no valid read.
- **Disposition: deferred.** D.12.2.2 is held, neither `NO_CHANGE` nor
  accepted. Resume condition: one read of `pool-ce8ec5e` against
  `pool-b7c06c0` on a quiet host whose median run spread is at most
  1.0%, decided by the frozen two-step rule; an accept re-applies
  `51e378c` and `ce8ec5e`. The maintainer schedules it.

## The resume read (2026-12-01, the maintainer's clean read)

The maintainer ran it at the PC, the session unlocked, with nothing else
working, on the morning of 2026-12-01. It was the last of three reads by
`analysis/artifacts/d13-reads-2026-12-01/run_clean_reads.py` (the
research session's, ignored), each refused if the host check before
them is noisy. The agent read the files.

**The host check,** `analysis/artifacts/d13-reads-2026-12-01/selfpair-clean1`:
two pools of `b7c06c0`, two cycles, median run spread **0.79%**
(`run_spread.py`), under the 1.0% limit.

**The read,** `analysis/artifacts/d12-reads-2026-11-30/read-RAR-P67-resume-clean1`:
base `pool-b7c06c0`, cand `pool-ce8ec5e`, the two-step rule. Median run
spread **0.44%** (`run_spread.py`), so valid. Its `read.txt`:

```
cycles 6; CPU before each: [0.7, 0.3, 0.4, 0.3, 0.5, 0.5]; after 0.3
levels: base 2,675,345  cand 2,690,922
delta +0.58%  95% t-interval +0.25% .. +0.92% (t 2.447, df 6)
disturbed cycles: none
verdict: accepted
```

- **Accepted by the frozen rule.** Step 1 fell between +0.1% and
  +0.9%, so the read went to six cycles. Step 2: +0.58% is at least
  +0.5%, and the interval's lower bound (+0.25%) is above zero.
- **Under +1%,** so it is recorded as possibly code layout
  (PROCESS).
- **The margin, plainly:** +0.58% is 0.08 points above the +0.5%
  line. In the same session the host check put two pools of one commit
  0.49% apart (`pool-b7c06c0-b` below this read's base
  `pool-b7c06c0`). The verdict stands on the pools named before the
  read; no rule is reinterpreted.
- **Calibration:** the prediction, −0.2% to +0.6% (most likely about
  +0.3%; acceptance 0.3), held near its upper edge. All four reads
  leaned the candidate's way; the three noisy ones remain unused.
- **Applied:** `6c2df60` reverted (`afb2ca3`, restoring `51e378c`),
  then `a4de92b` reverted (`2a17472`, restoring `ce8ec5e`). The engine
  inputs equal `ce8ec5e`'s, and `bench 13` reads 3,694,298 / EBF 2.324
  on the PEXT and the magic backend. D.12.2.2 is done.
