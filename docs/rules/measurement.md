# Measuring

A module of `AGENTS.md`, as binding as the core. Read it in full when any
line below applies; when unsure, read it.

- Scope: producing or reading a number: the binary, the host, the harness, the counters.
- Kind: performance qualification; any step whose result is a measured number.
- Paths: `tools/`, `analysis/`, `docs/experiments/`, `docs/EXPERIMENTS.md`.
- Before: running, or preparing for the maintainer, a bench, NPS read, profile, match, gauntlet, SPRT, tune or datagen; building a binary that will be measured; summing, differencing or quoting a counter, timing or size.

## What to measure

- Get the information a use needs and no more. Before registering or
  running a measurement, name what it is for: a decision, an analysis or
  understanding a question. A read that feeds nothing is prepared or
  left out, not run, and runs when a use is named; a decision is never
  taken without the information it needs either (maintainer decision
  2026-11-14, RAR-O09).
- Define the smallest sufficient measurement before launching it, inside the
  leaf's registered scope; never shrink a registered run after seeing results.
  Reuse the harness's runner, parser and archive format.

## Measurement

- Colosseum CLI is the one harness for games, tunes, data generation and speed
  reads. `tools/colosseum.py`, `tools/nps.py` and `tools/datagen.py` drive it and
  carry every guard; they are Rarog's own, and one is changed for a stated reason
  (maintainer decision 2026-12-27; PROCESS, *Harness*). What the runner reports is quoted, never
  recomputed by a script of our own. No script is written for a job the runner
  does: check `colosseum-cli --help` and its guide first (maintainer direction
  2026-12-22).
- A tool that is written or rewritten is Python and runs on Windows and Linux
  (maintainer direction 2026-12-22).
- Never measure a `--all-features` binary: it enables `texel`, which bypasses
  the eval and pawn caches. If a number you are not changing changes, check
  the binary.
- Measure only on an idle host: check CPU use and running engine or harness
  processes first, and if the machine is busy stop and ask rather than measure
  (RAR-M48's first pool was discarded for this). Keep builds, profiling and
  unrelated load off a match host while it plays. The tools refuse a
  busy host; a waiver is recorded in the run's manifest, so it cannot be
  forgotten.
- Rebuild before measuring, with the exact feature set: `cargo test`,
  `clippy` and `bench` leave their own `target/release/rarog.exe`. For a
  multi-run study, build once, verify the fingerprint, hash and archive that
  executable, and measure the copy; rebuild only when source, features,
  toolchain or build settings change. Keep test builds separate.
- A `diag` build's `bench` dumps counters once per position (40 lines per
  name for `bench 13`); sum them with `tools/diag/bench_counters.py`, never a
  hand-rolled parser. The search is read against the oracle by its trace
  (`--features search-trace`, `TraceFile`) and `nodes_at_depth`, each the
  oracle's command and format, so the two outputs diff line for line.
- Before differencing two counters, confirm they are in the same unit (per
  node versus per move produced RAR-S25). A passing invariant does not prove
  comparability.
- A counter from another engine or another tree (nodes, hits per thousand
  nodes, rule rates) is at most a prior for a prediction, never evidence
  about Rarog: the evidence is Rarog's own before and after. A timing or
  size that was not measured is marked unmeasured, never stated as a
  number.
- A binary entered in a rated pool is a tagged release or a development
  build of a committed tree, whose `id name` names its commit
  (`dev-20261104-209b555a`; a dirty tree's `-m` is refused for testing); a
  feature arm is named in its file and sidecar, and its ledger row names the
  fingerprint. The harness binary is pinned the same
  way: `tools/colosseum/colosseum.pin.json` names its revision and SHA-256, and
  a runner that is not the pinned one is refused, not substituted.
- The current fingerprint is declared once, in the *Development head* row of
  PLAN's checkpoint; `check_guide.py` fails when a rule file's "currently"
  value or PLAN's *Fingerprint* row disagrees with it.
- Prove a harness wire is live before trusting a null from it: set an absurd
  value and require the numbers to move. Proving the engine responds is not
  proving the instrument reports it.
