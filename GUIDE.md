# Rarog development guide

<!-- board: generated from docs/PLAN.md by `python tools/diag/guide_board.py`; edit PLAN, never this block -->
**Now: D.18** (`R2`): The repository pruned to the lean engine and the documents that matter.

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

## Phase D — Clock, threads, robustness

- [x] **D.1** Time management: audit against the ADR-0065 checklist, soft/hard bounds with node-fraction multiplier, forfeit margin; SPRT `[0,3]` — DONE 2026-10-26
- [x] **D.2** Lazy SMP quality at 4T/8T: diversity, shared TT and correction, soft-stop voting; 4T SPRT `[0,5]`; RAR-M78's deficit verdict was measured in a packed slot and is superseded (RAR-M82), the sibling-free comparison is RAR-M83 — DONE 2026-11-04
- [x] **D.3** Engine lifecycle and protocol robustness; `src/uci/` (planned) move; score normalisation research card (`analysis/uci_info_review_2026-09-16.md` item 6); zero crashes over pool tournaments — DONE 2026-11-04
- [x] **D.4** Instruments from the Triumviratus review: the measurement-integrity reads, a search-path perft, pruning and reduction pricing, the loss table by cell, an identical-tree counter read — DONE 2026-11-06
- [x] **D.5** Behaviour-neutral repairs from the engine review: the table handle and the helper lifecycle, the fixed-depth vote, `Hash` at any size, dead code, test and CI gaps — DONE 2026-11-08
- [x] **D.6** Strength candidates from the engine review: kernel and evaluation deviations from the donor, each behind a zero-game screen and a registered gate — DONE 2026-11-23
    - [x] **D.6.1** Castling is neither quiet nor noisy — NO_CHANGE 2026-11-22
    - [x] **D.6.2** Quiescence cannot see a non-capturing queen promotion — NO_CHANGE 2026-11-22
    - [x] **D.6.3** Null-move and ProbCut children typed `cut_node = true` — NO_CHANGE 2026-11-22
    - [x] **D.6.4** A fail-low node stores its least-bad move as the TT move — NO_CHANGE 2026-11-22
    - [x] **D.6.5** The exclusion search uses the table-refined estimate — NO_CHANGE 2026-11-22
    - [x] **D.6.6** Captures generated and scored before the TT move — NO_CHANGE 2026-11-22
    - [x] **D.6.7** The ply cap — DONE 2026-11-22
    - [x] **D.6.8** A depth-0 entry is counted as two nodes — NO_CHANGE 2026-11-22
    - [x] **D.6.9** The endgame scale's target — CLOSED 2026-11-22
    - [x] **D.6.10** The pawnless default factor — CLOSED 2026-11-22
    - [x] **D.6.13** The aspiration fail-low window — NO_CHANGE 2026-11-22
    - [x] **D.6.15** The correction is added to the evaluator's draw verdicts — NO_CHANGE 2026-11-23
    - [x] **D.6.16** Quiescence prunes by gain against a decisive material edge — NO_CHANGE 2026-11-23
    - [x] **D.6.17** Underpromotions and Saavedra's study — NO_CHANGE 2026-11-23
    - [x] **D.6.20** The fail-high stop's hole — NO_CHANGE 2026-11-23
    - [x] **D.6.21** Won KPK positions read at or below 0 — CLOSED 2026-11-22
    - [x] **D.6.22** `krpkr_scale`'s hard zeros on won positions — CLOSED 2026-11-22
    - [x] **D.6.23** Wrong-bishop draws still misread through leaves the recogniser does not cover — CLOSED 2026-11-22
    - [x] **D.6.24** The KQKP fortress's hard zeros on won positions — CLOSED 2026-11-22
    - [x] **D.6.25** Two same-coloured bishops outscore a queen against a bare king — CLOSED 2026-11-22
    - [x] **D.6.26** Pawnless endings a minor ahead read as wins — CLOSED 2026-11-22
    - [x] **D.6.27** IIR has no node-type condition — NO_CHANGE 2026-11-23
    - [x] **D.6.29** Quiescence never scores a stalemate — DONE 2026-11-23
    - [x] **D.6.30** A later iteration can overwrite a proven mate — NO_CHANGE 2026-11-23
    - [x] **D.6.31** A null move adds a node to the count — NO_CHANGE 2026-11-23
    - [x] **D.6.32** The shortest mate's depth moves with the seeds — NO_CHANGE 2026-11-23
