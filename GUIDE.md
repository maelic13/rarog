# Rarog development guide

<!-- board: generated from docs/PLAN.md by `python tools/diag/guide_board.py`; edit PLAN, never this block -->
**Now: E.12.3** (`M`): Release cut: the version, the `[Unreleased]` changelog reviewed and dated, suites, the release PR squash-merged, the `v` tag pushed on instruction through E.3.1's workflow.

## Phase A — Reset: repository, instruments, baselines, consolidation release — CLOSED 2026-09-11

Documents, repository, toolchain (`rustc 1.98.1`) and CPU-tier assets were
reset, the conversion instrument built and the 2.4.0 baselines measured
(pool, 4T gauntlet, oracle deficit −248 Elo, 3.19 MNPS); 2.4.0 was released
at +54.8 ± 17.0 Elo over 2.3.2.

## Phase B — Search programme (evaluation frozen) — CLOSED 2026-10-05

The search was rebuilt and fitted in gated clusters (selectivity core;
null-move, ProbCut and singular extensions; quiescence; tablebase root; a
speed pass and a cleanup), turning the oracle deficit from −248 into
+24 ± 8 Elo. It was released as 2.5.0, +272 Elo over 2.4.0 at `3+0.03`,
and is frozen at `ee02ed1` for Phase C.

## Phase C — Evaluation programme (search frozen) — CLOSED 2026-10-22

The classical evaluation was rebuilt on Stockfish 11's model in fitted
clusters (a refit, king safety, threats, pawns and passers, endgame rules,
two refit cycles), the engine made 29% faster in bench and its search
re-tuned on the new evaluation: 82 ± 25 of the 182-Elo equal-node
evaluation deficit closed, and +142 ± 25 Elo at 1T and +94 ± 26 at 4T over
the B.9 head against the pool. The evaluation is frozen at engine source
`9fb525e` (13,987,223 / EBF 2.565); the C head rates 3,479 in a wider
field, about 3,475 on CCRL's Blitz scale.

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

## Phase E — The classical line: the evaluation rebuilt, then first among hand-crafted engines

- [x] **E.0** Where the remaining strength is: speed, search, evaluation and how they fit each other, against the strongest hand-crafted engines — DONE 2026-11-23
- [x] **E.3** The release flow: tag-driven releases, build names and the universal binary — DONE 2026-11-04
    - [x] **E.3.1** Tag-driven release flow — DONE 2026-10-05
    - [x] **E.3.2** Build names: one scheme for `id name`, the start-up line, the files and the build command, and an `sse42` tier — DONE 2026-11-04
    - [x] **E.3.3** The universal x86-64 binary: one release file per OS that picks its tier at start-up, at the single-tier build's speed — DONE 2026-11-04
- [x] **E.4** The hand-crafted evaluation rebuilt in its donor's shape: the phase's largest lever, first in its order — CLOSED 2026-12-14
    - [x] **E.4.0** The donor and the form — DONE 2026-11-24
        - [x] **E.4.0.1** The donor's evaluation inside the kernel — DONE 2026-11-24
    - [x] **E.4.4** The evaluation rebuilt in `sf_11`'s form — CLOSED 2026-12-14
        - [x] **E.4.4.0** The port's definition and its fixture — DONE 2026-12-04
        - [x] **E.4.4.1** The parity port, beside the present evaluation — DONE 2026-12-04
        - [x] **E.4.4.2** The switch: the kernel on the port — DONE 2026-12-04
        - [x] **E.4.4.3** Its cost and its tree — DONE 2026-12-04
        - [x] **E.4.4.4** The paired run, the sweep and the tune — CLOSED 2026-12-12
- [x] **E.15** The search rebuilt whole in Stockfish master's form — DONE 2026-12-14
    - [x] **E.15.0** The inventories, the oracle and the registrations — DONE 2026-12-12
    - [x] **E.15.1** The board: Stockfish's emission order and the search's queries — DONE 2026-12-12
    - [x] **E.15.2** The port — DONE 2026-12-12
    - [x] **E.15.3** Parity — DONE 2026-12-12
    - [x] **E.15.4** The old kernel removed — DONE 2026-12-12
    - [x] **E.15.5** The evaluation's scale into the new search — DONE 2026-12-12
    - [x] **E.15.7** The node's cost: a tree-neutral pass proved by the oracle — DONE 2026-12-12
    - [x] **E.15.6** The unfitted read — DONE 2026-12-12
    - [x] **E.15.8** The board rebuilt from nothing, at Basilisk's speed — DONE 2026-12-14
