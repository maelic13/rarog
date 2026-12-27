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
   meter is Rarog's own (section 3). What is left of the stage is Phase E2.
2. **NNUE stage.** Train networks on Rarog's own data only, then reach the
   **CCRL top 100**, and later the top 50.

**Originality (maintainer direction 2026-12-22).** 2.9.0 is an engine whose
search and hand-crafted evaluation are a Rust reimplementation of
Stockfish's, and it says so. Phase E2 makes them Rarog's own before the
network.

**The NNUE target gate (F.10).** A CCRL 40/15 or Blitz list rating inside the
top 100, established by CCRL's own testing after a public release.

### What each closed programme recovered

| Programme | Planned, Elo | Measured |
|---|---:|---|
| B, search | 120–200 | 272 ± 14 (RAR-O04) |
| C, evaluation | 100–160 | 82.5 ± 25.2 at equal nodes (RAR-O07) |
| D, clock, threads and the compact kernel | 15–40, and 0–70 for the kernel | +78.3 over 2.7.0, the whole (RAR-M90) |
| E, the classical line | 82–182 | about 136: from 107.1 below Stockfish 16 HCE to 28.6 above at `3+0.03` (RAR-M95, RAR-M99) |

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
| The classical evaluation changes only by a registered unit: frozen 2026-10-22 at engine source `9fb525e`, rebuilt in `sf_11`'s form by Phase E (E.4.4, RAR-S151); Phase E2 rewrites it (E2.2), then Phase F's network | C.11 in `local/docs/archive/PLAN-closed-2026-10-22.md`; RAR-E73; E.4.4 |
| The evaluator does not read the halfmove clock; the search damps its value by the clock, stores the damped value in the transposition table and varies the table's key with the clock (one step to thirteen plies, then one every eight), so a served evaluation differs from a fresh one by at most 13/189, about 7%, of the undamped value; the repetition key ignores the clock (restated 2026-12-13, maintainer decision; until the port the table stored the raw value under a key without the clock) | `tests/classical_contracts.rs` (`the_value_does_not_depend_on_the_halfmove_clock`), `tests/draw_semantics.rs` (`the_halfmove_clock_is_not_part_of_the_position_identity`); RAR-E76; `analysis/e161_guards_2026-12-12.md` §6 |
| The search does not explode (maintainer decision 2026-12-14, in place of a node limit in `bench`). Before the gate of any change to the search's tree, the evaluation or their constants (next E2.4's), the candidate is read once on RAR-R45's 280 positions under its frozen rule: none unfinished at depth 20 within 30 million nodes, no iteration that jumps. At a new fingerprint `bench 13`'s dearest position is looked at too, 15.1% today. A finding is carded before the gate, and opens the bench limit again | RAR-R45, its addendum; `growth.py` in `local/analysis/artifacts/e166-2026-12-14/`, under a minute an engine, zero games |
| Per-node search code does not allocate | `tests/allocation_guard.rs`: whole searches at two depths, 1T and 4T, and the rule-50 boundary's mate test counted directly |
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
below, in Phase E2's steps and in `docs/EXPERIMENTS.md`'s open retry map.

### Active workflow register

An agent orients here, not in GUIDE (maintainer decision 2026-11-25):
`python tools/diag/plan_leaf.py` prints this register and where the
current leaf's text is, and `plan_leaf.py <ID>` any other step's.

One row per open leaf in the active phase, Phase E2 since 2026-12-24. The
checker requires the state and class here to match GUIDE's suffix, and
`check_guide.py`'s `ACTIVE_PREFIXES` names the phase. Later phases carry only
a class until they open. The rows are in ascending order, which is the order
of work (maintainer decision 2026-11-03): a leaf added later takes the next
free number of the step it belongs to, and one that must run earlier is
placed by renumbering, never by moving its row. The first open row is
GUIDE's Now (`guide_board.py`).

| Leaf | Workflow state | Class | Current decision |
|---|---|---|---|
| E2.2.3 | RESEARCH | I2 | Held, nothing of it at a gate. RAR-E107 is inconclusive: a cheaper form of the combiner in whole numbers, twelve inputs an evaluation and the material's share of its sums added up once a material, read 1.82% slower in a build that adds nothing and stood at +0.0 ± 4.3 Elo after 7,850 games of its SPRT `[0,3]` when the maintainer stopped it; it stays out. The combiner over the evaluation's own term groups was the leaf's last test on the maintainer's word of 2026-12-26: read without games (RAR-E105) it gains +0.232 ± 0.009% of loss over the table of material pairs on 356,173 games held out and +0.110 ± 0.012% at `3+0.03`, so both of its rules hold; 8 wide at 0.48 (RAR-E106) it lost its SPRT `[0,3]` at game 6,664, −9.1 ± 4.6 Elo at 7.7% fewer nodes a second, and read +5.9 ± 2.9 over 20,000 games at equal nodes: what it knows is worth strength, and in this form its cost a node outweighs it. RAR-E104 is inconclusive: a table of material pairs, the one family of seven whose cells fire the leaf's retry trigger on top of the searched score, stood at −0.2 ± 1.9 Elo after 39,322 games of its SPRT `[0,3]` when the maintainer stopped it, read −1.0 ± 7.9 over 2,000 games at `10+0.1`, and stays out. By rule 10 the tiers and weights from zero are stopped, with retry triggers in the leaf; the work was the present form improved from 2.9.0, and its candidates are spent. RAR-E98, the step away from the static fit, read −34.2 ± 5.2 where the step toward it read −10.8: the release's weights stand at a top along that direction, closed both ways (RAR-E101 not played, RAR-E99 deferred; prior 8). RAR-E102, a scale for endings with few pawns chosen by the slope of the result on the searched score, lost its SPRT `[0,3]` at game 13,250, −4.0 ± 3.1 Elo. No read made without games has chosen a candidate that gained, and of three held against the known candidates (RAR-E103) the static loss the fits minimise calls five of the six clear losers among the vectors better than the release, the loss after the search follows a change's size, and a build's own searched score orders the four builds, as a veto no faster than their matches. Unblock: a candidate from a source other than a fit on positions, its build read by that veto before any game, or the phase closed on the release's evaluation, the first hold below |
| E2.2.4 | RESEARCH | V | The evaluation's gate, after E2.2.3 |
| E2.3.2 | LOCAL_QUALIFIED | I1 | The recorder, pricing with its repairs, the records and the models' first reads are in (the card's section 10.2): each port rule reads back from the record, and the quiet-move and capture rules hold up best at equal work. Left: the clock's and the threads' part, which opens with their forms |
| E2.3.3 | RESEARCH | I2 | Held. The first form from the record's models, one measured rule for quiet moves, read a seventh of the four rules' misses at the base's tree size and lost its SPRT in 756 games, −148.1 ± 15.6 Elo (RAR-E100; the card's section 10.3). The miss measure does not screen for strength, so no further form is built from those models. Unblock: the cause found; a further form's build is then read by its own searched score before any game, the read that put this rule's build 5.7 errors behind the release (RAR-E103), a veto and no faster than a match. The count limit, history pruning, quiet futility and the quiet exchange test are kept and named beside the reductions, histories, the picker, the table and the singular search |
| E2.3.4 | RESEARCH | V | The search's tune and gate, on the evaluation E2.2.4 accepts, or on the port if that is not ready. On the maintainer's word of 2026-12-26 the tune runs in host hours that would otherwise stand idle, on the evaluation that stands then; its gate waits for the maintainer's word |
| E2.4 | RESEARCH | V | Opens on E2.2 and E2.3 |
| E2.5 | RESEARCH | V | After E2.4, before the release |
| E2.6 | RESEARCH | M | The phase's release; its version is set at the cut |

