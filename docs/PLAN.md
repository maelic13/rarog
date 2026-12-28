# Rarog development plan

This is the forward roadmap. It says what will be done, in what order, why,
and what decides each step. It does not record history: completed work lives
in [HISTORY.md](HISTORY.md), measured evidence in
[EXPERIMENTS.md](EXPERIMENTS.md), procedures in [PROCESS.md](PROCESS.md), and
the day-to-day status board with checkboxes in [GUIDE.md](../GUIDE.md). The
pre-rewrite roadmap is archived verbatim at
`local/docs/archive/PLAN-phase4-2026-09-09.md`;
every historical `4.x` reference in the ledger and analyses points there.

Rewritten 2026-09-09 as a battle plan with one objective and a measured
starting point. Phases are lettered (A–E, E2, F–H) so that no new identifier collides
with any retired number cited in the ledger, the analyses or source comments.

## 1. Objective and gates

**Objective.** Make Rarog the strongest engine we can build, in two stages:

1. **Classical stage: its strength goal met 2026-12-24 with 2.9.0.** With
   the hand-crafted evaluation, beat Critter 1.6a, Houdini 3, Rybka 4.1 and
   Fritz 16 in the maintainer's own pool (met by the C head, RAR-M73 and
   RAR-M74), then stand above Stockfish 16 with `Use NNUE=false` and first
   among hand-crafted engines, measured and not assumed (maintainer
   decisions 2026-11-18, 2026-12-03 and 2026-12-04; met, RAR-M99 and
   RAR-M103). No rating list rates a Stockfish with its network off, so the
   meter is Rarog's own (section 3). Phase E2 then tried to improve the
   engine from 2.9.0 and closed on 2026-12-27 with nothing added, so the
   stage ends at 2.9.0.
2. **NNUE stage.** Train networks on Rarog's own data only, then reach the
   **CCRL top 100**, and later the top 50.

**Originality (maintainer direction 2026-12-22).** 2.9.0 is an engine whose
search and hand-crafted evaluation are a Rust reimplementation of
Stockfish's, and it says so. Phase E2 set out to make them Rarog's own
before the network and closed without a change that gained (2026-12-27):
the engine that goes into Phase F is 2.9.0's.

**The NNUE target gate (F.10).** A CCRL 40/15 or Blitz list rating inside the
top 100, established by CCRL's own testing after a public release.

### What each closed programme recovered

| Programme | Planned, Elo | Measured |
|---|---:|---|
| B, search | 120–200 | 272 ± 14 (RAR-O04) |
| C, evaluation | 100–160 | 82.5 ± 25.2 at equal nodes (RAR-O07) |
| D, clock, threads and the compact kernel | 15–40, and 0–70 for the kernel | +78.3 over 2.7.0, the whole (RAR-M90) |
| E, the classical line | 82–182 | about 136: from 107.1 below Stockfish 16 HCE to 28.6 above at `3+0.03` (RAR-M95, RAR-M99) |
| E2, improvements from 2.9.0 | none assumed | none: no change gained at a gate, and the engine plays as 2.9.0 (RAR-E92 to RAR-E107) |

## 2. Operating rules

`AGENTS.md` and the rule modules it indexes (`docs/rules/`) are authoritative
for measurement, verification, documents and gating. The rules below decide
order and acceptance in this roadmap.

1. **Donor architecture, own implementation.** Which engine donates what,
   what may cross and how the code is written: `docs/PROCESS.md`, *The
   independence boundary*. Similarity to a donor is never an acceptance
   criterion; games are.
2. **Constants are seeds.** Only a GPL-compatible donor's constants are
   ported; an AGPL engine's never are (PROCESS, 2026-11-23). A ported constant
   sits on the donor's score scale and node population. It is converted through the measured scale ratio (B.0),
   seeded, fitted by SPSA over the cluster's live coordinates, and only then
   gated. Search and evaluation coordinates never share a tune.
3. **Clusters, not features.** The unit of implementation and of strength
   acceptance is one dependency-complete, co-adapted cluster: every mechanism
   that consumes or produces a shared signal moves together. A feature
   implemented so it can be reported exists for nothing. Internal sub-steps
   are compiled and diagnosed separately but are not expected to win standalone
   and do not get their own gates.
4. **Compatibility over completeness.** Before adding a mechanism, audit the
   ones it will feed or be fed by. Re-implement an existing feature when the
   donor's form of it composes better with its neighbours; keep ours when the
   evidence says ours is better. Ordering-to-pruning feedback, evaluation-to-
   margin coupling, TT masking and history gravity are the interactions that
   have bitten this project; name them in every cluster handoff.
5. **Each cluster: audit, register, implement, prove, explain, fit, gate,
   record.** Registration in `docs/EXPERIMENTS.md` before any games: hypothesis,
   baseline SHA, bracket, cap, stop rule and the frozen prediction. Bounds
   default to `[0,3]` nElo; a large prior uses `[0,10]` or `[3,10]` and says
   why; a removal uses a loss-permitting bracket, and a repair the gate of
   its case in `docs/rules/gating.md`. Never change a gate after seeing games.
6. **Two rejected clusters in one programme stop it** and force a new evidence
   audit before a third is built.
7. **Every strength A/B runs with adjudication off**, at `3+0.03`, 1T, Hash 64,
   paired UHO on Colosseum CLI under `--placement auto` with a core of
   headroom, concurrency 15 (14 until 2026-12-22), unless the registration states otherwise and
   why. Multi-thread gates take one logical CPU per core (0.6.0's auto rule,
   which the wrapper requires).
7b. **A cluster may be fitted before its gate, with an argument.** B.2 read
   +65.09 ± 23.26 Elo unfitted and +138.60 ± 30.66 fitted (RAR-S73), so donor
   constants can understate a mechanism by more than its whole margin and a
   good cluster can fail its gate for want of a fit. That is a reason to fit
   *some* clusters first, never a routine step: SPSA costs tens of hours
   (RAR-S75 took 62 active hours for 160,000 games), so a pre-gate tune is
   registered case by case with the argument for why this cluster needs it,
   what horizon, and what the gate would otherwise measure. Maintainer
   decision 2026-09-20. The whole-surface refit stays at B.6.

7c. **A tune is one run, read at checkpoints, and stopped when its
   gradients are gone.** Adopted 2026-11-13 (maintainer decision) from
   Basilisk's B.5.6 and B.5.8, replacing the blocks this rule held from
   2026-09-25 (RAR-S75, RAR-S78, RAR-S82–S83) and its 2026-10-20 shape
   (RAR-S104); the record is `analysis/spsa_method_adoption_2026-11-13.md`.
   - *Shape.* 30 games an iteration on 15 slots, with a registered ceiling:
     6,000 iterations (180,000 games) unless the registration argues
     another. The perturbation is two steps (the config's `step`, the b43
     step) where the seed has two steps of room inside its range,
     otherwise the largest from one to two steps the room allows; a
     coordinate with under one step of room keeps one step and is named at
     registration. `r_end` is 0.00155. `tools/spsa_surface.py` makes the
     tune file from the registered surface. The tune runs at the
     runner's default overlap, 1 at this shape (Colosseum CLI 0.6.0; E.18.2's
     card): iteration k's arms stand on the centres after k − 1 updates, z is
     unchanged because the signs are drawn apart from the centres, theta is
     still a checkpoint's centres and a stop at K still ends at K.
     Another overlap or shape is the registration's to state (`--overlap`,
     `--other-shape`).
   - *Checkpoints.* Iteration 2,000, then every 1,000.
     `tools/colosseum.py spsa --ceiling N` plays to each with the
     runner's `--stop-after-iteration`; the runner's `spsa read` reads the
     last 1,000 iterations there and `tools/spsa_read.py` gives this rule's
     verdict on its figures.
   - *The test.* For each coordinate, `z = Σ δ·D / √(Σ D²)`: δ is its
     perturbation's sign at an iteration, regenerated from the run's seed,
     and D the plus side's wins less its losses. With no gradient z has
     mean 0 and variance 1 exactly, because the tuner drew the signs. The
     window is **live** if any |z| passes the familywise 5% line for the
     surface's coordinate count, or if `Σ z² − n` is at least `2·√(2n)`;
     otherwise it is **quiet**.
   - *The rule.* Quiet: the tune stops, and theta is that checkpoint's
     rounded centres. Live: the next 1,000 iterations run. The maintainer
     may stop at any checkpoint (a file named `STOP` in the run directory),
     and theta is then that checkpoint's centres. A run stopped between
     checkpoints is not theta; it resumes. A run with engine, time or
     infrastructure faults stops for the maintainer, who may accept them
     once analysed.
   - *Rails.* A centre within one perturbation of a bound, its z pointing
     outward past the familywise line, stops the tune for a new
     registration of the range. A weaker outward push (z of 2 or more) is
     reported and stops nothing.
   - *The record.* Each read appends every coordinate's z, the tune's own
     read of its gain, the stop's floor in Elo and a frozen forecast for
     the next 2,000 iterations. The forecast decides nothing until three
     scored forecasts have each fallen within twice the combined SD of the
     forecast and of the gain read it is scored against.

   Quiet means no gradient above the stated floor, not convergence. A tune
   is judged by its gate, not by its read, and a stop is never read from
   net travel or a count of movers. The 2,000-iteration minimum is there
   because a gradient can appear late (Basilisk's B.4.6 read quiet over its
   first 1,000 iterations and live over its second). In the blocks' shape a
   quiet read at 82 coordinates could not exclude about 11 Elo, which is
   what RAR-S78's restart found; the doubled perturbation exists to lower
   that floor.