- [x] **E.16** What the old search guaranteed, owed again on the port — DONE 2026-12-14
    - [x] **E.16.1** The guards and behaviours not carried: one decision each — DONE 2026-12-13
    - [x] **E.16.2** The clock at the rated controls — DONE 2026-12-14
    - [x] **E.16.3** Threads — DONE 2026-12-14
    - [x] **E.16.4** Tablebases — DONE 2026-12-14
    - [x] **E.16.5** Reporting — DONE 2026-12-14
    - [x] **E.16.6** The decided-ending stall and the bench — DONE 2026-12-14
    - [x] **E.16.7** The node beside Stockfish 16 HCE's and the oracle's — DONE 2026-12-14
- [x] **E.17** The fit of the ported search: its margins and the amounts beside them, on Rarog's evaluation — DONE 2026-12-18
    - [x] **E.17.1** The surface and the sweep — DONE 2026-12-14
    - [x] **E.17.2** The tune and its gate — DONE 2026-12-16
    - [x] **E.17.3** The rebuilt engine's gate — DONE 2026-12-18
    - [x] **E.17.4** The clock's fit: its card — DONE 2026-12-17
    - [x] **E.17.5** The clock's tune and its gate — DONE 2026-12-18
- [x] **E.18** Colosseum CLI 0.6.0: verified before its release, then adopted — DONE 2026-12-16
    - [x] **E.18.1** The pre-release verification, for the Colosseum CLI project — DONE 2026-12-16
    - [x] **E.18.2** The adoption card — DONE 2026-12-16
    - [x] **E.18.3** The adoption — DONE 2026-12-16
    - [x] **E.18.4** The re-pin's qualification — DONE 2026-12-16
- [x] **E.6** The port's evaluation at the donor's cost: the node read against Stockfish 16's, then behaviour-neutral passes — DONE 2026-12-20
    - [x] **E.6.1** The read and the card — DONE 2026-12-20
    - [x] **E.6.2** The passes — DONE 2026-12-20
- [x] **E.7** The kernel's own mechanisms priced on the clock, under the rebuilt evaluation — CLOSED 2026-12-12
- [x] **E.8** The evaluation's structure beside the port's: endgame knowledge where the port loses, and the donor's later terms — DONE 2026-12-20
- [x] **E.9** The evaluation fitted: static cycles on the port's own games, relational forms, then its constants and family scales by games — NO_CHANGE 2026-12-23
    - [x] **E.9.1** The fitting method: an admissible objective — DONE 2026-12-20
    - [x] **E.9.2** The tuner before any fit — DONE 2026-12-21
    - [x] **E.9.3** The static cycles: the corpus, the fit and its gate — NO_CHANGE 2026-12-21
    - [x] **E.9.4** Relational forms: terms that price two things together, fitted on the port's own games — NO_CHANGE 2026-12-21
        - [x] **E.9.4.1** The card and its registration — DONE 2026-12-21
        - [x] **E.9.4.2** The forms behind a switch — DONE 2026-12-21
        - [x] **E.9.4.3** The screen, the fit and the gate — NO_CHANGE 2026-12-21
    - [x] **E.9.5** The evaluation's constants fitted by games: one SPSA over what a static fit cannot reach — NO_CHANGE 2026-12-23
- [x] **E.10** The long think in a won ending: whether it is a defect, and its repair if it is — NO_CHANGE 2026-12-23
- [x] **E.11** The hand-crafted gate: above Stockfish 16's hand-crafted evaluation and first in the field — DONE 2026-12-24
    - [x] **E.11.1** The last meter, and what it opens — CLOSED 2026-12-23
    - [x] **E.11.2** The gate — DONE 2026-12-24
