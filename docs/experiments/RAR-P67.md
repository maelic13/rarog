# RAR-P67 — D.12.2.2's second form: unmake restores all four derived keys from its record, screen and pooled NPS read — REGISTERED 2026-11-30, before its screen and its pool

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, after the code and
  its deterministic qualification and before any timing of it; the screen
  is the agent's and the read the maintainer's, both on an idle host.
- Disposition: open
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

## Result

Pending its screen and the maintainer's read.
