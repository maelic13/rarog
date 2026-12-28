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
   a repair takes the gate of its case in `docs/rules/gating.md` (none, a capped
   `[-5,5]`, or `[-10,0]`). Size from RAR-M10 at the
   EXPECTED value before choosing (`tools/spsa_convergence_model.py`).
3. **Implement** — the smallest dependency-complete cluster. Substeps may be
   compiled and diagnosed separately, but are not expected to pass standalone
   and no incomplete cluster becomes the next strength baseline.
4. **Prove correctness** — fmt, the engine suite (`cargo test -p rarog`),
   all-feature clippy and targeted invariants. A behavior-neutral diagnostic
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

Every instrument plays games out: gates, matches, tunes and data generation set
no draw, resign or move cap, and `tools/colosseum.py` refuses a run that resolves
to one. Adjudication ends 52.7% of endgames before they are reached and saves
about 10% wall time (RAR-M15, RAR-M16, RAR-M17, RAR-M18). Data generation left
its cap of 200 moves on 2026-12-22, with the shared tools: the fifty-move rule
ends every game, and rows come only from games the rules ended. Corpora made
before that date name their contract (`datagen-v1` to `datagen-v3`) in their
manifests. Use fixed movetime or nodes only for deterministic diagnostics.

### Harness

**Colosseum CLI is Rarog's one harness** for gates, fixed matches, tunes, null
pairs, gauntlets, data generation and every speed read (maintainer decisions
2026-09-21, 2026-12-16 and 2026-12-22). It is pinned by SHA-256 for each platform in
`tools/colosseum/colosseum.pin.json` and staged by `python tools/setup_tools.py`; a
build that is not the pinned one is refused, not substituted.

**The tools around it are Rarog's own** (maintainer decision 2026-12-27, replacing
the set shared with Basilisk since 2026-12-22, while that engine is frozen;
`analysis/colosseum_cli_070_adoption_2026-12-22.md`), in Python, on Windows, Linux
and macOS. One is changed when there is a stated reason for it. What they need to
know of this project is in `tools/project.json`, and `tools/build_test.py` makes
the builds they play. macOS cannot pin a process to a
core, so what is played there is for trying a tool and not for a gate (RAR-M48).

- `tools/spsa_configs/README.md` says what a tune's surface files hold, and
  `tools/nps_positions.py` made the positions of the speed read.
- `tools/colosseum.py` plays: `sprt`, `match`, `calibrate`, `gauntlet`, `spsa`. The
  shared conditions and the SPRT brackets are constants in it, and an
  experiment's own are arguments. Before a game it checks the host, the runner,
  each build's sidecar against the registered bench fingerprint, the options, and
  every condition as the runner resolves it. It writes a manifest of the inputs
  with their hashes, and then the runner's own report.
- `tools/spsa_read.py` gives rule 7c's verdict on a tune.
- `tools/nps.py` reads speed, on pools from `tools/nps_pool.py`.
- `tools/datagen.py` plays the corpora.

**Conditions.** `3+0.03`, Hash 64, one thread, the UHO book in random order, no
adjudication, a 20 ms margin, engine processes kept from game to game (maintainer
decision 2026-10-14). The runner places one game a physical core and leaves free the
core that holds CPU 0, where Windows services most interrupts: 15 games at once on
this host, for gates as for tunes (14 for gates until 2026-12-22; nothing on record
asked for the second free core). At more than one thread every thread has a
physical core of its own, one logical CPU of each: Windows packs an engine's
threads on SMT siblings where it can, a thread beside its sibling keeps about 0.63
of its work, and Rarog's four threads read 2.65 times one that way against 4.03
(RAR-P54, RAR-M82). Unpinned games carry a hidden offset of about ±10 nElo a run
(RAR-M48).

**The runner's report is trusted** (maintainer decision 2026-10-21): a ledger row
quotes it, and nobody recounts it. Since 2026-12-22 the tools do not either; the
PGN recount after every run is gone. `colosseum-cli stats <run>` gives the result,
the terminations, faults by engine, each side's depth, nodes and speed, and for two
sides the ratio of their speeds and both over each fifth of the games, where a
drift or a disturbance shows. The ratio is a multi-thread run's validity check:
one thread against four reads near 4.0. A run played before 0.7.0 gives it with
`--json`. No hand parser of `games.pgn` is written for any of these: a one-off
regex once skipped 16% of the moves and corrupted four ledger rows.