- [x] **D.7** Search shape: the kernel against its donor on Rarog's evaluation, rebuilt whole as one compact kernel if the reads or the maintainer say so — DONE 2026-11-21
    - [x] **D.7.0** Investigation: the inventory of departures, the seeds and the registration of the reads — DONE 2026-11-13
    - [x] **D.7.1** The fixed-match script takes a node budget and a move time per engine — DONE 2026-11-13
        - [x] **D.7.1.1** The Colosseum wrapper takes a move time, a node budget per engine and a foreign arm — DONE 2026-11-14
    - [x] **D.7.2** RAR-O09: the donor's search against the head at equal work, at equal move time and on the clock at two controls — DONE 2026-11-14
        - [x] **D.7.2.1** RAR-O10: Rarog's and Basilisk's evaluations and moves against a reference — DONE 2026-11-14
        - [x] **D.7.2.2** RAR-O11: the start points, per-node quality against speed, and evaluation cost — DONE 2026-11-15
        - [x] **D.7.2.3** The two search programmes compared from their ledgers — DONE 2026-11-16
        - [x] **D.7.2.4** RAR-O12: RAR-O11's equal-node reads again, at equal work in one node unit — DONE 2026-11-16
    - [x] **D.7.3** Parity instrument: Rarog and the hybrid on one position set — DONE 2026-11-16
    - [x] **D.7.4** The kernel in the donor's form, behind one switch — DONE 2026-11-18
        - [x] **D.7.4.1** The constants folded into Rarog's units and the scaffold deleted — DONE 2026-11-18
    - [x] **D.7.5** The unfitted paired run — DONE 2026-11-18
    - [x] **D.7.6** The fit — DONE 2026-11-19
        - [x] **D.7.6.1** The compact kernel's seeds exposed to a tune build — DONE 2026-11-18
        - [x] **D.7.6.2** The centres at 2,000 baked in as the kernel's seeds — DONE 2026-11-19
    - [x] **D.7.7** The classic kernel deleted — DONE 2026-11-19
    - [x] **D.7.8** Repairs from the audit — DONE 2026-11-20
        - [x] **D.7.8.1** ProbCut's exchange bar in exchange units — DONE 2026-11-19
        - [x] **D.7.8.2** The table's depth for quiescence and evaluation-only entries — DONE 2026-11-19
        - [x] **D.7.8.3** The root's moves ordered by the kernel's own scorer — DONE 2026-11-19
        - [x] **D.7.8.4** Bound lines in short searches — DONE 2026-11-19
        - [x] **D.7.8.5** The interrupted iteration — NO_CHANGE 2026-11-19
        - [x] **D.7.8.6** A helper's previous score at a new game — DONE 2026-11-19
        - [x] **D.7.8.8** Position 305's second divergence from the donor — DONE 2026-11-19
        - [x] **D.7.8.9** The speed register — DONE 2026-11-20
        - [x] **D.7.8.10** A finer kernel unit: the screen — NO_CHANGE 2026-11-20
        - [x] **D.7.8.11** The root's remaining moves re-scored as each is searched — NO_CHANGE 2026-11-20
        - [x] **D.7.8.12** The speed pass before the fit — DONE 2026-11-20
    - [x] **D.7.9** Clock use on the new kernel — DONE 2026-11-20
        - [x] **D.7.9.1** Reckless's time manager, whole — DONE 2026-11-20
    - [x] **D.7.10** The pre-fit read: the repaired kernel against the classic — DONE 2026-11-20
    - [x] **D.7.11** The finishing fit — DONE 2026-11-21
        - [x] **D.7.11.1** The tune build — DONE 2026-11-20
        - [x] **D.7.11.2** The surface files and the activation read — DONE 2026-11-20
        - [x] **D.7.11.3** The registration — DONE 2026-11-20
        - [x] **D.7.11.4** The drivers and their dry runs — DONE 2026-11-20
        - [x] **D.7.11.5** The pilot — DONE 2026-11-20
        - [x] **D.7.11.6** The run — DONE 2026-11-21
        - [x] **D.7.11.7** The read at the stop — DONE 2026-11-21
        - [x] **D.7.11.8** The theta baked — DONE 2026-11-21
    - [x] **D.7.12** The reported score calibrated — DONE 2026-11-21
    - [x] **D.7.13** The gate: the kernel against the classic — DONE 2026-11-21
    - [x] **D.7.14** Adoption and checkpoint — DONE 2026-11-21
    - [x] **D.7.15** If the kernel does not gain — CLOSED 2026-11-21
