# RAR-P86 — Toolchain update rustc 1.100.1 -> 1.101.0: the exact fingerprint, whether the instructions change, and the speed read if they do — REGISTERED 2026-12-27, before any build

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-27 by the agent, at the maintainer's
  request of that day, before either arm is built. A between-units change on
  the branch `rust-1.101.0`, from `master` at `ffeecbc3`, before F.1 begins.
- **Kind:** performance qualification of a build change. The engine source
  does not change; every build must bench **1,951,663 / EBF 2.216**.
- Disposition: open — registered, not read.
- **Use:** the record of what the bump costs. No decision waits on its sign:
  Rarog follows the latest stable Rust, and a measured slowdown does not
  revert a bump (PROCESS, *Toolchain updates*).
- **Compilers.** Base `rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5, the
  current pin. Candidate `rustc 1.101.0 (4fe83d837 2026-12-22)`, LLVM 23.1.8,
  from `rustc -Vv` of both. A feature release with an LLVM patch step, as
  RAR-P58's was.

## Arms

The same engine source, built from clean trees by `tools/nps_pool.py build
<dir> --bench 1951663 --builds 2 --revision <sha>`, and again with
`-- --no-pgo`, in `local/analysis/artifacts/toolchain-1.101.0/`:

- **Base:** this registration's commit, `rust-toolchain.toml` at `1.100.1`:
  `pool-1.100.1` and `plainpool-1.100.1`.
- **Candidate:** the pin commit, which changes `rust-toolchain.toml`'s channel
  and `rust-version` in `Cargo.toml` and `tools/donor-eval/bridge/Cargo.toml`:
  `pool-1.101.0` and `plainpool-1.101.0`. A lint fix the new compiler demands
  lands as its own exact commit before the pin.

## The reads

1. **The code.** `python tools/diag/code_compare.py <base pool> <candidate
   pool>` for each mode. The same instructions in both: no timed read, and the
   record says how much moved.
2. **The speed, only if the instructions differ in either mode.** Two more PGO
   builds an arm make pools of four, and the ordinary read follows on an idle
   host: `python tools/nps.py read --base <pool> --cand <pool> --out <dir>
   --across-builds --no-regression`, with PROCESS's verdict (*Speed reads*):
   two cycles pass at −0.1% or more and fail at −0.9% or less, otherwise
   `extend` to six. The plain builds are not timed.

## Qualification on the new compiler

PROCESS's list (*Toolchain updates*, point 4), each once on the final state.
The Windows ARM64 linker override is not retested here: it needs the ARM host.

## PRE-REGISTERED PREDICTION (frozen 2026-12-27, before any build)

- **Fingerprint:** exact on both compilers, 0.99. A mismatch stops the update
  and is investigated, never taken as a new fingerprint.
- **Code:** the instructions differ in both modes, 0.85: LLVM moves by three
  patch releases and the standard library by a feature release.
- **PGO speed:** **−0.1%**, 80% band **[−0.7%, +0.5%]**; a pass at two or six
  cycles 0.85. Basis: RAR-P58, the same kind of step, read −0.24%.
- **Most likely failure mode:** one hot function's inlining or block layout
  changes, a few tenths of a percent of either sign.
- **Evidence layer:** nodes a second on game positions, not Elo. A compiler
  change gets no strength gate (maintainer decision 2026-10-21).