- *The sides' speed is checked before a close result is trusted* (maintainer decision
  2026-12-22): one that a few Elo would turn, whichever side it favours. A match plays
  one file a side, and identical files differ in speed, usually by up to 0.5% and once
  by 3.5% (*Speed reads*); 1% is about 2 Elo. The report's ratio of the two speeds is
  held against the one expected: that of the arms' speed read, or 1 for a change that
  should cost no time. More than 1% apart without a reason goes to the maintainer with
  the result, before it is recorded as accepted or rejected.
- *Harness overhead* (`h=`) is the charged time less the time in the engine's last
  `info` line (RAR-R30), so it holds any search the engine reported nothing for.
  What held the process itself is the journal's `held_ns`, the charged time less
  its CPU time (D.7.9); with several threads it says nothing.
- *A move's figures belong to the side that played it, in one-binary runs too.*
  Between 2026-12-05 and 2026-12-22 this section said that such a run gives them to
  the wrong side in half its slots (RAR-S146's wire smokes). Checked on 5,500
  games of four one-binary and two-binary runs, RAR-S146's own among them, the
  longest move time in each colour's comments is the journal's for that colour
  in every game. What the smokes saw is unexplained.
- *Not in the report:* conversion after a lasting advantage
  (`tools/diag/conversion_audit.py`).

There is no second runner. A surprising result (a sign nobody predicted, a
magnitude well outside the registered band, or a gate that resolves far faster or
slower than RAR-M10 predicts for its bounds) goes to the maintainer, and what to do
about it is decided together; nothing is re-run by rule, and a result never gets a
second chance at acceptance (maintainer decision 2026-12-17). A registered
experiment names its runner and never changes it mid-way.

**A new release of the runner** is an edit to the pin. Its qualification is the
CLI project's; here it owes `setup_tools.py`, the tools' tests
(`tools/diag/test_harness.py` with builds staged, so that its dry runs of every
mode run) and, where the release changes how games are played, scored or placed, a
short run of each changed mode (maintainer decision 2026-12-21). No null pair is
owed (2026-10-22); a change of this host's scheduler or CPU topology does owe one
(RAR-M03).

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
2026-11-19). Under a node budget every search stops inside an iteration,
and what an engine then plays and reports is its own rule. Until the
search was ported in Phase E, Rarog's root driver played the last
completed iteration's move and its last report covered 75% to 85% of the
budget, which tilted a fixed-node match toward an engine that plays from
the interrupted iteration. The present driver plays and reports from the
interrupted iteration itself, so its last score can be a window's bound:
621 of 1,000 searches at 8,000 nodes ended on one
(RAR-M107). Name both
engines' stop rules in a fixed-node registration, and for a question
about the kernel prefer two Rarog arms, which share the driver. PLAN
D.7.8.5 read the old rule.

### Toolchain and harness notes

`tools/build_test.py` writes a sidecar beside every test engine: its hash, source
tree, compiler, kind of build and bench fingerprint. The measuring tools read it
and refuse an engine it does not describe. Do not write or edit one by hand to get
past a mismatch; build again. A run is void when one of our engines crashes, plays
an illegal move or breaks the protocol, or loses more than 0.5% of its games on
time, and when a foreign engine faults in more than 1% of its games (since
2026-12-22 for every mode; `--max-time-loss-percent 0` is for a clock experiment).
Measure only on an idle host: the tools refuse one where another engine, runner or
build is running or that is above 15% CPU, and `--allow-busy` puts the waiver in
the manifest.

xtask takes `llvm-profdata` and the other LLVM tools from the toolchain's own
`llvm-tools` before PATH: the raw profile format follows rustc's LLVM, and an
MSYS2 LLVM on PATH refused rustc 1.99's profiles (RAR-P36).

**Toolchain updates.** Rarog follows the latest stable Rust whenever
possible; a bump is qualified and recorded, and a measured slowdown does not
revert it (maintainer decision 2026-10-21). A feature release is measured when its
code differs, and every minor release it crosses is surveyed for features worth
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
   at zero warnings; `cargo test`; `cargo test --features texel --lib` and
   `--features tune --lib`; `cargo test -p xtask`; `cargo build --release` then `bench 13` at the
   fingerprint; `tools/build_test.py` for the xtask PGO path. A lint or
   test the new compiler fails is fixed in its own exact commit before the
   pin; a fix that would change behaviour stops the bump. The pin commit
   changes `rust-toolchain.toml`'s channel and, at a minor release,
   `rust-version` in `Cargo.toml` and `tools/donor-eval/bridge/Cargo.toml`.