### Current checkpoint

| Item | Value |
|---|---|
| Next release | **Phase E2's release** (E2.6), its version set at the cut. F.4.1's gain releases after that under Phase F's rule, and 3.0.0 is reserved for the first NNUE release, F.9 (maintainer decision 2026-10-22) |
| Released baseline | **2.9.0** on `master`, released 2026-12-24 from the `v2.9.0` tag, Phase E's release; fingerprint **1,951,663 / EBF 2.216**. Over 2.8.0 +129.5 ± 17.4 Elo at `3+0.03`, at an SPRT's stop, which leans high (RAR-S151); the with-tables activation read passed (RAR-S152). HISTORY has the earlier releases |
| Development head | *2026-12-24:* 2.9.0's engine under the next version, `2.10.0-dev`, on the branch `e2-own-forms` from `master` at `e79a0ac`; the bump is the branch's first commit, `411dc14`, and E2.0 changed no other engine source; fingerprint **1,951,663 / EBF 2.216**; `rustc 1.100.1`, the latest stable (2026-11-25). A registration names the revision it builds from and this fingerprint. Change records: `docs/HISTORY.md` |
| Fingerprint | `bench 13` **1,951,663 / EBF 2.216** since 2026-12-16 (E.17.2, engine source `d47bfec`); the clock's fit, the bishop-and-knight repair and the speed passes left it unchanged |
| Hand-crafted meter | *2026-12-24:* over Stockfish 16 with `Use NNUE=false` +28.6 ± 6.4 at `3+0.03` and +37.3 ± 11.2 at `10+0.1` (RAR-M99, before 5% of speed), +55.0 ± 10.8 at `40+0.4` and +55.0 ± 8.6 on four threads; over the last classical Stockfish master +74.8 ± 9.5 and over Basilisk 1.13.0 +10.0 ± 3.0, both at `3+0.03` (RAR-M103). In the field, *2026-12-25,* 3,635.2 [3,630.9, 3,639.9] on RAR-M89's scale, first of ten hand-crafted engines and +10.5 [+3.4, +16.6] over Basilisk 1.13.0; Dragon 1 is 29.4 above it and Stockfish 12, the first with a network, 90.0 (RAR-M105) |
| Pool position | The C head, 2026-10-21: 3,428.8 ± 19.2 at `3+0.03` 1T (RAR-M73) and 3,433.7 ± 19.3 at 4T (RAR-M74), all four classical targets beaten; 3,478.9 ± 15.1 in the wider field, about 3,475 ± 82 on CCRL's Blitz scale (RAR-M75). No later head was rated there |
| Four threads | 1.40 doublings [1.26, 1.55] of time (RAR-M97) |
| Originality | *2026-12-22:* at 100 ms the head agrees with the classical Stockfishes on 64% to 68% of 2,000 positions, unrelated engines on 58.9% (RAR-M102); 22 of the search's 24 steps and 120 of 285 constants are the donor's (`analysis/port_literalness_2026-12-22.md`). *2026-12-24:* the evaluation carries all of that agreement and the search none: the old search on the ported evaluation agrees with Stockfish 10, 11 and 16 hand-crafted on 65.78% at 200,000 nodes, the release on 65.94%, 2.8.0 on 59.46% and the nearest hand-crafted engine of another family on 61.00%; at depth 1 the ported evaluation reads 80.81% with Stockfish 11 under the old search and 60.17% under the ported one (RAR-M104). The line the phase is read against is `analysis/e20_card_2026-12-24.md`, section 7 |
| Speed | *2026-12-20:* 3.05 M nodes a second on `bench 13`, pooled PGO `pext` (RAR-P83); a node costs about 1.07 to 1.08 times Stockfish 16 HCE's, inferred from RAR-P82 |
| Conversion | *2026-12-24,* endings a piece up that were not won, by chance: 4.9% to 7.1% against the two Stockfish builds, which fail 10.0% to 13.3%; **8.5% of 6,196 against Basilisk 1.13.0, which fails 4.8% of 5,114** (RAR-M103). *2026-12-25,* over the ten opponents both met: Rarog 4.2% ± 0.7 of 2,935, Basilisk 2.6% ± 0.6 of 2,840 (RAR-M105); whether those endings were winning is unread (E2.2.2) |
| Harness | **Colosseum CLI 0.7.0** (`v0.7.0`, `cab6d10`; Windows x64 executable SHA-256 EA16D94D…5957DA), pinned 2026-12-22 with one set of Python tools shared with Basilisk (`analysis/colosseum_cli_070_adoption_2026-12-22.md`): `tools/colosseum.py`, `nps.py`, `nps_pool.py`, `datagen.py`, `spsa_read.py`. Speed is read on game positions, no longer on `bench 13`; gates play 15 games at once, a removal's bracket is `[-5, 0]`. A clock figure read on CLI 0.5.0 is not compared with a later one |
| Active experiment | No experiment is open. **RAR-E107**, inconclusive 2026-12-27: the combiner in whole numbers, cheaper a node, read 1.82% slower in a build that adds nothing, passed RAR-E103's veto and stood at +0.0 ± 4.3 Elo after 7,850 games of its SPRT `[0,3]` against the release's engine when the maintainer stopped it; it stays out. **RAR-E106**, rejected 2026-12-27: RAR-E105's combiner 8 wide at 0.48 passed RAR-E103's veto and lost its SPRT `[0,3]` against the release's engine at game 6,664, −9.1 ± 4.6 Elo at 7.7% fewer nodes a second; 20,000 games at equal nodes then read +5.9 ± 2.9, so what it knows is worth strength and its cost a node outweighs it. The cheaper form is RAR-E107. **RAR-E105**, an observation of 2026-12-26 without games: a combiner over the evaluation's own term groups, one hidden layer, gains +0.232 ± 0.009% of loss over the table of material pairs on 356,173 games held out, the groups given new weights +0.028%, and at `3+0.03` asks for a multiple of 0.445 ± 0.014 and gains +0.110 ± 0.012%; both of its rules hold and it goes to a build and a gate, the phase's last test for the evaluation on the maintainer's word of that day. **RAR-E104**, inconclusive 2026-12-26: a table of material pairs, fitted on what the result says beyond the searched score and taken at the multiple the gate's time control asks for, passed RAR-E103's veto and stood at −0.2 ± 1.9 Elo after 39,322 games of its SPRT `[0,3]` against the release's engine when the maintainer stopped it; 2,000 games at `10+0.1` read −1.0 ± 7.9, and it stays out. Before it **RAR-E103**, 2026-12-26, an observation without games: of three reads held against candidates of known strength only a build's own searched score orders them, and their matches read the same no slower. Before it **RAR-E102**, rejected: a scale for endings with few pawns lost its SPRT `[0,3]` at game 13,250, −4.0 ± 3.1 Elo against the release's engine. The same night RAR-E98, a step against the static fit, read −34.2 ± 5.2 and RAR-E100, one measured rule for quiet moves, −148.1 ± 15.6; RAR-E99 is deferred and RAR-E101 was not played |

