# Changing engine code

A module of `AGENTS.md`, as binding as the core. Read it in full when any
line below applies; when unsure, read it.

- Scope: implementing and qualifying a change to the engine's code or build.
- Kind: implementation or deterministic qualification.
- Paths: `src/`, `tests/`, `benches/`, `xtask/`, `vendor/`, `.cargo/`, `build.rs`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`.
- Before: suppressing a lint; calling a change behaviour-neutral; updating the Rust toolchain.

## Research and implementation

- Implementation owns ordinary engineering: idiomatic Rust structure, necessary
  local refactoring, focused instrumentation and tests, compilation, debugging
  and cheap deterministic qualification. The maintainer need not prescribe it.
- Implementation does not replace the hypothesis, broaden the mechanism, add
  adjacent heuristics, tune unrelated constants, port extra donor behaviour,
  change the experiment after exposure, or rescue a weak candidate by changing
  its neighbours. If a material premise is false, keep useful instrumentation,
  record the contradiction and return the leaf to `RESEARCH`.
- Keep default-neutral repairs in a separate sub-step and commit cluster from
  behaviour-changing ones so each read isolates one cause.

## Per-node code

- Per-node code (negamax, qsearch, move picking, movegen, make/unmake, eval,
  SEE, TT probes) does not allocate, clone a `Board`, take a lock, touch an
  `Arc`, or pass or return a large value by copy (check the assembly for
  `memcpy`). Ownership is solved with `&mut` borrows, make/unmake and
  per-thread arrays, never by a clone that satisfies the borrow checker. An
  exception states its reason in one sentence and carries an NPS measurement
  by PROCESS's method. A shared atomic states what it signals and which search
  it belongs to. B.7.1's allocation test checks the first clause.

## Names

- Name a thing for what it is or does, in code, comments, tests and options;
  nothing in Rarog is called another engine's (maintainer decision
  2026-12-13), and no other engine is named in the code at all: not in
  `src/`, `tests/`, `benches/` or `xtask/`, comments and fixtures included
  (maintainer decision 2026-12-14). README's *Acknowledgements* holds the
  credit, in the maintainer's words; PLAN and the ledger say what came from
  where, and the tool that made a test's expected values, or the ledger,
  where those come from. Vendored code
  and the tools that run another engine keep its name.

## Verification

- Rust engine, test, build or dependency changes need `cargo test`,
  `cargo fmt --check` and `cargo clippy --all-features --all-targets` at zero
  warnings. `cargo test` builds optimised with the debug assertions and
  overflow checks on, so one run does what debug and release did; `--release`
  switches the checks off and is no substitute.
- An evaluation, trace or parameter change also runs
  `cargo test --features texel --lib` and `cargo test --features tune --lib`:
  the trace reconstruction gate and the parameter tests compile only there.
- A change to comments or message texts alone needs fmt, clippy, the tests that
  read the text and `bench 13`.
- A test earns its time (maintainer decision 2026-12-18): it fails for a bug no
  other test catches, shown by planting that bug when the test is written or
  another is removed for it. It stays under about 2 seconds and waits on the
  clock only where time is what it tests. The suite stays under a minute here
  and a pull request's checks under 8 minutes; what passes that is shortened or
  merged before anything is added.
- Suppress lints with `#[expect(...)]`, which warns when no longer needed; use
  `#[allow(...)]` only for a lint that fires in one feature configuration and
  not another, with its reason written.
- A behaviour-neutral engine change reproduces the immediate development
  fingerprint (currently **1,951,663 / EBF 2.216**) plus targeted checks
  for behaviour the suite does not reach: an identical bench does not prove a
  narrow feature neutral (RAR-E10). Investigate a cross-platform mismatch
  (RAR-P14, RAR-P16). The comparison fingerprint is revision-specific: a
  deliberately integrated behaviour change updates the fingerprint record;
  never preserve a known defect to keep an obsolete count.

## Toolchain updates

- A Rust update follows PROCESS's procedure (*Toolchain and harness
  notes*): every minor release crossed is surveyed for features worth
  using, with a recommendation to the maintainer; the code of the two
  compilers is compared as instructions, never as bytes, before any
  timed read; and speed is read only at a feature release whose
  instructions differ (maintainer decisions 2026-12-03 and 2026-12-22).

## Comments

(Maintainer decision 2026-12-18.)

- A comment is one to three short, plain sentences: the mechanism by its
  usual name, then what it does here or why. "Late move pruning: after enough
  moves for this depth, no more quiets." Where the code already says it,
  write none.
- It explains the problem or the invariant. A measured reason to keep a shape
  stays, in one sentence.
- It never holds a roadmap, ledger or review number, a numbered step, who
  decided, an earlier version's story, where the code came from ("the donor's
  form", "as the reference does", "the port"), or another engine's wording.
  The same goes for a test's `#[ignore]` reason and a fixture's header. The
  ledger and PLAN hold all of that.
- Rewrite a mechanism's comments when you rewrite the mechanism.
- `python tools/diag/check_comments.py` checks this, in CI too. After work
  with another engine's source open, run it with `--against
  <clone>@<revision>`: it finds copied sentences, which a name search misses.
