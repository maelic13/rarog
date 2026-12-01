# RAR-P68 — D.13's one-thread speed read: the pawn and non-pawn correction tables shared between a search's threads — REGISTERED 2026-12-01, before any build

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the agent, before the code is
  written and before any build; the read runs when the research session
  opens a timed window, on an idle host.
- Disposition: open
- **Kind:** performance qualification at one thread (PLAN D.13) of a change
  that plays the same at one thread. Evidence layer: pooled-PGO `bench 13`
  nodes a second at one thread. Not Elo. Its four-thread strength is a
  separate read, registered after this one.
- **Baseline / candidate:** `efbd651`, the base of `d13`, whose engine
  inputs equal `b7c06c0`'s, against the commit that shares the tables
  (named here when it is made). The pools are named before the read.
  *Named 2026-12-01:* the candidate is `e870ba9`, one engine commit on
  `3ec07cd`, this registration.

## Mechanism

The pawn table and the two non-pawn tables move from each thread's data to
the search's shared state, their entries `AtomicI16`; the continuation
correction stays per thread. A node reads and trains them through the
reference it already holds to the shared state: no reference count, no
lock, no allocation per node. Training is the same gravity formula as a
relaxed load and a relaxed store, so a racing update may be lost, never
torn. A new game clears them once, not once a thread. Every other owner of
a search (bench, datagen, the texel and tune builds, a one-thread search
with no pool) still owns exactly one set.

**Per-node exception** (`docs/rules/engine.md`): the node reads and trains
the three tables through the search's shared state, one pointer load more a
node, so that the threads of one search learn from one another's
evaluation residuals; the atomics signal those residuals to every thread of
that one search and belong to it alone.

**Not built:** one copy of the tables per NUMA node. This host has a single
NUMA node, so a replicated form could not be read here.

## Prediction (frozen here, before any build)

- `bench 13` exact at one thread: **3,694,298 / EBF 2.324** on the PEXT and
  the magic backend. On x86-64 a relaxed 16-bit load or store is the same
  instruction as today's.
- Pooled-PGO NPS at one thread: **−0.4% to +0.2%**, the cost an extra
  pointer load a node. Probability the read passes: 0.85. Most likely
  failure: code placement moving the node's hot path, not the load itself.
- Memory: 12 MB less for each helper thread (three tables of 4 MiB each).

## Rule (frozen here)

- **PROCESS's no-regression check against −0.5%**, `tools/nps_read.py
  --no-regression`: step 1 passes at −0.1% or above and fails at −0.9% or
  below; between, step 2 (`--extend`, six cycles in all) passes above
  −0.5% and otherwise fails. A fail returns D.13 to `RESEARCH` with the
  change reverted.
- **Validity, fixed beforehand:** the median, over every build and cycle, of
  the spread of a cycle's three runs within a build
  (`analysis/artifacts/d12-reads-2026-11-30/run_spread.py`). Over 1.0% the
  read is noisy and unused; the research session decides what follows.
- A moved one-thread fingerprint returns D.13 to `RESEARCH` before any
  timed read or game (PLAN D.13, maintainer decision 2026-11-20).

## Implementation (2026-12-01, `e870ba9`), before any timing

- `bench 13` **3,694,298 / EBF 2.324** at one thread on the PEXT and the
  magic backend: the prediction's first line holds, so the leaf goes on.
- Debug 566 and release 568 tests pass, the allocation guard
  (`tests/allocation_guard.rs`, Threads 1 and 4) among them; `cargo fmt
  --check` clean; `cargo clippy --all-features --all-targets` 0 warnings,
  which builds the texel, tune and pricing forms.
- Construct tests: training through one thread's handle is read through
  the other's, both ways; the continuation table stays each thread's;
  a new game clears the set for every holder; a pool at Threads=4 holds
  one set with four handles, and at Threads=1 one. Live: with a helper
  given its own tables, three of them fail.
- Four-thread smoke, the PEXT build over UCI: `go depth 14`, `go
  movetime 2000`, `go nodes 2000000`, a clock after `ucinewgame` and `go
  depth 20` in a pawn ending each returned a move; `quit` exit 0.
- Memory, private bytes after `isready` at Hash 16: three helpers took
  95,653,888 bytes on the base and 57,901,056 on the candidate,
  **37,752,832 less, 12.6 MB a helper**; Threads=1 the same on both
  (48.0 MB). Not timed, not a read.

## Amendment before tonight's read (2026-12-01, committed before it runs)

- **The host, an observation:** three self pairs, two four-build pools of
  `b7c06c0` (`pool-b7c06c0` and `pool-b7c06c0-b`, the harness refusing one
  pool on both arms), two cycles each, in
  `analysis/artifacts/d13-reads-2026-12-01/selfpair-1` to `-3`: median run
  spread **1.87%**, **1.92%** and **1.23%**, deltas **−0.31%**, **−3.03%**
  and **−0.40%**, with no engine, build or browser running and the
  harness's processor figure under 4%. Two leads were tested by the
  research session: the display held on (the second pair) and, with it,
  input every 20 seconds (the third). Neither met the limit. The session is
  locked and stays so tonight.
- **The 1.0% limit stays,** so no read tonight can give the registered
  no-regression verdict.
- **Tonight's read is a provisional screen for a gross loss only:** one
  read, `pool-b7c06c0` against `pool-e870ba9`, six cycles whatever step 1
  shows. A gross loss is a six-cycle 95% interval wholly below −0.9%: then
  D.13 stops before any game. Anything else is "no gross loss,
  provisional", and the four-thread gate may start.
- **The registered verdict is still owed,** from a read whose median run
  spread is 1.0% or under, with the maintainer at the PC; D.13 cannot close
  before it.

## Result

Pending the timed window.