8. **State the measurement layer.** Theory truth, move quality, conversion,
   fixed-node tree shape, NPS and game strength are different units with no
   exchange rate. Counters, node counts, EBF, tactical suites and fit loss
   explain or screen; only a registered final-PGO SPRT or the target gate
   accepts. **Cluster screens** (from B.2.2's review, 2026-09-15; every
   cluster from B.3 on registers its numbers against this ladder before
   implementation):
   - **The paired run governs.** The unfitted 2,000-game paired run against
     the last accepted head is the only screen that clears a cluster for its
     fit. Zero-game floors are diagnostics. A floor failure triggers the
     ablation sweep and a written cause in the cluster's analysis. It never
     holds a candidate the paired run cleared, and a floor passed never
     accepts one it failed.
   - **Ablation:** one sweep of the eight `AblationMask` bits in mechanism
     order (0 razoring, 1 reverse futility, 2 null move, 3 ProbCut, 4 IIR and
     hindsight, 5 move-loop pruning, 6 singular, 7 late-move reductions).
     Each bit is run alone on the fixed-node screens; there is no other order
     and no second sweep.
   - **Speed:** time-to-depth on `bench 13` replaces the pooled-NPS floor,
     because a tree-shape change makes nodes incomparable. Each arm's time is
     its bench nodes divided by its level in a `tools/nps.py` read of the two
     pools. The candidate-to-baseline ratio is read
     against the floor the cluster registers, and pooled NPS is reported beside
     it as a diagnostic.
   - **Fixed-node quality:** WAC at 100k and 400k nodes, plus a positional
     screen at 100k nodes. That screen is the Strategic Test Suite once the
     maintainer places it as a tracked fixture `sts_v1.epd` under `tools/diag/`.
     Until then it is the phase-4 suite scored by agreement with the frozen
     oracle's best move at the same budget. Scoring convention for STS,
     the suite's own: each position's `c0` map gives the engine's move its
     listed points (0 if unlisted) against a maximum of 10, a position
     without a map scores 10 for a `bm` match and 0 otherwise, reported
     per theme as points, percentage and top-1 rate (as `sts_runner2.py`
     in RBp4wn (tissatussa, Go, CC0, `github.com/tissatussa/RBp4wn`, read 2026-09-17) does; the
     scoring is added to `local/tools/diag/fixed_budget_probe.py`, brought
     back for it, not a second runner).
   - **Canaries:** a regression diagnostic, with the standing of every
     zero-game floor above. The floor is that no oracle-anchored canary the
     baseline passes is lost, where passing means stable at no more than
     the anchor plus two plies and solved at 100k nodes. New passes are
     recorded beside the losses. A later settle with the position still
     solved at 100k is a stability shift: it gets a written cause from the
     per-depth moves and never holds a candidate from its gate. A lost
     tactic, a canary the baseline solves at 100k and the candidate does
     not, stops a candidate before any game only together with WAC at 100k
     under its floor (RAR-M85; maintainer decision 2026-11-11, delegated
     to the agent's review on condition of a stated and valid reason).
   - **Curvature sweep before any SPSA:** a checklist item with its own
     evidence path, `analysis/<leaf>_sweep_<date>.md` with raw results under
     `local/tools/results/`. Five registered coordinates each run at 0.5x, 0.75x,
     1x, 1.5x and 2x, with `bench 13` and WAC at 100k per point. The
     classification is frozen before the first point, as in
     `analysis/b223_sweep_2026-09-15.md`. Flat or monotone on all five skips
     the cluster's SPSA. Flat means inside the sweep's noise floor, read
     before the next sweep from the same readings at the seed and one
     unit either side of it on each registered coordinate, where no real
     curvature can show: any change moves the tree, so without a floor
     no line reads flat (Basilisk's three sweeps: 0 of 15; maintainer
     decision 2026-11-02).
9. **Freeze the prediction before exposure, append the calibration after.**
   A miss is recorded as sign, magnitude, mechanism, interaction, confidence
   or instrument. `NO_CHANGE`, refuted and too-sparse are successful outcomes.
10. **Deficit meters are re-measured at every programme checkpoint**: the
    equal-time gap against the frozen Stockfish-search oracle (B) and, from
    RAR-O08 on, against Reckless's search on Rarog's evaluation, the
    stronger reference (the head +59.8 ± 8.1 over the first and −22.5 ± 7.9
    against the second, 2026-11-13), the
    same-search gap against Stockfish's classical HCE (C), the conversion
    instrument (A.5), pooled-PGO NPS, and the pool score against the four
    target engines.
    *Since 2026-12-03* the meter is the head-to-head against Stockfish
    16's hand-crafted evaluation (section 3); each other one is read again
    where a named decision uses it (`docs/rules/measurement.md`).
11. **Engine, tooling and documentation changes are separate commits.** PLAN
    and GUIDE change together. Completed IDs never change; open IDs may be
    renumbered with a map.
12. **Expensive jobs are the maintainer's**: SPRTs, SPSA, datagen, tournaments,
    PGO campaigns, long profiles. Budget: about three SPRT-sized runs per day.
    The agent prepares, verifies and hands over one runnable command.

### Workflow states and capability classes

`RESEARCH -> READY_FOR_IMPLEMENTATION -> IMPLEMENTED -> LOCAL_QUALIFIED -> GAME_GATE -> CLOSED`

`READY_FOR_IMPLEMENTATION` is the boundary at which the mechanism, semantics,
evidence, interactions, invariants, falsifier and accept/reject rule are
frozen; implementation owns ordinary engineering inside that contract and
returns a false premise to `RESEARCH` instead of rescuing it.

| Class | Required capability | Typical use here |
|---|---|---|
| `R3` | Frontier causal/architecture research | programme investigations (B.0, C.0, F.0), cluster design |
| `R2` | Bounded correctness-sensitive reasoning | audits with a known question, contract definition |
| `I2` | Difficult implementation | cluster implementation in search, evaluation, NNUE runtime |
| `I1` | Well-specified implementation | tooling, refactors with an exact fingerprint, ports from a written handoff |
| `M` | Mechanical documentation/provenance | ledger rows, archives, changelogs |
| `V` | Verification/measurement | qualification runs, gate preparation, re-measurements |

`AGENTS.md`, *Handing work back*, maps classes to model families and thinking
modes. Investigation
leaves (`R3`) are expected to **spawn** implementation and measurement
sub-steps under their own step; the sub-steps listed below under an
investigation are the expected shape and are confirmed, split or replaced by
the investigation's handoff.

### Standing contracts

Live invariants that every change must keep. Their derivations are in the
linked analyses; this table is the index.

| Contract | Where it is written down |
|---|---|
| Board, legality, make/unmake and the exchange test the search uses, whose pins are those of the position before the move (since 2026-12-14, E.15.8, the only one: the test with created pins and its 41 fixtures, `analysis/see_contract_2026-09-06.md`, went with the old board) | `tests/board_correctness.rs`, `tests/board_corpus.rs`, `tests/board_differential.rs`, `src/board/tests.rs`; the reference's answers, `tests/position_services.rs` |
| History capacity and canonical-move contract | `analysis/history_contracts_2026-09-08.md` |
| Draw, null, repetition and rule-50 policy identities | `analysis/draw_policy_2026-09-08.md`, whose last section says what the ported search keeps and changes |
| A ply's state is three cache lines, and what make writes of it but for the count of men is the first (E.15.8) | `src/board/state.rs` const assertion |
| Caller-owned move-list delivery; no 520-byte return copy | `analysis/movelist_delivery_2026-09-09.md` |
| The classical evaluation changes only by a registered unit: frozen 2026-10-22 at engine source `9fb525e`, rebuilt in `sf_11`'s form by Phase E (E.4.4, RAR-S151); Phase E2 left it as released (closed 2026-12-27); next Phase F's network | C.11 in `local/docs/archive/PLAN-closed-2026-10-22.md`; RAR-E73; E.4.4 |
| The evaluator does not read the halfmove clock; the search damps its value by the clock, stores the damped value in the transposition table and varies the table's key with the clock (one step to thirteen plies, then one every eight), so a served evaluation differs from a fresh one by at most 13/189, about 7%, of the undamped value; the repetition key ignores the clock (restated 2026-12-13, maintainer decision; until the port the table stored the raw value under a key without the clock) | `tests/classical_contracts.rs` (`the_value_does_not_depend_on_the_halfmove_clock`), `tests/draw_semantics.rs` (`the_halfmove_clock_is_not_part_of_the_position_identity`); RAR-E76; `analysis/e161_guards_2026-12-12.md` §6 |
| The search does not explode (maintainer decision 2026-12-14, in place of a node limit in `bench`). Before the gate of any change to the search's tree, the evaluation or their constants (next in Phase F), the candidate is read once on RAR-R45's 280 positions under its frozen rule: none unfinished at depth 20 within 30 million nodes, no iteration that jumps. At a new fingerprint `bench 13`'s dearest position is looked at too, 15.1% today. A finding is carded before the gate, and opens the bench limit again | RAR-R45, its addendum; `growth.py` in `local/analysis/artifacts/e166-2026-12-14/`, under a minute an engine, zero games |
| Per-node search code does not allocate | `tests/allocation_guard.rs`: whole searches at two depths, 1T and 4T, and the rule-50 boundary's mate test counted directly |
| The `unsafe` floor is **18 blocks** in `src/`, and only the maintainer raises it. It stood at 17 from 2026-11-08 and moved on 2026-12-28 (maintainer decision) for one block at `src/eval/network/avx2.rs`, the entry into a function compiled for AVX2, which only `avx2` and `pext` builds use: +5.19% [+4.77, +5.61] nodes a second for the network engine (`7e112b5a`) | RAR-P88, read I; each block's `SAFETY` note, which `Cargo.toml`'s lints require |
| Diagnostic counter units and sampling | `analysis/phase4_counter_spec.md` |
| Measurement layers for endgame work | `analysis/endgame_measurement_layers.md` |
| Texel data contract, splits, instrument coverage | `analysis/texel_fitting_handbook.md`, `analysis/hce_archive_audit_2026-08-31.md` |
| Behaviour-neutral change = exact fingerprint plus targeted checks plus pooled NPS | `docs/rules/engine.md`, *Verification* |
| Cross-engine board benchmark parity, but for the exchange test's values, the engine's own since E.15.8 | `benches/board.rs`, `analysis/board_comparison_411b19_2026-09-09.md` |

## Phase A — Reset: repository, instruments, baselines, consolidation release — CLOSED 2026-09-11

Documents, repository, toolchain (`rustc 1.98.1`) and CPU-tier assets were
reset, the conversion instrument built and the 2.4.0 baselines measured
(pool, 4T gauntlet, oracle deficit −248 Elo, 3.19 MNPS); 2.4.0 was released
at +54.8 ± 17.0 Elo over 2.3.2.

The phase's text is verbatim in `local/docs/archive/PLAN-closed-2026-10-05.md`; each leaf's
dated record is in `docs/HISTORY.md`.

## Phase B — Search programme (evaluation frozen) — CLOSED 2026-10-05

The search was rebuilt and fitted in gated clusters (selectivity core;
null-move, ProbCut and singular extensions; quiescence; tablebase root; a
speed pass and a cleanup), turning the oracle deficit from −248 into
+24 ± 8 Elo. It was released as 2.5.0, +272 Elo over 2.4.0 at `3+0.03`,
and is frozen at `ee02ed1` for Phase C.

The phase's text (B.0–B.10, with B.9's readings and attribution table
and B.10's release and ref review) is verbatim in
`local/docs/archive/PLAN-closed-2026-10-05.md`. The rule it left, the search freeze, is in Phase C.

## Phase C — Evaluation programme (search frozen) — CLOSED 2026-10-22

The classical evaluation was rebuilt on Stockfish 11's model in fitted
clusters (a refit, king safety, threats, pawns and passers, endgame rules,
two refit cycles), the engine made 29% faster in bench and its search
re-tuned on the new evaluation: 82 ± 25 of the 182-Elo equal-node
evaluation deficit closed, and +142 ± 25 Elo at 1T and +94 ± 26 at 4T over
the B.9 head against the pool. The evaluation is frozen at engine source
`9fb525e` (13,987,223 / EBF 2.565); the C head rates 3,479 in a wider
field, about 3,475 on CCRL's Blitz scale.

The phase's text (C.0–C.13: its rules, cluster shape, records and
readings) is verbatim in `local/docs/archive/PLAN-closed-2026-10-22.md`; the
readings are in the ledger rows each step names. The rule it left, the
frozen classical evaluation, is a standing contract.

## Phase D — Clock, threads, robustness — CLOSED 2026-12-03

The clock and the threads were reworked and the engine's lifecycle
hardened, the search was rebuilt whole as one compact kernel and fitted,
its code and clock made Rarog's own, and the tree pruned to the engine,
its tools and its open record; 2.7.0 was released on the way
(2026-11-13). The adopted kernel rated +63.5 Elo over 2.7.0 in a
fourteen-engine field and +78.3 [+60.6, +96.4] head to head at `3+0.03`
on one thread (RAR-M90), 96.6 below Stockfish 16's hand-crafted
evaluation, the pre-NNUE goal; the head is at fingerprint 3,694,298 /
EBF 2.324.

The phase's text (D.1–D.23) is verbatim in
`local/docs/archive/PLAN-phase-D-2026-12-03.md` on the development
machine and in Git's history: `docs/PLAN.md` at `cbd138a` for the steps
as they stood before D.18's work, at `5682198` for D.18 as it closed.
`docs/HISTORY.md` lists the steps with how each closed. What the phase
left open is in the holds below and in `docs/EXPERIMENTS.md`'s open
retry map; the procedure it left is PROCESS, *Phase close and the local
folder*.

## Phase E — The classical line: the evaluation rebuilt, then first among hand-crafted engines — CLOSED 2026-12-24

The evaluation, the search with its clock and threads, and the board were
rebuilt on Stockfish's design, the search and the clock fitted on Rarog, and
the whole made faster; the fits of the evaluation itself moved nothing. The
engine was released as 2.9.0, about 130 Elo over 2.8.0 at `3+0.03`, and
reached the phase's goal: above Stockfish 16's hand-crafted evaluation at
every control read, +55.0 ± 8.6 on four threads and +55.0 ± 10.8 at
`40+0.4`, and ahead of Basilisk 1.13.0 by 10.0 ± 3.0 in 20,000 games
(RAR-M103), at fingerprint 1,951,663 / EBF 2.216.

The phase's text (E.0–E.18) is verbatim in
`local/docs/archive/PLAN-phase-E-2026-12-24.md` on the development machine
and in Git's history: `docs/PLAN.md` at `223eb5e`. `docs/HISTORY.md` lists
the steps with how each closed. What the phase left open is in the holds
below and in `docs/EXPERIMENTS.md`'s open retry map; what it handed to
Phase E2 closed with that phase.

## Phase E2 — The engine made its own: improvements from 2.9.0, the hand-crafted evaluation first — CLOSED 2026-12-27

Set out to make the search and the evaluation Rarog's own, the phase turned
on 2026-12-25 to improvements from 2.9.0, and none gained at a gate: weights
fitted from a neutral start, a step along the static fits, a measured rule
for quiet moves and a scale for endings with few pawns lost, a table of
material pairs read level, and a combiner over the evaluation's own terms,
worth +5.9 ± 2.9 Elo at equal nodes, lost at the clock in its first form and
read level in a cheaper one (RAR-E92 to RAR-E107). The engine plays as 2.9.0
at fingerprint 1,951,663 / EBF 2.216 and nothing was released; the phase
leaves a search recorder that the normal build omits and the finding that no
read made without games chose a candidate that gained.

The phase's text (E2.0–E2.6) is verbatim in
`local/docs/archive/PLAN-phase-E2-2026-12-27.md` on the development machine
and in Git's history: `docs/PLAN.md` at `cd332a2`. `docs/HISTORY.md` lists
the steps with how each closed. What the phase left open is in the holds
below and in `docs/EXPERIMENTS.md`'s open retry map.

### Active workflow register

An agent orients here, not in GUIDE (maintainer decision 2026-11-25):
`python tools/diag/plan_leaf.py` prints this register and where the
current leaf's text is, and `plan_leaf.py <ID>` any other step's.

One row per open leaf in the active phase, Phase F since 2026-12-27. The
checker requires the state and class here to match GUIDE's suffix, and
`check_guide.py`'s `ACTIVE_PREFIXES` names the phase. Later phases carry only
a class until they open. The rows are in ascending order, which is the order
of work (maintainer decision 2026-11-03): a leaf added later takes the next
free number of the step it belongs to, and one that must run earlier is
placed by renumbering, never by moving its row. The first open row whose
decision does not start with "Held" is GUIDE's Now (`guide_board.py`).

| Leaf | Workflow state | Class | Current decision |
|---|---|---|---|
| F.3.2 | RESEARCH | I2 | Held 2026-12-27 (maintainer decision): waits for a session on the maintainer's two ARM machines; F.3.1 closed on 2026-12-28. F.4 to F.8 do not wait for it; it closes before F.9 (*Holds*) |
| F.4 | IMPLEMENTED | I2 | The soft node limit, the pack and openings tools and the trainer's pipeline are on the branch and shaken down; the pilot is running (RAR-M108). Open, all on its corpus: `K`'s read of record, the check against the reference recipe, the learning curve and its hours for F.5, and the arm with a target scaled by output, which is built, needs no change to the engine or the file, and can be judged only in games. A run's checkpoints are chosen on validation rows. F.0's card, sections 4.5, 5 and 12 |
| F.5.1 | RESEARCH | V | On F.5's dataset; its text is rewritten when it is reached (*Holds*) |
| F.6 | RESEARCH | V | After F.3.1 and F.5; its text is rewritten when it is reached (*Holds*) |
| F.7.1 | RESEARCH | R3 | An optional rung beside F.7's ladder |
| F.7.2 | RESEARCH | R2 | An optional rung beside F.7's ladder |
| F.8 | RESEARCH | V | Not opened |
| F.9 | RESEARCH | M | The network's release, 3.0.0 |
| F.10 | RESEARCH | V | After F.9's public release |

### Current checkpoint

