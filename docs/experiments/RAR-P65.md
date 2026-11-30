# RAR-P65 — D.12.6's pooled NPS read: the minor-piece key removed — REGISTERED 2026-11-30, before the pools are built

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, before any pool is
  built; the read is the maintainer's, on an idle host.
- Disposition: rejected — read 2026-11-30: −0.66% (95% −0.88% .. −0.43%),
  an interval wholly below zero; reverted with D.12.2.2's first form, as
  the rule says.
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

## Result (read 2026-11-30, 23:30 to 23:36)

- **A loss by the rule:** **−0.66%**, 95% t-interval **−0.88% ..
  −0.43%**, six cycles, none disturbed (`analysis/artifacts/d12-reads-2026-11-30/read-RAR-P65/`). Host
  CPU 0.2% to 0.4% before each cycle; median run spread 0.50%.
  Per-build medians: base (`b7c06c0`) 2,676,058, 2,678,968, 2,686,762,
  2,682,860; candidate (`a632ed3`) 2,663,518, 2,661,597, 2,663,529,
  2,665,440.
- **Reverted:** `9a78e04` reverts `a632ed3`, after `9e4d649` and
  `afef6aa` revert D.12.2.2's first form, whose record was sized
  without the key. The head's engine inputs then equal `b7c06c0`'s.
- **Observation, not a finding:** all four `a632ed3` builds read below
  all four `b7c06c0` builds, so the difference is a property of that
  source and not scatter among PGO builds. This read and RAR-P66 share
  `pool-a632ed3` (its level 2,663,521 here, 2,665,215 there) and missed
  their predictions in opposite directions by a like amount: here
  −0.66% against −0.1% .. +0.4%, there +1.07% against −0.2% .. +0.5%,
  above its own 0.56% ceiling. A slow middle arm would explain both;
  the read cannot tell a real cost from code placement. The rule was
  frozen for this case, so the loss stands and the change is not kept
  on a layout argument.
- **Calibration:** predicted −0.1% to +0.4%; missed, the sign wrong.
- **Retry trigger:** `Board`'s layout changes for another reason and the
  removal rides in that change's read; void if the key gains a reader.
- **Disposition: rejected.** D.12.6 closes, rejected by its rule.
