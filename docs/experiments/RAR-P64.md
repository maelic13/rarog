# RAR-P64 — D.12.5's pooled NPS read: the exchange test asks its limit before it looks for a recapturer — REGISTERED 2026-11-30, before the pools are built

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, after the leaf's
  first screen and before any pool is built; the read is the maintainer's,
  on an idle host.
- Disposition: open
- **Kind:** performance qualification of a behaviour-neutral change (PLAN
  D.12.5). Evidence layer: pooled-PGO `bench 13` nodes a second. Not Elo.
- **Baseline / candidate:** `2191ab2` (`d12`, the D.12.0 head) against
  `b7c06c0`, the one commit that makes the change. Both arms read `bench 13`
  **3,694,298 / EBF 2.324** on the PEXT and the magic backend.
- **Build:** `tools/nps_build_pool.ps1 -Arch pext -Builds 4
  -ExpectFingerprint 3694298` in a clean throwaway worktree at each commit,
  `rustc 1.100.0`, MSVC, PGO; the pools in
  `analysis/artifacts/d12-reads-2026-11-30/pool-2191ab2` and `pool-b7c06c0`.

## Mechanism, interactions, invariants

PLAN D.12.5's card, unchanged: the largest gain a recapture can have, the
occupant's value plus a promotion's gain on the last rank, is compared with
the loop's limit before the recapturer search; under the limit the loop ends
with the same answer, so the search is skipped. Every answer is the same
(the fingerprint, the SEE suites, a debug assertion that runs each skipped
search and requires it to end the loop).

## Exposure, stated

Seen before this registration: the leaf's first screen,
`benches/board_v2.rs`'s exchange column, three alternating rounds, PEXT,
unpinned (`analysis/artifacts/d12-screens-2026-11-30/screens-run1.json`):
**+18.31%, +18.40%, +18.62%**, every run's samples within 1.2%. The bench's
SEE calls are captures at threshold 0, not the search's mix, so the screen
says the skip is cheap where it fires, not how much of the search it reaches.

## Prediction (PLAN D.12.5's card, frozen 2026-11-30 before any build)

Pooled-PGO NPS **+0.3% to +1.2%**; no gain shown, probability 0.25 (the
comparison is a new branch, taken 29% of the time). Ceiling 1.35% of search
time, which assumes a skipped search costs what an average one does.

## Rule (frozen here)

PROCESS's two-step read, `tools/nps_read.py`: step 1 accepts at +0.9% or
more and closes `NO_CHANGE` at +0.1% or less; between, step 2 (`--extend`,
six cycles in all) accepts at +0.5% or more with the interval's lower bound
above zero, and otherwise closes `NO_CHANGE`. By the card, an interval that
does not exclude zero reverts the change. A disturbed step is repeated by
the harness's rule. `NO_CHANGE` reverts `b7c06c0`.

## Result

Pending the maintainer's read.