### Holds and obligations

| Open hold / obligation | Resume or resolve when | Must be resolved before |
|---|---|---|
| Whether Phase E2 closes on the release's evaluation and search (2026-12-26). Rule 10 settled the hold of 2026-12-25 on the budget, the line and the search's bracket: a change enters by gaining at a registered gate. Every candidate since has lost: RAR-E98 −34.2 ± 5.2, RAR-E100 −148.1 ± 15.6, RAR-E102 −4.0 ± 3.1; RAR-E104's table read level, −0.2 ± 1.9 over 39,322 games, and stays out; RAR-E106's combiner lost at the clock, −9.1 ± 4.6, and read +5.9 ± 2.9 at equal nodes; RAR-E107's cheaper one read level, +0.0 ± 4.3 over 7,850 games, and stays out. E2.2.3 and E2.3.3 are held: of three reads made without games only a build's own searched score orders the known candidates, as a veto no faster than games, and the loss the fits minimise calls losers better (RAR-E103). *Decided 2026-12-26 (maintainer):* RAR-E105, a combiner read without games, is the last test of the evaluation, and a combiner that passes its read is built and gated. RAR-E104's gate was stopped that evening on their word, unresolved: a form with its constants is kept only on a gain. Then the phase closes on what stands and Phase F opens. *Open 2026-12-27:* RAR-E106's read at equal nodes lies above zero, so by its frozen use the maintainer decides whether a cheaper form of the combiner is built and gated before the close; by 2 Elo a percent it breaks even near 3% of speed, and the form played cost 7.5%. Read without games the same day: all of that is the combiner's own work a node (8.7% on the release's tree), gathering its inputs alone is 2.5%, and the same values in shorter chains still cost 7.8%, so a form that gains is another function with a fit of its own; the agent recommends against building one now. *Decided 2026-12-27 (maintainer):* the cheaper form is designed, reviewed, built and gated first (RAR-E107) and accepted only on a gain; if it is accepted, a tune of the constants it touches and of those still at the donor's values is considered. Its gate was stopped that day on their word at 7,850 games, +0.0 ± 4.3 Elo, unresolved, and the combiner stays out: the evaluation's tests are done. The search's tune (E2.3.4) runs in host hours that would otherwise stand idle, its gate on the maintainer's word. What of E2.4 to E2.6 the close still needs is settled at the close | The maintainer's word: the search's tune (E2.3.4) first, or the close as it stands | The phase's close |
| The [cross-engine review](../analysis/cross_engine_review_2026-12-10.md): a short list of what is still relevant, with the cheapest check for each, brought to the maintainer. Read against the rebuild on 2026-12-12: the board, table and shared-history items are moot since E.15 and E.16, and its fitting checks since E.9 closed | The maintainer agrees which items, if any, are scheduled | Work from that review |
| Constants not fitted on Rarog: of the 261 search parameters the port shares with its donor's, 110 still held the donor's value on 2026-12-18, plies, counts and the clock's long-control part among them; RAR-S149 fitted 159 and RAR-R51 fitted 23 of the clock's 50 | E2.4 fits what E2.3's forms leave | E2.4's run |
| The explosion check's clause (b), an iteration that jumps: the maintainer ruled on 2026-12-16 that E.17.2's two jumps were no explosion. Proposed the same day: drop the clause, keep (a) absolute, and add a tail count against the candidate's own baseline (a finding: over three more positions than the baseline costing over 10 million nodes to depth 20), frozen before its first use | The maintainer decides | The next explosion read, E2.4's |
| Later phases' text written for the compact kernel (2026-12-12): F.4.1 (the margin block on the kernel's seeds), F.6 (the kernel's wrapper, its whole-unit seeds, the carry of D.9.3, D.19 and RAR-P75's tail), G.1 (the thread spreads), G.3 (the depth thresholds D.7.11 held), H.2 to H.5 (leads read on a Reckless-shaped search, the old clock's constants, the eager threat maps, sharing already Stockfish's form), and section 2's rules 8 (the ablation sweep) and 10 (the deficit meters) | Rewritten when each is reached, on the engine as it then stands; not now | Each step's opening |
| The maintainer's own look at what the remote holds after D.18's sweeps and this phase's | A file that should stay is named in the document or code that needs it and moved back from `local/`; one that should go is named to the agent | No step waits on it |

Follow the earliest unblocked leaf in the register's order, which the board's Now shows.

**Order of work** (maintainer directions 2026-12-22 and 2026-12-24): **Phase E2,** the engine made its own;
then **Phase F,** the network; then **Phases G and H.**

## Phase E2 — The engine made its own: improvements from 2.9.0, the hand-crafted evaluation first

**Goal** (maintainer directions 2026-12-22; in their words: "I would like to
claim originality with ideas and methods and techniques used, not have
'port of stockfish' or 'clone' or 'copy'"). After this phase the engine
reads as independent, in play and in its source, with Stockfish as its
starting point. Staying in Stockfish's family of ideas is accepted; being a
port or a clone is not. The search matters most. The hand-crafted
evaluation is rewritten whole, in forms of Rarog's own.

**The route, changed 2026-12-25 (maintainer decision, rule 10).** "Let's
instead of rewrite target improvements." The phase starts from 2.9.0
and takes changes that gain strength, in the evaluation first and in
the search where a form reads well. Each such change moves the engine
away from its starting point; how far it has moved is read at the
phase's end and is not a target. The two sentences above on what
matters most and on the whole rewrite are superseded.

**Where it starts.** Phase E's release, an open reimplementation of
Stockfish's search and hand-crafted evaluation (E.12.3). In play (RAR-M102,
2026-12-22): at 100 ms the head agrees with Stockfish 10, 11 and 16
hand-crafted on 64.45% to 67.65% of 2,000 positions, as those three agree
with one another (64.35% to 66.05%), where Rarog 2.8.0 read 57.70% to 59.35%
and unrelated pairs average 58.91%; at depth 1 it reads 60.17% with
Stockfish 11 against 2.8.0's 52.01%. In the source
(`analysis/port_literalness_2026-12-22.md`, counted by hand, not checked
twice): 22 of the search's 24 steps and 9 of quiescence's 10 have the
donor's structure, 120 of 285 search and clock constants its values, 924 of
989 evaluation weights Stockfish 11's, and thirteen of fourteen design
decisions its form; 45% of `src/` sits in files that are transliterations.

