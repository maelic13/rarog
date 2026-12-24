# Rarog development guide

<!-- board: generated from docs/PLAN.md by `python tools/diag/guide_board.py`; edit PLAN, never this block -->
**Now: E2.1** (`R2`): The labelling network: what it is, and its scores of Rarog's games.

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

## Phase E — The classical line: the evaluation rebuilt, then first among hand-crafted engines — CLOSED 2026-12-24

The evaluation, the search with its clock and threads, and the board were
rebuilt on Stockfish's design, the search and the clock fitted on Rarog, and
the whole made faster; the fits of the evaluation itself moved nothing. The
engine was released as 2.9.0, about 130 Elo over 2.8.0 at `3+0.03`, and
reached the phase's goal: above Stockfish 16's hand-crafted evaluation at
every control read, +55.0 ± 8.6 on four threads and +55.0 ± 10.8 at
`40+0.4`, and ahead of Basilisk 1.13.0 by 10.0 ± 3.0 in 20,000 games
(RAR-M103), at fingerprint 1,951,663 / EBF 2.216.

## Phase E2 — The engine made its own: the search first, then the hand-crafted evaluation

- [x] **E2.0** What carries the agreement, and the phase's card — DONE 2026-12-24
- [ ] **E2.1** The labelling network: what it is, and its scores of Rarog's games — **RESEARCH / R2**
- [ ] **E2.2** The hand-crafted evaluation rewritten in forms of Rarog's own — **R3**
    - [ ] **E2.2.1** The independent-fit read — **RESEARCH / R2**
    - [ ] **E2.2.2** The evaluation's card — **RESEARCH / R3**
    - [ ] **E2.2.3** The tiers and the fit — **RESEARCH / I2**
    - [ ] **E2.2.4** The evaluation's gate — **RESEARCH / V**
- [ ] **E2.3** The search's decisions rewritten together — **R3**
    - [ ] **E2.3.1** The search's card — **RESEARCH / R3**
    - [ ] **E2.3.2** The instruments — **RESEARCH / I1**
    - [ ] **E2.3.3** The forms, one at a time — **RESEARCH / I2**
    - [ ] **E2.3.4** The tune and the gate — **RESEARCH / V**
- [ ] **E2.4** The joint fit and the phase's gate — **RESEARCH / V**
- [ ] **E2.5** The read again, and what may be said — **RESEARCH / V**
- [ ] **E2.6** The phase's release — **RESEARCH / M**

## Phase F — NNUE (own data only)

- [ ] **F.0** Investigation: board events, accumulator ownership, trainer choice, data format, first architecture — **R3**
- [ ] **F.1** Board events and accumulator scaffolding, behaviour-neutral for HCE; cost ledger — **I2**
- [ ] **F.2** Scalar integration: `quantised.bin` contract, integer-exact conformance, HCE fallback — **I2**
- [ ] **F.3** Trainer hardening: a deterministic pipeline checked against a reference recipe on a pilot slice, and the learning curve that sizes F.4 — **I2**
- [ ] **F.4** Data generation at scale: the corpus F.3's learning curve sizes, splits, manifests, hashes — **V**
    - [ ] **F.4.1** Classical refit on search-visited data: the frozen HCE's whole surface refitted on F.4's dataset, gated as an evaluation change; the classical line's release if it wins — **V**
- [ ] **F.5** Incremental and SIMD: same-net parity on every move type, tiers, pooled NPS attribution — **I2**
- [ ] **F.6** The first nets and the search re-fit: baseline nets judged against one fixed anchor, then the search refitted to the network — **V**
- [ ] **F.7** Architecture ladder: output buckets, king buckets, relation/threat inputs; one axis at a time — **R3**
    - [ ] **F.7.1** Two-timescale evaluator: a slow network sets the fast evaluator's later-layer weights; an optional rung beside the ladder — **R3**
    - [ ] **F.7.2** A quiet/noisy head on the shared accumulator: a probe, a training target or a search signal; an optional rung beside the ladder — **R2**
- [ ] **F.8** Data frontier: on-policy refresh, deduplication, hard-position mining — **V**
- [ ] **F.9** NNUE release, 3.0.0: beat the classical release at STC, LTC and 4T; platform matrix — **M**
- [ ] **F.10** CCRL top-100 gate — **V**

## Phase G — Scaling, platforms and the top 50

- [ ] **G.1** High-thread and NUMA: 8/16/32T, TT and net placement, large pages, affinity policy — **R2**
- [ ] **G.2** Platform and product: Chess960 on demand and distributed testing — **I1**
- [ ] **G.3** Frontier: larger nets, data scaling, LTC search fit; CCRL top-50 gate — **R3**

## Phase H — Refinements after the big gains

- [ ] **H.1** Triage: every deferred small gain re-ranked on the network head — **R2**
- [ ] **H.2** Search refinements — **R2**
- [ ] **H.3** Time-management refinements — **R2**
- [ ] **H.4** Throughput at an identical tree on the network head — **R2**
- [ ] **H.5** More of the search's tables shared between threads — **R2**
- [ ] **H.6** The tune's length: what rule 7c's quiet stop leaves — **R2**
<!-- end of generated board -->
