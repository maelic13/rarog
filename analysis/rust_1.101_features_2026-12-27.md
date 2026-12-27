# Rust 1.101: what its new features would give Rarog — survey, 2026-12-27

The feature survey PROCESS asks of every minor Rust release (*Toolchain
updates*), done for 1.101.0 at the bump from 1.100.1 (RAR-P86). Its two
adoptions landed the same day, on the maintainer's word. Each item of the
official release notes for 1.101.0 (`RELEASES.md` at the tag) is held against
the tree: `src/`, `tests/`, `benches/`, `build.rs`, `xtask/` and the tool
crates under `tools/`.

**Method.** Each item's pattern searched with `rg`; the forms Rarog could use
compiled and run in a probe on stable 1.101.0 (slice `split_once`,
`Vec::try_remove`, `cast_slice`, `try_cast_aligned`, `funnel_shl`, `SyncView`,
`#[optimize(size)]`, `#[inline(always)]` beside `#[target_feature]`: all
compile on stable); clippy's `pedantic` and `nursery` sets run once over the
workspace, whose warnings name no 1.101 API; `trim-paths` tried on the engine
itself through Cargo's `--config`, no file changed.

## Recommendations

| Item | Verdict | What it gives |
|---|---|---|
| Slice `split_once` | **Adopt** | "Everything after this word" without an index: the parser of `setoption` loses two counting loops, `position` one index sum, xtask's changelog reader three, and two tests one each |
| Cargo's `profile.trim-paths` | **Adopt** as `"object"` in the release profile | A build no longer depends on where it was made. Today a build on a machine with the `rust-src` component holds that machine's user folder and is a different file |
| `#[inline(always)]` beside `#[target_feature]` | **Defer**, with a trigger | Needed only by code compiled for a CPU above its tier and picked at run time |
| Everything else in the notes | No use | Below, item by item |

**Nothing here makes a node faster.** The sweep found no per-node site for any
item, so the only speed the release can bring is its compiler's own code, which
RAR-P86 reads. Neither adoption changes a node: the first runs once a command,
the second changes strings.

**Adopted 2026-12-27 on the maintainer's word**, on `rust-1.101.0`: slice
`split_once` in the engine and its tests in `b6ebf145` and in xtask in
`6e17dbfc`, `trim-paths` in `a318c4c8`. Qualified on their final state
(`local/analysis/artifacts/toolchain-1.101.0/verify-adopt/`): `cargo fmt
--check` exit 0; clippy with all features, with none, on xtask and on the tuner
at 0 warnings; `cargo test -p rarog` 411 passed, 0 failed, 17 ignored;
`--features texel --lib` 195 and `--features tune --lib` 199 passed; `cargo
test -p xtask` 71 passed; `bench 13` 1,951,663 / EBF 2.216. The engine before
and after answered 46 `position` and `setoption` lines alike, malformed ones
among them. A universal build with `rust-src` installed held to every tier's
instruction contract, benched 1,951,663 on all four and held no user folder.

### Adopt

- **`<[T]>::split_once(|item| …)`** gives the parts before and after the first
  match, or `None`.
  - `src/uci/options.rs`, `apply`: an index, two `while` loops and two vectors
    find the words before and after `value`. They become
    `args.split_once(|word| word == "value").unwrap_or((args, &[]))` and two
    `join(" ")`. This is the site that gains most.
  - `src/uci/position.rs`: `position(…).map_or(args.len(), |index| index + 1)`
    and the slice after it become the part after `moves`, or an empty one, and
    the part before it serves the FEN, which had a search of its own.
  - `xtask/src/release.rs`, `changelog_section` and `release_notes`: three
    searches for a heading followed by index sums.
  - `tests/multipv.rs` and `tests/uci_process.rs`: the moves after `pv`.
  - `src/build_name.rs`, `src/search/iterate.rs` and the other `position`
    calls need the index itself and stay.
- **`trim-paths = "object"`** in `[profile.release]`. It is `none` by default.
  Tried on the plain release build of the pin commit: with the `rust-src`
  component installed the default build holds this machine's user folder in 19
  places and is another image than the build without the component. With the
  key both builds hold none and are one image once the linker's stamps are
  zeroed, and the instructions are the default build's own. The key covers
  what rustc writes into the program; the linker's own path to the PDB is not
  promised. With debug information on, Cargo also writes a `.trim-paths.json`
  beside the program; a release build has none and wrote none.

### Defer: `#[inline(always)]` beside `#[target_feature]`

It was an error; LLVM 23 made it sound, and small helpers of a vector kernel
can now be forced inline into a caller with the same features. Rarog compiles
each tier whole for its instructions (`xtask`), so no function carries
`#[target_feature]` today and the tree's `#[inline(always)]` functions need
nothing. **Trigger:** F.3, if a network kernel is compiled for instructions
above its tier's and picked at run time.

### No use, item by item

- **`#[optimize(size | speed | none)]`**: the profile already says which
  functions are cold, and the few that must stay out of line say so.
- **`cast_slice`, `try_cast_aligned`**: the move list's two `from_raw_parts`
  and the table map's one would keep their `unsafe` and only change its words;
  nothing in the tree tests a pointer's alignment.
- **Funnel shifts**: the table decoder refills a 64-bit window from a 32-bit
  word, which is a shift and an `or`, not a funnel shift.
- **`Vec::into_boxed_slice` in place when the vector is full**: the
  transposition table, the history tables and the board's ring already relied
  on it for speed; it is now promised, and nothing changes.
- **`Vec::try_remove`**: the two `remove` calls on a vector have just checked
  the place they remove.
- **`String::into_chars`, `IntoChars`, `vec::IntoIter::allocator`, the
  `NonZero` conversions, `NumBuffer`'s default, `CStr::display`, the debug
  builders' `*_with` forms, `SyncView`, `inherit_handles`, `ExitCodeExt`, the
  LoongArch intrinsics, the collections' `const` `len` and `is_empty`**: no
  site.
- **Language**: later inference of unary operands, the `Fn` traits for every
  ABI, `extern "C"` and `"C-unwind"` compatible, associated types in parameter
  defaults, WebAssembly's wide arithmetic and the `DropGuard` lint: no site.
- **Compiler**: inlining attributes on `async fn`, `-Cembed-metadata` and the
  linker's `--no-rosegment` retry: no use.
- **Cargo**: `build.profile` and `install.profile` would hide what a command
  builds; every Rarog build names its profile. Fetching with the `git` program
  does not apply, since no dependency comes from Git. `OUT_DIR` no longer
  reaches a program started by `cargo run`: only `build.rs` reads it, and
  `src/eval/endgame/kpk.rs` when it is compiled.
- **Compatibility notes** (match guards that change the matched place, `#[cfg]`
  on expressions, attribute ambiguities, `repr(C)` types of size zero, native
  thread-local storage on `windows-gnu`, `vec::from_elem`, coherence and the
  rest): the tree builds clean at zero warnings and passes its tests.
- **LLVM 22 as the least external LLVM**: Rarog uses the toolchain's own.
