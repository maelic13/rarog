# Rust 1.100: what its new features would give Rarog — survey, 2026-12-03

The feature survey PROCESS asks of every minor Rust release (*Toolchain
updates*), done for 1.100.0 at the bump to 1.100.1 (RAR-P74), at the
maintainer's request. Research only: nothing adopted, no engine change. Each
item of the official release notes for 1.100.0 (doc.rust-lang.org/stable/releases.html)
is held against the tree: `src/`, `tests/`, `benches/`, `build.rs`, `xtask/`
and the tool crates under `tools/` (`texel-tuner`, `donor-eval/bridge`).
1.100.1 adds no feature: its one fix restores `Iterator` impls that 1.100.0's
work on the unstable `const` `Iterator` hid (issue 166229).

**Method.** Each item's pattern searched with `rg` over the tree; the forms
Rarog would use compiled and run on stable 1.100.1 in a probe (allocator-aware
`Vec`/`Box` down to `Box<[T; N], A>` through `try_into`, `Vec::from_fn`,
`bool::toggle`, `str::trim_prefix`/`trim_suffix`, `DropGuard`, `Box::map`,
`Result<_, !>`: all compile on stable); Cargo's new lint level read from a
throwaway two-crate workspace; `cargo clippy --all-targets --all-features`
run once with `clippy::pedantic` and `clippy::nursery` on 1.100.1, whose
warnings name no 1.100 API; `cargo doc --no-deps`, whose five warnings are
older private-link ones, none from the new `invalid_markdown_table`; and
`-Cprofile-sample-use` read from its primary sources.

## Recommendations

| Item | Verdict | What it gives |
|---|---|---|
| `Vec::from_fn` | **Adopt** | Two engine sites read as what they are: `src/search/correction.rs` `zeroed_shared` and `src/search/shared.rs`'s `root_scores` |
| `str::trim_prefix`, `str::trim_suffix` | **Adopt** | Four `strip_*(x).unwrap_or(s)` become one call: `xtask/src/package.rs` (two), `xtask/src/main.rs` (one), `tests/see_contract.rs` (one) |
| Cargo's `cargo::unused_dependencies` lint | **Adopt** at `deny` | The lint wall gains the dependency check as a build property; it already warns by default, and no site fires |
| Custom allocators (`Allocator`, `Box<T, A>`, `Vec<T, A>`) | **Defer**, with a trigger | The big tables could name their page allocator in their type instead of a size threshold deciding; clearer, not smaller, no speed |
| Everything else in the notes | No use | Below, item by item |

The three adoptions are exact: the same values in the same order, so the
fingerprint holds and nothing per-node changes (the correction tables are
built when a table is made, the root scores once a search). They fit one
small commit each, engine and tooling apart, qualified as a neutral change
(`docs/rules/engine.md`): `bench 13` exact, tests and lints at zero; no
speed read, since no node runs them.

**Adopted 2026-12-03 on the maintainer's word**, on `rust-1.100.1`:
`Vec::from_fn` in `dd3b4ab`, `trim_prefix` in the SEE contract test in
`39fb6f7`, `trim_suffix` and `trim_prefix` in xtask in `1b9cc05`, and the
lint in `9b67455`. Qualified once on the final state on rustc 1.100.1
(`local/analysis/artifacts/toolchain-1.100.1/adopt-verify/`):
`cargo fmt --check` exit 0; the three clippy runs 0 warnings; `cargo
test` 566 passed, 0 failed, 11 ignored; `--release` 568 passed, 0
failed, 10 ignored; `cargo test -p xtask` 68 passed; `bench 13`
3,694,298 / EBF 2.324 exact. The lint's negative check: an unused
`shlex` added to `[dependencies]` fails `cargo check --offline` with exit
101 ("unused dependency `shlex`"), and the restored manifest passes.

### Adopt

- **`Vec::from_fn(n, f)`**, a vector of `n` built from each index. In
  `zeroed_shared`, `(0..N).map(|_| AtomicI16::new(0)).collect::<Vec<_>>()`
  becomes `Vec::from_fn(N, |_| AtomicI16::new(0))`; in
  `SharedContext::new`, `(0..root_move_count).map(|_| AtomicI64::new(NO_ROOT_SCORE)).collect()`
  becomes `Vec::from_fn(root_move_count, |_| AtomicI64::new(NO_ROOT_SCORE))`.
  The one test site (`src/search/compact/rules/tests.rs`) maps a `u64`
  range and stays.
- **`str::trim_prefix` / `trim_suffix`**: the prefix or suffix removed when
  present, the string unchanged when not, exactly
  `strip_prefix(x).unwrap_or(s)`. Every other `strip_*` in the tree uses
  the `Option` to branch and stays.
- **`[lints.cargo] unused_dependencies = "deny"`** in `Cargo.toml`'s lint
  wall. The probe: an unused path dependency warns by default and, at
  `deny`, fails `cargo check` with exit 101. Rarog has no dependencies and
  one build dependency, `cc`, which `build.rs` uses; xtask has none. The
  gain is small and the cost a line: the wall exists to make such rules a
  build property.

### Defer: the large-page allocator as a custom allocator

Today `PageAllocator` is the binary's global allocator
(`src/main.rs`, `src/large_pages.rs`): every allocation of 512 KB or more
becomes a page allocation, and which tables that catches is written in
`THRESHOLD`'s comment (the transposition table, the correction and
continuation tables, the pawn history at 786 KB, the pawn cache at 1.3 MB).
With 1.100's `Allocator`, the same allocator could be named in each big
table's type (`Box<[T], PageAllocator>`, built through
`Vec::with_capacity_in`, then `into_boxed_slice` and `try_into` for a fixed
size; the probe compiles each step).