5. **At a feature release (`1.x.0`), compare the code before any timed read**; a
   patch release needs neither (one rule with Basilisk since 2026-12-22, whose
   feature release is a new LLVM major). Two pext PGO builds and two plain builds a
   compiler, from clean trees: the base before the pin, the candidate at it
   (`python tools/nps_pool.py build <dir> --bench <n> --builds 2 --revision <sha>`,
   and again with `-- --no-pgo`). Then `python tools/diag/code_compare.py <base pool>
   <candidate pool>` for each mode, which first refuses a pool that is not
   one image. Bytes are no test: a compiler that changes no code generation
   still moves data, and every displacement into it changes the code's bytes
   (RAR-P74).
   - **The same instructions in both modes:** no timed read. The record says
     so and how much moved; what placement alone does is not measured, and
     that is accepted.
   - **Different instructions:** the ordinary no-regression read (*Speed reads*,
     below), recorded; the plain read only when the maintainer asks to localise a change.
6. **Record** the result and calibration in the ledger row; PLAN's
   *Fingerprint* and *Development head* rows name the compiler; one
   `[Unreleased]` changelog line, "Building from source needs Rust
   <version>", replaces an earlier one in that section.

What bumps have cost: 1.98.1 to 1.99.1 (LLVM 22 to 23) 1.6% at the same
fingerprint (RAR-P37), all of it code generation (plain builds −3.6%,
RAR-P38); 1.99.1 to 1.100.0, an LLVM patch step, 0.24% with a profile and
about the same without (RAR-P58); 1.100.0 to 1.100.1, a point release on the
same LLVM, the same instructions at shifted addresses, not read (RAR-P74);
1.100.1 to 1.101.0, an LLVM patch step, different instructions and no judged
figure, the last void read at −0.27% (RAR-P86). A
bump across an LLVM major is a speed change to expect, not a formality.

If a PGO build dies with "target must match host", the rustup default host has
drifted to windows-gnu, so the pinned toolchain resolves to its gnu variant
and PGO training refuses. `rust-toolchain.toml` pins the channel, not the host
triple, so it cannot catch this — check `rustup show active-toolchain` first.

**Speed reads (`tools/nps.py`; one method for Rarog and Basilisk since
2026-12-22).** Two pools of builds, by the runner, on positions from play. Before
that date `bench 13 3` decided, read by a script of our own; the bench is now the
fingerprint and times nothing. The two reads had agreed (D.16.2,
`analysis/d162_bench_vs_play_2026-11-23.md`), and figures of the two kinds are not
compared with each other.

