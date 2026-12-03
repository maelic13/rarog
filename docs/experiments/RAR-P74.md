# RAR-P74 — Toolchain update rustc 1.100.0 -> 1.100.1: the exact fingerprint, pooled PGO NPS, and whether the code changed — REGISTERED 2026-12-03, before any build; READ 2026-12-03 by the code: the same instructions, no timed read

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-03 by the agent, at the maintainer's
  request, before either arm is built. A between-units change, first in
  PLAN's order of work after `d17` landed as `e81a366` (maintainer's word,
  2026-12-03), on the branch `rust-1.100.1`.
- **Kind:** performance qualification of a build change. The engine source
  does not change; every build must bench **3,694,298 / EBF 2.324**, the
  development fingerprint since `64993ff`.
- Disposition: accepted — the fingerprint exact on both compilers; the
  PGO and plain builds of the two compilers carry the same instructions,
  placed differently; no timed read, by the maintainer's decision of
  2026-12-03, taken after registration and before any read.
- **Why:** PROCESS, *Toolchain and harness notes*: Rarog follows the latest
  stable Rust (maintainer decision 2026-10-21); a bump is qualified and its
  speed read and recorded, and a measured slowdown does not revert it. The
  read feeds that record and nothing else: no decision waits on its sign.
  `rustup check` on 2026-12-03 reports stable **1.100.1 (20ddd0171
  2026-11-25)**.