- **For:** which tables get large pages is in their types, not in a size
  test; the library's unit tests, the tuner and the bridge would allocate
  the tables as the shipped binary does (only `rarog`'s `main.rs` installs
  the global allocator: `tests/large_pages.rs` calls the allocator
  directly, but no table outside the binary goes through it today); the
  threshold, its routing of small allocations and the global hook on every
  allocation go.
- **Against:** the allocator parameter spreads through the table types of
  four modules (`tt.rs`, `search/correction.rs`, `search/history.rs`,
  `eval/mod.rs`) and their constructors, and `vec!` cannot take it. The
  `unsafe` count does not fall: `unsafe impl Allocator` and `deallocate`
  stand where `unsafe impl GlobalAlloc`, `alloc` and `dealloc` stand, and the
  system calls keep their blocks. No speed or strength is expected. A table
  the threshold catches today and the rewrite forgets would lose its large
  pages silently, so the change needs an inventory of every page allocation
  first and a no-regression speed read.
- **Trigger:** the next big table (the network's weights and accumulators in
  Phase F), or the next change to `large_pages.rs`, whichever comes first;
  then the tables' backing is made explicit in the same step.

### No use, item by item

- **The never type `!`** (stable as a type; `Infallible` is now its alias;
  the fallback change applies to every edition): the tree has no
  `Infallible`, no `Result` whose error cannot happen, and its one diverging
  function (`tools/texel-tuner`'s `manifest_fail`) already returns `!`. The
  fallback change broke nothing: the tree has built and passed on 1.100.0
  since 2026-11-13.
- **`bool::toggle`**: one engine site, `result = !result` in
  `src/board/board/see.rs`, beside `side = !side` on a `Color` in the same
  function; `!` keeps one idiom for both, and the code is the same.
- **`core::mem::DropGuard`**: the tree's four `Drop` impls are types with
  state and methods (`WorkerPool`, two `UciSession`s in the tests) or a test
  scratch folder (`xtask/src/package.rs`'s `Scratch`) that a guard would
  shorten by a few lines at the price of an `impl FnOnce` in a return type.
- **`Box::take`, `Box::map`, `Rc::map`, `Arc::map`**: Rarog's boxes are heap
  tables and trait objects; nothing moves out of one or maps it.
- **`UnsafeCell::replace`, `as_ref_unchecked`, `as_mut_unchecked`**: no
  `UnsafeCell` in the tree.
- **`impl Default for Once`, `mem::conjure_zst`, `Child::main_thread_handle`,
  `CommandExt::show_window`, `PartialEq<Cow<[U]>>`, `Path::trim_prefix`,
  `[T]::trim_prefix`/`trim_suffix`**: no site. xtask's spawned processes are
  console tools and engines that need no window control.
- **`extern "custom"`**: no naked function or hand-written calling
  convention.
- **`-Cprofile-sample-use`** (sample-based PGO): an alternative to the
  instrumentation PGO xtask uses, not an addition, and the profiles are not
  convertible. Its profiles come from Linux `perf` with branch sampling,
  which Zen 3 offers only under Linux; no documented route on Windows with
  an AMD CPU. Published comparisons put it at about 85% of instrumentation
  PGO's gain (Google's AutoFDO paper, CGO 2016) and at best level with it.
  Its one advantage, profiling an unmodified binary under real load, adds
  nothing to a profile trained on a deterministic `bench`.
- **The new compiler lints** (repeated `#[repr]`, the `drop_in_place` cases
  of the dropping lints, `aligned_fields_in_packed`, the narrower
  `unfulfilled_lint_expectations`) and **rustdoc's `invalid_markdown_table`**:
  the tree is at zero under all of them.
- **Cargo's dependency cooldown** (`min-publish-age`): the only crates
  resolved are `cc`, `find-msvc-tools` and `shlex`; updating them is rare,
  deliberate and gated by `verify-isa` (`Cargo.toml`), so a cooldown adds
  nothing. **`cargo install`'s lockfile** does not apply. **The new build
  directory layout:** no tool reads cargo's intermediate folders (`deps`,
  `build`, `incremental`; searched in `tools/`, `xtask/`, `.github/`); xtask
  takes the artifact's path from cargo and sets its own profile folder.
- **Compatibility notes** (`if let` capture precision, dyn-compatibility
  checks, `box` patterns, enum layout cycles, `escape_debug`, `let-else`
  grouping, `Iterator::{min,max}`, the 32-bit x86 "Rust" ABI, Unicode 18,
  ARM ABI target features, the softfloat and Xtensa errors): nothing in the
  tree is touched; Rarog is 64-bit only and builds clean.
- **Next-solver orphan checking, `ENOTSUP`, SGX, the new platforms and the
  test harness's repeated flags**: no use.

**Sample-PGO sources:** the rustc book's *Profile-guided optimization*
(doc.rust-lang.org/stable/rustc/profile-guided-optimization.html);
`llvm-profgen` (llvm.org/docs/CommandGuide/llvm-profgen.html); AMD's Zen 3
branch sampling in Linux `perf` (lore.kernel.org, the linux-perf-users and
LKML threads of 2022); Google's AutoFDO paper (research.google, CGO 2016).