- **Pools.** `python tools/nps_pool.py build <dir> --bench <n> [--revision <sha>]`:
  four PGO builds of one clean revision. The profile training has been
  deterministic since 2026-11-23 at the latest (RAR-P74), so the four are one image:
  on Windows 20 to 24 bytes of 2 million differ, all of them stamps of the linker,
  its time and the debug record's ID. Four files are still needed. Each keeps a small
  speed of its own from read to read, about 0.13%, most likely from the physical
  memory Windows loaded it into, and now and then one runs far
  slower (3.5% in RAR-P83's closing read), which only its siblings show. One file a
  side read for the same time is noisier, 0.26% against 0.21%, and hides that case
  (`analysis/colosseum_cli_070_adoption_2026-12-22.md`). `pool.json` counts the images. Linux
  programs carry no such stamps, so the four files are the same bytes there, which
  the runner refuses: a read on Linux waits for the runner's replicates of one
  binary, asked for with the move to Linux. Plain builds (`-- --no-pgo`) split a compiler's code
  generation from its use of the profile.
- **The ordinary read** decides every speed change: `tools/nps_positions_v1.jsonl`,
  200 positions drawn from a gate's games in proportion to thinking time (D.16.1),
  186,000 nodes each, a fresh process a search, one engine at a time. Two cycles
  take about seven minutes, the four more of `extend` about twelve.
- **Its verdict.** Two cycles: accepted at +0.9% or more, `NO_CHANGE` at +0.1% or
  less, otherwise extend. Six: accepted at +0.5% or more with the lower bound above
  zero. `--no-regression`: passes at −0.1% or more, fails at −0.9% or less,
  otherwise extend; at six it fails at −0.5% or less with the upper bound below
  zero. The interval is Welch's on the builds' medians. On a change that moves
  code, an accept under +1% is recorded as possibly code layout (Basilisk's BAS-P20
  read −0.58% on identical hot code; maintainer decision 2026-11-02).
- **What is not judged.** With two cycles, an arm whose cycles differ by more than
  1%; with six, an arm with three or more cycles over 1% off its median; a build
  over 1% off the median of its arm's builds; a search that differs within an arm.
  The read is repeated once, into a new directory with `--repeat-of`. The same
  build slow again is rebuilt; another one slow leaves the change undecided and
  goes to the maintainer. RAR-P83's closing read had such a build, 3.4% slow with
  its siblings' instructions, cause unknown.
- **The loaded read** (`tools/nps.py loaded`) is for a change to memory traffic: a
  prefetch, an entry's size, a probe saved. Fourteen engines search at once, each
  on a core of its own and timed by its CPU time, six cycles on
  `tools/game_cohort_v1.epd`. Such a change stays when the ordinary read accepts
  it, or when the loaded read is +1.0% or more with its lower bound above zero and
  the ordinary read shows no resolved loss: above −0.5% with its upper bound at zero
  or more. Basilisk found that one prefetch can read −0.62% on a bench and +0.71% on
  game positions.
- **The host.** The tool starts every engine once, because Windows scans a new
  program, and then waits for a minute under 10% load with no engine, runner or
  build process. Windows starts maintenance of its own about four minutes after the
  last input, so a read left alone can lose a cycle to it, which the rule absorbs;
  so can the desktop session that started it. The level wanders by about 3% in half
  an hour (RAR-P37), which is why the arms alternate.
- **Thread scaling** is `colosseum-cli nps --scale-threads`.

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
   switch. If `tools/colosseum.py` refuses it with "has no option", rebuild the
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

The registered RAR-E06 offline run, the template of Phase C's refits, was one
command, `tools/texel/fit_complete.ps1`. It is a recipe and no longer runs: the
evaluation it fitted left the tree, and a fit of the present one is
`tools/texel/fit_port.py`'s. It first publishes or hash-verifies the qualified 2,300,000 / 127,778 /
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
   failure). The block is one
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
   moved. An equal-node companion read (`tools/colosseum.py match --nodes
   150000`) may be registered to tell time from per-node loss; it accepts
   nothing.
6. **Longer control.** An accepted unit gets a `10+0.1` direction read
   (1,000 games, `--tc 10+0.1`); a negative read reopens it. A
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
8. `tools/colosseum.py spsa` checks the surface against the tune binary's own
   options and makes the runner's tune file from it for each run, so no generated
   file is kept (since 2026-12-22; the files of earlier tunes stay as records).
   `python tools/spsa_surface.py <name> --ceiling <N>` prints that file and the
   coordinates without two steps of room. Register surface, fixed values,
   iterations, games per iteration, slots, the budget in games, gain and
   estimator before launch. The shape is **15 slots and 30 games per
   iteration**, so the ceiling's budget is `iterations x 30` games (RAR-M62). A
   seed that is not the engine's default is stated in the surface
   (`engine_default`). The conversion grades each perturbation by its room,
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
   `python tools/spsa_theta_audit.py <run dir> <surface> --at <K>` lists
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

### From games to a network

Each step reads what the one before it left, and each file's manifest names its
inputs by hash. The step is good when the command exits 0. RAR-M108 is an example of
a long generation, played in chunks.

```powershell
# 1. An opening book, <book>.epd and its manifest: random plies, or one position a game
python tools/openings.py random --plies 8 12 --count <n> --seed <n> `
  --engine <engine> --nodes 2000 --band 100 --out <book>.epd
python tools/openings.py sample <games.pgn> <more.pgn> --plies 10 30 --count <n> --seed <n> `
  --engine <engine> --nodes 2000 --band 100 --out <book>.epd
# 2. Self-play, each label a finished iteration's: <run>/games.pgn and games.manifest.json
python tools/datagen.py <engine> --bench <n> --book <book>.epd --seed <n> --start 1 `
  --games <n> --nodes <cap> --soft-nodes <soft> --dir <run>