**Rules** (the maintainer's, 2026-12-22).

1. A form may be changed for the sake of being different, as long as the
   result does not lose.
2. The budget is the phase's, whole: all of its changes together cost no
   more than 5 to 10 Elo against Phase E's release, and the engine then
   reads as independent.
3. The changes are designed and fitted together, as clusters, and are not
   judged one by one: single forms have read weaker alone here before and
   may work together (the cluster method of Phases B and C).
4. The rewritten evaluation's constants are fitted on Rarog's own games,
   from a neutral start. What they are fitted to is chosen at E2.2.2 and
   judged by games (reworded 2026-12-25, maintainer direction).
5. A form of Stockfish's is not replaced by another engine's: the new forms
   are Rarog's, by PROCESS, *The independence boundary*. The search before
   the port was shaped on a donor too, which this phase does not repeat.
6. One release, at the phase's end.
7. *Added 2026-12-25 (maintainer direction).* The evaluation need not
   avoid every form of the donor's: one that is essential stays, and is
   named as kept. The record of a form, in the ledger and in Git, is which
   form was tried and how it read.
8. *Added 2026-12-25 (maintainer direction).* The source is judged, not
   counted: original enough that the engine cannot be called a clone or a
   copy, while staying of Stockfish's family is accepted. What can be
   replaced is replaced, but not at any cost: a form stays where replacing
   it costs too much, and is named as kept. This replaces the counts in
   the second part of the line in E2.0's card, section 7.
9. *Added 2026-12-25, late (maintainer direction).* The evaluation comes
   first and the search second: "even if the search stays pretty much
   the same and we get some elo from the HCE, that would be fine." An
   upgrade of the present form counts: "even just upgrading the
   current, stockfish form, would differentiate it and make it more
   original and I would be happy with that, especially if it brings
   elo." So a change that gains is wanted as much as one that differs
   at no loss, and adding to or moving the present forms' weights is a
   route beside new weights and new forms.
10. *Added 2026-12-25, near midnight (maintainer decision).* "Let's
   instead of rewrite target improvements", and it "does not mean not
   trying other promising things". The ground is the day's record:
   weights fitted from zero cost 25 Elo (RAR-E92), neither the
   search's fit (RAR-E95) nor the fit's rows explain it, and no form
   in the engine had been replaced. So: the rewrite's routes stop
   where they stand, each with its retry trigger in E2.2.3; a change
   enters by gaining at a registered gate, as in any phase; rule 2's
   budget is a ceiling no longer expected to be spent; rules 1, 3, 5
   and 7 bind a form that is replaced all the same. The agreement in
   play is reported at E2.5 and is not aimed at.

**Priors the phase starts from,** each untested here unless marked read:

1. refitting numbers does not leave the family: Basilisk 1.13.0, its
   evaluation refitted on its own games, reads 68.08% with Stockfish 16
   hand-crafted at depth 1 (RAR-M102), and the source comparison finds the
   changed search constants moved by a median of 3%;
2. *read 2026-12-24 (RAR-M104):* the evaluation carries all of what the
   move test reads. The old search on the ported evaluation agrees with
   the classical Stockfish versions as the release does at 200,000 nodes
   (65.78% against 65.94%; 2.8.0 59.46%), and on 80.81% with Stockfish 11
   at depth 1, where the ported search hides it (60.17%);
3. Rarog's last evaluation on weights of its own read 79.4 ± 10.3 Elo
   below the port in the same search (RAR-E77). Its design was largely
   Stockfish 11's and not yet whole (Phase C's goal), so the figure prices
   independent weights and missing terms, not forms of Rarog's own
   (corrected 2026-12-24; "in a form of its own" until then). Static fits
   of the ported one improved the loss and lost games (RAR-E84): a fit is
   judged by games;
4. no earlier search of Rarog's is its own design at this strength: the one
   before the port read 28.2 ± 8.6 below the fitted port (RAR-S151);
5. a cluster is one fit and one gate, but the fit is large: the ported
   search read 50.7 ± 9.1 below the head it replaced until one tune of 159
   constants over 60,000 games gave back 29.3 ± 4.9 (RAR-M96, RAR-S150);
6. *read 2026-12-24 (RAR-M104):* a kept search under another evaluation
   does not show in the move test. One search on two evaluations, the
   pre-rebuild head and 2.8.0, agrees on 61.02% at 200,000 nodes, the
   level of unrelated engines, and two searches on one evaluation on
   69.50%; RAR-M102 had it from the head's 58.50% with Stockfish 19. For
   the search the meter is the source comparison, not the move test.
7. *read from the record, 2026-12-25:* the search's fit depends little on
   the evaluation it was made on. The four margin blocks played after an
   evaluation change returned +19.3 ± 9.3 (RAR-E24), −0.9 ± 9.0
   (RAR-E25), +5.9 ± 3.4 at an SPRT's stop after the whole evaluation was
   replaced (RAR-S146) and about +1.7 (RAR-E89): +6.3 ± 2.9 Elo pooled,
   the four not agreeing among themselves. An evaluation read in a search
   fitted to another is low by about that much. *Read again 2026-12-25
   (RAR-E95):* with all 159 of the search's fitted constants back at
   their seeds, independent weights stand −22.6 ± 8.1 below the port's,
   as with the search fitted (−24.9 ± 7.9).
8. *read 2026-12-26 (RAR-E98):* the release's weights stand at a top
   for play along the direction of the static fits. One step of the
   shortest fit toward the fit reads −10.8 ± 7.2 (RAR-E84), the same
   step away from it −34.2 ± 5.2; a parabola through the three points
   has its top at the release to within 1.5 Elo. New weights for the
   present form are not where the evaluation gains; a term the search
   does not already supply may be, and it is read after the search,
   on the searched score of played games, never on a static loss.
   *Read 2026-12-26 (RAR-E102):* the first such term, a scale for
   endings with few pawns chosen by the slope of the result on the
   searched score, lost its gate, −4.0 ± 3.1 Elo. That read does not
   choose a gaining term either.
   *Read 2026-12-26 (RAR-E103):* on two samples of roots the static
   loss reads five of the six vectors that clearly lost in games as
   better than the release, and better the further a fit went: a
   fit of the present form on positions is no source of candidates.