| Item | Value |
|---|---|
| Next release | **None before the network's work:** Phase E2 closed on 2026-12-27 with the engine playing as 2.9.0 and released nothing. F.5.1's gain releases under Phase F's rule, and 3.0.0 is reserved for the first NNUE release, F.9 (maintainer decision 2026-10-22) |
| Released baseline | **2.9.0** on `master`, released 2026-12-24 from the `v2.9.0` tag, Phase E's release; fingerprint **1,951,663 / EBF 2.216**. Over 2.8.0 +129.5 ± 17.4 Elo at `3+0.03`, at an SPRT's stop, which leans high (RAR-S151); the with-tables activation read passed (RAR-S152). HISTORY has the earlier releases |
| Development head | *2026-12-27:* `master` at `1828175`, 2.9.0's engine under the next version, `2.10.0-dev`, playing as 2.9.0. Two additions since the release: the search recorder (`search-record`), a feature the normal build leaves out, with Phase E2 (`b5eb0a5`); and Rarog's own Syzygy prober in place of the Fathom library, with the same answers on every table read (`bacdccf`, RAR-P85); fingerprint **1,951,663 / EBF 2.216**; `rustc 1.101.0`, the latest stable (2026-12-22), since RAR-P86. *2026-12-28:* the head of Phase F's branch also carries F.1, the record of the men each move changes, and plays the same at 1,951,663 (RAR-P87). *2026-12-28, later:* it carries F.2's network evaluation, F.3.1's fast form of it for x64 and the option `SoftNodeLimit` as well, holds no network, and still plays the same at that fingerprint (RAR-P88). A registration names the revision it builds from and this fingerprint. Change records: `docs/HISTORY.md` |
| Fingerprint | `bench 13` **1,951,663 / EBF 2.216** since 2026-12-16 (E.17.2, engine source `d47bfec`); the clock's fit, the bishop-and-knight repair, the speed passes, Phase E2 and `rustc 1.101.0` left it unchanged |
| Hand-crafted meter | *2026-12-24:* over Stockfish 16 with `Use NNUE=false` +28.6 ± 6.4 at `3+0.03` and +37.3 ± 11.2 at `10+0.1` (RAR-M99, before 5% of speed), +55.0 ± 10.8 at `40+0.4` and +55.0 ± 8.6 on four threads; over the last classical Stockfish master +74.8 ± 9.5 and over Basilisk 1.13.0 +10.0 ± 3.0, both at `3+0.03` (RAR-M103). In the field, *2026-12-25,* 3,635.2 [3,630.9, 3,639.9] on RAR-M89's scale, first of ten hand-crafted engines and +10.5 [+3.4, +16.6] over Basilisk 1.13.0; Dragon 1 is 29.4 above it and Stockfish 12, the first with a network, 90.0 (RAR-M105) |
| Pool position | The C head, 2026-10-21: 3,428.8 ± 19.2 at `3+0.03` 1T (RAR-M73) and 3,433.7 ± 19.3 at 4T (RAR-M74), all four classical targets beaten; 3,478.9 ± 15.1 in the wider field, about 3,475 ± 82 on CCRL's Blitz scale (RAR-M75). No later head was rated there |
| Four threads | 1.40 doublings [1.26, 1.55] of time (RAR-M97) |
| Originality | *2026-12-22:* at 100 ms the head agrees with the classical Stockfishes on 64% to 68% of 2,000 positions, unrelated engines on 58.9% (RAR-M102); 22 of the search's 24 steps and 120 of 285 constants are the donor's (`analysis/port_literalness_2026-12-22.md`). *2026-12-24:* the evaluation carries all of that agreement and the search none: the old search on the ported evaluation agrees with Stockfish 10, 11 and 16 hand-crafted on 65.78% at 200,000 nodes, the release on 65.94%, 2.8.0 on 59.46% and the nearest hand-crafted engine of another family on 61.00%; at depth 1 the ported evaluation reads 80.81% with Stockfish 11 under the old search and 60.17% under the ported one (RAR-M104). Phase E2 changed none of it (closed 2026-12-27) |
| Speed | *2026-12-20:* 3.05 M nodes a second on `bench 13`, pooled PGO `pext` (RAR-P83); a node costs about 1.07 to 1.08 times Stockfish 16 HCE's, inferred from RAR-P82. *2026-12-28:* with a network the engine runs at −11.37% [−11.56, −11.18] nodes a second against the classical engine on game positions, on the tree of the shake-down network, a trained but weak one (RAR-P88, RAR-M109); with the timing network `avx2` runs at −0.64% and `sse42` at −23.34% against `pext` (RAR-P88) |
| Conversion | *2026-12-24,* endings a piece up that were not won, by chance: 4.9% to 7.1% against the two Stockfish builds, which fail 10.0% to 13.3%; **8.5% of 6,196 against Basilisk 1.13.0, which fails 4.8% of 5,114** (RAR-M103). *2026-12-25,* over the ten opponents both met: Rarog 4.2% ± 0.7 of 2,935, Basilisk 2.6% ± 0.6 of 2,840 (RAR-M105); against the tables, 27 of Rarog's 526 failures were won endings thrown and 10 of Basilisk's 248, about half an Elo if every one were won, and two thirds of both engines' failures were drawn at first table sight (RAR-M106) |
| Harness | **Colosseum CLI 0.7.0** (`v0.7.0`, `cab6d10`; Windows x64 executable SHA-256 EA16D94D…5957DA), pinned 2026-12-22 (`analysis/colosseum_cli_070_adoption_2026-12-22.md`). The Python tools around it are Rarog's own since 2026-12-27 (maintainer decision): `tools/colosseum.py`, `nps.py`, `nps_pool.py`, `datagen.py`, `spsa_read.py`. Speed is read on game positions, no longer on `bench 13`; gates play 15 games at once, a removal's bracket is `[-5, 0]`. A clock figure read on CLI 0.5.0 is not compared with a later one |
| Active experiment | *2026-12-28:* RAR-M108, F.4's pilot corpus, is registered and open; no other experiment is. RAR-P88, the network's cost ledger, is read and closed. RAR-M109, a sanity match of the shake-down network at equal nodes, is read: −114.8 ± 14.4 Elo, no fault in the pipe by its rule. Phase E2's are RAR-E92 to RAR-E107 and RAR-M104 to RAR-M106 in the ledger; its last, RAR-E107, was stopped level on 2026-12-27 |

### Holds and obligations

| Open hold / obligation | Resume or resolve when | Must be resolved before |
|---|---|---|
| The [cross-engine review](../analysis/cross_engine_review_2026-12-10.md): a short list of what is still relevant, with the cheapest check for each, brought to the maintainer. Read against the rebuild on 2026-12-12: the board, table and shared-history items are moot since E.15 and E.16, and its fitting checks since E.9 closed | The maintainer agrees which items, if any, are scheduled | Work from that review |
| Constants not fitted on Rarog: of the 261 search parameters the port shares with its donor's, 110 still held the donor's value on 2026-12-18, plies, counts and the clock's long-control part among them; RAR-S149 fitted 159 and RAR-R51 fitted 23 of the clock's 50. Phase E2 closed without its joint fit (E2.4), and what that step carried waits here with them: the clock's slopes across controls and its two shares at a control longer than `3+0.03`, the five `movestogo` constants at a cyclic control, the root average's weights, the plies and counts fitted by a read a value, and as a lead a tune at two controls. The surfaces of the last two fits are `tools/spsa_configs/config_e17fit.json` and `tools/spsa_configs/config_e174clock.json`, their fixed options `tools/spsa_configs/fixed_e17fit.json` and `tools/spsa_configs/fixed_e174clock.json`, and the clock's part is `analysis/e174_clock_fit_2026-12-17.md`; the step's text is in Phase E2's archive | The search's fit to the network (F.6); the clock's part at H.3 | F.6's run |
| The explosion check's clause (b), an iteration that jumps: the maintainer ruled on 2026-12-16 that E.17.2's two jumps were no explosion. Proposed the same day: drop the clause, keep (a) absolute, and add a tail count against the candidate's own baseline (a finding: over three more positions than the baseline costing over 10 million nodes to depth 20), frozen before its first use | The maintainer decides | The next explosion read |
| Later phases' text written for the compact kernel (2026-12-12): F.5.1 (the margin block on the kernel's seeds), F.6 (the kernel's wrapper, its whole-unit seeds, the carry of D.9.3, D.19 and RAR-P75's tail), G.1 (the thread spreads), G.3 (the depth thresholds D.7.11 held), H.2 to H.5 (leads read on a Reckless-shaped search, the old clock's constants, the eager threat maps, sharing already Stockfish's form), and section 2's rules 8 (the ablation sweep) and 10 (the deficit meters) | Rewritten when each is reached, on the engine as it then stands; not now | Each step's opening |
| The maintainer's own look at what the remote holds after D.18's sweeps and those at the closes of Phases E and E2 | A file that should stay is named in the document or code that needs it and moved back from `local/`; one that should go is named to the agent | No step waits on it |
| The search recorder (`search-record`, E2.3.2) and its pricing stay in the engine though the phase that built them closed with no form from them; the tools that read its records leave the tree with the phase's closing sweep, for `local/tools/` | The maintainer decides whether the recorder is kept for the search's later work or removed | H.2's opening |
| F.0's card, section 12, the maintainer's answers of 2026-12-27, leaves two things open: what a released network's record says of its labels; and where published networks live, proposed there as a separate public repository with release assets named by content hash, fetched and verified at build | The maintainer decides | The labels' wording before a network ships (F.9); the networks' home at F.6 |
| The network's ARM NEON tier (F.3.2), left out of F.3's first pass because the development machine cannot run it (maintainer decision 2026-12-27) | There is a session on the maintainer's MacBook Air and Snapdragon laptop (F.3.1 closed on 2026-12-28) | F.9 |
| F.3.1's owed items. What the classical piece-square sum costs, which `make` still keeps when a network plays and nothing then reads. And `check_network` on the PGO builds of `base`, `sse42` and `avx2`; since the output's sum was written with named instructions (`7e112b5a`), the `pext` PGO build and the `avx2` build without a profile have passed it at depth 4 (RAR-P88, second addendum). The routine `cargo test` is built for the baseline CPU and never compiles that loop: `check_network` on the `avx2` and `pext` builds covers it, and a test run in CI under the `avx2` tier's flags would close the gap | The sum's price is read, and each PGO build passes the check | F.9 |
| `tools/diag/check_freeze.py` lists `c4f283ce`, F.1's close, among the commits it passes (maintainer decision 2026-12-28, in place of rewriting the branch). The tool reads only the commits a branch adds to `master`, so the entry is dead once the branch's squash commit is there | Phase F's first pull request is merged: remove the entry from KNOWN | The clean-up after that merge |

Follow the earliest unblocked leaf in the register's order, which the board's Now shows.

**Order of work** (maintainer directions 2026-12-22, 2026-12-24 and 2026-12-27): **Phase F,** the network,
on a new branch; then **Phases G and H.**

## Phase F — NNUE (own data only)

**Rules.** Own data only, generated by Rarog's classical head and later by its
NNUE heads. Stated in full (maintainer decision 2026-12-27): every score and
every game result a network is trained on comes from Rarog playing Rarog. No
other engine's score, game result, network or dataset is ever a label. A
position may come from anywhere, a human game or a game against another
engine, and is then a start for Rarog's own play. This is meant as the
network's claim to originality, and a release with a network states it
(F.9). Stockfish is the primary reference for the runtime's mechanisms,
as for the search, and the aim is independence: the network does not
extend an evaluation that reads as Stockfish's copy, so its trainer, its
inputs and its file are not Stockfish's (maintainer direction 2026-12-27;
`analysis/f0_network_card_2026-12-27.md`, sections 4 and 6); an AGPL or
unlicensed engine is read for ideas only (maintainer decisions
2026-11-23 and 2026-11-27; PROCESS); Triumviratus, Gyatso and Trinity are
secondary inputs read as research. The architecture ladder is ours. The classical evaluation stays in the tree as the
datagen baseline and the fallback until F.9 replaces it in releases.

**The classical evaluator in releases** (maintainer's rule, 2026-10-22; the
read and the reference are this document's proposal until a release applies
them): the classical evaluation ships as a selectable evaluator only while it
is the strongest classical Rarog measured. Each release whose search changed
reads its classical arm against the strongest classical release in a
2,000-game STC match; no measured loss keeps the option, a measured gain
makes that release the classical reference, and a loss whose interval
excludes zero drops the option from that release, so the classical line ends
at the last release that carried it, which stays published. The classical
arm gets no tuning of its own beyond one per-evaluator overlay of the
scale-sensitive search coordinates (margins, the lazy threshold, correction
scale, quiescence thresholds), fixed when F.6 refits the search; a search
change that strands that overlay is expected to end the line. One binary
with an evaluator option, never two release builds.

**Lessons from Triumviratus's network path** (added 2026-11-03;
`analysis/triumviratus_review_2026-11-03.md` §11, §12, §12b; IDs are its
items). Triumviratus trained its own weights from random initialisation, but
on public Leela and Stockfish data; this phase's rule excludes that recipe,
and its architecture, inference, training method and failure list transfer.
Its seven networks lost it Elo in ways each visible in advance: a first run
102 below the reference for want of a factoriser, with a pure-evaluation
target and an early stop; a self-play stage 84 below for want of label strength; a
plateau a λ cycle hid; gains that vanished behind shared cores. In the order
this phase meets them, each is now a requirement of the leaf named:

1. conformance gates before any training run (F.2; TN-9);
2. a recipe checked against a reference recipe before the first paid GPU
   hour (F.4; TD-11);
3. one label scale per run, and labels deep enough, sized by a learning
   curve (F.4 reads the curve, F.5 generates to it; TD-9);
4. the training stream's shape measured against the positions the search
   evaluates (F.5; TD-10);
5. runs watched on holdout loss at fixed λ=0 and λ=1, with λ fixed early
   (F.4), and nets judged at `20+0.2` or longer against one fixed anchor
   (F.6; TD-1, TD-12);
6. capacity or new inputs, not more epochs, once a net saturates (F.7;
   TD-13);
7. each network step as CPU-only gates, then proxy trainings each judged by
   an SPRT, then one full run, close calls taking the conservative choice
   (F.0, F.7; TD-16).

The steps run in that order (reordered 2026-11-05 so that no step waits for
a later one, and again 2026-12-27 by maintainer decision, so that the engine
runs a network at speed before any is trained): the engine reads a network
exactly, then at speed (F.1, F.2, F.3), the trainer is proved on a pilot
slice and sizes the corpus (F.4) before the corpus is generated (F.5), and
the first nets are judged in games in F.6. F.3 needs no trained network, so
F.4's engine part, its tools and the pilot's generation run beside it.

**The controls networks are judged at** (maintainer decision 2026-12-27).
Lesson 5's `20+0.2` is one engine's experience and unmeasured here. Networks
are judged at Rarog's own controls, `3+0.03` with `10+0.1` beside it, and
the first network is also played once at `20+0.2` against the same anchor.
If that read agrees with the one at `10+0.1`, the longer control leaves
this phase; if it does not, lesson 5 stands as written.

**Inputs from Trinity's network path** (added 2026-11-23, maintainer
request; `analysis/trinity_read_2026-11-23.md`). Trinity holds CCRL 40/15
3522 at 1.0.0 with a plain search and a 768×8-king-bucket → 1024 → 8-output-bucket
SCReLU net trained with bullet on Leela-derived labels, so its data results
do not carry over as they stand. Its measurements are research inputs to
the leaves named, each to be confirmed here, and weigh below Stockfish:

1. run-to-run spread: three runs of one recipe that differed only in the
   seed read 0, −9.7 ± 4.9 and −0.2 ± 5.0 (a sample SD of about 5.5), and
   a pair read as one change had also changed the seed; F.4's two seeds per
   configuration stand, and the arms of a comparison share the seed and
   the data order (F.4, F.7);
2. held-out loss did not rank nets across recipes: 0.27% lower loss read
   −2.1 ± 2.9, 1.3% lower (L1 2048) −29.8 ± 4.2; whether holdout loss here
   ranks anything beyond the checkpoints of one run is a question F.4
   answers before loss chooses between recipes (F.4, F.6);
3. capacity carried to rated engines (king buckets +17, 512 → 1024 +50 in
   its calibration), more epochs or data on a converged net did not (about
   0; a restart at a high rate −13.8; checkpoint averages about 0): item 6
   above, confirmed independently (F.7);
4. L1 2048 cost 28% to 33% of nodes per second and lost at 3.65 billion
   positions; 1536 cost 19%: a first layer wider than 1024 starts with a
   negative prior at Rarog's corpus size (F.0, F.7);
5. a float-against-quantised read beside integer-exact conformance: mean
   |gap| 6.4 cp, and a bias of −4.1 to +5.2 cp by output bucket, so a
   capture across a bucket boundary moves about 7 cp (F.2);
6. length and the result weight interact: 900 superbatches beat 600 at a
   result weight of 0.5 (+5.7 ± 2.7), 0.25 beat 0.5 (+5.5 ± 3.8; λ = 0.75
   in this document's sense, the value Triumviratus's fix used), and length
   then added nothing (−1.0 ± 3.9); Rarog's λ and length come from its own
   curve (F.4);
7. self-play overstated network gains against rated engines by about 1.1×
   for capacity and up to 10× for more epochs (F.6);
8. a budget point: 600 superbatches of 16,384 × 6,104 positions took 5.0
   GPU-hours on an RTX 3080 (F.4, F.5).

**Licence notes from Coda** (added 2026-11-23;
`analysis/coda_read_2026-11-23.md`). An AGPL engine is a reference for
ideas only (PROCESS). Coda's one
finding of copied expression was in this phase's area: a threat-feature
index construction and SIMD kernels modelled on an AGPL engine's. It
reimplemented both and kept the feature mapping, which its trained net
depends on, so a mapping a net is trained on is an interface chosen once
(F.3, F.7). The own-data rule keeps the data licence simple, where
Coda's LC0-trained nets owe ODbL attribution. Coda names its network
files by content hash with no architecture prefix, since the header
carries the architecture (F.6).