- [x] **D.8** Simplification programme from the engine review: tests into child files, the instrumentation behind probes, one score module, the board split, visibility, one list and one handle; about 860 source lines fewer and the largest file halved — DONE 2026-11-24
    - [x] **D.8.1** P0: the census as a tool — DONE 2026-11-24
    - [x] **D.8.2** P1: in-file tests into child files — DONE 2026-11-24
    - [x] **D.8.3** P2: one `score` module — DONE 2026-11-24
    - [x] **D.8.4** P3: geometry into one board module — DONE 2026-11-24
    - [x] **D.8.5** P4: split `board/board.rs` — DONE 2026-11-24
    - [x] **D.8.6** P5: delete `trace_decision!` — NO_CHANGE 2026-11-24
    - [x] **D.8.7** P6: the `diag` blocks into probe functions — NO_CHANGE 2026-11-24
    - [x] **D.8.8** P7: visibility follows use, second pass — DONE 2026-11-24
    - [x] **D.8.9** P8: delete the family masks — DONE 2026-11-24
    - [x] **D.8.10** P9: one `ArrayList<T, N>` — NO_CHANGE 2026-11-24
    - [x] **D.8.11** P10: one `Compiled<T>` — NO_CHANGE 2026-11-24
    - [x] **D.8.12** P11: split `search/mod.rs` — DONE 2026-11-24
    - [x] **D.8.13** P12: the adapter boundary, inside D.3 — DONE 2026-11-04
    - [x] **D.8.14** P13: one iterative-deepening driver — NO_CHANGE 2026-11-24
    - [x] **D.8.15** P14: bench and WAC under one suite runner — DONE 2026-11-24
    - [x] **D.8.16** P15: the evaluation's shape — NO_CHANGE 2026-11-24
    - [x] **D.8.18** P17: lints — DONE 2026-11-24
    - [x] **D.8.19** P18: the node frame — NO_CHANGE 2026-11-24
    - [x] **D.8.20** P19: evaluation terms computed for a constant — NO_CHANGE 2026-11-24
    - [x] **D.8.21** P20: the kernel's seeds no search reaches — DONE 2026-11-24
- [x] **D.9** Tablebase policy: probing depth/limits, WDL/DTZ in conversion, recogniser interaction — DONE 2026-11-27
    - [x] **D.9.1** The option and loading repairs — DONE 2026-11-25
    - [x] **D.9.2** The in-search probe after the table cutoff — NO_CHANGE 2026-11-25
    - [x] **D.9.3** The search explosion with tables loaded — NO_CHANGE 2026-11-26
    - [x] **D.9.4** RAR-S93's activation read with tables in the release qualification — DONE 2026-11-27
- [x] **D.10** Large pages on Linux: transparent huge pages for the big tables — DONE 2026-11-27
- [x] **D.11** Originality disclosure before the release cut: the donor material named, the licence settled, the notices shipped with the binaries — DONE 2026-11-30
    - [x] **D.11.1** The donor inventory by licence, on the release head — DONE 2026-11-27
    - [x] **D.11.2** The licence decision — DONE 2026-11-27
    - [x] **D.11.3** The decision carried out — DONE 2026-11-30
        - [x] **D.11.3.1** The Reckless patches and trace tooling untracked — DONE 2026-11-27
        - [x] **D.11.3.2** The rules without Reckless as a donor — DONE 2026-11-27
        - [x] **D.11.3.3** The code made Rarog's own — DONE 2026-11-27
        - [x] **D.11.3.4** The clock's constants fitted on Rarog — DONE 2026-11-30
    - [x] **D.11.4** README's acknowledgements and licence — DONE 2026-11-27
- [x] **D.12** Board review and rebuild: the contract audited, each component read against the donors' boards, rebuilt where another form measures better — CLOSED 2026-12-01
    - [x] **D.12.0** Rarog's own board interactions, and whether Basilisk's leads are Rarog's best options — DONE 2026-11-30
    - [x] **D.12.1** Board contract audit and instruments — NO_CHANGE 2026-12-01
        - [x] **D.12.1.1** Search replay with a verify mode and a stub control, and the engine screen — NO_CHANGE 2026-11-30
        - [x] **D.12.1.2** Two counts on the search's trace: SEE asks and capture generations repeated at a node — NO_CHANGE 2026-11-30
    - [x] **D.12.2** Board review against Stockfish, Basilisk, Reckless and Triumviratus — CLOSED 2026-12-01
        - [x] **D.12.2.1** SEE's king-legality test from aligned sliders — NO_CHANGE 2026-11-30
        - [x] **D.12.2.2** Unmake restoring the derived keys from its record — DONE 2026-12-01
    - [x] **D.12.3** Rebuild behind the board contract — NO_CHANGE 2026-12-01
    - [x] **D.12.4** Board speed read and gate — NO_CHANGE 2026-12-01
    - [x] **D.12.5** The exchange test asks its limit before it looks for a recapturer — DONE 2026-12-01
    - [x] **D.12.6** The minor-piece key removed — CLOSED 2026-12-01
