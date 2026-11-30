# RAR-P66 — D.12.2.2's pooled NPS read: unmake restores the derived keys from its record — REGISTERED 2026-11-30, before the pools are built

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, after the leaf's
  first screen and before any pool is built; the read is the maintainer's,
  on an idle host.
- Disposition: observation — read 2026-11-30: +1.07% (95% +0.71% .. +1.43%)
  against `a632ed3`, accepted by step 1; the change is not in the tree,
  reverted with D.12.6 by RAR-P65's rule.
- **Kind:** performance qualification of a behaviour-neutral change (PLAN
  D.12.2.2). Evidence layer: pooled-PGO `bench 13` nodes a second. Not Elo.
- **Baseline / candidate:** `a632ed3` (D.12.6) against `9f3c512`. The
  leaf is two commits: `5793e9a` raises the `UnmakeInfo` footprint bound
  from 24 to 48 bytes and changes no generated code, and `9f3c512` makes the
  change. The guard was committed before the screen, because the larger
  record cannot compile under the old bound; this record carries the
  screen's numbers. `92d3487` above them adds tests only. Both arms read
  `bench 13` **3,694,298 / EBF 2.324** on the PEXT and the magic backend.
- **Build:** as RAR-P64; the pools `pool-a632ed3` (shared with RAR-P65)
  and `pool-9f3c512` in `analysis/artifacts/d12-reads-2026-11-30/`.

## Mechanism, invariants

Make saves the pawn key and both non-pawn keys in the undo record (24 bytes
more, 48 in all: `size_of::<UnmakeInfo>() == 48` checked on this target) and
unmake restores them, its piece changes no longer toggling them. Debug
builds still toggle them and assert that the recomputation equals the
record; `tests/board_differential.rs` rebuilds every derived key after each
make and unmake; with a stored key corrupted on purpose the assertion fails
both differential tests. A 240-ply stack of 48-byte records is 11.25 KiB.

## Exposure, stated

The leaf's first screen, `board_v2`'s make/unmake column, three alternating
rounds (`analysis/artifacts/d12-screens-2026-11-30/`). The host was
disturbed in bursts its CPU measure did not show (1% to 5%); a run whose
seven samples on the column spread more than 2% is counted disturbed.
Clean rounds: **+2.22% and +1.57%** (run 1, unpinned) and **+1.61%** (run
3, pinned to one core at high priority); disturbed: run 1's third (−25.99%),
run 2's three (+0.73%, −0.34%, +6.81%), run 3's second and third (+3.62%,
−0.43%). No clean round lost, so the card's stop (a loss in all three) does
not fire.

## Prediction (PLAN D.12.2.2's card, frozen 2026-11-30 before any build)

Pooled-PGO NPS **−0.2% to +0.5%**; make's added stores count against
unmake's saving. Ceiling 0.56% of search time with the minor-piece key gone.

## Rule (frozen here)

PROCESS's two-step read, as RAR-P64's: step 1 accepts at +0.9% or more and
closes `NO_CHANGE` at +0.1% or less; between, step 2 accepts at +0.5% or
more with the lower bound above zero, otherwise `NO_CHANGE`. A disturbed
step is repeated by the harness's rule. `NO_CHANGE` reverts `9f3c512` and
then `5793e9a`, two plain reverts.

## Result (read 2026-11-30, 23:36 to 23:38)

- **Step 1:** **+1.07%**, 95% t-interval **+0.71% .. +1.43%**, two
  cycles, none disturbed (`analysis/artifacts/d12-reads-2026-11-30/read-RAR-P66/`), "accepted by step 1".
  Host CPU 0.2% to 0.3%; median run spread 0.44%. Per-build medians:
  base (`a632ed3`) 2,657,773, 2,673,154, 2,662,566, 2,667,368;
  candidate (`9f3c512`) 2,697,556, 2,693,636, 2,687,756, 2,695,587.
- **It stands as a measurement against `a632ed3` only.** RAR-P65's rule
  reverted D.12.6, and with it this form (`9e4d649`, `afef6aa`), whose
  record was sized without the minor-piece key.
- **Observation:** above the prediction (−0.2% to +0.5%) and above its
  own 0.56% ceiling. Its base pool is RAR-P65's candidate, whose four
  builds all read below the commit before it; a slow middle arm would
  explain both reads' misses (RAR-P65's result).
- **Calibration:** predicted −0.2% to +0.5%; missed high, on a base the
  chain's other read found slow.
- The leaf went on in a second form, which keeps the key: RAR-P67.