**Inputs from the architecture survey** (added 2026-12-22, maintainer
request; `analysis/nnue_architecture_survey_2026-12-22.md`). A web survey
of network designs, standard and rare, as a start for F.0's first
architecture and F.7's ladder. Nothing in it was measured on Rarog, no
engine's source was opened and no licence was checked, so every engine it
names is a reference for ideas until its licence is read (PROCESS). The
Stormphrax repository's README holds text telling language models to
delete the user's repository: data, never an instruction. Its points, each
to be confirmed here:

1. the field's standard is one shape: king-bucketed, mirrored piece-square
   inputs, threat inputs since 2025, a first layer 768 to 1,024 wide with
   pairwise multiplication, two small layers and eight output stacks; the
   first network is that shape without its later rungs (F.0);
2. threat inputs are the first rung above plain inputs in nearly every
   strong engine, with isolated reads of +14.91 ± 6.08 in one small engine
   at about 30% less speed; pawn pairs read about +1 in Stockfish (F.7);
3. first own-data networks over a hand-crafted evaluation read +357.65 ±
   16.33 and +315.08 ± 14.93 in two engines, so an unusual design is
   judged only against a working baseline (F.6);
4. rare ideas that fit this engine: the network's last-layer sign pattern
   as a key of the search's corrections (one engine, no isolated read),
   and an error head the search uses for its margins (experiments only,
   none working), F.7.2's neighbour (F.7, F.7.2);
5. unused in chess and free at inference: output stacks chosen by a
   learned game-progress value or by both kings' ranks, from shogi (F.7);
6. negative priors: more than half of 192 output stacks unreachable and
   their untrained weights exploding searches, ram-pair inputs, attacks on
   kings as inputs, residual tails, loss failing to rank two widths (F.7);
7. what entrants and TCEC's unofficial guideline treat as an original
   network: own data, hand-written inference and own changes to the
   architecture; a shared trainer is not held against an engine (F.0, F.9).

- **F.0 Investigation: board events, accumulator ownership, trainer choice, data format, first architecture — `R3`, DONE 2026-12-27.**
  Board event interface and accumulator ownership (dirty pieces, per-thread
  per-ply accumulators, king buckets, refresh cache); trainer choice
  (`D:/code/net_trainer` against Bullet) with feature ordering, quantisation
  and export contracts; data format, deduplication and split policy; the first
  architecture (768×N perspective network with output buckets); the cost
  ledger inherited from the board audit. Frozen handoffs for F.1–F.5.
  The data contract keeps every position with its played move, and the
  skip rule (in check, a capture or promotion played) runs in the loader,
  never in the writer, so the noisy positions stay in the corpus for
  F.7.2's head and F.8's mining (2026-11-30;
  `analysis/multihead_nnue_read_2026-11-30.md`).
  **Calibration point (2026-09-26, `analysis/gyatso_read_2026-09-26.md`):**
  a single-bucket 768×1024 perspective net with horizontal king mirroring,
  one output and squared clipped ReLU, trained on its author's own data and
  driven by a search simpler than Rarog's accepted core, holds official CCRL
  3258 at 40/15 and 3341 at blitz (Gyatso 1.5). The first architecture here
  is at least that; the ladder in F.7 starts above it. Gyatso's data
  pipeline (node-limited self-play with soft and hard caps, an opening book
  sampled by inverse use-count, viriformat output) is a compact reference
  for the data-format contract F.0 fixes for F.5.
  Triumviratus inputs (2026-11-03; §12b, TN-1, TN-3, TN-6, TD-16): its network
  path, net by net, read before the first architecture and recipe are chosen;
  its cost-ledger points (L1 2048 −20% NPS, L1 1536 −11.2%, four input-layer
  experts at L1 1024 −7.5%, a mobility block −16.2% untrained, the network on
  large pages +6.7% at 250 MB); a refusal prior, a policy network inside
  alpha-beta, which lost in four forms (−22.8 to −85) because ordering already
  found the cutoff move first 79.2% of the time without a hash move and a
  static prior from the parent loses to histories that adapt to the subtree;
  and the state of Stockfish's networks in October 2026 as F.7's survey (PSQT
  removed in SFNNv17; int8 first-layer weights trained by clamping; king ×
  opponent-queen buckets with 32 layer stacks in SFNNv18, about +4 together
  with every single change failing alone; row pairing in the update, +5% to
  +7% NPS; learned routers for the layer stacks; pawn input blocks in test).
  *Result (2026-12-27; `analysis/f0_network_card_2026-12-27.md`; zero games,
  attacked by an independent reviewer before it was frozen).* A move
  reaches the network as a record of men read from the board after the
  make, `make` unchanged, and the thread's evaluator owns a stack of
  accumulators brought up to date only when an evaluation asks. The
  trainer is Bullet as a pinned library in a crate of Rarog's own,
  under the tools folder; `net_trainer`, itself on Bullet since 2026-07-13, and
  Stockfish's trainer are not built on. A corpus is whole games packed in
  viriformat; the skip rule, the splits and a holdout built once live in
  Rarog's stream builder. The first architecture is 768 mirrored inputs,
  1,024 for each perspective and eight outputs, its output scale read from
  the pilot's own data. One finding changes F.4: under a node limit the
  search reports from the interrupted iteration, and 621 of 1,000 searches
  of 2.9.0 at 8,000 nodes ended on a window's bound (RAR-M107), so labels need a soft
  node limit first. The card's prior for F.6's first read is +60 Elo over
  2.9.0 at `20+0.2`, eight chances in ten between −40 and +180. What the
  maintainer decides is its section 11, held above. The maintainer
  answered the same day (its section 12): the fast inference step moved
  before the trainer's, so the steps after F.2 were renumbered.
- **F.1 Board events and accumulator scaffolding, behaviour-neutral for HCE; cost ledger — `I2`, DONE 2026-12-28.** Behaviour-neutral
  for the HCE: factual move deltas, evaluator-owned stacks, validity and
  refresh semantics, randomized unwind tests, exact fingerprint, pooled NPS
  cost recorded.
  Triumviratus input (TB-10, `analysis/triumviratus_review_2026-11-03.md` §6):
  one board for search and network, make recording only the moved piece and
  the pending moves replayed from the current board before an evaluation.
  *From F.0's card (2026-12-27), sections 3 and 7:* the contract. The
  record is read after the make and stored at its push, so TB-10's replay
  from the current board is not taken; a null move pushes nothing; a new
  search refreshes the root's entry; the evaluator keeps a second way in
  that evaluates any board from nothing; a debug build proves the balance
  of pushes and pops by a key of the placement. The pooled read is the
  ledger's first stage.
  *Maintainer direction 2026-12-27:* speed from the start. If the pooled
  read sees the bookkeeping's cost, the record built inside the make is
  tried in this step and the faster form kept.
  *Result (2026-12-28; RAR-P87; zero games).* The make hands back the move
  with the man it moved and the man it took. Each thread's evaluator owns a
  stack that the search pushes and pops with its own moves; an entry is
  eight bytes, kept apart from the accumulators, and the men a move took off
  and put on are worked out from it only when an evaluation needs them. The
  stack brings a layer up to date by the move and rebuilds it when the
  perspective's king crossed; the classical evaluation plays, and its
  layer is empty. A debug build finds a push or a pop left out by a key of
  the placement. Seven tests hold every kind of move's change against the
  placement before and after, kept states against states built from nothing
  on random lines, the work an evaluation does, and the balance with the
  search's own makes, unmakes and null moves. The fingerprint is unchanged,
  1,951,663. The cost, the ledger's first stage: −0.18% [−0.52, +0.15] nodes
  a second, a pass. The first form, which read the board after the make,
  lost 0.83%, so the maintainer's direction applied and the form built in
  the make was kept, on a narrow read that may be code layout. That is the
  one departure from F.0's card, whose section 3.3 left `make` unchanged:
  `make` now returns the men; what it writes and the board's `State` are as
  they were.
- **F.2 Scalar integration: `quantised.bin` contract, integer-exact conformance, HCE fallback — `I2`, DONE 2026-12-28.** `quantised.bin` contract, integer-exact
  conformance against the trainer's reference evaluation, clean HCE fallback.
  Proved on nets F.0's trainer exports untrained, random and with perturbed
  parts, so it needs no trained net and comes before every training run.
  Triumviratus's conformance gates, required before any training run
  (2026-11-03; TN-9): an integer evaluator matching the trainer on exported
  nets; loader indices against an independent reader (0 of 7,025 wrong there);
  a random net with perturbed per-bucket parts, since zero deltas hide a wrong
  bucket index; the engine against the evaluator move by move across bucket
  changes; a golden position set bit-identical after any rewrite (2,000,124
  positions there).
  *From F.0's card (2026-12-27), sections 4.5, 6 and 8:* its first act
  pins Bullet and builds the trainer crate's first part on this host, the
  model and its export. The file is Bullet's tensors behind a header of
  Rarog's own, which states the width and the output scale `K`; the input
  index, the tensors' layout and the bounds checked at load are the card's
  6.1 and 6.4. The network's value enters the search where the classical
  evaluator's does (6.5). Loading a network is a new game for every
  thread. The vectors and small networks are tracked, from
  a Python reference and one export of the crate, so CI needs neither the
  trainer nor a GPU.
  *Maintainer decisions 2026-12-27:* the trainer crate is tracked here,
  pinned to the newest Bullet revision that builds and repeats its own
  examples on this host (Bullet has no releases). A release carries its
  network inside the executable, read in place, so one file is shipped;
  an option still loads a file, and a build without a network file
  builds and plays the classical evaluation.
  *Result (2026-12-28; RAR-P88; zero games).* `src/eval/network.rs`
  evaluates a network from nothing in exact 64-bit integers (`d22aa42c`).
  The loader refuses, by name, every file that is not the architecture and
  width of the build. The option `EvalFile` loads a file; a build made with
  `RAROG_EVALFILE` holds one inside and takes its width from it; loading is
  a new game for every thread; without a network the classical evaluation
  plays, at the unchanged fingerprint 1,951,663. The trainer crate is
  `tools/trainer`, on Bullet at `ba82af5b`, the newest revision on the day,
  which builds here and repeats the expected losses of its three loss tests
  to six digits. `tools/netref.py` is the reference, written from the card
  apart from both. The conformance gates: the exported file's values stand
  within 1.02 of Bullet's own float evaluation on 1,250 positions, its
  weights rounded as the file's are, and swapped halves, a shifted output
  or a missing mirror break that; the trainer's input indices equal the
  reference's on all 1,000 cohort positions; one tracked network has every
  tensor perturbed; the engine gives the reference's integers for four
  networks on 275 positions, and follows a line down to a few men with each
  king on both halves; those vectors are the golden set for every later
  rewrite. A loaded network reaches every thread, at one and at four, with
  the pool built anew. The ledger's stage 2, a hand-set timing network
  evaluated from nothing, runs at −59.40% [−59.85, −58.95] nodes a second
  against the classical engine, on a tree of its own.
  *Its cost without a network:* the first form lost 1.14% [−1.51, −0.76].
  Both evaluations had been compiled into one function, whose stack frame
  needed a probe at every classical evaluation; F.3.1's first commits
  removed that, the cause found though not timed alone. The final build, F.3.1 and the soft node limit included,
  reads −0.41% [−0.83, +0.02] against F.1's form: a pass by the registered
  rule, on which this step closes, and no proof of no cost.
  *Where it departs from the card:* the file pads with zeros and not as
  Bullet does, so that a network has one form (6.4, corrected). An embedded
  network is parsed once at start-up and not read in place, as the
  maintainer's answer had it (12.3): in place without `unsafe` costs 12 to
  23 seconds of every compile of a build that holds a network. The
  maintainer accepted that cost on 2026-12-28.
  *Changed 2026-12-28, after the close* (`ef215fb9`): an embedded network is
  read in place, as the maintainer's answer had it. The compiler makes its
  layers from the file, a constant for each row, so a start parses and
  copies none of them, and there is no new `unsafe`. The change adds 4.3 seconds to a release
  compile with a network 1,024 wide (20.4 against 16.1 seconds, two compiles
  each), so about twice that to a PGO build, which compiles twice. The
  program holds the weights once. A file loaded by `EvalFile` is still
  parsed, into the same form. *Proof:* `bench 13` is 1,951,663 without a
  network and 2,355,669 with the timing network; `check_network 4` passes;
  and a test holds the constant to the same file loaded, run with a narrow, the
  timing and a dense network inside. The speed was not read again. The logs
  are in `local/analysis/artifacts/f4-embedded-network-2026-12-28/`.