- [x] **D.13** Correction tables shared between threads — CLOSED 2026-12-01
- [x] **D.14** The donor's thread vote on the new clock — NO_CHANGE 2026-12-01
- [x] **D.15** Release packaging from Basilisk 1.11.0 — DONE 2026-12-01
    - [x] **D.15.1** Each download an archive — DONE 2026-12-01
    - [x] **D.15.2** Release notes as a summary and highlights — DONE 2026-12-01
- [x] **D.16** Speed read on game positions: the bench read checked against play, and one more speed pass on the compact kernel if they disagree — DONE 2026-11-24
    - [x] **D.16.1** The game-position speed read — DONE 2026-11-23
    - [x] **D.16.2** The bench read against play — DONE 2026-11-24
    - [x] **D.16.3** One more speed pass on the compact kernel — NO_CHANGE 2026-11-24
        - [x] **D.16.3.1** The kernel's node beside Stockfish's, function by function — DONE 2026-11-23
- [x] **D.17** GitHub-hosted runners as a test lane for self-play SPRTs and tunes — NO_CHANGE 2026-12-02
- [ ] **D.18** The repository pruned to the lean engine and the documents that matter — **RESEARCH / R2**
- [x] **D.19** The pool under a fixed depth: a multi-thread `go depth` that ends — NO_CHANGE 2026-12-03
- [x] **D.20** The clock under `movestogo`: no time losses at cyclic controls — NO_CHANGE 2026-11-30
- [x] **D.21** Work the search does and never reads: the quiet stage first — NO_CHANGE 2026-12-01
    - [x] **D.21.1** The node's threat maps built where they are first needed, with the listed removals — NO_CHANGE 2026-12-01
- [x] **D.22** Strength under a cyclic control against the field, beside plain increment: Rarog and Basilisk in one test — NO_CHANGE 2026-12-02
- [x] **D.23** More of the search's tables shared between threads — NO_CHANGE 2026-12-03
    - [x] **D.23.1** The pawn history shared between threads — NO_CHANGE 2026-12-03
    - [x] **D.23.2** The continuation history shared between threads — NO_CHANGE 2026-12-03

## Phase E — Classical checkpoint and release

- [x] **E.0** Where the remaining strength is: speed, search, evaluation and how they fit each other, against the strongest hand-crafted engines — DONE 2026-11-23
- [ ] **E.1** Attribution checkpoint: B.2.0 review re-run on the B.9/C.11 heads; STC, `10+0.1`, 4T against 2.3.2 and the B.9/C.11 heads; maturity checklist — **V**
- [ ] **E.2** Target gate: ≥50% against Critter 1.6a, Houdini 3, Rybka 4.1 and Fritz 16 at 1T and 4T (Rybka 4.1 replaced Rybka 4, 2026-09-19); the binding arm is 1T — **V**
- [ ] **E.3** Release through the tag-driven flow; 3.0.0 is reserved for the first NNUE release — **M**
    - [x] **E.3.1** Tag-driven release flow — DONE 2026-10-05
    - [x] **E.3.2** Build names: one scheme for `id name`, the start-up line, the files and the build command, and an `sse42` tier — DONE 2026-11-04
    - [x] **E.3.3** The universal x86-64 binary: one release file per OS that picks its tier at start-up, at the single-tier build's speed — DONE 2026-11-04
    - [ ] **E.3.4** Release cut: the version, the `[Unreleased]` changelog reviewed and dated, suites, the release PR squash-merged, the `v` tag pushed on instruction through E.3.1's workflow — **M**
- [ ] **E.4** The hand-crafted evaluation in its donor's shape: the donor, a rebuild or repairs, endgame knowledge and the fit; the classical line's next release if it wins — **R3**
    - [x] **E.4.0** The donor and the form — DONE 2026-11-24
        - [x] **E.4.0.1** The donor's evaluation inside the kernel — DONE 2026-11-24
    - [ ] **E.4.1** The tuner before any fit — **I1**
    - [ ] **E.4.2** Endgame knowledge — **R2**
    - [ ] **E.4.3** The king-danger index rebuilt in the donor's structure — **R2**
    - [ ] **E.4.4** The evaluation rebuilt in `sf_11`'s form — **I2**
        - [ ] **E.4.4.1** The parity port — **I2**
        - [ ] **E.4.4.2** Its cost and its tree — **V**
        - [ ] **E.4.4.3** The sweep and the tune — **R2**
        - [ ] **E.4.4.4** The gate — **V**
    - [ ] **E.4.5** The fitting method: an admissible objective — **R3**
- [ ] **E.5** The kernel's own mechanisms priced on the clock, under the rebuilt evaluation — **R3**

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
<!-- end of generated board -->