- **Compilers.** Base `rustc 1.100.0 (0ef1bc386 2026-11-09)`, LLVM 23.1.5,
  the current pin. Candidate `rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM
  23.1.5, read from `rustup run stable rustc -Vv` before registration. A
  point release on the same LLVM: the smallest step a pinned bump can be.

## A confound found while registering

The design of RAR-P58 assumed that four PGO builds of one tree are four
different binaries, each with its own build luck, which is what makes a
pool and the t-interval on its per-build medians meaningful (RAR-P17,
RAR-P18, RAR-P32). Hashing the archived pools with the link's own stamps
zeroed (`Get-PeContentHash`, the function `tools/nps_build_pool.ps1`
already uses for its plain builds), and hashing each PE section apart,
says that no longer holds:

- Every four-build PGO pool archived since 2026-11-23 under
  `local/analysis/artifacts/` (`d161`, `d162`, `d163`, `d8-2026-11-24/pools/7ff5f2f` and
  `d8-2026-11-24/pools/e1e64cf`, the five `d12-reads` pools, the two `d13-reads`
  pools, both `d211` pools, both `d231` pools) holds **one** `.text`
  section four times; for `d231`'s two pools the whole stamp-free image is
  identical. One pool, `d8-2026-11-24/pools/94c344a`, holds two images, three copies
  and one.
- The pool script's guard against this ("IDENTICAL binaries in the pool
  ... the PGO profile did not vary") compares whole-file SHA-256, which
  the linker's time stamp and PDB GUID make unique on every link, so it
  cannot fire.

The profile training is evidently deterministic now: a one-thread `bench`
at a fixed depth produces the same counts every time. So a pool of four
is one binary per arm, read in four sets of processes. Its interval
covers process noise, not layout or profile luck. For this read that is
the right quantity, because the shipped binary of each compiler is that
one deterministic build; for a read of a code change it means an accept
below about +1% says nothing about whether another layout would keep it
(PROCESS already records such accepts as possibly code layout). The
confound is reported to the maintainer with this registration; the guard
and the method are not changed here.

## Arms

The same engine source, built from a clean tree.
- **Base:** this registration's commit, `rust-toolchain.toml` at
  `1.100.0`, built before the pin is touched.
- **Candidate:** the pin-bump commit, which changes only
  `rust-toolchain.toml`'s channel. `Cargo.toml`'s `rust-version` stays
  `1.100`, which a point release satisfies. A lint fix the new compiler
  demands, if any, lands as its own exact engine commit before the
  candidate pools, and the candidate is built at that head; the
  fingerprint must still match.

Pools by `pwsh -File tools/nps_build_pool.ps1 -Arch pext -Builds 4
-ExpectFingerprint 3694298`, in `local/analysis/artifacts/toolchain-1.100.1/`:
- **PGO:** `pool-<rustc>`, four pext PGO builds; the shipped
  configuration and the read that is recorded.
- **Plain:** `plainpool-<rustc>`, the same with `-NoPgo`; built for the
  code comparison below, read only if that comparison asks for it.

## Diagnostics before any timed read

Each recorded with its command and exit status, in the artifact folder:

1. **Determinism within an arm.** `Get-PeContentHash` of every copy in
   each PGO pool. Predicted: one image a pool. Two or more is recorded and
   the pool is read as it is.
2. **Did the code change?** Each PE section hashed apart
   (`pe_sections.py`, archived beside the pools) for the plain pools of
   the two compilers. If their `.text` sections are identical, no plain
   timed read is run: identical code cannot differ in speed beyond
   process noise, and the PGO read is then the only number. If they
   differ, the plain read runs as RAR-P58's did, as a measurement.
3. The same comparison for the PGO pools, recorded as an observation.

## The read

On a host the guard reads idle, the session idle and nothing else running:

- `python tools/nps_read.py --base local/analysis/artifacts/toolchain-1.100.1/pool-1.100.0 --cand local/analysis/artifacts/toolchain-1.100.1/pool-1.100.1 --out local/analysis/artifacts/toolchain-1.100.1/read --label "RAR-P74 PGO" --no-regression`
- Only if diagnostic 2 finds different `.text`:
  `python tools/nps_read.py --base local/analysis/artifacts/toolchain-1.100.1/plainpool-1.100.0 --cand local/analysis/artifacts/toolchain-1.100.1/plainpool-1.100.1 --out local/analysis/artifacts/toolchain-1.100.1/plain-read --label "RAR-P74 plain"`

`--no-regression` as in RAR-P58: step 1 passes at −0.1% or above and fails
at −0.9% or below; only in between, `--extend` adds four cycles once and
the line is −0.5%. A fail is recorded and does not revert the pin. A
disturbed read is repeated, not interpreted.

## Qualification on the new compiler

Each once on the final state: `cargo fmt --check`; `cargo test` debug and
`--release`; `cargo test --release --features texel --lib` and
`--features tune --lib`; `cargo clippy --all-features --all-targets` and
`cargo clippy --all-targets` at zero warnings; `cargo clippy -p xtask
--all-targets` and `cargo test -p xtask`; `cargo build --release` then
`bench 13` at **3,694,298 / EBF 2.324**; `tools/build_test.ps1` proving
the xtask PGO path. The unsafe floor stays 17 sites.

## PRE-REGISTERED PREDICTION (frozen 2026-12-03, before any build)

- **Fingerprint:** exact on both compilers, probability 0.99. A mismatch
  stops the update before any NPS read and is investigated as RAR-P14 and
  RAR-P16 were, never taken as a new fingerprint.
- **Code:** the plain `.text` sections identical across the two compilers,
  probability 0.5. A point release carries backported fixes, some of them
  in code generation or the standard library; which ones reach this
  engine's code is not known before the build.
- **PGO:** **0.0%**, 80% band **[−0.5%, +0.5%]**; probability of a step-1
  pass 0.85. If the code is identical, the read is a null and should pass.
- **Basis:** RAR-P58's LLVM patch step read −0.24%; this step changes no
  LLVM at all. The band is narrower than RAR-P58's because the two
  compilers share their code generator, not because the read is tighter.
- **Most likely failure mode:** a backported fix in the standard library
  (formatting, collections) or a code-generation fix that changes one hot
  function's layout, a sign-unpredictable shift of a few tenths of a
  percent.
- **Evidence layer:** bench NPS, not Elo. No strength gate: a compiler
  change gets none, by the 2026-10-21 decision; PROCESS's 2 Elo per 1% at
  `3+0.03` is an expectation, not a measurement.

## Stop rule

A fingerprint mismatch on either compiler stops the update before any NPS
read and is reported. A clippy or test failure is fixed in its own commit
only if the fix is exact; a fix that would change behaviour stops the
update and is reported. A regression is reported and does not revert the
pin.

## Result / disposition

**PASS: the fingerprint exact on both compilers; the two compilers' builds
carry the same instructions, placed differently; no timed read.**

- **Amendment before any read (maintainer decision 2026-12-03).** The
  official release notes list one fix in 1.100.1: a library change that
  restores `Iterator` impls lost to 1.100.0's work on the unstable
  `const` `Iterator` (issue 166229), a matter of type checking on the
  same LLVM, not of code generation. Asked whether the speed read was
  needed, the maintainer ruled: if the code is identical, record it so
  and skip both timed reads. Diagnostic 2's rule was so extended to the
  PGO read. "Identical" is read at the level of instructions (below):
  the bytes cannot match, because the standard library's paths carry the
  compiler's commit hash and `.rdata` changed size.
- **Commits** (on `rust-1.100.1`): registration `b265b76`; pin `f7c6a1b`,
  `rust-toolchain.toml` channel `1.100.1` and nothing else. The new
  compiler demanded no fix.
- **Compilers:** base `rustc 1.100.0 (0ef1bc386 2026-11-09)`, candidate
  `rustc 1.100.1 (20ddd0171 2026-11-25)`, LLVM 23.1.5 on both, the
  candidate auto-installed by rustup from the pin as
  `1.100.1-x86_64-pc-windows-msvc`.
- **Pools** (`local/analysis/artifacts/toolchain-1.100.1/`, each with its
  manifest): `pool-1.100.0` and `plainpool-1.100.0` from `b265b76`,
  `pool-1.100.1` and `plainpool-1.100.1` from `f7c6a1b`, every one from a
  clean tree, four builds each; every copy benched **3,694,298**.
- **Diagnostic 1, determinism** (`content-base.txt`, `content-cand.txt`):
  each pool is one stamp-free image four times, as predicted (PGO
  `2BFCD41A96CC31DD` and `06AC6A6085B8766F`, plain `6CDD8CFF9CBF7A3D` and
  `BADFB4651AA92EE9`).
- **Diagnostics 2 and 3, the code.** By section (`sections-*.txt`,
  `diff-*.txt`): `.text` differs in its bytes in both modes at the same
  size (plain 710,128 B, PGO 677,296 B), and `.pdata` holds the same
  multiset of function sizes. `.rdata` carries the commit hash and is
  128 B smaller in the PGO candidate, so its static tables sit 16 B lower
  and every instruction that reads one through the image base changes a
  displacement. The registered byte comparison therefore reads
  "different" and cannot answer the question; the instruction comparison
  does. `code_compare.py` (with its outputs `code-*.txt` and
  `code-*-diff.txt`) disassembles `.text` with the toolchain's
  `llvm-objdump` 23.1.5 in Intel syntax, cuts it at `.pdata`'s function
  starts and at int3 padding, replaces RIP-relative displacements, branch
  and call targets and displacements into a data section with
  placeholders, and compares the multisets of chunks:
  - **PGO:** 1,506 chunks and 163,793 instructions on each side, **every
    chunk the same**; 4 of 1,508 chunk starts moved.
  - **Plain:** 171,986 instructions on each side; 1,477 chunks against
    1,476, because on 1.100.1 two adjacent functions have no padding
    between them, and that chunk is the two 1.100.0 functions in order,
    instruction for instruction (checked with `cmp`); every other chunk
    the same; 23 of 1,488 chunk starts moved.
  - **The instrument:** an image against itself reads the same (0 of
    1,477 chunks); plain against PGO on one compiler reads different (381
    and 410 chunks); a small source change, D.23.1's two pools
    (`d241ff3` against `1b1ed90`, 107 instructions apart), reads different
    (44 chunks each side). A first run disassembled in AT&T syntax, which
    the patterns do not match, and was rerun; the script now refuses AT&T
    output.
- **Qualification on 1.100.1** (`verify/`, each once, run at the pin's
  content before it was committed; the commit changed nothing they
  read): `cargo fmt --check` exit 0; `cargo clippy --all-features
  --all-targets`, `cargo clippy --all-targets` and `cargo clippy -p xtask
  --all-targets` exit 0, **0 warnings**; `cargo test` **566 passed, 0
  failed, 11 ignored**; `cargo test --release` **568 passed, 0 failed, 10
  ignored**; `--features texel --lib` **310 passed**; `--features tune
  --lib` **308 passed**; `cargo test -p xtask` **68 passed**; `cargo build
  --release` then `bench 13`: **3,694,298 / EBF 2.324** exact;
  `tools/build_test.ps1 -Suffix tc11001` exit 0 at 3,694,298 (its
  manifest says dirty, the pin then uncommitted; the candidate PGO pool
  then ran the same xtask path from the clean commit). No `unsafe` site
  was touched.
- **Not measured:** speed. The same instructions leave only placement:
  four PGO functions moved and the static tables 16 B lower, a layout
  difference that no read here sizes. Elo is expected unchanged, not
  measured.

**Prediction calibration, appended after exposure.** Predicted: the
fingerprint exact (0.99), the plain `.text` identical (0.5), PGO 0.0% in
[−0.5%, +0.5%]. Observed: the fingerprint exact; the `.text` bytes
different in both modes and the instructions the same in both; the PGO
read not run. The fingerprint call held. The code call failed as
registered and held in substance: the byte criterion was the wrong
instrument, because a point release that changes no code generation still
moves data, and every displacement into it changes the code's bytes.
**Lesson:** compare a compiler change's code as normalised instructions,
never as bytes. **Unpredicted:** the deterministic pools, found while
registering (above).

**Afterwards (2026-12-03).** At the maintainer's request the comparison
became a tracked tool, `tools/diag/code_compare.py`, which also treats
two functions laid out without padding as the split they are and reads
the plain builds above the same with no hand check. PROCESS's toolchain
procedure now compares the code before any timed read and reads only
when the instructions differ, and 1.100.0's features were surveyed
(`analysis/rust_1.100_features_2026-12-03.md`).

**Retry trigger:** the next pinned bump re-runs this row.