**The order of work** (the agent's decision of 2026-12-25, which the
maintainer left to it; prior 7 is its ground). The evaluation and the
search are built side by side, since neither construction waits on the
other and the search's forms sit behind switches that leave the normal
build the release's search. Each is read against the release with the
other held. The games go to the evaluation first: its reads are short,
and the budget and the move test are decided there. The search's one
tune runs when its forms are all in, on the evaluation accepted by then
or on the port's, and E2.4 joins the two with one refit of the margins.
A search tuned first and alone would not be wasted, and is not chosen
because it would spend the phase's longest runs before its largest risk
is read.

- **E2.0 What carries the agreement, and the phase's card — `R3`, DONE 2026-12-24.**
  Zero games. The card is `analysis/e20_card_2026-12-24.md`, its read
  RAR-M104 on RAR-M102's instrument with the fixed-node arm added; no
  engine source changed but the version's bump. *The read:* the
  evaluation carries the agreement in every arm and the search none of it
  (priors 2 and 6), so for play the evaluation's function must be
  replaced, with weights from a fit that starts at no donor value, and a
  search of Rarog's own must not ship on the donor's weights. *One go or
  a piece at a time* (the maintainer's question of 2026-12-24): the
  search is built a form at a time, each seeded to decide as the head
  does, and fitted and judged as one cluster; the evaluation is replaced
  whole and grown in tiers, after the method is tested on the port's own
  form (E2.2.1). *The order:* E2.2.1; the search's zero-game steps; the
  evaluation's forms and gate; the search's tune; the joint fit. *The
  meter's line* is the card's section 7; its source half was the agent's
  proposal and is replaced by rule 8 (2026-12-25).
- **E2.2 The hand-crafted evaluation rewritten in forms of Rarog's own — `R3` card, then `I2`/`V`.**
  The ideas of the families stay (material, mobility, king safety, pawns,
  passed pawns, threats, space, endgame knowledge), and the terms, their
  forms and their order are chosen anew; a form of the donor's stays where
  it is essential, named as kept (rule 7). The evaluation that ships is
  fitted whole, every fitted weight on Rarog's own games from a neutral
  start, never from a donor's value: a fit that starts at the donor's
  values stays in the family at depth 1, and weights that never were
  the donor's are out of every arm (RAR-M104). A kept form keeps the
  numbers that say what it is, and is named. *How far the rewrite goes*
  (E2.2.2's card): family by family in tiers, to the first tier at
  which the engine plays inside the unrelated range; there the
  maintainer applies rule 8, and a family not reached keeps the port's
  form with weights of the engine's own. *The aim* (maintainer, 2026-12-25): an
  evaluation of Rarog's own that is no weaker than the port, with the
  search's constants fitted again on it (E2.3.4, E2.4); a gain is welcome
  and not assumed. Judged by games against the ported evaluation in one
  search, never by the fit's loss. The forms and the fit's design are
  E2.2.2's card, which replaces E2.0's section 6.
    - **E2.2.1 The independent-fit read — `R2`, then `V`, DONE 2026-12-25.**
      The port's own form with weights fitted from a neutral start on the
      results of the port's own games (`hce-v7-tb`) by the existing tuner,
      registered with a prediction before the fit. Read: its agreement
      with Stockfish 11 at depth 1
      and at fixed nodes on RAR-M104's panel, zero games, then 3,000 games
      against the release at `3+0.03`, with PROCESS's margin block before
      a second read if it is more than 15 Elo down. *Use:* above −10 a
      static fit can carry a form and E2.2.2 proceeds; between −10 and −30
      the finishing tune is sized to the difference before forms are
      built; below −30 the maintainer chooses between a larger budget, a
      larger game-tuning effort and keeping the present evaluation, with
      no hand-crafted release, until Phase F's network replaces it.
      *Read (RAR-E92):* **−24.9 ± 7.9 Elo** over 3,000 games, the middle
      case, on a held-out loss 1.37% lower; not told apart from RAR-E84's
      furthest fit from the port's values. By RAR-M104's rule the engine is
      inside the unrelated range against Stockfish 10, 11 and 16
      hand-crafted at depth 1, and outside it by under a point each at
      200,000 nodes: independent weights alone do not meet the phase's
      line. The form's 182 thresholds, units and ending constants stayed
      the port's.
    - **E2.2.2 The evaluation's card — `R3`, DONE 2026-12-25.**
      `analysis/e222_evaluation_card_2026-12-25.md`, zero games, after
      two reviews against the source and the evidence. *Its reads*
      (RAR-E94, RAR-M106): the present evaluation under-weights
      material and the exchange against the rest, is over-confident in
      piece endings, and wants a tempo by phase; simple added terms
      explain little; and families of table forms fitted from zero
      reach the present evaluation's loss (0.46719 against 0.46670 on
      held-out rows) but stand behind the port's own forms fitted the
      same way. Placement by offsets from both kings is the largest
      step and the form that adds most on top of the port's; the lead
      for a split by the opponent's queen helps by a quarter of that.
      The lead for the endings a piece up dissolves: thrown table wins
      are worth about half an Elo, and the gap to Basilisk is arriving
      in endings already drawn. *What it freezes:* a family's own form
      is a table of states, fitted from zero; the three families of
      tiers 1 and 2 (placement with offsets from both kings; material
      pairs; tempo and the scale by kind of ending); the others as
      candidates, each defined by a note when its tier is reached and
      built only if its table can say what the port's family says; the
      fit on the games' results, read against RAR-E92's candidate; the
      rule that flags a tier and sends a family back; where the rewrite
      stops; and the finishing tune's size, about twenty scales in one
      rule 7c run. *Changed from this step as first written:* the
      timing of each candidate moved to its tier; the rewrite is no
      longer of every family at once but goes by tiers to a stop the
      maintainer rules on; and the card plans no target but the
      results (the step that held the target until 2026-12-25, E2.1,
      stays withdrawn).
    - **E2.2.3 The tiers and the fit — `I2`.**
      By the card's sections 4 and 5. *First the tools:* the baker, the
      fit's driver, the tuner's first-order path proved against its
      Newton step on RAR-E92's known rows, the flags through the fit,
      the test of a form against the port's family, and the tests that
      count weights. *Then the tiers,* each family behind its own flag
      beside the port's, the values the release's with every flag at
      port: 1, placement with offsets from both kings; 2, material
      pairs with tempo and scale; then threats; pawns and passed pawns;
      men and pawns; the king and mobility, each of these on its note.
      A tier is registered before its fit, timed on a build, fitted
      whole from zero on the results, and read: its loss, its agreement
      at depth 1 and at fixed nodes, and 3,000 games against RAR-E92's
      candidate, which shares its method (against 2.9.0 once, at the
      tier the rewrite stops on). A tier 12 Elo below the one before
      it, or 20 below the reference, sends its family back to the
      port's form. The ledger records each form tried and how it read
      (rule 7). Finished by the tune the card sizes. *On hold by the
      card's Amendment 1 (2026-12-25):* an adversarial review showed
      that the card fitted every tier by a method known to lose and
      tested neither open cause. Before any tier: RAR-E95 (the search's
      fit to the port's values), RAR-E96 (the fit's rows against the
      positions the search visits) and RAR-E97 (a tune by games on
      RAR-E92's candidate). A tier is then read over 10,000 games with
      one cumulative line of 8 Elo below the reference.
      *Stopped by rule 10 (2026-12-25):* no tier is built and no
      weight vector is fitted from zero. *Retry triggers:* for
      weights from zero, a fitting method that returns the port's
      own form within 10 Elo of the release; for a table family,
      its cells gaining 0.1% of loss or more, held out, when fitted
      on top of the port's searched score over 100,000 games or
      more. *The leaf's work now:* the present form improved from
      the release. RAR-E98, a step against the static fits'
      direction; RAR-E99, a tune from the port along the fits'
      directions with small new terms beside them (the scale of
      endings with few pawns, the exchange, tempo by phase). What
      gains goes to a registered gate.
      *Held 2026-12-26:* RAR-E98 read −34.2 ± 5.2 and closed the
      fits' direction both ways; RAR-E99 is deferred; RAR-E102, the
      scale of endings with few pawns chosen by the slope of the
      result on the searched score, lost its gate, −4.0 ± 3.1. The
      static loss, the search record's misses (RAR-E100) and the
      slope after the search have each chosen a candidate that lost.
      *Read 2026-12-26 (RAR-E103):* against the candidates of RAR-E84,
      RAR-E88, RAR-E92, RAR-E98, RAR-E100 and RAR-E102 the static
      loss and the loss after the search do not order them; a
      build's own searched score does, as a veto that reads no
      faster than a match and accepts nothing.
      *Unblock:* a candidate from a source other than a fit on
      positions, its build read by that veto before any game, or
      the phase closed on the release's evaluation.
      *Inconclusive 2026-12-26 (RAR-E104):* the trigger for a
      table family, read for the seven families of RAR-E94 on
      top of the searched score, fires for material pairs alone
      (+0.38% of loss, the others +0.03% or less). Its table
      passed that veto, stood at −0.2 ± 1.9 Elo after 39,322
      games of its gate when the maintainer stopped it, and read
      −1.0 ± 7.9 over 2,000 games at `10+0.1`; it stays out. The
      trigger fired on a table that gains nothing measurable, so
      a second family that fires it is forecast at zero.
      *Read 2026-12-26 (RAR-E105):* the evaluation's own term
      groups, weighed by context in one hidden layer, say more
      about the result than added: +0.232 ± 0.009% of loss over
      that table on 356,173 games held out, the groups given new
      weights +0.028%, and +0.110 ± 0.012% at `3+0.03` at a
      multiple of 0.445. Neither the shape of the score's link
      nor the static value alone explains it. Both rules hold,
      so on the maintainer's word it is built and gated, the
      leaf's last.
      *Rejected 2026-12-27 (RAR-E106):* the combiner 8 wide at
      0.48 lost its SPRT at game 6,664, −9.1 ± 4.6 Elo at 7.7%
      fewer nodes a second, and read +5.9 ± 2.9 over 20,000
      games at equal nodes. What it knows is worth strength;
      in this form its cost a node outweighs it. Whether a
      cheaper form is built is the maintainer's decision.
      *Inconclusive 2026-12-27 (RAR-E107):* on the maintainer's
      word a cheaper form was built and gated: whole numbers,
      twelve inputs an evaluation, the material's share of the
      sums added up once a material. It read 1.82% slower in a
      build that adds nothing, passed that veto and stood at
      +0.0 ± 4.3 Elo after 7,850 games of its gate when the
      maintainer stopped it; it stays out. What is left of its
      worth after its cost is less than a gate here resolves in
      hours worth spending.
    - **E2.2.4 The evaluation's gate — `V`.**
      PROCESS's *Evaluation change under a fitted search* against the
      port in one search, with its margin block.
      `tests/classical_parity.rs` pins the port's values and leaves with
      it, in a commit of its own.
- **E2.3 The search's decisions rewritten together — `R3` card, then `I2`/`V`.**
  One cluster of the forms E2.3.1's card defines, each written once as
  a function in the engine, read beside the port's rule before it may
  act, built behind a switch, fitted by one tune that is the
  maintainer's, and gated once; a part is tried alone only to explain a
  cluster that failed. The move test does not read the search
  (RAR-M104); the source is judged by rule 8.
    - **E2.3.1 The search's card — `R3`, DONE 2026-12-25.**
      `analysis/e231_search_card_2026-12-25.md`, zero games, from five
      fact sheets of the present search and two reviews against the
      source. It freezes the method (margins as widths of the
      evaluation's error measured on Rarog's own searches, a move's
      standing among its siblings, measured rates), each decision's
      form as a shape, the instrument, every level's seed, the
      contracts a form carries and the criterion that keeps a part.
      *Changed from this step as first written:* no instrument sees a
      search decision today, so the seeds and the figures are not in
      the card; E2.3.2 and E2.3.3 read them and enter them in its
      section 10. A rule could not be specified to the line from
      outside the code, so each part's last detail is a form note at
      E2.3.3. Thirteen decisions get forms, ten of them in the
      seventeen parts built first; the table (decision 7) is kept and
      named. The card corrects E2.0's table in nine rows and lists
      what it found in passing.
    - **E2.3.2 The instrument — `I1`.**
      The card's section 3: a `search-record` feature (sampled nodes,
      forms read beside the port's rules, pricing), not the present
      trace, which records no decision; the tables' tool and the
      ordering pre-screen the card names, both to be written; the two
      records of the recording set and the tables of the card's
      section 2, with the
      checks the instrument owes. Zero games. *2026-12-25:* the
      recorder and pricing landed, each proved to leave the search
      unchanged when off. The first priced record showed that the
      chance of failing high is a floor and a narrow step at beta,
      flat in depth, not the card's curve; the card's Amendment 1
      replaces the widths by a measured chance that a rule is wrong,
      with a tolerance by depth as the level. An independent review
      of the pricing code found a multi-cut still acting at priced
      nodes and a counter raised by the extra searches: both are
      repaired and the records made again before a figure is used.
      The clock's and the
      threads' part opens when the first seventeen parts are in.
    - **E2.3.3 The forms, one at a time — `I2`.**
      A part a commit with its form note: its function first, read by
      the record build while nothing acts on it, its seed by the
      card's section 6 and its figure by section 7 entered in the
      card; then, if kept, behind a switch the normal build folds
      away: the fingerprint unchanged with it off, `bench 13`, the
      behaviour tests and a fixed-node move read with it on. A part
      that fails leaves with its function, and its rule is named
      kept. `src/search/tests.rs` pins the tree and is updated in a
      commit of its own when a switch becomes the default. While the
      donor's weights stand, a higher depth-1 agreement with Stockfish
      11 is the evaluation showing and no finding against a form.
      *By the card's Amendment 2 (2026-12-25, after an adversarial
      review):* the record screens and seeds a form at equal work
      saved, and games decide: each form alone over 10,000 games, left
      out at −6 or below. The forms loosely tied to the tree come
      first (aspiration, the correction's keys, the vote, the threads'
      diversity, the clock), then the static cut and drop, the count
      limit and quiescence's cut; reductions, histories, the picker,
      the table, the singular search and hindsight are kept and
      named; and a neutral reorganisation of the search's source goes
      beside them.
    - **E2.3.4 The tune and the gate — `V`.**
      Rule 8's paired run against the release (more than 25 Elo down goes
      to leave-one-out reads before any tune), one rule-7c run on the
      evaluation E2.2.4 accepts (on the port if that is not ready, E2.4
      refitting it), the explosion read, and a `[-5, 0]` gate against the
      release, the forms' claim being no loss. After it the donor's
      branches are deleted, not kept dormant.