- [ ] **E.12** The classical line's release: the checkpoint, the four-engine gate, the cut and the rating lists — **M**
    - [x] **E.12.1** Release checkpoint: the reads the release needs — DONE 2026-12-24
    - [x] **E.12.2** The four-engine target gate: at least 50% against Critter 1.6a, Houdini 3, Rybka 4.1 and Fritz 16 at 1T and 4T; the binding arm is 1T — CLOSED 2026-12-23
    - [ ] **E.12.3** Release cut: the version, the `[Unreleased]` changelog reviewed and dated, suites, the release PR squash-merged, the `v` tag pushed on instruction through E.3.1's workflow — **LOCAL_QUALIFIED / M**
    - [ ] **E.12.4** The rating lists asked to test the release — **RESEARCH / M**
- [x] **E.13** The proved-mate stop: whether the kernel still needs it — CLOSED 2026-12-12
- [x] **E.14** The order equal scores fall in: the generator's emission order as the picker's tie-break — CLOSED 2026-12-12

## Phase F — The engine made its own: the search first, then the hand-crafted evaluation

- [ ] **F.0** What carries the agreement, and the phase's card — **R3**
- [ ] **F.1** The labelling network: what it is, and its scores of Rarog's games — **R2**
- [ ] **F.2** The hand-crafted evaluation rewritten in forms of Rarog's own — **R3**
- [ ] **F.3** The search's decisions rewritten together — **R3**
- [ ] **F.4** The joint fit and the phase's gate — **V**
- [ ] **F.5** The read again, and what may be said — **V**
- [ ] **F.6** The phase's release — **M**

## Phase G — NNUE (own data only)

- [ ] **G.0** Investigation: board events, accumulator ownership, trainer choice, data format, first architecture — **R3**
- [ ] **G.1** Board events and accumulator scaffolding, behaviour-neutral for HCE; cost ledger — **I2**
- [ ] **G.2** Scalar integration: `quantised.bin` contract, integer-exact conformance, HCE fallback — **I2**
- [ ] **G.3** Trainer hardening: a deterministic pipeline checked against a reference recipe on a pilot slice, and the learning curve that sizes G.4 — **I2**
- [ ] **G.4** Data generation at scale: the corpus G.3's learning curve sizes, splits, manifests, hashes — **V**
    - [ ] **G.4.1** Classical refit on search-visited data: the frozen HCE's whole surface refitted on G.4's dataset, gated as an evaluation change; the classical line's release if it wins — **V**
- [ ] **G.5** Incremental and SIMD: same-net parity on every move type, tiers, pooled NPS attribution — **I2**
- [ ] **G.6** The first nets and the search re-fit: baseline nets judged against one fixed anchor, then the search refitted to the network — **V**
- [ ] **G.7** Architecture ladder: output buckets, king buckets, relation/threat inputs; one axis at a time — **R3**
    - [ ] **G.7.1** Two-timescale evaluator: a slow network sets the fast evaluator's later-layer weights; an optional rung beside the ladder — **R3**
    - [ ] **G.7.2** A quiet/noisy head on the shared accumulator: a probe, a training target or a search signal; an optional rung beside the ladder — **R2**
- [ ] **G.8** Data frontier: on-policy refresh, deduplication, hard-position mining — **V**
- [ ] **G.9** NNUE release, 3.0.0: beat the classical release at STC, LTC and 4T; platform matrix — **M**
- [ ] **G.10** CCRL top-100 gate — **V**

## Phase H — Scaling, platforms and the top 50

- [ ] **H.1** High-thread and NUMA: 8/16/32T, TT and net placement, large pages, affinity policy — **R2**
- [ ] **H.2** Platform and product: Chess960 on demand and distributed testing — **I1**
- [ ] **H.3** Frontier: larger nets, data scaling, LTC search fit; CCRL top-50 gate — **R3**

## Phase I — Refinements after the big gains

- [ ] **I.1** Triage: every deferred small gain re-ranked on the network head — **R2**
- [ ] **I.2** Search refinements — **R2**
- [ ] **I.3** Time-management refinements — **R2**
- [ ] **I.4** Throughput at an identical tree on the network head — **R2**
- [ ] **I.5** More of the search's tables shared between threads — **R2**
- [ ] **I.6** The tune's length: what rule 7c's quiet stop leaves — **R2**
<!-- end of generated board -->