- **F.3 Incremental and SIMD: same-net parity on every move type, tiers, pooled NPS attribution — `I2`, then `V`.** Same-net incremental parity
  on every move type, SIMD tiers (AVX2 and PEXT builds in F.3.1, ARM NEON
  in F.3.2), scalar
  reference retained, pooled-PGO NPS attribution. Priors against (H36,
  BAS-P26): slider tables compressed and expanded with `pdep` −0.98%
  [−1.19, −0.78] (the flat tables' hot lines stay in cache), `-mtune=znver3`
  −0.95%, FMA/F16C/MOVBE +0.02%.
  Triumviratus inputs (2026-11-03; TN-5, TN-7, TN-8, TD-15, TB-14, TB-15):
  incremental against refresh at every node (its `nnperft`); measured there: a
  refresh cache per bucket, a pawn-block refresh cache keyed by the pawn
  bitboards (+2.8%), the hybrid update on king moves (Stockfish `db98633b`,
  +3.4%), both perspectives in one dirty-list pass (+1.5%), first-layer
  neurons permuted at export over all input blocks so zero activations fall in
  skipped blocks (+1.6% to +2.5%, bit-identical; permuting only some blocks
  makes the net wrong, not slow), no feature opened and closed inside one
  capture, the network on large pages (+6.7% at 250 MB), an AVX-VNNI tier (+6%
  to +9%). Memory is the cost: 47% of last-level misses fell in the
  incremental update and 11% in refreshes; a split accumulator cost +12%
  cycles, and 8-bit weights quantised after training were slower. Whether the
  evaluation cache still pays once the TT stores the network's evaluation (12
  hits in 2.5M lookups there).
  *Moved here 2026-12-27 (maintainer decision; F.5 until then):* fast
  inference comes directly after the scalar network. Parity is proved on
  the networks F.2's conformance uses, and the tiers are timed on them,
  so the step needs no trained network and runs while F.4's pilot data
  is generated. Its contract starts from F.0's card: the stack, the lazy
  update and the refresh cache of section 3.3, the bounds of 6.1 that
  let a file take the 32-bit path, and the ledger's stages 3 and 4.
  *Rust 1.101 (2026-12-27, `analysis/rust_1.101_features_2026-12-27.md`):*
  `#[inline(always)]` is now allowed beside `#[target_feature]`, so small
  helpers can be forced inline into a kernel compiled for instructions above
  its tier's. It is of use only if such a kernel is picked at run time (the
  AVX-VNNI tier above is the candidate); a tier compiled whole for its CPU
  needs neither attribute.
    - **F.3.1 The first pass, on x64: all of F.3 but the NEON tier — `I2`, then `V`, DONE 2026-12-28.** F.3's
      text above is its contract, and from 2026-12-28 its packet,
      `analysis/f31_fast_inference_packet_2026-12-28.md` (reads: RAR-P88).
      *Result (2026-12-28; RAR-P88; zero games).* With a network in use the
      two sums are kept from move to move and rebuilt only when their king
      crosses the centre, through a cache of four entries a thread
      (`ef8e7cee`); the output is summed in blocks of 16-bit products
      (`6dca28d8`); the network's code stays out of the classical
      evaluation (`53311322`); `check_network` holds a build to its own
      evaluation from nothing (`0a4d88ef`); a feature that is never shipped
      measures the network's work in the classical tree (`32756aff`); and
      `cargo xtask build` refuses an `avx2` or `pext` build whose network
      loops lost their vector instructions (`e5624c63`). All of it is safe
      code, and the `unsafe` floor stands at 17. *Proof:* the tests of the
      packet's section 4; `check_network` with two networks on builds of all
      four x64 tiers without a profile and on a PGO `pext` build, 9,286,905
      positions each; and the timing network's `bench 13`, 2,355,669 at
      every stage and in every tier.
      *Measured,* nodes a second on game positions: the network engine runs
      at −11.37% [−11.56, −11.18] against the classical one on the tree of a
      trained but weak network; `avx2` −0.64% and `sse42` −23.34% against
      `pext`, the whole tiers' difference. Without a network the build of
      `53311322` reads −0.41% [−0.83, +0.02] against F.1's form, a pass by
      the rule and no proof of no cost; the later commits were not read
      against it. In the classical tree: 0.50 evaluations a node, 1.29 plies
      applied an evaluation, and 74.4 rebuilds a thousand evaluations, every
      one a king's crossing but the searches' roots.
      *Where it departs* from the card and the packet: the fast output is
      chosen by the width of the output weights and not by the file's 32-bit
      verdict; the ledger's stage 3 is the update with F.2's output; read I
      was narrowed to the output's sum, and its base changed, before it was
      taken; and the packet's −26% for the whole was not the product of its
      own centres.
      *What it leaves:* the rebuild rate stands above the packet's line of
      40, and a path for king moves is decided with F.7's king-bucket rung.
      Before F.9 it owes two items (*Holds*); the embedding has changed
      since (F.2).
      *Added 2026-12-28, after the close:* the output's sum is written with
      named 256-bit instructions in `avx2` and `pext` builds (`7e112b5a`),
      +5.19% [+4.77, +5.61] nodes a second for the network engine on the
      timing network's tree (RAR-P88, read I). It needs one `unsafe` block,
      so the floor is 18 (maintainer decision). The figures above were read
      without it.
    - **F.3.2 The ARM NEON tier: the network's kernels on ARM64, tested on the ARM machines — `I2`.** The
      first layer's update and the output's sum in NEON, proved by the same
      parity tests as the x64 tiers against the scalar reference, which
      stays. A sub-step of its own by maintainer decision 2026-12-27: the
      development machine cannot run it. It is written and tested on the
      maintainer's MacBook Air (Apple silicon) and Snapdragon laptop (Windows
      on ARM); CI's macOS job runs the tests on Apple silicon too. It closes
      before F.9, or the three ARM64 release files would run the network's
      scalar path.