- **E2.4 The joint fit and the phase's gate — `V`.** The search fitted on
  the rewritten evaluation, then the gate by `docs/rules/gating.md`
  against Phase E's release: all of the phase's changes together inside
  the budget of 5 to 10 Elo, read at `3+0.03`, at `10+0.1` and at four
  threads. A part the phase cannot carry inside the budget keeps the
  donor's form and is named as such in the README.
  *From E2.0's read:* an evaluation kept in the donor's form still needs
  weights that never were the donor's, since a search of Rarog's own on
  the donor's weights may read higher with Stockfish 11 at depth 1 than
  2.9.0 does. The card's proposal for the gate is `[-10, 0]` against the
  release, settled at the registration.
  *A lead, not planned* (2026-12-24; Ratchet HCE at `960c64f`, with the
  standing E2.2.2's lead has): the search's constants fitted on games at
  two controls in one tune, so that a value good only at the short clock
  is not kept. There: 60,000 games at `8+0.08` and 21,900 at `40+0.4`
  over 81 and then 84 constants, read +21.4 ± 6.6 and +9.3 ± 4.6 Elo at
  `60+0.6` against its versions before, with no arm tuned at one control,
  so nothing shows that the second clock made the gain. Rarog's one read
  is against the worry: the fit played at `3+0.03` read +29.3 ± 4.9
  there and +30.7 ± 7.6 at `10+0.1` (RAR-S150). The pinned runner tunes
  at one control and rule 7c's test is written for one, so it needs a
  tool agreed with Basilisk and a stop rule of its own; and by
  RAR-M103's plan of 2.7 hours a thousand games at `40+0.4`, an
  estimate, such a long share is about 59 hours beside the 12.69 of
  RAR-S149's whole tune. *Trigger:* a tune of this phase, E2.3.4's or
  this step's, whose theta reads resolved lower at `10+0.1` than at
  `3+0.03`. Until then it is not registered.
  *It absorbs Phase E's closing fit* (E.10 until 2026-12-22; maintainer
  direction). What carries over is its method: the blocks (the
  evaluation-coupled margins, the history scales, the depth and count
  constants, the clock at a control longer than `3+0.03`), one registered
  run a block by rule 7c; the plies and counts fitted by a read a value and
  not by a tune; amounts too coarse to perturb given finer units first; a
  go or no-go a block, zero games, before any run, a block flat or monotone
  on every coordinate not run. Its account of the ported search's 76 fixed
  constants by name is rewritten on the forms E2.3 leaves; the text as it
  stood is this file at `843764f`. Its prior there was 0 to +8 Elo on
  forms already fitted once; here the forms are new and the prior is set at
  the registration.
  *Handed on by Phase E:* the clock's slopes across controls and its two
  shares belong to the clock's block, at a control longer than `3+0.03`
  with RAR-R51's bases held; the five `movestogo` constants to a tune at a
  cyclic control, once the wrapper plays period clocks; the root average's
  weights to the search's block (E.17.4,
  `analysis/e174_clock_fit_2026-12-17.md`). The surfaces of the last two fits
  are `tools/spsa_configs/config_e17fit.json` and
  `tools/spsa_configs/config_e174clock.json`, and their fixed options `tools/spsa_configs/fixed_e17fit.json`
  and `tools/spsa_configs/fixed_e174clock.json`. A finer sweep than rule 8's is
  proposed in `analysis/e171_margin_fit_2026-12-14.md`, at a higher cost
  and not proved.