# 3. The pack (<name>.vf, .splits, .manifest.json), then every game replayed against it
python tools/pack_games.py pack <run>/games.pgn --out <packs>/<name>.vf
python tools/pack_games.py verify <packs>/<name>.vf --all
# 4. The trainer, tools/trainer/target/release/rarog-trainer; `cuda` is for training
cargo build --release --features cuda --manifest-path tools/trainer/Cargo.toml
# ONCE for a corpus, from the packs' folder: corpus.manifest.json, validation.rows,
# test.rows; it prints K and each output's own scale, fitted on the training rows
rarog-trainer stream corpus --pack <packs> --out-dir <corpus>
# For each recipe: the shuffled rows and <recipe>.manifest.json, which counts every drop
rarog-trainer stream train --corpus <corpus> --out <recipe>.rows --seed <n>
# The same files worked out again from the packs in Python; exit 0 when all agree
python tools/trainer/check_stream.py <corpus> <recipe>.rows
# 5. A run: <run>/net-<checkpoint>/ with the engine's file in each, and run.manifest.json
rarog-trainer train --rows <recipe>.rows --out-dir <run> --width 1024 `
  --result-weight <w> --rows-seen <n> --checkpoint-rows <n> --seed <n>
# 6. Every checkpoint on the validation rows, in one table; the choice goes into the
# run's manifest
rarog-trainer holdout --corpus <corpus> --run <run>
# 7. The file's header, name and bounds; a build that carries it; the build's own check
python tools/netref.py check <network>.net
$env:RAROG_EVALFILE = "<absolute path>/<network>.net"
python tools/build_test.py <suffix>            # or: cargo xtask build
Remove-Item Env:RAROG_EVALFILE                 # or the next build carries it too
"check_network" | <engine>                     # `Network check passed`, exit 0
```

- **Stopping a generation.** The same command resumes a run. End the
  `colosseum-cli` process alone, never the process tree: the engines would die first,
  and the runner scores their games as crashes. A run of chunks whose
  script looks for a STOP file, as RAR-M108's does, ends after the chunk under way.
- **Labels.** A search that reaches the cap has no exact label. The pack marks its ply
  and `stream` drops it.
- **The packs' folder.** Where it holds `<name>.verified.json` markers, as RAR-M108's
  script leaves them, only the marked packs are taken and the others are named. `--pack`
  also takes a single pack and may be repeated.
- **`K`** is the corpus's, by least squared error, and is written into the network's
  file. `train` takes it by itself, and `--scale` gives another. The greatest-likelihood
  scale printed beside it is not used. `fit-scale --rows <recipe>.rows` prints the same
  scales for one training file and is optional.
- **Checkpoints.** `--checkpoint-rows` is the distance between two in rows seen; without
  it a run leaves one a pass. `holdout --run` never opens the test rows. It chooses the
  lowest loss against results, in the unit the run was trained in. `holdout --validation
  --checkpoint <run>/net-<checkpoint>` prints one checkpoint in full, by output and by
  the size of the target.
- **A recipe** is the drops of `stream train` (`--first-ply`, `--max-cp`, `--max-clock`,
  `--drop-repeats`, `--games`), its `--own-output-scales`, and the parameters of `train`.
  `--result-weight` weighs the game's result; lambda, the score's weight, is one less
  that. Two runs of one seed
  share their start and their order of rows, not their weights: the GPU's sums differ
  in the last bits, so a comparison of recipes takes two seeds each.
- **`--own-output-scales`** puts each output's targets at that output's own scale. At
  export the scales fold into the output weights and biases, so the engine reads an
  ordinary file; if a folded weight would pass 127, the file's `K` is raised just enough.
  Losses do not decide between a recipe with it and one without: each reads better in the
  unit it was trained in.
- **The test rows are opened once:** `holdout --test --checkpoint ...` leaves a marker
  that refuses a second time. Name every checkpoint that matters in that one command.
- **Older files.** Corpora, training files and runs made before `e7ea03b3` (2026-12-28)
  cannot be read by this version of the trainer.
- `tools/trainer/README.md` describes each subcommand and the pinned library.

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
   `check_citations.py`, `tools/diag/check_dispositions.py`,
   `phase_sweep.py --links` and the tools' tests
   (`python -m unittest discover -s tools/diag -p "test_*.py"`).
5. Commit the sweep alone and name its parent commit in HISTORY's entry:
   every swept file is readable there (`git show <parent>:<path>`),
   whatever happens to `local/`.

**What `local/` holds, and how each kind is had without it:**

