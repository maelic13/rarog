# Rarog recurring procedures

The recurring procedures: how a leaf is researched, registered, implemented,
gated and closed, and how the build, fit, tune and gate instruments are run.
`AGENTS.md` and its modules in `docs/rules/` hold the rules that stop wrong results; `docs/PLAN.md` holds the
roadmap. This file also owns the independence boundary with donor engines.

## Recurring procedures

### Research packet and implementation handoff

Use a packet under `analysis/` only when the decision would make PLAN
unwieldy; trivial work stays in PLAN. A packet is a live decision record, not
a second roadmap. PLAN owns its state and links it.

```markdown
# <leaf> — <research question>

## Decision needed
## Known evidence
<!-- Concrete IDs, measurements and conditions; distinguish fact from inference. -->
## Unknowns
## Hypotheses
<!-- H1 plus credible competitors; do not add decorative alternatives. -->
## Interaction map
<!-- Producer -> stored state -> consumers; duplicated signals and lifetimes. -->
## Cheapest discriminating tests
## Prospective prediction
<!-- Expected diagnostic/Elo movement if defensible, confidence, likely failure. Freeze before exposure. -->
## Falsifiers and stop conditions
## Decision
<!-- READY_FOR_IMPLEMENTATION / MORE_RESEARCH / NO_CHANGE. -->
## Implementation handoff
<!-- Fill only when READY_FOR_IMPLEMENTATION. -->
```

The handoff fixes the goal, exact intended semantics, why local evidence says
it should work here, producer/state/consumer map where relevant, files and
subsystems, interactions, invariants, instrumentation, deterministic tests,
cheap qualification, maintainer-owned expensive gate, acceptance/rejection
rule, explicit non-goals and adjacent mechanisms not to change. If any central
field is still a design choice, the leaf remains `RESEARCH`.

During research, inspect PLAN, EXPERIMENTS, the retry map, linked analyses and
relevant source. Prefer the cheapest test that separates causal explanations.
For important interactions, use a bounded baseline/A/B/A+B screen when it can
distinguish independence from masking; do not require it for every small change.
Freeze predictions in EXPERIMENTS before exposure. A later explanation is
calibration, never proof that the outcome was predicted.

### Experiment registration

Register an experiment before any games as its own file,
`docs/experiments/RAR-<area><number>.md`, with the fields below, and add one
index row (ID linked to the file, short title, disposition) to the
`docs/EXPERIMENTS.md` section that owns it. Append the result and
calibration to the file without rewriting the prediction, and update the
index row's disposition in the same commit. The entry's `- Disposition:` line
and the index row's Disposition cell both start with the same one word,
`open` until the experiment resolves, then the word it resolved to, followed
by `,` `.` `;` `:` or ` — ` and any explanation; `check_dispositions.py`
fails on a missing or disagreeing side (entries before 2026-11-08 are exempt,
listed in `tools/diag/disposition_exempt.txt`, which only shrinks). A long
analysis goes in an `analysis/` packet the entry cites.

The registration is its own commit, made before the build or run it
predicts, so that Git shows the order. `check_freeze.py` reads the branch's
commits and fails on one that adds an entry with a prediction and a
disposition other than `open`, or that adds a registration and, below it, a
result to one `analysis/` file.

```markdown
# RAR-<area><number> — <short name>

- Date / owner:
- Baseline SHA / candidate SHA / dirty-diff hash:
- Binary / compiler / PGO identity:
- Research question:
- Hypothesis / proposed mechanism:
- Competing hypotheses:
- Interacting mechanisms / consumers:
- **PRE-REGISTERED PREDICTION (freeze before exposure):**
  - Expected diagnostic movement:
  - Expected Elo sign/range, if defensible:
  - Probability positive/useful and confidence basis:
  - Most likely failure mode:
- Falsification criteria:
- Cheapest prior falsifier: test / result / implementation still justified?:
- Registered gate and stop rule:
- Full conditions / provenance: flags, manifests and hashes; book/hash, TC,
  threads, Hash, concurrency, affinity, adjudication, node budget and cohort:
- Result:
  - Diagnostics: nodes, EBF, NPS, depth, counters, suites (not the verdict):
  - Games/verdict: games, W-D-L, Elo/nElo and CI, LLR:
- Disposition: one of accepted, retained, rejected, refuted, inconclusive,
  observation, no-change, deferred, withdrawn, open
- **PREDICTION CALIBRATION (append after exposure):**
  - Original prediction (do not rewrite):
  - Observed result; sign and magnitude reasonable?:
  - Proposed causal mechanism supported?:
  - Missed interaction or instrument failure?:
  - Confidence over/under-calibrated?:
- Postmortem: changed causal assumption / what did not change / alternatives:
- Conditional lesson:
- Retry trigger or `closed`:
- Artifacts / commits:
```

### Step lifecycle and audit handoff

Before selecting a leaf, review PLAN's execution register, checkpoint and
holds. Select the earliest unblocked dependency-compatible leaf;
keep skipped work visible and return when its unblock condition holds.
After one leaf, record its result/status, commit verified work, report the
next executable leaf and relevant holds, then stop. The maintainer does not
need to run the checklist validator.

Analysis-only leaves follow PLAN section 2's subsystem audit contract. They
deliver findings, an interaction/cost map and derived numbered implementation
leaves, or a justified no-change result. They do not implement speculative
improvements during the audit. Required later work stays open under its owner.

For every behavioral step:

**Gate the fitted dependency-complete cluster, not each feature and not the
whole phase at once.** Internal substeps may be too sparse or coupled to win
before their consumers and weights move together. Conversely, postponing all
games until the end destroys attribution and lets losing structures hide.

1. **Audit** — name the problem, its Rust owner, all interacting consumers and
   the local diagnostic population. Update `docs/PLAN.md` first if the evidence
   contradicts the planned order.
2. **Register** — add a ledger entry (`docs/experiments/<ID>.md` and its
   index row in `docs/EXPERIMENTS.md`) with hypothesis, baseline SHA,
   candidate scope, expected direction, gate, cap and stop rule, before games.
   Bounds default to `[0,3]` nElo; widen only for a genuinely large prior and
   justify it in the row. Removals need a bracket permitting a small loss;
   a repair takes the gate of its case in `docs/rules/gating.md` (none, a
   registered 2,000-game harm read, or `[-5,5]`). Size from RAR-M10 at the
   EXPECTED value before choosing (`tools/spsa_convergence_model.py`).
3. **Implement** — the smallest dependency-complete cluster. Substeps may be
   compiled and diagnosed separately, but are not expected to pass standalone
   and no incomplete cluster becomes the next strength baseline.
4. **Prove correctness** — fmt, the engine suite in debug and release
   (`cargo test -p rarog`, both profiles), all-feature clippy and targeted
   invariants. A behavior-neutral diagnostic
   seam must preserve the exact accepted fingerprint when disabled.
5. **Explain** — use the frozen suite at fixed depth/nodes to compare nodes,
   qnodes, move source, cutoff index, TT use, reductions and re-searches,
   pruning, extensions and aspiration against the oracle; on the port
   these are its diagnostic trace (`--features search-trace`, `TraceFile`)
   and `nodes_at_depth`, compared with the oracle's. Counters explain a
   candidate; they cannot accept it. For extension/depth-authority changes,
   pair average depth at fixed nodes with the tactical suite at both fixed
   depth and equal node cost. Register floors and the treatment of disagreement
   before measuring. A true correctness canary may veto; disagreement between
   aggregate depth and tactical counts is otherwise inconclusive until the
   per-position and equal-cost results explain it.
6. **Fit** — hold the candidate's categorical semantics fixed while fitting;
   do not freeze unrelated HCE coordinates merely because an older stage tuned
   them. Fit the complete identifiable/covariant surface with the correct
   linear or nonlinear instrument. Targeted SPSA is residue only. Complete
   theta; do not select a checkpoint retrospectively.
7. **Gate** — prepare and verify the fitted candidate, revision-matched
   baseline, clean final-PGO recipes, manifests and registered paired UHO SPRT
   command. The maintainer starts the expensive build/game job unless
   explicitly delegated. Do not change the candidate, bounds, cap, book or
   adjudication after observing games.
8. **Close** — accept and commit only a passing result. Otherwise revert the
   behavior, keep the evidence row and restore the prior fingerprint. Ablate a
   surprising integrated result before crediting a subcomponent.
9. **Advance** — start the next item only after the preceding one is accepted,
   rejected, explicitly closed, or visibly held with a dependency rule that
   permits this independent next leaf. A hold never accepts an incomplete
   candidate or waives a gate; resume it before its recorded boundary.

A separable categorical alternative may have a preliminary SPRT, but that
never replaces the locally fitted integrated cluster SPRT. The programme
checkpoints (PLAN B.9, C.11, E.12.1) own the combined confirmation runs; none may
rescue an earlier losing cluster.

Two failed coherent clusters in one programme trigger a return to evidence
(PLAN rule 6), not silent closure. A programme may close early only by
explicitly conceding its target; no unknown or first-draft contract may be
presented as mature.

### The independence boundary