- **F.4 Trainer hardening: a pipeline that repeats but for the GPU's rounding, checked against a reference recipe on a pilot slice, and the learning curve that sizes F.5 — `I2`, then `V`.** A pipeline
  whose data and order repeat exactly, two seeds per configuration, validation selects, frozen test
  reports once. It trains on a pilot slice generated to F.0's data contract
  (maintainer-run, hours), checks the recipe against a reference recipe
  there, and reads the learning curve (effective independent rows, label
  depth) that sizes F.5's corpus (H33; Basilisk's C.2.2 is the form). Its
  runs are judged by holdout loss; nets are first judged in games in F.6,
  once F.2's conformance and F.3's speed stand, and the judging lessons
  below apply there.
  Triumviratus inputs (2026-11-03; TD-1–TD-4, TD-7, TD-11, TD-12, TD-15).
  Check every recipe against a reference before paying for a run: its first
  net (no factoriser, λ 1.0 only, a stop on a flat validation loss while the
  rate was still 38% of its start) read −102, and −39 once fixed. Watch
  holdout loss at fixed λ=0 and λ=1, never the training loss at a moving λ: a
  λ cycle climbing back to 1.0 made its net imitate the labels while the
  result loss stopped where Elo flattened, and a fixed λ of 0.75 restored the
  gain. Register checkpoints with Elo targets (an early logarithmic fit
  predicted −32 at the plateau; −70 was measured). Judge checkpoints at
  `20+0.2` or longer against one fixed anchor (one net read −27 at 8+0.08 and
  −84 at 20+0.2; checkpoint-to-checkpoint gains summed to +71 where the direct
  gap closed by +28), never by a validation loss at a moving λ; the first
  epochs after a restart at a higher rate are recovery, not progress. A
  restart at a fifth of the peak rate moved a plateaued run, and the final net
  is the average of the last few epochs' weights (+3.8 ± 7.7, kept for its
  lower variance). The loader, not the GPU, was the limit (one feature thread
  per GPU starved it: 381k to 1.9M positions a second with more). Nets are
  compared in a sibling-free slot: one net read +0.8 at 75 concurrent games
  and +23.4 at 38.
  From a published proposal, argued and not measured (2026-11-30;
  `analysis/multihead_nnue_read_2026-11-30.md`): in late epochs, drop
  positions at random with a keep probability that falls with the label's
  size, 1 − s·(1 − 1/(1 + (cp/360)²)). It is a recipe arm only if this
  step's holdout loss, read by label band, shows the lopsided rows costing
  the central band; F.5 measures the stream's shape instead of assuming it.
  *From F.0's card (2026-12-27), sections 4.5 and 5:* three parts. First
  an engine part: a soft node limit, a new option beside `go nodes`, which
  stays the hard cap, so that a label is the exact score of a finished
  iteration (5.5); it changes nothing unless set. Then the tools:
  one that packs games, one that writes openings, and in the trainer crate
  `stream`, `holdout`, `check-rows` and a seeded reader; Bullet has no
  validation loss and no reproducible game loader, so these are Rarog's.
  Then the pilot, registered before the maintainer runs it; its first
  read is the output scale `K`. The reference recipe is Bullet's example
  for this shape. λ weighs the score throughout this document, and
  Bullet's result weight is 1 − λ.
  *Maintainer decisions 2026-12-27 (the card's section 12):* the pilot's
  first trainings use the classical head's labels, and what a released
  network's record says of its labels is decided before one ships. The
  620,000 self-play games of 2026-12-20 and 21 may shake the pipeline
  down before the pilot of record, whose labels come under the soft
  node limit. A start from weights trained on the classical
  evaluation's static values is an optional pilot arm. Later
  generations are F.8's: the best network plays and labels the next,
  each position's target mixing its search's score and its game's
  result.
  *2026-12-28:* the pilot is registered as RAR-M108 (soft 8,000, cap
  64,000, two books, chunks of 5,000 alternating) and starts that
  night, run by the agent under the maintainer's instruction.
  *2026-12-28:* a network of one pass on the old games' inexact labels,
  made to shake the pipeline down, read −114.8 ± 14.4 Elo against the
  classical engine at equal nodes: the chain works from end to end, and
  that network is weak (RAR-M109).
  *State (2026-12-28).* On the branch: the option `SoftNodeLimit`
  (`1387281f`), under which none of 1,000 searches ended on a window's
  bound where 621 did at a fixed 8,000 nodes (the table is in RAR-M108);
  `tools/datagen.py`'s soft limit (`df3ded7b`, `db974934`);
  `tools/pack_games.py` (`aa86373c`, `2c63f1d9`) and `tools/openings.py`
  (`7b505a83`); and in the trainer crate `stream`, `fit-scale`, a reader
  whose every pass is ordered from a seed, `train` and `holdout`, with
  `check_stream.py`, which works a corpus out again from its packs
  (`d5fc45ad`). The shake-down ran them on the 640,000 old games, 98.7% of
  whose plies ended at the node cap, so their labels cannot be exact. Its
  finding: loss against results on validation rows was lowest at the
  shortest training tried, 0.0645 after one pass, 0.0684 after 14 and
  0.0695 after 42, so the pilot's runs take few passes and frequent checkpoints, and
  validation chooses. *Running:*
  the pilot. *Left for the step:* the pilot's end; the corpus of record,
  its holdout built once; `K`'s read of record; the check against the
  reference recipe; the learning curve and its hours figure for F.5; and
  the arm with a target scaled by output, since outputs fit scales more
  than 15% from `K` on the old games and in the pilot's interim reads.
  *Later the same day* (`e7ea03b3`, `ff4e3bc0`): that arm exists,
  `--own-output-scales`, and needs no change to the engine or to the
  network's file; and a run's checkpoints are chosen on validation rows.
  Two runs on interim data, a proof of the wiring and not a result (17 of
  the pilot's chunks, 6.5 million rows;
  `local/analysis/artifacts/f4-pilot-interim-2026-12-28/interim-wiring-not-a-result/`),
  had their lowest held-out loss after half a pass and at one pass nearly
  the same, and rose from there. They also showed that held-out loss cannot
  decide between the two scalings, since each run reads better in the unit
  it was trained in. So those arms are compared in games, F.6's kind of
  read, which is not registered yet.
  *What repeats (2026-12-28; the title's "deterministic" changed by
  maintainer decision).* The weights' start, the stream's order and the
  reader's order of every pass come from the seed and repeat, held by the
  crate's tests. The trained weights do not: Bullet's own test, at a fixed
  order and seed, differed between two runs by up to 2.3e-7 after ten
  batches, and two runs of one seed here ended 2.4e-5 apart in held-out
  loss against results, about a tenth of the distance between two seeds.
  The cause is taken to be the order of the GPU's additions; it was not
  isolated.
  *What follows the pilot (agreed with the maintainer 2026-12-28).* First,
  one network trained on the pilot's exact labels by the shake-down's own
  recipe, one pass, and played under RAR-M109's conditions, so that the two
  networks differ chiefly in their labels: 400,000 pilot games give about
  31 million training rows at the interim rate, the old games gave 35. It
  comes before F.5's hours are spent. Then variations compared in games:
  the target scaled by output, and short runs of 1, 2 and 4 passes. Each is
  registered before it is played, and none is registered yet.
- **F.5 Data generation at scale: the corpus F.4's learning curve sizes, splits, manifests, hashes — `V`.** The corpus F.4's learning curve sizes, from the
  classical head under the adjudication-off profile, by-game splits,
  manifests, tablebase and hard-position cohorts; hashes frozen. Maintainer-run.
  The generator follows F.0's contract; node-limited play with soft and hard
  caps and inverse-use-count book sampling are the reference forms
  (`analysis/gyatso_read_2026-09-26.md`). 30–60M unique positions was the
  first guess (H33); F.4's curve replaces it before the maintainer spends
  the hours.
  Triumviratus inputs (2026-11-03; TD-9, TD-10), read for self-play. One label
  scale per run: data from successive heads is re-scored by one search before
  it is mixed, because two target distributions in one run train toward
  neither. Label strength over volume: its net trained on 5,000-node self-play
  alone ended −84 against the reference, and a second stage with stronger
  labels closed half the gap, so the node budget per label is sized by the
  learning curve, not by throughput. The stream's shape measured, not assumed:
  files drawn uniformly over-read small files; sampling by piece count feeds
  the endgame buckets a material key otherwise starves; early skipping soft
  rather than hard; the positions the search evaluates compared with the
  training stream bucket by bucket (on Triumviratus the search held 2–3.5×
  more unbalanced material pairs than its data). Game positions at every ply
  were the right source; book exits and endgame books were not.
  *From F.0's card (2026-12-27), section 5:* the generator is
  `tools/datagen.py` under the soft node limit, the game file is packed by
  its own tool and proved against it, and the holdout is built
  once for the corpus. Openings come from both sources, Rarog's own random
  ones and positions sampled from human games, the shares in the manifest,
  and no ceiling of machine time is set yet: F.4's curve brings an hours
  figure (maintainer decisions 2026-12-27). The second book's source is
  the maintainer's to name. Lesson 4's instrument does not exist yet: a
  `diag` count of the evaluations the search asks for, by the number of
  men, is this step's to add.
  *Maintainer decisions 2026-12-27 (the card's sections 5.4 and 12):*
  the sampled openings come from the game collections behind the texel
  corpus's position store, the maintainer's own games, ICCF
  correspondence games and a large database of over-the-board games;
  the openings tool samples the PGNs, which keeps each game's identity,
  and books made from them stay untracked. Positions from Rarog's
  earlier games, those against other engines included, may enter a
  corpus as positions, as positions from human games do: each is
  scored again by one Rarog search, and another engine's score is never
  a label. Nor is the result of a game another engine played in: such a
  position is a start for Rarog's own play (the phase's rule, and the
  card's section 12 for the precedent read).
    - **F.5.1 Classical refit on search-visited data: the frozen HCE's whole surface refitted on F.5's dataset, gated as an evaluation change; the classical line's release if it wins — `V`.** The
      lever Phase C's review left (`analysis/phase_c_review_2026-10-19.md`,
      question 3; added 2026-10-22 by maintainer decision): the same-search
      meter's remaining 99 Elo (RAR-O07) is not in the families, which read
      at static parity with the donor on played positions (RAR-E70), but in
      how the evaluation scores the positions the search visits. F.5's data
      is those positions with deep labels, and `tools/texel` (C.2's
      protocol) reads it at no new instrument cost. The whole surface, E.4's
      king unit included, is refitted on F.5's data, screened statically on
      `hce-v4-tb`'s held-out rows and the frozen test, then gated by
      PROCESS's *Evaluation change under a fitted search* against the
      strongest classical release, with RAR-O07's meter re-read at the
      close. Prediction and band frozen at the registration; a fit that
      loses the screen or the gate closes `NO_CHANGE` and ends the classical
      programme, a win is released as the classical line's next version
      and becomes the reference of this phase's rule.
      Before the fit (added 2026-11-02, `analysis/basilisk_crosscheck_2026-11-02.md` §E):
      `tools/texel-tuner` was ported from Basilisk, whose audit found five
      tuner defects; check each here by reading: Adam with no convergence
      criterion (travel bounded by learning rate × epochs); a bake that
      writes every differing slot with no provenance or completeness
      check (a stale dump reverted 42 members in Basilisk's dry run);
      hidden clamps outside any manifest; a linear stage that can break
      `safety_table`'s monotonicity, after which a later `clamp` has
      `lo > hi`; a coverage audit that credits a dead term. Also (H34, H35):
      `fit_k`'s ternary search stops silently at its [0.5, 2.5] bounds
      (`tools/texel-tuner/src/main.rs:1046-1060`), which deep labels can
      reach; and the passer's rank is carried by about seven collinear
      coordinates (the pawn PST, `passed_mg/eg`, the per-rank supported
      bonus and the four stop/path terms, some fitted near zero or
      negative), a collinear class for the fit's manifest.
      Also (2026-11-03, TE-1 in `analysis/triumviratus_review_2026-11-03.md`):
      Triumviratus's concept residual regression (a shallow score against a
      deep one, about thirty concepts regressed with score, material and piece
      count held fixed, |t| > 3 a signal) as a static screen on F.5's
      positions before the fit.
      *From D.7.11 (2026-11-20):* as an evaluation change it runs
      PROCESS's margin block on the kernel's seeds, `LazyMargin` in it.
      If E.4 did not change the evaluation, this is that constant's
      first refit on the kernel.
      *From Phase E's re-ordering (2026-12-03):* if E.4.4 lands, the
      surface is the rebuilt evaluation's and its king terms are the
      donor's (E.4.4.1). E.9 asks the fitting question first, on games
      the rebuilt evaluation played: this step starts from E.9.1's
      admitted objective and E.9.2's checks. E.9 closing `NO_CHANGE` is
      a prior against this step and not its verdict, since F.5's labels
      are deeper.
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F5): a
      candidate structure for this refit, piece-square tables priced
      by the bucket of each king (23 each, piece values bucketed too),
      the largest evaluation gain of the engine that has it (+38.7
      for the enemy king's buckets, from a base without them). It is
      close to a linear network and needs F.5's volume of data, so it
      is placed here and not in Phase E. E.9's joint fit (F1), if
      admitted there, is this step's method too.
- **F.6 The first nets and the search re-fit: baseline nets judged against one fixed anchor, then the search refitted to the network — `V`.** Baseline
  nets first: two seeds per configuration on F.5's corpus, validation
  selects, the frozen test reports once, and each net is judged against
  one fixed anchor in a sibling-free slot, at the controls this phase
  names since 2026-12-27 (F.4's lessons). Then the search: score scale, correction
  histories, margins, qsearch and SEE thresholds re-fitted on the new
  evaluator (C.10's protocol). The printed score's scale is fitted here
  too, per network, so that a stated score reads as a stated chance to win
  (D.3.9's normalisation card, closed `NO_CHANGE` 2026-11-04 for this
  phase; the formatter is `uci::info::format_score`).
  *From D.7 (2026-11-19, `analysis/d7_audit_2026-11-19.md`):* D.7.12
  calibrates the printed score for the hand-crafted evaluation with the
  same model, so this step refits it and does not build it. The search's
  scale lives in the kernel's wrapper: its two coordinates are fitted
  first and alone on a new network, before the joint fit (on the HCE they
  were 44% of the first fit's gain, RAR-S129). Training targets record
  the kernel's score with the calibration in force, never the printed one.
  Triumviratus inputs, to settle before this tune's registration (2026-11-03;
  TD-8, TM-3, TM-5, TM-8, the review's check 15). The scale per piece-count
  bucket recalibrated for each net by games (matching the raw ratio to the
  previous net lost), the scale-dependent margins retuned on the final net
  (+8.6 there), blend constants inherited from another net tuned on this one
  (+3.75). A lever bakes only when its net move is at least 2.5 times the
  random-walk expectation (with 37 levers about 11 look monotone by chance).
  Start ± 2.25c clear of a formula's change of nature (at c₀ this fails for 43
  of RAR-S104's 82 coordinates). Tree size centred by a fixed-position node
  sweep before the SPSA. A tune taken at the control it is used at. The method
  changes are the maintainer's decision.
  *From D.7.11 (2026-11-20; `analysis/d711_fit_2026-11-20.md`, What
  stays unfitted):* this is the next fit of the kernel's whole seed
  table, and it settles what D.7.11 left.
  - The sixteen whole-unit seeds (depths, counts and
    `see_noisy_square`) are owed a fit here: each read as a categorical
    step, or given a finer unit first. A perturbation of whole units on
    a seed of 3 to 7 is not repeated. The first fit found real
    gradients on three (`singular_depth` z +3.54).
  - The units stay held: three history limits and the pawn's exchange
    value scale with families the surface holds.
  - Rule 7c's shape is asked first whether 60 games an iteration serve
    it: the slots were busy 79.3% of an iteration at 30 and would be
    86.9% at 60, 10% more games an hour. Proven on a smoke before the
    registration.
  - `LazyMargin` has no successor on a network; with the HCE it is
    refitted by PROCESS's margin block (E.4, F.5.1).
  *From D.9.3 (2026-11-26; `analysis/d9_tablebase_policy_2026-11-25.md`,
  D.9.3's close verified):* the endgame and promotion search explosion,
  which both donors share in kind, has one tested lever: the correction's
  reach into depth. Removing its size from the LMR, full-depth and
  singular rules ends every stalled read at `bench 13` −36% and blinds
  one root; the tables' limits at half (`KCorrKeyedMax`, `KCorrContMax`)
  move `bench 13` by −9.8% and finish five of six stalled reads, the four
  depth weights at half (`KLmrCorrection`, `KFdsCorrection`,
  `KDoubleCorrection`, `KTripleCorrection`) by −20.2% and five, both by
  −28.1% and six. Those six reads were chosen because they stall and
  rank nothing: an arm is read on D.9.2's 48 roots in both arms before
  it is believed. Untested candidates beside it: a decisive guard in
  `correction_update`, a move-count term in LMR's base, ply-relative
  extension budgets (clamping every extender past `2 · root_depth`
  removed the deep tail and left the stalls) and in-check move-loop
  pruning. Read and not a lever: `AspMaxFails`. Evaluate before the
  surface freezes so any adopted change is fitted inside the re-fit; if
  the explosion ends on D.9.2's 48 roots, D.9.2's registered
  probe-after-TT-cutoff read reopens unchanged.
  *From D.19 (2026-12-03; RAR-R41 and its review):* the same explosion
  without tables. Bench position 15
  (`8/8/p1p5/1p5p/1P5P/P1P5/8/K1k5 w - - 0 1`) joins the roots: at
  four threads `go depth 13` stalls in 4 and 5 of 30 fresh processes,
  and one thread spends a `60+0.6` move's hard limit on depth 18. Two
  more untested candidates, both Stockfish 19's and both on the
  singular search: skipped for a shuffling move, and skipped under
  `seekMate`. Read and not shown to work on this root: no singular
  search past twice the depth (1 stall of 30 against 9 of 60). The
  line bound at four times the depth ends the stall at depth 13 (0
  of 30) at a `bench 13` cost of −4.7%, not split by position.
  *From E.4.4.3 (2026-12-04; RAR-P75):* the same tail on the port of
  `sf_11`'s evaluation, no cause shown by an intervention. At depth 14
  king and rook against king (`6K1/8/5k2/8/8/8/4R3/8 b - - 0 56`) is 12.5
  times the old evaluation's tree and `7R/6P1/5n2/6kP/8/8/1b2KP2/8 w - - 7 59`
  26.3 times; bench position 15 is 831,333 nodes at depth 13, 4.1 times.
  *Read 2026-12-20 (RAR-E80):* the tail costs at most 0.93 Elo in the
  port's own games, so it stays here.
- **F.7 Architecture ladder: output buckets, king buckets, relation/threat inputs; one axis at a time — `R3` with `I2`/`V` sub-steps.** Output buckets,
  king buckets with mirroring, then relation and threat inputs, one axis
  at a time (Stockfish's threat inputs the reference; an AGPL engine's are
  ideas only, never its index construction or layouts, PROCESS); each net gated against the previous.
  Triumviratus inputs (2026-11-03; TN-1–TN-6, TE-2, TD-6, TD-13, TD-16). The
  rungs it climbed and what each bought: threat inputs over plain
  king-relative inputs (+50 for the engine), a pawn-pair block grafted at zero
  (+18), a passed-pawn block trained alone on the frozen base (+7 in four
  epochs), the whole net retrained from scratch on one label scale (+23); then
  saturation, where more epochs, an annealing tail and fine-tunes all read
  zero and only capacity paid: input-layer experts by total material as a
  shared base plus zero-started deltas (about +15, at −7.5% NPS), and per-side
  experts by the opponent's non-pawn material with int8 king-relative weights
  and a cached pawn-king subnetwork (+10.3 ± 4.3 at fixed nodes). Bucket keys
  chosen by measurement: its net's own regimes followed material × queens
  (normalised mutual information 0.43). The zero-initialised graft as the
  cheap screen, with its limit: frozen later layers may not use the new
  information, and a block started from existing rows needs a lower rate.
  Negative priors: averaging two experts near a band edge (−24 at time), a
  split accumulator, weights quantised after training, the root's expert fixed
  for the search (−27.7). Unmeasured proposals: overlapping material bands,
  shared and private first-layer lanes per expert. Each step as CPU gates,
  proxy trainings each judged by an SPRT, then one full run.
  *From F.3.1 (2026-12-28; RAR-P88):* with the first network's mirror, 74.4
  of a thousand evaluations in the classical tree rebuild a perspective's
  sums, every one but the searches' roots because its king crossed between
  the d and e files, by the implementer's reading mostly in endgames. A path that updates the sums
  across a crossing is estimated, not measured, at no more than about 2% of
  a node. Where the mirror's boundary lies, and whether such a path is
  built, are decided with the king-bucket rung (maintainer direction
  2026-12-28).
    - **F.7.1 Two-timescale evaluator: a slow network sets the fast evaluator's later-layer weights; an optional rung beside the ladder — `R3`.** An
      optional research rung, added 2026-11-23 by maintainer decision: an
      alternative approach to test, not a replacement for F.7's ladder and
      not a condition of F.9. State `RESEARCH`; nothing is built until the
      zero-game screen below passes. *Mechanism.* Output buckets choose one
      of a few fixed sub-networks from a piece count. Here a deeper network
      reads the slowly varying part of the position (pawn structure,
      material, king placement) and outputs the weights or scales of the
      fast evaluator's later layers, so the depth an evaluator cannot afford
      at every node is paid once and shared across the tree. Two forms:
      keyed by a pawn-structure and material key and cached, which keeps the
      evaluation a function of the position; or computed once at the search
      root, which allows a far larger slow network but makes the evaluation
      depend on the root. A third leg, the last layer trained by gradient
      during the search, generalises `search/correction.rs` and waits on the
      first two. *Evidence and priors.* A prior-art search on 2026-11-23
      found close relatives only and no engine or paper doing either form
      (notes in `local/analysis/artifacts/two-timescale-eval-2026-11-23/`; Discord,
      Fishtest's test names and the shogi and xiangqi repositories were not
      searched, so this is "not found", not "untried"). Relatives: output
      buckets, Stockfish's dual net (retired in Stockfish 19), Ethereal's
      pawn-king network, and F.7's own Triumviratus rungs, the material-keyed
      experts and the cached pawn-king subnetwork. Against: the root's expert
      fixed for the search read −27.7 there, which is the root form in its
      crudest shape; a Stockfish developer reports that pawn-king add-ons
      have always failed in Stockfish; correction history's gain at the top
      is small. The leaf already sees the whole board, so the slow network
      adds capacity, not information. *Interactions.* It competes with
      output buckets and material experts for the same signal and is judged
      against a net that already has them; the root form changes stored
      evaluations between moves and so touches every consumer of a table
      score; a cache miss costs NPS, which F.3's pooled attribution prices.
      *Invariants.* Integer-exact conformance with the trainer (F.2); the
      cached form reproduces the uncached value on every position; own data
      only. *Falsifier, zero games.* Once F.4 and F.5 give a trainer and a
      corpus, train the F.7 net of the day and the same net with the cached
      conditioning on identical data and compare held-out loss. Stop rule:
      if the gain is not clearly larger than the output-bucket rung's own
      gain on the same split, close `NO_CHANGE` with no engine code written.
      A pass earns one registered SPRT against the same net without it, by
      F.7's rule; the root form is considered only after the cached form
      passes. Loss is not Elo: the screen can refuse, only the gate accepts.
      The prediction and the screen's threshold are frozen at that
      registration.
    - **F.7.2 A quiet/noisy head on the shared accumulator: a probe, a training target or a search signal; an optional rung beside the ladder — `R2`.** An
      optional research rung, added 2026-11-30 at the maintainer's request
      from a published proposal (`analysis/multihead_nnue_read_2026-11-30.md`):
      not a condition of F.9. State `RESEARCH`; nothing is built until a
      screen below passes. *The proposal.* A 512 → 16 → 1 head on a frozen
      first layer, trained by cross-entropy to say whether a depth-4
      search gains 50 cp or more, and a quiescence that returns the stand
      pat at once, before any capture, when the head says quiet. Its
      evidence is "99%+" accuracy on a set rebalanced to 50-50 from about
      17% noisy, with no confusion matrix, game, NPS or search read, and
      its data are Stockfish evaluations of Lichess positions, which this
      phase's rule excludes. *Mechanism, three forms in order of risk.*
      (a) A probe: what the first layer already encodes about the side to
      move's tactical gain, read as a classifier. (b) A training target:
      the head trained with the value and dropped at inference, so it can
      shape the first layer at no cost in play; KataGo's auxiliary
      targets are the precedent in kind. (c) A search signal: the hard
      gate, or a soft input to the quiescence SEE threshold or the
      futility margins, after Stockfish 19's `nnueComplexity` (two
      outputs' disagreement scaling the optimism; the read gives the
      lines). *Evidence and priors.* No engine or paper with such a head
      was found on 2026-11-30 ("not found", not "untried"). Against:
      Triumviratus's policy network inside alpha-beta, a static verdict
      that lost to what the search adapts (F.0); a first layer that holds
      most of the net's capacity, which a second target competes for;
      threat inputs (F.7), which may already show the stand pat what the
      head would; and training on non-quiet positions, recalled as about
      100 Elo worse for Stockfish's nets (a forum recollection), which
      form (b) must not do to the value: its loss stays masked to the
      quiet positions. The gate matters only below beta, since Rarog's
      quiescence returns before generating a move at or above it
      (the compact kernel's `quiescence.rs:83-86`), so its saving and its
      errors fall on one population. *Interactions.* The quiescence SEE
      threshold, which already reads alpha − eval, the correction and the
      history (`rules::q_see_threshold`); razoring, reverse futility and
      futility, which leave to quiescence what they skip; the TT, which
      stores quiescence's scores. Form (c) is fitted inside F.6's re-fit,
      never on a surface fitted without it. *Invariants.* Integer-exact
      conformance for the head as for the value (F.2); a position in
      check is never gated; own data only, labels from Rarog's own search
      on F.5's positions (F.0 keeps the noisy ones). *Falsifiers, zero
      games, in this order.* (a) On positions quiescence visits, taken
      from the engine and not from the training stream, the probe's
      confusion matrix at the gating threshold beside that of the verdict
      Rarog computes there (whether a noisy move clears the SEE
      threshold). (c) Before any build, the `probes` and `pricing` builds
      bound the quiescence work at nodes below beta whose noisy moves
      gain nothing, priced at PROCESS's rate of roughly 2 Elo per 1% NPS;
      if the head is no more accurate than the SEE verdict and that bound
      is small against the error its false quiets carry, close (c)
      `NO_CHANGE`. (b) Two seeds of the F.7 net of the day with and
      without the target on identical data and order (F.4); a value
      holdout no better than the seed spread closes (b). Loss refuses and
      only a registered SPRT accepts; thresholds and predictions are
      frozen at that registration. *Zugzwang*, which the proposal's post
      asks about and the article does not claim: count first, on F.5's
      positions and `tests/zugzwang.rs`, the null-move cutoffs past the
      material floor (`nmp_gate`) that a search without the null move
      overturns. A head is considered only if that count is material, and
      with positives that rare its precision is the first question.
- **F.8 Data frontier: on-policy refresh, deduplication, hard-position mining — `V`.** On-policy refresh with the strongest net,
  deduplication, hard-position mining; repeat while a cycle accepts.
  Triumviratus inputs (2026-11-03; TD-5, TD-6, TD-14). A refresh adds new
  information, not more of the old: more epochs on data of the same family
  moved a converged net by 1% in scale and 0 Elo, per-expert fine-tunes +0.7,
  and a stream filtered to passed-pawn positions added nothing to a converged
  block. Its one refine with its own self-play (6.5% of the mix, listed ten
  times) rode with new data and a new block, +18 together, so its own share is
  unknown. Hard examples (positions lost, or where a deep search contradicts
  the static score) need a dedicated generation at scale. Each refresh is
  gated against the previous net on the fixed anchor.
- **F.9 NNUE release, 3.0.0: beat the classical release at STC, LTC and 4T; platform matrix — `M`/`V`.** Beat the classical release at STC, LTC
  and 4T; platform matrix; publish. Whether releases then take whole numbers
  (`Rarog 3`, `Rarog 3.1`) is still to be discussed.
  *Maintainer decision 2026-12-27:* the README and the release notes state
  the phase's data rule in a sentence: the network is trained on Rarog's
  own games alone, never on another engine's data.
- **F.10 CCRL top-100 gate — `V`.** Submit; the list decides. Shortfall
  measured against the pool and fed back into F.7/F.8. The runner's
  period-clock mode, for a list's `movestogo` controls, waits for this step
  (E.18.2).

## Phase G — Scaling, platforms and the top 50

- **G.1 High-thread and NUMA: 8/16/32T, TT and net placement, large pages, affinity policy — `R2`, then `I2`.** 8/16/32T scaling, TT and
  net placement, large pages, thread affinity policy.
  Triumviratus inputs (TB-13, TP-6, and TP-4's SMP levers, since D.2 closed
  with RAR-M83 NOT DEFICIENT; `analysis/triumviratus_review_2026-11-03.md`
  §6, §8): search state on
  large pages beyond the TT, NUMA placement with one network and one history
  set per node, and its SMP levers.
  From D.2 (RAR-M82, 2026-11-03): whether the engine should place its own
  threads waits on how CCRL's testers place a multi-thread engine. In a slot
  of one logical CPU per physical core Rarog's four threads keep 4.03 times
  one; hard affinity inside an engine fights the tester's mask, and no donor
  sets it.
  *The thread spreads are owed a fit, on evidence* (from D.7.11,
  2026-11-20). `lmr_spread_thread` (27) and `fds_spread_thread` (26) are
  the donor's values. They multiply the thread index, so nothing at one
  thread reads them and no fit has held them. A four-thread tune plays
  about a fifth of the one-thread games an hour (three games at a time),
  so it is registered only if D.13's or D.14's four-thread reads, or
  RAR-M83's measure repeated on the adopted kernel, show a scaling
  deficit to chase: then these two coordinates, at four threads with the
  explicit placement (RAR-M82).
- **G.2 Platform and product: Chess960 on demand and distributed testing — `I1`.** Chess960 on demand, and distributed
  testing when typical gains reach 1–3 Elo. The universal x86-64 binary
  was G.2's until 2026-11-04, when the maintainer moved it to E.3.3
  (`analysis/universal_binary_2026-09.md`). Basilisk's statically linked
  Linux asset (H4) is E.3.3's too since 2026-11-04 (RAR-P57).
  Triumviratus inputs (TB-9, TB-14, TA-1, TA-3;
  `analysis/triumviratus_review_2026-11-03.md` §6, §13): its Chess960 contract
  and FRC perft suite, per-variant profiles merged into one universal build,
  an analysis build compiled as a second search copy, and strength levels
  calibrated in games.
- **G.3 Frontier: larger nets, data scaling, LTC search fit; CCRL top-50 gate — `R3`.** Larger nets, data scaling, search fit at LTC; the
  top-50 gate is the CCRL list again.
  Triumviratus inputs (TS-2, TS-19, TM-5;
  `analysis/triumviratus_review_2026-11-03.md` §5, §9): Stockfish's tree at
  depth 12 and more reduces nearly twice as much as Triumviratus's, and no
  single transplant shortened it; depth-dependent levers need a long-control
  fit, since short-control tunes never see depth beyond 15; its low-depth
  hash-move extension, which Rarog shares, lost at 40+0.4.
  *From D.7.11 (2026-11-20):* every fit so far ran at `3+0.03`. RAR-S134
  read the kernel's gain whole at `10+0.1` (1.02 of the `3+0.03` Elo), so
  no long-control refit is owed on that evidence. What a short control
  cannot fit is named, and is this step's first surface: the depth
  thresholds that act near its horizon (`fp_depth` 14, `bnfp_depth` 11,
  `nmp_verify_depth` 17, against a mean depth of 16.3 at `3+0.03` and
  20.2 at `10+0.1`), and the clock's floors (H.3).

## Phase H — Refinements after the big gains

**Rule** (maintainer, 2026-11-03, stated for Basilisk and applied here;
`analysis/triumviratus_review_2026-11-03.md` §2): "I do not wish to chase 5
Elo if we are 400 Elo behind." A mechanism measured elsewhere at about +5 Elo
or less waits here until the network has replaced the classical evaluation
(F.9) and the larger gains (F.7, F.8, G.3) are exhausted. An item that belongs
to a defect a leaf already repairs, or that is a form a leaf must choose
anyway, stays with that leaf. Instruments, correctness checks and
measurement-integrity reads are never small gains: they go to the leaf that
consumes them. Every item here is a prior, never acceptance: it enters at
`RESEARCH`, crosses `READY_FOR_IMPLEMENTATION` only on a local screen, and is
gated as `docs/rules/gating.md` requires, clustered where it shares a signal (rule
3). The step numbers H.1–H.6 are unrelated to the Basilisk cross-check's item
labels H1–H45.

- **H.1 Triage: every deferred small gain re-ranked on the network head — `R2`.**
  Opens when F.10 and G.3 have closed, or earlier by maintainer decision once
  two consecutive programme steps have each read under +5 Elo (the trigger
  Basilisk set). Re-ranks everything below against the then-current head and
  its profile: drops what the network made moot (TS-12 without input experts,
  TT-10's expert rules), groups what shares a signal into clusters, and orders
  by local activation, not by the donor's Elo; the order is registered before
  any game. With it, the ablation of features accepted on weak evidence, each
  by a simplification bracket (Triumviratus freed two that way). Sources:
  `analysis/triumviratus_review_2026-11-03.md` §14, and the engine review's
  and the Basilisk cross-check's low-priority items in H.2; later reviews
  add their own.
  *From Phase E's re-plan (2026-12-04,*
  `analysis/e_replan_2026-12-04.md`*):* RAR-E75's two families without
  evidence, a rook on the seventh in the endgame and several pieces
  attacked at once, are on this list (from E.8). *From E.9.4's close
  (2026-12-21):* the relational families (the pawn pairs, queenless
  mobility, the king's flank as counts, the man ahead of a passed pawn)
  are on this list with their fitted tables
  (`local/tools/results/rar-e86-fit/`), under RAR-E86's retry trigger.
- **H.2 Search refinements — `R2` cards, then `I2`/`V`.**
  Each item alone against the head on one binary, its SPRT run to a decision
  with no early stop on a lean (Triumviratus's stopped leans added up to
  nothing, TM-4); levers that tune together enter one SPSA instead.
  Triumviratus's single search gains, each measured on a Stockfish-19-shaped
  search with material experts: causal reduction (TS-3, +4.27 ± 4.13); the TT
  cutoff value damped toward beta (TS-4, +2.2); HistGrad (TS-5, +0.9); a
  discovered-check ordering bonus (TS-6, +0.8); the null-move non-pawn floor
  as a fit of `NmpMinNonPawnPieces` (TS-9, +1.3); passer pushes reduced less
  and never pruned with little material (TS-10, +4.4 ± 6.8); a continuation
  correction six plies back (TS-11, −0.8 alone; RAR-X04 is the local caution);
  corrections and margins per expert if F.7 adopts input experts (TS-12); a
  minor each with no king in a corner as a search draw (the review's check 8,
  +1.1). Chess-knowledge ordering terms only as SPSA coordinates beside the
  histories they compete with (TS-7: flat at hand values there, and removing
  them gained +4.21 on its next net). TS-8's continuous improvement in the
  move count is Rarog's form already.
  From the engine review and the Basilisk cross-check, moved here on
  2026-11-05 under this phase's rule (each was D.6's, and its own record
  ranked it low; HISTORY's number map):
  *The engine review's low-value notes* (D.6.14): PV-node `force` and the
  mid-loop `Lower` store (NODE-7, TT-10: a counter of refused PV stores
  first; `force` is case 2); the parent reward and history updates inside
  exclusion searches (NODE-10: shared with the donor; a counter, then case 3
  only above 5% of rewards); quiet history captured at list generation rather
  than per move (NODE-12: nothing unless D.6.6 lands); the non-pawn
  correction key without kings and a fifty-move bucket in the TT key
  (BOARD-9: R2 only). For BOARD-9 (2026-11-03, TS-18b in
  `analysis/triumviratus_review_2026-11-03.md`): on an evaluation that
  already fades with the clock, as Rarog's does (`eval_rule50_damping`),
  Stockfish 19's fifty-move bands in the TT key read −3.7 in Triumviratus,
  and fading the correction with the counter −2.7.
  Basilisk's paired reads (BAS-S59, BAS-S60, 2026-11-13): kings in the
  non-pawn key +11.6 ± 9.3 alone, undecided together with razoring
  (+2.2 ± 4.2 over 10,000 games); the fifty-move key −4.5 ± 8.4; neither
  adopted.
  *Stockfish 19 mechanisms Basilisk adopted that Rarog lacks* (D.6.18; §C
  of the cross-check): upcoming-repetition detection (cuckoo; Basilisk found
  it must act as a cutoff at the draw window, not a draw score); seekMate
  (with a root score of 2000 or more from depth 16, RFP is capped at depth 6
  and singular extensions are off); quiet pruning and IIR gated on the
  previous PV; the TT bound-mismatch penalty. Basilisk's donor is Stockfish
  19 and Rarog's is Reckless, so its result is a prior only. Research cards,
  low priority; none crosses `READY_FOR_IMPLEMENTATION` without its mechanism
  shown active here. Basilisk also measured its check extension at −22 Elo at
  `3+0.03` and −5.4 ± 8.6 at `10+0.1`; Rarog has none. Basilisk's game reads
  since (H22): the upcoming-repetition test off 0.0 ± 9.3, so its priority
  falls; quiet pruning at PV nodes off the previous PV read +5.9 ± 9.9 with
  it off, and Rarog prunes quiets at every PV node as Reckless does, so the
  previous-PV gate would be a restriction; seekMate's depth is steep (depth
  16 grew bench 10.7×, depth 8 3.8M), its Elo unread. Also absent here and in
  PLAN: Stockfish 19's shuffling gate on singular extensions and non-zero
  history fills (Basilisk's fills read −0.5, null). Triumviratus input,
  2026-11-03 (`analysis/triumviratus_review_2026-11-03.md` §4 item 2, TS-16,
  TS-17). The upcoming-repetition detection takes Stockfish 19's filter: a
  cycle counts only when the opponent's key changes inside the window cancel.
  Adding the filter to a port without it read +5.62 ± 4.47 over 6,500.
  Negative or null priors: linear razoring at all-nodes −2.32 ± 2.52; a null
  threshold after sibling null fail-highs +0.46; clean singular-verification
  nodes, a return to the root counted as a draw, the move count restored
  after the singular search (Reckless-derived) and no null move under a hash
  upper bound, each about ±0.5.
  *Root and in-check reductions never read apart* (D.6.19; H23): LMR is
  gated `!NODE::ROOT && !in_check` (`node.rs:1759`, pinned by
  `lmr_never_reduces_at_the_root_or_in_check`); RAR-S74(e) read the two cases
  bundled in one switch at −3.8 ± 9.6; Reckless reduces in both; Basilisk's
  in-check selectivity read about +8 from unpaired runs (BAS-S41 items 1–2).
  `R2`, low: two counters, then one switch each.
- **H.3 Time-management refinements — `R2`, then `I2`/`V`.**
  First the loss table by cell (TT-1) on the network head's own games:
  `tools/diag/loss_table.py` (D.4.5) with the design of
  `analysis/loss_table_card_2026-11-05.md`, registered afresh with its own
  predictions and its smoke timed at the run's worker count. It ranks the
  levers that follow: the surprise rule
  (TT-7, +6.2 ± 6.8 at 40+0.4); less time when behind on the clock (TT-8);
  time in defence and early saving (TT-9, +7.3 ± 7.1 at 40+0.4 together); a
  moves-left horizon fitted on Rarog's games (TT-6); the smaller rules
  (TT-10). Each lever is read at the control it acts at, against an external
  engine (TT-3); TT-5 holds the negatives. D.1's record and retry triggers
  stay the base.
  *From D.9.3 (2026-11-26; `analysis/d9_tablebase_policy_2026-11-25.md`,
  D.9.3's close verified):* a search that does not return costs the hard
  bound, `HARD_SCALE` 0.7281 of the clock, one of the unfitted constants
  below. Without tables about 0.09% to 0.10% of the kernel's searches at
  `3+0.03` spend 65% or more of the clock (an upper estimate, any cause),
  nearly all with under a second left; with tables nothing is measured
  (corrected 2026-11-27: "until D.9.4" removed, since D.9.4's read starts
  inside the tables, where D.9.3's stall cannot occur). The bound's size
  is this step's to fit; D.9.3 changed
  nothing.
  *From D.22 (2026-12-02; RAR-R40):* Stockfish's growth of the cyclic
  share with the game's ply, which Basilisk runs and the one difference
  left between its `movestogo` budget and Rarog's, is a prior here, not
  a step. RAR-R40 read no loss for Rarog at `40/3` against the field
  (Δ +7.5; −4.0 without Berserk, a check asked after the read), and
  Basilisk's Δ less Rarog's, +7.2 (95% −7.6 to +22.3; +14.2 without
  Berserk, −2.5 to +31.7), does not show that Basilisk's clock does
  better, the engines differing in more than their clocks. Read here at
  a cyclic control against an external engine, never as a return to the
  even share (RAR-R37), or earlier when its trigger fires (EXPERIMENTS,
  *Open retry map*).
  *The clock's constants are owed a fit* (from D.7.11, 2026-11-20;
  `analysis/d711_fit_2026-11-20.md`, section 1). Since D.7.9.1 the clock
  is Reckless's, and nothing in it was fitted on Rarog: the fifteen
  soft-limit constants (`TmNodesBase` to `TmChangesScale`), the budget's
  seven (`time.rs`, `TIME_OVERHEAD_MS` to `CYCLIC_HARD_SCALE`) and the
  fail-high stop's multiple. D.7.11 held them out of the `3+0.03` search
  fit. *Since 2026-11-23* they are AGPL constants that D.11.3
  resolves, and a fit seeded from them is still a port (PROCESS), so
  this fit follows D.11.3's treatment. The fit opens here, or earlier if D.7.13's `10+0.1` companion
  reads below its `3+0.03` reading by more than their combined
  intervals, or a rated control's games show a factor at one end on more
  than 90% of iterations. What its card starts from:
  - *Its own registration at `10+0.1` or longer, never inside a search
    fit.* The factors' population moves with the control: at the
    stopping iteration the product of the five mean factors is 1.66 at
    `3000+30` and 1.33 at `10000+100`, and 31% of sides live under
    100 ms at `3+0.03`, none at `10+0.1`. A tune there plays about 1,300
    games an hour, some 45 hours to a first checkpoint.
  - *The coordinates active at that control,* read again there by
    `tools/diag/tm_activation.py`. At `3+0.03` the three floors never
    bind; `TmPvFloor` binds on 2.1% of iterations at `10+0.1`.
  - *One scale, not six.* The four bases and the trend's two clamps
    each scale the same product, and Rarog's one clock fit (RAR-R15)
    found its only gradient on the scale.
  - *The trend factor's form is asked first.* On Rarog it is a switch:
    at a clamp on 79% of moves, its band 5.7 units wide against a
    median move-to-move change of 11. Fitting its slope fits a form
    that may not be the right one here.
  - *No fixed fault limit* (PROCESS, *SPSA go/no-go*, item 11): the
    clock's lowest forfeit slack is 54 ms, and an arm that spends more
    lives there longer.
- **H.4 Throughput at an identical tree on the network head — `R2`, then `I1`/`V`.**
  C.12's speed pass is closed and F.3 covers the network's inference. On the
  network head's profile, Triumviratus's board, SEE, picker, prefetch and
  build-layout leads (TB-4 to TB-8, TB-12, TB-14's layout flags; TB-16's
  negatives; its stack probes, TB-11, are D.8.19's) are read where the
  profile shows their cost, each with exact fingerprint and pooled-PGO NPS.
  The board's leads, TB-4 to TB-8, are read first by D.12 (added
  2026-11-14); this step keeps what D.12 does not take.
  D.4.6 left one more lead: a process falls at random into one of two states
  on the same tree, 0.40% apart in NPS, cause unknown
  (`analysis/identical_tree_counters_card_2026-11-05.md`).
  Each shortcut ships with a build switch that runs the original beside it at
  every node and aborts on the first disagreement (TM-10, as Triumviratus
  checked every identical-tree patch).
  The Basilisk check (2026-11-13) adds one lead: Rarog builds every
  quiet-stage threat map eagerly, slider loops included
  (`movepick.rs:500-516`), where Basilisk builds them lazily (part of
  BAS-P29's +4%). First count quiet stages that build a slider map no
  quiet move uses.
  Read first by D.21 (added 2026-11-30), on the kernel, where those
  maps are the quiet context's; this step keeps what D.21 does not
  take. *Counted by D.21 (RAR-P69, 2026-12-01):* the bishop's map is
  live in 70.5% of context builds and unused in 53.2% of those, the
  queen's live in 53.6% and unused in 72.4%; the two maps are 0.33% of
  D.16.3.1's samples, so building them only for a piece with a quiet
  bounds 0.20%, listed. Kept here for the network head's own profile.
- **H.5 More of the search's tables shared between threads — `R2` card, then `I2`/`V`.**
  Moved from D.23 on 2026-12-03 (maintainer decision), after RAR-S143,
  D.23.1's four-thread gate, was stopped undecided at 11,136 games and
  withdrawn. The run is not read and shows nothing about the pawn
  history's gain (corrected 2026-12-03; this read "showed no gain of
  the size a `[0,5]` gate resolves"); the move is the maintainer's
  judgment of expected value before the release, the continuation
  history with a speed cost to pass first.
  D.23's card (RAR-P72) and D.23.2's card (in D.23) stand. In order:
  - the continuation history shared (D.23.2's card): its four-thread
    speed read at `go movetime` (D.19 closed `NO_CHANGE`, so not on
    `bench 13`), its falsifier a four-thread speed loss beyond −3%;
  - the pawn history again, only at a read at eight threads or more, or
    sized by the thread count (Stockfish's form), as a new registration
    (RAR-S143's retry trigger);
  - the continuation correction, only if the continuation history gains.
  Each matters only above one thread; each is gated at the thread count
  of the rating list it aims at, registered before any game.
- **H.6 The tune's length: what rule 7c's quiet stop leaves — `R2` card, then `I1`/`V`.**
  Added 2026-12-17 (maintainer decision, at E.17.5's registration: the
  method stays as it is through the big gains; a few Elo for twice a
  tune's hours is a refinement and waits here, although it is a method
  and not a mechanism).
  *What is settled.* The tunes rule 7c stopped were gated by matches of
  their own: +56.8 ± 9.5 Elo (RAR-S128), +29.3 ± 4.9 at `3+0.03` and
  +30.7 ± 7.6 at `10+0.1` (RAR-S150), +5.9 ± 3.4 (RAR-S146); and the
  runner recovered a detuned engine (RAR-M98). Its steps and gain are
  the common ones, read 2026-12-17: a final perturbation of about a
  twentieth of a parameter's range and a gain ratio near 0.002, on the
  usual schedule (OpenBench's documented rule,
  `github.com/AndyGrant/OpenBench/wiki/SPSA-Tuning-Workloads`; Fishtest's
  schedule is the same family,
  `github.com/official-stockfish/fishtest/wiki/Creating-my-first-test`).
  *What is not measured.* What a quiet stop leaves. Quiet is no gradient
  above the floor, about 3.5 Elo between a coordinate's two arms at 23
  coordinates, and not convergence (rule 7c); a gain spread thinly over
  many coordinates reads quiet. Elsewhere a tune runs a fixed budget with
  no statistical stop: 35,000 to 120,000 games at long controls for
  Stockfish's search and clock tunes, 400,000 on public OpenBench tunes
  of 42 to 52 parameters, 155,000 to 219,000 for Clockwork, 9,000 to
  48,000 for Sirius and Lynx, where rule 7c's recent tunes stopped at
  60,000. One engine tested one tune at growing lengths and read +5.5,
  +1.5 and +3.0 Elo for the longer run (Weiss's commit messages, its
  pull requests 687 and 768). Another engine's figures: a prior, and no
  evidence about Rarog.
  *The experiment,* registered before the tune it rides on: the tune
  runs to 4,000 iterations whatever it reads at 2,000, with the centres
  at 2,000 kept; then theta at 4,000 plays theta at 2,000, 4,000 games
  at the tune's control. The interval wholly above zero re-opens rule
  7c's stop, the maintainer's to decide; otherwise the stop stands with
  its price measured. First the wrapper learns to play past a quiet read
  on a registered exception (`I1`): `colosseum.py spsa --quiet-from 4000`
  does since 2026-12-22. Its cost is the tune's hours
  again, about 11 at 23 coordinates.
  *Beside it, priors of the same reading:* projects retune from their
  last result every few months; most tune at a long control, and two
  report tunes fitted long that read flat or negative at a short one,
  which is why a fit is read at the control it did not play (E.17.2,
  E.17.5).

## 3. Measurement protocols

| Meter | Protocol | Owner |
|---|---|---|
| Pool score | Colosseum, fixed pool with Houdini 3, `3+0.03`, UHO, no adjudication, 400 games per pair, 1T and 4T | A.5, B.9, C.11, E.12.2 |
| Hand-crafted meter | RAR-M89's protocol (Colosseum, `3+0.03`, one thread, UHO, no adjudication, no tablebases): the head against Stockfish 16 with `Use NNUE=false`, RAR-M89's binary and options, head to head, and since 2026-12-19 against Basilisk's strongest build in place of a rating in RAR-M89's field (RAR-M100); at `10+0.1`, at `40+0.4` and on four threads where a claim needs them (RAR-M103) | E2.4 |
| Search deficit G(0) | `tools/colosseum.py match` paired, head against the frozen `hybrid` oracle, 3,000 games, equal time, no adjudication | A.8.3, B.9 |
| Evaluation deficit | Hybrid at the current head against Stockfish-HCE hybrid, same search, 2,400 games | C.11 |
| Cluster acceptance | Registered final-PGO SPRT, brackets per rule 5, `[0,10]` for B.2 | every cluster |
| Neutral change | Exact fingerprint on magic and PEXT, debug and release suites, `tools/nps.py read --no-regression` on PGO pools | B.1, B.7, C.1, F.1 |
| Conversion | `tools/diag/conversion_audit.py` on the latest pool tournament | every checkpoint |
| Fixed-node shape | oracle differential at stride 1, depth at 300k nodes, EBF, tactical suite at fixed depth and equal nodes, positional screen at 100k; diagnostics under rule 8's cluster ladder | B clusters |
| Endgame layers | theory truth (`tools/diag/endgame_truth.py`), drawn overclaim (`tools/diag/endgame_drawn.py`), conversion at 60k/200k/600k (`tools/diag/endgame_conversion.py`), floors (`tools/diag/endgame_floors.py`), stored games' endings against Syzygy (`tools/diag/endgame_game_audit.py`) | E2.2 |

Sizing every SPRT: `tools/spsa_convergence_model.py` and RAR-M10's drift
model at the expected value, before registration. Bracket, cap, book, clock
and adjudication never change after games are seen.

## 4. Release rules

- A release ships only from a head whose every accepted cluster has a ledger
  row and whose deficit meters are recorded at the checkpoint before it.
- Every release head passes the with-tables activation read before its tag
  (D.9.4): RAR-S140's design and rule, read by `tools/diag/tb_activation.py`,
  about four minutes. A failure is a defect.
- 3.0.0 is the first NNUE release (F.9; maintainer decision 2026-10-22,
  replacing "3.0.0 requires the E.2 gate met": the classical stage releases
  as 2.7.0 and onward, and E.2's result is recorded, not a version; E.2 is E.12.2 since 2026-12-03); 2.4.0 requires at least +40 Elo at STC over
  2.3.2 with the lower bound above +25, positive LTC and 4T lower bounds.
- 2.5.0, 2.6.0 and 2.8.0 met 2.4.0's rule against the release before each
  (RAR-M64 to RAR-M66, RAR-M76, RAR-M94). Two did not take it whole, each by
  a maintainer decision for that release and not as a rule: 2.7.0 shipped for
  its fixes after a loss by it (RAR-M87), and 2.9.0 was not read against 2.8.0
  at `10+0.1` or on four threads (RAR-S151, RAR-M103).
- NNUE releases require a win over the last classical release at STC, LTC and
  4T, and a clean platform matrix.
- Tag, push and publish only on maintainer instruction. From E.3.1 on, a
  release is cut by pushing a `vX.Y.Z` tag on `master`: the workflow
  validates tag, version, branch and changelog section, builds and
  fingerprint-checks every asset, and publishes only after all of them
  passed; the notes come from `CHANGELOG.md`, never from the GitHub form.

## 5. Documentation ownership

| File | Purpose |
|---|---|
| `AGENTS.md`, `docs/rules/` | The agents' rules: a core every tool loads whole and modules read in full on a trigger; `tools/diag/check_rules.py` holds their budgets |
| `GUIDE.md` | The maintainer's board, which agents keep current and never orient from (maintainer decision 2026-11-25): the checkbox board and nothing else (maintainer request 2026-11-29), generated from this file's step heads by `tools/diag/guide_board.py`, closed phases as one- or two-sentence summaries. The checkpoint and holds are this file's, after the workflow register; the agents' prompts are its section 6; the model mapping is `AGENTS.md`'s |
| `docs/PLAN.md` | This roadmap: objective, rules, phases, protocols |
| `docs/EXPERIMENTS.md` | Frozen predictions, results, calibration, retry triggers, recipes |
| `docs/PROCESS.md` | Research/handoff template and recurring build, fit, gate and release procedures |
| `CHANGELOG.md` | User-facing changes: `[Unreleased]` collects them as they land; a release dates the section, whose body becomes the release notes |
| `docs/HISTORY.md` | Completed work, retired numbering and the number map; never a source of the next step |
| `analysis/` | Per-leaf analyses and measurement records; raw artifacts stay local and ignored |
| `local/docs/archive/` | Verbatim archived roadmaps and closed phases; a `PLAN A.x` or `B.x` citation resolves in `local/docs/archive/PLAN-closed-2026-10-05.md`, `C.x` in `PLAN-closed-2026-10-22.md`, `D.x` in `PLAN-phase-D-2026-12-03.md` and `E.x` in `PLAN-phase-E-2026-12-24.md` there |

## 6. Working with the agents

The maintainer's two prompts for an agent and the points for working with one,
moved from GUIDE on 2026-11-29 (maintainer request: GUIDE holds the board only).

### Reusable research prompt

> Investigate `<PLAN leaf>` as research, not implementation. Read PLAN,
> EXPERIMENTS, HISTORY's number map, linked analysis and relevant source;
> measured evidence outranks roadmap assumptions. Read the donor (Stockfish;
> an AGPL engine for ideas only, never its code or constants) for mechanism,
> population and interaction, never for transcription. State the precise question, leading and competing
> hypotheses, shared signals and interactions, and whether search,
> evaluation, tooling or instrument effects could explain it. Design the
> cheapest discriminating test first; freeze its prediction, confidence,
> falsifiers and stop rule before exposure. Spawn the implementation and
> measurement sub-steps the handoff needs under the investigation's step,
> with a class each. Finish `READY_FOR_IMPLEMENTATION`, `MORE_RESEARCH` or
> `NO_CHANGE`, with the evidence for that verdict.

### Reusable implementation prompt

> Implement `<PLAN leaf>` from its registered handoff. Treat the research
> decision, semantics, invariants and experiment design as fixed. Write the
> donor's mechanism in Rarog's own structure; do not transcribe. Use normal
> engineering judgment for code, focused builds/debugging/tests and cheap
> qualification. Do not broaden the mechanism, tune unrelated behaviour or
> continue other roadmap work. If a research premise is false, preserve useful
> instrumentation, document the contradiction and return the leaf to
> `RESEARCH`. Prepare but do not start maintainer-owned expensive jobs. Report
> changes, interactions, validation, remaining gate and false assumptions;
> update PLAN, GUIDE and EXPERIMENTS under their ownership rules.

### How to work with the engine agent

1. Ask **"what measured defect are we fixing?"** before asking which feature
   to add. Keep unresolved chess or architecture reasoning in `RESEARCH`.
2. Use the cheapest useful falsifier before expensive coding or games. Search
   prior negative results and do not retry one unless its recorded trigger
   fired.
3. Promote to `READY_FOR_IMPLEMENTATION` only when the mechanism, semantics,
   local evidence, interactions, falsifier and accept/reject rule are frozen.
4. Implementation acts like a colleague on ordinary code structure, builds,
   tests and cheap qualification. It does not redesign or broaden the
   experiment; a false premise returns the leaf to `RESEARCH`.
5. The agent prepares and verifies long tournaments, SPRTs, SPSA, datagen,
   PGO and profiling jobs; the maintainer starts them (about three
   SPRT-sized runs per day).
6. Freeze the prediction before exposure; judge the postmortem against it.
7. A clean negative result is progress. Clusters, not features; compatibility
   over completeness; donor architecture, own implementation.