| Kind | Under `local/` | Without `local/` |
|---|---|---|
| Swept records, analyses, recipes and study scripts; closed phases' PLAN text | the path each had in the tree; PLAN text in `local/docs/archive/` | Git's history: every file of a sweep is in the sweep's parent commit, which HISTORY names (`git show <parent>:<path>`); the parent is a branch's commit and stays reachable under its pull request (`docs/rules/evidence.md`, *Cited commits*). PLAN's text is `docs/PLAN.md` at the commit HISTORY names for the phase |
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
the binary, `LICENSE`, `README.md` and `CHANGELOG.md`. `cargo xtask package --binary <file> --out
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
Visual C++ runtime and the UCRT, or glibc or musl as the target names it), and
xtask refuses a binary that still imports one or has a dynamic loader (RAR-P57); macOS
cannot, so its binaries need only `libSystem` and macOS 11.0 or newer (the
release checks that 11.0 is the minimum). The Linux x64 download links glibc,
which is 1.9% faster there than musl (RAR-P84). The Linux arm64 download links
musl, so that Android can run it: Android ends an app's process at a system call
outside its list, and glibc's start-up makes two (`set_robust_list`, `rseq`).
A musl build needs `--target <arch>-unknown-linux-musl`, for which Rust brings
musl itself; without `--target` a Linux host builds on glibc.
A binary on glibc carries
glibc's variants of its string and math functions for newer instruction sets
(SVE `memcpy` on arm64, AVX `memmove`), which glibc picks at run time; the
ISA check leaves out only those variants, named by their instruction set, and
the aarch64 unwinder (GCC's, or LLVM's beside musl), which reads the SVE vector
length only for an SVE frame, and holds the rest of the runtime to the contract. On Windows the
finished program has no symbols, so `verify-isa` refuses to judge a single-tier `base` or `sse42`
build there: `pow`, `memcpy` and a few more of the C runtime's functions have AVX variants behind
a CPU check. `build --universal` checks each tier's own code before the runtime is linked in,
those two included. So the Linux x64 release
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
cargo test -p rarog        # optimised, with the debug checks on: the one suite
# Long tier: the two tests of play ignored in the suite, by exact name, as CI
# runs them on every pull request. Two must pass.
cargo test -p rarog --test endgames --test wac -- --ignored --exact kbnk_positions_are_driven_to_mate wac_solved_count_stays_in_its_band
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
# The tools run on the project's environment (tools/README.md, Python).
# A gate: [0,3] nElo by default; --bracket removal | notworse | repair | wide. The cap
# comes from RAR-M10 at the expected value, before any game is played.
python tools/colosseum.py sprt <candidate> <baseline> --name-a candidate --name-b baseline `
  --bench-a <n> --bench-b <n> --max-pairs <cap> --seed <n> --dir local/tools/results/<experiment>

# A measurement with an interval, which decides nothing. --tc, --nodes or --movetime; --threads-b,
# --tc-b, --nodes-b for odds; --foreign-b <sha256> for an engine that is not ours
python tools/colosseum.py match <a> <b> --bench-a <n> --bench-b <n> --games 2000 `
  --seed <n> --dir local/tools/results/<name>

# A tune (PLAN rule 7c): one run to its ceiling; the same command resumes it
python tools/colosseum.py spsa <tune build> --bench-a <n> --surface <name> --ceiling 6000 `
  --seed <n> --dir local/tools/results/<experiment>

# A field from a file (its form: python tools/colosseum.py --help), and the null pair
python tools/colosseum.py gauntlet <field.toml> --cycles 200 --dir local/tools/results/<name>
python tools/colosseum.py calibrate <engine> --bench-a <n> --dir local/tools/results/<name>
```

```powershell
# Test engines, and two pools for a speed read
python tools/build_test.py <suffix>            # --tune for a tune build, --features for an arm
python tools/nps_pool.py build local/analysis/artifacts/<name>/base --bench <n> --revision <sha>
python tools/nps_pool.py build local/analysis/artifacts/<name>/cand --bench <n>
python tools/nps.py read --base <base pool> --cand <cand pool> --out local/analysis/artifacts/<name>/read
python tools/nps.py extend local/analysis/artifacts/<name>/read     # when it says EXTEND
# A corpus, a segment of the book's order at a time
python tools/datagen.py <engine> --bench <n> --book <book.epd> --seed <n> --games 20000 --dir <run>
# The tools' own tests, with dry runs of every mode when builds are staged
python tools/diag/test_harness.py
python tools/diag/test_nps.py
```
