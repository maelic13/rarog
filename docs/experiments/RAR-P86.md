# RAR-P86 — Toolchain update rustc 1.100.1 -> 1.101.0: the exact fingerprint, whether the instructions change, and the speed read if they do — REGISTERED 2026-12-27, before any build; READ 2026-12-27: the instructions differ, the speed not judged

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-27 by the agent, at the maintainer's
  request of that day, before either arm is built. A between-units change on
  the branch `rust-1.101.0`, from `master` at `ffeecbc3`, before F.1 begins.
- **Kind:** performance qualification of a build change. The engine source
  does not change; every build must bench **1,951,663 / EBF 2.216**.
- Disposition: accepted — the fingerprint exact on both compilers and every
  check passed; the instructions differ in both modes; three speed reads void
  for their cycles, the last at −0.27% [−0.79%, +0.25%].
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

## Result / disposition

**The update stands: the fingerprint exact, every check passed, the
instructions different, and the speed not judged.** Three reads were void by
PROCESS's rule, since both arms' two cycles lay about 2% apart in each.

- **Commits** (on `rust-1.101.0`, landed as `1828175`): registration
  `2d62297b`; pin `2fab67ec`, the channel and the two `rust-version` lines.
  The new compiler demanded no fix.
- **Pools** (`local/analysis/artifacts/toolchain-1.101.0/`): every build from
  a clean tree at **1,951,663**; each mode one stamp-free image a compiler.
- **The code** (`code-pgo.txt`, `code-plain.txt`): different in both modes.
  PGO 1,265 chunks and 155,135 instructions against 1,288 and 155,742, 183
  chunks only in the base and 206 only in the candidate; plain 1,220 and
  158,877 against 1,243 and 159,631, 188 and 211.
- **The speed**, the runner's figures, the candidate against the base:

  | Read | Figure | Why it is not judged |
  |---|---|---|
  | `read` | +0.58% [−2.86%, +4.02%] | cycles over 1% off in both arms; one 1.100.1 file about 4% slow |
  | `read-repeat` | +1.04% [−1.61%, +3.68%] | the same, and the same file slow again |
  | `read-rebuilt`, that file replaced by a new build | −0.27% [−0.79%, +0.25%] | cycles over 1% off in both arms |

  The slow file was the same image as its siblings, as in RAR-P83. The third
  read had no slow build and is the best of the three, but it decides
  nothing. Its one repeat was not run: the desktop was in use, the level
  moved by 2% in every read, and no decision waits for the figure. On an
  idle host it is

  `python tools/nps.py read --base local/analysis/artifacts/toolchain-1.101.0/pool4b-1.100.1 --cand local/analysis/artifacts/toolchain-1.101.0/pool4-1.101.0 --out local/analysis/artifacts/toolchain-1.101.0/read-idle --repeat-of local/analysis/artifacts/toolchain-1.101.0/read-rebuilt --label "RAR-P86 PGO idle" --across-builds --no-regression`
- **Qualification on 1.101.0** (`verify/`, at the pin's content): `cargo fmt
  --check` exit 0; clippy with all features, with none, on xtask, on the tuner
  and on the PEXT configuration at 0 warnings; `cargo test -p rarog` 411
  passed, 0 failed, 17 ignored; `--features texel --lib` 195 and `--features
  tune --lib` 199 passed; `cargo test -p xtask` 71 passed; the tuner 24
  passed; `cargo build --release` then `bench 13` 1,951,663 / EBF 2.216. The
  PGO path of `tools/build_test.py` is what built the pools. A universal build
  held each tier's instruction contract and benched the fingerprint on all
  four tiers.
- **Not tested:** the Windows ARM64 linker override and every host but this
  one; the pull request's checks cover Linux and macOS.
- **Features:** surveyed in `analysis/rust_1.101_features_2026-12-27.md`; two
  adopted after the pin, neither in per-node code.

**Prediction calibration, appended after exposure.** The fingerprint exact
(0.99) and the instructions different in both modes (0.85): hits. A pass at
two or six cycles (0.85): not resolved, a miss of the instrument, not of sign
or size; the third read's figure lies inside the predicted band.

**Retry trigger:** the next pinned bump, or an idle host for the read above.
