# RAR-P65 — D.12.6's pooled NPS read: the minor-piece key removed — REGISTERED 2026-11-30, before the pools are built

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, before any pool is
  built; the read is the maintainer's, on an idle host.
- Disposition: open
- **Kind:** performance qualification of a behaviour-neutral removal (PLAN
  D.12.6). Evidence layer: pooled-PGO `bench 13` nodes a second. Not Elo.
- **Baseline / candidate:** `b7c06c0` (D.12.5) against `a632ed3`, the one
  commit that removes the key; read alone against the commit before it.
  Both arms read `bench 13` **3,694,298 / EBF 2.324** on the PEXT and the
  magic backend.
- **Build:** as RAR-P64; the pools `pool-b7c06c0` (shared with RAR-P64)
  and `pool-a632ed3` in `analysis/artifacts/d12-reads-2026-11-30/`.

## Mechanism

Every piece change toggled `minor_hash` through one of three masked XORs;
nothing in the engine had read it since PR #20 (`94d7f72`). The field, its
mask column, `minor_key()`, the consistency check's line and the tests'
fields are gone, and the `Board` guard falls from 264 to 256 bytes.

## Exposure, stated

The card sets no `board_v2` screen for this leaf. Its make/unmake column was
run beside D.12.5's screen and reported only
(`analysis/artifacts/d12-screens-2026-11-30/screens-run1.json`):
**−5.93%, −3.85%, −1.33%**, every run's samples within 0.7%. Nothing is
decided from it.

## Prediction (PLAN D.12.6's card, frozen 2026-11-30 before any build)

Pooled-PGO NPS **−0.1% to +0.4%**, likely under the read's resolution.
Ceiling 0.41% of search time.

## Rule (PLAN D.12.6's card, frozen 2026-11-30)

As a removal of unread state the change stays unless its read shows a loss:
an interval wholly below zero. The read runs both of PROCESS's steps (two
cycles, then `--extend` to six) whatever step 1 shows, and the rule reads
the six-cycle interval. A disturbed step is repeated by the harness's rule.
A loss reverts `a632ed3`, and with it D.12.2.2 (`5793e9a`, `9f3c512`), whose
record was sized without the key: that case goes back to PLAN, not to a
rebuilt record.

## Result

Pending the maintainer's read.