Donors are chosen by licence (maintainer decisions 2026-11-23 and
2026-11-27, replacing 2026-11-06's; PLAN rule 1 points here). Rarog stays GPL-3.0-or-later, and nothing enters it whose licence
would make Rarog distribute another project's code under other terms.

**Stockfish** (GPL-3.0-or-later, Rarog's own licence) is the primary
reference and donor: search, threading, time management, the network
runtime and trainer pipeline, and how the engine behaves. It is read by area.
**Stockfish 19** (tag `sf_19`) is the reference for everything that is not the
classical evaluation, and the latest development tree, named by its date,
where a question needs it. By the maintainer's direction of 2026-12-12 the
search, the move picker, the histories, the transposition table, the time
management and the threads are ported from the development tree at
`feb944e2` (2026-12-08), its constants as seeds, and proved by node parity
against it (PLAN E.15). A departure from that parity is recorded and given to
the oracle too; there is one, dead material scored as a draw (RAR-R44). **Stockfish 11** is the
reference for the classical evaluation (tag `sf_11`; the king-safety and
threat fixtures, and the forms fitted from them, follow `9587eeeb` of
2020-07-30: `analysis/engine_review_2026-11-01.md`, EVAL-4), or a later
classical evaluation once one is shown to be the best there is.

**Triumviratus** (Francesco Torsello, GPL-3.0; `github.com/Tors3/Triumviratus`
at `0c18907`, its networks repository at `5f3dc60`) is a second donor, for
mechanisms only (maintainer decision 2026-11-03). Its mechanisms, failure
modes and measurement methods may cross; its code and its tuned values do not;
Phase F's own-data rule excludes its data recipe. Its verdicts were measured
on a Stockfish-19-shaped search with a material-expert network, on one host
and often by early-stopped SPRTs, so they order Rarog's tests and never accept
anything. The snapshot, the checks run against Rarog and the placements are
`analysis/triumviratus_review_2026-11-03.md`.

**An AGPL engine, or one published without a licence** (which reserves
every right), is a reference for ideas only and never a donor (maintainer
decisions 2026-11-23 and 2026-11-27). AGPL's copyleft reaches further than
Rarog's licence (`analysis/coda_read_2026-11-23.md`, *What AGPL is*), so
its ideas may be read and its expression never crosses:

- No code, transcription, formula, table, data layout, index construction
  or constant from it, not even as a seed that a fit would move. An idea
  Rarog uses gets Rarog's own code and names, and constants derived from
  Rarog's own quantities or fitted from a start that is not the other
  engine's value.
- It is not named as a donor in the code or the documents, and a comment
  states the idea or the invariant, never a port. README's
  acknowledgements may credit it for ideas.
- No patch of its source and no quotation of its code in this repository;
  a diagnostic that needs a modified engine keeps its patch outside the
  tree.
- Its released binaries may be played, timed and profiled as references:
  running a binary carries no licence duty.
- What Rarog took from such an engine before 2026-11-23 is kept as ideas
  (maintainer decision 2026-11-27, PLAN D.11.2): its code is rewritten in
  Rarog's own names, the clock's constants are fitted on Rarog from their
  present values, and the other seeds still at that engine's values stay
  as functional constants (D.11.3).

From a GPL-compatible donor:

- May cross: architecture, mechanisms, population choices, contracts, failure
  modes and constants. A constant is a seed on the donor's scale: converted
  through the measured scale ratio, fitted locally and gated (PLAN rule 2).
- Written by us: code in Rarog's own structure. Line-for-line transcription
  only where an algorithm has one natural form or a different form provably
  loses throughput.
- Read the donor, close the file, then design from Rarog's own code and its
  measured evidence. If a change cannot be justified without pointing at the
  donor, it is not understood well enough to ship.
- `README.md`'s posture stays accurate: an independent engine that names what
  each donor gave (D.11.4).
- Do not merge the `hybrid` oracle, copy its FFI boundary into Rarog, replace
  native Rust with C++/FFI, or read the oracle as permission for an unmeasured
  rewrite.
- Similarity is never a reason to accept anything, and a counter that diverges
  from the oracle is a question, not a defect. Games decide.
- Deciding a donor mechanism does not apply here is a first-class result;
  record it with its reason.

### Adjudication

Every instrument plays games out: the Colosseum run files (`tools/colosseum/`,
which set no draw, resign or move cap, and `colosseum.ps1` refuses any), tunes
and datagen (`datagen-v2`). Adjudication ends 52.7% of endgames before they
are reached and saves about 10% wall time (RAR-M15, RAR-M16, RAR-M17,
RAR-M18). The adjudicated label contract `datagen-v1` and the tablebase-truth
contract `datagen-v3` ran on fastchess and retired with it on 2026-12-16
(PLAN E.18.3); their names stay so the manifests citing them keep their
meaning. Use fixed
movetime or nodes only for deterministic diagnostics.

### Harness

**Colosseum CLI is Rarog's one harness** for gates, fixed matches, tunes,
null pairs, gauntlets (PLAN B.2.6, maintainer decision 2026-09-21), datagen
(PLAN C.8.4, 2026-10-14) and, since 2026-12-16, the game-position and
thread-scaling speed reads (PLAN E.18.3). `tools/colosseum.ps1`
drives it from the committed run files in `tools/colosseum/`, which carry the
conditions every Rarog measurement shares; the cap, the seed and the run
directory stay on the command line, because they belong to the registration in
`docs/EXPERIMENTS.md`. The runner is pinned by revision and SHA-256 in
`tools/colosseum/colosseum.pin.json` and staged by `setup_tools.ps1`; a binary
that is not the pinned one is refused, not substituted. The harness is
qualified in its own repository (Colosseum PLAN Phase 10, with Rarog as the
validation engine) and Rarog repeats none of that qualification.

**fastchess and weather-factory were retired on 2026-12-16** (maintainer
direction, PLAN E.18.3), with `sprt.ps1`, `spsa.ps1`, `gauntlet.ps1`,
`watch.ps1`, the parity checker and datagen's fastchess runner (removed by
`d68dcd7`; the runners' bytes are kept under `local/tools/`). Colosseum CLI
0.6.0 does every job they did, and while both ran they agreed at this host's
resolution: on the B.2.2 arms over 2,000 games each, fastchess read +54.29 ±
11.12 Elo and Colosseum +55.71 to +65.92 across three runs of the same seed,
a spread as wide as the gap between the instruments (RAR-M61); on the B.2.4a
arms both reached H1 under `[0,10]` in about the same number of games
(RAR-M60). One implementation of every guard stays in
`tools/harness_common.ps1`, shared by `colosseum.ps1` and `datagen.ps1`.

There is no second runner now. A surprising result (a sign nobody predicted,
a magnitude well outside the registered band, or a gate that resolves far
faster or slower than RAR-M10 predicts for its bounds) is brought to the
maintainer, and what to do about it is decided together; nothing is re-run
by rule, and a result is never given a second chance at acceptance
(maintainer decision 2026-12-17). The wrapper's recount
of every `games.pgn` (`tools/diag/colosseum_recount.py`) stays the independent
check of the runner's report. A re-pin of the runner is qualified as E.18.4
did: `setup_tools.ps1`'s two digests; the guards suite, whose `-CliPath` and
`-PinPath` (and `datagen.ps1`'s) also qualify a candidate before its release
without editing the tree; the wrapper's dry run of every mode; a real match,
fixed-node match, SPRT, gauntlet and tune smoke through it with their
recounts; a one-thread against four-thread match, whose four-thread side's
speed over the one-thread side's (near 4.0) checks the placement; and a
`datagen.ps1` run (the 4T match added 2026-12-17, from Basilisk's list, on
the maintainer's direction to unify the two projects' tooling). A scheduler or CPU-topology change on this
host owes a null pair (RAR-M03); a re-pin does not (maintainer decision
2026-10-22).

**A registered experiment names its runner and never changes it mid-way.**
Moving an experiment in flight to the other harness voids it.

**The runner's report is trusted (maintainer decision 2026-10-21).** A
ledger row quotes Colosseum's own result and the wrapper's manifest, which
already recounts the pentanomial from `games.pgn` and says so on its
`pentanomial:` line; an agent does not recompute what the report gives.
It computes only what the report lacks, from the run directory, and names
the gap so it can be closed in the runner. The gaps named on 2026-10-21
were closed by CLI 0.4.0, pinned 2026-10-22, and the wrapper's manifest
quotes what that version reports at the end of a run:
- each engine's results by colour;
- how the counted games ended, overall and per engine;
- faults and time losses by engine;
- each engine's search: depth with and without mate scores, nodes and time
  a move, nodes per second, and the harness overhead (`h=`) as p50 to p999
  and max with the moves over the margin. The manifest labels it
  `harness_hold_ms`, but it is the charged time less the time in the
  engine's last `info` line (RAR-R30), so it includes any search the engine
  reported nothing for, such as an interrupted iteration. The process's hold
  is the journal's `held_ns`, the charged time less its CPU time (D.7.9);
- for a tournament, every pair's W/D/L, Elo with its interval and
  pentanomial, and the standings;
- for a tune, the arms clamped at a range end per coordinate (`arm_clamps:`)
  and, at launch, the coordinates whose first arms already leave the range
  (`rail_warnings:`). Both are warnings, not refusals; RAR-S104 named them.

CLI 0.5.0, pinned 2026-11-01, changes how these are delivered, not what
they are: the console keeps the command's short report and names
`results.txt` in the run directory, which holds the lines above as text,
and every count is in games, an SPRT's cap and terminal point included.
The manifest still quotes the figures from `run-record.json` and hashes
`results.txt` beside the other artifacts. Each side's search is its own line
even when both sides carry one name.

CLI 0.6.0, pinned 2026-12-16, adds to what the manifest quotes: the run's
host load (the worst slot's share of CPU time taken by work outside the run's
engines, as mean, 95th percentile and highest; the runner records it and never
refuses, and the wrapper's own refusal of a busy host before the run stays);
for a fixed-node read, each side's node-budget figures against the port's line
of 1.01 times its budget (E.18.2's card, item 8: the port polls its stop every
min(512, budget / 1024) calls, Stockfish's rule, and runs over by about one
interval); the run directory's action (start or resume; a refused one stops
the wrapper before anything runs, naming the fields that differ); and a tune's
overlap. Each move's comment ends with the mover's clock after it (`c=`), and
the PGN's `TimeControl` tag has the standard form (`3+0.03`, `40/6`, `-`, or a
tag per side); `tools/diag/loss_table.py` reads both. A tune's figures at a
checkpoint are the runner's `spsa read --json`; `tools/spsa_read.py` holds
rule 7c's verdict on them.

A hand parser of `games.pgn` is not written for any of these. A one-off
PGN regex skipped 16% of move comments and corrupted four ledger rows'
in-game NPS. Still computed from the run directory, and named as a gap:
conversion after a persistent advantage (`tools/diag/conversion_audit.py`).
Per-arm search in a one-binary categorical match is no longer one: the
wrapper names each arm by its label (since 2026-10-29), and 0.5.0 keeps
two sides of one name apart as `name (A)` and `name (B)`, so D.1.3's
`tm_wire_read.py` relabelling from `games.jsonl` is not needed for a new
run. *Corrected 2026-12-05 (RAR-S146's wire smokes):* in a one-binary
run the per-move comments (`s=`, `t=`, `n=`) are attributed to the wrong
side in about half the slots, consistently within a slot, while the
results and the runner's per-colour clocks are right; a per-arm search
figure of such a run is not read from its comments, and whether
two-build runs share the defect is not shown. `tools/diag/colosseum_recount.py` stays as the cross-check of a
reporter change. It runs inside every wrapper run and agreed on the 0.5.0
re-pin's smoke runs; it is not run again per row.

**Faults, stops and estimates** (rule added 2026-10-11 from RAR-E29 and
RAR-E32). A registration adopts the runner's fault policy by reference
(Colosseum scores a time loss or crash as a game and fails the run above
its ceiling of 0.5% of games) and never writes a stricter clause of its
own: RAR-E29's "void on any forfeit" could not survive one OS hold in
16,000 games and had to be waived after the result was known. A stopped
SPRT is never extended, re-run or re-scored on a counterfactual, such as a
time loss rescored as a draw: RAR-E29 and RAR-E32 each stopped within one
forfeit of their bound, and both stand as played. The point estimate of an
SPRT that stopped at its first crossing of a bound overstates the effect;
it is recorded with the label "first-crossing estimate", never as the
effect's size.

Shared conditions on both paths: `3+0.03`, Hash 64, one thread, the UHO book
in random order, no adjudication, a 20 ms margin, and fourteen concurrent
games on pinned physical cores that never include CPU 0. A tune runs fifteen,
because both perturbation arms share a slot. `tools/colosseum/README.md` says
which run file is for what. On Colosseum every run, gauntlets and datagen
included, keeps each slot's engine processes from game to game (maintainer
decision 2026-10-14, with Colosseum 0.3.0); fresh processes per game
(`--engine-processes per-game`) return only for a measured problem with kept
engines.

**Opponents' clock options** (maintainer decision 2026-10-22). An opponent
plays with the smallest safe overhead for the 20 ms margin, not its shipped
default: those defaults were set for controls forty times longer, and at
`3+0.03` they cost the engine tens of Elo (Stockfish 11's `Move Overhead`
30 in the formula Rarog shares removes 23% of the opening horizon; Dragon 1
and Komodo 13.3 left 25–30% of their time unused in RAR-M75's games, see
`analysis/d12_tm_research_2026-10-22.md`). CCRL plays defaults too, but at
its controls they cost nothing, so these settings bring the pool closer to
CCRL's conditions, not further. The rule, kept identically in the GUI
registry and in every CLI run file: every engine that has such an option
plays it at 10 ms, or at the option's minimum if 10 is below it, until a
problem is seen with that engine, which then gets its own value recorded
here. Today that is Stockfish 10, 11 and 15.1 `Move Overhead` 10
(Stockfish's own default since 12); Komodo 13.3, 14.1 and Dragon 1
`Overhead ms` 10 (`Time Usage` stays at the engine's default, a style
setting); Ethereal 12.75 and Reckless `MoveOverhead` 10; Houdini 6 (0),
Houdini 3, Critter, Fritz, Rybka and Fire (no such option) unchanged;
Rarog's own default 10. A held rating measured before this decision
(RAR-M75 and earlier) carries the default and is not comparable with one
measured after it; an engine whose setting changed is re-rated in the next
round robin, and a row says which setting its rating was played at.

**Equal nodes are not equal work against a foreign engine** (RAR-S129,
2026-11-19). Under a node budget every search stops inside an iteration.
Rarog's root driver then plays the last completed iteration's move, and
its last report covers 75% to 85% of the budget in contested positions;
Reckless and Stockfish play from the interrupted iteration. A fixed-node
match of Rarog against such an engine is tilted toward it by that rule,
not by the kernel, and a PGN's `n=` for Rarog is the last completed
iteration's count, not the work done. Name the asymmetry in the
registration, and for a question about the kernel prefer two Rarog arms,
which share the driver. PLAN D.7.8.5 reads the rule itself.

### Toolchain and harness notes

`build_test.ps1` manifests bind every test asset to its executable hash, source
tree, compiler, build flavor and benchmark qualification. `colosseum.ps1`
and `datagen.ps1` validate those sidecars before launch.
Do not recreate or hand-edit a sidecar to bypass a mismatch; rebuild the asset.
Successful matches additionally reject crashes, time forfeits above the rate
ceiling and protocol failures, and archive hashes of their logs and PGNs.
Measure only on an idle host: `colosseum.ps1` refuses when another engine,
harness or build is running, or when the host is above 15% CPU, and
`-AllowBusyHost` records the waiver in the run's manifest.

xtask takes `llvm-profdata` and the other LLVM tools from the toolchain's own
`llvm-tools` before PATH: the raw profile format follows rustc's LLVM, and an
MSYS2 LLVM on PATH refused rustc 1.99's profiles (RAR-P36).

**Toolchain updates.** Rarog follows the latest stable Rust whenever
possible; a bump is qualified and recorded, and a measured slowdown does not
revert it (maintainer decision 2026-10-21). It is measured only when its code
differs, and every minor release it crosses is surveyed for features worth
using (maintainer decision 2026-12-03). A bump is a between-units change on
its own branch with a ledger row; RAR-P74 is the model. In order:

1. **Read the release notes** (doc.rust-lang.org/stable/releases.html) of
   every release from the pin to the new one, and `rustc -Vv` of both for
   the LLVM version. A minor release (`1.x.0`) brings features; a point
   release (`1.x.y`) brings fixes only.
2. **Survey the features of every minor release crossed.** Each item of the
   notes' Language, Compiler, Libraries, Stabilized APIs, Cargo and
   Compatibility sections is held against the tree (`src/`, `tests/`,
   `benches/`, `build.rs`, `xtask/` and the tool crates under `tools/`):
   `rg` for the pattern it replaces or the problem it solves, a probe
   compiled on the new compiler for any form in doubt, and clippy's
   `pedantic` and `nursery` sets run once for lints that point to new APIs.
   The verdict on each (adopt, defer with its trigger, or no use), with its
   sites and what it would give, simplification included, goes to
   `analysis/rust_<version>_features_<date>.md` and to the maintainer as a
   recommendation (`analysis/rust_1.100_features_2026-12-03.md` is the
   model). An adoption is its own commit after the pin, never in it,
   qualified by what it touches: a neutral engine change reproduces the
   fingerprint, and one in per-node code also takes the no-regression read.
3. **Register** the ledger row before any build: both compilers, the
   fingerprint, and the prediction whether the instructions change.
4. **Qualify on the new compiler**, each once on the final state:
   `cargo fmt --check`; `cargo clippy --all-features --all-targets`,
   `cargo clippy --all-targets` and `cargo clippy -p xtask --all-targets`
   at zero warnings; `cargo test` debug and `--release`; `cargo test
   --release --features texel --lib` and `--features tune --lib`; `cargo
   test -p xtask`; `cargo build --release` then `bench 13` at the
   fingerprint; `tools/build_test.ps1` for the xtask PGO path. A lint or
   test the new compiler fails is fixed in its own exact commit before the
   pin; a fix that would change behaviour stops the bump. The pin commit
   changes `rust-toolchain.toml`'s channel and, at a minor release,
   `rust-version` in `Cargo.toml` and `tools/donor-eval/bridge/Cargo.toml`.
5. **Compare the code before any timed read.** Two pext PGO builds and two
   plain builds a compiler, from clean trees: the base at the registration,
   before the pin, the candidate at the pin (`tools/nps_build_pool.ps1
   -Arch pext -Builds 2 -ExpectFingerprint <n> -OutDir <dir>`, and again
   with `-NoPgo`). Then `python tools/diag/code_compare.py <base pool>
   <candidate pool>` for each mode, which first refuses a pool that is not
   one image. Bytes are no test: a compiler that changes no code generation
   still moves data, and every displacement into it changes the code's bytes
   (RAR-P74).
   - **The same instructions in both modes:** no timed read. The record says
     so and how much moved; what placement alone does is not measured, and
     that is accepted.
   - **Different instructions:** the PGO no-regression read of *NPS work*
     below, on an idle host, with its pools built as that paragraph says;
     the plain read only when the maintainer asks to localise a change.
6. **Record** the result and calibration in the ledger row; PLAN's
   *Fingerprint* and *Development head* rows name the compiler; one
   `[Unreleased]` changelog line, "Building from source needs Rust
   <version>", replaces an earlier one in that section.

What bumps have cost: 1.98.1 to 1.99.1 (LLVM 22 to 23) 1.6% at the same
fingerprint (RAR-P37), all of it code generation (plain builds −3.6%,
RAR-P38); 1.99.1 to 1.100.0, an LLVM patch step, 0.24% with a profile and
about the same without (RAR-P58); 1.100.0 to 1.100.1, a point release on the
same LLVM, the same instructions at shifted addresses, not read (RAR-P74). A
bump across an LLVM major is a speed change to expect, not a formality.

If a PGO build dies with "target must match host", the rustup default host has
drifted to windows-gnu, so the pinned toolchain resolves to its gnu variant
and PGO training refuses. `rust-toolchain.toml` pins the channel, not the host
triple, so it cannot catch this — check `rustup show active-toolchain` first.

Games are pinned to physical cores, because unpinned Zen 3 runs carry a
hidden per-run offset of roughly ±10 nElo (RAR-M48). Colosseum does it with
`--placement auto` and one physical core of headroom, never CPU 0, where
Windows services most interrupts. An auto slot at one thread holds both SMT
siblings of its core. A thread beside its sibling keeps about 0.63 of its
work, so before 0.6.0 Rarog's four threads read 2.65 times one in an auto slot
and 4.03 sibling-free (RAR-P54, RAR-M82, 2026-11-03), and a multi-thread read
named its game cores by hand. Since 0.6.0 auto gives an engine that runs more
than one thread one logical CPU per physical core, and the wrapper requires
that rule (`siblings: one-logical-cpu-per-core` in the resolved placement) at
Threads above 1; `--cores-per-game` gives the slot as many cores as threads,
and an explicit list of game cores stays accepted. The 1T harness is
null-calibrated and shared with Basilisk;The 1T harness is
null-calibrated and shared with Basilisk; a new null pair (the same executable
on both arms, `-Mode calibrate`) is owed only after a scheduler or topology
change, never for a symmetric adjudication toggle (RAR-M03) and never for a
re-pin of Colosseum, which is qualified in its own repository (maintainer
decision 2026-10-22, on the 0.4.0 re-pin). Even on its trigger the agent
asks before handing one over.

NPS work: validate on a self pair first (it must read about 0.00%), pool
several PGO builds per arm because two PGO builds of identical source differ
by about 0.36% (RAR-P17, RAR-P18; not since 2026-11-23 at the latest: the profile
training is deterministic, so a pool of four is one image read in four sets of
processes, and the pool script's whole-file duplicate guard cannot see it, RAR-P74;
changing the method is the maintainer's), and keep compilation, profiling and unrelated load off the
match host. **The read, revised 2026-10-02 (RAR-P32,
`analysis/nps_method_study_2026-10-02.md`; two steps by maintainer
decision):** four pext PGO builds an arm from clean trees, interleaved
cycles of `bench 13 3`, each reading the best of its three runs, one warm-up
reading per build, every run archived. The estimate is the difference
between the arms' means of per-build medians, its interval a t-interval on
the per-build medians.
- **Step 1, two cycles, about 6 minutes (±0.4%).** At +0.9% or more the
  change is accepted; at +0.1% or less it closes `NO_CHANGE`.
- **Step 2, only in between: four more cycles, six in all, about 8 more
  minutes (±0.3%).** Accepted at +0.5% or more with the lower bound above 0.
  On a change that moves code, an accept below +1% is recorded as
  possibly code layout, because builds of one source can share a
  placement (Basilisk's BAS-P20 read −0.58% with identical hot code,
  gone with 64-byte function alignment; maintainer decision 2026-11-02).
- **A no-regression check** on a neutral change uses the same steps against
  −0.5%: step 1 passes at −0.1% or above and fails at −0.9% or below.
- **Disturbance:** load moves whole cycles by 2% to 4%. In step 1 the two
  cycles of an arm must agree within 1%, or the step is repeated; over six
  cycles a cycle more than 1% from its arm's median cycle is disturbed, the
  medians absorb two, and with three or more the read is repeated.

Twenty cycles reach only ±0.25%, because the builds set the limit, not the
cycles. The read is `tools/nps_read.py` (`--base <pool> --cand <pool> --out
<dir>` for step 1, `--extend <dir>` for step 2, `--report <dir>` to recompute
from the archive, `--no-regression` for a neutral change); its tests are
`tools/diag/test_nps_read.py`, and on RAR-P32's archived runs it reproduces the
study's deltas. It also reads a Linux pool in WSL, where the host measure is
the same, run through Windows' PowerShell, with the Linux side's processes
added; Linux PGO builds of one source are byte-identical (RAR-P57), so a WSL
read compares arms that differ by options on copies of one binary
(RAR-P62). `--smp` reads a multi-thread cell beside a read: no fingerprint
check and no verdict. It cannot yet read one on `bench 13`: at `Threads=4`
a depth-13 search on bench position 15 can run for minutes (RAR-P62). `nps_multibuild.ps1`'s bootstrap interval is not this interval
and is not quoted as one; that tool is kept only to compare with earlier rows.
The read refuses a busy host before step 1 and step 2 by the harness's own
measure (`--allow-busy-host` waives it, archived), and its per-cycle CPU
figure is that measure; the one-shot `LoadPercentage` it replaced read its own
start-up, 12–14% on an idle host. That measure is the kernel's
`GetSystemTimes`: WMI's raw processor counters, used before, read −35% to
+23% on a quiet host when Basilisk's identical reader was checked on
2026-10-29. Fresh executables are scanned by antivirus (RAR-M48), so a new
read first runs one short `bench 8 1` per build, which sets the scan off,
and then step 1 and step 2 both wait for 60 s under 10% load with no
competing process (`--quiet-seconds`); a scan still running holds the wait,
and a host never quiet in 30 minutes is refused. An idle start does not make a read clean:
the host's level wanders by about 3% in half an hour, and two of six reads
started idle were disturbed and wrong (RAR-P37), so the disturbance rule
stands and a disturbed read is repeated. Two pools of one source and
compiler read within ±0.4% of each other, so four builds an arm resolve a
change of 1% or more. To split a compiler's code generation from its use of
the profile, `nps_build_pool.ps1 -NoPgo` builds plain pools: its copies must
be the same code apart from the link's own stamps, and they are read as a
pool, because one binary's processes alone vary by up to 6% (RAR-P38). A
PGO build's processes also fall at random into one of two states on the same
tree, 0.40% apart in NPS, cause unknown (D.4.6's card), so a read of few
processes can draw them unevenly. A
plain build embeds its build directory's path, so it reproduces per
directory only.

**The game-position read (D.16.1, 2026-11-23; Colosseum CLI's since
2026-12-16, PLAN E.18.3).** The same pools, steps and thresholds as the bench
read, on positions from play instead of `bench 13 3`:
`tools/nps_positions_v1.jsonl`, 200 positions frozen by `tools/nps_positions.py`
from RAR-S139's games, the latest gate: moves drawn in proportion to their
thinking time, at most one a game, no mate or tablebase score, so its phase
mix is the games' (41/23/25/11% by non-pawn material against the games'
38/24/30/8% of time). Its manifest records the source's hash, the rule, the
seed and the budget, the median node count of the drawn moves, **186,000**;
the set is stored byte-exact (`-text`), and its SHA-256 is checked against the
manifest before a read. The read is the runner's `nps` in a run directory:
each pool's builds as the arm's builds, `--positions-file` the set, `--nodes
186000`, `--state cold --cold-init-depth 1` (a fresh process a search, warmed
by `go depth 1` before the charged one), `--option Hash=64 --option
Threads=1` (the gates'), two cycles for step 1, and step 2 the same command
with `--cycles 6`, which runs only the new four. The runner reports each
build's rate in each cycle, each arm's level, the difference with pooled and
Welch intervals, and how many searches differ in move or node count from
their arm's first search of the position: the tree check, which a read with
any divergent search does not pass. The step-1 and step-2 rules above are
applied to its difference and pooled interval. It agreed with this tool's
earlier read on pools `2191ab2` and `9f3c512` (the arms' levels within 0.11%;
+1.02% [+0.88, +1.15] against +1.21% [+0.77, +1.65]; no divergent search;
`analysis/colosseum_cli_060_adoption_2026-12-16.md`), and `nps_read.py
--report` still recomputes an earlier read from its `raw.json`.A cycle takes under three minutes, step 1 about seven minutes.
The self pair (two four-build pools of `415ec4f`, engine source as at
`4ea670f`) read **−0.16%
[−0.41%, +0.08%]** over 2 cycles. D.16.2 (2026-11-24) kept the bench read as
the speed read: on a memory change and a node-work change the two reads
agreed within their combined intervals, the memory change by 0.007
points. On the memory change the bench read's step 1 did not exclude zero
where this read's did, so a registration of a small memory change may
name this read beside it, before its reads
(`analysis/d162_bench_vs_play_2026-11-23.md`).

Speed to Elo at `3+0.03`: roughly 2 Elo per 1% NPS, measured twice on
behaviour-neutral speed passes, +10.35% NPS for +20.3 ± 7.1 Elo and +18.4%
(+16.7% inside the games) for +35.5 ± 9.0 (RAR-S98). That is about 145 Elo a
doubling over this range, well above the textbook 60, which predicted +15
for the second pass. Nothing is measured beyond +18% or at a slower control:
there, convert through doublings and say which figure was used (the oracle's
1.80x NPS deficit reads 51 Elo at 60 a doubling and about 120 at this
engine's own rate, and neither is measured).

### Matched ablation (deficit decomposition)

**Retired 2026-10-03 (B.9).** `ee02ed1` removed Rarog's side of the
instrument: the `ablate` feature, `Searcher::ablated`, `AblationMask` and
the ten guards. The protocol below stays as the recipe. To bring it back,
restore those from `a0ddbbf` (the head before the removal): `Cargo.toml`'s
`ablate` feature, `ablated()` in that tree's `search/mod.rs`, `ablation_mask`
in its `search/params.rs` and the guards in its `search/node.rs`. Their bits
are the core's, not the list below: 0 razoring, 1 reverse futility, 2 null
move, 3 ProbCut, 4 IIR and hindsight reductions, 5 move-loop pruning, 6
singular extensions, 7 late-move reductions. The oracle's side was the tag
`oracle/hybrid-ablate`. The three `oracle/*` tags hold a snapshot of
Stockfish and leave the repository by maintainer decision of 2026-12-03
(D.18: no other engine's code in the repository's current state), deleted
by the maintainer once that work is on `master`; their commits are
in a bundle under `local/`, and `tools/oracle-hybrids/README.md` says how
to bring them back and how to rebuild the oracle without it.

How the deficit was decomposed, and the procedure for every later use.
`analysis/ablation_design.md` holds the reasoning; this is the operation.

One shared bitmask on both engines — 0 razoring, 1 futility-child, 2 nullmove,
3 probcut, 4 iir, 5 shallow-pruning, 6 extensions, 7 lmr — so the same number
ablates the same mechanism on each side. Oracle: `oracle/hybrid-ablate` from the bundle.
Rarog: `--features ablate` once restored as above, which compiles every guard away in a shipped build.

0. **The harness refuses to start when an engine does not expose an option
   being set.** fastchess only warned and then played the whole match at the
   default, a completed run that measured nothing; that happened twice here,
   once from a malformed option name, once from a binary that predated the
   switch. If `colosseum.ps1` aborts with "does not advertise", rebuild the
   arm; never work around it by dropping the option.
1. **Prove every bit live before trusting any number from it.** Nodes to a
   fixed depth must MOVE for each bit. A guard that reads x1.00 is dead — one
   did, because its anchor landed on the diagnostic `prune_shadow_*` block
   instead of the live site.
2. **Prefer matched CROSS-ENGINE runs to self-play deltas.** Play Rarog against
   the oracle at the SAME mask and read `G(0) − G(mask)` as the Elo that
   mechanism explains. One run per mechanism, one scale, no self-play
   inflation.
3. **Keep the ablated arm inside roughly 20–80%.** Outside it the Elo curve
   saturates: at 6% it runs 30.8 Elo per score point against 6.9 near parity,
   a 4.4x amplification, and a 3-point score difference reads as 105 Elo of
   nothing. Ablating four mechanisms at once collapsed both arms and produced
   exactly that.
4. **~2,000 games is enough.** These are 40–250 Elo effects; stop as soon as
   the intervals separate. Large effects are cheap, which is the whole reason
   this instrument beats gating candidates one at a time.
5. **Mechanisms under ~10 Elo are NOT measurable this way at `3+0.03`.**
   Roughly 10 time forfeits per 3,000 games is worth ~1 Elo, so for razoring
   and IID the noise equals the signal. Use fixed nodes or a longer TC.
6. **Net out NPS before comparing engines.** Rarog runs 1.80x the oracle's
   speed, worth ~51 Elo. It cancels in `G(0) − G(mask)` but not in any absolute
   statement about which search is better.

### Texel convergence procedure

**`analysis/texel_fitting_handbook.md` is the full reference** — resources, the
five-stage pipeline with commands, every tool, the settings and why they are
what they are, the corpus contract gates, and the traps. Read it before running
a fit or building a corpus. The ten rules below are the policy it implements.

Texel is cheap enough to run locally, but its static loss is not a strength
verdict:

1. Mechanically verify label domain and source before fitting. Self-play-WDL
   means exactly `0`, `0.5`, `1`; a filename, float in `[0,1]` or prose summary
   is not proof. Audit independent starts, duplicate games, phase/material and
   mate/decisive coverage, plus the exact named adjudication profile and its
   result cross-tab.
2. Keep stable whole-start hash train/validation/frozen-test splits. Retain the
   rule-50 clock in position identity, reject replay leakage, publish only
   exact per-phase quotas and hash every input/output. Never tune on the frozen
   test set.
3. Enumerate every real `EvalParams` slot and name its fitting instrument,
   algebraic gauge, invariant or measured unidentifiable disposition. Historical
   groups, PSTs and old sparse findings are not frozen. The inventory must sum
   exactly to the registry size.
4. Trace every linear term exactly and verify full evaluation reconstruction.
   Capped/bucket-selecting nonlinear terms require re-evaluation, coordinate or
   finite-difference evidence; trace activation alone does not validate their
   gradient.
5. Record the initial vector, gauge/invariant/free coordinates, activation,
   identifiability and semantic sign/bounds before selecting weights. Inspect
   post-fit covariance/compensation for materially moved families before games.
6. Smoke the complete vector→bake→source→rebuild chain with absurd changes in
   every instrument class. Check native exit codes and require source plus
   fingerprint movement; unchanged behavior after a broad fit is a failed wire.
7. Retain the complete train/validation trajectory. The validation-selected
   vector must be settled, not a transient fly-through or a semantic sign
   violation. Serialize and reload the integer candidate, then report the
   frozen test once after selection using exact full evaluation against an
   explicit saved source vector. A floating optimizer vector or prior-stage
   comparator is not the deployable model.
8. Fit and gate the complete existing linear/nonlinear HCE before adding
   features (done at RAR-E06; every C-phase family cluster repeats the fit). Run a local covariant fit after each later structural cluster.
   Apply registered
   static semantic/loss/NPS filters as refutation only. Bake the fit into
   clean PGO and SPRT the cluster; a lower loss alone accepts nothing.
9. After a structural cluster (PLAN C.3-C.7), rerun the complete instrument schedule.
   Repeat a data cycle only for a prospectively registered
   changed-data hypothesis supported by validation and the baked game verdict.
   Stop at the first no-gain/failed cycle or convergence to the same attractor.
10. Keep search parameters fixed during HCE fitting; remeasure their populations
    at PLAN C.10 rather than co-tuning evaluator and search.

The registered RAR-E06 offline run was one command from a clean worktree, and
is the template for every C-phase refit:

```powershell
pwsh -NoProfile -File tools\texel\fit_complete.ps1
```

It first publishes or hash-verifies the qualified 2,300,000 / 127,778 /
127,778 corpus. It then fixes validation-calibrated K and runs 40-epoch
nonlinear king safety on 200k positions, 200-epoch complete sparse linear Adam
(`lr=0.3`, L2-to-stage-prior `1e-7`), a second nonlinear pass and a 60-epoch
linear polish. The schedule opens the frozen test only at the end; a later
fit on the same corpus defers it to its registration, which reads it after
the games if it needs it (`-DeferFrozenTest`, the handbook's *A dataset fitted
more than once*; maintainer decision 2026-10-08). All logs,
vectors, settings, hashes, support/cohort reports, source patch and candidate
binary are retained under `local/tools/results/hce-fit-<timestamp>/`; source and the
normal release binary are restored. Review those artifacts before applying a
patch or registering games. The command itself supplies no strength verdict.

### Evaluation change under a fitted search

The search's cp-valued margins, its correction history and its aspiration
windows are fitted against the evaluation the engine plays. An evaluation
that predicts outcomes better can still lose through them: RAR-E19 and
RAR-E20 read −104.5 ± 10.6 Elo at equal time and −110.0 ± 11.5 at equal
nodes for a function whose static loss was 24% lower where it differed. The
loss was per node, not speed. Every evaluation change, hand-crafted unit or
network, therefore goes through these steps (maintainer decision 2026-10-06;
PLAN Phase C's cluster shape carries them for Phase C):

1. **Static screens.** The donor-direction residual
   (`tools/diag/donor_residual.py`) and the full-against-played loss by
   |score| band (`local/analysis/artifacts/c03-lazy/full_vs_played.py`'s method;
   the full side is `rarog-texel --dump-scores <csv> <out> --full`, the
   played side the same command without `--full`);
   record the candidate's magnitude distribution against the head's. A
   candidate that moves the distribution is flagged before any game.
2. **Tree read.** About 70 positions from the latest gate's games, depth
   12, both arms from a cleared table, the per-position ratio distribution
   and the correction-residual counters (`local/analysis/artifacts/c03-lazy/lazy_tree.py`'s
   method). `bench 13` under-reads it (3.2% against 8.1%).
3. **Gate 1.** SPRT `[0,3]` at `3+0.03`, search unchanged.
4. **Margin block**, when gate 1 fails or step 1 or 2 flagged the
   candidate; a flag means gate 1 cannot accept alone and gate 2 decides.
   When gate 1 passes and nothing flagged, the agent asks the maintainer
   before handing anything else over: the block may still run when compute
   is free (a night with nothing queued), and is otherwise skipped, the
   unit landing on gate 1 with the head's margins until C.10. An optional
   block's registration states how its margins are accepted: gate 2
   against the head cannot separate them from the unit's own gain, a read
   of the tuned against the untuned margins can (maintainer decision
   2026-10-08, after RAR-E24's block measured +19.3 ± 9.3 Elo over the
   untuned margins on a flagged unit that had already passed gate 1; it
   withdraws the same day's rule that ran the block only on a gate-1
   failure). **Inside Phase E** (maintainer decision 2026-12-04) a
   flagged unit that passes gate 1 lands on gate 1 with the head's
   margins, its flag recorded, and E.10's closing fit, which holds
   these 65 coordinates, is its block; RAR-E24's gain is collected
   there, once, on the final evaluation. A unit that fails gate 1
   runs its block and gate 2 as above, which refits for every unit
   landed before it. Nothing is released inside the phase, so no
   head ships between. The block is one
   rule-7c SPSA block (2,000 iterations × 30 games) over the fixed surface
   below, evaluation weights fixed, seeds the head's values, registered
   before the first game. The surface is the same for every unit so that
   gate-2 results are comparable and the block's movement is itself a
   reading of how far the evaluation's shape moved:
   the port's evaluation-coupled margins (restated 2026-12-14 at PLAN
   E.17.1, `analysis/e171_margin_fit_2026-12-14.md`; the compact kernel's
   69 options, from `KWrapRawBase` to `LazyMargin`, left with it at
   E.15.4). It holds every constant stated in score units (compared with
   or added to a static evaluation, a search value, alpha, beta or the
   correction), converting into or out of them, or multiplying a score
   margin inside its own formula: 65 coordinates, the first group of
   RAR-S149's surface, with its seeds, ranges and steps by that record's
   rule.
   - The evaluation's growth with material: `EvalMaterialDiv`.
   - The correction's weights: `CorrPawnWeight`, `CorrMinorWeight`,
     `CorrNonPawnWeight`, `CorrCont2Weight`, `CorrCont4Weight`,
     `CorrCont6Weight`; its updates: `CorrUpdateMinor`,
     `CorrUpdateNonPawn`, `CorrUpdateCont2`, `CorrUpdateCont4`,
     `CorrUpdateCont6`, `CorrUpdateBestMove`, `CorrUpdateNoBestMove`,
     `MulticutCorr`; its consumers: `LmrCorrDiv`, `FutCorrDiv`,
     `SeCorrDiv`.
   - Before the moves: `HindsightEvalSum`; `EvalDiffMin`, `EvalDiffMax`,
     `EvalDiffOffset`, `EvalDiffMain`, `EvalDiffPawn`; `RazorMargin`;
     `FutMultBase`, `FutMultMax`, `FutMultNoTtHit`, `FutImproving`,
     `FutOppWorsening`; `NmpFailHighBonus`, `NmpDepthMul`,
     `NmpImproving`, `NmpBase`, `NmpREvalDiv`, `NmpNearMiss`;
     `ProbcutMargin`, `ProbcutImproving`, `SmallProbcutMargin`.
   - The move loop: `CapFutBase`, `CapFutLmrDepth`, `CapFutHist`;
     `QuietFutBase`, `QuietFutLmrDepth`, `QuietFutAboveAlpha`;
     `SeBetaDepth`, `SeBetaTtPv`, `SeDoublePv`, `SeDoubleQuietTt`,
     `SeDoubleTtMoveHist`, `SeDoubleDeep`, `SeTripleBase`, `SeTriplePv`,
     `SeTripleQuietTt`, `SeTripleTtPv`, `SeTripleDeep`;
     `LmrAlphaEvalMin`, `LmrAlphaEvalMax`, `LmrDeeperMargin`,
     `LmrShallowerMargin`.
   - After the moves: `FlEvalMargin`, `FlParentEvalMargin`.
   - Quiescence: `QsFutilityMargin`.
   - The root: `AspDeltaMssDiv`, `AspGrowth`.

   Out, each for its cause (the card's census): `HceScale`, the block's
   gauge, and `CorrEvalDiv`, the correction's; `CorrUpdateScale` and
   `MulticutCorrScale`, redundant beside a coordinate of the block; the
   three blends whose two weights sum to 1024 (`FutReturnBeta` and
   `FutReturnEval`, `QsStandPatValue` and `QsStandPatBeta`,
   `QsFailHighValue` and `QsFailHighBeta`), which need one weight a pair
   in the engine first; the seeds under 8 (`FutMultDepth`,
   `LmrAlphaEvalMul`, `SeDoubleBase`, `AspDelta`); `CorrContNone` and the
   correction's two starting values, under a unit of score;
   `EvalMaterialPawn` and `EvalRule50Div`, the evaluation's own shape;
   `NmpMinBeta`; and what the evaluation does not enter: plies, depths,
   counts, reductions, history amounts, the exchange thresholds and the
   clock. Rule 2 holds: evaluation and search coordinates never share a
   tune, `EvalMaterialDiv` excepted as the wrapper pair was. The port's
   search sets no lazy threshold, so `LazyMargin` has no successor.
5. **Gate 2.** The candidate with its retuned margins against the head,
   SPRT `[0,3]` at `3+0.03`. Gate 2 accepts. A unit that fails both gates
   is a worse function for this engine; one that fails gate 1 and passes
   gate 2 is accepted with its margins, and its record says what they
   moved. An equal-node companion read (`colosseum.ps1 -Mode match -Nodes
   150000`) may be registered to tell time from per-node loss; it accepts
   nothing.
6. **Longer control.** An accepted unit gets a `10+0.1` direction read
   (1,000 games, `match-fixed-ltc.toml`); a negative read reopens it. A
   unit that fails gate 2 above −5 Elo and whose cost is nodes, not speed,
   may be re-gated once at `10+0.1`, registered before the read.
7. **Attribution inside a unit** uses family masks for tree reads or
   2,000-game reads, never gates. **C.10** stays the full joint tune.

For a network, fix the output scale first (train to WDL, normalise so one
logistic maps the output to win probability) so the margins keep their
meaning across nets; the steps then apply unchanged.

### SPSA go/no-go procedure

The generic harness is retained. The current roadmap owes SPSA where a
cluster's registration names its live coordinates (PLAN B.2.3, B.6, C.9,
C.10, F.6); each is registered fresh with its surface and horizon. An
undirected broad tune stays forbidden, and HCE and search coordinates are
never mixed in one run.
Before any SPSA:

1. Name the strength-bearing mechanism and show local evidence that its
   consumers are misfit.
2. Estimate plausible Elo and opportunity cost before optimizing schedule
   details. Cancel if the plausible gain is inside the gate's dead zone.
3. Gate categorical switches separately and freeze the winner in both arms.
   Never pin a binary knob as an SPSA constant — a pinned A/B knob is an
   unmeasured assumption.
4. Select continuous coordinates from activation and interaction evidence. Do
   not target a historical coordinate count merely because it exists.
5. For a nontrivial surface, register a bounded sensitivity pilot (default
   128 iterations x 32 games unless signal/budget justifies another size).
   Pilot theta diagnoses sensitivity only: never promote it or use it as the
   full tune's seed.
6. After the pilot, re-audit the entire active interacting surface. A pilot
   coordinate returning to its seed may be inactive; an omitted high-activity
   coordinate can invalidate the proposed full tune. The full tune starts from
   accepted engine defaults.
7. Register the tune as one run (PLAN rule 7c): the surface, the fixed
   values, the binary hash and fingerprint, the slots, the ceiling in
   iterations and games, the perturbation (two steps, graded by room), the
   gain (`r_end` 0.00155), the checkpoints and the estimator, before
   launch. The test, the checkpoints and the ceiling never change after
   the first game.
8. Check the surface against the tune binary's listing and with the
   converter's `--check` (below; the coverage audit's script left the
   tree at D.18's prune, 2026-12-03), and register surface, fixed values,
   iterations, games per iteration, slots, the budget in games, gain and
   estimator before launch. On Colosseum the shape is **15 slots and 30 games
   per iteration**, so the ceiling's budget is `iterations x 30` games
   (RAR-M62); `tools/spsa_config_to_colosseum.py <group> --rule7c --ceiling
   <N>` converts the registered surface for that ceiling, prints the
   coordinates without two steps of room, and `--check` refuses a file that
   has drifted from it. The conversion grades each perturbation by its room,
   which is the rule for the hazard below: a seed within `c0` of a range end plays one arm
   clamped at the rail (the engine clamps the option) until the
   perturbation decays below the gap, which biases that estimate's
   magnitude (RAR-S104: `CoreRfpCorrection`, seed 80 on `0..=2048`,
   perturbation 256, clipped on all 4,000 iterations); keep such a
   coordinate's step inside its range.
9. Theta is the rounded centres at the checkpoint where the tune stopped
   (`theta-<K>.txt` in the run directory), without selection among
   checkpoints. The fit is gated once, theta against the seeds on the tune
   binary. Where the tune's own read of its gain is +10 Elo or more, the
   gate is a fixed 6,000 games and passes when its 95% interval excludes 0
   (Basilisk's BAS-S56 rule; it passes a true +10 with 96%); otherwise it
   is the `[0,3]` SPRT. The read chooses the instrument before any gate
   game. Bake theta into a fresh clean PGO binary whose `bench 13`
   reproduces the tune binary's count with theta set. Before the bake,
   `python tools/spsa_theta_audit.py <run dir> <config> --at <K>` lists
   the coordinates that moved a full step (the b43 step), finished at or
   near a range end, or turned against their finish by a full step. The
   tune's analysis gives each a line on what it shows: a term tuned toward
   off, two terms moving to cancel, a margin compensating for a
   mis-scaled input, a rail hiding a wanted value. The analysis never
   changes theta; a finding becomes a registration of its own
   (maintainer decision 2026-11-02).
10. A tune is paused by one interrupt (Ctrl+C) in its terminal and
   resumed by its own command. The runner starts no new game, gives the
   games in flight 30 seconds and counts only whole iterations, so the
   iteration in flight is replayed; the run directory keeps the seed,
   the schedule, the horizon and the checkpoints, so the stop rule is
   unchanged. The wrapper never pauses a tune for a read. A read of
   the centres against the start plays on the tune build with the tune
   paused or stopped, takes its values from `spsa history` without
   writing into the run directory, and decides nothing in the run; its
   game count comes from its own rule (PLAN D.7.11,
   `analysis/d711_fit_2026-11-20.md`).
11. A tune sets no fixed fault limit (`--max-engine-faults`,
   `--max-time-losses`). The runner ends a tune that passes one on an
   invalid iteration, and a run directory holding one cannot be resumed
   (CLI 0.5.0, `spsa_driver.rs`, `TerminalCheckpoint`), so a fault the
   maintainer accepted could not be played past. The runner's own
   allowance stays, and any fault reads FAULT at the next checkpoint
   (rule 7c).

### Branches and pull requests

`master` is the trunk (maintainer decision 2026-10-09). Each coherent piece
of work lives on its own short-lived branch: a PLAN unit (`c3-king` for
C.3), or one between-units change (a tooling fix, a documentation pass, a
research leaf's close). On the branch the AGENTS rules hold unchanged:
small verified commits, engine and documentation apart.

1. Before the PR, merge `master` into the branch if `master` moved, so the PR
   shows only the branch's own change; resolve conflicts there.
   Then clear the build output, which grows to gigabytes, while nothing
   builds or plays: every folder of `target/` but `target/dist`
   (`Get-ChildItem target -Directory -Exclude dist | Remove-Item -Recurse
   -Force`), every build in `target/dist` but the newest of the branch's
   head, and every `.exe` in `tools/test_engines/` no open step plays. Before
   deleting a test build, check that its sidecar names its SHA-256 and a
   commit that still exists; the sidecar stays (maintainer decision
   2026-12-18).
2. The PR's title and description become the squash commit's message,
   written as Stockfish and the Linux kernel write theirs: a short
   imperative title saying what changed ("Rebuild king safety"), with no
   result and no phase, leaf or ledger reference; a few plain lines on what
   and why, wrapped at 72 columns; the test results, one line each
   (`STC 3+0.03: +32.7 ± 8.9 Elo (2,450 games)`); then `Bench: <n>`, the
   `bench 13` count `master` will have. A PR runs `CI` and `Release`; the
   maintainer squash-merges it once both are green.
3. Before the PR, `python tools/diag/check_citations.py` passes
   (`docs/rules/evidence.md`, *Cited commits*). After the merge the branch is deleted; its commits stay
   citable under the PR, and the next change names the squash commit as the
   landed state in the records.
4. A gate arm or other throwaway branch is deleted once its recipe is
   recorded (`docs/rules/evidence.md`). No permanent release branches and no
   history tags: a tag or kept branch is proposed to the maintainer, never
   created alone.

### Phase close and the local folder

The tree holds the engine, what builds, tests and releases it, the
documents and the tools in use. Everything else worth keeping lives under
`local/`, which Git ignores and the maintainer backs up outside Git
(maintainer decisions 2026-12-03, D.18). `local/` is laid out as the tree
is: a file that left `analysis/<name>.md` is `local/analysis/<name>.md`, so a path a
document names and the tree lacks is read there.

**While a phase is open** nothing leaves. An experiment is registered in
its own tracked file before its run (*Experiment registration*), so the
commit that adds the file shows the prediction came first, and
`tools/diag/check_freeze.py` reads that order. PLAN keeps the phase's
steps in full, the closed ones too, and by naming their records, analyses
and recipes it keeps them in the tree.

**When a phase's last step closes:**

1. In PLAN, mark the phase's heading `— CLOSED <date>` over a summary of
   one or two sentences and move the phase's text, verbatim, to
   `local/docs/archive/PLAN-phase-<letter>-<date>.md`. Cut the
   checkpoint's rows, the holds and the order of work down to what is
   still open, the cut text appended to the same file. Add the phase's
   steps to HISTORY, each with how it closed.
2. `python tools/diag/phase_sweep.py` counts what nothing kept names any
   more, and `--list <group>` shows a group file by file with what keeps
   each. Read the list. A file that should stay is named in the document
   or code that needs it; it is never excepted in the tool.
3. `python tools/diag/phase_sweep.py --apply` untracks those files
   (`git rm --cached`), moves their bytes to `local/` and turns the kept
   documents' links to them into plain text. Nothing is deleted.
   `python tools/diag/check_citations.py --prune` then drops the foreign
   identifiers that only swept files cited.
4. Regenerate the board and run `check_guide.py`, `check_rules.py`,
   `check_citations.py`, `check_dispositions.py`,
   `phase_sweep.py --links` and the tools' tests
   (`python -m unittest discover -s tools/diag -p "test_*.py"`).
5. Commit the sweep alone and name its parent commit in HISTORY's entry:
   every swept file is readable there (`git show <parent>:<path>`),
   whatever happens to `local/`.

**What `local/` holds, and how each kind is had without it:**

| Kind | Under `local/` | Without `local/` |
|---|---|---|
| Swept records, analyses, recipes and study scripts; closed phases' PLAN text | the path each had in the tree; PLAN text in `docs/archive/` | Git's history: every file of a sweep is in the sweep's parent commit, which HISTORY names (`git show <parent>:<path>`); the parent is a branch's commit and stays reachable under its pull request (`docs/rules/evidence.md`, *Cited commits*). PLAN's text is `docs/PLAN.md` at the commit HISTORY names for the phase |
| Patches against another engine (the donor-eval bridge, the dev oracle hybrid, the king-term instruments) | the path each had under `tools/` | the README or docstring beside the tool that applies it names the file, its SHA-256, what it applies to and what it adds; each is also in Git's history, last on `master` at `60b37dd` |
| Run outputs and raw evidence: games, logs, binaries, build pools, traces, one study's scripts | `tools/results/<run>/` and `analysis/artifacts/<name>/`, the places the harness writes to | nothing: they exist on the development machine and in its backup only. The tracked record carries the result, the recipe and the hashes, which is what a rerun needs |
| The classical oracle hybrid: its three tags as a bundle, its Stockfish tree and its built binaries | `refs/oracle-tags-2026-12-03.bundle`, `hybrid/` | `tools/oracle-hybrids/README.md` describes the hybrid well enough to build one again; the tags' own bytes are nowhere else once the tags are deleted |
| The retired board branches of 2026-12-11, as a bundle on `master` at `23b60bc` | `refs/boards-2026-12-11.bundle` | RAR-P78 says what each arm was and how it read; the kept arm is in the tree, the others' code is nowhere else |

### Release

A release is cut by pushing one tag; the GitHub form is never typed into.
`.github/workflows/release.yml` (E.3.1) validates, builds and publishes, and
nothing exists on GitHub until every cell has passed.

1. Close `CHANGELOG.md`'s `[Unreleased]`, which collected each change as it
   landed (`docs/rules/documents.md`), as `## [X.Y.Z] - YYYY-MM-DD`. The section
   opens with a short summary and a `### Highlights` list of the basics; the
   release page shows only those, each paragraph joined into one line, and
   links the full section at the tag. Read the section once as a user would
   and cut it to `docs/rules/documents.md`'s user-facing rule (short, plain,
   one rounded strength line). Then
   bump `Cargo.toml` to `X.Y.Z` (bench unmoved), and mark the release
   released in PLAN's checkpoint: its *Released baseline* row names
   `X.Y.Z` at the fingerprint the *Development head* row declares, and
   PLAN and HISTORY record it (as for 2.4.0 and 2.5.0, the release commit
   says released; a failed tag run is repaired by retagging, after which
   it is true). These go on a short release branch and reach `master` by a
   squash PR like any other change. A PR to
   `master` runs both `CI` and `Release` (a candidate build of the five
   assets with every check the tag run makes, publishing nothing). While
   `Cargo.toml` holds a plain `X.Y.Z`, that run also passes `release-check`
   for `vX.Y.Z` (all but the tag's name and the commit's place on
   `master`), so a green release PR is a releasable one; a `-dev` version
   skips it (step 6 keeps `master` on a `-dev` version between releases);
   squash-merge only when both are green. Both workflows should be required
   checks on `master` in the repository's branch protection.
2. On the merged `master` commit, before pushing anything:

   ```powershell
   git fetch origin; git checkout origin/master --detach
   cargo xtask release-check vX.Y.Z --notes release-notes.md
   ```

   It refuses a tag that does not name `Cargo.toml`'s version, a commit not
   reachable from `origin/master`, a changelog without a dated section for
   the version, a section with neither a summary nor highlights, or a PLAN
   that does not mark the version released at the declared fingerprint, and
   writes the section's summary and highlights, with the link, as the notes.
3. The PR's `Release` run is the rehearsal. A manual one (`Actions →
   Release → Run workflow`, or `gh workflow run release.yml --ref master`)
   is needed only when `master` moved without a PR; it builds,
   `verify-isa`-checks and benches the five assets, keeps them as a workflow
   artifact and publishes nothing.
4. Tag and push:

   ```powershell
   git tag vX.Y.Z; git push origin vX.Y.Z
   ```

   The workflow asserts one `bench 13` fingerprint across the five assets
   equal to the one PLAN's checkpoint declares in its *Development head*
   row (at a release commit the *Released baseline* row names the same
   version at the same fingerprint), then creates the release, marked
   latest, with the assets and the summary and highlights as notes.
5. A failed run is repaired by deleting the tag (`git push origin
   :refs/tags/vX.Y.Z; git tag -d vX.Y.Z`), fixing `master` and tagging
   again. Never re-run a failed cell against a moved `master`.
6. Once the release is published, the first commit of the next branch to
   reach `master` bumps `Cargo.toml` to the next `-dev` version
   (`2.6.0-dev` after 2.5.0), with `Cargo.lock` and
   `tools/texel-tuner/Cargo.lock` following, before any other work; it
   rides in with that PR rather than a PR of its own (maintainer decision
   2026-10-05). Otherwise the first change that moves
   the fingerprint fails every PR's `release-check`, since a changed engine
   would still call itself the released version. The bump is an engine
   commit: bench unmoved, `uci` answering `id name Rarog dev-<date>-<hash>`.
7. **A patch release.** When a released version needs a fix and `master`
   is shippable, the fix lands on `master` and a new release is cut from it
   as above. When `master` already holds work that should not ship yet:
   land the fix on `master` by its own PR first, then cut the patch from a
   temporary branch of the line's last release (the maintainer decides; it
   is the one branch made only for a release):

   ```powershell
   git switch -c patch-X.Y.Z vX.Y.(Z-1)
   git cherry-pick -x <the fix's squash commit on master>
   ```

   On that branch: `Cargo.toml` and both locks to `X.Y.Z`, a dated
   `## [X.Y.Z]` CHANGELOG section, PLAN's *Released baseline* row naming
   `X.Y.Z` at the fingerprint its *Development head* row declares (updated
   there if the fix moves `bench 13`); suites green; `cargo xtask
   release-check vX.Y.Z` passes, since the commit descends from `vX.Y.0` on
   `master`. Then tag and push the tag alone (`git tag vX.Y.Z; git push
   origin vX.Y.Z`); `release.yml` accepts it on the same rule. Delete the
   branch: the tag keeps the commit. `master`'s CHANGELOG gets the same
   dated section by its next PR.

A build is named `rarog-<name>-<os>-<x64|arm64>[-<tier>][-<kind>]` (PLAN
E.3.2): `<name>` is what `id name` reports, `X.Y.Z` at a release (the tag
keeps its `v`) and `dev-<commit date>-<8 hash characters>` otherwise, with
`-m` before the hash when the tree differs from the commit; an x64 single-tier
build names its tier (`base`, `sse42`, `avx2`, `pext`, or `native` in its
place); then `nopgo`, `debug` and the feature kinds, in that order. A PGO
build with the default features names no kind. The release's five binaries are
the universal x86-64 binary, `rarog-X.Y.Z-<linux|windows>-x64[.exe]`, and the
three `rarog-X.Y.Z-<os>-arm64[.exe]` (PLAN E.3.3, RAR-P56). Each ships in an
archive of its own, `rarog-X.Y.Z-<os>-<arch>.zip` (Windows) or `.tar.gz`
(Linux, macOS; the executable bit kept), holding one folder of that name with
the binary, `LICENSE`, `LICENSE-Fathom` (`vendor/fathom/LICENSE`),
`README.md` and `CHANGELOG.md`. `cargo xtask package --binary <file> --out
<dir>` stages the folder and has the system's `tar` write the archive (on
Windows the bsdtar in `System32`, by its full path: the first `tar` on a PATH
may be GNU tar, which cannot write zip), then checks and lists it; `cargo xtask
unpack <archive> <dir>` takes the files out with the same tar, and xtask has no
dependency for either. The workflow packages each binary on the runner that built it and
runs the ISA, smoke and fingerprint checks on the copy taken out of the
archive, so a checked binary is the one a user extracts. The universal
binary (`cargo xtask build --universal`) holds the four tiers' PGO builds,
every function aligned to 64 bytes and every global renamed per tier after
PGO, behind a baseline dispatcher (`universal/dispatch.rs`) that picks the
fastest tier the CPU runs; `RAROG_ISA=<tier>` forces one, for a forced-tier
bench or a measurement, and a tier the CPU cannot run is refused. Every
measurement stays on the single-tier `pext` build. Every `cargo xtask` build
for Windows and Linux links the C runtime statically (`+crt-static`: the
Visual C++ runtime and the UCRT, or glibc as a static PIE), and xtask refuses
a binary that still imports one or has a dynamic loader (RAR-P57); macOS
cannot, so its binaries need only `libSystem` and macOS 11.0 or newer (the
release checks that 11.0 is the minimum). A static Linux binary carries
glibc's variants of its string and math functions for newer instruction sets
(SVE `memcpy` on arm64, AVX `memmove`), which glibc picks at run time; the
ISA check leaves out only those variants, named by their instruction set, and
GCC's aarch64 unwinder, which reads the SVE vector length only for an SVE
frame, and holds the rest of the runtime to the contract. So the Linux release
builds on `ubuntu-24.04`: 26.04's `libc.a` runs AVX2 code outside its
dispatch, and its binary failed on every CPU below AVX2 under SDE. The release benches every
forced tier on its runner and checks the selection under Intel SDE
(`tools/diag/check_universal.py`). The start-up line names the tier and kinds;
`id name` never does, since rating lists key on it. `RAROG_DEV_ID=<date>-<hash>`
fixes a development build's name for a byte-identity comparison. `cargo
xtask build` names the file and runs the engine to check it reports that name.
GitHub's per-asset digests are the checksums to compare against.

### Opening book

SPSA and the default SPRT both use `tools/books/UHO_Lichess_4852_v1.epd`,
paired and reversed, at `3+0.03`. That alignment is the point: the optimizer
and the confirmation gate see the same opening and clock distributions. Use a
second book or LTC as an extra robustness check for a mechanism suspected of
condition sensitivity; do not create an unnecessary tuning/confirmation
mismatch.

## Decision rules

- One item open at a time; each candidate gates against the current accepted
  head, never against a stale baseline or another unresolved candidate.
- Categorical architecture is gated before its constants are fitted.
- A touched dormant switch must be removed, kept inert with a named owner, or
  separately gated. It is never activated opportunistically.
- Borderline results are not accumulated as hidden debt. Accept or revert.
- One gate, one read. An SPRT's verdict and its estimate at the stop are the
  record; no fixed match of the same pair runs beside it. Only when the SPRT
  stops under 2,000 games may a longer match be discussed, and it is
  registered then, not in advance (maintainer decision 2026-09-27).
- Tune and non-PGO results are diagnostics; final-PGO games decide promotion.
- A correctness exception names the invariant, the tests and the incomplete
  strength evidence.

## Common commands

```powershell
cargo fmt --check
cargo test -p rarog
cargo test -p rarog --release
# Long tier, for release qualification: the two play measurements ignored in the
# suite, by exact name (CI's release leg runs the same command). Two must pass.
cargo test -p rarog --release --test endgames --test wac -- --ignored --exact kbnk_positions_are_driven_to_mate wac_solved_count_stays_in_its_band
cargo test -p xtask
# The texel tuner is its own workspace, so `texel` never unifies into the engine.
cargo test --manifest-path tools/texel-tuner/Cargo.toml
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo build --release
"bench" | ./target/release/rarog.exe
cargo xtask build          # this host's best tier, PGO; --tier, --nopgo, --native, --features
cargo xtask verify-isa
```

```powershell
# MAIN PATH — Colosseum. The gate: [0,3] nElo, the default bracket; -Bracket
# removal | repair | wide for the three registered alternatives (repair is
# [-5,5], docs/rules/gating.md's third repair case). The cap comes from RAR-M10 at the
# EXPECTED value, before any game is played.
./tools/colosseum.ps1 -Mode sprt -EngineA <candidate.exe> -EngineB <baseline.exe> `
  -NameA candidate -NameB baseline -MaxPairs <cap> -Seed <n> `
  -ExpectRevision <sha> -Dir local/tools/results/<experiment>

# A measurement with an interval, which decides nothing, except as the
# registered 2,000-game harm read of docs/rules/gating.md's second repair case
./tools/colosseum.ps1 -Mode match -EngineA <a.exe> -EngineB <b.exe> `
  -Games 2000 -Seed <n> -Dir local/tools/results/<name>

# A tune (PLAN rule 7c): one run to its ceiling, 15 slots, 30 games an
# iteration, read at 2,000 and every 1,000 after; the same command resumes it
python tools/spsa_config_to_colosseum.py <group> --rule7c --ceiling 6000
./tools/colosseum.ps1 -Mode spsa -Engine <tune.exe> -ConfigGroup <group> `
  -Ceiling 6000 -Seed <n> -Dir local/tools/results/<experiment>

# Null pair, only after a scheduler or topology change (RAR-M03), never for a re-pin
./tools/colosseum.ps1 -Mode calibrate -EngineA <same.exe> -EngineB <same.exe> `
  -Seed <n> -Dir local/tools/results/<name>
```

```powershell
# Test/tune binaries, the SPSA coverage audit, and the harness's own checks
./tools/build_test.ps1 -Suffix <s>
# Pooled-PGO NPS: four builds an arm from a clean tree, then the two-step read
./tools/nps_build_pool.ps1 -Arch pext -Builds 4 -OutDir local/analysis/artifacts/<name>/pool -ExpectFingerprint 11171726
python tools/nps_read.py --base <base pool> --cand <cand pool> --out local/analysis/artifacts/<name>/read --label "<experiment>"
python tools/nps_read.py --extend local/analysis/artifacts/<name>/read
# The game-position read: the same pools and steps on the frozen set (D.16.1), by the runner
./tools/bin/colosseum-cli.exe nps <base pool>/pext-1.exe --against <cand pool>/pext-1.exe `
  --a-build <base pool>/pext-2.exe --a-build <base pool>/pext-3.exe --a-build <base pool>/pext-4.exe `
  --b-build <cand pool>/pext-2.exe --b-build <cand pool>/pext-3.exe --b-build <cand pool>/pext-4.exe `
  --positions-file tools/nps_positions_v1.jsonl --nodes 186000 --cycles 2 --state cold --cold-init-depth 1 `
  --option Hash=64 --option Threads=1 --seed <n> --dir local/analysis/artifacts/<name>/games
# The guards; -CliPath and -PinPath qualify a candidate runner
pwsh -NoProfile -File tools/diag/test_colosseum_guards.ps1
```
