# RAR-P73 — D.23.1's one-thread speed read: the pawn history shared between a search's threads — REGISTERED 2026-12-02, before any measured build; READ 2026-12-02: pass

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-02 by the agent, after the code was
  written and its tests and `bench 13` passed, before any pool is built or
  any timing is taken. The read runs only on an idle host with the
  maintainer's go-ahead.
- Disposition: accepted — pass: no regression by step 1, **+0.50%** (+0.21% .. +0.78%) pooled-PGO NPS at one thread, two cycles, median run spread 0.51%; possibly code layout, as any move of code.
- **Kind:** performance qualification at one thread (PLAN D.23.1) of a
  change that plays the same at one thread. Evidence layer: pooled-PGO
  `bench 13` nodes a second at one thread. Not Elo. Its four-thread
  strength is a separate gate, registered after this read and before any
  game.
- **Baseline / candidate:** `d241ff3`, the head of `d17` whose engine inputs
  equal `master`'s at `60b37dd` (`git diff 60b37dd d241ff3` over the engine
  paths is empty), against `1b1ed90`, one engine commit on it that shares the
  pawn history. Pools `pool-d241ff3` and `pool-1b1ed90`, four pext PGO builds
  each by `tools/nps_build_pool.ps1`, each from a clean throwaway worktree.

## Mechanism

The pawn history (512 pawn-key rows of 768 entries, 786,432 bytes) moves
from each thread's history tables to the search's shared tables, beside
D.13's keyed correction, behind the one handle every thread already holds;
its entries become `AtomicI16`. The quiet, noisy and continuation histories
and the continuation correction stay each thread's. Training is the same
gravity formula as a relaxed load and a relaxed store, so a racing update
may be lost, never torn; each thread's limit and the pricing build's freeze
still gate its own writes. A new game clears the table once, while no
thread searches; a thread's own clear leaves it.

**Size:** 512 rows at every thread count. The question is whether threads
learn from one another's pawn-structure history, and a fixed size changes
only that; D.13's shared tables are also of fixed size. Stockfish's form,
rows times the next power of two of the threads, would add a second
variable at four threads and is not built.

**Per-node exception** (`docs/rules/engine.md`): the picker reads and the
node trains the table through the search's shared state, one pointer load
more than a thread's own box, so that the threads of one search learn from
one another's quiet moves at a pawn structure; the atomics carry that
history to every thread of that one search and belong to it alone.

## Prediction (frozen here, before any measured build)

- `bench 13` exact at one thread: **3,694,298 / EBF 2.324** on the PEXT and
  the magic backend (checked before this registration, below).
- Pooled-PGO NPS at one thread: **−0.4% to +0.2%**, the cost one pointer
  load more on 4.4 reads and 0.16 writes a node (RAR-P72's counts),
  D.13's measured −0.37% the nearest precedent. Probability the read
  passes: 0.85. Most likely failure: code placement moving the picker's
  hot path, not the load itself.
- Memory: 786,432 bytes less for each helper thread.

## Rule (frozen here)

- **PROCESS's no-regression check against −0.5%**, `tools/nps_read.py
  --no-regression`: step 1 passes at −0.1% or above and fails at −0.9% or
  below; between, step 2 (`--extend`, six cycles in all) passes above
  −0.5% and otherwise fails. A fail stops D.23.1 before any game (its
  falsifier, PLAN): the change is reverted on `d17` and the leaf returns
  to `RESEARCH`.
- **Validity, fixed beforehand, as RAR-P71's:** the harness's quiet wait
  and disturbance rule, and the median, over every build and cycle, of
  the spread of a cycle's three runs within a build
  (`analysis/artifacts/d12-reads-2026-11-30/run_spread.py`), which must be
  1.0% or under. Over it the read is noisy and unused, and is repeated on
  a quieter host; no number is combined across reads.
- A moved one-thread fingerprint returns D.23.1 to `RESEARCH` before any
  timed read or game.

## Implementation (2026-12-02, `1b1ed90`), before any timing

- One engine commit, `1b1ed90`, on `d241ff3`. `bench 13` **3,694,298 / EBF
  2.324** at one thread on the PEXT and the magic backend (non-PGO builds of
  the committed source): the prediction's first line holds, so the leaf
  goes on.
- Debug 567 and release 569 tests pass, the allocation guard among them;
  the `tune` (309) and `pricing` (308) library suites pass, the pawn limit
  test among the first; `cargo fmt --check` clean; `cargo clippy
  --all-features --all-targets` 0 warnings.
- Construct tests: a pawn-history update through one thread's handle is
  read through the other's, both ways; a thread's own clear leaves the
  shared table and a new game clears it for both; a pool at Threads=4
  holds one set of shared tables with four handles, and at Threads=1 one.
- Four-thread smoke, the PEXT build over UCI, Hash 16: `go depth 14`, `go
  movetime 2000`, `go nodes 2000000`, a clock after `ucinewgame` and `go
  depth 20` in a pawn ending each returned a move; `quit` exit 0.
- Memory per helper: predicted, not measured.

Logs in `analysis/artifacts/d231/` (ignored): the four test logs and their
exit codes, both benches, the smoke.

## Result (read 2026-12-02, 23:42 to 23:45)

- **Attempt 1 measured nothing:** `nps_read.py` refused the host before
  step 1, a Basilisk session's count (`basilisk-c45-count`) running. The
  read was then started by a guard
  (`analysis/artifacts/d231/wait_then_read.sh`) once no engine, harness or
  build process had run for 120 s, as attempt 2.
- **Verdict: PASS** by the frozen rule at step 1: **+0.50%**, 95%
  t-interval **+0.21% .. +0.78%**, two cycles
  (`analysis/artifacts/d231/read-RAR-P73-2/`). Step 1 passes at −0.1% or
  above, so step 2 did not run.
- **The host:** CPU 1.3% and 0.2% before the two cycles, 0.3% after; no
  disturbed cycle; median run spread **0.51%** (`run_read.py`, the
  measure of `run_spread.py`), under the 1.0% limit, so the read is valid.
- Per-build medians: base (`d241ff3`) 2,709,422, 2,703,504, 2,712,459,
  2,707,498; candidate (`1b1ed90`) 2,723,413, 2,726,419, 2,722,406,
  2,714,400.

## Calibration

- **The verdict held** (pass, predicted with 0.85).
- **The magnitude missed upward:** +0.50% against a band of −0.4% to
  +0.2%. The assumption that failed is that the extra pointer load would
  be the change's main cost; the read shows none of it. The likeliest
  cause of a gain is code placement or a smaller per-thread structure,
  not the sharing itself, which cannot speed one thread: an instrument or
  layout miss, not a mechanism. It is recorded as possibly code layout,
  and nothing is claimed for one-thread speed beyond "no regression".