- **E2.5 The read again, and what may be said — `V`.** RAR-M104's panel and
  arms and the source comparison on the final head, beside the release's
  figures and against the line frozen in E2.0's card, section 7, its
  second part as rule 8 replaces it; then the
  README's wording, which the maintainer decides on those figures.
- **E2.6 The phase's release — `M`.** Its version set at the cut. The
  network's data (Phase F) is generated by this head.

## Phase F — NNUE (own data only)

**Rules.** Own data only, generated by Rarog's classical head and later by its
NNUE heads. Stockfish is the primary source for the runtime, the trainer
pipeline and the network's design, as for the search; an AGPL or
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
   hour (F.3; TD-11);
3. one label scale per run, and labels deep enough, sized by a learning
   curve (F.3 reads the curve, F.4 generates to it; TD-9);
4. the training stream's shape measured against the positions the search
   evaluates (F.4; TD-10);
5. runs watched on holdout loss at fixed λ=0 and λ=1, with λ fixed early
   (F.3), and nets judged at `20+0.2` or longer against one fixed anchor
   (F.6; TD-1, TD-12);
6. capacity or new inputs, not more epochs, once a net saturates (F.7;
   TD-13);
7. each network step as CPU-only gates, then proxy trainings each judged by
   an SPRT, then one full run, close calls taking the conservative choice
   (F.0, F.7; TD-16).

The steps run in that order (reordered 2026-11-05 so that no step waits for
a later one): the engine reads a network exactly before any is trained (F.1,
F.2), the trainer is proved on a pilot slice and sizes the corpus (F.3)
before the corpus is generated (F.4), and the first nets are judged in games
only once inference runs at speed (F.5, F.6).

**Inputs from Trinity's network path** (added 2026-11-23, maintainer
request; `analysis/trinity_read_2026-11-23.md`). Trinity holds CCRL 40/15
3522 at 1.0.0 with a plain search and a 768×8-king-bucket → 1024 → 8-output-bucket
SCReLU net trained with bullet on Leela-derived labels, so its data results
do not carry over as they stand. Its measurements are research inputs to
the leaves named, each to be confirmed here, and weigh below Stockfish:

1. run-to-run spread: three runs of one recipe that differed only in the
   seed read 0, −9.7 ± 4.9 and −0.2 ± 5.0 (a sample SD of about 5.5), and
   a pair read as one change had also changed the seed; F.3's two seeds per
   configuration stand, and the arms of a comparison share the seed and
   the data order (F.3, F.7);
2. held-out loss did not rank nets across recipes: 0.27% lower loss read
   −2.1 ± 2.9, 1.3% lower (L1 2048) −29.8 ± 4.2; whether holdout loss here
   ranks anything beyond the checkpoints of one run is a question F.3
   answers before loss chooses between recipes (F.3, F.6);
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
   curve (F.3);
7. self-play overstated network gains against rated engines by about 1.1×
   for capacity and up to 10× for more epochs (F.6);
8. a budget point: 600 superbatches of 16,384 × 6,104 positions took 5.0
   GPU-hours on an RTX 3080 (F.3, F.4).

**Licence notes from Coda** (added 2026-11-23;
`analysis/coda_read_2026-11-23.md`). An AGPL engine is a reference for
ideas only (PROCESS). Coda's one
finding of copied expression was in this phase's area: a threat-feature
index construction and SIMD kernels modelled on an AGPL engine's. It
reimplemented both and kept the feature mapping, which its trained net
depends on, so a mapping a net is trained on is an interface chosen once
(F.5, F.7). The own-data rule keeps the data licence simple, where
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

- **F.0 Investigation: board events, accumulator ownership, trainer choice, data format, first architecture — `R3`.**
  Board event interface and accumulator ownership (dirty pieces, per-thread
  per-ply accumulators, king buckets, refresh cache); trainer choice
  (`D:/code/net_trainer` against Bullet) with feature ordering, quantisation
  and export contracts; data format, deduplication and split policy; the first
  architecture (768×N perspective network with output buckets); the cost
  ledger inherited from the board audit. Frozen handoffs for F.1–F.4.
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
  for the data-format contract F.0 fixes for F.4.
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
- **F.1 Board events and accumulator scaffolding, behaviour-neutral for HCE; cost ledger — `I2`.** Behaviour-neutral
  for the HCE: factual move deltas, evaluator-owned stacks, validity and
  refresh semantics, randomized unwind tests, exact fingerprint, pooled NPS
  cost recorded.
  Triumviratus input (TB-10, `analysis/triumviratus_review_2026-11-03.md` §6):
  one board for search and network, make recording only the moved piece and
  the pending moves replayed from the current board before an evaluation.
- **F.2 Scalar integration: `quantised.bin` contract, integer-exact conformance, HCE fallback — `I2`.** `quantised.bin` contract, integer-exact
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
- **F.3 Trainer hardening: a deterministic pipeline checked against a reference recipe on a pilot slice, and the learning curve that sizes F.4 — `I2`, then `V`.** Deterministic
  pipeline, two seeds per configuration, validation selects, frozen test
  reports once. It trains on a pilot slice generated to F.0's data contract
  (maintainer-run, hours), checks the recipe against a reference recipe
  there, and reads the learning curve (effective independent rows, label
  depth) that sizes F.4's corpus (H33; Basilisk's C.2.2 is the form). Its
  runs are judged by holdout loss; nets are first judged in games in F.6,
  once F.2's conformance and F.5's speed stand, and the judging lessons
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
  the central band; F.4 measures the stream's shape instead of assuming it.
- **F.4 Data generation at scale: the corpus F.3's learning curve sizes, splits, manifests, hashes — `V`.** The corpus F.3's learning curve sizes, from the
  classical head under the adjudication-off profile, by-game splits,
  manifests, tablebase and hard-position cohorts; hashes frozen. Maintainer-run.
  The generator follows F.0's contract; node-limited play with soft and hard
  caps and inverse-use-count book sampling are the reference forms
  (`analysis/gyatso_read_2026-09-26.md`). 30–60M unique positions was the
  first guess (H33); F.3's curve replaces it before the maintainer spends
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
    - **F.4.1 Classical refit on search-visited data: the frozen HCE's whole surface refitted on F.4's dataset, gated as an evaluation change; the classical line's release if it wins — `V`.** The
      lever Phase C's review left (`analysis/phase_c_review_2026-10-19.md`,
      question 3; added 2026-10-22 by maintainer decision): the same-search
      meter's remaining 99 Elo (RAR-O07) is not in the families, which read
      at static parity with the donor on played positions (RAR-E70), but in
      how the evaluation scores the positions the search visits. F.4's data
      is those positions with deep labels, and `tools/texel` (C.2's
      protocol) reads it at no new instrument cost. The whole surface, E.4's
      king unit included, is refitted on F.4's data, screened statically on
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
      count held fixed, |t| > 3 a signal) as a static screen on F.4's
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
      a prior against this step and not its verdict, since F.4's labels
      are deeper.
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F5): a
      candidate structure for this refit, piece-square tables priced
      by the bucket of each king (23 each, piece values bucketed too),
      the largest evaluation gain of the engine that has it (+38.7
      for the enemy king's buckets, from a base without them). It is
      close to a linear network and needs F.4's volume of data, so it
      is placed here and not in Phase E. E.9's joint fit (F1), if
      admitted there, is this step's method too.
- **F.5 Incremental and SIMD: same-net parity on every move type, tiers, pooled NPS attribution — `I2`, then `V`.** Same-net incremental parity
  on every move type, SIMD tiers (AVX2, PEXT builds, ARM NEON), scalar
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
- **F.6 The first nets and the search re-fit: baseline nets judged against one fixed anchor, then the search refitted to the network — `V`.** Baseline
  nets first: two seeds per configuration on F.4's corpus, validation
  selects, the frozen test reports once, and each net is judged at
  `20+0.2` or longer against one fixed anchor in a sibling-free slot (F.3's
  lessons). Then the search: score scale, correction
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
    refitted by PROCESS's margin block (E.4, F.4.1).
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
      score; a cache miss costs NPS, which F.5's pooled attribution prices.
      *Invariants.* Integer-exact conformance with the trainer (F.2); the
      cached form reproduces the uncached value on every position; own data
      only. *Falsifier, zero games.* Once F.3 and F.4 give a trainer and a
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
      on F.4's positions (F.0 keeps the noisy ones). *Falsifiers, zero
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
      without the target on identical data and order (F.3); a value
      holdout no better than the seed spread closes (b). Loss refuses and
      only a registered SPRT accepts; thresholds and predictions are
      frozen at that registration. *Zugzwang*, which the proposal's post
      asks about and the article does not claim: count first, on F.4's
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
  C.12's speed pass is closed and F.5 covers the network's inference. On the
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
