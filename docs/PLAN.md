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
starting point. Phases are lettered (A–I) so that no new identifier collides
with any retired number cited in the ledger, the analyses or source comments.

## 1. Objective and gates

**Objective.** Make Rarog the strongest engine we can build, in two stages:

1. **Classical stage.** With the hand-crafted evaluation, beat the strongest
   HCE-era engines in the maintainer's own pool: **Critter 1.6a, Houdini 3,
   Rybka 4.1 and Fritz 16**. Rybka 4.1 replaced Rybka 4 by maintainer
   decision 2026-09-19: the same engine with bug fixes. The 2026-09-11
   baselines below measured Rybka 4; against Rybka 4.1, 2.4.0 scored −131 in
   the Super Rating Tournament (RAR-M54).
2. **NNUE stage.** Train networks on Rarog's own data only, then reach the
   **CCRL top 100**, and later the top 50.

**The pre-NNUE goal (maintainer decision 2026-11-18).** Before the NNUE
stage, the target is **Stockfish 16 with `Use NNUE=false`**, its last
hand-crafted evaluation: get as close to it as possible, and beat it if it
can be done. The meter is Rarog's gap to it, read head to head and in a
rated field. On 2026-11-18 Rarog 2.7.0 is **160 below** it in a 13-engine
field and **−164.8** [−187.1, −143.6] head to head at `3+0.03` 1T (RAR-M89).
RAR-M91 (2026-11-22) reads the merged kernel 100.2 below it in a twelve-engine
round robin, **−103.3** [−121.0, −86.0] head to head.
RAR-M93 (2026-11-26) reads the `d9` head, `master`'s fingerprint, 96.7
below it in a six-engine round robin, **−101.1** [−121.0, −81.8] head to
head: unchanged since D.7. Basilisk's rebuilt evaluation stands 76.5 above
it there.
On 2026-11-21 the adopted kernel is **96.6 below** it in the same field,
pinned at RAR-M89's ratings, and **−100.6** [−119.4, −82.3] head to head
(RAR-M90).
Since 2026-12-03 it is Phase E's end (maintainer): Rarog above it and
first among hand-crafted engines, gated at E.11. The four-engine gate
below is unchanged; it is E.12.2 (E.2 until 2026-12-03).
*Direction of 2026-12-04 (maintainer):* at Phase E's end Rarog is the
strongest hand-crafted engine in the world, measured and not assumed. No
rating list rates any Stockfish with its network off (CCRL and CEGT, read
2026-12-04), so the meter stays Rarog's own: head to head against
Stockfish 16 HCE, and first in a field of the strongest hand-crafted
engines. That field stands at or above every listed one: Stockfish 16 HCE
is 60 above Stockfish 11 in it (RAR-M95), where CCRL Blitz's best
hand-crafted entry, a Stockfish build of July 2020, is 45 above it. E.11.2
is the gate, and E.12.4 asks the lists to rate the release. The gate
holds four reads of the pair, each with its interval above zero: one
thread at `3+0.03` and at `10+0.1`, four threads, and one longer control
(maintainer decision 2026-12-04: the last two bind it). RAR-M95
(2026-12-03) reads 2.8.0 **−107.1** [−125.6, −89.1] head to head, and the
unfitted port of Stockfish 11's evaluation is +79.4 ± 10.3 over 2.8.0
(RAR-E77). **E.17.3's meter (RAR-M99, 2026-12-18) reads the rebuilt and
fitted engine +28.6 ± 6.4 above it at `3+0.03` and +37.3 ± 11.2 at
`10+0.1`,** one thread. **The gate (RAR-M103, 2026-12-24) is met:** +55.0 ± 8.6 on
four threads, +55.0 ± 10.8 at `40+0.4`, +74.8 ± 9.5 over the last classical
Stockfish master and +10.0 ± 3.0 over Basilisk 1.13.0. **The field, RAR-M100 (2026-12-19):** Rarog first
of twelve by the point estimate, 17.6 [+6.2, +28.3] above Stockfish 16
HCE and 6.2 [−5.5, +18.3] above Basilisk 1.12.0, a lead not resolved; the
other nine are beaten. *Direction of 2026-12-19 (maintainer):* those nine
are tested no more, and first place is tested against Basilisk and
Stockfish 16 HCE, with one match against the last classical Stockfish
master, which no field has held (E.11.2, item 3).

**The classical target gate (E.12.2).** Colosseum rating tournament, the
maintainer's fixed pool with Houdini 3 added, `3+0.03`, UHO book, no
adjudication, at least 400 games per pair, measured **both at 1 thread and at
4 threads**. The gate is met when Rarog's head-to-head score against each of
the four named engines is at or above 50% at 1T and at 4T, with the 95%
interval of the pooled four-engine score excluding a loss. Ratings inside that
pool are relative; CCRL numbers do not transfer to this control (see
`analysis/endgame_occurrence_tournament_2026-09-05.md`).

**The NNUE target gate (G.10).** A CCRL 40/15 or Blitz list rating inside the
top 100, established by CCRL's own testing after a public release.

**Originality (maintainer direction 2026-12-22).** Phase E's release is an
engine whose search and hand-crafted evaluation are a Rust reimplementation
of Stockfish's, and it says so (E.12.3). Phase F makes them Rarog's own
before the network. The NNUE stage is Phase G since that day, and the phases
after it are H and I (HISTORY's number map).

### Where we start (measured, 2026-09-04 to 2026-09-11)

| Fact | Value | Source |
|---|---|---|
| Head-to-head at `3+0.03`, 600 games each, Rarog **2.4.0 release** | Houdini 3 **−224 ±29**, Critter 1.6a **−184 ±27**, Houdini 1.5a **−179 ±24**, Fritz 16 **−147 ±24**, Rybka 4 **−99 ±25**; Basilisk 1.10.0 −23 ±20, Basilisk 1.9.3 **−9 ±22**; Rarog 2.3.2 **+70 ±20**, Rybka 3 +82, HIARCS 14 +106, Shredder 12 +185 | RAR-M45, Colosseum `5e539523`, 2026-09-11 |
| Head-to-head at `3+0.03`, **4T**, 400 games each | Houdini 3 **−169**, Fritz 16 **−149**, Critter 1.6a **−109**, Rybka 4 **−73**; Basilisk 1.10.0 **+25**, Rarog 2.3.2 +45, Rybka 3 +79. Performance rating 3034 against a frozen 3003. **4T is the easier arm for three of the four targets**, by 26 to 75 Elo | RAR-M46, Colosseum `dfb84c19`, 2026-09-11 |
| Search deficit with Rarog's own evaluation | **−247.97 ± 10.89 Elo** at equal time on the 2.4.0 release head, evaluation proved constant, no adjudication (RAR-O03). Non-mate depth from the PGN 14.94 against 16.33 (the recorded 19.68 against 20.65 mis-attributed Black-to-move openings; corrected in RAR-O03, 2026-10-03). The superseded −250.8 was adjudicated and is not comparable | RAR-O03; `analysis/ablation_results.md` for the ablation |
| Where the search deficit lives | LMR plus shallow-depth pruning explain **272 ± 18** of it, near-additively; everything else about 30 | matched ablation, mask 160 |
| Evaluation deficit with the same search | Stockfish's classical HCE beats Rarog's frozen evaluation inside Stockfish's search by **+99.2 ± 16.6 Elo at equal nodes** (RAR-O07, 2026-10-21), from +181.7 ± 19.0 at Phase C's start (RAR-O05) | RAR-O05, RAR-O07 |
| Speed | **3.19 MNPS pooled median** at bench 13, PGO pext 1T, ±0.2% instrument resolution (best-of 3.21, which is the 3.22 previously recorded); Basilisk 3.71; board work 24% of time, evaluation 29%, search loop 23% | RAR-M48; RAR-M36, RAR-M44 |
| Conversion | **88 draws and 19 losses** after holding a piece-up advantage for 12+ plies, in 3,600 games against the six HCE-era engines on the **2.4.0 release** games — 24.4 and 5.3 per 1,000, unchanged from the 2026-09-04 pool's 57/12 in 2,400 (23.8 and 5.0). Basilisk 1.9.3 in the same tournament: 94 and 12. **RAR-M47's surplus-over-Basilisk reading is not reproduced and is retired**; the stable finding is Rarog's own rate, 80 of the 88 draws by fifty-move or repetition with material in hand; a third independent sample reads 24.2 and 3.3 per 1,000 (RAR-M54, 1,200 games against the same six) | RAR-M49 (release re-read, tournament `5e539523`); RAR-M54 (Super Rating Tournament, 42 engines); instrument RAR-M47 |
| Fingerprint | `bench 13` **1,951,663 / EBF 2.216** on `search-rebuild` at engine source `d47bfec` since 2026-12-16 (E.17.2: RAR-S149's theta baked into the search's seeds after RAR-S150's gate and long control passed), reproduced at `7f8d772` (2026-12-18, the clock's theta baked, RAR-R53); before it 2,817,446 / EBF 2.264 at engine source `55b628b` since 2026-12-12 (E.16.1: dead material scored as a draw below the root, the port's one recorded departure in the tree from Stockfish, which the oracle has too; RAR-R44), unchanged by the rebuilt board (`7882f9c`, 2026-12-14); before it 2,875,125 / EBF 2.265 since E.15.4 (2026-12-12: the compact kernel removed, Stockfish's search the only one, its count the oracle's for the same commands); before it 4,391,755 / EBF 2.341 on `e4-rebuild` since E.4.4.2 (2026-12-04, `2a827c5`: the kernel on Stockfish 11's classical evaluation); before it 3,694,298 / EBF 2.324 at engine source `64993ff`, on `master` as `b862256` since PR #21 (2026-11-23), as `9195663` since PR #22 and as `70ac02e` since PR #23 (2026-11-24, no behaviour change), as `db51df6` since PR #24 (2026-11-27: the tablebase option repairs and Linux large pages, the fingerprint unchanged), as `7b9e9d8` since PR #25 (2026-11-30: the search code and the clock made Rarog's own, the fingerprint unchanged), as `f474222` since PR #26 (2026-12-01: the exchange test and unmake made faster, the fingerprint unchanged), as `44671dc` since PR #27 (2026-12-01: the correction tables shared between threads, one thread unchanged, the fingerprint unchanged), as `0c0e9ec` since PR #28 (2026-12-01: release archives, the search unchanged), and as `4c91371` since PR #29 (2026-12-01: three removals of unread or twice-computed work, the fingerprint unchanged), as `60b37dd` since PR #30 (2026-12-02: D.22's read, documentation only, the fingerprint unchanged), as `e81a366` since PR #31 (2026-12-03: the tree pruned, no engine input changed), and as `f7ee461` since PR #32 (2026-12-03: Rust 1.100.1, the fingerprint unchanged) (D.6.29: quiescence scores a stalemate in Stockfish's narrow form, kept by RAR-S139 on the maintainer's decision); before it 3,374,901 / EBF 2.316 at engine source `91bc561` since 2026-11-22 (D.6.7: the ply cap at the donor's 240, its score bands with it, kept by RAR-S138); before it 3,390,842 / EBF 2.317 at engine source `16f93cb`, on `master` as `94d7f72` since PR #20 (2026-11-22) (D.7.11.8: RAR-S135's centres at 2,000 baked into the kernel's seeds; before it 3,320,355 / EBF 2.317 at `4271031`, D.7.8.3: the root ordered by the kernel's own scorer, kept by RAR-S132; before it 3,348,508 / EBF 2.329 at `e363908`, D.7.8.2: quiescence and evaluation-only entries at the donor's depth, kept by RAR-S131; before it 3,278,226 / EBF 2.313 at `e63b652`, D.7.8.1: ProbCut's exchange bar at the donor's scale, RAR-S130; before it 3,488,485 / EBF 2.336 at `d23b9cf`, D.7.7: the classic kernel deleted, the compact kernel's fingerprint since D.7.6.2, `73966eb`, unchanged; before it the classic kernel's 9,067,595 / EBF 2.479 at `9d7b42f`, D.6.31: a count is a move made, the null move not counted, as Stockfish and Reckless count, RAR-S125; before it 8,935,848 / EBF 2.480 at `0814689`, D.6.30: a proven win kept against a later iteration, repair case 1, `analysis/d630_mate_screen_2026-11-13.md`; before it 9,077,016 / EBF 2.481 at `ba1d2cd`, D.6.8: each position counted once, RAR-S124; before it 11,477,040 / EBF 2.537 at `aee0b3b`, on `master` as `89b4a92`, PR #17, D.6.7: every line bounded at twice the iteration's depth, RAR-S122; before it 13,038,236 / EBF 2.540 at `ee0b3e4`, D.6.2: quiescence and ProbCut generate the quiet queen promotion, RAR-S108; before that 11,946,003 / EBF 2.547 at `72c4e60`, D.6.1: castling classed quiet, RAR-S107; before that 15,625,852 / EBF 2.563 at `1450340`, D.5.5: `Hash` at any size moved every slot, RAR-S106; before that 14,749,043 / EBF 2.564 at `3a16fbb`, D.6.15: a draw verdict takes no correction; before that 13,987,223 / EBF 2.565 at `9fb525e`, C.10's search tune on the frozen evaluation; `rustc 1.100.1` on `master` since 2026-12-03 (PR #32), the same instructions as 1.100.0, RAR-P74; `rustc 1.100.0` from 2026-11-13, RAR-P58) | RAR-S105, RAR-P58, RAR-P74 |

Both halves of the engine have room of the same order. The search half is
attacked first because it is the larger measured single item, because a
stronger search produces better self-play labels for every later evaluation
refit, and because the selectivity stack is where the interaction problem is
worst: LMR, move-loop pruning, histories and correction feed each other, and
the evidence says increments to the current co-adapted optimum measure zero
while an unfitted wholesale rewrite lost. The plan therefore rebuilds the
search as a **coherent architecture adopted as a unit, seeded from a donor,
fitted locally, gated in clusters**, with the evaluation frozen until the
search checkpoint. The evaluation programme then does the same for the
evaluation families, with the search frozen, and a joint re-fit closes the
classical stage.

### Elo budget, stated so it can be wrong

| Programme | Measured deficit | Planned recovery | Basis |
|---|---:|---:|---|
| B search | 251 equal-time (247.97, RAR-O03) | 120–200 | selectivity explains 272; a Reckless-shaped stack fitted locally. **Measured at B.9: 272 ± 14 recovered**, G(0) −247.97 → +24.24 ± 8.01 (RAR-O04): above the band, the head beats the oracle |
| C evaluation | 182 same-search at equal nodes, 266 at equal time (RAR-O05; RAR-O02's 329 was the 2.3.2 evaluation); 129 at equal nodes after C.3 (RAR-O06); **99 at C.11 (RAR-O07)** | 100–160 | six families, whole-surface refits, endgame conversion. **C.0 (2026-10-05):** C.0's screen supports two family clusters (king safety, winnability and scale), not six, and its prior for the family clusters together is 30–90 (`analysis/eval_programme_2026-10-05.md`). **C.3.6 (2026-10-09):** C.2's refit and C.3's king unit closed 52 ± 26 of the 182 in the same search (RAR-O06); one reading does not split them, and the refit is not a family cluster. The band is corrected at C.11 by RAR-O07's measurement (registered 2026-10-11), never by an estimate. **Measured at C.11 (RAR-O07, 2026-10-21): 82.5 ± 25.2 recovered at equal nodes**, +181.7 → +99.2 ± 16.6: below the planned 100–160 and in the upper half of C.0's 30–90 prior for the family clusters; Rarog's own strength gain over Phase C is read by C.11's pool gauntlet and E.12.1 (E.1 until 2026-12-03), not by this meter |
| D clock, SMP, robustness | unmeasured | 15–40 | Reckless-shaped node-fraction TM; 4T quality |
| D.7 search shape | 22.5 ± 7.9 at equal clock against Phase B's donor as it is (RAR-O08, match 5); tree shape at equal work +3.5 ± 8.4 (RAR-O09), so most of it is not shape; the speed and clock shares are unread | 0–70 | conditional on D.7.2's reads or the maintainer's decision: the kernel in the donor's whole form, seeded from the hybrid's configuration and fitted. Equal strength is accepted (maintainer decision 2026-11-13), so the band starts at 0. **2026-11-19:** built and fitted once, the kernel reads +56.8 ± 9.5 over its donor's seeds (RAR-S128) and about +50 over the classic by a sum of two reads; repairs, clock use and a finishing fit follow, and D.7.13 is its one gate. **2026-11-21:** the gate accepts (RAR-S136, H1 at 520 pairs), with +67.0 ± 8.1 at `10+0.1` and +73.3 ± 8.1 at four threads against the classic; adopted the same day (D.7.14), the kernel reads 3,508.1, 96.6 below Stockfish 16 HCE and +63.5 over 2.7.0 in RAR-M89's field (RAR-M90) |
| Speed inside B and C | — | 10–30 | per-node cost of the new search and evaluation modules. **B.9:** the B head is 26.2% slower than 2.4.0 in pooled bench NPS (RAR-P35), after B.7 won back about 20% inside B (+35.5 Elo, RAR-S98); B's gates already include that cost and that recovery, so this row recorded nothing of B's separately and now applies to C. **C.12** owns the recovery (added 2026-10-13) |
| E classical line | none left at `3+0.03` and `10+0.1` on one thread: 28.6 ± 6.4 and 37.3 ± 11.2 **above** Stockfish 16 HCE (RAR-M99, 2026-12-18), and 55.0 ± 8.6 on four threads and 55.0 ± 10.8 at `40+0.4` (RAR-M103, 2026-12-24); before the rebuild 101.1 below head to head at `3+0.03` (RAR-M93, 2026-11-26); 107.1 for 2.8.0 (RAR-M95), about 103 over four reads | 33–143 as first written; 82–182 since the port's +79.4 was measured | the sum of its steps' bands, 88 at their middles: E.4.4 +55 [+30, +80] (RAR-O13), E.7 0–25, E.8 3–10, E.9's static fit 0–12 and its tune by games 0–8, F.4 0–8 (Phase E's table, 2026-12-03). Inferred and not measured, and the bands are not independent: at their middles the head ends about 13 below the goal. **Re-planned 2026-12-04** (`analysis/e_replan_2026-12-04.md`): E.4.4's unfitted port read **+79.4 ± 10.3** (RAR-E77), near the top of its band, which leaves about 24, inferred. Over the port the steps' bands sum to 3–103, 53 at their middles: the margin block 0–20, E.6 0–8, E.7 0–25, E.8 3–10 and the donor's later terms 0–12, E.9's static cycles 0–12 and its tune by games 0–8, F.4 0–8. At the agent's own expectations they sum to about 31, against the 32 that an interval above zero needs. **Void as a sum since 2026-12-12:** it started from the compact kernel, which the search's rebuild (E.15) replaces; E.17.3's meter re-bases it (2026-12-18, Phase E's front matter) |

**Corrected at B.9:** the search programme alone recovered more than its
band, and the B.9 head scores at least 50% against all four E.12.2 targets at 1T
(RAR-M64: Houdini 3 55.4%, rating 3,286.5 on the held scale); 4T is not
measured. The C and D bands stand until their checkpoints. As first written:
if those bands are right the classical head lands within reach of Rybka 4.1
and Fritz 16 and near Critter; Houdini 3 may only fall in the NNUE stage. Each
programme's checkpoint re-measures its deficit meter so a miss is seen as a
miss and the budget above is corrected rather than defended.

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
     scoring is added to `fixed_budget_probe.py`, not a second runner).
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
    *Phase E (2026-12-03):* its meter is the head-to-head against
    Stockfish 16's hand-crafted evaluation (section 3), read at E.17.3
    and E.11; each other meter is read again where a named decision
    uses it (`docs/rules/measurement.md`), and E.12.1 lists which.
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
| `R3` | Frontier causal/architecture research | programme investigations (B.0, C.0, G.0), cluster design |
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
| The classical evaluation changes only by a registered unit: frozen 2026-10-22 at engine source `9fb525e`, and since the maintainer's decision of 2026-11-24 rebuilt in `sf_11`'s form by Phase E (E.4.4), which lands through E.17.3's gate; then Phase G's network | C.11 in `local/docs/archive/PLAN-closed-2026-10-22.md`; RAR-E73; E.4.4 |
| The evaluator does not read the halfmove clock; the search damps its value by the clock, stores the damped value in the transposition table and varies the table's key with the clock (one step to thirteen plies, then one every eight), so a served evaluation differs from a fresh one by at most 13/189, about 7%, of the undamped value; the repetition key ignores the clock (restated 2026-12-13, maintainer decision; until the port the table stored the raw value under a key without the clock) | `tests/evaluator.rs` (`evaluator_raw_eval_does_not_depend_on_the_halfmove_clock`), `tests/draw_semantics.rs` (`the_halfmove_clock_is_not_part_of_the_position_identity`); RAR-E76; `analysis/e161_guards_2026-12-12.md` §6 |
| The search does not explode (maintainer decision 2026-12-14, in place of a node limit in `bench`). Before the gate of any change to the search's tree, the evaluation or their constants (first E.17.2, then E.9's fits and tunes and F.4's blocks, and at E.11), the candidate is read once on RAR-R45's 280 positions under its frozen rule: none unfinished at depth 20 within 30 million nodes, no iteration that jumps. At a new fingerprint `bench 13`'s dearest position is looked at too, 15.1% today. A finding is carded before the gate, and opens the bench limit again | RAR-R45, its addendum; `growth.py` in `local/analysis/artifacts/e166-2026-12-14/`, under a minute an engine, zero games |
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

### Active workflow register

An agent orients here, not in GUIDE (maintainer decision 2026-11-25):
`python tools/diag/plan_leaf.py` prints this register and where the
current leaf's text is, and `plan_leaf.py <ID>` any other step's.

One row per open leaf in the active phase. The checker requires the state
and class here to match GUIDE's suffix. Phases A to D are closed;
Phase E is the active phase since Phase D closed (2026-12-03), and
`check_guide.py`'s `ACTIVE_PREFIXES` names it. Later phases carry only a
class until they open. The rows are in ascending order, which is the order
of work (maintainer decision 2026-11-03): a leaf added later takes the next
free number of the step it belongs to, and one that must run earlier is
placed by renumbering, never by moving its row. The first open row is
GUIDE's Now (`guide_board.py`). The decisions that ordered Phase D's
work are with its text in `local/docs/archive/PLAN-phase-D-2026-12-03.md`.
Phase E's open steps were renumbered into their order of work on
2026-12-03, the largest expected gains first (Phase E's number map).
They were re-planned on 2026-12-04 (`analysis/e_replan_2026-12-04.md`):
E.6.1, E.6.2, E.11.1 and E.12.4 are new, the gate is E.11.2, and no other
open number changed. The maintainer approved the order the same day
(*Holds*). Re-planned again on 2026-12-12 around the search's rebuild
(E.15, maintainer direction): E.4.4.4, E.7, E.13 and E.14 closed, and
E.15.7, E.16 and E.17 were added. E.15 to E.17 are worked before
E.6 although numbered after it: here the register's order
and the numbering differ. On 2026-12-14 E.4.4 closed and its gate, E.4.4.5, became E.17.3. E.15 was done on 2026-12-12 and its leaves
left the register; E.15.8, the board rebuilt, was added to it on
2026-12-13 and done on 2026-12-14. E.17.1 was done on 2026-12-14 and
left it. E.18, Colosseum CLI 0.6.0 verified before its release and then
adopted, was added on 2026-12-15 (maintainer decision) and is worked after
E.17.2 and before E.17.4, out of its number's place. E.17.4 and E.17.5,
the clock's fit, were added the same day (maintainer decision, on RAR-R50)
and are worked after E.18.4 and before E.17.3. E.18.1 was done on
2026-12-16 and left it, and E.17.2 and E.18.2 to E.18.4 the same day. E.17.4 was done on
2026-12-17 and left it, and E.17.5 and E.17.3 on 2026-12-18, so E.17
is done. E.6.1 and E.6.2 were done on 2026-12-20 and left it, and E.6 with
them, and E.8 the same day. E.9.1 was done on 2026-12-20 and left it, and E.9.2 on 2026-12-21; E.9.3 closed `NO_CHANGE` the same day (RAR-E84) and left it, and E.9.4.1 was done that day (RAR-E85) and left it, and E.9.4.2 after it; E.9.4.3 closed `NO_CHANGE` the same day (RAR-E86, RAR-E88), and E.9.4 with it. E.9.5 closed `NO_CHANGE` on 2026-12-23 (RAR-E90) and left it, and E.9 with it, and E.10 the same day (RAR-R56). E.11.1 closed that day into E.11.2, one run for the meter and the gate, and E.12.2 on the reads on record (maintainer decisions); E.11.2 and E.12.1 were played in one night and are done since 2026-12-24 (RAR-M103, RAR-S152, RAR-E91), and E.11 with them; the release, E.12.3, is the pull request after theirs.

| Leaf | Workflow state | Class | Current decision |
|---|---|---|---|
| E.12.3 | LOCAL_QUALIFIED | M | 2.9.0 is cut on `release-2.9.0` (2026-12-24); the pull request's merge and the `v2.9.0` tag, on the maintainer's instruction, are left. E.3.4 until 2026-12-03 |
| E.12.4 | RESEARCH | M | Added 2026-12-04. After the cut the maintainer asks the rating lists to test the release: their figures are the only measurement of first that is not Rarog's own |

### Current checkpoint

| Item | Value |
|---|---|
| Next release | **Phase F's release** (F.6), its version set at the cut. G.4.1's gain releases after that under Phase G's rule, and 3.0.0 is reserved for the first NNUE release, G.9 (maintainer decision 2026-10-22). |
| Released baseline | **2.9.0** on `master`, released 2026-12-24 from the `v2.9.0` tag, Phase E's release: the search and the evaluation rebuilt and the board written again; fingerprint **1,951,663 / EBF 2.216**. Over 2.8.0 +129.5 ± 17.4 Elo at `3+0.03`, at an SPRT's stop, which leans high (RAR-S151), and by the way of Stockfish 16 HCE about 136 (RAR-M95, RAR-M99); not read against it at a longer control or on four threads (maintainer decision 2026-12-23). Above Stockfish 16 HCE at every control read (RAR-M103); the with-tables activation read passed (RAR-S152). 2.8.0 was released 2026-12-04 from the `v2.8.0` tag on `23b60bc` ("Release 2.8.0", PR #33), an unscheduled release at Phase E's start carrying the kernel D.7 adopted and Phase D's repairs; fingerprint **3,694,298 / EBF 2.324**. Against 2.7.0 by 2.4.0's rule (RAR-M94): +83.0 ± 9.0 Elo at `3+0.03`, +67.9 ± 11.6 at `10+0.1` and +96.6 ± 12.3 at four threads; the with-tables activation read passed (RAR-S144). 2.7.0 (2026-11-13, 9,077,016 / EBF 2.481) read G −7.6 Elo [−14.4, −0.7] against a five-engine field and +10.1 ± 8.7 head to head against 2.6.0 (RAR-M87), shipped for its fixes by the maintainer's decision after the result. 2.6.0 (2026-10-22, 13,987,223 / EBF 2.565) was +153.4 ± 10.7 over 2.5.0 at `3+0.03` (RAR-M76); 2.5.0 (2026-10-05, 11,171,726 / EBF 2.512) +272.4 over 2.4.0 (RAR-M64) |
| Development head | *2026-12-24:* 2.9.0 cut on `release-2.9.0` from `master` at `15c2dcd` (PR #44: E.11 and E.12.1), over `a19d304` (PR #43: the Linux ARM download on musl, a build change alone, RAR-P84); the engine's sources are those of the gate's build, the fingerprint unchanged. E.11 and E.12.1 were done with no engine change: the head is the release head, its gate RAR-M103 and its with-tables check RAR-S152 passed, the display's constants kept (RAR-E91). *2026-12-23:* `master` at `b312a05` (PR #42): E.10 merged, closed `NO_CHANGE` with no engine change; E.11 is worked on `e11-gate`. Before it, the same day, `84aa624` (PR #41): E.9 merged, the fitting tools, the tune build's evaluation options and Phase F's plan; no gain landed and the fingerprint is unchanged. *2026-12-20:* `master` at `1b2b8bf` (PR #38): E.8, its one engine change RAR-E82's repair, merged, the fingerprint unchanged; E.9.1 was done the same day on `e9-evaluation-fit` (RAR-E83, zero games, no engine change). *2026-12-21:* E.9.2 done, the tuner rebuilt on a `texel`-only trace of the port (`b4b6f82`: the production instructions identical, the fingerprint unchanged); E.9.3's first cycle (RAR-E84) was played the same day and landed nothing: no arm of its dose read was above zero, so the engine and the fingerprint are unchanged and the static cycles end; E.9.4.1's screen (RAR-E85) was read the same day, zero games: five of six families pass and the cluster is admitted, and E.9.4.2 built them the same day behind the cargo feature `relational` (`1c2fc44`), off by default: the production build's instructions are identical and the fingerprint is unchanged, so the engine is unchanged until E.9.4.3's gate (RAR-E86). E.9.4 closed `NO_CHANGE` the same day: every cell was past the time line (RAR-E86) and neither cell played regardless read above zero (RAR-E88), so the feature's code left the tree (`c37cc7f`; the last commit that compiles it is `fc5ebec`), the production build's instructions identical and the fingerprint unchanged. *2026-12-22:* RAR-E89's margin block on the fitted Lb evaluation was stopped by the maintainer, the pair 20 Elo under the head after 2,000 iterations; nothing landed, and the engine and the fingerprint are unchanged. *2026-12-23:* E.9.5 closed `NO_CHANGE` (RAR-E90): theta's gate was ended undecided and the seeds stay; the family scales and the endgame half's scale left the code (`ac5ff08`), production's instructions identical and the fingerprint unchanged. *2026-12-18:* `master` at `0ba0402` (PR #36): the rebuilt search, evaluation and board, merged; E.6.1 is next, on `e6-evaluation-speed`, after the tests and CI were cut from 26 minutes (maintainer direction of that day; `docs/rules/engine.md`, *Verification*). Before the merge: `search-rebuild` at `7f8d772`, RAR-R51's theta baked into the clock's seeds (E.17.5, RAR-R53), the fingerprint unchanged, since the clock moves no tree; the clean PGO build `rarog-e175bake-pext-pgo.exe` passed E.17.3's gate the same day (RAR-S151: H1 against 2.8.0, +28.2 ± 8.6 Elo over the pre-rebuild head), so the rebuilt engine was accepted. *2026-12-17:* `search-rebuild` at `27bcd1b`, the search's own stops made tune options for the clock's fit (E.17.4), behaviour unchanged and the fingerprint below reproduced. *2026-12-16:* `search-rebuild` at `d47bfec`, RAR-S149's theta baked into the search's seeds (E.17.2, RAR-S150), fingerprint **1,951,663 / EBF 2.216**. *2026-12-14:* `search-rebuild` at `7882f9c`, the board written again from nothing (E.15.8, RAR-P80), the fingerprint unchanged. *2026-12-12:* `search-rebuild`, cut from `e4-rebuild` with `board-speed` merged (`3e7e777`, the pre-rebuild head, its fingerprint below reproduced), carries E.15's port: the board's generators in Stockfish's order and its Stockfish-form services (E.15.1), and the search at one-thread parity with the oracle (E.15.3), with Stockfish's clock, threads and tablebase use wired to the shell (E.15.2) and the tree-neutral speed pass in (E.15.7); the engine's revision is `2eba1da`, and E.15 was done 2026-12-12. The compact kernel left the tree at E.15.4, and the port is the only search: fingerprint 2,817,446 / EBF 2.264 from E.16.1's one engine change of the same day (`55b628b`: dead material scored as a draw, RAR-R44; RAR-M96's binary is the tree before it), 2,875,125 / EBF 2.265 from E.15.4 to it, each the oracle's count for the same `bench 13` commands (the old kernel's bench on this branch, moved by E.15.1's order, was never declared). Before 2026-12-12: `master` at `23b60bc` ("Release 2.8.0", PR #33, 2026-12-04: the release, Phase E's re-ordering and its reads), and `e4-rebuild` on it for E.4.4 (E.4.4.0 done 2026-12-04: the parity fixture `ed73c361` and the bridge's `clock0` feature `38192a5`, no engine source changed; E.4.4.1 done 2026-12-04: the port of `sf_11`'s evaluation beside Rarog's, `8b58817`, which nothing calls, so the fingerprint is unchanged; E.4.4.2 done 2026-12-04: the kernel on the port and Rarog's own evaluation deleted, `2a827c5`; E.4.4.3 done 2026-12-04: the port's cost read, RAR-P75, and the piece-square sum kept on the board, `e4fa8c1`, the fingerprint unchanged, +1.91% on `bench 13`, RAR-P76; E.4.4.4 in progress since 2026-12-04: `LazyMargin`'s tune range to twice its seed, `cfe3ce5`, and the evaluation's two units named, `2a4d71d`, evaluation units converted once into search units by `to_search_units`, both leaving the fingerprint; the extensions' reach, `c1a7fc9`, reverted by `61618da` after RAR-S147's H0, the engine inputs `2a4d71d`'s again): the compact kernel, the only search since D.7.7 deleted the classic kernel (`d23b9cf`, 2026-11-19); its fingerprint 4,391,755 / EBF 2.341 from E.4.4.2 to E.15.4 (3,694,298 / EBF 2.324 before it, the release's); version **2.9.0** since the release branch (2.9.0-dev before it; PROCESS *Release*, step 6 moves it on); `rustc 1.100.1`, the latest stable (2026-11-25), on `master` since 2026-12-03 (RAR-P74; `rustc 1.100.0` from 2026-11-13). A registration names the revision it builds from and this fingerprint. Change records: `docs/HISTORY.md`; the road to this head is in `local/docs/archive/PLAN-phase-D-2026-12-03.md` |
| Pool position, `3+0.03` 1T | **3,428.8 ± 19.2** (RAR-M73, the C head, 2026-10-21), **+142.3 ± 24.8 over the B.9 head's 3,286.5 ± 15.7** (RAR-M64; 2.4.0 rates 3,001): Houdini 3 +172.8, Critter 1.6a +231.5, Fritz 16 +256.2, Rybka 4.1 +330.2, so all four E.12.2 targets pass at 1T; Rarog 2.4.0 +363.2 |
| Pool position, `3+0.03` 4T | **3,433.7 ± 19.3** (RAR-M74, the C head, 2026-10-21), **+93.7 ± 25.5 over the B.9 head's 3,340.0 ± 16.7** (RAR-M66): Houdini 3 +171.7, Critter 1.6a +242.2, Fritz 16 +249.1, Rybka 4.1 +350.3, all four E.12.2 targets pass at 4T. **Thread scaling fell:** in games the C head is 9.2% slower than the B.9 head at 4T while 29.8% faster at 1T (4T/1T 2.60 against 3.72; Colosseum CLI 0.4.0's figures), and its 4T performance is only +4.9 over its 1T rating (B.9 +53.5); held for D.2 |
| Pool position, wider field, `3+0.03` 1T | **3,478.9 ± 15.1** (RAR-M75, the C head, 2026-10-22): fourth in a round robin of nine with Houdini 3 and Critter held; Dragon 1 3,628.7, Stockfish 11 3,568.2, Houdini 6.03 3,498.5 (head −9 ± 32), Komodo 13.3 3,416.6 (head +53), Komodo 10.4 3,387.4, Houdini 4 3,303.2 (held 3,310). **CCRL-equivalent:** Blitz 1CPU **3,475 ± 82** (the held scale near 1:1 with it here; about 70 below CCRL Blitz's top-100 cut), 40/15 1CPU 3,407 ± 78 |
| Pre-NNUE goal, `3+0.03` 1T | **Stockfish 16 `Use NNUE=false`** (maintainer decision 2026-11-18, PLAN section 1); since 2026-12-03 it is Phase E's end, Rarog above it and first among hand-crafted engines, gated at E.11. **Met 2026-12-24 (RAR-M103):** the head reads +55.0 ± 8.6 over it on four threads (2,000 games) and +55.0 ± 10.8 at `40+0.4` (1,000), +74.8 ± 9.5 over `SF_classical` (2,000) and **+10.0 ± 3.0 over Basilisk 1.13.0** (20,000), the last two at `3+0.03`; no fault or time loss. **Before it, the rebuilt engine (`7f8d772`) reads +28.6 ± 6.4 above it head to head** over 4,000 games, +37.3 ± 11.2 at `10+0.1` over 1,000, and +20.0 ± 9.6 above Basilisk 1.12.0 (RAR-M99, 2026-12-18; the meter, not the gate). **Against Basilisk 1.13.0's release candidate the head (`fb617de`) reads +5.0 ± 9.5 over 2,000 games at `3+0.03`, level within the read** (RAR-M101, 2026-12-22, played by Basilisk's project at Hash 64 and a 20 ms margin); 1.13.0 reads +28.0 ± 9.3 over Stockfish 16 HCE on the same openings, and by the maintainer's direction of that day it is the Basilisk Rarog is compared with, beside Stockfish 16 HCE. **In the field (RAR-M100, 2026-12-19, 20,369 games of a stopped twelve-engine round robin): 3,611.8** [3,602.1, 3,620.0], first by the point estimate, Basilisk 1.12.0 3,605.6 (the lead +6.2 [−5.5, +18.3], not resolved) and Stockfish 16 HCE 3,594.2 (+17.6 [+6.2, +28.3]); fourth is Sirius at 3,553.0. Before the rebuild, the adopted kernel (`d713kern`) **3,508.1** [3,499.9, 3,516.4] against its **3,604.7**, **96.6 below**, head to head **−100.6** [−119.4, −82.3]; fourth of fourteen, behind Berserk 4.7.0 HCE 3,543.6 and Stockfish 11 3,542.4, ahead of Ethereal 14.40 HCE 3,466.9 and Houdini 6.03 3,461.7; over 2.7.0 +63.5 in the field and +78.3 [+60.6, +96.4] head to head (RAR-M90, 2026-11-21, the field pinned at RAR-M89's ratings). 2.7.0 was 160 below and −164.8 head to head (RAR-M89, Basilisk's BAS-M18, 2026-11-17/18). RAR-M91 reads the merged build again in a twelve-engine round robin (2026-11-22, 52,800 games): **3,500.6** [3,495.1, 3,506.3], **−103.3** [−121.0, −86.0] head to head, fourth of twelve, Komodo 14.1 placed at 3,468.8. RAR-M93 reads the `d9` head (2026-11-26, 9,331 games of a stopped six-engine round robin): **3,502.3** [3,492.6, 3,511.4], **−101.1** [−121.0, −81.8] head to head, unchanged since D.7; Basilisk's rebuilt evaluation (`41d952f`) 3,578.8, **−77.2** [−96.4, −58.4] head to head for Rarog. RAR-M95 reads 2.8.0 (2026-12-03, a six-engine round robin, 12,000 games): **3,485.4** [3,477.5, 3,493.7], **−107.1** [−125.6, −89.1] head to head; Stockfish 16 HCE 3,600.4, Basilisk's build of that day 3,586.4, Stockfish 11 3,540.3, Berserk 4.7.0 HCE 3,537.6, Houdini 6.03 3,474.0. **Since 2026-12-04** the goal is first among hand-crafted engines in the world, measured (section 1); the unfitted port is +79.4 ± 10.3 over 2.8.0 (RAR-E77), so about 24 below Stockfish 16 HCE head to head, and in the field about 36 below it and 21 below Basilisk's build, inferred until E.17.3's meter. That inference was the compact kernel's. Since 2026-12-12 the line is the rebuilt search, which unfitted reads **−50.7 ± 9.1** against the pre-rebuild head at `3+0.03` and −33.5 ± 11.3 at `10+0.1` (RAR-M96): about 75 below Stockfish 16 HCE head to head with the two inferences chained, no game; E.17's fit and then E.17.3's meter re-base it. The public lists' best hand-crafted entries, read 2026-12-04: on CCRL Blitz at one CPU a Stockfish build of July 2020 at 3609 and Stockfish 11 at 3564, the hundredth engine at 3541; on CCRL 40/15 Stockfish 11 at 3491; none rates Stockfish 16 with its network off (`analysis/e_replan_2026-12-04.md`) |
| Search deficit | *2026-12-12:* the figures below are the compact kernel's against other searches. The port's search is Stockfish's own at `feb944e2`, equal to the oracle's at one thread (E.15.3), so rule 10's search meter has no object as defined until it is rewritten (*Holds*). Before: the head is **+59.8 ± 8.1** over Stockfish classical's search on Rarog's evaluation, the bridge returned as time odds, and **−22.5 ± 7.9** against Reckless's search, Phase B's donor unchanged (RAR-O08, 2026-11-13); the second figure bundles tree shape, clock use and kernel speed; at equal work the shape reads level, `reckless-hce` +3.47 ± 8.37 (RAR-O09, 2026-11-14). Earlier meter, through a slower bridge: G(0) +24.24 ± 8.01 against the oracle (RAR-O04), from −247.97 at 2.4.0 (RAR-O03) |
| Evaluation deficit | **+99.2 ± 16.6 Elo at equal nodes** (RAR-O07, 2026-10-21): Stockfish's classical HCE over Rarog's frozen evaluation inside Stockfish's search, from +181.7 ± 19.0 at Phase C's start (RAR-O05), 82.5 ± 25.2 closed. The donor's remaining king signal is the index's structure (RAR-E72, RAR-E73); Phase G supersedes the classical evaluation, and an evaluation change under a fitted search follows PROCESS |
| Speed | *2026-12-20:* E.6's neutral changes read **+5.01%** [+4.66, +5.36] nodes a second on pooled PGO `pext` builds, 2.91 M to 3.05 M on `bench 13`, +5.11% on `avx2` and +4.15% [+1.91, +6.40] on 200 game positions (RAR-P83). Before them the fitted engine's node took 347.8 ns, 1.124 times Stockfish 16 HCE's 309.4 in the same session (RAR-P82); after them about 1.07 to 1.08 times, inferred. *2026-12-14:* the rebuilt board (E.15.8) reads **+17.19%** [+16.69, +17.69] nodes a second on pooled PGO `pext` builds, 2.75 M to 3.23 M on `bench 13`, and +18.74% on `avx2` (RAR-P80); this is the port's first PGO read. On game positions its node takes 334.0 ns, 1.087 times Stockfish 16 HCE's 307.3 in the same session (RAR-P81). *2026-12-12:* every figure below is the compact kernel's or an older search's. E.15.7's tree-neutral pass made the port's `bench 13` **19.6%** faster, 1.342 s to 1.122 s or 467 ns to 390 ns a node (plain `pext` builds without PGO, best of 15 interleaved rounds on an idle host, the ranges disjoint), the tree unchanged. In RAR-M96's games, 14 at a time and not a timed read, the port ran 2.23 M nodes a second against the pre-rebuild head's 2.12 M at `3+0.03`, 1.2 plies deeper without mate scores (18.10 against 16.91) on 6.0% less time a move. Before: the adopted kernel in games at `3+0.03` 1T (RAR-M90, Colosseum CLI 0.5.0): **1.92 M** nodes a second against 2.7.0's 1.96 M in the same games (−2.5%, another build), 2.2 plies deeper (16.33 against 14.14 without mate scores) at the same 66 ms a move. Against `d7classic` (RAR-S136): level at `3+0.03` (1.83 M against 1.82 M), −3% at `10+0.1` (1.91 M against 1.97 M), +3% at four threads (8.26 M against 8.00 M). No pooled bench read across the two kernels, whose bench trees differ (D.7.14); D.7.8.12's speed pass +2.71% pooled NPS before the fit. Earlier: the C head +28.92% pooled-PGO bench NPS over the B.9 head (RAR-P39) |
| Conversion | *2026-12-24,* in RAR-M103's games by the same count: Rarog fails 4.9% to 7.1% of its endings a piece up against the two Stockfish builds, which fail 10.0% to 13.3%, but **8.5% of 6,196 against Basilisk 1.13.0, which fails 4.8% of 5,114** against Rarog; whether those endings were winning is unread (F.2). *2026-12-20,* the rebuilt engine in RAR-M99's `3+0.03` games, by chance and not by game (RAR-E80): of 1,819 games with a persistent piece-up in an ending it failed to win **6.0%**, its opponents 9.2% of 1,385 (Stockfish 16 HCE 11.4%, Basilisk 1.12.0 5.2% against Rarog's 6.4% in the same games, not told apart). Resolved, no defect. Before the rebuild: the adopted kernel 20.6 draws and 2.8 losses per 1,000 games after a persistent piece-up (161 and 22 of 7,800, Poisson 95% 17.6–24.1 and 1.8–4.3; RAR-M90), against 2.7.0's 15.4 and 3.2 in RAR-M89's games; most of the rise is in the ending (131 draws against 82). The kernel also wins more (3,487 games against 3,103) and the count is a game, not a chance, so a worse rate was not shown. Earlier: the C head 13.8 and 0.0 (RAR-M73), 2.4.0 24.4 and 5.3 |
| Harness | **Colosseum CLI 0.7.0** (`v0.7.0`, `cab6d10`; Windows x64 executable SHA-256 EA16D94D…5957DA), pinned 2026-12-22 with one set of Python tools shared with Basilisk (`analysis/colosseum_cli_070_adoption_2026-12-22.md`): `tools/colosseum.py`, `nps.py`, `nps_pool.py`, `datagen.py`, `spsa_read.py`. Speed is read on game positions, no longer on `bench 13`; gates play 15 games at once, a removal's bracket is `[-5, 0]`. Before it 0.6.0 (`3ae2fd2`, 2026-12-16, E.18.3); a clock figure read on 0.5.0 is not compared with a later one |
| Active experiment | None is open. The last, **RAR-E91** (E.12.1), registered and read 2026-12-24, zero games: the display's refit moves the printed score by at most 4.3% against a frozen 5%, so the constants stay. Before it, **RAR-M103** (E.11.2) and **RAR-S152** (E.12.1), registered 2026-12-23, before any game, one command and the maintainer's run: the head against Stockfish 16 HCE on four threads (2,000 games) and at `40+0.4` (1,000), against `SF_classical` (2,000) and Basilisk 1.13.0 (up to 20,000) at `3+0.03`, each met by an interval above zero, and 1,500 endgames with tables against 2.8.0; predicted +28, +38, +20 and +5 Elo. Read 2026-12-24: +55.0, +55.0, +74.8 and +10.0, every read met, and the tables passed. Before them, **RAR-R56** (E.10), registered 2026-12-23, before any outcome was read, zero games: whether a search that spends its whole maximum in a won ending costs wins, from 29,648 stored games and from won endings searched again at 18 times their clocks; predicted an excess of +0.3 Elo at `10+0.1`, serious with 0.08. Read the same day: not serious. All 73 games with such a search were won, none was lost on time, and at the longer clocks the maximum is reached less often (7.1% of 1,200 against 9.4%). Before it, **RAR-E90** (E.9.5), registered 2026-12-22, before its tune build and any reading: one rule 7c tune of 58 evaluation coordinates at the head, the first on Colosseum CLI 0.7.0 and the maintainer's run, then theta against the seeds on the tune build by PROCESS's rule for a tune and 2,000 games at `10+0.1`; predicted +4 Elo at the gate, which passes with 0.45. Prepared and handed over the same day: the tune build at `35f1197` reads the fingerprint, all 58 coordinates are live, and a smoke of 120 games ended clean. The tune stopped quiet at its first checkpoint, 2,000 iterations, on 2026-12-23 (60,000 games; no fault, rail or clamped arm; the largest z 2.59 in size against the line 3.33; its own read of its gain −12.4 Elo, null SD 9.1, which is not a gate). Theta's audit names four full-step movers and no rail, the explosion read has no finding, and theta's `[0,3]` SPRT was ended undecided by the maintainer the same day at −0.9 ± 4.6 Elo (nElo −1.5 ± 7.8, LLR −0.58 between ±2.94) after 7,648 of at most 80,000 games, no fault or time loss; the longer control is unplayed, nothing lands and the scales left the code (`ac5ff08`). Before it, **RAR-E89** (E.9.3), registered 2026-12-21 on the maintainer's decision, before its tune build and any reading: PROCESS's margin block of 65 coordinates on RAR-E84's Lb vector, one rule 7c run (the maintainer's), then theta against the defaults over 3,000 games with the line at +13 Elo, and gate 2 against the head only at or above it; predicted a return of +5 Elo, the line reached 0.1. Stopped by the maintainer 2026-12-22: the tune was live at 2,000 iterations (its own read +10.9 Elo), and the fitted evaluation with those margins read −20.0 ± 9.7 Elo against the head over 2,000 games, the refit returning nothing measurable; the tune ended at iteration 2,023 with the registered return read and gate 2 unplayed (a deviation, recorded), and nothing landed. Before it, **RAR-E88** (E.9.3, E.9.4.3), registered 2026-12-21 on the maintainer's word, before its one build and before any game: three fixed reads of 3,000 games each against the base at `3+0.03`, RAR-E84's shortest arm with its tempo put back to 28 (line −5.4 Elo, half of that arm's loss) and RAR-E86's pawn-pair and piece-term cells played regardless of the time line (line zero: a cell above it keeps its families for E.9.5's surface); nothing lands by it; predicted −7, −5 and −4 Elo. Played 2026-12-21: the tempo-held arm −8.7 ± 7.1 (below its line), the piece terms −5.9 ± 7.0 (below zero), the pawn pairs stopped by the maintainer at 2,077 games reported, −14.9 ± 8.9 (a deviation, recorded); no cell is kept and the linear arms stay closed. Before it, **RAR-E86** (E.9.4.3), registered 2026-12-21 before any fit of the cells: the five admitted families' cells fitted with every present weight held, four cells read as a dose of 3,000 games each against the base and the best gated at `[0,3]` if above zero; predicted −4 to −1 Elo a cell, a cell landing 0.12. It was read 2026-12-21, no game played: the four cells pass the field filter, the parity check, the explosion read and the tree read, and every cell is past the time line of −0.9% nodes a second, before the one change allowed (C5 −2.22%, CP −2.14%, CQ −1.88%) and after it (C5 −2.54%, CP −1.05%, CQ −1.55%), so by the frozen rule none is played; the form's cost was removed by a rework (`6a40fcd`, `fc5ebec`) and the families' own code still costs about 2.5% of the node. Their strength in games was unmeasured until RAR-E88. Before it, **RAR-E87** (E.9.5), registered and read 2026-12-21, zero games, on the tune build: 58 of 58 coordinates move the bench and none runs away; the floor is 8; the mobility scale reads curved, by one solve past the floor (251 at 0.75 against 242 to 245 elsewhere), and the king's scale, the tempo, the lazy gate and the endgame half's scale monotone, so by the frozen rule the tune's preparation opens; bench nodes and WAC are not Elo. Before it, **RAR-E85** (E.9.4.1), registered 2026-12-20 and read 2026-12-21, zero games, the relational forms' screen on the cycle's corpus over the seeds: every method gate passes; A, B, E, G and I pass (nets +0.166%, +0.093%, +0.027%, +0.081%, +0.058%) and F does not (+0.007%); the five together read a joint net of **+0.338%** (bound +0.319, line 0.10%) and beat the surface on the field's rows, so the cluster is admitted and handed to E.9.4.2; evidence layer held-out loss, no strength. The fitted vector moves 281 existing slots by 131 units root-mean-square and its cells without that travel read −0.54% on the field's rows, so E.9.4.3 fits the cells with every present weight held and reads a dose before any gate. Before it, **RAR-E84** (E.9.3), registered and played 2026-12-21: static cycle 1 on 640,000 games of the port against itself, four arms read as a dose against the seeds over 3,000 games each: L7 −10.8 ± 7.2 Elo, L8 −13.3 ± 7.4, Lb −21.7 ± 7.8, K −1.3 ± 7.1, no fault or time loss (predicted +2, +1, −6 and +2; the two short linear arms wrong in sign). No arm is above zero, so by the frozen rule nothing was gated and the cycle lands nothing; held-out loss improved with the travel on the port's games and on the field's while the games worsened with it. Before it, **RAR-E83** (E.9.1), registered and read 2026-12-20, zero games: the objective of the first static fit. No link passes the order test whole (under 10 pawns of piece material 2.8.0's evaluation leads the port on 85,156 field games under every link), so the tie rule names K linear in the phase and the direction runs the cycle; RAR-E81's refitted king danger gains **+0.404% ± 0.038** of held-out loss on the field and joins the cycle as a candidate arm. Before it, **RAR-E82** (E.8), registered and read 2026-12-20, zero games: the bishop-and-knight mate valued below every richer win, a repair confined to its ending; promotions to a minor from won positions fall from 185 and 172 of 200 to none, `bench 13` unchanged, no strength claimed. Before it, **RAR-E81** (E.8), registered and read 2026-12-20, zero games: the survey's bounded king-safety curve adds +0.015% ± 0.005 of held-out loss over the port's danger refitted, against a line of +0.10%, and is carried nowhere; its inputs as 14 linear terms add +0.140% ± 0.012 and go to E.9.4.1. Before it, **RAR-O16** (E.8), registered and played 2026-12-20: `9587eeeb`'s evaluation inside Rarog's search against Rarog's own at equal nodes, **+6.3 ± 9.5 Elo** over 2,000 games (predicted +3 [−11, +17], inside), under its +10 line, so the donor's later terms are not ported. Before it, **RAR-E80** (E.8) was registered and read 2026-12-20, zero games: E.8's endgame items 1 to 4 closed. Before it, RAR-P82 and RAR-P83 (E.6) were registered 2026-12-19 and read by 2026-12-20, zero games. Before them: **RAR-R55**, registered and played 2026-12-19, for information: Basilisk's clock constants in Rarog against theta on one tune build, **+1.0 ± 7.8 Elo** at `10+0.1` over 2,000 games (predicted 0 [−6, +6], inside) and **−4.1 ± 7.0** at `3+0.03` over 3,000 (predicted −5 [−11, +1], inside), no fault or time loss: not told apart, theta stays, nothing is owed. Before it: **RAR-S151** (E.17.3), registered, amended and played 2026-12-18: the fitted port (`7f8d772`) against 2.8.0, the `[0,3]` SPRT at **H1** after 856 games (+129.5 ± 17.4 Elo at the stop, which leans high; predicted +88 [+60, +115], a miss above), so the rebuilt engine is accepted; against the pre-rebuild head **+28.2 ± 8.6** over 2,000 games (predicted +6 [−8, +20], a miss above). **RAR-M99**, the meter beside it, the same day: **+28.6 ± 6.4** over Stockfish 16 HCE at `3+0.03` (4,000 games; predicted −38 [−60, −15], wrong in sign), **+37.3 ± 11.2** at `10+0.1` (1,000) and +20.0 ± 9.6 over Basilisk 1.12.0 (2,000), neither of its rules firing. No fault or time loss in any. Before them: **RAR-R53** (E.17.5), registered and played 2026-12-18: RAR-R51's theta against the engine's seeds on its tune build, **+10.6 ± 4.8 Elo** at `3+0.03` over 6,000 games (nElo +19.3 ± 8.8; predicted +9 [+2, +20], inside; the fixed gate by theta's whole distance, +13.5), so the gate passes, and **+1.4 ± 5.6** at `10+0.1` over 4,000 (nElo +2.7 ± 10.8, above the harm line −9; predicted +4 [−6, +14], inside); no fault or time loss in either; theta spends 1.15 times the seeds' time through move 20 at both controls; theta baked (`7f8d772`), the fingerprint 1,951,663 unchanged and the clock probe identical to the tune binary's under theta, and E.17.5 is done. Before it: **RAR-R51** (E.17.4, E.17.5), registered 2026-12-17 and its reads done the same day, the tune the maintainer's, **started 2026-12-17** from RAR-R52's start A (`rarog-e174startA-tune.exe`, surface `e174clockA`) and **stopped quiet at its first checkpoint, 2,000 iterations, on 2026-12-18** (60,000 games; no fault, time loss, rail or clamped arm; the largest z 2.59 in size against the line 3.06; its own read of its gain +3.8 Elo, null SD 2.6), theta's audit finding no full-step mover, rail or reversal: one rule 7c run over 23 of the ported clock's 50 constants at `3+0.03`, nine of the budget's and fourteen of the search's own stops (tune options since `27bcd1b`); the wire found every readable surface coordinate live, the ten named dead dead and no setting that ends the engine, the seeds on Colosseum CLI 0.6.0 spend 114 ms a move in their first ten moves where they spent 95 on 0.5.0, and both runs of 120 games were clean; frozen: theta over the seeds +9 Elo, 80% band +2 to +20, and a read of 4,000 games at `10+0.1` under a harm line of −9 nElo. With it: **RAR-R52** (E.17.5), registered and played 2026-12-17: where the tune starts, two candidate starts against the seeds on Colosseum CLI 0.6.0 at `3+0.03`, 4,000 games each, no fault or time loss and both wires holding: RAR-R50's spending profile carried to 0.6.0 **+9.7 ± 5.9 Elo** (nElo +17.7 ± 10.8; predicted +7 [−3, +17], a hit), RAR-R50's three numbers as they were +2.8 ± 6.1 (predicted +5 [−9, +19], a hit), so by the frozen rule the tune starts at the profile (maintainer direction 2026-12-17: a tune starts from the best state known); the figure is carried nowhere, theta's gate being against the seeds. Before it: **RAR-S150** (E.17.2), registered and played 2026-12-16: RAR-S149's theta against the port's seeds on one tune build, **+29.3 ± 4.9 Elo** at `3+0.03` over 6,000 games (nElo +52.3 ± 8.8; predicted +20 [+6, +45], inside), so the gate passes, and **+30.7 ± 7.6** at `10+0.1` over 2,000 (nElo +61.6 ± 15.2, above the harm line −13); no fault or time loss in either; theta baked (`d47bfec`), the fingerprint 1,951,663 / EBF 2.216, and E.17's fit of the search is done. Before it: **RAR-S149** (E.17), registered and read 2026-12-14, its tune started that night and **stopped quiet at its first checkpoint, 2,000 iterations, on 2026-12-16** (60,000 games; no fault, time loss, rail or clamped arm; the largest z 3.24 in size against the line 3.60; the tune's own read of its gain +30.0 Elo, null SD 7.2, which is not a gate), and theta's audit and explosion read followed on 2026-12-16 (seven full-step movers, no rail; nothing unfinished, two iteration jumps by the contract's clause (b) that the seeds make a ply later), which the maintainer ruled not an explosion, so the gate of 6,000 games and the `10+0.1` read are registered as **RAR-S150** and read above: one rule 7c run over 159 constants of the ported search at `3+0.03`; of its zero-game reads the wire found 159 of 160 coordinates live and no runaway tree, rule 8's sweep opened the tune (floor 9; `LmrTableScale` curved), a move-quality sweep found no point better than a seed and was not the better instrument by its frozen criterion, and the smoke of 120 games was clean. **RAR-M98** (E.18.1), registered 2026-12-15 and played 2026-12-16: Colosseum CLI 0.6.0's pre-release build `566cca9` on Colosseum's recovery tune at the default overlap met every frozen line: 45,000 games with no fault and the journal rule clean, the gate at H1 after 289 pairs (+45.9 ± 18.8 Elo over the detuned start; the synchronous tune's read +57.7 ± 22.4, and the two cannot be ranked), slot fill 0.9998 and 6,154 games an hour, 1.25 times the synchronous run's; it accepts nothing for Rarog and is reported to the CLI project as verified. **RAR-R50**, registered and played 2026-12-15: RAR-S149's read of 4,000 earlier games found the port spending 21% and 24% less time than the pre-rebuild head through move 20 (0.61 to 0.63 of the base against 0.80; RAR-R34 read a like contrast at +30.0 ± 8.8 on the old kernel), so the port's clock reshaped to the head's spending played the port's own, 4,000 games at `3+0.03`, and reads **+17.6 ± 6.1 Elo** with no fault and no time loss, its wire holding at 1.285 times the seeds' time through move 20 against the 1.22 asked: the port's clock is misfit at `3+0.03`, nothing is baked, and by the frozen use the agent recommended the clock's fit before E.17.3's gate, which the maintainer decided the same day (E.17.4, E.17.5, on Colosseum CLI 0.6.0); RAR-R49 played it first on 2026-12-14 and says nothing, its reshaped clock spending 1.138 times the seeds' time through move 20 against the 1.15 its wire asks (+1.7 ± 8.3 Elo, not used). Before them: **RAR-E79** (E.16.5), read 2026-12-14, no new game: the printed score refitted to the port. Before it: **RAR-S148** (E.16.4), read 2026-12-14: the port with tables passes, every clean tablebase win won and no time loss in 5,000 games; −28.4 ± 9.0 Elo against the pre-rebuild head in whole games at `3+0.03`, context. Before it: **RAR-R48**, read the same day, zero games, the port with tables. **RAR-M97** (E.16.3), read 2026-12-14: the port at four threads loses no game on time and keeps no reserve; four threads +171.5 ± 10.0 Elo, 1.40 doublings [1.26, 1.55]. Before it: **RAR-R46** and **RAR-R47** (E.16.2), read 2026-12-14: no time loss on the cyclic controls, the first iteration's guard restored, the fail-high stop rejected. Before them: **RAR-P80**, read 2026-12-14 (E.15.8), zero games: the rebuilt board accepted at +17.19% on `pext` and +18.74% on `avx2`, the tree identical, 1.04 times Basilisk's board's time on one recorded search. RAR-P79 closed unread 2026-12-13. **RAR-R44**, read 2026-12-12 (E.16.1), zero games: two draw rules the port does not carry, each behind a switch on 240 positions, 305 drawn roots at four depths, 1,588 endings at 100,000 nodes and 400 elementary mates; dead material as a draw is confined and keeps the tables' result on 13 positions against 3 without it (p = 0.021), and is restored; the draw verdict without a correction reads 8 to 7 and stays out. **RAR-M96**, played 2026-12-12 (E.15.6): the rebuilt search unfitted (`2eba1da`, 2,875,125) against the pre-rebuild head (`3e7e777`, 4,391,755), both PGO, one thread: **−50.7 ± 9.1** Elo at `3+0.03` over 2,000 games (nElo −86.2 ± 15.2; predicted −85 [−140, −30], inside) and **−33.5 ± 11.3** at `10+0.1` over 1,000 (nElo −64.0 ± 21.5; predicted −70 [−130, −15], inside); no time loss or fault; it accepts nothing and sizes E.17's fit. **RAR-O15**, played 2026-12-12 (E.15.5): the evaluation's scale into Stockfish master's search, `HceScale` arms against 1024 on the oracle at 100,000 nodes a move: 512 **−62.5 ± 14.1** Elo, 724 −12.2 ± 14.5, 861 −4.0 ± 9.8, 1218 −0.0 ± 9.7, 1448 −4.2 ± 13.9, 2048 **−53.6 ± 15.0** (861 and 1218 over 2,000 games, the others 1,000); no arm reads above 1024, so **the scale is 1024**. A zero-game read on the oracle at depth 13 (`local/analysis/artifacts/e15-scale-2026-12-12/`): the scales nearest the network's population by rule rates and residual widths are 1024 to 1448; at 1024 the null move's entry condition holds at 0.43 of the network's rate, the furthest of the evaluation-coupled rules, the LMR alpha-evaluation clamp 0.67, reverse futility 0.93 to 0.95, razoring and the futility rules 0.95 to 1.07. **E.15's parity**, 2026-12-12: at one thread `nodes_at_depth 12` on the 200 game positions equal to the oracle's on 200 of 200 in node count, best move and score (8,417,410 nodes), the 40 bench positions at depth 13 on 40 of 40 (2,350,061), and the two sequential runs without clearing between positions (8,722,327 and 1,935,164); no divergence after the three dependency branches were merged. RAR-S145 to RAR-S147, RAR-R42 and RAR-R43 below read the compact kernel; E.4.4.4 closed with it 2026-12-12, and E.16.6 reads the stall again on the port. Before: **RAR-S147**, H0 2026-12-06: the extensions' reach (`c1a7fc9`) against none, both under theta, `[-5,5]` on one tune build, **Elo −2.3 ± 4.1** (nElo −4.1 ± 7.3) after 8,698 games, no fault or time loss; predicted 0 nElo [−4, +4], a narrow miss on the harm side; reverted by `61618da`, the fingerprint 4,391,755 again. **RAR-R42**, read 2026-12-05: E.4.4.4's stall card, zero games; the two caps past twice the depth end the decided-ending stalls and are not confined; no repair chosen. **RAR-S146**, H1 2026-12-05: RAR-S145's theta against its seeds, the `[0,3]` SPRT on one tune build, **+5.9 ± 3.4 Elo** after 14,156 games, no fault, predicted +3 [−1, +8]; the fit is kept. **RAR-S145**, stopped quiet at 2,000 iterations 2026-12-05: E.4.4.4's margin block over 69 coordinates, the tune's own gain +6.4 Elo (null SD 4.0), 48 time losses of one burst accepted by the maintainer; theta baked would make `bench 13` 900,908,018, nearly all of it bench position 15. **RAR-E78**, read 2026-12-04: the Syzygy screen on the port, no family handed to E.8, 4.4% of RAR-E77's games reaching a drawn position the port reads beyond ±100. **RAR-P77**, registered 2026-12-04 and closed the same day as an observation: the port's node beside Stockfish 16 HCE's, block by block, zero games. Read 1 done 2026-12-04, shares of the port's samples: the search side 46.89%, the evaluation 23.85%, the table 7.26%, the board 21.04%; the evaluation's excess over Stockfish 16's sits in its entry and set-up (8.18% of the node against 4.05%), not in a term. Its timed passes ran twice on 2026-12-04 and both runs tripped the read's stop rule (a pair of passes 1.6% to 3.6% apart in each), so its figures are ranges over four readings: the port's node **1.25 to 1.27** times Stockfish 16 HCE's (402 to 406 ns against 319 to 325), 41 to 45 Elo at RAR-M92's price, inferred; the evaluation +19 to +21 ns over Stockfish 16's, all in its entry and set-up, its terms level; the search side +78 to +81. **Phase E re-planned** 2026-12-04 (`analysis/e_replan_2026-12-04.md`), the order approved by the maintainer the same day with the gate's four-thread and longer-control reads binding it; the gate's longer control is decided at E.11.1 (*Holds*). **RAR-E77**, played 2026-12-04: rule 8's unfitted paired run, the port of `sf_11`'s evaluation in the compact kernel against Rarog 2.8.0 at `3+0.03`, 2,000 games, **+79.4 ± 10.3 Elo** (nElo +121.3 ± 15.2; predicted +85 [+72, +98], a hit), no fault or time loss, the port 4.1% faster in the games and 0.32 plies deeper; the unit is cleared for its fit and +79.4 is the unfitted figure E.17.3 re-bases on. **RAR-O14**, played 2026-12-04: `sf_11`'s evaluation at halfmove clock 0 inside the kernel (the function E.4.4.1 ports) against the head at 186,000 nodes a move, 2,000 games, **+79.0 ± 10.8 Elo** (predicted +78 [+62, +94], a hit), so the port is written and +79.0 is its equal-node prior until rule 8's paired run (E.4.4.4). **RAR-P75**, read 2026-12-04: the port's node rate +15.4% against the `clock0` bridge and +2.4% against the head's on a tree 1.164 times its size; one repair before the tune, the piece-square sum kept on the board, **RAR-P76** +1.91% on `bench 13`, kept (E.4.4.3). The 2.8.0 release reads, RAR-S144 and RAR-M94, passed 2026-12-04. Phase D closed 2026-12-03; what it carried forward is in the open retry map of `docs/EXPERIMENTS.md`: D.19's and D.9.3's search explosion at G.6, D.23.2 and D.23.1's retry at I.5, D.14's vote at a read at eight threads or more |

### Holds and obligations

- **Cross-engine review before resuming roadmap work.** Read the
  [cross-engine review](../analysis/cross_engine_review_2026-12-10.md).
  Bring the maintainer a short list of relevant suggestions and the
  cheapest checks for each. Agree which, if any, to schedule before
  starting work from the review.
  *Read against the rebuild, 2026-12-12:* its item on Rarog's
  capture-exchange and gives-check costs is easier and more relevant,
  since Stockfish's move loop, now ported, computes a check hint for each
  move and hands it to make, which fires RAR-P63's trigger; pin and
  blocker reuse is easier once the board keeps them for the port, and the
  second king-shelter slot was E.6's, read −0.65% and rejected on
  2026-12-19 (RAR-P82). Basilisk's endgame and
  fitting checks are unchanged (E.8, E.9.1 to E.9.3), the shared
  throughput read stands and is cleaner with Rarog's node counted as
  Stockfish counts it, and the TT layout and shared-history items are moot
  for Rarog, which takes Stockfish's whole. The review's open stall
  decision is moot (E.4.4.4 closed).

| Open hold / obligation | Resume or resolve when | Must be resolved before |
|---|---|---|
| Originality, resolved 2026-11-30 (D.11 done): what Rarog took from Reckless (AGPL-3.0 since 2026-01-26) is kept as ideas by maintainer decision 2026-11-27 (PLAN D.11.2); Reckless is not a donor or named as one in the code or the documents; README credited it for ideas until 2026-12-14. The code is Rarog's (D.11.3.3, `43e6b35`), the patches and trace tool left the tree (D.11.3.1), and 22 of the clock's 23 constants differ from the values taken (D.11.3.4; `TmOverheadMs` 15 is the fit's own optimum). The published history still holds the untracked patches | **D.15.1** shipped `LICENSE` and Fathom's MIT notice in the archives (done 2026-12-01); **D.18** pruned the tree (2026-12-03) and by maintainer decision keeps the public history, which still holds the untracked patches | The release after 2.7.0 |
| Constants not fitted on Rarog (restated 2026-12-12): the port's are Stockfish's 331 by the inventory's census, fitted to a network at long controls. What was unfitted on the compact kernel (D.7.11's *What stays unfitted*, `analysis/d711_fit_2026-11-20.md`: the clock's twenty-three, the two thread spreads, `LazyMargin` against the kernel, sixteen whole-unit seeds, eight seeds no bench reaches) left with the kernel and the old clock | 159 at E.17 (RAR-S149: the 65 evaluation-coupled margins and 94 reduction, history and ordering amounts); at F.4 the whole table again, with the plies and counts, the tied blends and the coarse seeds E.17.1's card left fixed; the time manager's in F.4's block at a longer control (or at E.11.1, if its meter opens the clock), and first at E.17.4 and E.17.5, before E.17.3's gate (maintainer decision 2026-12-15, on RAR-R50's +17.6 ± 6.1 Elo at `3+0.03`): RAR-R51 (2026-12-17) fits 23 of the clock's 50 and names where each of the rest goes | E.17's run; F.4's |
| PROCESS's margin block (*Evaluation change under a fitted search*, step 4: the compact kernel's 69 coordinates with `LazyMargin`) and that procedure's Phase E variant name the old kernel's options: void on the port since 2026-12-12 | **Resolved 2026-12-14:** E.17.1 restated both on the port's 65 evaluation-coupled margins (PROCESS, step 4; `analysis/e171_margin_fit_2026-12-14.md`) | Any evaluation change's registration (met) |
| E.4.4.1, the parity port, waited for RAR-O14 (registered 2026-12-04): the port equals `sf_11`'s evaluation at halfmove clock 0 (E.4.4.0), a function no game had measured, since RAR-O13's `sf_11` arm read the clock. **Released 2026-12-04:** RAR-O14 read +79.0 ± 10.8 Elo at equal nodes | Resolved: at or above +25, so the port is written | E.4.4.1's first engine commit (met) |
| E.4.4.4 waited for the maintainer's choice from 2026-12-06 (RAR-S147 read H0, the repair `c1a7fc9` reverted by `61618da`, the stall open): a rework or the bake of theta without a repair, and whether `bench 13` and the PGO profile keep position 15. *Superseded by the rebuild* (E.15), proposed by the agent on 2026-12-12 and standing unless the maintainer objects: theta and the stall were the compact kernel's, E.4.4.4 is closed, and the stall is read again on the port | Resolved unless the maintainer objects; E.16.6 asks the bench and PGO question again on the port's fingerprint | E.16.6's close |
| The maintainer's own look at what the remote holds after D.18 and at what its two sweeps took (HISTORY, 2026-12-03), promised for after the pull request; D.18 closed before it by the maintainer's word | A file that should stay is named in the document or code that needs it and moved back from `local/`; one that should go is named to the agent | No step waits on it |
| The re-planned order of Phase E (`analysis/e_replan_2026-12-04.md`) was approved by the maintainer on 2026-12-04, and the four-thread and longer-control reads bind E.11.2 by the same decision. Decided the same day as well: inside this phase a flagged evaluation unit that passes gate 1 lands on it and carries its margins to F.4, a unit that fails gate 1 keeping its block (PROCESS, *Evaluation change under a fitted search*, step 4); and, by a later decision of the same day, the evaluation keeps its one conversion from evaluation units into search units and the fits make its constants Rarog's own, so E.9.2's recalculation is dropped. And the margin block is E.4.4.4's one tune, the family scales at E.9.5. **One thing is left open on purpose:** the longer control E.11.2 binds. The maintainer decides it when the phase reaches E.11.1 and asked to be reminded then; the agent's proposal is `40+0.4`. *Decided 2026-12-23 (maintainer): `40+0.4`* (RAR-M103). *Since 2026-12-12:* the margin block named here is void until E.17.1 restates it (above); the evaluation's one tune before the gate is E.17's, and a flagged unit passing gate 1 still carries its margins to F.4 | The agent that reaches E.11.1 asks the maintainer for the control before anything of that step is registered | E.11.1's registration |
| Later phases' text written for the compact kernel (2026-12-12): G.4.1 (the margin block on the kernel's seeds), G.6 (the kernel's wrapper, its whole-unit seeds, the carry of D.9.3, D.19 and RAR-P75's tail), H.1 (the thread spreads), H.3 (the depth thresholds D.7.11 held), I.2 to I.5 (leads read on a Reckless-shaped search, the old clock's constants, the eager threat maps, sharing already Stockfish's form), and section 2's rules 8 (the ablation sweep) and 10 (the deficit meters against the oracle hybrids and Reckless's search) | Rewritten when each is reached, on the port as it then stands; not now | Each step's opening |
| Disclosure of the port (2026-12-12): the search, the picker, the histories, the transposition table, the time management and the threads started as a port of Stockfish's development tree at `feb944e2`, the evaluation of Stockfish 11's, which GPL-3.0 (sections 4 and 5) asks a modified version to say. No other engine is named in the code (`docs/rules/engine.md`, *Names*). **Resolved 2026-12-18** (maintainer decision): README's *Acknowledgements* says that Rarog's search and evaluation started as a Rust rewrite of Stockfish and are developed further on their own, a sentence that stays true as the constants and the forms become Rarog's; README's evaluation highlight no longer claims the old engine's fit; the comments that repeated Stockfish's sentences are rewritten, and `check_comments.py` keeps them so | Both reread against the release's head: done 2026-12-24, the sentence true as it stands and *How Rarog Is Developed* saying *reimplementation* beside it | The phase's release (E.12.3), met |
| Colosseum CLI 0.6.0's release by its project, after E.18.1's report (maintainer decision 2026-12-15: the pre-release build verified first, then the release, then Rarog's adoption of the release). RAR-M98 met every frozen line on `566cca9` on 2026-12-16 and E.18.1 is done, its report handed to the maintainer for the CLI project; `566cca9` was the CLI's `master` on 2026-12-15; its steps 5, 18 and 19 are on a branch not merged, and 6, 7, 8, 9 and 16 are open. Before the tag the release candidate takes the record's cheap checks and the slot check again, about 40 minutes (the agent's recommendation, 2026-12-15: steps 6 and 7 touch what every game shares); the long tune is played again only if the candidate changes the SPSA scheduler. E.17.4, E.17.5 and E.17.3 wait on this release too (maintainer decision 2026-12-15) | **Resolved 2026-12-16:** `v0.6.0` published (`3ae2fd2`, the candidate `7b9d803`'s tree, checked against Rarog that day); the asset's and the executable's digests are E.18.2's card's | E.18.2 |
| E.17.2's runs end on Colosseum CLI 0.5.0 (the clock's fit and E.17.3's gate play on 0.6.0, maintainer decision 2026-12-15): RAR-S149 stopped quiet at 2,000 iterations on 2026-12-16 with its gate and `10+0.1` read still to play, and 0.6.0 refuses to resume a 0.5.0 run directory from the EPD book (exit 2 on its configuration hash, no game played; `analysis/colosseum_cli_060_2026-12-15.md`) | **Resolved 2026-12-16:** E.17.2 closed on 0.5.0 (RAR-S150) | E.18.3's re-pin |
| E.17.2's gate (2026-12-16): the explosion read finds nothing unfinished but two iteration jumps by the standing contract's clause (b), bench position 9 at depth 18 and a game position at depth 20, which the seeds make one ply later and dearer (RAR-S149, *Theta's audit and the explosion read*); by RAR-R45's addendum's own rule theta does not explode, by the contract's words it is a finding, and the bench limit opens again | **Ruled 2026-12-16 by the maintainer:** not an explosion; the gate and the `10+0.1` read are RAR-S150. Open: whether clause (b) stays. Asked by the maintainer the same day, Rarog Fable recommends dropping the jump clause, keeping (a) absolute and adding a tail count against the candidate's own baseline (a finding: over three more positions than the baseline costing over 10 million nodes to depth 20), its line chosen after seeing four stored arms, so to be frozen before its first use; the maintainer decides | The next explosion read (E.9's or F.4's) |

Follow the earliest unblocked leaf in the register's order, which the board's Now shows.

**Order of work** (maintainer direction 2026-12-03, replacing the order of 2026-11-23 and 2026-11-26):
first **2.8.0**, cut from the head without a roadmap step (released 2026-12-04); then **Phase E** as
numbered and whole, the largest expected gains first. **E.4.4**, the evaluation rebuilt in `sf_11`'s
form, with its gate; **E.7** to **E.10** by their bands (Phase E's table), endgame knowledge before
the fit and the search's closing fit last; **E.11**, the gate against Stockfish 16's hand-crafted
evaluation and the hand-crafted field; **E.12**, the phase's release. Nothing is released inside
the phase. The maintainer opened Phase E on 2026-12-03 with this order. **Re-planned 2026-12-04**
on the maintainer's directions of that day (first among hand-crafted engines in the world, by
static fits in cycles, tunes by games and speed; `analysis/e_replan_2026-12-04.md`): **E.6**, the
port's evaluation at the donor's cost, enters between the rebuild's gate and E.7; E.4.4.4's one
tune is the margin block; E.7's removals are refitted in F.4; every static cycle precedes E.9.5;
**E.11** reads a last meter (E.11.1) before its gate (E.11.2); **E.12.4** asks the rating lists.
Two directions of the same day after the approval: the evaluation keeps its one conversion into
search units and the fits make its constants Rarog's own (E.9.2's recalculation dropped); **E.13**, a card on the proved-mate
stop, is new and is worked after the rebuild's gate, out of its number's place.
No open number changed. The maintainer approved the order on 2026-12-04 and bound the gate's four-thread and longer-control reads; the gate's longer control is decided at E.11.1 (*Holds*). `master` is at `f7ee461`
(PR #32, 2026-12-03): the toolchain at Rust 1.100.1, qualified as RAR-P58 qualified the last update
(RAR-P74: the fingerprint exact, the tests and the lints at zero, the two compilers' builds the
same instructions, so no timed read by the maintainer's decision), with PROCESS's toolchain
procedure (*Toolchain and harness notes*: the code compared before any timed read, every minor
release's features surveyed) and the 1.100 survey's three small adoptions
(`analysis/rust_1.100_features_2026-12-03.md`; it defers the large-page allocator's move to a
custom allocator to the next big table). This re-ordering landed with 2.8.0 (PR #33, `23b60bc`).

**Re-planned 2026-12-12** around the search's rebuild (E.15, the maintainer's direction and
decisions of that day; Phase E's *The order*): E.15, E.16 and E.17, whose last leaf
E.17.3 (E.4.4.5 until 2026-12-14) gates the rebuilt engine, then E.6, E.8, E.9, E.10, E.11 and E.12. E.4.4.4, E.7, E.13 and E.14
closed. E.15 was done the same day: the port at one-thread parity with the oracle, the old
kernel removed, unfitted −50.7 ± 9.1 against the pre-rebuild head (RAR-M96). E.16.1 was worked the same day and closed on 2026-12-13
on the maintainer's two answers; E.16.2 to E.16.7 closed on 2026-12-14, and E.16 with them; E.17.1 was done the same day (its card, RAR-S149's reads and the hand-over). E.17.2 was done on 2026-12-16: its tune stopped quiet at its first checkpoint, 2,000 iterations, theta's audit and explosion read followed, the maintainer ruled its finding not an explosion, and RAR-S150's gate (+29.3 ± 4.9 Elo at `3+0.03`) and `10+0.1` read (+61.6 nElo against −13) passed, so theta is baked (`d47bfec`, `bench 13` 1,951,663). RAR-R50's match beside it was played 2026-12-15 and reads the port's clock misfit at `3+0.03` (RAR-R49's, played 2026-12-14, says nothing by its wire); the maintainer decided the same day that the clock is fitted before E.17.3's gate, on Colosseum CLI 0.6.0. E.18.1 was done on 2026-12-16 (RAR-M98, every frozen line met), the CLI released 0.6.0 the same day, and E.18.2 to E.18.4 adopted it, so E.18 is done. E.17.4 was done on 2026-12-17: the search's own stops made tune options (`27bcd1b`), the card, RAR-R51's reads and the hand-over. E.17.5 was done on 2026-12-18: the clock's tune stopped quiet at its first checkpoint, theta's audit was clean, and RAR-R53's gate (+10.6 ± 4.8 Elo at `3+0.03`) and `10+0.1` read (+2.7 nElo against −9) passed, so theta is baked (`7f8d772`, `bench 13` 1,951,663). E.17.3 was done the same day: the rebuilt engine passed its SPRT against 2.8.0 (RAR-S151) and reads above the pre-rebuild head and above Stockfish 16 HCE at `3+0.03` and `10+0.1` (RAR-M99), so E.17 is done. E.6.1 is next.

*2026-12-15* (maintainer decision): E.18, Colosseum CLI 0.6.0, follows E.17.2 (amended the same day; first after E.17) and precedes the clock's fit (E.17.4, E.17.5) and E.17.3, which play on the released 0.6.0: the
pre-release build verified (E.18.1, the CLI project's check before its release), the release, then
Rarog's adoption of it (E.18.2 to E.18.4).

*2026-12-22* (maintainer directions): after RAR-M102 read the head inside the classical Stockfish family
at 100 ms, a step E.19 was added to this phase for some hours, the engine made its own before the closing
fit. By the maintainer's second direction of the day it left the phase. Phase E is finished on the engine as
it is, openly a reimplementation of Stockfish's search and hand-crafted evaluation with the rest Rarog's own
(E.12.3), and that work is **Phase F**, new, before the network. The later phases moved a letter: the network
is Phase G, scaling Phase H, refinements Phase I (HISTORY's number map). The order from here: E.9.5 and E.10 (both closed
`NO_CHANGE` 2026-12-23; E.10 the won ending's long think, the closing fit being F.4's), E.11 (its gate met 2026-12-24), E.12, then Phase F.

## Phase E — The classical line: the evaluation rebuilt, then first among hand-crafted engines

**The goal** (maintainer, 2026-12-03, setting section 1's pre-NNUE goal
as this phase's end): Rarog above Stockfish 16's hand-crafted evaluation
and first among hand-crafted engines. E.11 is its gate. The head's tree
(fingerprint 3,694,298) read −101.1 [−121.0, −81.8] head to head and
96.7 below it in the field (RAR-M93, 2026-11-26, before D.11.3.4's
clock fit and D.12.5's speed-up).
*Since 2026-12-04 (maintainer):* the strongest hand-crafted engine in
the world, measured and not assumed, by three programmes placed so
that none repeats or undoes another. Static fits of the new evaluation
in cycles, at least one on games the rebuilt engine played (E.9.1 to
E.9.3). Tunes by games of what a static fit cannot reach, and of the
search under the new evaluation (E.4.4.4, E.9.5, E.10). Speed, where
Rarog is the slowest engine of its field (E.6, E.7). The re-plan, its
evidence and what it rejects are `analysis/e_replan_2026-12-04.md`;
the maintainer approved its order the same day. 2.8.0 read
−107.1 [−125.6, −89.1] head to head (RAR-M95) and the unfitted port
+79.4 ± 10.3 over 2.8.0 (RAR-E77): about 24 below, inferred. The
rebuilt engine reads 28.6 ± 6.4 above (RAR-M99, 2026-12-18).
*The evaluation is to be Rarog's own* (maintainer direction
2026-12-04): its constants become Rarog's by the fits (E.9.3, E.9.5),
not by a rescaling. It keeps its one conversion from evaluation units
(a pawn is 128 and 213) into search units, 684/1024 (maintainer
decision 2026-12-04, as Basilisk settled it): the fits run with it
fixed and absorb it, folding it into the values would cost precision,
and a network's output needs a scale into the search's unit anyway. A
tune's multipliers are folded into the constants when it lands, so the
engine ships no multiplier but that conversion.
*Neither fit landed* (RAR-E84, RAR-E90; 2026-12-23): Phase E ends on
the port's constants, and the evaluation becomes Rarog's own in Phase F
(F.2).
*The search as well* (maintainer direction 2026-12-18): by the phase's end
every constant is to be Rarog's own, and the search's and the evaluation's
forms are changed where that makes them stronger. On that day 151 of the 261
search parameters the unfitted port shares with the present one had moved
from its value and 110 had not; F.4 owes them (a fit may leave one where it
was).
*Since 2026-12-12 (maintainer):* the search is rebuilt from scratch as a
port of Stockfish's development tree at `feb944e2` (E.15), in Stockfish
master's form whole, Rarog keeping its board, evaluation, UCI shell and
Syzygy layer; exact parity first, adaptations after; the rebuild is the
line even if its unfitted read falls below the old kernel, with one fit of
the evaluation-coupled margins before the evaluation's steps (E.17) and
the closing fit at the phase's end (F.4). The evaluation enters the new
search through E.15.5's conversion, 684/1024 with nothing beside it
(`HceScale` 1024, RAR-O15). The tunes by
games are now E.17, E.9.5 and E.10, and speed is E.15.7, E.16.7 and E.6.

**The order** (re-ordered and re-numbered 2026-12-03, maintainer
direction: the largest expected gains first, and the phase done whole
before its release; re-planned 2026-12-04, and again 2026-12-12 around
the search's rebuild). No release sits inside the phase: 2.8.0 was cut
from the head at the phase's start, unscheduled and without a roadmap
step, as 2.7.0 was (section 4), and the phase's own release closes it
(E.12). This replaces "classical work resumes after the release"
(maintainer decisions 2026-10-22, 2026-11-24 and 2026-11-26). The order
follows what each step would invalidate in another (the packets'
interaction maps), and then the bands:

- The search's rebuild (E.15) first, by the maintainer's direction: every
  later step is read on the search it leaves, and its unfitted read sizes
  the margin fit.
- What the old search guaranteed, owed on the port (E.16), next: its cheap
  checks precede E.17, since a guard restored or a defect found changes
  the trees the fit reads; its long reads, four threads and the cyclic
  controls, do not block E.17.
- The margin fit (E.17) before any evaluation change (maintainer decision
  2026-12-12): an evaluation change moves the populations the margins
  read, and its gate would read seeds fitted to a network. The search is
  fitted twice, here and at F.4, and not once at the end (agreed
  2026-12-14): the first fit of an unfitted search is the large one (+56.8
  to +138.6 on record) and a refit after the evaluation changed is small
  (+4.5 ± 2.9, RAR-S105), while an evaluation read under margins that do
  not fit it can lose by them alone (RAR-E19, −104.5 ± 10.6).
  *Decided by E.17.1, 2026-12-14:* a surface of margins alone is too
  narrow. RAR-S128's +56.8 is a fit of about 230 constants of every kind,
  and by its own read history updates, ordering and reductions carried a
  third of it; RAR-S145's 69 margins, on a search already fitted, read
  about +6. The port's are as unfitted as its margins, so E.17's run holds
  159 constants, the 65 margins and 94 amounts beside them, and leaves
  plies and counts to F.4 (`analysis/e171_margin_fit_2026-12-14.md`).
- The harness's next release (E.18, added 2026-12-15, maintainer
  decision) after E.17.2, whose tune and gate end on Colosseum CLI 0.5.0,
  the runner their run directories resume under, and before the clock's
  fit and E.17.3's gate (maintainer decision the same day): the fit is a
  tune, which the new runner's overlap shortens, and it fits a time
  manager that reads the game ply, which only 0.6.0 hands it from the
  book. E.18 changes no engine input; its long run (E.18.1) is the CLI
  project's verification before its release, and Rarog adopts the
  release, not a pre-release build.
- The clock's fit (E.17.4, E.17.5; added 2026-12-15, maintainer
  decision) before E.17.3's gate: RAR-R50 read the old head's spending
  +17.6 ± 6.1 Elo over the port's own at `3+0.03`, so the rebuilt engine
  is gated with its clock fitted. It follows the search's fit, since the
  best clock depends on how the search turns time into strength, and
  the search is not fitted again after it (E.17.4): F.4's closing fit
  takes the whole table, the clock's constants with it.
- The rebuilt engine's gate (E.17.3), with the meter that sizes the rest
  of the phase. It is a stop point (agreed 2026-12-14): if the fitted
  search is not above the old one, the maintainer decides before any
  evaluation work. And the gap it reads to Stockfish 16 HCE decides how
  much of E.6 to E.10 is done: each step's band and hours are set against
  what is left to E.11.2's line, and a step that is not worth them is left
  out with its reason.
- The neutral pass on the port's evaluation (E.6). It changes no value, so
  it needs no game and stacks with everything, and it rewrites code the
  tuner's trace must then follow.
- Structure before weights: E.8 precedes the static cycles (E.9.1 to
  E.9.3), and the tuner's trace (E.9.2) is written once the
  evaluation's code holds still.
- Every static cycle precedes the evaluation's tune by games (E.9.5):
  a static fit of the linear weights overwrites a family scale tuned
  before it, and after the last cycle nothing does. E.9.5 is the order's
  weakest step, 0 to +8 with nothing on Rarog behind it: it closes without
  a run if its zero-game sweep shows nothing to tune (agreed 2026-12-14).
- The relational forms (E.9.4, added 2026-12-06) are fitted statically
  on the first cycle's corpus and gated against its head, so they
  follow that cycle and precede E.9.5.
- The search's closing fit (F.4) is last, on the evaluation and the node
  the line ends with, over the port's whole constant table: in blocks, one
  run each, never the search and the evaluation in one run (rule 2), since
  the two can cancel each other. The evaluation stays fixed under it.
- A last meter (E.11.1) stands before the gate (E.11.2): a gate run
  on a meter already short is a gate wasted.

Data generation for the first cycle needs only the head E.17.3 gates
and can run on a free night after it.

| Order | Step | Band, Elo at `3+0.03` on one thread | Basis |
|---|---|---|---|
| 1 | E.15, the search rebuilt in Stockfish master's form | **−85 [−140, −30]** predicted unfitted, against the pre-rebuild head; read **−50.7 ± 9.1**, and −33.5 ± 11.3 at `10+0.1` (RAR-M96) | RAR-O08: Stockfish's development search of 2026-11-13 on Rarog's evaluation 53.6 ± 8.2 below Rarog's search, unfitted; the compact kernel +78.3 over that search (RAR-M90) |
| 2 | E.16, what the old search guaranteed, owed on the port | none: correctness and reads | |
| 3 | E.17, the fit of the ported search | **+20 [+6, +45]**, frozen 2026-12-14 (RAR-S149): theta over the seeds on 159 constants. The planning prior of +56.8 to +138.6 held scale misfits this surface does not have | RAR-S128 less its two scale coordinates, about +32 over 228 constants; RAR-S146, +5.9 ± 3.4 for a fitted search under a new evaluation; RAR-O15, the common scale flat from 861 to 1448; RAR-S149's sweeps, no point better than a seed at a fixed budget |
| 4 | E.4.4, the evaluation rebuilt, closed and gated with the search at E.17.3 | **+55 [+30, +80]**, the packet's prior; the unfitted port read **+79.4 ± 10.3** over 2.8.0 inside the compact kernel (RAR-E77) | RAR-O13: `sf_16`'s evaluation +68.8 ± 10.4 on the clock inside the kernel, the kernel unfitted to it |
| 5 | E.6, the port's evaluation at the donor's cost: **done 2026-12-20**, +5.01% nodes a second with the picker's part, no game | 0 to +8 (E.0's lever 5, frozen 2026-11-23) | RAR-P77: the evaluation's entry and set-up are 8.18% of the port's node against 4.05% of Stockfish 16's, +20.5 to +21.0 ns, and its terms level (−1.4 to +0.3 ns); one item of it gave +1.91% (RAR-P76), after which about 14 ns is left, 3.5% of the node, inferred; all on the compact kernel's node, read again on the port at E.16.7 |
| 6 | E.8, the evaluation's structure beside the port's: endgame knowledge and the donor's later terms: **done 2026-12-20**, one correctness repair, no strength | +3 to +10; the later terms 0 to +12, a planning prior | E.0's lever 3; the donor arm's net loss under 10 pawns of piece material (RAR-E74); Basilisk bounds perfect play from the first tablebase position at 4.6 Elo, a prior. `sf_16`'s evaluation read +5.9 over `sf_11`'s with an interval of about ±15.1 (RAR-O13) |
| 7 | E.9, the evaluation fitted: the static cycles (E.9.1 to E.9.3), relational forms (E.9.4), then its constants and family scales by games (E.9.5) | 0 to +12; 0 to +10 for E.9.4 and 0 to +8 for E.9.5, planning priors | E.0's lever 4; Rarog's own data cycles +11.0 ± 4.9 and +6.7 ± 3.7 on its own weights (RAR-E60, RAR-E61). Basilisk's fits of a ported evaluation: two lost to the donor's weights and one cycle on the rebuilt engine's games gained +14.3 ± 5.5 over the second, about +5 net, a prior. Nothing on Rarog prices E.9.5, and nothing anywhere prices E.9.4's forms fitted on game results. *Closed 2026-12-23: nothing landed* |
| 8 | F.4, the search's closing fit over the port's constant table | 0 to +8, a planning prior, void until re-based at its registration | C.10 read +4.5 ± 2.9 after Phase C's evaluation (RAR-S105), a refit of a fitted search |
| 9 | E.11, the last meter and the gate, and E.12, the release and the lists | none; what E.11.1 opens carries its own bands | |

Each band is its step's own, frozen where its packet froze it and
otherwise at its registration. **What they add up to** is void since
2026-12-12. The sum of 2026-12-04 started from the unfitted evaluation
port inside the compact kernel standing about 24 below Stockfish 16 HCE
(about −103 over four head-to-head reads, +79.4; inferred) and ended
about 29 above it at the bands' middles and about 7 above at the agent's
expectations, with E.9.4 outside both sums and the node's cost, 1.25 to
1.27 times Stockfish 16's (RAR-P77), the largest term outside it. That
kernel has left. E.15.6's read re-bases the start: unfitted, the port is
50.7 ± 9.1 below the pre-rebuild head at `3+0.03` (RAR-M96), about 75
below Stockfish 16 HCE with the inference above chained, no game.
*The sum written again, 2026-12-18:* E.17.3's meter reads the fitted
line **28.6 ± 6.4 above** Stockfish 16 HCE at `3+0.03` and 37.3 ± 11.2
above at `10+0.1` (RAR-M99), so the start is past the target on one
thread, and the steps left, E.6 to E.10, add 3 to 68 by their bands
above (planning priors, not independent; *2026-12-20:* E.6 has landed and
E.8 is done, its 3 to 10 out of the sum: its endgame part, the donor's
later terms and the king-safety curve closed without a change, RAR-E80,
RAR-O16 and RAR-E81; E.9 and E.10 are left); they are no longer what the
target at one thread waits for. Four threads were not read. The node's
cost is RAR-P81's. The gate's reads at four
threads and at a longer control bind it (maintainer decision
2026-12-04), so the gate as a whole is harder than its `3+0.03` read,
and nothing prices by how much until E.11.1's four-thread read: the one
four-thread comparison on record is against another Stockfish and inside
its noise (RAR-M83).

**The tunes by games, in their order** (rule 2: evaluation and search
coordinates never share one; re-planned 2026-12-04 and 2026-12-12).
E.17, after the rebuild and before the evaluation's steps: the port's
margins and the reduction, history and ordering amounts beside them, 159
constants, the conversion fixed as their gauge (RAR-S149).
E.9.5, after the last static cycle: the evaluation's constants that no
static fit reaches, and its family scales. F.4, last: the port's whole
constant table in blocks, on the final evaluation and node. Each opens
with rule 8's zero-game sweep. Between them a flagged evaluation change
that passes gate 1 lands on it and F.4 is its margin block; one that
fails gate 1 runs its own on the surface E.17.1 restates (maintainer
decision 2026-12-04, in PROCESS). In hours of the maintainer's host:
each tune 11 to 34 (60,000 games to its first read, 180,000 at its
ceiling), a static cycle 12 to 60 with its data; the phase about 80 to
230 as planned on 2026-12-04, before F.4 became several runs, which are
priced at their registration.

**Number map of the re-ordering** (open steps only; `docs/HISTORY.md`'s
number map repeats it, and a record written before 2026-12-03 keeps the
old number): E.1 is E.12.1; E.2 is E.12.2; E.3.4 is E.12.3; E.4.1 is
E.9.2; E.4.2 is E.8, its Syzygy screen in E.4.4.4; E.4.3 is carried by
E.4.4.1; E.4.5 is E.9.1; E.5 is E.7. E.0, E.3.1 to E.3.3, E.4.0, E.4.0.1
and E.4.4.1 keep their numbers. E.9.3, E.9.5, E.10, E.11 and
E.12 are new. No step was numbered E.6 until 2026-12-04.
*The re-plan of 2026-12-04* (`analysis/e_replan_2026-12-04.md`;
`docs/HISTORY.md`'s map repeats it): no open step changed its number
but the gate. E.6 is new, with E.6.1 and E.6.2. E.11 keeps its number
and has two leaves: E.11.1 is new, and the gate, E.11 until then, is
E.11.2. E.12.4 is new. Work that moved between steps that stay:
E.4.4.4's tune of the scale and the family scales is E.9.5's, and its
endgame candidates are E.8's and E.9.5's; E.7's refit is F.4's; E.8's
two families without evidence are on I.1's list. E.13, the
proved-mate stop's card, is new the same day: it takes the phase's
next unused number, and the register works it after E.4.4.5.
*E.4.4's steps, renumbered 2026-12-04* (E.4.4.0's packet; none had
started, and a record written on 2026-12-03 keeps the old number):
E.4.4.0, the port's definition, is new and done; E.4.4.1 is still the
parity port; E.4.4.2 is new, the switch; the cost step E.4.4.2 is
E.4.4.3; the sweep and the tune E.4.4.3 is E.4.4.4; the gate E.4.4.4 is
E.4.4.5.
*E.9's steps, renumbered 2026-12-06* (maintainer decision; a record
written before that day keeps the old number): E.9.4 is new, the
relational forms, with E.9.4.1 to E.9.4.3; the tune by games of the
evaluation's constants, E.9.4 until then, is E.9.5, so that every
static fit precedes it.
*The re-plan of 2026-12-12* (the maintainer's direction of that day
allowed every remaining step to be rebuilt, re-ordered and re-numbered,
nothing useful dropped; `docs/HISTORY.md`'s map repeats it): no open
number changed. E.4.4.4, E.7, E.13 and E.14 are closed: E.4.4.4's stall
is read again at E.16.6 and its fit's role is E.17's; E.7's node-cost
question is E.16.7's; E.13's probes are E.16.2's; E.14 is folded into
E.15.1. E.15.7, E.16 with E.16.1 to E.16.7, and E.17 with E.17.1 and
E.17.2 are new; E.15 to E.17 are worked before E.4.4.5, out of their
numbers' place.
*2026-12-13:* E.15.8, the board rebuilt, is new and was worked before
E.16.2 (done 2026-12-14); no number changed.
*2026-12-14* (maintainer decision): E.4.4 is closed and its gate, E.4.4.5,
is E.17.3.
*2026-12-15* (maintainer decision): E.18 is new, with E.18.1 to E.18.4, and is
worked after E.17.2 (amended the same day; first after E.17.3), out of its
number's place; no number changed.
*2026-12-15* (maintainer decision): E.17.4 and E.17.5, the clock's fit, are new
and are worked after E.18.4 and before E.17.3; no number changed.

- **E.0 Where the remaining strength is: speed, search, evaluation and how they fit each other, against the strongest hand-crafted engines — `R3`, DONE 2026-11-23.** Added
  2026-11-22 (maintainer request, after RAR-M91). Research only: zero
  games first, no code changed, nothing implemented. It ranks the levers;
  each one it proposes becomes a step of its own, numbered where it runs,
  and E.4 is ranked among them. It runs right after D.6's review and
  ahead of D.8 (maintainer decision 2026-11-22), so its ranking can reorder
  what remains of Phase D, D.12's board rebuild among it; its number
  stays E.0.
  **The question.** The merged kernel rates 100.2 below Stockfish 16 HCE
  in RAR-M91 (−103.3 [−121.0, −86.0] head to head) and 35 to 49 below
  Berserk 4.7.0 HCE and Stockfish 11. Which part of that gap can Rarog
  take, where, at what cost and in which order: the cost of a node, the
  tree the kernel searches, the evaluation, the fit of search and
  evaluation to each other, or elsewhere (clock, threads, tablebases, the
  board), alone or in combination.
  **What RAR-M91's games show** (its record, *Speed and depth by engine*):
  NPS and mean depth a move, Stockfish 16 HCE 2.16M and 25.2, Stockfish
  11 2.22M and 21.8, Berserk 2.41M and 19.8, Ethereal 14.40 HCE 2.99M and
  19.6, Basilisk 1.11.0 1.69M and 18.9, the kernel 1.58M and 15.0, Rarog
  2.7.0 1.52M and 12.7. These are leads, not measurements: each engine
  counts and reports in its own way, and Colosseum's depth includes moves
  with a mate score. Rarog is the slowest of the twelve. Since D.6.31 it
  counts nodes as Stockfish does, so Stockfish 16 HCE's 1.37 times its
  rate is one unit; Rarog's own slope at `3+0.03`, about 145 Elo a
  doubling (RAR-S98, RAR-S99), puts that ratio near +65 if all of it
  could be closed, which is not assumed, since the two evaluations cost
  differently. Depth does not order the field: Basilisk is 3.9 plies
  deeper than the kernel and 94.6 weaker, and the kernel is 2.3 plies
  deeper than 2.7.0 and 79 stronger. Depth is a symptom to explain, not a
  target.
  **Explanations to separate,** each with what already speaks to it:
  1. *The cost of a node:* evaluation, board and memory traffic. The last
     profile is D.7.8.12's (`analysis/d7812_profile_2026-11-20.md`); D.12
     owns the board's part.
  2. *The tree:* the kernel is Reckless's form, built for a network
     evaluation, its margins fitted on Rarog's evaluation at `3+0.03`
     (D.7.11). Against a search built for a hand-crafted evaluation doing
     better here: RAR-O08 put Stockfish classical's search on Rarog's
     evaluation 59.8 ± 8.1 below the head of the day.
  3. *The evaluation:* RAR-O07's same-search meter read 99 at C.11; RAR-O10
     read Rarog's evaluation as more accurate than Basilisk's against
     Stockfish 19, with no read against Stockfish 16 HCE's or Berserk's.
  4. *Search and evaluation together:* the evaluation's scale, noise and
     cost against the kernel's margins; `LazyMargin` not refitted on the
     kernel (*What stays unfitted*); the fit's labels from the B.9 head's
     games (RAR-M67; E.4's method question).
  5. *The instrument:* the node and depth conventions themselves.
  **The cheapest reads, zero games first:** NPS and depth by phase, mate
  moves out, from RAR-M91's database; the kernel's cost by component on
  the bench beside D.7.8.12's profile; RAR-O10's accuracy instrument on
  Stockfish 16 HCE's and Berserk's static evaluations beside Rarog's.
  Games only where they separate explanations, each registered with its
  use named first: the kernel against Stockfish 16 HCE at equal nodes
  (D.7.1.1's per-side budget, corrected for Rarog's driver discarding the
  interrupted iteration, RAR-O09) separates work a node from speed, and
  the same pair with Rarog's clock raised by the measured NPS ratio
  prices speed parity.
  **Leads from Coda** (added 2026-11-23;
  `analysis/coda_read_2026-11-23.md`, *Search and tooling leads*; its
  numbers are its own NNUE engine's short-control SPRTs and order tests
  only): a transition correction keyed by the hash of the last move in
  its position, which Rarog lacks (explanation 4); LMR adjusted by the
  child's static evaluation against alpha, +1.2 ± 1.0 there (2); two
  removals that gained, +1.9 ± 1.8 each, beside switches that record
  each feature's measured cost (2); each thread ordering its root by its
  own latest best move, +1.2 ± 1.4 at four threads (threads).
  **Output:** a short packet in `analysis/`, each lever with its evidence,
  its prior band frozen before any game, the cheapest test that kills it
  and the step that would own it; a lever without a discriminating read is
  listed as unknown, not ranked. The maintainer orders the steps it
  proposes before any is built.
  **The packet, 2026-11-23** (`analysis/e0_remaining_strength_2026-11-23.md`;
  zero games, no engine source changed). Read a move at a time, the leads
  above change: Stockfish 16 HCE searches 1.32 to 1.42 times the kernel's
  nodes a second (1.32 on game positions alone and with 14 running, so
  the gap is the node's own cost and not memory traffic), and 2.7 to 2.9
  plies deeper without mate scores, not ten. A profile of Stockfish 16's
  classical build beside D.7.8.12's puts two thirds of the 117 ns a node
  between them in search-side work (the node, move ordering, histories:
  186 ns against 108), 18 ns in the evaluation and nothing in the board
  (94 against 89). Stockfish 16's classical evaluation is statically no
  more accurate than Stockfish 11's on RAR-O10's instrument (−0.0044
  [−0.0087, +0.0005]); both lead Rarog's by 0.024 to 0.029. Inferred, not
  measured: the −100 is about −63 of node rate and −99 of evaluation
  (RAR-O07) against about +62 for the kernel's tree. The levers it ranks,
  bands frozen before any game: the evaluation in the donor's shape (+25
  to +70, killed by the donor's evaluation inside the kernel reading
  under +25), search-side work a node (+6 to +20), endgame knowledge (+3
  to +10), the fit's data (0 to +12), the evaluation's cost (0 to +8),
  the interrupted iteration (0 to +5: 4.0% of the kernel's time follows
  its last report, which reopens D.7.8.5's question), the search leads (0
  to +8) and the board rebuild (0 to +5, with no strength case left).
  **RAR-M92 is registered**, the one game read: the kernel on 1.35 times
  the clock against Stockfish 16 HCE, 1,600 games, the Elo price of the
  node rate. The equal-node match is not registered: under a node limit
  the kernel's last report covers 73% of its budget. E.0 stays open until
  RAR-M92 is read and the maintainer has ordered the steps the packet
  proposes: RAR-M92; D.16 with D.16.3's profile first; E.4.0 opened by
  the donor's evaluation inside the kernel; E.4's units; D.12 reduced to
  D.12.0.
  **Closed 2026-11-23.** RAR-M92 read the same day: the kernel on
  `4.050+0.041` −43.7 ± 11.8 Elo against Stockfish 16 HCE over 1,600
  games, no fault or time loss, a gain of +58.3 ± 17.3 over the
  baseline's −102.0 ± 12.7 (predicted +55), so 1% of node rate is worth
  about 1.67 Elo against the meter and the speed bands stand. The
  maintainer approved the packet's order the same day, every step keeping
  its number (the register's note of that date): D.16 with D.16.3.1
  first, E.4.0 with E.4.0.1 first, D.8 to D.11, D.12.0 alone with D.12.1
  to D.12.4 held, D.13 to D.17, then Phase E as numbered.
  **Superseded in part 2026-11-23 by D.16.3.1** (the head's fresh
  profile): the gap is 101.5 ns a node, three quarters search side, a
  third evaluation (107.1 against 75.6, not 18 ns), the table −7.3;
  lever 2's band, search-side work a node, is 0 to +6 (0% to 3.6% of
  rate), not +6 to +20: most of the search side is the tree's shape
  and the kernel's own mechanisms.
- **E.3 The release flow: tag-driven releases, build names and the universal binary — `M`/`V`, DONE 2026-11-04.**
  Since the re-ordering of 2026-12-03 this step is the release
  machinery alone, done with E.3.3. The release it was to cut is the
  phase's own, E.12, whose cut is E.12.3 (E.3.4 until then); 2.8.0 is
  cut before it without a step (section 4). Its text follows as
  written, with the numbers of its day: E.2 is E.12.2 and E.3.4 is
  E.12.3.
  Version, changelog, release notes, fmt, debug and
  release suites, clippy, feature builds, fingerprint, PGO assets, ISA
  verification, CI matrix, tag and publish on maintainer instruction. E.2's
  result sets no version (maintainer decision 2026-10-22: Rarog 3 is
  the first NNUE Rarog, G.9; E.2's result is recorded, not a version number;
  2.5.0 was cut at B.10 and 2.6.0 from the C head ahead of E, maintainer
  decisions 2026-10-03 and 2026-10-22). Later classical gains (E.4, G.4.1)
  release after it under Phase G's rule. The release is cut through the
  tag-driven flow of **E.3.1**, which also carries the two workflow checks
  this release owed (tag equals version; one fingerprint asserted across the
  matrix) and may land any time earlier.
  **Decision, 2026-11-13 (maintainer):** 2.7.0 is an unscheduled
  release, cut from the current head before D.7 by PROCESS *Release*
  with no roadmap step of its own; E.3.4 stays in place for E.3's
  release, its version set when it is cut. 2.7.0 brings the fixes in
  `[Unreleased]` and the new executables to users and testers now; a
  kernel D.7 adopts releases as 2.8.0. The condition is no loss of playing strength against 2.6.0,
  read by a registered match before the cut: the last read (RAR-M84,
  2026-11-08, unregistered) had that day's head level with 2.6.0 head to
  head and 13.6 ± 9.9 Elo lower against the shared field, before D.6.2's
  nElo +12.2 ± 6.5. The holds of D.11, D.6.17 and D.6.20 on the cut
  are lifted for 2.7.0 (maintainer decisions 2026-11-13): D.11's
  stands for the release after it, and the review of D.6 after D.7 asks first whether
  D.6.17's tie and D.6.20's clock test survive the new kernel.
  **The read, 2026-11-13 (RAR-M87): a loss.** Against a five-engine
  field the head is G −7.6 Elo [−14.4, −0.7] below 2.6.0; head to head
  it is +10.1 ± 8.7. The maintainer decided after the result, as an
  exception for 2.7.0 and not a release rule, to ship it as it is for its
  fixes. The head leaves about 5% of its clock unspent, a lead for a
  research card, untested. **Released 2026-11-13** as 2.7.0 from the
  `v2.7.0` tag, fingerprint 9,077,016 / EBF 2.481.
    - **E.3.1 Tag-driven release flow — `I1`, DONE 2026-10-05.** `release.yml`
      and `cargo xtask release-check`; 2.5.0 was released through it, nine
      assets at 11,171,726 (run 37284706939). The procedure is
      `docs/PROCESS.md` *Release*; the leaf's text is in `local/docs/archive/PLAN-closed-2026-10-05.md`.
    - **E.3.2 Build names: one scheme for `id name`, the start-up line, the files and the build command, and an `sse42` tier — `I1`, DONE 2026-11-04.** Added
      2026-11-04 by maintainer decision, with E.3.3, ahead of Phase D's
      remaining work. The form is Basilisk's
      (`D:/code/basilisk/cmake/git-version.cmake`,
      `D:/code/basilisk/src/version.cpp`,
      `D:/code/basilisk/cmake/dist-copy.cmake`), so the maintainer's engines name their
      builds alike. The contract:
      - `id name` is `Rarog X.Y.Z` at a release and, while `Cargo.toml`
        holds a `-dev` version, `Rarog dev-<commit date, yyyymmdd>-<8 hash
        characters>`, with `-m` before the hash when the tree differs from
        its commit (Stockfish's form). `RAROG_DEV_ID=<date>-<hash>` fixes
        that part for a byte-identity comparison, since the name is in the
        binary. `id name` never names a tier, a kind or a feature: rating
        lists key on it, and of the library's engines read on 2026-11-04
        Stockfish 12 onward, Reckless, Beast and Basilisk name none of
        them (Ethereal 13.07, Fire 8.3 and Stockfish 10 and 11 named the
        tier).
      - The start-up line names what `id name` does not: the tier and any
        kind or feature (`(pext)`, `(pext, nopgo)`, `(native)`,
        `(pext, tune)`).
      - A file is `rarog-<version>-<os>-<arch>[-<tier>][-<kind>]`: the
        version as `id name` gives it, without a `v` (the git tag keeps
        `vX.Y.Z`); `windows`, `linux` or `macos`; `x64` or `arm64`; on a
        single-tier x64 build its tier (`base`, `sse42`, `avx2`, `pext`,
        or `native` in its place), and no tier on arm64 or the universal
        binary; then the kinds, on anything but a PGO build with the
        default features: `nopgo`, `debug`, the engine's features `tune`,
        `diag` and `texel`, then a candidate arm's own feature, sorted. The release's
        `rarog-v2.6.0-windows-pext.exe` becomes
        `rarog-2.7.0-windows-x64-pext.exe`, and today's
        `rarog-v2.7.0-dev-windows-pext-pgo.exe` becomes
        `rarog-dev-20261104-209b555a-windows-x64-pext.exe`.
      - The tiers are the x86-64 levels: `base` x86-64; `sse42` x86-64-v2,
        new (SSE4.2, SSSE3 and POPCNT: Nehalem to Ivy Bridge and AMD
        Bulldozer to Steamroller, the CPUs Basilisk's `sse41-popcnt` tier
        serves); `avx2` x86-64-v3; `pext` x86-64-v3 with the PEXT slider
        path. `sse42` is a single-tier build and asset and a tier of
        E.3.3's universal binary (maintainer decision 2026-11-04), with its
        own `verify-isa` contract. Until E.3.3 ships, the release carries
        each x64 tier for Windows and Linux and the three arm64 assets.
      - `cargo xtask build`, the same as `cargo xtask build --release`,
        builds the best tier this host runs, with PGO and that tier's
        portable code generation, never `native` (RAR-P51: −3.8% here).
        `--tier` picks another tier the host runs (PGO trains by running
        the build, so a tier above the host is refused); `--nopgo`,
        `--native` and `--features` make the other kinds; `--universal` is
        E.3.3's. A plain `cargo build` stays the unnamed development and
        test build.
      - The callers follow: the test-build script, `release.yml` and
        `release-check` (which assert the name), PROCESS *Build* and
        *Release* step 6, the README's download table, a CHANGELOG entry
        for the new file names, and `docs/rules/measurement.md`'s pool-identity rule (the dev
        name identifies the commit; a feature arm is named in its file
        name and its sidecar). Testing a dirty build stays refused
        (`harness_common.ps1`).
      Verification: every tier benches the declared fingerprint, so the
      change is behaviour-neutral; unit tests of the name for a release, a
      development build, a dirty tree and a fixed id; `verify-isa` fails a
      planted `popcnt` in `base` and an AVX instruction in `sse42`; one
      pooled NPS read of `sse42` over `base` on the 5950X, indicative of
      what older CPUs gain. Not in this leaf: whole-number releases
      (`Rarog 3`, `Rarog 3.1`), perhaps by dropping trailing zeros from the
      shown version, an idea for G.9 still to be discussed.
      Implemented 2026-11-04 on `e32` in three commits (engine `ef8d60e`,
      tooling `b4cbb13`, documents `d5f23da`): `src/build_name.rs` and
      `src/cpu_tier.rs` hold the rules once and are compiled into
      `build.rs`, the engine and `xtask`; `xtask` runs every build it makes
      and refuses one whose `id name` or start-up line contradicts its file
      name (a planted wrong label was refused and its file removed). Every
      tier (`base`, `sse42`, `avx2`, `pext`) and the `tune` and `native`
      builds bench 14,749,043 on this host and pass their ISA contracts;
      `verify-isa` refuses the `sse42` build as `base` (237 `popcnt`) and
      the `avx2` build as `sse42`. The staged test-engine names
      (`tools/test_engines/rarog-<suffix>-pext-pgo.exe`) are unchanged, so
      the harness scripts and recorded recipes that name them still work.
      The pooled NPS read (RAR-P55): `sse42` **+8.06%** [+7.57%, +8.55%]
      over `base` on the 5950X, indicative of what older CPUs gain;
      `nps_read.py` now reads a pool of any tier (`145ab14`).
    - **E.3.3 The universal x86-64 binary: one release file per OS that picks its tier at start-up, at the single-tier build's speed — `R2` card, then `I2`/`V`, DONE 2026-11-04.** Moved
      from H.2 on 2026-11-04 by maintainer decision. Its record
      (`analysis/universal_binary_2026-09.md`) deferred it at about zero
      Elo against a correctly chosen asset; its third trigger is taken as
      fired: unattended testers pick an asset without reading start-up
      output, a `base` asset on a `pext` CPU gives up 6.65% (RAR-P22,
      about 13 Elo at RAR-M20's rate), `pext` on Zen 1 or 2 is the slowest
      engine, and 2.7.0 is the release CCRL will test. The design is the
      record's section 5 (a): every tier its own complete PGO build, linked
      behind a dispatcher in baseline code. Basilisk built and shipped it
      (the record's section 9). The card settles the Rust route with the
      cheapest checks first, in this order, each able to stop it:
      1. rustc keeps the post-LTO object of a tier's ordinary PGO build
         (`-C save-temps`), and that object linked alone reproduces the
         fingerprint with its hot functions byte for byte the tier
         build's. This is Basilisk's route: symbols are renamed after PGO,
         so no profile is matched against renamed symbols, and section 7's
         metadata trap does not arise.
      2. Every symbol a tier defines is renamed or made local except its
         entry, what fat LTO pulls in from `std` included, and no defined
         symbol is shared between tiers (`llvm-nm`, intersected).
      3. `std`'s own initialisers in each tier (the Windows TLS callback,
         the Linux `.init_array` argument capture) are listed, and each is
         shown harmless when every tier runs it, or removed.
      4. `-C llvm-args=-align-all-functions=6` reaches LTO code generation,
         so every tier function starts on a 64-byte line (Basilisk's
         unaligned relink read −0.58%).
      If check 1 fails, the fallback is four `staticlib` tiers trained
      inside one instrumented universal build, each through the
      forced-tier override; if that fails too, the leaf closes `NO_CHANGE`
      and E.3.2's per-tier assets ship. The build then: the dispatcher from
      `cpu_advice` (feature bits with the OS's YMM state; AMD family 15h
      and 17h kept off `pext`); `RAROG_ISA` forcing a tier and refusing one
      the CPU cannot run (exit 1 with an `info string`); the start-up line
      naming the chosen tier, `id name` unchanged; Fathom linked once in
      baseline code; `cargo xtask build --universal`; every trap of the
      record's sections 3, 7 and 9 checked and seen to fail on a planted
      fault; every forced tier benched for the fingerprint; an Intel SDE
      selection matrix in `release.yml`. The gate, its threshold frozen in
      the card before the read: a pooled NPS read of the universal binary
      against the single-tier `pext` build, no regression, with Basilisk's
      separate placement and alignment contrasts. On a pass the x64
      release is `rarog-<version>-windows-x64.exe` and
      `rarog-<version>-linux-x64`, with no per-tier x64 asset (maintainer
      decision 2026-11-04): five assets with the three arm64. Measurements
      stay on the single-tier `pext` build.
      Card 2026-11-04 (`analysis/universal_binary_2026-09.md` section 11):
      the four checks pass on Windows. The kept post-LTO object relinks to
      the build's text byte for byte; fat LTO leaves three globals a tier,
      renamed after PGO; the tier objects carry no initialiser; the
      alignment reaches LTO. Built by `cargo xtask build --universal`, each
      tier and the whole image held to their ISA contracts, every tier
      forced at 14,749,043. Its speed gate is RAR-P56, registered before the
      read: **PASS**, the universal binary **+0.45%** [+0.17%, +0.72%] over
      the single-tier `pext` build. By the maintainer's decision it is now
      the x64 release asset: `release.yml` builds it for Linux and Windows,
      benches every forced tier on the runner and checks the selection under
      Intel SDE (`tools/diag/check_universal.py`), five assets in all. The
      Linux form, built in WSL (Ubuntu 24.04, a clean clone): every check
      passes, five globals a tier (std's argument-capture static among
      them), its one `.init_array` entry harmless (each forced tier read its
      own `bench 13` argument), glibc 2.34; the link now strips debug
      information as cargo's does, 8,346,928 bytes from 14,083,904
      (`d1bbb60`). By maintainer decision 2026-11-04 every `cargo xtask`
      build for Windows and Linux links its C runtime statically, so a user
      needs nothing installed (macOS cannot), and xtask refuses one that
      does not (RAR-P57: Windows +0.13%, a pass; the WSL read of Linux was
      too noisy to resolve, its speed question open for a native host).
      Both universal binaries are static and pass every check (Windows
      `dac14c5`; Linux `dc66f27`, 9,435,472 bytes, no loader): the first
      static Linux link crashed before `main` because it passed the C
      libraries again after rustc's own static group, and the universal
      check caught it. The first `Release` run (41896823228, on PR #14's
      head `2fb6df1`, Linux built on ubuntu-24.04) passed the SDE matrix:
      every emulated CPU chose its expected tier and benched 14,749,043,
      eight on Linux and six on Windows, and `pext` forced on Sandy Bridge
      was refused. SDE emulates only Intel parts, so the `avx2` tier's
      selection (AMD Zen 1 and 2) is not exercised there; the forced-tier
      benches run that tier. Landed with E.3.2 as `5efe16f` (PR #14). The
      static Linux runtime's speed stays open for a native host (RAR-P57).
- **E.4 The hand-crafted evaluation rebuilt in its donor's shape: the phase's largest lever, first in its order — `R3` card, then `I2`/`V`, CLOSED 2026-12-14.**
  Reworked 2026-11-22 (maintainer decision, after D.6's review on the
  compact kernel): the review found Rarog's evaluation off its donor's
  shape in several places, most of them endgame knowledge, so the
  programme opened with research on the donor and the form (E.4.0), as
  D.7's research opened the search's rebuild. E.4.0 decided a rebuild
  in `sf_11`'s form (2026-11-24), which is E.4.4.
  *Re-ordered 2026-12-03* (maintainer direction, the largest expected
  gains first): the rebuild runs first in Phase E. 2.8.0 is cut from
  the head before it, without a roadmap step, and the phase's own
  release closes it (E.12); "classical work resumes after Phases D and
  E's release" (maintainer decision 2026-10-22, reaffirmed for E.4.4
  on 2026-11-24 and 2026-11-26) is replaced. The step holds the
  research and the rebuild alone. What it held beside them moved: the
  tuner's checks to E.9.2 (E.4.1 until then), endgame knowledge to E.8
  (E.4.2), the fitting method to E.9.1 (E.4.5); the king-danger unit
  (E.4.3) is carried by the port, E.4.4.1. Every evaluation change
  here runs PROCESS's *Evaluation change under a fitted search*.
  *From D.7.11 (2026-11-20):* this is the first evaluation change under
  the fitted kernel, so its margin block (PROCESS, *Evaluation change
  under a fitted search*, restated at D.7.14) is where `LazyMargin` is
  refitted. It was last fitted with the classic search (RAR-S104, 423 to
  475, no gradient past noise), and D.7.11 held it at 475 with the
  kernel's margins fitted against it. *Since 2026-12-12* that block
  is E.17's, on the port's search (E.15).
  *Closed 2026-12-14* with E.4.4; the rebuilt evaluation is gated with
  the rebuilt search at E.17.3.
    - **E.4.0 The donor and the form — `R3`, DONE 2026-11-24.** Research only, no engine
      change; added 2026-11-22 (maintainer decision). Its questions:
      1. *The donor.* Stockfish 11's classical evaluation, the design
         Rarog's follows today, or Stockfish 16's (`sf_16`), the last
         Stockfish shipped and Basilisk's donor, or `9587eeeb`'s
         (`SF_classical`), the last classical master. The evidence so far,
         Basilisk's included, is copied into
         `analysis/hce_donor_evidence_2026-11-22.md` so that it does not
         depend on Basilisk: in games `sf_16`'s and `9587eeeb`'s
         evaluations are equal within about 8 Elo in either search
         (BAS-O09), statically `9587eeeb`'s leads slightly (BAS-E58), and
         Basilisk kept `sf_16` by its frozen rule. Stockfish 11 was never
         measured against them, and Rarog's evaluation has not been read
         against either.
      2. *The form.* Rebuild Rarog's evaluation whole in the chosen donor's
         form, as D.7 rebuilt the search (one unit, parity with the donor by
         fixture before any fit, then one whole-surface fit and one gate),
         or repair it family by family. Decide by evidence in this engine:
         a static read of Rarog's evaluation against the donor's on the
         kernel's game positions by phase and by family (BAS-E58's
         method), and where Rarog's own terms carry information the
         donor's lack.
      3. *The interactions with the compact kernel:* its evaluation
         wrapper (the correction, the material scaling), `LazyMargin`, the
         draw verdicts, and the kernel's margins, fitted on today's
         evaluation (D.7.11).
      4. *The fitting method,* below, moved here from the refit.

      Output: a packet in `analysis/` whose decision is the maintainer's
      before anything is built; it adds the sub-steps the decision needs,
      and a rebuild takes E.4.2 and E.4.3 into its own units.
      **And the method itself (maintainer request, 2026-11-22).** Before the
      refit, research whether this pipeline is still the best way to fit
      Rarog's evaluation, and what would do better, by evidence in this
      engine: the labels (game results, or a blend with the kernel's own
      search scores; RAR-E03's Stockfish-distilled fit lost 17.11 Elo and
      stays the prior against distillation); the corpus (`hce-v4-tb`'s games
      were played by the B.9 head at 8,000 nodes, two searches ago, RAR-M67,
      against games of the kernel itself; RAR-E12 measured a corpus change
      alone at +11.8 ± 5.3 Elo); the optimiser (full-batch Adam on a fixed
      schedule against a converged second-order method); K by phase band; and
      fitting the evaluation together with the search margins it feeds
      (PROCESS's margin block) rather than after them. Held-out loss chooses
      candidates and accepts none (RAR-E03 improved it and lost); a method
      that changes the fit's result reaches E.4's gate, one that does not
      closes `NO_CHANGE`. E.0's ranking may reorder this work.
      *Packet 2026-11-24* (`analysis/e40_donor_and_form_2026-11-24.md`;
      RAR-O13, RAR-E74), waiting for the maintainer's decision. The two
      donors are level in play and `sf_11`'s evaluation is cheaper in the
      kernel and predicts results better on every corpus. The donor's
      extra wins are decided with heavy material, not in endings. On
      `hce-v4-tb`, game results rank Rarog's evaluation above both donors
      exactly there, so that corpus's results may not fit a rebuild.
      Recommended: a rebuild in `sf_11`'s form, parity by fixture, then
      rule 2's game fit (rule 4's sweep, SPSA), then one gate; E.4.2 and
      E.4.3 fold into it. The method question goes on from an
      admissibility test: an objective fits only if it orders known
      evaluations as play does.
      *Decided 2026-11-24 (maintainer, on the packet):* the rebuild in
      `sf_11`'s form is accepted, fitted by games: parity by fixture, rule
      4's sweep, rule 2's SPSA over the live coordinates, one gate (E.4.4).
      Results on `hce-v4-tb` fit nothing in it (RAR-E74). E.4.2 and E.4.3
      fold into it; the method question above is E.4.5. E.4's units keep
      their place after the release (maintainer decision 2026-10-22,
      reaffirmed for E.4.4 on 2026-11-24).
        - **E.4.0.1 The donor's evaluation inside the kernel — `I2`, then `V`, DONE 2026-11-24.**
          Added 2026-11-23 (maintainer decision on E.0's packet), E.4.0's
          first read and RAR-O07's mirror: Stockfish's classical
          evaluation, `sf_11`'s and `sf_16`'s, called from the kernel
          through a diagnostic bridge that is never shipped, against the
          kernel on Rarog's evaluation. Both arms run Rarog's driver, so an
          equal-node read needs no correction. The bridge's price is
          measured as RAR-O08 measured its bridges', and each evaluation's
          scale is mapped by a rule frozen before any game. The reads,
          registered before any game: 2,000 games at equal nodes for each
          donor evaluation, then the better one on the clock with the
          bridge returned as time odds. Frozen in E.0's packet: under +25
          at equal nodes a rebuild is not indicated and E.4 is repairs;
          the programme's band is +25 to +70. It answers question 1 in
          play as well.
          *Built 2026-11-24* (`cf1c377` the `donor-eval` hook, `dbf265b`
          the bridge, `tools/donor-eval`; RAR-O13 registered before any
          game): both DLLs equal their tags' FEN setter on 10,039
          positions and the release binaries' `eval` to its printed
          precision; the hook idle keeps 3,694,298. The scale is K on
          results (684 and 717 in 1/1024): RAR-O08's mean rule, 0.28,
          was dominated by Stockfish's known-win scores. The kernel's
          trees on the donors' evaluations are 1.22 and 1.30 times its
          own at depth 14 on its game positions, with a tail in decided
          endings (seldepth past 90 where Stockfish's search reaches 20),
          a confound the read bundles.
          *Equal nodes read 2026-11-24* (RAR-O13): `sf_16`'s evaluation
          **+80.3 ± 10.8** Elo over the kernel on Rarog's, `sf_11`'s
          **+74.4 ± 10.6**, the two not separated; both above the +25
          rule, so a rebuild in the donor's form is not ruled out, at
          the top of the programme's band. Depth without mate scores was
          equal in the games. *On the clock 2026-11-24*: the bridge
          costs 8.8% of a node, returned as 3.291+0.033 against
          3+0.03, both arms non-PGO: `sf_16` **+68.8 ± 10.4**, with 9%
          fewer nodes a move. Stockfish 16's classical evaluation at its
          own speed is worth about +69 over Rarog's inside the kernel;
          E.4.0's decision is next.
    - **E.4.4 The evaluation rebuilt in `sf_11`'s form — `I2`, then `V`; `R2` for the sweep, CLOSED 2026-12-14.**
      Added 2026-11-24 (maintainer decision on E.4.0's packet,
      `analysis/e40_donor_and_form_2026-11-24.md`). One unit: Rarog's
      evaluation replaced by `sf_11`'s classical evaluation, written in
      Rarog's own structure, at parity with the donor before any value
      moves, then fitted by games and gated once. Evidence: RAR-O13
      (`sf_11` +74.4 ± 10.6 at equal nodes inside the kernel; `sf_16` +68.8
      ± 10.4 on the clock through the same bridge) and RAR-E74 (the gain is
      won with heavy material; results on Rarog's own games cannot see it).
      The packet's prior, frozen only at the gate's registration: +55
      [+30, +80] at `3+0.03` against the head. The kernel's wrapper stays as
      RAR-O13 measured it, the scale is the frozen K-matched 684/1024, and
      the kernel's search changes only in the evaluation-coupled
      coordinates the sweep selects. The release that carries it names
      `sf_11`'s evaluation as the source of Rarog's in D.11's disclosure
      and the README. Non-goals: no `sf_16` term, no Rarog family kept
      beside the donor's without its own read, no static fit on
      `hce-v4-tb`.
      *First in Phase E's order since 2026-12-03.*
      *Re-ordered 2026-12-04 on E.4.4.0's packet*
      (`analysis/e440_port_definition_2026-12-04.md`; the maintainer's
      instruction for that session allowed the step's re-ordering and
      re-numbering). The port is defined at halfmove clock 0 and held
      to a tracked fixture. It is built beside the present evaluation
      (E.4.4.1), then switched in (E.4.4.2, new). The cost step, the
      tune and the gate are E.4.4.3 to E.4.4.5, and rule 8's paired run
      opens E.4.4.4. RAR-O13's `sf_11` arm played the clock-reading
      function, so its numbers are a prior for the port, and the paired
      run re-bases the unit's.
      *Since 2026-12-12* (the search's rebuild, E.15): the port of the
      evaluation survives whole and the compact kernel it was switched
      into leaves. E.4.4.4 closed with that kernel; the sentence above on
      the kernel's search changing only in the coordinates the sweep
      selects no longer holds.
      *Closed 2026-12-14* (maintainer decision): the evaluation's own work
      is done, the port in place at parity and +79.4 ± 10.3 over 2.8.0
      unfitted, inside the compact kernel (RAR-E77), a fixed read that
      accepts nothing. Its gate, E.4.4.5, is E.17.3 since: it lands only
      there, with the search. Where a done step below names E.4.4.5, read
      E.17.3.
        - **E.4.4.0 The port's definition and its fixture — `R3`, DONE 2026-12-04.**
          Research only, no engine change
          (`analysis/e440_port_definition_2026-12-04.md`, RAR-E76).
          E.4.4.1 had been marked ready on E.4.0's handoff and was not:
          1. Its instrument, the bridge's table on B.0's 10,039
             positions, leaves 44 lines of the donor's `endgame.cpp`
             unrun and 139 of its 371 branches untaken, six drawing
             rules, and lived only in `local/`.
          2. `sf_11`'s scale factor reads the halfmove clock, which
             Rarog's evaluator may not: the transposition table stores
             a raw evaluation keyed without it. E.4.0's packet had said
             `sf_11` carries no second damping.
          3. Central choices were open: the units, `LazyMargin`, the
             draw verdict, the old evaluation's tests and the tuner.

          *What it leaves.* The port equals `sf_11`'s `Eval::evaluate`
          at contempt 0 and halfmove clock 0, the one change to the
          semantics accepted on 2026-11-24, forced by a standing
          contract. `tests/data/eval-parity-v1.tsv` holds 6,081
          positions that run every line and take every branch of the
          donor's evaluation a pool of 356,719 does, each value agreed
          by the bridge's DLL, a second build of the tag and, to its
          printed precision, the release binary. The bridge's `clock0`
          feature is the port inside the kernel: `bench 13` 5,009,058 /
          EBF 2.353, `bench 11` 1,303,042. The handoffs of E.4.4.1 and
          E.4.4.2 are in the packet.
          *The tail, read.* The larger part of RAR-O13's tail in
          decided endings was the donor's clock read, and not all of
          it. With clock 0 the kernel's `bench 13` on `sf_11`'s
          evaluation falls from 36,676,948 to 5,009,058, and its trees
          at depth 14 on the game positions from 1.217 times the
          head's to 1.164, with three decided endings still above ten
          times. Nothing says yet what the clock-0 function scores in
          games; RAR-O14, registered with this step's close, reads it
          at equal nodes before the port is written (E.4.4.1).
        - **E.4.4.1 The parity port, beside the present evaluation — `I2`, DONE 2026-12-04.**
          A second evaluation in `src/eval/` that computes `sf_11`'s
          `Eval::evaluate` at contempt 0 and halfmove clock 0 in the
          donor's units, and the raw evaluation as that value times 684
          over 1024, truncated. The kernel does not call it and the
          present evaluation is untouched. It carries the specialised
          endgames, the scaling functions, Rarog's KPK table as their
          truth, and the pawn and material tables per thread with
          exact keys. The handoff is E.4.4.0's packet, *Implementation
          handoff*.
          *Acceptance, all of it:* every row of the fixture equal, in
          the donor's units and after the scale; every row of the
          pool's table (`RAROG_EVAL_PARITY_POOL`, in `local/`); every
          evaluation of the `clock0` bridge's `bench 13` and `bench 11`
          equal to the DLL's, through the bridge's `port-check`
          feature; every named constant pinned, a change of one either
          way moving a fixture value, with witnesses added from the
          pool's table and never from the port; the contracts on the
          port (equal to its colour flip, the same value at any
          halfmove clock, cache exactness, no allocation); and
          `bench 13` unchanged at 3,694,298, since nothing plays on it
          yet. The per-node rules of `docs/rules/engine.md` hold. A
          port that cannot reach parity stops the unit.
          *Before the port, one read (RAR-O14, registered 2026-12-04):*
          the `clock0` bridge against the head at 186,000 nodes a
          move, 2,000 games on RAR-O13's seed, the maintainer's half
          hour. It is the cheapest falsifier: RAR-O13's +74.4 was
          played by the clock-reading function, and no game has
          measured the one the port computes. By E.0's rule, frozen in
          the registration: at or above +25 the port is written, and
          under it the leaf does not start and the unit returns to the
          maintainer. Predicted +78 [+62, +94]. The maintainer may
          start the port without the read by saying so. *Played
          2026-12-04:* +79.0 ± 10.8, a hit, so the port is written.
          *From E.4.0's handoff (entered 2026-12-03):* the kernel's
          search is not changed by the port; the TT's evaluation slot,
          the correction history's update and the time manager are not
          touched. The port keeps each weight a named constant, so
          that E.9.2 can give it a trace before any static fit.
          *Carried from the king-danger unit* (E.4.3 until 2026-12-03,
          folded in by E.4.0's decision; its text is `docs/PLAN.md` at
          `f7ee461`): the port takes the donor's attack maps as they
          are, the bishop's through queens, the rook's through queens
          and own rooks, a pinned piece's cut to the king line (EVAL-3,
          `analysis/engine_review_2026-11-01.md`), and its danger index
          whole, the structure RAR-E72, RAR-E73 and RAR-E21 pointed at.
          Rarog's own piece-term definitions (EVAL-10), the bishop
          pair's three forms (EVAL-11) and the piece-count phase (H32)
          leave with the evaluation they belonged to. C.3's king
          fixture came from a donor patched to plain maps and proves
          nothing about the port; `donor-parity` is the fixture.
          *Done 2026-12-04* on `e4-rebuild`: the port is
          `src/eval/classical/` (`8b58817`), its 990 weights named once
          in the donor's units, folded in production and changeable
          under `texel` and `tune`; nothing calls it. Fixed and not
          weights: the phase's 128 steps, the scale factor's 64, the
          value of a draw and the geometry of the endgame rules'
          conditions. All six acceptance items:
          1. the fixture's 6,151 rows equal, in the donor's units and
             after the scale (`tests/classical_parity.rs`);
          2. the pool's 356,719 rows equal (the ignored test with
             `RAROG_EVAL_PARITY_POOL`; a row changed by one fails and is
             named);
          3. `port-check` (`e5787bb`, built from it as
             `dev-20261204-e5787bbc` beside the DLL RAR-O14 played):
             `bench 13` 5,009,058 / EBF 2.353 with 2,308,231 evaluations
             compared, `bench 11` 1,303,042 / EBF 2.498 with 637,156, no
             difference; a build with the tempo moved by one stops at
             the first position;
          4. every weight changed by one either way moves a fixture
             value, but 27 changes of 14 weights no legal position can
             see, listed in the test with their reasons (the imbalance's
             diagonal against the other side and the shelter's endgame
             base cancel between the sides; two kings, or a king and a
             knight, closer than the table's first entries; a pawn on its
             first, seventh or eighth rank in the rook-and-two-pawns
             rule; no material sums to 12,222). The fixture had left 77
             weights unpinned: 70 witnesses were appended (`a0c22eb`), 66
             pool rows and 4 positions written by hand for the phase's
             limits and the space threshold, which no pool material
             reaches, each valued by the bridge and the terms harness
             through `write_fixture.py` (`tools/donor-eval/README.md`,
             *Witnesses*);
          5. the value equal to its colour flip on the fixture and the
             2,016 rows of `eval-symmetry-v1.tsv`, the same at clocks 0,
             1, 37 and 99, the same from emptied, warm and reversed
             tables on the fixture and on over 2,000 positions of lines
             played from it, and no allocation in 12,302 evaluations
             (`tests/classical_contracts.rs`,
             `tests/classical_allocation.rs`);
          6. `bench 13` 3,694,298 / EBF 2.324, and
             `docs/rules/engine.md`'s verification: debug 572 tests and
             release 574 passed, `texel` and `tune` lib tests passed,
             `cargo fmt --check`, and clippy at zero warnings with all
             features and as CI runs it per feature.
          The evidence is under
          `local/analysis/artifacts/e441-2026-12-04/` (`port-check/`,
          `witnesses/`, `verify/`). No premise of the handoff failed.
        - **E.4.4.2 The switch: the kernel on the port — `I2`, DONE 2026-12-04.** Added
          2026-12-04 (E.4.4.0's handoff). `Evaluator::evaluate` returns
          the port's raw evaluation; the old evaluation, the tests of
          its knowledge and its linear trace leave; the kernel's search
          is not changed. In order, each a commit of its kind:
          1. *The tests.* Every test that asserts the old evaluation's
             knowledge or a budget fitted on it is listed with what it
             protects. A unit test of deleted code leaves with the
             code. A behaviour test that fails on the port has its
             budget widened to hold both evaluations in its own commit
             with both measured numbers, or is recorded as a finding
             for E.8; none is edited in the commit that switches.
          2. *The tuner.* `tools/texel-tuner` keeps what works without
             the old trace (`--dump-scores`, `--full`); the rest leaves
             before the engine commit and E.9.2 rebuilds it on the
             port's trace.
          3. *The switch,* with `is_draw_verdict` and what it needs
             unchanged, and `LazyMargin` the donor's lazy threshold in
             the donor's units (1400): **`bench 13` 5,009,058 / EBF
             2.353 and `bench 11` 1,303,042, the `clock0` bridge's.**
             Any other count is a wiring defect, found before anything
             else is done.
          4. *The verdict and the deletion.* The draw verdict moves to
             the port, true where a specialised value function returned
             an exact draw, and the old evaluation is deleted. The
             fingerprint is recorded, and any movement explained by
             position.
          5. *The `tune` build's surface:* the scale, one scale for
             each family of the donor's trace and `LazyMargin`, identity
             in production, which E.4.4.4's sweep reads.

          The contract tests pass unchanged (the cache and colour-symmetry tests, now in
          `tests/classical_contracts.rs`, the clock tests, the allocation
          guard), E.4.4.1's parity instruments stay green on the
          switched engine, and the `foreign-eval` hook stays, so the
          bridge remains the reference. No value moves and nothing is
          released: the unit lands only through E.4.4.5.
          *Done 2026-12-04* on `e4-rebuild`, each a commit of its kind:
          1. *The tests* (`a04c24b`; before it `259dd8e` named Rarog's
             own evaluation `evaluate_frozen`, so its unit tests kept
             testing it). Every suite and CI's long tier were run on the
             switched engine; five tests failed, measured on both
             evaluations. The correction's draw-verdict test moved to a
             drawn KPK, an exact draw for both. The WAC band, 218/300 at
             50,000 nodes on Rarog's evaluation and 196/300 on the port,
             now holds both, 180 to 235. Three are ignored as findings
             for E.8 (below). `e25eac0` moved two tests from
             `eval::piece_value` to the board's exchange values.
          2. *The tuner* (`1ea50ec`): `--dump-scores` and `--full` stay;
             the fitting commands left with the trace they read, and
             `tools/texel`'s scripts and manifests stay as the recipes of
             the fits that were run.
          3. *The switch* (`80e9219`): **`bench 13` 5,009,058 / EBF 2.353
             and `bench 11` 1,303,042**, the `clock0` bridge's exactly;
             `LazyMargin` 1400.
          4. *The verdict and the deletion* (`d78cb7d`): the verdict is
             true exactly where a specialised value function returns 0,
             and Rarog's own evaluation and the board helpers only it
             used are deleted. **`bench 13` moved to 4,391,755 / EBF
             2.341**, `bench 11` unchanged: positions 1 to 14 are
             unchanged and every one from 15 differs, as bench shares its
             tables. The cause, by intervention in a throwaway worktree
             of the switch: with only the port's verdict it gives
             4,391,755 exactly, and keeping the old verdict it logged 665
             searched positions where the two differ, every one a
             stalemated bare king, where the port's lone-king value is an
             exact draw and the old recognisers gave no verdict. The
             `clock0` bridge shares the kernel and its verdict and now
             gives the same count.
          5. *The tune build's surface* (`2a827c5`): a scale in 1024ths
             for each of the donor's thirteen term families, with the
             scale and the lazy threshold, loadable from `RAROG_EVAL_FILE`
             and folded in production; live (`bench 11` 1,303,042 at
             identity, 2,683,100 with mobility at 512).

          *Acceptance:* the contract tests unchanged and green
          (the cache and colour-symmetry tests, now in `tests/classical_contracts.rs`, the clock
          tests, the allocation guard, the search's and the protocol's
          suites); E.4.4.1's instruments green on the switched engine
          (the fixture, the pool, and `port-check` at `bench 13`
          4,391,755 with 2,178,167 evaluations compared and `bench 11`
          with 637,156, no difference); `docs/rules/engine.md`'s
          verification (debug 539 and release 541 tests, the `texel` and
          `tune` lib tests, the long tier, the tuner, clippy at zero in
          all six configurations and on the bridge, `cargo fmt
          --check`). The fingerprint is **4,391,755 / EBF 2.341**. The
          evidence is under `local/analysis/artifacts/e442-2026-12-04/`.
        - **E.4.4.3 Its cost and its tree — `V`, its repair `I2`, DONE 2026-12-04.** E.4.4.2 until
          2026-12-04. The port's node rate by
          D.16's bench and game-position reads against the head and the
          `clock0` bridge arm, and `tree_stats.py` at depth 14 on the 200
          game positions, where the port's counts equal the `clock0`
          bridge's position by position (1.164 times the head's,
          RAR-E76) and not RAR-O13's 1.217, the clock-reading arm's. A
          port slower than the bridge arm falsifies the packet's cost
          premise; record it and decide again.
          *Added 2026-11-30:* evaluations a node and their callers
          (D.21's count, taken again on the port) split the cost into
          calls and cost a call, D.16.3.1's unknown.
          *Added 2026-12-03:* a profile of the port on the game
          positions beside D.16.3.1's. An item of 1% of the samples or
          more in the port's own code is repaired before the tune, at
          the exact fingerprint with the pooled read
          (`docs/rules/engine.md`), since E.4.4.5 is played on the
          clock. The port's cost is not known from what was read:
          Stockfish 16's evaluation costs 75.6 ns a node in its own
          tree against 107.1 for Rarog's in the kernel (D.16.3.1), and
          through the bridge the `sf_16` arm searched 9.0% fewer nodes
          a move on the clock (RAR-O13).
          *The tail, read 2026-12-04* (RAR-E76; RAR-O13 had left its
          mechanism not isolated): its larger part was the donor's
          clock read under a table keyed without the clock. With the
          donor handed clock 0, position 15 of `bench 13` falls from
          18,751,821 nodes to 783,166 and position 39 from 14,644,419
          to 644,176, and the largest ratio on the game positions from
          126.9 to 27.8. What is left is a second cause in decided
          endings: three of 198 game positions stay above ten times
          the head's at depth 14 (king and rook against king 12.5
          times with or without the clock, positions 53 and 84 at 27.8
          and 13.6), and position 15 of the bench stays 3.8 times the
          head's 205,051. That root is also D.19's stall, which RAR-R41
          read as D.9.3's search explosion met at a lower depth. The
          port's tree on these positions is read here and its cause
          named, or carried to G.6 with D.19's.
          *Read 2026-12-04 (RAR-P75; evidence under
          `local/analysis/artifacts/e443-2026-12-04/`):* the port's tree
          equals the bridge's on all 200 positions, 1.164 times the
          head's at depth 14. It calls the evaluation as often as the
          head (0.489 a node against 0.483). Its node rate is **+15.4%**
          against the `clock0` bridge on the game positions (+17.6% on
          `bench 13`), so the cost premise holds, and +2.4% against the
          head's (+1.0% on the bench), where the trees differ: `bench 13`
          takes 1.177 times the head's time. The evaluation is 24.95% of
          the port's profile samples (Rarog's was 25.9%). One item by the
          registered rule: `psq_score`, 1.60%, the piece-square sum taken
          over every man at every call. The tail is not explained by an
          intervention, so it goes to G.6: king and rook against king and
          position 53 stay above ten times the head's, and `bench 13`'s
          position 15 is 4.1 times.
          *Left, before E.4.4.4 (`I2`):* the piece-square sum kept on the
          board and updated by each move, the tune and texel builds keeping
          the full sum. One engine commit at `bench 13` 4,391,755 exact,
          with a test that the kept sum equals the full one, and PROCESS's
          pooled PGO read against `1ce965b`'s pool
          (`local/analysis/artifacts/e443-2026-12-04/pools/port-pgo`), kept
          unless it reads slower. Then E.4.4.3 is done.
          *Implemented 2026-12-04:* `7967e4b` raises the board's footprint
          guards to 272 bytes and its undo record's to 64 (the
          representation comparison they guard is unchanged: at 272
          against 224 the two layouts span the same five and four cache
          lines as at 264 against 216), and `e4fa8c1` keeps the sum as the
          derived keys are kept: each piece change updates it, unmake
          restores it from the record, debug builds and the consistency
          check recompute it. `bench 13` **4,391,755 / EBF 2.341** and
          `bench 11` 1,303,042, unchanged; debug 540 and release 542 tests
          and the new walk (five positions to depth 3, the kept sum against
          the full one after every make and unmake); the `texel` and `tune`
          lib tests; clippy at zero in every CI configuration, all features,
          the PEXT tier and the bridge; `cargo fmt --check`. The speed read
          is RAR-P76, registered before any measured build.
          *Read 2026-12-04 (RAR-P76):* PROCESS's no-regression check on
          `bench 13`, four PGO builds an arm against `1ce965b`'s, passed by
          step 1 at **+1.91%** (+1.45% .. +2.37%), within the prediction
          (+1.2% [+0.2%, +2.2%]). The repair stays, and E.4.4.3 is done.
        - **E.4.4.4 The paired run, the sweep and the tune — `R2`, then the maintainer's
          SPSA, CLOSED 2026-12-12.** E.4.4.3 until 2026-12-04.
          *Closed 2026-12-12 by the rebuild* (E.15): its tune was fitted
          to the compact kernel (RAR-S145's theta, gated by RAR-S146) and
          is not baked; the stall it left open (RAR-S147, RAR-R42,
          RAR-R43) was the old kernel's and is read again on the port in
          E.16.6, and its role as the unit's fit passes to E.17. The
          maintainer's open choice (*Holds*) is superseded by the rebuild,
          as the agent proposed on 2026-12-12, unless the maintainer
          objects.
          *First, rule 8's paired run (entered 2026-12-04):* the
          unfitted port against the head, 2,000 games at `3+0.03`,
          registered before any game with its clearing rule; E.0 froze
          +25 as the floor under which a rebuild is not indicated. It
          is the first game read of the clock-0 function, it clears
          the unit for its fit, and it re-bases the prior the gate's
          registration freezes. Belief before any game, not frozen:
          about +60 [+30, +90] (E.4.4.0's packet).
          The speed it plays with (E.4.4.3): the port's node rate 2.4%
          above the head's on the game positions before the repair, which
          added 1.91% on `bench 13`; its tree is 1.164 times the head's at
          depth 14, which the games price.
          *Registered 2026-12-04 (RAR-E77), before any game:* the port at
          `57a56d8` (engine source `e4fa8c1`) against a rebuild of 2.8.0,
          both pext PGO, 2,000 games through Colosseum's fixed match at
          `3+0.03`, seed 2026120417, the driver
          `local/analysis/artifacts/e444-2026-12-04/run_e77.ps1`. Frozen:
          +85 [+72, +98]; at or above +25 the unit is cleared for its fit,
          under +25 it returns to the maintainer, within one standard
          error of +25 it is the maintainer's decision.
          *Played 2026-12-04 (RAR-E77):* **+79.4 ± 10.3 Elo** for the port
          over 2.8.0 (nElo +121.3 ± 15.2; 836 wins, 777 draws, 387 losses;
          no fault, no time loss), inside the frozen band, so the unit is
          cleared for its fit and +79.4 is the unfitted figure E.4.4.5's
          registration re-bases on. It equals the equal-node read (RAR-O14,
          +79.0): the port's 4.1% higher node rate in the games did not
          show as Elo above it.
          *The sweep and the tune, re-planned 2026-12-04*
          (`analysis/e_replan_2026-12-04.md`; until then the sweep
          covered the scale, the family scales, `LazyMargin` and the
          margins, and the tune was whichever kind it selected). The
          unit's one tune before its gate is PROCESS's margin block: the
          kernel's 69 score-unit coordinates, `LazyMargin` among them
          (1400, the donor's lazy threshold, a seed), by rule 7c.
          Its evidence: RAR-E24's block read +19.3 ± 9.3 over untuned
          margins, and under the donor's evaluation the kernel's rules
          fire on other populations (futility on 7.0% of asks against
          20.1%, the table's estimate on 54.5% against 19.4%; RAR-O13's
          probes, one position).
          The evaluation's scale, 684/1024, is not tuned: multiplying the
          evaluation is dividing those coordinates, so it is the block's
          gauge, and a tune of both spends one run on a direction the
          other already has. The family scales are not tuned here:
          nothing shows one misfit, and a static cycle (E.9.3)
          overwrites every linear family it moves. They are E.9.5's,
          after the last cycle; they are live in `tune` builds only.
          *The conversion into search units is kept* (maintainer
          decision 2026-12-04, replacing that day's recalculation, which
          was entered here first and then moved to E.9.2): this step's
          tune runs with it fixed as its gauge.
          *First rule 8's curvature sweep, zero games:* five of the 69
          registered with the classification frozen before the first
          point, `LazyMargin` among them, each at 0.5x, 0.75x, 1x, 1.5x
          and 2x with `bench 13` and WAC at 100k, the noise floor read
          first. Flat or monotone on all five skips the tune and leaves
          the unit to its gate seeded, which needs rule 2 waived for
          this unit by the maintainer.
          *Then the block,* registered before its first game: PROCESS
          reads it at 2,000 iterations, and a ceiling above that is
          argued there (the evaluation changed whole, where the block
          was written for one family). 11 to 34 hours of the
          maintainer's host. Planning prior, frozen at the
          registration: 0 to +20 Elo over the seeds. Theta is gated
          with the unit at E.4.4.5.
          *Entered 2026-12-03 from the endgame step* (E.4.2 until then,
          E.8 now): the Syzygy screen over D.6's eight endgame families
          and D.6.10's pawnless ones runs here, on the port and on the
          kernel's own game positions (RAR-E36's drawn-overclaim
          method), before the sweep. A family the port still overclaims
          is handed to E.8.
          *Moved 2026-12-04:* the sweep's endgame candidates (RAR-E75:
          the endgame scale's target, D.6.9; a multiplier for pawn
          endings, rook endings and pure opposite-bishop endings; the
          pawn race beside the unstoppable-pawn term) are evaluation
          coordinates and leave this tune. The endgame half's scale is
          E.9.5's and the others are E.8's.
          *Rule 2 at the registration (stated 2026-12-03):* a tune
          holds one kind, `LazyMargin` excepted (PROCESS).
          *Registered 2026-12-04* (`b4e1924`, before any build or
          read): the screen as RAR-E78 and the block, its wire read
          and its sweep as RAR-S145; `LazyMargin`'s tune range widened
          to twice its seed first (`cfe3ce5`, the default build
          unchanged).
          *The Syzygy screen, read 2026-12-04 (RAR-E78):* no family is
          handed to E.8. 88 of RAR-E77's 2,000 games (4.4%) reach a
          drawn position the port reads beyond ±100; the three
          families overclaimed in most of their drawn positions
          (KBP-K, KNN-KP, KBN-KP) reach one or two games each. On
          generated cohorts the rook against a minor and the pawnless
          families fall from 95 to 100% to under 2%; KBP-K and KNN-KP
          read worse than Rarog's own evaluation did.
          *The sweep, read 2026-12-04 (RAR-S145,
          `analysis/e444_sweep_2026-12-04.md`):* on
          `rarog-e444block-tune.exe` (`b4e1924`, 4,391,755) the floor
          is 5 WAC solves; `LazyMargin` (best at 1.5x) and
          `KSingularPerPly1024` (best at its seed) are curved, the
          other three monotone, so the tune opens. The wire read
          moves all 69. Found: two steps on 17 of the 69 run
          `bench 13` away on positions 15 and 39, D.19's decided
          tail; the clock bounds it in play (the smoke, 120 games, no
          fault), and the theta audit reads both positions for a
          coordinate fitted around it.
          *Handed to the maintainer 2026-12-04:* the block's run,
          about 12.7 hours to its 2,000 checkpoint (4,717 games an
          hour, the smoke's rate) and 38 to the ceiling; the agent
          reads each checkpoint with `tools/spsa_read.py`, and the
          same command resumes a live run:
          `pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e444-2026-12-04\run_s145.ps1`.
          *Stopped 2026-12-05 (RAR-S145):* STOP_QUIET at 2,000
          iterations, 48 time losses of one ten-minute burst on a
          host in use accepted by the maintainer; the tune's own gain
          +6.4 Elo, `KWrapDivisor`, `KRazorAlphaLimit` and
          `KQSeeScale` a full step each. With theta set, `bench 13`
          reads 900,908,018, position 15 alone 895.6 million nodes.
          *Re-ordered by the maintainer 2026-12-05:* (1) theta against
          the seeds by PROCESS's SPSA step 9, RAR-S146, the `[0,3]`
          SPRT on the tune build (one binary, so the PGO profile a
          baked theta would train on the runaway does not enter;
          the wrapper allows it since `81f812b`); (2) on an idle
          host, a zero-game card on bench position 15 under theta,
          which rule carries the lines (D.19's candidates: the
          extension budget, in-check move-loop pruning, the singular
          search on shuffling moves), and a repair confined to them;
          (3) theta baked if RAR-S146 keeps it, the fingerprint read
          then; (4) E.4.4.5. The stall was not shown to fail a gate at
          `3+0.03`: RAR-E77 and the block's 60,000 games played with
          it and lost no game to it.
          *Gated 2026-12-05 (RAR-S146):* H1 after 14,156 games, theta
          over the seeds +5.9 ± 3.4 Elo, no fault, inside the
          predicted [−1, +8]. Theta is kept; (2) is next.
          *The card, read 2026-12-05 (RAR-R42; zero games):* the stall
          is not theta's (the seeds stall as often: 11 against 8 of
          788 decided endings at depth 14). Past twice the depth two
          rules carry the lines, each standing in for the other: the
          singular result's positive extension and a reduced move
          searched deeper than its unreduced depth. Either capped
          alone leaves 1 of 788 and position 15 stalling; both capped
          leave 0 of 788, 0 of 18 on position 15 at one thread and 3
          of 30 at four (30 of 30 uncapped). LDSE, the deeper
          re-search, hindsight, the line bound at four or six times
          the depth and Stockfish 19's shuffling gate do not end it.
          The two caps change 26 of 200 game trees at depth 14,
          middlegames among them, so a repair of this form is case 3
          of `docs/rules/gating.md`; under theta `bench 13` reads
          21,378,096 with them, three quarters on position 15, whose
          tree stays deep (untested here: D.9.3's correction reach,
          F.4's). *Waits for the maintainer:* the repair, its gate,
          and whether `bench 13` and the PGO profile keep position 15.
          *Repaired 2026-12-05 (maintainer's choice):* `c1a7fc9`, one seed
          `extension_reach` 2, the two caps past twice the depth;
          `bench 13` 15,405,915 / EBF 2.374, and at 8, the line bound's
          multiple, exactly 4,391,755; under theta 21,378,096, equal to
          the card's experiment build. Its gate RAR-S147, `[-5,5]` on
          one tune build, theta on both arms, arm B at reach 8, is
          handed over:
          `pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e444-stall-2026-12-05\run_s147.ps1`.
          *Gated 2026-12-06 (RAR-S147):* H0 after 8,698 games, the
          reach against none Elo −2.3 ± 4.1 (nElo −4.1 ± 7.3), no
          fault or time loss; predicted 0
          nElo [−4, +4], a narrow miss on the harm side. `c1a7fc9` is
          reverted (`61618da`; `bench 13` 4,391,755 / EBF 2.341
          again) and the stall is open. *Waits for the maintainer:* a
          rework, registered anew with the constants fitted around
          the stall refitted under it (`docs/rules/gating.md`), or (3)
          without a repair; and what `bench 13` and the PGO profile
          take, since under theta without a repair position 15 is
          895.6 million of its 900.9 million nodes.
- **E.15 The search rebuilt whole in Stockfish master's form — `R3` card, then `I2`/`V`, DONE 2026-12-14.**
  Done 2026-12-12 but for E.15.8, the board, added 2026-12-13 and done
  2026-12-14.
  Added 2026-12-12 (maintainer direction). Numbered at its addition and
  worked first; since the re-plan of the same day E.16 and E.17 follow
  it, all three before E.6 (the register's preamble).
  *The direction:* the search re-implemented from scratch as a port of
  Stockfish's development tree at `feb944e2` (2026-12-08): the search,
  the move picker, the histories and correction histories, the
  transposition table, the time management and Lazy SMP, with
  Stockfish's constants as seeds. No existing search code need survive,
  and the repository's structure may change. Rarog keeps its board as
  `board-speed` left it, the port of `sf_11`'s evaluation, its UCI
  shell and its Syzygy layer. The one change to the board is its
  emission order, made Stockfish's (E.14's question, folded here),
  beside any query the search needs and the board lacks. No SPSA
  inside this step: by the maintainer's decision of the same day the
  evaluation-coupled margins are fitted once after it, before the
  evaluation's steps (E.17), and the closing fit stays at the phase's
  end (F.4).
  *Decided by the maintainer the same day, on the agent's questions:*
  everything in Stockfish master's form (the search, the picker, the
  histories, the transposition table, the time management, Lazy SMP),
  Rarog keeping its board, evaluation, UCI shell and Syzygy layer; exact
  parity first, adaptations after (E.16.1); if the unfitted port reads
  below the old kernel the rebuild is still the line, with one fit of the
  evaluation-coupled margins before the evaluation's steps (the
  maintainer's SPSA, on their go) and the closing fit at the phase's end;
  the pre-rebuild head is `e4-rebuild` with `board-speed` merged,
  `3e7e777`, its fingerprint 4,391,755 reproduced.
  *Why, and what the evidence says:* Stockfish is the primary donor and
  shares Rarog's licence (PROCESS, *The independence boundary*), so its
  search may cross whole and be proved against the donor itself; the
  compact kernel, kept as ideas, could never be. The evidence does not
  promise strength. Unfitted, Stockfish's development search on Rarog's
  evaluation of that day read 53.6 ± 8.2 Elo below Rarog's search and
  88.7 ± 7.7 below the shape that became the compact kernel (RAR-O08,
  2026-11-13: bridges at time odds, the scale raw over raw). Fitted,
  the two shapes stand about level on two engines: Basilisk's
  `sf_19`-shaped search on its rebuilt evaluation read −12.9 ± 7.9
  against Stockfish 16 HCE (BAS-M32), and the compact kernel on the
  unfitted port stands about 24 below it, inferred (RAR-E77). The
  agent's reading, given to the maintainer before the work: the rebuild
  buys a search Rarog can verify against its donor, fit and keep as its
  own line, at the price of one fit and a deficit until that fit. It is
  not a measured gain.
  *Mechanism and interactions:* every search decision changes at once,
  so nothing fitted to the compact kernel carries: its 69-coordinate
  margin block and RAR-S145's theta, the clock's twenty-three
  constants, the two thread spreads, `LazyMargin`'s fit, E.7's price
  list, E.13's question and E.4.4.4's stall, which is the old kernel's
  and is read again on the new search (E.16.6; E.4.4.4, E.7 and E.13
  closed 2026-12-12). Stockfish's constants were
  fitted to a network's output at long controls: the evaluation enters
  the search through one conversion (E.15.5), and every constant
  compared with a static evaluation or a score is a seed on the wrong
  population until the margin fit.
  *Invariants:* the board's move sets (perft and the board's tests);
  one thread at a fixed depth reproduces the oracle's node counts, best
  moves and scores exactly (E.15.3); no per-node allocation, clone or
  lock (the rule module for engine code); the UCI surface the lists
  and the harness use; the lifecycle tests (stop, ponder, `MultiPV`,
  tablebases at the root and in the search, four threads).
  *Prediction, frozen 2026-12-12 before a line of the port was
  written:* the port after E.15.5's scale, unfitted, against the
  pre-rebuild head at `3+0.03` on one thread: **−85 Elo**, 80% band
  **[−140, −30]**; P(above zero) 0.05. Basis: RAR-O08's −53.6 against
  the search of that day and the compact kernel's +78.3 over that
  search (RAR-M90), about −132 together, less what a chosen scale, a
  native port and the evaluation's donor form return, none of them
  measured. *Use of the read, frozen:* it accepts and rejects nothing.
  Parity accepts the port as a port; the read sizes the margin fit's
  task. Below −140 after the scale, a defect outside the one-thread
  tree (the clock, the scale, the threads) is looked for before
  anything else is planned on the port.
  *Stop rule:* if parity is not reached, the port is not played as the
  line: the first divergence is reported with its trace and the step
  stays open.
    - **E.15.0 The inventories, the oracle and the registrations — `R3`, DONE 2026-12-12.**
      Started 2026-12-12. Stockfish's search system at `feb944e2` as a
      port specification and the board's services against its needs;
      the oracle, a copy of Stockfish at `feb944e2` outside the tree
      that reads Rarog's evaluation through a bridge library, takes
      Rarog's Zobrist tables and emits legal moves only, so that a
      faithful port has one tree to equal (the recipe and its patch
      are under `local/oracle/`, since no other engine's code is
      tracked); the base, `e4-rebuild` with `board-speed` merged, its
      fingerprint 4,391,755 reproduced.
      *Done 2026-12-12:* the oracle's plumbing reproduces unpatched
      Stockfish's `bench`, 2,429,098, with the network and Stockfish's
      keys restored, and its evaluation and keys equal Rarog's on 54,655
      positions; RAR-O15 is registered (E.15.5).
    - **E.15.1 The board: Stockfish's emission order and the search's queries — `I2`, DONE 2026-12-12.**
      Opens on E.15.0's inventories. The generators emit in Stockfish's
      order, legal moves only as now; the queries the search needs are
      added beside the hot paths. Perft and the board's tests pass; the
      old kernel's fingerprint moves and is not declared anew, since
      the kernel leaves in E.15.4.
      *Done 2026-12-12:* the generators in Stockfish's emission order
      equal Stockfish's lists on 116,447 positions (338,360 lists), and
      the Stockfish-form position services equal Stockfish's on 42,959
      states, 1,135,408 move rows and 9,250,214 legality rows.
    - **E.15.2 The port — `I2`, DONE 2026-12-12.** Opens on E.15.1. The transposition
      table, the histories, the picker, the search and quiescence, the
      root and iterative deepening, the time management, the threads
      and the engine's wiring, each written from E.15.0's
      specification with Stockfish's constants declared once, in a
      table a `tune` build exposes.
      *Done 2026-12-12:* the table, the histories, the picker, the search
      and quiescence and the root are written and proved at one thread
      (E.15.3). The threads (Stockfish's pool, its shared histories and
      its best-thread vote), the time management, the tablebases
      (Stockfish's root ranking, the probe in the tree and the
      variation's extension through the tables) and the shell's wiring
      followed (`d08a4e9`, merged by `3880db0`): the suite and the lints
      pass, 30 fresh processes at four threads reach `go depth 14` with
      a legal move, and 200 games of the port against itself at `3+0.03`
      end without a crash, an illegal move or a time loss. The constants
      are one table, `src/search/params.rs`, which a `tune` build
      exposes: 261 named entries, where the inventory's census counts
      331 literals, a difference E.17.1 reconciles when it names its
      surface. Not done here: a strength read at four threads (E.16.3)
      and the display's refit (E.16.5).
    - **E.15.3 Parity — `V`, DONE 2026-12-12.** One thread, fixed depth, a fresh table
      and fresh histories a position: the port's node count, best move
      and score equal the oracle's on the forty bench positions and on
      the 200 game positions (`tools/nps_positions_v1.jsonl`), at one
      evaluation scale shared by both. A divergence is found by the two
      engines' node traces and repaired in the port, or, where the
      board's contract differs from Stockfish's on purpose, in the
      oracle, each such difference recorded.
      *Done 2026-12-12:* `nodes_at_depth 12` on the 200 game positions
      equals the oracle in node count, best move and score on 200 of 200
      (8,417,410 nodes in all), the 40 bench positions at depth 13 on 40
      of 40 (2,350,061), and the two sequential runs without clearing
      between positions (8,722,327 and 1,935,164). No divergence was found
      after the three dependency branches were merged.
    - **E.15.4 The old kernel removed — `I1`, DONE 2026-12-12.** After parity. The
      compact kernel, its tune surface, probes, pricing and the tools
      and tests that read them go or are re-pointed; the suite, the
      lints and the lifecycle tests pass on the port alone and the
      fingerprint is declared anew, 2,875,125 / EBF 2.265. The
      documents' backticked paths into the old search (PLAN, PROCESS and
      the rule files) are fixed in the same commit.
      *Done 2026-12-12* (`4db7e3c` to `385de73`, merged by `6e6f1a1`):
      about 20,000 lines net left the tree with the `next-search`,
      `probes` and `pricing` features. `nodes_at_depth` and `nodestime`
      are in every build, and the trace stays behind `search-trace`. The
      suite, the lints, the PGO build with both node functions trained
      and the oracle comparison pass on the port alone.
      `tools/diag/tb_activation.py` and `tools/diag/tm_activation.py`
      read the old clock and wait for E.16.4 and I.3, their tests
      skipped with that reason.
    - **E.15.5 The evaluation's scale into the new search — `R2`, then `V`, DONE 2026-12-12.**
      One conversion from evaluation units into the search's, seeded at
      684/1024 (the value the compact kernel and Basilisk's
      `sf_19`-shaped search use) and read two ways: the residual of
      search against static evaluation beside the population
      Stockfish's margins were fitted on, zero games; then a registered
      one-dimensional read by games over a handful of values. No SPSA.
      *Done 2026-12-12* (RAR-O15, on the oracle, each arm against
      `HceScale` 1024 at 100,000 nodes a move): 512 −62.5 ± 14.1 Elo, 724
      −12.2 ± 14.5, 861 −4.0 ± 9.8, 1218 −0.0 ± 9.7, 1448 −4.2 ± 13.9,
      2048 −53.6 ± 15.0, the two fine arms over 2,000 games and the
      others over 1,000. At zero games (depth 13,
      `local/analysis/artifacts/e15-scale-2026-12-12/`) the scales nearest
      the network's population by rule rates and residual widths are 1024
      to 1448. **The scale is 1024:** no arm reads above it, so the
      conversion stays 684/1024 with nothing beside it, and E.17.1 fixes
      it as the fit's gauge.
    - **E.15.7 The node's cost: a tree-neutral pass proved by the oracle — `I2`, then `V`, DONE 2026-12-12.**
      Added 2026-12-12; worked before E.15.6, so that the unfitted read
      plays the node the line keeps. A profile of the port's node, then
      the removal of work the port repeats within a node, each change kept
      only if the oracle comparison of E.15.3 stays equal on every
      position (node count, best move and score) and PROCESS's pooled
      no-regression read does not fall under its registered floor; no
      game. E.0's lever 2, a neutral pass on the search side, refuted on
      the compact kernel's one item (D.16.3), is open again on this node.
      *Done 2026-12-12* (`d2b04f1`, `75dd8dd`, `9e2ca6d`, `619d427` and
      `29cf0b3`, merged by `2eba1da`): five changes kept, which leave the
      picker's and the searched lists' buffers unwritten, prefetch the
      child's table cluster, keep the threats, check squares and pins
      once a node, read a normal move's check from the node's sets and
      ask the table move's legality once; two tried and reverted (the
      histories' prefetches, the mailbox read). `bench 13` runs **19.6%**
      faster, 1.342 s to 1.122 s or 467 ns to 390 ns a node, and
      `nodes_at_depth 12` 14.1%, best of 15 interleaved rounds on an idle
      host, the ranges disjoint. The oracle comparison is equal on every
      position after each kept change and after the merge.
      *Departures, stated:* the builds timed were plain `pext` builds
      without PGO, not PROCESS's pooled read; the single changes were
      timed on a busy host, and two of the five were kept on the profile
      share they removed, not on time; after the merge the picker's sort
      path, changed to keep the build, was not timed again. The port's
      node on PGO builds is unmeasured and is E.16.7's.
    - **E.15.6 The unfitted read — `V`, DONE 2026-12-12.**
      The port at its chosen scale against the pre-rebuild head
      (`3e7e777`), both PGO builds, registered before any game with the
      prediction above; beside it Stockfish 16 HCE and four threads if the
      night allows. The read (RAR-M96, played 2026-12-12): **−50.7 ± 9.1**
      Elo at `3+0.03` over 2,000 games and **−33.5 ± 11.3** at `10+0.1`
      over 1,000, both inside their bands, with no time loss or fault.
      It is not below −140, so no defect is looked for outside the
      one-thread tree. Stockfish 16 HCE and four threads were not played:
      no decision before E.17 waits on them, and E.17.3's meter and
      E.16.3 read them. *Changed 2026-12-12:*
      the re-plan this leaf was to make after its read was made the same
      day, before it, on the maintainer's allowance (E.16, E.17; the
      number map), so its class is `V` alone (it was `V`, then `R3`). The
      read re-bases the phase's sum (Phase E's front matter) and, below
      −140, sends the work first to a defect outside the one-thread tree,
      as frozen above.
    - **E.15.8 The board rebuilt from nothing, at Basilisk's speed — `I2`, then `V`, DONE 2026-12-14.**
      Added 2026-12-13 (maintainer direction): the board written again
      from nothing, Basilisk's the main source, to match or pass its
      speed. It replaces the board E.15 kept. The card is
      `analysis/e158_board_2026-12-13.md`, approved the same day: a state
      a ply that undo leaves behind, one answer a node for blockers,
      check squares and threats, one coding of pieces and moves for the
      board and the search, one generator, one exchange test and one set
      of draw rules, the second ones and their tests removed, and names
      that say what a thing is and call nothing by another engine's
      name. Every answer, and so the tree, is unchanged.
      *Why here:* a speed change that moves no node is proved once and
      then carried by every later read, so the matches, the thread and
      node reads and the fit that follow play the board the line keeps.
      *Reads:* RAR-P80, zero games: an opening profile on the PGO build,
      the two boards on one recorded search, the pooled PGO read.
      Predicted +4% [+1.5%, +7%].
      *Accepted* by the card's §7: the fingerprint exact on every tier,
      the oracle comparison of E.15.3 equal, old and new board equal on
      every answer, and the pooled read. Falling short of Basilisk's
      board does not reject it: it is kept and the work goes on in cycles
      (maintainer decision). It lands as one commit on `search-rebuild`.
      *Stop rule:* under 2% to win on the opening PGO profile closes it
      `NO_CHANGE`.
      *Done 2026-12-14,* landed as `7882f9c`: **+17.19%** [+16.69,
      +17.69] nodes a second on `pext` and +18.74% on `avx2`, the tree
      and every answer identical. The board was 32% of the node, not the
      fifth the card took. Beside Basilisk's on the recorded search it
      takes 1.04 times the time, 1.02 with the work its replay leaves
      out: close, not level, and code placement alone moves that read by
      more. The cycles ended by their rule; what they tried
      and dropped is in RAR-P80. The board also keeps the count of men,
      and the picker's sort and its scored moves changed form, the order
      unchanged.
- **E.16 What the old search guaranteed, owed again on the port — `R2` card, then `V`, DONE 2026-12-14.**
  Added 2026-12-12 (the maintainer's direction of that day: what earlier
  phases did that the rebuild invalidates comes back as work). Every
  property Phases B to E established on the compact kernel, the classic
  kernel, Rarog's clock or Rarog's Lazy SMP was established on code that
  is gone. Where the port is exact, Stockfish's behaviour stands, E.15.3's
  parity covers the one-thread tree and E.15's lifecycle tests the rest of
  its invariants (E.15.4). This step takes what neither covers: the rules
  Rarog had and Stockfish lacks, and the properties that were measured
  rather than tested. Each leaf names its sources by step and ledger ID
  (Phase D's texts are in
  `local/docs/archive/PLAN-phase-D-2026-12-03.md`), its cheapest
  sufficient check and its cost: zero games, a test, or one fixed match.
  Its cheap checks precede E.17, since a guard restored or a defect found
  changes the trees the fit reads; its long reads (four threads, the
  cyclic controls) do not block E.17 and run when the host is free. No
  band: correctness and reads.
    - **E.16.1 The guards and behaviours not carried: one decision each — `R2`, DONE 2026-12-13.**
      Stockfish's behaviour stands wherever the port is exact. Each Rarog
      rule Stockfish lacks is listed with its origin, the evidence it was
      built on and the cheapest check on the port, and decided: kept out,
      or restored as a recorded departure from parity (PROCESS, *The
      independence boundary*), the oracle given the same rule or the
      difference recorded (E.15.3).
      *Worked 2026-12-12* (`analysis/e161_guards_2026-12-12.md`, the card
      with each item's origin, evidence, check and decision; RAR-R44):
      - *Restored:* dead material as a draw below the root (item 2,
        `55b628b`), case 1 of `docs/rules/gating.md`, the oracle given
        the same rule and equal on all of E.15.3's reads; the fingerprint
        is 2,817,446 / EBF 2.264.
      - *Kept out:* items 1, 4, 7 and 10; item 2's exact zero; of item 3
        the reserve at sudden death, the first iteration, the proved-mate
        stop and the single-move shortcut, on RAR-M96's games read again;
        item 9's root group and probe depth.
      - *Held by name:* the reserve and the first iteration on the cyclic
        controls, the fail-high stop and the won ending under E.16.2; the
        four-thread reserve under E.16.3; the tablebase box under E.16.4;
        item 8 under E.16.5.
      - *Decided by the maintainer 2026-12-13,* as recommended: item 5,
        Stockfish's form of MultiPV's answer, of the vote for the move and
        of the stop, which replaces D.5.3.1's answer by the main thread and
        D.5.3.3's weight; item 6, the halfmove-clock contract restated to
        the port's form (section 2, *Standing contracts*) and the wrapper
        kept as Stockfish has it.
      - *The list corrected:* the port's helpers already search every
        MultiPV line (item 5); the old engine and the port have the same
        probe-depth rule, and only the old tree's reach made the test
        read zero (item 9); E.16.2's matches, at one thread and without
        tables, cannot read two of item 3's guards.

      The list as the port's wiring and the
      old kernel's removal left it on 2026-12-12; a test named here
      asserted the rule and left with the old search:
      1. The draw verdict that takes no correction (D.6.15; before it 703
         of 712 verdict leaves carried one), deleted with the old
         search's evaluator: a fixture test and the per-position
         fresh-process differential.
      2. The dead-material draw in the search, where Stockfish scores the
         evaluation (`search_returns_legal_root_move_in_drawn_material_positions`),
         and the exact-zero rule-50 draw, where Stockfish scores ±1
         (`rule50_quiet_position_at_clock_100_is_a_draw`): a test each
         against the draw policy (section 2, *Standing contracts*).
      3. The clock's guards, kept through D.7.9.1 (RAR-R34): the reserve
         under `Move Overhead` and its four-thread extra; the
         first-iteration guard, with the node budget that waited for the
         first iteration; the tablebase box (the hard limit at the
         optimum at a DTZ root, B.5.2.1); the fail-high stop at twice
         the target (RAR-R25); the proved-mate stop, where Stockfish
         stops only at a mate in three plies or mated in two (E.13);
         the single-move shortcut at depth 2, where Stockfish caps a
         single legal move at half a second; and the won ending's 8 s
         bound (`won_ending_does_not_sink_the_clock`), where Stockfish's
         clock took 8.24 s inside its 17 s maximum. Each is read against
         E.16.2's games.
      4. Bound `info` lines: Stockfish prints them only past 10,000,000
         nodes, and the old search's line for a stopped fail high, which
         named the move played, is not carried (D.7.8.4;
         `stopped_fail_high_line_names_the_move_played`): a user-visible
         output, so a test and a changelog line either way.
      5. Helpers searching every MultiPV line, the main thread answering
         (D.5.3.1), and the depth-weighted vote (D.5.3.3) with D.14's
         strict majority, both maintainer decisions an exact port does not
         follow (*Holds*).
      6. The halfmove clock entering through Stockfish's evaluation
         wrapper (its rule-50 term), where the standing contract says the
         evaluator does not read it and the table stores a raw evaluation
         (`tests/evaluator.rs`, RAR-E76): the contract restated, or the
         wrapper's term departed from.
      7. Stockfish's `Skill Level`, `UCI_LimitStrength` and NUMA options,
         not ported: recorded as not ported, or ported.
      8. The score's display, calibrated on the compact kernel (D.7.12):
         restated with E.16.5's refit. On the port a queen up displays
         as 2642 and a cursed win as 65.
      9. Tablebases: the root kept only its best-ranked group, where
         Stockfish ranks the moves and keeps every one
         (`a_won_tablebase_root_reports_its_best_ranked_group`,
         `a_drawn_tablebase_root_reports_only_the_drawing_moves`), and the
         probe-depth gate held smaller sizes to zero hits, where
         Stockfish probes them at any depth
         (`syzygy_probe_depth_gates_only_the_largest_usable_size`); a
         root's `tbhits` now counts every root move. Read with E.16.4.
      10. Left with the old search and owed a decision only if a later
          step wants them back: the donor-evaluation hook's hand-over of
          the root score, and the test of `LazyMargin`'s seed
          (`fresh_evaluator_holds_the_default_lazy_margin`).

      *Stop rule:* each item closes on its decision; a rule restored is a
      repair, gated as its case in `docs/rules/gating.md`.
    - **E.16.2 The clock at the rated controls — `V`, DONE 2026-12-14.**
      Stockfish's time manager replaces Rarog's clock whole and is
      unfitted to Rarog: its constants enter F.4's surface. Sources:
      A.3.3 (RAR-R11, the clock started at the `go` parse), D.1.2.2
      (RAR-R28, the clock floor), D.7.10 (31% of sides under 100 ms at
      `3+0.03`), D.20 and D.22 (RAR-R37, RAR-R40: the cyclic controls),
      D.1.1 and D.1.6 (RAR-R13, RAR-R19 to RAR-R27: the rec1 to rec3
      stalls), D.6.20 (the won ending that sank the clock), and E.13,
      closed 2026-12-12: its stop left with the old clock, and Stockfish's
      own stop on a short mate in a timed search is ported. Checks: one
      fixed match each at `3+0.03`, `10+0.1`, `40/10` and `40/1` against
      the pre-rebuild head, reading time losses, the clock floor and the
      result beside E.15.6's from the same games; `tm_rec_probe.py` on
      rec1 to rec3 at `60000+600` and `180000+2000` and the won-ending
      test, zero games; a test that the clock starts at the `go` stamp.
      The tools that read the old clock are rewritten or retired first
      (E.15.4). *2026-12-12:* RAR-M96's 3,000 games against the
      pre-rebuild head at `3+0.03` and `10+0.1` had no time loss or fault;
      the clock's floor was read from those kept games by E.16.1
      (`analysis/e161_guards_2026-12-12.md` §3): the lowest clock of any
      game is 111 ms at `3+0.03` and 57 ms at `10+0.1` against the
      pre-rebuild head's 36 and 37, the median game's 380 and 400 against
      107 and 64.5, and no move ran past its maximum by more than 1 ms.
      The cyclic controls are not played. *Held here from E.16.1:* on them
      Stockfish's maximum leaves under the old 20 ms at clocks up to 158
      ms, 5 ms at worst, so `40/10` and `40/1` are read for overruns and
      for moves stopped inside the first iteration as well, either of
      which restores its guard; and the probe decides the fail-high stop
      at twice the target (RAR-R25) with the won ending, now 5.99 s.
      *Stop rule:* a time loss, a floor under the old clock's at
      the same control or a failing probe is a defect, repaired before
      E.17's run; otherwise the leaf closes with its reads recorded.
      *Registered 2026-12-14* (RAR-R46), the sudden-death half being read
      already: the probe, zero games, and 1,000 games at `40/10` and 2,000 at
      `40/1` on fastchess, with the rules that give each held guard back. The
      test of the clock's start is in
      (`the_clock_starts_at_the_go_stamp`, `ee56972`).
      *The probe, 2026-12-14:* rec3 took its whole maximum at
      `180000+2000`, 132 s, 70 s of it in one re-search of a move already
      chosen. By the rule the fail-high stop is restored, at twice the
      target as before but checked during a re-search too (`4af5ac5`, the
      port's second departure from parity, on the clock only, so the
      fingerprint and the oracle's trees stand): rec3 ends at 37 s. It acts
      on 0.7% of searches at `3+0.03` and on none of 500 at `10+0.1`.
      *Read the same day* (RAR-R47): it does, −10.4 ± 8.1 Elo and −19.6 ±
      15.2 nElo over 2,000 games, below its harm rule, so it is out again
      (`8be660b`). rec3's long think stays
      open as E.10's, beside the maximum's own constants; it lost no game
      on time, and E.17's run does not wait for it. The two
      cyclic matches of RAR-R46 decide the reserve and the first iteration.
      Both were started by one command, `run_e162.ps1`.
      *Closed 2026-12-14* (RAR-R46): no time loss and no move past its
      clock in 1,000 games at `40/10` and 2,000 at `40/1`, +6.3 ± 11.5 and
      +14.6 ± 9.8 Elo over the pre-rebuild head. The reserve stays out. The
      first iteration's guard is back (`9ab8f7d`, the port's second
      departure from parity, time only, `bench 13` exact): with 11 to 30 ms for a period's last move 402 of 35,280
      searches were stopped inside it and played the first move generated,
      none since. At one thread and without tables; four threads are
      E.16.3's and tables E.16.4's.
    - **E.16.3 Threads — `V`, DONE 2026-12-14.**
      Sources: RAR-M83 (four threads were worth 1.37 doublings to Rarog
      against Stockfish's 1.54 before D.13), RAR-M82 and RAR-P54 (the
      explicit placement list), D.19 (RAR-R41: `go depth` at four threads
      stalling on bench position 15), D.5.20 (the PGO build fails unless
      every thread's copy of the search ran), D.10 (large pages), D.13
      (the correction tables shared). Checks: the four-thread scaling read
      in RAR-M83's form, one thread against four at `10+0.1` with the
      placement list and its R as its validity check, the maintainer's
      (about nine hours); `go depth 13` at four threads on bench position
      15, 30 tries, zero games; the PGO training's coverage check
      re-pointed at the port's functions (E.15.4); the port's table and
      histories routed through the large-page allocator, with its Linux
      test. Stockfish shares the correction, pawn and continuation
      histories between threads, so D.13's construct tests are rewritten
      for it. *Held here from E.16.1:* the 30 ms the old clock kept back
      at several threads, without which about 1.3% of four-thread games
      were forfeited; the scaling match is read for time losses, the
      largest overrun of the maximum and the four-thread arm's floor, and
      a time loss restores it. *Stop rule:* a stall or an untrained
      thread's copy is a
      defect; a scaling read under RAR-M83's goes to the maintainer beside
      E.17.3's four-thread meter; otherwise closed.
      *Registered and half read 2026-12-14* (RAR-M97). Without games, all
      pass: no stall in 180 searches at two and four threads, where the
      compact kernel stalled in 10 of 12; a four-thread move stops within 2
      ms of its maximum, as at one thread; large pages cover the tables on
      Windows and Linux; the PGO check names the port's functions. Open,
      the maintainer's (`run_e163.ps1`, about four and a half hours, not
      nine: RAR-M83's other two engines are not played again): one thread
      against four, one against double time, which sets the worth of a
      doubling for this search, and four a side against the pre-rebuild
      head at `3+0.03`, where the clock runs lowest.
      *Closed 2026-12-14* (RAR-M97): no time loss and no move past its
      clock in 2,000 games of the port at four threads, so the 30 ms
      stay out. Four threads read +171.5 ± 10.0 Elo and double time
      +122.2 ± 10.5: 1.40 doublings [1.26, 1.55], not under RAR-M83's
      1.37. Over the pre-rebuild head at four threads and `3+0.03`,
      +8.0 ± 11.4. Nothing is left open for E.11.1's threads item.
    - **E.16.4 Tablebases — `V`, DONE 2026-12-14.**
      Sources: B.5.2.1, RAR-S93 and RAR-S94 (the root ranking, probes off
      at a DTZ root, the line through the tables), D.9.1 (PROTO-9,
      PROTO-14, PROTO-15), D.9.2 (the poll after a probe), D.9.3 (the
      search's explosion with tables, carried to G.6), D.9.4 (RAR-S140,
      RAR-S144: the activation read). Checks: Rarog's Syzygy layer called
      from the port's root and search, with its fixture tests; the
      activation read's tool, whose budget reads the old clock's
      constants, rewritten for Stockfish's time manager, then RAR-S93's
      read run once on the port (E.12.1, item 1); D.9.3's explosion read
      again on its roots and D.9.2's, zero games, about an hour; D.9's
      triggers (PROTO-10, PROTO-11, PROTO-15, TT-11, the ±2 cursed score)
      checked against the port, whose band handling reopens TT-11.
      *Held here from E.16.1:* the tablebase box. At a root the tables
      rank by DTZ the old hard limit was the optimum and the line's walk
      ran once, at the end; the port keeps its ordinary maximum and walks
      at every printed line. The activation read's time losses and moves
      over the optimum decide it. *Stop
      rule:* the activation read passes by its frozen rule; an explosion
      the old search did not have is a defect.
      *Read without games 2026-12-14* (RAR-R48). On 288 endings of seven
      to ten men with tables the port's tree explodes on 5, the compact
      kernel's on 57, Stockfish 16 HCE's on 9; none of 96 first moves at
      `2+1` reached its maximum, where the kernel ran five to its limit;
      four threads beside the tables show no fault. D.9's triggers: none
      fired, and the port's own form closes TT-11, the cursed score and
      D.9.2. On clocks of 60 to 400 ms no answer came after its clock,
      but the walk through the tables for the displayed line ran up to 52
      ms past the maximum, so RAR-S97's rule is back by judgment
      (`2b6492a`, `bench 13` exact): under a clock it starts only with
      ten times `Move Overhead` left. The activation read's tool is
      rewritten for the port's clock (`tools/diag/tb_activation.py`).
      Open, the maintainer's: RAR-S148 (`run_e164.ps1`, about half an
      hour), the activation read, the same endgames on a nearly spent
      clock, and whole games with tables.
      *Closed 2026-12-14* (RAR-S148): every clean tablebase win won and no
      time loss or fault in 5,000 games, so the optimum as the limit at a
      root ranked by DTZ stays out. The port reads −28.4 ± 9.0 Elo against
      the pre-rebuild head in 2,000 whole games at `3+0.03`, all of it
      before the tables and about what RAR-M96's −50.7 and the faster
      board give (inferred); E.17 starts from there at one thread.
    - **E.16.5 Reporting — `V`, DONE 2026-12-14.**
      Sources: D.7.12 (the score's calibration and the WDL cubics, fitted
      on the compact kernel's games by `tools/wdl_fit.py`; `UCI_ShowWDL`),
      D.3.9 and D.8.13 (the info sink and its format). Checks: the WDL fit
      and the score's calibration refitted on 2,000 self-play games of the
      port at E.15.5's conversion, one fixed match; `hashfull` over
      Stockfish's clusters; the info lines' format tests. *Stop rule:*
      closed when the refit lands as a change of the display alone, the
      fingerprint exact.
      *Read 2026-12-14* (RAR-E79) on RAR-R47's 2,000 games, both arms the
      port, so no match is played; `tools/wdl_fit.py` now undoes the scale
      the games were printed through. On held-out games the refit's log
      loss is 0.4837 against the old constants' 0.6232 and its widest gap
      0.032 against 0.300. The frozen limit was 0.03 and a true model
      would break it 98 times in 100, so it was recommended all the same
      and the maintainer took it that day (`6f4b63b`, `bench 13` exact; a
      queen up at the start prints 1,484 for 2,642). `hashfull` and the info lines' format
      hold. The display is refitted again at E.12.1 on the release head.
    - **E.16.6 The decided-ending stall and the bench — `R2`, DONE 2026-12-14.**
      E.4.4.4's stall (RAR-R42, RAR-S147, RAR-R43) was the compact
      kernel's: on 788 decided endings to depth 22 within 30 million
      nodes, Stockfish 11, 16 HCE and 19 finished all, Rarog left 234
      unfinished under theta and 248 at its seeds (RAR-R43). Read:
      RAR-R43's 788-ending read on the port, zero games, which says
      whether the stall is gone or is the board's or the evaluation's; and
      the port's `bench 13` by position, whether one runs away. Then the
      question the maintainer left open: whether `bench 13` keeps position
      15 for the fingerprint and the PGO profile, and whether a node limit
      a bench position is wanted (RAR-R43). *Stop rule:* no stall and no
      runaway closes it with the read recorded; a stall on the port is
      carded here before E.17.
      *Read 2026-12-14* (RAR-R45): none of the 788 endings unfinished at
      depth 22, so the stall was the compact kernel's. `bench 13` has no
      runaway; its dearest position is 15, 15.1% of the nodes, 2.7% at
      depth 19, where position 9 takes 26.7%. Recommended: position 15
      stays, and a limit of 1 million nodes a bench position, which leaves
      today's fingerprint.
      *Decided 2026-12-14 (maintainer):* no limit, position 15 stays. The
      search is checked for explosions instead, by the standing contract
      of that name (section 2), and the limit is opened again only if the
      check finds one.
      *Read again the same day* on 280 ordinary positions (RAR-R45's
      addendum): to depth 20 the port leaves none unfinished and has no
      iteration that jumps, as Stockfish 16 HCE; the compact kernel left 22
      and jumped 7 times. With tables it is still E.16.4's to read.
    - **E.16.7 The node beside Stockfish 16 HCE's and the oracle's — `R2`, then `I2`/`V`, DONE 2026-12-14.**
      E.7's surviving question, and the node-cost term outside the phase's
      old sum: the evaluation port's node in the compact kernel cost 1.25
      to 1.27 times Stockfish 16 HCE's (RAR-P77), 41 to 45 Elo at
      RAR-M92's price,
      inferred. Read, zero games, after E.15.7: RAR-P77's profile and
      timed read on the port, block by block, beside Stockfish 16 HCE and
      beside the oracle, which runs the same tree on the same evaluation
      through a bridge, so that only the search side compares; the count
      of evaluations a node on the port (E.6.1's card). Then RAR-M92's
      price read again on the port, one fixed match in its form (1,600
      games against Stockfish 16 HCE, the node rate equalised by time
      odds). A search side
      slower than the oracle's is a defect of the port, repaired under
      E.15.7's rule; a gap to Stockfish 16 in the evaluation is E.6's.
      *Stop rule:* the search side within the read's noise of the oracle's
      closes it; otherwise each cause found is a neutral repair, and none
      at 1% of the node closes it.
      *Read 2026-12-14* without games (RAR-P81), on the rebuilt board: the
      node 334.0 ns against Stockfish 16 HCE's 307.3, 1.087 times, from
      1.26; the evaluation 4.6 ns a node dearer, from about 20 (E.6.1);
      outside the evaluation the port takes 0.73 of the oracle's time on
      the same trees, so nothing there is repaired.
      *Closed 2026-12-14* (maintainer decision) by its stop rule, the
      search side being no slower than the oracle's. The match that prices
      the rate feeds nothing before E.6 and E.9.4, and E.17 changes the
      tree it would be read on, so it moves to E.17.3's meter (its item
      4), where the meter's own read is its baseline.
- **E.17 The fit of the ported search: its margins and the amounts beside them, on Rarog's evaluation — `R3` card and sweep, then the maintainer's SPSA and `V`, DONE 2026-12-18.**
  Added 2026-12-12 (maintainer decision of that day: one fit of the
  evaluation-coupled margins after E.15 and before the evaluation's steps,
  the maintainer's SPSA on their go; the closing fit stays at F.4).
  Stockfish's constants were fitted to its network's output at long
  controls, and every constant compared with or added to a static
  evaluation or a score is a seed on another population (E.15). The
  zero-game read of 2026-12-12 on the oracle at depth 13
  (`local/analysis/artifacts/e15-scale-2026-12-12/`) measured how far: at
  `HceScale` 1024 the null move's entry condition holds at 0.43 of the
  network's rate, the furthest of those rules, the LMR alpha-evaluation
  clamp at 0.67, reverse futility at 0.93 to 0.95, razoring and the
  futility rules within 0.95 to 1.07. *Widened 2026-12-14 by E.17.1's
  card,* on PLAN's question of that day (*the order*): the run also holds
  the reduction, history and ordering amounts, as unfitted as the margins.
  "The margin fit" until then.
    - **E.17.1 The surface and the sweep — `R3`, DONE 2026-12-14.**
      The card is `analysis/e171_margin_fit_2026-12-14.md`, its
      registration and readings RAR-S149; no engine source changed.
      Verdict: `READY_FOR_IMPLEMENTATION`.
      *The surface,* 159 constants: the 65 evaluation-coupled margins (66
      of the options by the census's rule, less `AspDelta` as too coarse)
      and 94 reduction, history and ordering amounts, since in the one
      comparable first fit history updates, ordering and reductions
      carried a third of the gain (RAR-S128's read by group). The
      wrapper's `EvalMaterialDiv` is in, the one place where the
      evaluation's material profile, measured opposite to the network's,
      meets the margins. *Fixed, each for its cause:* `HceScale` at 1024
      and eight more constants as gauges; two factors redundant beside a
      neighbour; the
      three blends whose weights sum to 1024, which moved apart can
      return a fail high below beta; nine seeds under 8; the evaluation's
      own `EvalMaterialPawn` and `EvalRule50Div`; plies and counts; the
      table's and the clock's constants.
      *The reads* (zero games but the smoke): 159 of 160 coordinates move
      `bench 13` and none of 320 perturbed readings runs away. Rule 8's
      sweep: floor 9, `LmrTableScale` curved, so the tune opens. A
      move-quality sweep beside it found no point better than a seed and
      was not the better instrument by its frozen criterion. The smoke,
      120 games, was clean.
      *What rule 8's sweep can decide:* liveness and disasters, no more.
      Any change, one unit included, re-rolls the move on a fifth of the
      positions, so its floor is the search's own; a tune opens when one
      line of five wobbles the right way. The card proposes a finer read
      for F.4 at a higher cost and does not claim it proved.
      *Found beside its question:* through move 20 the port spends 21%
      and 24% less time than the pre-rebuild head in the 4,000 games
      between them, the contrast RAR-R34 read at +30.0 ± 8.8 Elo on the
      old kernel. RAR-R49 tested it, the port's clock reshaped against the
      port's own, and says nothing: the reshape was too weak for its wire
      (1.138 against 1.15). RAR-R50 played it again at the head's spending
      and reads +17.6 ± 6.1 Elo: the port's clock is misfit at `3+0.03`.
      And three declared ranges off the surface end the
      engine (F.4). PROCESS's margin block is restated on the 65
      margins (*Evaluation change under a fitted search*, step 4).
    - **E.17.2 The tune and its gate — `V`, DONE 2026-12-16.**
      One registered run by rule 7c, RAR-S149, the maintainer's, on their
      go: 159 coordinates at `3+0.03`, perturbation two steps, `r_end`
      0.00155, checkpoints at 2,000 and every 1,000, ceiling 6,000; about
      13.5 hours to the first checkpoint and 40.5 to the ceiling. Its
      command is in the record and the card.
      *Then, in this order:* the theta audit; theta read for explosions
      (section 2, *Standing contracts*); the gate, theta against the
      seeds on the tune binary by PROCESS's rule for a tune (*SPSA
      go/no-go procedure*, item 9), its registration written at the stop;
      2,000 games at `10+0.1` with a harm line of −13 nElo, since the
      seeds were fitted long and the tune plays short; the bake.
      *Frozen prediction* (RAR-S149): theta over the seeds +20 Elo, 80%
      band +6 to +45, the gate passing with 0.8; after the sweeps the
      agent would say nearer +15. The planning prior of +56.8 to +138.6
      (RAR-S128, RAR-S73, BAS-S23) held scale misfits this surface does
      not have. *Stop rule:* the run stops by rule 7c; H0 at its gate
      leaves the seeds.
      *The tune, 2026-12-16:* stopped quiet at its first checkpoint,
      2,000 iterations and 60,000 games: no fault, rail or clamped arm,
      no coordinate over the line (the largest |z| 3.24 against 3.60),
      the tune's own read of its gain +30.0 Elo (null SD 7.2), which
      is not a gate. That read being +10 or more, the gate is 6,000
      games by the frozen rule. Theta is the checkpoint's rounded
      centres, `local/tools/results/rar-s149-fit/theta-2000.txt`.
      *Beside it:* RAR-R50, played 2026-12-15, 4,000 games (RAR-R49's
      2,000 say nothing by their wire): the reshaped clock reads
      +17.6 ± 6.1 Elo over the port's own. By its frozen use the agent
      recommended the clock's fit before E.17.3, after this step's
      bake, and the maintainer decided it the same day (E.17.4,
      E.17.5). This step's tune, gate and `10+0.1` read end on
      Colosseum CLI 0.5.0 (*Holds*).
      *Theta's audit and the explosion read, 2026-12-16* (RAR-S149,
      zero games): seven full-step movers, no rail or reversal, the
      frozen *Movers* predictions all four missed. The explosion read
      finds nothing unfinished but two iteration jumps by the
      contract's clause (b), bench position 9 at depth 18 and a game
      position at depth 20, which the seeds make one ply later and
      dearer; `bench 13` under theta 1,951,663, its dearest position
      10.1%. By the contract's words a finding, by RAR-R45's own rule
      none. The maintainer ruled it not an explosion the same day: the
      gate and the `10+0.1` read are registered as RAR-S150, one
      command, the maintainer's; the bake, if both pass their lines,
      must reproduce `bench 13` 1,951,663. Clause (b)'s future is
      open (*Holds*).
      *The gate, 2026-12-16* (RAR-S150, the maintainer's one command,
      on Colosseum CLI 0.5.0): theta against the seeds on the tune
      binary, **+29.3 ± 4.9 Elo** at `3+0.03` over 6,000 games (nElo
      +52.3 ± 8.8), the interval above zero, so the gate passes, inside
      the frozen band [+6, +45]; at `10+0.1` over 2,000 games
      **+30.7 ± 7.6 Elo**, nElo +61.6 ± 15.2 against the harm line −13.
      No fault or time loss in either. *The bake:* `d47bfec`, the 159
      seeds in `src/search/params.rs` set to theta (142 values move),
      and the clean PGO build's `bench 13` reads 1,951,663 / EBF 2.216,
      the development head's fingerprint. The f8 tie-break anchor was
      folded into its sister before it (`c8b6115`: the two promotions
      transpose), and the pinned trees are the fitted search's own.
    - **E.17.3 The rebuilt engine's gate — `V`, DONE 2026-12-18.**
      *The gate, 2026-12-18* (RAR-S151, the maintainer's one command):
      the fitted port (`7f8d772`) against 2.8.0, the `[0,3]` SPRT at
      **H1** after 856 games, +129.5 ± 17.4 Elo at the stop, which
      leans high; so the rebuilt engine is accepted on
      `search-rebuild`. Against the pre-rebuild head **+28.2 ± 8.6**
      over 2,000 games at `3+0.03`, so the frozen use for a port below
      it does not fire. *The meter* (RAR-M99): **+28.6 ± 6.4** over
      Stockfish 16 HCE at `3+0.03` (4,000 games) and **+37.3 ± 11.2**
      at `10+0.1` (1,000), so rule 1's line of 32 below is not crossed
      and rule 2 does not fire; rule 3 is void, four threads being
      left to E.11.1; +20.0 ± 9.6 over Basilisk 1.12.0 (2,000). No
      fault or time loss in any. Every size was predicted too low.
      *Decided 2026-12-18* (maintainer): the order stands. E.11.1's
      unread reads, four threads and the longer control, are played
      when a decision uses them, not ahead of E.6 to E.10.
      E.4.4.5 until 2026-12-14
      (maintainer decision of that day). It was the evaluation's gate; since
      the search's rebuild (E.15) it gates the evaluation and the search
      together, after the fit, and nothing of either lands before it.
      E.4.4's unit was cleared only for its fit, inside the compact kernel
      (RAR-E77). Registered before any game, with a bracket widened for the
      large prior and its reason stated.
      *Registered 2026-12-18* (RAR-S151, the gate; RAR-M99, the meter;
      one command, `local/analysis/artifacts/e173-2026-12-18/run_e173.ps1`,
      as amended before any game, below): the fitted port
      (`7f8d772`) against the pre-rebuild head, 4,000 games at `3+0.03`
      and 2,000 at `10+0.1`; the SPRT against 2.8.0 on the **default**
      `[0,3]` bracket, capped at 5,000 pairs, not a wider one: at the
      prior's +130 nElo it stops in about 900 games, so widening saves
      minutes and accepts on a weaker bracket; PROCESS's `10+0.1`
      direction read against 2.8.0, 1,000 games; the meter's three reads
      (4,000, 2,000 and 1,000 games); and, by the maintainer's request
      of 2026-12-18, 2,000 games against Basilisk 1.12.0 with both
      engines' depth and speed, deciding nothing. Rule 1's line is set
      again at **32 below** (the chain −16, the margin 16).
      *Amended the same day, before any game* (maintainer decision on
      what each read decides): five reads, about 2 hours 20 minutes. The
      head at `3+0.03` at 2,000 games, then the SPRT; Stockfish 16 HCE
      at `3+0.03`, Basilisk, and Stockfish 16 HCE at `10+0.1` last at
      1,000 games (the scaling to longer controls is needed). Dropped:
      the head at `10+0.1`, the four-thread read (E.11.1's own decides
      the threads' question) and PROCESS's `10+0.1` direction read
      against 2.8.0, waived for this unit since every part read at
      `10+0.1` was positive and the expected gain is near +88. Worked after E.18.4 and E.17.5
      (maintainer decision 2026-12-15): it plays on Colosseum CLI 0.6.0
      and its candidate carries the fitted clock.
      *What it compares:* first the fitted port against the pre-rebuild
      head `3e7e777`, the old search on the same evaluation, which is the
      open question: the port stands 28.4 ± 9.0 below it unfitted
      (RAR-S148), and E.17.2's gate reads theta only against its own
      seeds. *Frozen use, added 2026-12-12:* if the fitted port reads
      below the pre-rebuild head, that is brought to the maintainer with
      both intervals before any evaluation step is registered on it.
      Then the fitted port against 2.8.0's rebuild, the registered SPRT
      that lands the engine. It is expected to end soon: RAR-E77's +79.4
      for the evaluation and the figure above leave about +50 before the
      fit, inferred, since the two have not met. Its prior is re-based at
      the registration on E.17.2's gate.
      *The meter, registered with it (added 2026-12-03, a third read
      2026-12-04):* the candidate head to head against Stockfish 16
      HCE (RAR-M89's binary and options) at `3+0.03`, at `10+0.1`, and
      at `3+0.03` on four threads with the explicit placement list
      (RAR-M82), since the rating lists rate four CPUs. Use: where the
      line stands after its largest steps, which sizes E.6 to E.10 and
      E.11's reads. PROCESS's `10+0.1` direction read stands beside
      it. Each read is sized at the registration from the decision it
      feeds. On H0 the rebuilt engine does not land, and the
      maintainer decides before a later step of the phase opens. The
      meter's rules, frozen at the registration and restated
      2026-12-12 where the rebuild moved their targets:
      1. *The size of the gap.* The line of 40 below at `3+0.03` was
         set on the old sum, which started from about 24 below
         (inferred); it is set again at the registration from E.15.6's
         read and E.17.2's gate, and a gap beyond it re-orders the
         phase before E.6.
      2. *The clock.* A gap at `10+0.1` wider than at `3+0.03` by more
         than their combined interval opens, at E.11.1, Stockfish's
         time manager fitted on Rarog at `10+0.1`, a block of F.4's
         brought forward; I.3's items were the old clock's. Otherwise
         the clock stays F.4's and I.3's. *Read 2026-12-15:* RAR-R50
         (RAR-R49's question, played again) finds the port's clock
         misfit at `3+0.03`, the old head's spending +17.6 ± 6.1 Elo
         over the port's own (the port spends 21% and 24% less than
         the old head through move 20). The maintainer decided the
         same day that the clock is fitted before this gate (E.17.4,
         E.17.5), so this gate reads the old head with the fitted
         clock in its candidate.
      3. *Threads.* A gap at four threads wider than at one by more
         than their combined interval opens at E.11.1 what E.16.3 left
         open; I.5's first item, the continuation history shared, is
         already the port's form. Otherwise it opens only where
         E.11.1's four-thread read is under the gate's line, since
         that read binds E.11.2 (maintainer decision 2026-12-04).
      4. *The price of speed* (E.16.7's match until 2026-12-14): RAR-M92's
         form on the fitted port, 1,600 games at `3+0.03` against
         Stockfish 16 HCE with the port's clock longer by the ratio of
         the two nodes (1.087 in RAR-P81, read again on the fitted
         head), about 25 minutes. The meter's `3+0.03` read is its
         baseline. Played only when a step that uses the price opens:
         E.6.1's card, if its excess keeps E.6 open, or E.9.4.1's
         registration. Until then RAR-M92's 1.67 Elo for 1% stands as
         a prior, read on the compact kernel.

      The gate's and the meter's games are kept: E.8 reads its bound
      and the decided-ending tail on them, and E.9.1 its admissibility
      test.
    - **E.17.4 The clock's fit: its card — `R3`, DONE 2026-12-17.**
      Added 2026-12-15 (maintainer decision) on RAR-R50's +17.6 ± 6.1 Elo
      at `3+0.03`, a block of F.4's brought forward; `R2` until the
      maintainer had it worked as `R3` on 2026-12-17, its surface reaching
      past the budget's named constants into the search's own stops. The
      card is `analysis/e174_clock_fit_2026-12-17.md`, its registration
      and readings RAR-R51. Verdict: `READY_FOR_IMPLEMENTATION`.
      *One engine step,* behaviour-neutral (`27bcd1b`): the 24 literals of
      the search's own stops (`check_iteration_time`: a falling score, a
      best move unchanged, a best move that keeps changing, a best move
      with most of the nodes) are tune options, so the clock has 50 named
      constants; `bench 13` 1,951,663 and 298 clock searches end on the
      same node as before.
      *What the card settles:*
      1. *The misfit on 0.6.0.* The book's move number alone moved the
         seeds: 114 ms a move in the first ten moves and 2,030 through
         move 20, against 95 and 1,830 on 0.5.0 and the pre-rebuild
         head's 126 and 2,392. RAR-R50's figure is a 0.5.0 figure and
         not the size of what is left, which no game on 0.6.0 prices.
      2. *The surface,* 23 of 50: nine of the budget's constants and
         fourteen of the stops'. *Fixed, each for its cause* (RAR-R51):
         nine gauges and line anchors; the three slopes across controls
         and the adjustment's offset; ten dead at this control (the five
         `movestogo` constants, the clock's share on the optimum and on
         the maximum, two bounds never reached, the ponder divisor); four
         beside a neighbour, tied or a count.
      3. *The control.* `3+0.03`, where the misfit was measured and the
         gates play. The slopes stay fixed, so the fit moves the level by
         one factor at every control, and theta is read over 4,000 games
         at `10+0.1` under a harm line of −9 nElo before the bake.
      4. *Earlier against more.* The surface holds them in different
         coordinates: the optimum's curve over the ply, and the horizon
         under one second, which sets the 350 to 480 ms the clock settles
         at. A tune cannot price them apart; the gate's games show which
         theta took.
      5. *The reads* (zero games but two runs of 120): the 22 coordinates
         the wire can read are live, and the cut for the side behind on
         the real clock; the ten constants named dead read dead; none of
         200 settings ends the engine or overruns a clock; both runs
         clean. Rule 8's sweep cannot read a clock, since `bench` and WAC
         run without one: its flatness question is answered by RAR-R49's
         and RAR-R50's games.

      *What the run cannot fit, and where each goes* (RAR-R51): the
      slopes across controls and the clock's two shares (27% and 35% of
      the moves at `10+0.1`, none at `3+0.03`), to F.4's clock block at
      a longer control with this fit's bases held; the five `movestogo`
      constants, to a tune at a cyclic control once the wrapper plays
      period clocks; the root average's weights, to F.4's search block;
      `Move Overhead`, to no tune.
      *The search is not fitted again after it* (the agent's judgment,
      2026-12-15, not measured): both arms of every pair of RAR-S149's
      play one clock; the reshape moves a move's time by about a third
      at most, and the constants already cross from `3+0.03` to the
      rated controls, a far longer step. E.17.3 gates the two fits
      together, and F.4's closing fit takes the whole table, the
      clock's constants with it.
    - **E.17.5 The clock's tune and its gate — `V`, DONE 2026-12-18.**
      *The gate, 2026-12-18* (RAR-R53, played by the agent on the
      maintainer's leave, on Colosseum CLI 0.6.0): theta against the
      seeds on the tune binary, **+10.6 ± 4.8 Elo** at `3+0.03` over
      6,000 games (nElo +19.3 ± 8.8), the interval above zero, so the
      gate passes, inside the frozen band [+2, +20]; at `10+0.1` over
      4,000 games +1.4 ± 5.6 Elo, **nElo +2.7 ± 10.8** against the harm
      line −9. No fault or time loss in either. Theta spends 1.15 times
      the seeds' time through move 20 at both controls and less after
      move 30. *The bake:* `7f8d772`, the 23 seeds set to theta (22
      values move), two tests reading the constants they had assumed
      first (`badb547`) and the clock's reference rows recomputed for
      the fitted constants by an independent replay; the clean PGO
      build reads `bench 13` 1,951,663 / EBF 2.216 and its clock probe
      is identical to the tune binary's under theta.
      One registered run
      by rule 7c, RAR-R51, the maintainer's, on their go: 23 coordinates
      at `3+0.03` on Colosseum CLI 0.6.0, perturbation two steps, `r_end`
      0.00155, checkpoints at 2,000 and every 1,000, ceiling 6,000; about
      11 hours to the first checkpoint and 33 to the ceiling.
      *Its start* (maintainer direction 2026-12-17: a tune starts from
      the best state known, since a coordinate moves a step or two in
      2,000 iterations): RAR-R52 first plays two candidate starts
      against the seeds on 0.6.0, 4,000 games each, about 90 minutes:
      RAR-R50's spending profile carried to 0.6.0, and RAR-R50's three
      numbers as they were, which there spend past that profile (158 ms
      a move in the first ten moves against 126 and the seeds' 114).
      The tune starts at the better one whose interval lies above zero,
      else at the seeds; theta is gated against the seeds whatever the
      start. One command plays the check and then the tune; it is in
      RAR-R51's amendment. *Played 2026-12-17* (RAR-R52): A +9.7 ± 5.9
      Elo over the seeds and eligible, B +2.8 ± 6.1 and not, no fault or
      time loss and both wires holding; the tune started from A the same
      evening. *Stopped quiet 2026-12-18* at its first checkpoint,
      2,000 iterations (no fault, time loss, rail or clamped arm; its
      own read of its gain +3.8 Elo); the audit found no full-step
      mover, rail or reversal and `TmTimeAdvantageMul` at 912; the gate
      and the `10+0.1` read are RAR-R53, the fixed 6,000 games by
      theta's whole distance, +13.5.
      *Then, in this order:* theta's audit, `TmTimeAdvantageMul` read
      against 1,000, above which the cut can pass the whole optimum; the
      gate, theta against the seeds on the tune binary by PROCESS's rule
      for a tune (*SPSA go/no-go procedure*, item 9), its registration
      written at the stop; 4,000 games at `10+0.1` with a harm line of
      −9 nElo; the bake, a clean PGO build whose `bench 13` is 1,951,663
      and whose clock probe equals the tune binary's under theta. No
      explosion read is owed: the clock moves no tree.
      *Frozen prediction* (RAR-R51): theta over the seeds +9 Elo at
      `3+0.03`, 80% band +2 to +20, the gate passing with 0.75; at
      `10+0.1` +4, band −6 to +14. *Stop rule:* the run stops by rule 7c;
      H0 at its gate, or the harm line crossed, leaves the seeds. Its
      bake is in the candidate E.17.3 gates.
- **E.18 Colosseum CLI 0.6.0: verified before its release, then adopted — `V` first, then `R2` card, `I1` and `V`, DONE 2026-12-16.**
  Added 2026-12-15 (maintainer decision): worked after E.17.2, whose tune
  (RAR-S149) and gate end on CLI 0.5.0, since 0.6.0 refuses to resume a
  0.5.0 run directory from the EPD book; and before the clock's fit
  (E.17.4, E.17.5) and E.17.3's gate, which play on the release
  (maintainer decision the same day). It changes no
  engine input. The CLI's next release overlaps SPSA iterations by default
  (about 1.24 times the games an hour at 30 games on 15 slots, by the
  CLI's own check) and brings moves-per-period clocks, `spsa read`, a
  match's paired score, node-budget compliance, `winc` and `binc` from
  each side's own control and an EPD opening's move counters, with the
  rest of its changelog. Its pre-release build `566cca9` was checked
  against Rarog on 2026-12-15 and each change checked worked as Rarog
  expects: `analysis/colosseum_cli_060_2026-12-15.md`, which names what
  was not checked, lists what adoption changes in Rarog and holds the
  prepared recovery tune. The order: E.18.1 on a candidate build; the Colosseum CLI project
  releases 0.6.0 (*Holds*); E.18.2 to E.18.4 adopt the release, never a
  pre-release build.
    - **E.18.1 The pre-release verification, for the Colosseum CLI project — `V`, DONE 2026-12-16.**
      *Done 2026-12-16 (RAR-M98):* every frozen line met on `566cca9`.
      The recovery tune at overlap 1 played 45,000 games with no fault
      and its journal rule clean, as the slot check's was; its gate
      accepted H1 at 289 pairs, +45.9 ± 18.8 Elo over the detuned
      start; slot fill 0.9998 (0.995 at 8 games an iteration) and 6,154
      games an hour, 1.25 times the synchronous run's. Reported to the
      CLI project as verified. Not shown: whether the whole loss came
      back (the read against the defaults was not played), and
      anything after `566cca9`. What follows is the step as it stood.
      Passed on `566cca9` (the record's table): 95 of 95 guard cases; a
      match, a fixed-node match, an SPRT, a gauntlet and an SPSA smoke
      played through the wrapper; the overlap's default, plan and journal
      rule; abandon, grace, a second interrupt and resume; `spsa read`
      equal to `tools/spsa_read.py`; `movestogo` on every move of a period
      clock. *Owed:* Colosseum's recovery tune at the default overlap, its
      Phase 10 qualification section 4 run again with nothing changed but
      the runner (overlap 1 at 30 games on 15 slots), gated by
      `sprt --apply` on the recorded design, after a 10-minute slot check
      at 8 games on 15 slots (overlap 4). It can show a gross failure of an
      overlapped tune, not rank two healthy ones. About 7.8 hours of the
      maintainer's host on their go, from the chain the record names; the
      read against the engine's defaults, 25 minutes, is optional.
      Registered as RAR-M98 on 2026-12-15, before its first game, with its prediction
      and the record's proposed lines frozen: the tune complete with no fault and its
      journal rule clean, the gate at H1 (the synchronous tune's accepted
      at 252 pairs, +57.7 ± 22.4 Elo), slot fill at least 0.95 and at
      least 1.15 times the synchronous run's 4,913 games an hour. If the
      CLI has moved past `566cca9`, the record's cheap checks run again on
      the candidate first, about half an hour, and the registration names
      its revision and SHA-256. On 2026-12-15 the CLI's `master` was
      still `566cca9`, so RAR-M98 runs the checked build and owes no
      check again; what `master` gains before the tag is checked on the
      release candidate (*Holds*). *It ends with a report to the Colosseum CLI
      project:* what was verified, how, and the figures. A failure goes to
      them with its evidence; by their own decision record a cost found
      there returns the default to no overlap.
    - **E.18.2 The adoption card — `R2`, DONE 2026-12-16.**
      *Done 2026-12-16:* `analysis/colosseum_cli_060_adoption_2026-12-16.md`.
      The release (`v0.6.0`, `3ae2fd2`) has the candidate `7b9d803`'s tree,
      and its executable differs from the candidate's only by the commit
      compiled into it, the link's timestamps and the debug GUID (107
      bytes, each accounted for). Admitted for E.18.3: `spsa_read.py`'s
      measuring half moved to `spsa read --json`, which repairs its clamp
      shares under overlap; the overlap pinned in the wrapper's policy and
      manifest, rule 7c's shape kept at 30 games on 15 slots at overlap 1;
      `loss_table.py`'s tag forms; `-CliPath` and `-PinPath` for
      `datagen.ps1` and the guards suite; the node-budget figures, the
      host load and the placement rule at more than one thread in the
      manifest; `nodes_per_move.py` and `nps_read.py --positions` retired.
      Settled without a change: the period-clock mode waits for G.10, a
      fixed-node read's line for the port is 1.01 times its budget,
      RAR-R49's and RAR-R50's clock figures are not compared across the
      re-pin, no null pair, a segment of 1,000 iterations about 4.9 hours.
      Held for the maintainer: the backup runners (fastchess and
      weather-factory), retired the same day by the maintainer's direction
      (E.18.3). What follows is the step as it stood.
      After the release (*Holds*),
      zero games. It checks the released binary against the verified build
      (its revision, or the changes since it named and checked) and settles
      each Rarog-side change the record lists, with its test:
      `spsa_read.py`'s clamp share on the centres the arms stood on; the
      overlap in the wrapper's manifest and policy, and rule 7c restated
      (its overlap stated, and whether 30 games on 15 slots stays now that
      no wave needs filling); a period-clock mode in the wrapper, if
      CCRL-shaped `40/x` reads are wanted on Colosseum; `loss_table.py`'s
      new tag forms; `-CliPath` and `-PinPath` for `datagen.ps1` and the
      guards suite; which clock reads are re-based, since the port's time
      manager reads the game ply and the book's move counters now reach it
      (a figure read on 0.5.0, RAR-R49, RAR-R50 and E.17.3's meter among
      them, is not comparable with one read on 0.6.0); RAR-O09's
      node-budget rule against Rarog's overshoot of up to 100 nodes; the
      tune hours re-priced (F.4's blocks); the request list's status. The
      release's own notes may add items.
    - **E.18.3 The adoption — `I1`, DONE 2026-12-16.**
      *Done 2026-12-16 (`d68dcd7`, tooling; the documents beside it):* the
      pin is `v0.6.0`; the card's changes are made, each with its test, and
      the maintainer widened them the same day to every tool 0.6.0 can
      replace (the card's addendum): fastchess and weather-factory with
      their scripts retired, `spsa_read.py`'s figures and the idle check's
      reading of the host taken from the runner, the game-position read
      moved to `colosseum-cli nps`. The new reader matched the retired one
      on eleven recorded tunes (verdict, max |z|, excess, gain, every z,
      theta, rails, floor and forecast; the null SDs are the runner's own
      draws). The run files' README, `tools/README.md`, PROCESS's
      *Harness* and the measurement rule restated. No engine input changed.
      What follows is the step as it stood.
      The changes the card admits, each
      with its test, in tooling and documentation commits; the pin moved
      to the released 0.6.0 (`tools/colosseum/colosseum.pin.json`, both
      digests through `setup_tools.ps1`); the run files' README and
      PROCESS's *Harness* restated. No engine input changes.
    - **E.18.4 The re-pin's qualification — `V`, DONE 2026-12-16.**
      *Done 2026-12-16 (`local/tools/results/e18-repin/`):* both digests
      through `setup_tools.ps1`; the guards suite 100/100, with the overlap
      and refused-directory cases; the wrapper's dry run of every mode
      resolving to policy (the production tune at overlap 1, four threads on
      one logical CPU a core); a real `3+0.03` match, a 20,000-node match
      (largest reports 1.0039 and 1.0054 times the budget, under the 1.01
      line), a capped SPRT (exit 4) and a gauntlet through the wrapper, each
      recount agreeing and no fault; a tune smoke at overlap 2 read at its
      checkpoint through the runner (STOP_QUIET, theta written); a 64-game
      `datagen.ps1` run. No null pair: the card argues none. The checkpoint
      names the new runner. What follows is the step as it stood.
      As every re-pin's:
      `setup_tools.ps1`'s two digests, the guards suite, the wrapper's dry
      runs of every mode, a real match, SPRT and tune smoke through it with
      their recounts, a `datagen.ps1` run. No null pair (maintainer
      decision 2026-10-22) unless the card argues one for the move
      counters. The checkpoint names the new runner.
- **E.6 The port's evaluation at the donor's cost: the node read against Stockfish 16's, then behaviour-neutral passes — `R2` card, then `I2`/`V`, DONE 2026-12-20.**
  *Done 2026-12-20* (RAR-P82, RAR-P83): the evaluation costs 3.9 ns a
  node more than Stockfish 16's, under the 10 ns line, and the neutral
  rewrites of it that read faster have landed. With what the same
  night found outside the evaluation the engine searches **5.01%**
  [+4.66, +5.36] more nodes a second, the tree unchanged: about 8 Elo at
  RAR-M92's prior of 1.67 a percent, inferred and not measured.
  Added 2026-12-04 (maintainer direction: speed is one of the phase's
  three programmes; `analysis/e_replan_2026-12-04.md`), on the number
  no step held. Rarog is the slowest engine of its field in games
  (1.49M nodes a second against Stockfish 16 HCE's 2.03M and
  Basilisk's 1.57M, RAR-M95, each engine's own count), and RAR-M92
  prices node rate against Stockfish 16 HCE at 1.67 Elo a 1%. This
  step takes the part of that cost that needs no game: the
  evaluation's own. The search side's part is E.7's, because it
  changes the tree. E.0's lever 2, a neutral pass on the search side,
  is not taken up: its one item, a prefetch of the quiet score's
  history loads, read −4.74% and was reverted (D.16.3, 2026-11-24).
  Nor is lever 9: no board function costs more than Stockfish's
  (D.16.3.1).
  *Why here:* a neutral pass changes no value, so it stacks with every
  other step and may land between any two runs, never during one; it
  rewrites code the tuner's trace (E.9.2) must then follow; and a
  cheaper evaluation raises the price at which E.7 reads each
  mechanism's time.
  Band: E.0's lever 5, 0 to +8 Elo, frozen 2026-11-23; the agent
  expects about +3.
  *Re-based 2026-12-12* (the rebuild, E.15): the node rates and shares
  here and in E.6.1 were the compact kernel's node, and RAR-M92's price
  was read with it; both are read again on the port at E.16.7. The search
  side's part, E.7's above, is E.15.7's and E.16.7's, and E.0's lever 2 is
  open again on the port's node; the price at which E.7 was to read
  mechanisms has no object (E.7 closed). The evaluation's own cost a call
  carries over.
    - **E.6.1 The read and the card — `R2`, DONE 2026-12-20.**
      *The card, 2026-12-20* (RAR-P82, the fitted engine): the node
      347.8 ns against Stockfish 16 HCE's 309.4, the evaluation 22.74% of
      it and **+3.9 ns** over Stockfish 16's, so under the line. Three
      items of it are bounded at 1% of the samples, and each was tried as
      a throwaway prototype: the pieces' pass compiled once a kind
      **+2.34%** nodes a second, the score in one word +0.52%, a second
      king-shelter slot −0.65%. The stop rule's second half is not met,
      and E.6.2 opened with the first two. The count of evaluations in
      Stockfish 16 and E.17.3's price match were owed only over the line
      and were not run. Begun 2026-12-04 with
      RAR-P77, registered before its charge and before any timed pass.
      *Read 1, done 2026-12-04* (RAR-P75's 43,786 samples of the port
      charged by D.16.3.1's rule): the search side 46.89% of the
      port's node, the evaluation 23.85%, the table 7.26%, the board
      21.04%. Inside the evaluation its entry, attack-map set-up,
      combination and scale (D.16.3.1's item E1) are **8.18%**, where
      Stockfish 16 spends 4.05% of its node, and its terms cost what
      Stockfish 16's cost at the predicted ratio of the two nodes
      (20.1% of Stockfish's node against 20.2%, inferred until read
      2). E.4.4.3's repair has since taken the piece-square sum
      (1.60%) out of E1.
      *Read 2, run twice 2026-12-04:* the rates of the port, 2.8.0,
      Stockfish 16 HCE and Stockfish 11 on D.16.3.1's 281 positions.
      Both runs tripped the read's stop rule, so the figures are
      ranges over four readings of the eight passes: the port's node
      402 to 406 ns against Stockfish 16's 319 to 325, 1.25 to 1.27
      times; the evaluation 97.5 to 98.8 ns, **+19 to +21** over
      Stockfish 16's; E1 +20.5 to +21.0 and the terms −1.4 to +0.3,
      so the excess is E1 and no term. After E.4.4.3's repair about
      14 ns of it is left on the rated port, 3.5% of its node,
      inferred. The card reads the gated head afresh, with more
      passes and the pooled read.
      *Then, after E.17.3, the card:* a fresh profile of the gated
      head; the count of evaluations a node in Stockfish 16 (a
      counting build of `sf_16`, outside the tree), which says
      whether the excess is a cost a call or a count of calls; and
      the candidates, each a function with its share, its rewrite and
      what proves the rewrite neutral. Named by read 1: the attack
      maps' set-up (`Maps::new`, 1.64%), the entry's own body
      (1.04%), the combination (`initiative` and `scale_factor`,
      0.82%), the counting helpers (0.68%) and the score arithmetic
      the terms carry (2.5% of samples by innermost frame, RAR-P75).
      *Rejected at the re-plan:* Stockfish 16's second lazy stage as
      a speed item. Threats and space are 2.27% of the node, and a
      stage that fired on a fifth of calls saves under half a
      percent.
      *Stop rule (RAR-P77's use 1):* an excess under 10 ns a node,
      with no function of the port at 1% of the samples or more that
      a neutral rewrite removes, closes E.6 `NO_CHANGE` at the card.
      *Re-based 2026-12-12:* read 1's shares, read 2's per-node figures,
      the 0.489 evaluations a node (RAR-P75) and the 10 ns line were the
      compact kernel's node; the evaluation's nanoseconds a call carry
      over. The card reads the port's node after E.17.3, with the count
      of evaluations a node taken on the port as well as in `sf_16`, at
      the price of E.17.3's meter, item 4.
    - **E.6.2 The passes — `I2`, then `V`, DONE 2026-12-20.**
      *Landed 2026-12-20* (RAR-P83), each with `bench 13` 1,951,663, the
      parity fixture, the tests and the lints: the pass a kind and the
      score in one word (`6d8eddd`); both kings' blockers asked at once,
      the material entry read in place and the picker's lists filled out
      of line (`2b2ce52`); the king's shelter without branches and the
      picker's hand-out inlined (`3bd339c`). The maintainer widened the
      step that night to neutral speed anywhere in the engine: 61
      candidates, three kept. *The closing read* against the head it
      started from: **+5.01%** [+4.66, +5.36] on `pext`, +5.11% on
      `avx2`, +4.15% [+1.91, +6.40] on game positions. Incremental
      attack tables, below, were not needed and not tried.
      Opened on E.6.1's card.
      Each item is behaviour-neutral by proof, not by claim
      (`docs/rules/engine.md`): `bench 13` exact, the parity fixture
      exact on every position, the tests and the lints at zero. Each
      is kept by PROCESS's no-regression check on the pooled read, as
      E.4.4.3's repair was (RAR-P76), with no game, and an item that
      reads under its registered floor is reverted. The step closes
      with one pooled read of the whole against the head it started
      from, the figure the phase's speed line carries.
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F6):
      incremental attack tables kept with vector instructions are
      an idea for the evaluation's entry cost, should a pass be
      needed past E.6.1's 10 ns rule. Ideas only (AGPL).
      *Basilisk's kill read for it* (relayed 2026-12-16): one
      profile's share of node time spent building the attack maps;
      the ceiling is that share at RAR-M92's price, less what keeping
      the tables through make and unmake costs.
      *Re-based 2026-12-12:* `bench 13` exact means the port's fingerprint
      (E.15.4), the pool is the port's, and `port-check` runs the bridge's
      `bench 13` through the port's search once E.15.4 re-points it.
- **E.7 The kernel's own mechanisms priced on the clock, under the rebuilt evaluation — `R3` card, then `I2`/`V`, CLOSED 2026-12-12.**
  *Closed 2026-12-12 by the rebuild* (E.15): its object, the compact
  kernel's own mechanisms, left with the kernel; its surviving question,
  what the search side of the node costs beside Stockfish 16's, is
  E.16.7's.
  E.5 until 2026-12-03. Added 2026-11-30 (maintainer decision, after
  D.12.0); after E.4.4's gate and, since 2026-12-04, after E.6, its
  band the widest of what follows the rebuild.
  *Since 2026-12-04 it runs no tune of its own* (until then its refit
  was its own run): a removed mechanism is a categorical switch, which
  PROCESS gates by itself and freezes in both arms of a later tune
  (*SPSA go/no-go procedure*, item 3). The cluster is gated unfitted
  with a removal's bracket, and F.4 refits the coordinates it fed
  with the rest of the kernel. A fit before that gate stays available
  by rule 7b, on its argument: the unfitted read short of its bracket
  with the fed coordinates' sweep live.
  *On the port's node (RAR-P77's read 1, 2026-12-04):* quiet scoring
  12.52% of the samples, the node's largest item (`compact_quiet_score`
  9.92%), the correction tables 3.99%, the threat maps 2.25%. The
  search side costs 191.8 to 194.3 ns a node, **+78 to +81** over
  Stockfish 16's (RAR-P77's read 2, two disturbed runs as ranges),
  which replaces the +76.7 below; at the profiled port's rate quiet
  scoring is about 51 ns a node, the correction tables 16 and the
  threat maps 9.
  D.16.3.1 put 54 ns of the
  76.7 ns a node the search side costs
  over Stockfish 16's in mechanisms Stockfish 16 lacks: a quiet scored
  from six tables and five context terms (9.73 ns against 3.31, 32.1 ns
  a node), the correction tables (14.3) and the threat maps built at
  every node (7.7). It called them the search Rarog chose and fitted,
  and stopped there: no step asks whether each earns more than its time
  costs. D.21 takes the work nothing reads; this step takes the work
  that is read, at a price.
  *Why after the rebuild* (the maintainer's question, 2026-11-30): the
  price of a mechanism's time is set by the node it sits in, and E.4.4
  changes the evaluation's share of that node; the mechanisms' weights
  and the pruning rules that read the histories were fitted on today's
  evaluation (D.7.11), and E.4.4.4 refits the coupled coordinates; and
  a search fitted round its own contracts starts any contract change at
  a disadvantage (the ledger's repeated lesson), so the cluster is
  fitted once, on the evaluation it will play with. Its verdicts are
  the classical line's for the same reason: under Phase G's network the
  node is dearer and the same bookkeeping smaller beside it (about 147
  ns a node here, and about as much in an engine whose network is half
  its node, E.0), so Phase G prices the mechanisms again.
  *Card, zero games first:* D.21's count again on the head of the day; a fresh
  profile beside Stockfish 16's (D.16.3.1's instrument); for each
  mechanism a switch that removes it alone with its consumers left
  consistent: each table of the quiet score, each context term, each
  correction slot, the threat index of the histories.
  *Price, registered before any game:* each mechanism's tree value at
  equal nodes, Rarog against Rarog on one driver, and its cost in node
  rate by the pooled read, set side by side at the price of node rate
  read on that head (RAR-M92's 1.67 Elo a percent was read on today's).
  *Then one cluster:* the mechanisms whose cost exceeds their value
  removed together and gated unfitted, one gate with a removal's
  bracket; the coordinates they fed are refitted in F.4.
  *Prior, frozen only at its registration:* 0 to +25 Elo, wide;
  Trinity records one candidate in four passing.
  *Stop rule:* with no mechanism whose cost exceeds its value by 2 Elo
  or more at that price, `NO_CHANGE`.
  *The arithmetic it rests on, inferred:* against Stockfish 16 HCE the
  head is −101; E.4.4's prior is +55 [+30, +80]; what is left is then
  almost all search-side cost, a node about 1.22 times Stockfish's if
  the port costs what the donor's evaluation does, near 40 Elo at
  RAR-M92's price.
  *Re-based 2026-12-04:* the unfitted port read +79.4 ± 10.3
  (RAR-E77), so about 24 is left, and its node reads 1.25 to 1.27
  times Stockfish 16's (RAR-P77), 41 to 45 Elo at that price. At an
  equal node rate the port would lead, inferred; Basilisk reads the
  same on its own rebuilt engine (+33.2 at equal nodes against −12.9
  on the clock), a prior.
  *From D.21's review (2026-12-01,* `analysis/d21_review_2026-12-01.md`*),
  for the card:* (1) the number of quiets scored a node, which no
  switch here prices (5.00 against Stockfish 16's 3.27, 5.8 ns of
  D.16.3.1's +37.9): 24.5% of quiet stages end in a cutoff at the first
  quiet handed over (RAR-P69), and Stockfish 16 tries two killers and a
  countermove before it generates quiets (`sf_16`, `68e1e9b`); a
  refutation move before generation is a candidate that adds a stage,
  counted at zero games first (the share of first-quiet cutoffs a slot
  would have named), then priced like the switches; (2) the quiet
  stage's selection, 2.02% of the samples, in or out, with its
  tie-order contract; (3) the profile cannot rank the tables of the
  quiet score by cost: the four continuation loads are issued together
  and the first to retire is charged for whichever is late (1,057
  samples on the first against 270, 101 and 117), so each cost comes
  from its switch's read; (4) the count taken again includes RAR-P70's
  exits unless D.21.1 has landed.
- **E.8 The evaluation's structure beside the port's: endgame knowledge where the port loses, and the donor's later terms — `R2`, then `I2`/`V`, DONE 2026-12-20.**
  *Done 2026-12-20:* the port's structure stands, and E.9 fits it as it
  is. Neither endgame knowledge (RAR-E80), the donor's later terms
  (RAR-O16) nor a bounded king-safety curve (RAR-E81) reached its line;
  one family of linear king terms goes to E.9.4.1. One correctness repair
  landed, the bishop-and-knight mate valued below every richer win
  (RAR-E82), for which no strength is claimed.
  *Re-planned 2026-12-04* (`analysis/e_replan_2026-12-04.md`; until
  then titled for endgame knowledge alone). The step settles the
  evaluation's structure before any weight is fitted (E.9), and it
  opens with three reads, each of which can end its part:
  - *The bound, zero games.* On the port's own games (RAR-E77's, then
    E.17.3's gate and meter): the half points given up after the
    first position a tablebase scores, against perfect play from it,
    in Elo of the match; and the net of decided games under 10 pawns
    of non-pawn material (item 1). Basilisk read the first at 4.6 Elo
    at `3+0.03` and 1.5 at `10+0.1` on its rebuilt evaluation and
    closed its endgame step with no change, a prior. A bound under +3
    leaves the repairs of items 4 and 5 and closes the rest.
  - *The decided-ending tail's cost, zero games, on the same games.*
    The port's trees in decided endings are up to 26 times the old
    head's at depth 14 (RAR-P75, carried to G.6). Read: the port's
    time and depth in those positions beside its results there. A
    cost in results brings the tail's repair into this step on a
    card of its own; none leaves it at G.6.
  - *The donor's later terms, one match.* `9587eeeb` is the last
    master before the network was merged (2020-07-30, the
    `SF_classical` tag), and the strongest hand-crafted engine CCRL
    lists is a Stockfish build of that month, 45 above Stockfish 11.
    Its evaluation holds 24 changes that passed Stockfish's own gain
    tests after `sf_11`; `sf_16` holds 13 more, each tested with the
    network off. At halfmove clock 0 it is a function of the position
    alone, as the port is. Read, registered before any game:
    `9587eeeb`'s evaluation at clock 0 through the bridge (a new arm
    of it, tooling under `local/tools/donor-eval/`) against the port
    at equal nodes, 2,000 games. Under +10 the later terms are not
    ported: `sf_16`'s whole evaluation read +5.9 over `sf_11`'s with
    an interval of about ±15.1 in the kernel (RAR-O13) and costs
    about 4% more of a node, some 7 Elo at RAR-M92's price. At or
    above +10 a card selects terms by their static signal on the
    port's dump and ports them as one cluster, gated as an evaluation
    change. Planning prior for the cluster, frozen at its
    registration: 0 to +12 Elo.
  *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F3): a
  structure beside the donor's for king safety, its linear inputs
  (the king's two rings attacked by attacker type, the flank's
  squares attacked and defended once and twice, shelter and storm)
  summed and passed through a bounded S-curve fitted per phase in
  place of Stockfish's unbounded square with fixed weights. A prior
  only: +9.6 ± 4.5 at 8+0.08 and +9.8 ± 4.4 at 40+0.4 in its source
  engine, over a weaker form than the port's. Read first as a static
  signal on the port's corpus, before any code; it is fitted only by
  a joint fit (E.9.1, F1). Ideas only.

  E.4.2 until 2026-12-03. Consolidated 2026-11-22 (maintainer decision)
  from D.6's review on the compact kernel: D.6.9 (the endgame scale's
  target), D.6.10 (the pawnless default factor), D.6.21 (won KPK
  positions at or below 0), D.6.22 (`krpkr_scale`'s hard zeros), D.6.23
  (wrong-bishop draws through uncovered leaves), D.6.24 (the KQKP
  fortress's hard zeros), D.6.25 (two same-coloured bishops above a
  queen) and D.6.26 (pawnless endings a minor ahead read as wins). Each
  keeps its card and screens in D.6
  (`local/docs/archive/PLAN-phase-D-2026-12-03.md`).
  *Found at the switch* (E.4.4.2, 2026-12-04, three tests ignored with
  the finding): Stockfish 11 gives no exact 0 where its material table
  scales a dead draw to nothing, so KK, KNK, KBK, KBKB and the
  wrong-bishop KBP read the tempo, 18, and the two KQKP fortresses 26
  (`tests/endgames.rs`); and its KBN-K corner table outscores its
  bare-king rule, KBN 9725 against KBNP 7968, and 9725 after a knight
  promotion from KBP-K against 8999 after a queen one, so searches at
  depths 1 to 3 promote to a knight (`tests/behaviour_anchors.rs`).
  *What the rebuild takes* (E.4.0's decision, 2026-11-24): most of the
  items are Rarog's departures from `sf_11`'s endgame code, which
  E.4.4.1 ports and E.4.4.2 puts in their place. 15% of the kernel's
  games reach a pawnless family Stockfish 11 scales and Rarog does not
  (`local/analysis/artifacts/d610-review-2026-11-22/`). Their Syzygy
  screen runs on the port in E.4.4.4. Since 2026-12-04 D.6.9's form,
  the endgame half's scale, is E.9.5's, and RAR-E75's scale candidates
  are item 3's. This step opens after E.6 (E.7 closed 2026-12-12) with what is left:
  1. *The band the donor loses.* In RAR-O13's games the donor arm lost
     more decided games than it won under 10 pawns of non-pawn material
     (−55, −43 and −50 in the three matches, against +294 to +357 at 45
     or more; RAR-E74), where its trees grow most and where Rarog's own
     endgame terms sit. Whether Rarog's verdicts, KPK and mop-up beat
     the donor's there, or the losses were the tree tail, is E.4.0's
     open unknown. *Since 2026-12-04:* the larger part of the tail was
     the donor's clock read (RAR-E76), which the port does not have,
     and a smaller part stays in decided endings at clock 0. The
     bound above reads this band again on RAR-E77's games, at zero
     games, before anything is built here. Then, only if the bound
     leaves the item open, the read registered before any game: the
     port against the port with Rarog's endgame layer in the donor's
     place, on the endgame cohort and in play. Basilisk's rebuild kept
     its own endgame layer and rule-50 curve beside the same form
     (`41d952f`), a prior and no more.
  2. *Conversion.* From a persistent piece up the kernel drew 20.6 and
     lost 2.8 games in 1,000 (RAR-M90), most of the rise over 2.7.0 in
     the ending, unresolved; E.0 put the ceiling near +10 Elo, inferred.
     Read again on the port, in E.17.3's games.
  3. *What E.4.4.4 leaves open:* a family the port still overclaims by
     its Syzygy screen. *Moved here from E.4.4.4's sweep, 2026-12-04:*
     RAR-E75's multiplier by ending type (beside a slope by phase,
     1.19 for pawn endings and 1.33 for pure opposite bishops on
     `sf_11`'s base, 1 for rook endings) and its pawn race, each
     reread on the port's own dump at zero games and built only where
     it resolves from a null. Basilisk screened both on its rebuilt
     evaluation and dropped them, a prior. *Moved to I.1's list,
     2026-12-04:* RAR-E75's two other families, a rook on the seventh
     in the endgame (not resolved beside a plain rook on the seventh)
     and several pieces attacked at once (not resolved from zero),
     which screened at 0.015% of held-out loss at most.
     *The screen, read 2026-12-04 (RAR-E78):* no family handed here.
     KBP-K's wrong-bishop draws read up to over a thousand on the port
     (two of RAR-E77's games reach them) and KNN-KP's draws 72% above
     +100 on generated positions; both are item 4's class and open
     here only if the port's games show them costing results.
  4. *Dead draws off zero (entered 2026-12-04, E.4.4.0).* The donor
     returns an exact 0 only from a specialised value function: a
     drawn KPK, KNNK, the stalemate in KXK. A draw its material table
     scales to nothing, a bishop or a knight alone, evaluates to the
     tempo, 18 in search units, and the kernel's draw verdict does
     not fire there. RAR-O13's arms played that way and the port
     keeps it. Whether exact zeros there are worth a change is read
     here, on the port's own games. *Since 2026-12-12* the search scores
     a lone minor, and a minor each outside the corners, as a draw itself
     (RAR-R44), so this item is left with the draws that keep pawns or
     more men.
  5. *The corner table above the bare-king rule (entered 2026-12-04
     from the switch's finding above).* The donor's KBN-K table
     outscores its bare-king rule, so searches at depths 1 to 3
     promote to a knight from KBP-K. A repair with a test
     (`tests/behaviour_anchors.rs`, ignored since the switch), gated
     as its case.
     *Repaired 2026-12-20* (RAR-E82, `74cd347`): the table stands 4,800
     lower on every square. On today's search the fault reached depth 12,
     not 3: 185 of 200 won KBP-K positions and 172 of 200 KNP-K ones
     promoted to a minor at some depth, now none. Only this ending's
     values move, so it is case 1 and took no gate. A later fit keeps
     the order, held by `bishop_and_knight_rank_below_every_richer_win`.

  *Re-based 2026-12-12* (the rebuild, E.15): RAR-E77's games, the
  decided-ending tail (RAR-P75) and item 2's conversion rates were the
  compact kernel's. The bound and the tail are read on E.17.3's games of
  the rebuilt engine (the tail first at E.16.6); the bridge read needed the
  `foreign-eval` hook, which the port's evaluator carries (checked
  2026-12-20: the `sf_11` bridge gives the engine's own `bench 13`, its
  931,409 evaluations equal); item 4 starts from E.16.1's decision that a
  draw verdict keeps its correction (RAR-R44), whose retry trigger is a
  later evaluation with more exact verdicts;
  and its changes run PROCESS's procedure as E.17.1 restates it.
  *Read 2026-12-20* (RAR-E80, RAR-M99's 7,000 games, zero games): **items
  1 to 4 are closed and the tail stays at G.6,** by rules frozen before
  the read. Perfect play from the first tablebase position would be worth
  at most +4.4 Elo at `3+0.03` and +4.2 at `10+0.1`. That is over the +3
  line, but no family holds +1.5 with Rarog behind in it, and the
  opponents give up as much. The band item 1 rests on reads −9 games [−45,
  +29] from both sides' scores; RAR-E74's −55, −43 and −50 were one
  side's, which is biased. The tail cost at most +0.93 Elo, close under
  its line of +1. Rarog fails 6.0% of its chances a piece up in an ending
  and its opponents 9.2%.
  **The donor's later terms are not ported** (RAR-O16, played the same day): `9587eeeb`'s evaluation read
  +6.3 ± 9.5 Elo over the port at equal nodes, under the +10 line. Neither
  zero nor +10 is excluded; at its node's price the estimate leaves
  nothing over.
  **The survey's king-safety curve is not taken** (RAR-E81, read the same
  day, zero games): on the port's inputs it adds +0.015% ± 0.005 of
  held-out loss over the port's danger refitted, against a line of +0.10%.
  The survey's inputs reach the line only as plain linear terms, +0.140% ±
  0.012, and go to E.9.4.1.
  Each change is gated as its case in `docs/rules/gating.md` and runs
  PROCESS's *Evaluation change under a fitted search*. Band: E.0's
  lever 3, +3 to +10, frozen 2026-11-23; the agent expects it at or
  under its lower end, on Basilisk's bound. The later terms carry
  their own prior. Stop rule: a family
  overclaimed in under 0.5% of positions is dropped (E.0's kill test),
  and with no read at its line the step closes `NO_CHANGE`.
- **E.9 The evaluation fitted: static cycles on the port's own games, relational forms, then its constants and family scales by games — `R3` research, then `I1`, `I2` and `V`, NO_CHANGE 2026-12-23.**
  *Closed `NO_CHANGE` 2026-12-23:* none of its three ways moved the
  engine. The static cycle's arms read below the seeds or level
  (RAR-E84), the relational forms cost more time than their line
  allows and the two played read below zero (RAR-E86, RAR-E88), and
  the tune by games ended with its gate undecided at −0.9 ± 4.6 Elo
  (RAR-E90). What it leaves is the tuner, the corpus and the 46 `Ev`
  options of the tune build, for Phase F.
  The fitting method (E.4.5 until 2026-12-03) with the tuner's checks
  that bind its first static fit (E.4.1), and, added 2026-12-03, one
  tune by games of the constants no static fit reaches (E.9.5). It
  follows E.8 so that the evaluation's structure is settled before its
  weights are fitted, and it never blocked E.4.4, which fits by games.
  Band: E.0's lever 4, 0 to +12, frozen 2026-11-23, for the static
  fit; E.9.5 carries its own. G.4.1 asks the static question later on
  G.4's data and starts from what this step finds.
  *Since 2026-12-04 (maintainer direction):* at least one static cycle
  runs on newly generated games of the rebuilt engine, whatever E.9.1's
  test finds. E.9.1 chooses the objective among candidates and no
  longer decides whether a cycle runs; each cycle's weights land only
  by their gates; more cycles follow while they pay. Every static
  cycle precedes E.9.5, whose family scales a later static fit would
  overwrite.
  *The agent's reading, recorded with the direction*
  (`analysis/e_replan_2026-12-04.md`): the direction binds, and a
  cycle costs a night and a gate, but the sum of the phase does not
  count on it. Rarog's own cycles gained +11.0 ± 4.9 and +6.7 ± 3.7 on
  weights fitted the same way (RAR-E60, RAR-E61). The port's weights
  are Stockfish's, tuned by games, and the one engine that has fitted
  such a port statically, Basilisk, lost 25.8 and 9.6 with its first
  two fits and gained +14.3 over the second with a cycle on the
  rebuilt engine's games: about +5 over the donor's weights, a prior.
  The agent expects about +3 inside the band. What protects the cycle
  is below: the port's own games, K by phase, the non-linear
  coordinates frozen, the gate against the seeds, and a stop at the
  first cycle that does not land.
  *Added 2026-12-06 (maintainer decision):* E.9.4, relational forms,
  after the first static cycle and before the tune by games, which
  was E.9.4 until then (the number map).
  *Re-based 2026-12-12* (the rebuild, E.15): its corpus is games of the
  head E.17.3 gates, the port; its gates run PROCESS's procedure as
  E.17.1 restates it; RAR-M91's and RAR-M95's games, played by the compact
  kernel, stay inputs of E.9.1's test, which reads results against static
  weights.
    - **E.9.1 The fitting method: an admissible objective — `R3`, DONE 2026-12-20.** E.4.5
      until 2026-12-03. Moved
      out of E.4.0 2026-11-24, with E.4.0's method question (labels,
      corpus, optimiser, K by phase, fitting with the margins). RAR-E74
      showed results on Rarog's own games favour the evaluation that
      played them by more than the donor's +75: on `hce-v4-tb` they rank
      Rarog's evaluation above `sf_11`'s with heavy material. The first
      question is an admissibility test: an objective may fit only if it
      orders known evaluations as play does (`sf_11` above Rarog's head,
      the head above Phase C's start). Candidates: a corpus of games
      between different engines; labels no engine in the comparison
      produced. RAR-E03 is the prior against distillation alone. It does
      not block E.4.4, which fits by games.
      *Priors added 2026-12-03.* A third corpus candidate is games the
      rebuilt evaluation played: E.17.3's gate against the old
      evaluation and its meter read against Stockfish 16 are on disk
      by then, and self-play beyond them is datagen, the maintainer's.
      Basilisk fitted its rebuilt evaluation's linear weights on its
      own games with K linear in the phase, then refitted them on
      games the rebuilt evaluation played against itself and read
      +14.3 ± 5.5 Elo at `3+0.03` by its own gate (2026-11-27). That
      is a prior and no more: Rarog's port starts from Stockfish's
      game-tuned weights, which a static fit may erode (RAR-E74). The
      donors' slope differs by phase, 1.3 to 1.4 times their overall K
      in light-material classes and 0.6 to 0.9 with heavy material
      (RAR-E75), so K by phase is part of the objective. The
      admissibility test stands first for every candidate, and
      held-out loss chooses candidates and accepts none: the gate
      does.
      *Re-planned 2026-12-04:* the question is which objective the
      first cycle uses, no longer whether one runs. Candidates: one
      K; K linear in the phase (on Basilisk's port one K lost 25.8
      [−35.7, −15.9] to the donor's weights and K by phase 9.6
      [−19.6, +0.4], a prior); K by material class (RAR-E75). The
      test, which can fail, on games no single evaluation shaped (the
      fields' games on disk, RAR-M91's 52,800 and RAR-M95's 12,000,
      and E.17.3's gate and meter games): a candidate must order
      known evaluations as play does, and weights it fits on the
      cycle's corpus must not predict those games worse than the
      seeds. With no candidate passing, cycle 1 still runs, on the
      candidate that fails least, and its record says the direction
      ran it and not the test; its gate decides either way. Labels
      are game results. No search score enters the target (RAR-E67
      lost 13.0 ± 5.7) and nothing is distilled (RAR-E03 lost 17.1).
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F1 and
      F2): a candidate beside the objective, the joint fit. Two of
      the surveyed engines write the evaluation once and
      differentiate through all of it, so king danger's inputs and its
      curve, the imbalance, the winnable term and the scale factors
      are fitted in one pass with the linear surface; one other fits
      king safety's weights inside its square with the exact
      derivative. Rarog's handbook alternates a king-safety pass with
      the linear pass, and E.4.4's table (`analysis/e_replan_2026-12-04.md`)
      leaves king danger's inputs and threshold to games (E.9.5). Stockfish's classical constants
      came from hand tuning and game tests, never from a static fit
      over positions, which is the opening this step can use. The same test reads it: the joint fit is admitted
      only if it orders known evaluations as play does. The recipe's
      other parts are candidates too: labels by result alone and quiet
      positions only (as here), resampling to a set spread of game
      phases (E.9.3), a start from the seeds rather than from zero,
      Adam with a decaying rate. Their Elo is other engines' and
      orders nothing here.
      *Basilisk's evidence* (relayed 2026-12-16): its king-danger
      knobs, like E.4.4's table's, came from a game tune, and a static
      joint fit can move them from what games chose; its plan makes
      freezing or freeing them a categorical switch settled by a
      paired run, never an SPSA coordinate. Its kill read for the
      joint fit as a method: joint against the alternating stages,
      from one start over one free set, the validation gain with a
      bootstrap over games. Against easy static gains: a second refit
      cycle on unchanged forms lowered validation loss by 0.057%
      (BAS-O24) and read −0.5 ± 1.9 Elo over 40,000 games (BAS-E71).
      *What king danger holds for a joint fit* (RAR-E81, 2026-12-20): its
      18 weights, constant and endgame slope refitted alone on RAR-S149's
      games cut the held-out loss by 0.380%, and moved far (the constant
      37 to 563, the knight defender −100 to −4, the blockers +98 to
      −39). RAR-E73's refit of the old index gained on its corpus too and
      moved away from the donor's signal, so the number says there is
      something to fit and not that the fit plays better.
      *Done 2026-12-20 (RAR-E83, zero games, no engine change).* The
      test failed for every link, and the direction runs the cycle. On
      85,156 field games each of one K, K linear in the phase and K by
      material class orders the port over 2.8.0's evaluation (+1.2% to
      +1.5% of held-out loss) and 2.8.0's over 2.5.0's (+1.7% to
      +1.9%), and each fails the same band: under 10 pawns of piece
      material 2.8.0's leads by 2.6 to 3.0 standard errors. By the
      frozen tie rule **cycle 1 fits under K linear in the phase**; the
      rule for admissible links names it too, since it lowers the
      seeds' loss on the port's games by 0.583% ± 0.032 over one K and
      K by material class adds 0.016%. Under one K a fit moves the two
      halves to ×0.64 and ×1.16, under K linear to ×0.88 and ×1.03.
      **King danger joins cycle 1 as a candidate arm:** RAR-E81's refit
      gains +0.404% ± 0.038 on the field, as on its own corpus. *Read
      after the fact, untested:* the failed band sits in the port's
      specialised-ending rows, which no fit moves; without them the
      port leads in every band but 25 to 44 pawns, which is level.
      *Untested for play:* 26 family scales fitted on the port's games
      end far from the seeds (the king term and threats near 0.7 in the
      middlegame, pawns 1.8, space 2.2) and predict the field better by
      0.384% ± 0.037. Only the gate prices that distance.
    - **E.9.2 The tuner before any fit — `I1`, DONE 2026-12-21.** E.4.1 until 2026-12-03.
      Since E.4.0's decision (2026-11-24) the rebuild fits by games, so
      these checks bind the first static fit, E.9.3's, not E.4.4. The
      five checks below, added 2026-11-22 to the refit, land before
      that fit and are read again on the port's surface, which they
      were written before. With them the port's own trace: every
      fitted coordinate named in it and reconstructing the played
      score (`--verify`), the maturity check the old checkpoint (E.1)
      asked of every representation.
      *From E.4.4.0 (2026-12-04):* the old evaluation's linear trace
      and the tuner commands that read it leave at the switch
      (E.4.4.2), which keeps `--dump-scores`; this step builds the
      port's trace and brings back what the fit needs, from the tree
      before the switch.
      *Re-planned 2026-12-04:* it follows E.6 and E.8, so that the
      trace is written once, on code that holds still. Added to its
      work: the objective E.9.1 chooses (K by phase or by class, if
      chosen), and a sixth check, the null-refit walk: a refit on a
      corpus the seeds already fit, which names every coordinate that
      moves for no loss. Those are frozen in the linear fit and go to
      E.9.5, as Basilisk froze 59 (22 of king danger, 36 of the
      imbalance, the space weight), a prior for which they are.
      *The conversion kept (maintainer decision 2026-12-04, as
      Basilisk settled it, replacing the same day's direction that
      put a recalculation first in this step):* the evaluation
      computes in evaluation units (a pawn is 128 and 213) and
      converts once, times 684/1024, into search units
      (`to_search_units`; named so by `2a4d71d`). The constants
      become Rarog's own by the fits, which run with the conversion
      fixed and so absorb it; folding it into the values would round
      each onto a grid half again as wide (an endgame pawn 142
      against 213) and gains nothing a network would not need back.
      Until a fit lands the values are the donor's. The
      recalculation, its parity vector and its differential are
      dropped; nothing in the engine was built for them. The
      conversion is never tuned beside what it scales: the margin
      block holds it fixed as its gauge, and in the static fit it
      and the fit's logistic scale are one degree of freedom, one of
      them fixed.
      **The tuner before the refit (added 2026-11-22, from Basilisk's C.2.1.2,
      read on Rarog's tuner the same day).** Rarog's tuner already fits the
      played score: the lazy gate applies under `texel`, the base score is
      `evaluate()`'s own, `linear_delta_scale` calls the evaluator's scale
      rules in its order, and `--verify` compares against the evaluator's own
      sum, so Basilisk's defect is not here. Five gaps remain, each closed by
      a check that can fail:
      1. `fit_k` searches [0.5, 2.5] and says nothing at a bound: K at a bound
         fails the run.
      2. `clamp_weights` applies sign priors, passer ranks 0 and 7 at zero
         and a running maximum on the passer ranks to every coordinate after
         each step, and no manifest lists them: the run asserts that the
         clamps leave the seed unchanged, and the fitting manifest lists them.
      3. Rows the evaluator does not score linearly. A draw verdict scores 0
         with every coefficient 0, so it moves neither K nor a gradient and
         only adds a constant to the reported loss. The mop-up's rows (KBNK,
         KXK) carry large frozen terms and may move K, as Basilisk's override
         rows moved its K from 0.00606 to 0.00428: read K and the held-out
         loss with and without them on `hce-v4-tb`, and report the loss over
         the rows the fit can move.
      4. Adam moves a one-signed coordinate about `lr` an epoch, so 200 epochs
         at 0.3 bound its travel near 60 cp whatever the data say, and the
         tuner prints its best epoch but accepts a run whose best epoch is its
         last (Basilisk's T1): fail such a run, or one whose travel reaches 0.9
         of the bound.
      5. `extract.py` labels a game however it ended: reject by termination,
         as Basilisk's row contract does. No row of `hce-v4` changes (612,745
         normal endings, 2 adjudicated draws, no forfeit), so this binds only
         a new corpus.
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F1): the
      port's trace carries the derivative through king danger, the
      winnable term and the scale factors, or this step records why
      a term stays out of the fit and which step fits it instead.
      *From E.9.1 (RAR-E83, 2026-12-20).* The link is K linear in the
      phase, `k0 + k1 × (1 − phase / 128)` on the evaluation's value:
      its two numbers are fitted on the cycle's corpus with the seeds
      and then held, and check 1 reads both ends of the line against
      the bounds: on RAR-S149's games it runs from 1.27 at the
      middlegame end to 2.50 at the endgame end, where the old upper
      bound of 2.5 stands. The trace carries the derivative through king
      danger, whose refit held on the field; the imbalance, the
      initiative and the scale factors were not read, stay out of
      cycle 1's fit and are E.9.5's. Check 3 comes first and is read
      on the port: of the field's rows under 10 pawns of piece
      material 23% are in a specialised ending, and with them in the
      link's fit 2.8.0's evaluation reads ahead of the port there (a
      reading after the fact, untested). The link is fitted and the
      loss read on the rows the fit can move, unless the registered
      read says otherwise.
      *Done 2026-12-21* (implemented by a second agent session and
      landed as `f550a3d`, `b4b6f82`, `67e7dc2`, `6efa897`, `1335856`,
      `ed6a102`, `a7013e3` and `448bb23`). The evaluation carries a
      trace under `texel` only: the production build's instructions
      are the same before and after (139,543 on each side) and
      `bench 13` is 1,951,663. `--verify` rebuilds the played value on
      every row of RAR-S149's 957,743 and the field's 1,359,827, within
      counted truncations. Of 1,003 weights the linear arm frees 705,
      the joint arm 722 and the king arm 17
      (`tools/texel/port_fit_manifest_*.tsv`, every slot with its
      reason). Against the text above:
      - *The fit* is a damped Newton method run to convergence; Adam
        stays behind an option with the travel and last-epoch checks.
        There are no clamps or sign priors: ten zero-sum groups hold
        the mobility and king square tables' sums.
      - *The lazy exit* is taken at the model's own weights. Held at
        the seeds' path, the fit ran a queen's mobility to +6,300.
      - *Frozen:* `danger_shelter_mul`, bilinear with the shelter
        tables; the imbalance, the initiative (its endgame term jumps
        by twice the complexity where the endgame half crosses zero)
        and the scale factors.
      - *A prior toward the seeds* (`--l2`, and `--l2-king` for the
        king danger's 17) is the control of travel. A walk at 8 units
        with no prior froze over half the free set and cost 0.34
        points of held-out gain on RAR-S149's rows, so the walk runs
        under the prior (RAR-E84).
      - *Check 3,* on RAR-S149's rows: with the 23,762
        specialised-ending rows in, the link reads 1.266 and 2.489
        against 1.262 and 2.499 without. They stay out, behind a
        switch.
      - *Check 5* is in `extract.py`: a game the rules did not end
        gives no row and is counted, and each row's start is written
        beside it for clustered errors.
      `fit_port.py` runs a fit from the rows to the vector and
      `bake_params.py` writes a vector into the weight list. The old
      drivers (`fit_complete.ps1`, `confirm_hce_fit.ps1`,
      `fit_manifest.py`) still address the old evaluation.
    - **E.9.3 The static cycles: the corpus, the fit and its gate — `V`, NO_CHANGE 2026-12-21.** Added
      2026-12-03; until 2026-12-04 it opened only on E.9.1's
      `READY_FOR_IMPLEMENTATION` and closed with it on `NO_CHANGE`.
      Since the maintainer's direction of 2026-12-04 cycle 1 runs.
      The port's linear surface, less what E.9.2's null refit
      freezes, fitted by the objective E.9.1 chooses; a
      second-difference penalty on the mobility tables and the pawn
      PST is a candidate regulariser (EVAL-13, from the king-danger
      unit). Then PROCESS's *Evaluation change under a fitted search*:
      the static screens and gate 1, and the margin block and gate 2
      only where gate 1 fails (maintainer decision 2026-12-04: a
      flagged cycle that passes gate 1 carries its margins to F.4),
      each registered before any game, the candidate against the
      seeds, the evaluation's values before the cycle.
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F2): the
      cycle's rows resampled to a set spread of game phases, a
      choice read on held-out loss before the fit; in the engine
      that ran it, its own-data corpus read −0.2 ± 1.6 at 8+0.08 and
      +7.0 ± 3.6 at 40+0.4 against public data, a prior.
      *Basilisk's extractor* (relayed 2026-12-16; `tools/texel/extract.py`
      in its tree, contract `basilisk-texel-rows-v1`) balances phases
      at extraction instead of resampling a finished corpus: result
      labels only from games ended by the rules, quiet rows (none
      with an immediately profitable capture), five equal
      material-phase reservoirs filled inside each game and
      published only when every quota is met, splits by the start's
      hash. A design, not evidence: Basilisk never read it against
      natural rows, so this step's held-out read stays the
      measurement; it may be the cheaper way to the same rows.
      *The corpus (the maintainer's run).* Games the gated port plays
      against itself by the standing recipe (`tools/datagen.py`,
      8,000 nodes a move, the phase book, `datagen-v2`), about 600,000
      as `hce-v5` and `hce-v6` were, then the corpus contract's gates
      (PROCESS, *Texel convergence procedure*). It needs the head
      E.17.3 lands and nothing later, so it may run on a free night
      before this step is reached; its pilot gives the hours, six to
      twelve by estimate.
      *Cycles and their stop* (PROCESS, *Texel convergence procedure*,
      rule 9). A further cycle needs the last one landed by its gate
      and a registered changed-data hypothesis: a fresh corpus from
      the head that cycle produced. It closes without a game when its
      refit moves no coordinate past the null refit's walk (Basilisk's
      second pass on one corpus moved none of 1,244, a prior). The
      first cycle that does not land ends the programme, and two
      rejected cycles would stop it by rule 6 in any case.
      *Hours:* a cycle is 12 to 60 of the maintainer's host: the data,
      gate 1, and where gate 1 fails the block and gate 2, then the
      `10+0.1` direction read.
      *Re-based 2026-12-12:* the data generation waits for the head
      E.17.3 gates, the fitted port, whose trees at 8,000 nodes a move
      are the port's; the margin block of PROCESS's step 4 is the surface
      E.17.1 restates.
      *From E.9.1 (RAR-E83, 2026-12-20).* The fit runs under K linear
      in the phase, named by the tie rule and not by the test, which
      the cycle's record says. Before any game its fitted vector is
      read against the seeds on RAR-E83's field rows (85,156 games of
      twenty engines), the link fitted for each: a vector that
      predicts them worse by 2 standard errors or more is not gated.
      King danger free beside the linear weights is a candidate arm,
      registered with the cycle, and that registration settles which
      arm is gated. The static screens read the band from 25 to 44
      pawns of piece material, where results do not rank the port
      above 2.8.0's evaluation. The registration also says how far
      the fit may move the weights: the static optimum is far from
      the seeds (RAR-E83, read 2), and only a gate prices that.
      *Registered 2026-12-21 (RAR-E84).* On RAR-S149's rows the fit's
      optimum is far from the seeds at every prior (the best prior
      moves the weights by 57 units root-mean-square for +1.26% of
      held-out loss; a prior a hundred times stronger by 11 for
      +1.02%), and neighbouring priors differ by far more than their
      paired error, so no static rule shortens the travel. Cycle 1
      therefore reads a dose: the linear arm at two fixed priors and
      at the validation-best one, and a king-danger arm, each 3,000
      games against the seeds; the best above zero is gated `[0,3]`,
      the joint arm when both a linear and the king arm read above
      zero.
      *Closed `NO_CHANGE` 2026-12-21 (RAR-E84).* The corpus is
      `hce-v7-tb`: 639,990 games of the port against itself, 3,500,000
      train rows. Every cell converged, passed the field filter and
      left the explosion read without a finding; held-out loss rose
      with the travel, +0.43% to +1.03% on the linear arms and +0.21%
      on the king's. The games read the other way: L7 −10.8 ± 7.2 Elo,
      L8 −13.3 ± 7.4, Lb −21.7 ± 7.8 and K −1.3 ± 7.1 over 3,000 games
      each. No arm was above zero, so by the frozen rule nothing was
      gated, the engine is unchanged, and by rule 9 the static cycles
      end with the first. The shortest step, 2.5 units
      root-mean-square, already loses: for weights set by games the
      results' direction is wrong for play, and held-out loss, on the
      port's games or the field's, ranked the linear arms backwards.
      What it
      leaves: the corpus and the tuner for E.9.4.1's screen, which
      reads over the seeds; the weights' fit by games to E.9.5 and
      F.4; and one decision for the maintainer, whether an arm is
      owed PROCESS's margin block, which no gate 1 triggered.
      *Decided 2026-12-21:* the block is run once, on Lb, as RAR-E89;
      a pass at its gate lands that vector with its margins and
      reopens this close. *Stopped 2026-12-22:* after 2,000
      iterations the pair read −20.0 ± 9.7 Elo against the head, the
      refit returning nothing measurable; the close stands.
    - **E.9.4 Relational forms: terms that price two things together, fitted on the port's own games — `R3` card, then `I2` and `V`, NO_CHANGE 2026-12-21.**
      Added 2026-12-06 (maintainer decision). The port's surface prices
      almost every piece and pawn alone: the piece-square tables, the
      mobility tables, the single pawn-structure terms. A relation is
      read in few places: connected pawns, shelter and storm, the
      king's distance to its pawns, the king protector and the passers'
      king distances. The question: does a wider relational surface,
      fitted on game results, hold strength the present one cannot
      express? No measured defect in Rarog names one, so the first leaf
      is research and may refuse.
      *Where the list comes from:* Basilisk's C.7.2 (its PLAN at
      `373d3fa`, added 2026-12-05), which asks the same question of the
      same form. Ideas only: the forms are written from Rarog's own code
      and its measured evidence. A reference kept outside the tree
      informed the list; it is never named, cited, copied or quoted in
      the tree, and nothing of it enters the tree: no code, table,
      value, feature layout or data (maintainer decision 2026-12-06).
      *The boundary* (maintainer decision 2026-12-06, Basilisk's
      adopted). The evaluation stays hand-crafted:
      - every table is indexed by a chess relation a person names and
        can read: a file distance, a rank, the king's wing, queens on
        or off, a material regime;
      - no piece-square table is selected by the king's square or by a
        zone of king squares;
      - no index, zone or grouping is derived from a network;
      - no engine's evaluation labels a corpus, Rarog's own deeper
        search included: no distillation. The values come from game
        results in Rarog's own corpora.
      A family that needs more than this is refused, whatever it would
      gain.
      *The candidate families*, cheapest in time first; E.9.4.1
      completes, prunes or replaces the list:
      1. A tempo that slopes with non-pawn material, beside the flat
         tempo. A tempo meets every margin the search compares a static
         evaluation with, so E.9.4.1 says whether this is a static form
         or a coordinate of E.9.5.
      2. Pawn-to-pawn tables: an own pair and an own-enemy pair by file
         distance and both ranks. They belong in the pawn entry and cost
         time only on its miss; they overlap the connected, isolated,
         backward, doubled and lever terms.
      3. King-to-pawn geometry: a pawn by its file and rank offset from
         its own king and from the enemy's, and pawn pairs on the
         king's wing. They belong where the shelter is kept, valid for a
         king square and castling rights; they overlap shelter, storm,
         the king's pawn distance and the passers' king terms, and feed
         king danger only if the card says so.
      4. The mobility tables split by queens on or off the board.
      5. King terms split by the enemy queen's presence.
      6. A piece's placement relative to its own king's wing.
      7. Piece-square corrections by material regime: queens on or off,
         and the piece count. They do what the taper and the phase
         limits do, in another form.
      The last two sit in the piece loop or need further kept sums, so
      they cost nodes a second.
      *What it must answer first.* The evidence in hand is against an
      easy gain, all of it Basilisk's on the same form, and priors here:
      its residual investigation opened no form change, and Stockfish
      16's own king and passer values gained nothing in its search
      (its BAS-E68); its two added forms read below its threshold on
      two corpora; a static screen predicts games weakly; result labels
      are noisy and shared by a whole game, and a wide table has sparse
      cells (its refit of 1,244 slots moved the loss by 0.13%). Where
      such forms were reported strong, their values were fitted to a
      stronger engine's evaluations, which this step refuses; nothing
      separates what the forms gave from what those labels gave, so no
      prior carries over. Basilisk's C.7.4 screens, fits and gates the
      same families on its own games, probably before E.9.4.3: its
      verdict orders this step's reads and accepts nothing here. If it
      admits no family, E.9.4.1 says why Rarog differs or closes
      `NO_CHANGE`.
      *Its place.* After E.9.3's first cycle, whose corpus it is fitted
      on and whose head is its base, and before E.9.5: a static fit
      after the tune by games would overwrite the family scales that
      tune sets, and E.9.5 can then price each admitted family's scale
      with the rest. Forms and corpus do not change together. A further
      cycle follows only by E.9.3's rule, while the last one landed.
      Band: 0 to +10 Elo, a planning prior; the agent expects about +2,
      at its low end, on the evidence above.
        - **E.9.4.1 The card and its registration — `R3`, DONE 2026-12-21.** Zero games
          and no engine change, written from Rarog's code and its
          measured evidence. It loads no host a run needs, so the
          maintainer may start it out of its order, as E.6.1 was. Per
          family it registers, before any read:
          - research's four questions (mechanism, interactions,
            invariants, falsifier), with file and symbol;
          - where the term is computed, its place against the lazy
            exit, and its budget in nanoseconds a node, priced at
            RAR-M92's rate as E.17.3's meter reads it again on the
            port (its item 4);
          - the cheapest read that can kill it before engine code, and
            whether that read runs in the tools alone: a static screen
            on held-out rows of the port's own corpus, split by game,
            with a bootstrap over games;
          - the admission rule on held-out rows, the falsifier and the
            gate;
          - for the fit: a prior toward zero on the new slots, its
            strength chosen on validation; a least count of
            observations under which a cell stays at zero; and a test
            split no selection has read.
          An independent review is recorded as an amendment before any
          read. It closes with a handoff to E.9.4.2, or `NO_CHANGE`,
          which drops E.9.4.2 and E.9.4.3.
          *The card, 2026-12-20:* `analysis/e941_relational_forms_2026-12-20.md`,
          reviewed independently, and its screen's registration, RAR-E85.
          Six families that cost next to no time are read (two own
          pawns, an own and an enemy pawn, mobility with the queens
          off, threats on a defended piece, the king's flank as linear
          counts, the man ahead of a passed pawn); the king-pawn
          tables, the ring counts and the queenless square tables are
          closed by cost, counted on the port: 0.028 pawn-table misses
          and 0.23 king-safety recomputations a node. The leaf closes
          when RAR-E85 is read, after E.9.3's first cycle.
          *Read and closed 2026-12-21 (RAR-E85), zero games.* Every
          method gate passes. Two own pawns, an own and an enemy pawn,
          mobility with the queens off, the king's flank and the man
          ahead of a passer pass (nets +0.166%, +0.093%, +0.027%,
          +0.081% and +0.058% of held-out loss); threats on a defended
          piece do not (+0.007%). The five together read +0.338% (bound
          +0.319) against the 0.10% line and beat the seeds on the
          field's rows, so the cluster is admitted and E.9.4.2 builds
          it. The card's own condition for building, a joint net at
          twice the line, is met. *What it does not say:* the screen's
          vector moves 281 existing slots by 131 units root-mean-square,
          and its cells without that travel read −0.54% on the field's
          rows; RAR-E84 found every such travel weaker in games. The
          candidate for play is E.9.4.3's, the cells fitted with every
          present weight held.
          *Candidates from the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`,
          F4), each a family for this card's kill read, priors only
          from other engines' own tests: threats by attacker and
          victim split by whether the victim is defended; pinned
          pieces and discovered-check blockers by their type and the
          slider's, inside king safety; the imbalance as a fully
          fitted table over count differences and totals; threats
          priced by side to move; a second mobility table for rooks
          and queens over an area that excludes squares lesser pieces
          attack; passed pawns graded by how much of their path is
          covered. Ideas only: two of the three sources are AGPL or
          unlicensed.
          *Basilisk's evidence on these* (relayed 2026-12-16):
          - *Passers by path:* the port already grades the path,
            `passed_free` over four classes (the whole span safe, the
            path to queen safe, the block square safe, none) and
            `passed_defended`, added to a rank-weighted bonus;
            Basilisk fits the same classes as a table by rank, class
            and whether the block square is held. The family is held:
            open are that finer table and whether the five seeds are
            fitted, not a new family.
          - *Typed blockers:* the untyped blocker weight in king
            danger sat on its floor of 0 in both of Basilisk's fits,
            static (BAS-O17) and by games; the port's
            `danger_blockers` is 98, and a fit of the king danger on
            Rarog's games put it at −39 (RAR-E81). The cheapest read splits the
            count by blocker and slider type, pinned against
            discovered, inside the danger sum, every other value held.
          - *The imbalance table:* in Basilisk's static fit (BAS-O17)
            the queen-with-rook cross term settled at −937 in one arm
            and +878 in the other, and its neighbours ran onto ±600
            bounds: the cross terms are near-collinear with the
            queen's piece-square level and the phase, so a fuller
            table needs a regulariser or anchors.
          - *Cost:* of fifteen families screened in tools (BAS-O26)
            five were admitted and gated together at +1.5 ± 3.1 over
            8,000 pairs for −2.07% nodes a second, and not kept
            (BAS-E72); two king-pawn tables passed the static screen
            and missed a 5 ns budget. So each family gets a
            nanosecond budget, set before the screen at RAR-M92's
            price (1.67 Elo a percent), and one over it is not gated.
          *Ring and flank attacks as linear terms, from E.8* (RAR-E81,
          2026-12-20): the squares of the king's two rings attacked by
          each kind of man and the flank's squares attacked and defended
          once and twice, 14 counts a king, 28 values. Beside the port's
          king danger refitted they gain +0.140% ± 0.012 of held-out loss
          on RAR-S149's games and +0.152% ± 0.032 on RAR-M99's. Only the
          king term was free there, and the pieces' inner-ring values
          came out mostly negative: they correct the refitted square. So
          the kill read is whether the gain holds over the surface
          E.9.3's first cycle leaves, the king danger free beside them.
          It runs in the tools after that cycle and before E.9.4.2
          builds anything of the family; a gain that is gone drops it
          with no engine code written. The curve it came with has no
          step: its retry condition is in EXPERIMENTS' open retry map.
          They sit in the king term of every full evaluation, not in a
          cached entry, so the budget is priced first.
          *Overload, from the field survey of 2026-12-17:* a defender
          priced by its duties, one piece guarding two or more attacked
          pieces, as one GPL-3.0 hand-crafted engine prices it
          (Tensegrity 4.1 at `f89e93d5`, its gains read only with other
          changes bundled). Stockfish's own try is the prior: `Overload`
          came in at `759d129e` (2018-04-07) and, as Stockfish 10 held
          it, paid S(12, 6) for each attacked non-pawn enemy piece
          defended but not strongly; `79e3710f` (2018-12-01) removed it
          by non-regression SPRTs at STC and LTC (`[-3, 1]`, 62,107 and
          86,406 games) and widened Hanging to weak non-pawn pieces
          attacked twice. Stockfish 11 and the port keep that widening
          (`hanging` in `src/eval/classical/pieces.rs`). What was
          removed counted defended targets, not a defender's duties, so
          it does not refute the duty count; the kill read must show the
          duty count adding to `hanging` and the threat terms on
          held-out rows before any engine code.
        - **E.9.4.2 The forms behind a switch — `I2`, DONE 2026-12-21.** The admitted
          families behind one switch, off by default, with their tuner
          slots in `tools/texel-tuner` and the surface file. Off, the
          fingerprint is exact. The pawn entry's validity (the pawns,
          the king squares, the castling rights) is tested for every
          term it caches. Reviewed independently before any diagnostic.
          *Handoff 2026-12-21 (RAR-E85):* families A, B, E, G and I as
          the screen counts them (RAR-E85, amendment 1), in the places
          the card names; F is not built. The new slots are zero in the
          tree, since the screen's cells are fitted beside a moved
          control and are no seeds. With the switch on and a non-zero
          table the tuner's `--verify` holds on the cycle's corpus,
          which checks the engine's counts against the screen's. The
          tuner also fits the cluster with an empty control, for
          E.9.4.3.
          *Done 2026-12-21.* The switch is the cargo feature
          `relational` (`1c2fc44`; tooling `0abee46` and `028473e`):
          five cell tables in the weight list, zero in the tree and
          compiled only into relational, tune, texel and test builds.
          *The implementer's checks:* the production build's
          instructions identical to the tree before it
          (`tools/diag/code_compare.py`); `bench 13` 1,951,663 with the
          feature off, and on with zero cells; the suite passing with
          and without the feature; the pawn entry's validity, the
          colour flip and the pairs' file mirror each tested, each test
          failing on a planted fault; an independent review that found
          no fault in the engine commit and four in the tooling, fixed.
          *The agent's own:* the head's PGO build reproduces the
          fingerprint, and the tuner of a candidate's tree rebuilds
          every row of the cycle's corpus within its bound with a
          fitted table baked (RAR-E86). The evaluation's three paths
          are counted in the `diag` build since `11f8bca`.
        - **E.9.4.3 The screen, the fit and the gate — `V`, NO_CHANGE 2026-12-21.** Runs
          E.9.4.1's registration on the corpus of E.9.3's first cycle:
          the static screen on held-out rows; the fit of the admitted
          families with the whole surface, by E.9.1's objective; the
          cost in nodes a second, read before any game; then the gate
          against the head E.9.3 leaves, `[0,3]`, registered before any
          game, by PROCESS's *Evaluation change under a fitted search*.
          It closes `NO_CHANGE` when no family is admitted or the gate
          reads H0; the switch's code then leaves the tree, and the
          close names the last commit that compiles it.
          *Re-designed 2026-12-21 on RAR-E84 and RAR-E85.* The static
          screen was read at E.9.4.1. The fit frees the admitted cells
          alone, every present weight held at the seeds: RAR-E84 found
          each step of the existing weights toward the results weaker in
          games, and the screen's vector is such a step. Before any
          game: the cost in nodes a second and the lazy exit's share
          with the switch on. Then a dose read against the seeds, 3,000
          games an arm as in RAR-E84, and the `[0,3]` gate only for an
          arm above zero; all of it registered before the first game.
          *Closed `NO_CHANGE` 2026-12-21 (RAR-E86, RAR-E88).* The four
          cells passed the field filter, the parity check, the explosion
          read and the tree read, and every one was past the time line
          of −0.9% nodes a second, before the one change allowed and
          after it (all five −2.54%, the pawn pairs −1.05%, the piece
          terms −1.55%), so no game of RAR-E86 was played. On the
          maintainer's word two cells were then played regardless
          (RAR-E88): the piece terms read −5.9 ± 7.0 Elo over 3,000
          games, about their time, and the pawn pairs −14.9 ± 8.9 on a
          match the maintainer stopped at 2,077. Neither is above zero,
          no family earns a scale on E.9.5's surface, and the switch's
          code left the tree (`c37cc7f`; the last commit that compiles
          it is `fc5ebec`), the production build's instructions
          identical and the fingerprint unchanged. What it leaves: the
          families and their tables on Phase I's list (I.1) under
          RAR-E86's retry trigger, and the tuner's screen.
    - **E.9.5 The evaluation's constants fitted by games: one SPSA over what a static fit cannot reach — `R2` sweep, then the maintainer's SPSA and `V`, NO_CHANGE 2026-12-23.**
      E.9.4 until 2026-12-06. Added 2026-12-03 (the maintainer's
      question: no step tuned the
      evaluation's own constants by games). The static fit moves the
      linear weights and holds the rest frozen: the tuner's linear
      stage carries the non-linear factors as constants
      (`tools/texel-tuner`), and results on Rarog's own games are
      blind with heavy material (RAR-E74), where the king-danger index
      and the initiative act. Since 2026-12-04 E.4.4.4 fits the
      kernel's margins, so no step before this one tunes an
      evaluation constant by games. The port's values are
      Stockfish's, fitted by games in Stockfish's own search at its
      controls; under the kernel they are seeds (rule 2).
      *Surface, selected at zero games* (rule 8's sweep; PROCESS,
      *SPSA go/no-go procedure*): the king-danger index's inputs and
      its threshold, the initiative's terms, the space term's weight
      and threshold, the scale-factor constants, tempo and the phase
      limits, with whatever E.9.2's trace cannot carry. Evaluation
      coordinates only (rule 2); `LazyMargin` stays the margin
      block's. If E.9.1 admitted no objective, the linear families
      enter as grouped scales, chosen by their activation.
      *Re-planned 2026-12-04:* it follows the last static cycle, and
      its surface gains what E.4.4.4 no longer tunes: the thirteen
      family scales of the `tune` surface (every family where no
      cycle landed, and the others as a check on the fit), the
      endgame half's scale (D.6.9's form, from E.4.4.4's sweep), and
      the coordinates E.9.2's null refit froze; since 2026-12-06 also a
      scale for each family E.9.4 admits. The evaluation's
      overall scale, its conversion into search units, is no
      coordinate: it is kept and fixed (maintainer decision
      2026-12-04). *Maintainer direction 2026-12-04:* a theta that
      lands is multiplied into the constants and the family scales
      are then deleted from the code, as they are, unused, if the
      sweep closes the leaf; the engine ships no multiplier but the
      conversion.
      *Then* one rule-7c run and its one gate by PROCESS's rule for a
      tune, the `10+0.1` direction read after it; its margins are
      F.4's, which follows it. A sweep flat or monotone on every
      registered coordinate closes the leaf `NO_CHANGE`.
      *Prior, frozen only at its registration:* 0 to +8 Elo, a
      planning prior: nothing on this kernel prices an evaluation
      tuned by games.
      *Re-based 2026-12-12:* it plays under the port's search, its margins
      fitted once at E.17 and closed at F.4; where the text above says
      the kernel, read the port. `LazyMargin` has no successor: the
      port's search sets no lazy threshold (E.17.1).
      *From E.9.1 (RAR-E83, 2026-12-20), a static prior for the sweep
      and no more:* under a link by phase, 26 family scales fitted on
      results put the king term and threats near 0.7 in the
      middlegame, bishops at 0.63, pawns at 1.84, rooks and mobility
      near 1.5 and space at 2.2. Held-out loss is not Elo, and games
      set these values.
      *The card, 2026-12-21:* `analysis/e95_eval_tune_surface_2026-12-21.md`,
      written after RAR-E84, zero games. The tune build cannot carry
      this surface yet: its evaluation loads weights once from a file
      and no evaluation weight is a UCI option, so the options are
      built first, in the `tune` build alone. The surface proposed is
      about 58 coordinates: what the fitting manifest freezes or
      excludes beside the endings (the king danger's inputs, the
      initiative, three scale factors, the gates and phase bounds,
      three multipliers, eight piece values), eleven family scales and
      one scale on the endgame half. The material scale is held as the
      gauge, since all thirteen together are the common scale RAR-O15
      read flat, and the initiative's scale repeats its own terms. The
      sweep's five: the king's scale, the mobility scale, `tempo`,
      `lazy_threshold` and the endgame half's scale. Its registration
      follows the options.
      *The options and the reads, 2026-12-21 (RAR-E87).* The tune
      build lists 58 `Ev` options since `2045818`, in that build
      alone: production's instructions and the fingerprint are
      unchanged. All 58 move `bench 13` at two steps either side and
      none runs away. Of the sweep's five the mobility scale reads
      curved, by one solve past a floor of 8, and the other four
      monotone, so by the frozen rule the tune's preparation opens;
      the instrument says nothing of its gain.
      *Registered and prepared, 2026-12-22 (RAR-E90).* One rule 7c
      tune of the 58 at the head, the seeds' evaluation, on
      Colosseum CLI 0.7.0; `EvEndgameLimit`'s range is narrowed so
      the two phase limits cannot cross. The eight piece values
      are the evaluation's alone: the search counts material by
      the board's exchange values. On the tune build (`35f1197`)
      all 58 are live and a smoke of 120 games ended clean, its
      journal reading as 0.6.0's did.
      *The tune, 2026-12-23.* Stopped quiet at 2,000 iterations,
      60,000 games, no fault or rail; its own read of its gain is
      −12.4 Elo (null SD 9.1), which is not a gate. Theta's audit
      names four full-step movers (the threats' scale, the lazy
      threshold, the middlegame limit, the passed pawns' scale);
      the explosion read has no finding.
      *Closed `NO_CHANGE` 2026-12-23.* The maintainer ended theta's
      `[0,3]` SPRT undecided at −0.9 ± 4.6 Elo after 7,648 games, so
      the seeds stay and the `10+0.1` read is not played. The family
      scales and the endgame half's scale left the code (`ac5ff08`),
      production's instructions identical and the fingerprint
      unchanged. No second tune runs on this surface; the tune drew
      27.7% because its perturbation was large, which the next tune
      of an evaluation reads before it is registered (RAR-E90).
- **E.10 The long think in a won ending: whether it is a defect, and its repair if it is — `R2` read, then `I2`/`V` only if it is, NO_CHANGE 2026-12-23.**
  *Closed `NO_CHANGE` 2026-12-23 (RAR-R56): not serious, so skipped.* In
  73 of 29,648 stored games a search spent its whole maximum in a won
  ending; all 73 were won and none was lost on time. The same endings
  searched at 18 times their clocks reach the maximum less often, 7.1%
  against 9.4%. rec3 still takes its whole maximum at `180000+2000`,
  with a full clock at move 72. *At `40+0.4`* (RAR-M103's games, read
  2026-12-24): 134 of 1,000 games had such a search and all were won.
  E.10 since 2026-12-22 (maintainer direction). Until that day the number
  was the search's closing fit, which is Phase F's since then (F.4), and
  this item was a line of it carried from E.16.2. Where a dated statement
  of this phase's order still says E.10, it means that fit (HISTORY's
  number map).
  *What is known* (RAR-R46 and RAR-R47, 2026-12-14). At `180000+2000` one
  won rook ending (rec3) took the clock's whole maximum, 132 s, 6.87 times
  its optimum, 70 s of it in one re-search of a move already chosen; at
  `60000+600` the same position took 5.3 and 6.1 s, 15% and 17% of its
  maximum. The one repair tried, a stop on a move that keeps failing high
  at twice its target, ended rec3 at 37 s, acted on 0.7% of searches at
  `3+0.03`, and read −10.4 ± 8.1 Elo over 2,000 games, below its harm
  rule, so it left the engine (`8be660b`). No game has been lost on time
  by it. *Corrected 2026-12-23:* this text said that none of 324,430 moves
  at `10+0.1` reached its maximum; that held only for the moves whose
  maximum the clock's share sets. About 0.5% of all moves reach it there
  and 0.8% at `3+0.03`, as the clock is meant to (RAR-R56).
  *The read,* zero games, on the head of the day: how often a search
  reaches its maximum in games already played, at `10+0.1` and at the
  longest control on record, and in won endings in particular; rec1 to
  rec3 again at the two long controls; and what the long think cost where
  it happened, a won game not won or a later move starved.
  *The rule* (maintainer direction 2026-12-22): not serious, it is closed
  and skipped; serious, it is repaired here, by `docs/rules/gating.md`'s
  case for a repair and in another form than RAR-R47's, which is refuted.
  What "serious" means is frozen in RAR-R56: a game lost on time after
  such a search, or an excess of points given away worth 1 Elo or more. The
  agent's first proposal, the maximum reached in more than one search in
  ten thousand, would have called the clock's ordinary work serious.
- **E.11 The hand-crafted gate: above Stockfish 16's hand-crafted evaluation and first in the field — `V`, DONE 2026-12-24.**
  Added 2026-12-03 (maintainer: the phase ends above Stockfish 16 HCE
  and first among hand-crafted engines). It replaces E.12.2 as the
  phase's gate; section 1's four-engine gate stays what it was.
  *Since 2026-12-04* (maintainer: the strongest hand-crafted engine in
  the world, measured and not assumed;
  `analysis/e_replan_2026-12-04.md`) it has two leaves: a last meter
  that can still open work (E.11.1), and the gate (E.11.2).
  *What "first" can be measured against* (the public lists, read
  2026-12-04). No list rates any Stockfish with its network off, so
  the target is on none, and neither Rarog nor Basilisk is listed. The
  best hand-crafted entries: on CCRL Blitz at one CPU a Stockfish
  build of July 2020 at 3609 ± 19 and Stockfish 11 at 3564 ± 15, at
  four CPUs 3643 and 3616; on CCRL 40/15 Stockfish 11 at 3491 (one
  CPU) and 3545 (four); on CEGT 40/20 Stockfish 11 at 3419 and 3490.
  CCRL's hundredth engine is at 3541 on Blitz and 3474 on 40/15.
  Stockfish 16 HCE stands 60 above Stockfish 11 in Rarog's field
  (RAR-M95), so the field is at or above everything listed, and the
  gate is Rarog's own measurement. The lists read three things beyond
  it: four CPUs, controls 11 to 55 times longer than `10+0.1`, and an
  independent tester. The maintainer bound the first two into the gate
  on 2026-12-04, as a read at four threads and a read at one longer
  control (E.11.2, item 4); E.12.4 asks for the last.
  *TCEC Season 30* (July 2026, read 2026-12-16) held a division for
  hand-crafted engines, 21 engines and 40 games each: its July 2020
  Stockfish won, about 70 above Ethereal 14.40 HCE, where Stockfish
  11 stands in Rarog's field, and neither Stockfish 16 HCE nor
  Berserk HCE played (`analysis/hce_field_survey_2026-12-16.md`, section 1).
    - **E.11.1 The last meter, and what it opens — `V`, then `R2`, CLOSED 2026-12-23.** *Closed 2026-12-23
      into E.11.2 (maintainer decision):* RAR-M99 already reads the head
      above the line on one thread at two controls, so the meter's unread
      parts and the gate are one run (RAR-M103). The levers below open
      only on a miss there. Added
      2026-12-04. After F.4: the head against Stockfish 16 HCE at
      `3+0.03`, at `10+0.1` (E.17.3's meter read both, RAR-M99) and at
      four threads, unread, and at the longer control the gate binds, and
      against Basilisk's strongest build and the `SF_classical` build at
      `3+0.03` (E.11.2, item 3), registered
      before any game. At or above the gate's line on every read that
      binds it, E.11.2 is registered. Under it, the
      small levers open on the classical head before a gate is
      spent, which is I.1's trigger used inside the phase (the
      maintainer's decision at that reading). Each opens by its
      zero-game read, with its band frozen at its registration, and
      the meter is read again after them:
      1. *The clock at `10+0.1`,* where E.17.3's meter or this one
         reads the gap wider than at `3+0.03`: I.3's loss table by
         cell on the meter's own games, then its items. 31% of sides
         live under 100 ms at `3+0.03` and none at `10+0.1`, and two
         of its items read +6.2 ± 6.8 and +7.3 ± 7.1 at 40+0.4 in
         their donor, a prior. Band 0 to +8 at `10+0.1`.
      2. *Four threads,* where the four-thread read is under the
         gate's line, whether or not the gap is wider than at one
         thread (the read binds the gate since 2026-12-04): I.5's
         first item, the continuation history shared, by its
         four-thread speed read. Four threads were worth 1.37
         doublings to Rarog against Stockfish's 1.54 before D.13
         (RAR-M83). No band until read.
      3. *The time after the last report* (E.0's lever 6): 4.0% of
         the kernel's time follows its last finished iteration. Read:
         that time by clock left, on the gate's games. Band 0 to +5.
      4. *Search-shape leads* (E.0's lever 7), each by its activation
         screen. Band 0 to +8 together.

      *Restated for the port 2026-12-12* (the rebuild, E.15): lever 1's
      object, I.3's items, were the old clock's constants; under
      Stockfish's time manager it is that manager's constants fitted on
      Rarog at `10+0.1`, F.4's block brought forward if F.4 has not
      fitted them. Lever 2's item, the continuation history shared, is
      already the port's form, as are its shared pawn and correction
      histories; what opens under a short four-thread read is what E.16.3
      left. Lever 3's premise, a root driver that discards an interrupted
      iteration, left with the old driver, since Stockfish's root keeps an
      interrupted iteration's result by its own rules: it opens only if
      E.16.2 finds time spent after the last report. Lever 4's leads were
      read on a Reckless-shaped kernel and are read again against
      Stockfish master's search, which holds some of them in its own form,
      before any opens.

      With the meter short and every lever closed, the maintainer
      chooses between the gate as it stands and closing the classical
      line there, the shortfall recorded. The agent states which the
      evidence supports.
    - **E.11.2 The gate — `V`, DONE 2026-12-24.** *Met 2026-12-24
      (RAR-M103),* every read with its interval above zero: over
      Stockfish 16 HCE +28.6 ± 6.4 at `3+0.03` and +37.3 ± 11.2 at `10+0.1`
      (RAR-M99), +55.0 ± 8.6 on four threads and +55.0 ± 10.8 at
      `40+0.4`; over `SF_classical` +74.8 ± 9.5; over Basilisk 1.13.0
      +10.0 ± 3.0 in 20,000 games, the last two at `3+0.03`. Rarog is
      above Stockfish 16 HCE and by the registered rule the strongest
      hand-crafted engine, on this machine and without tables. No fault
      or time loss. Basilisk is unread at the other controls. E.11 until
      2026-12-04.
      *Registered 2026-12-23 (RAR-M103), with the maintainer's decisions
      of that day:* items 1 and 2 stand on RAR-M99 and are not played
      again; four threads and `40+0.4` are played; the `SF_classical`
      build is played; Basilisk 1.13.0 comes last, up to 20,000 games,
      and the maintainer may stop it for the PC, its result then being
      the read. Items 1, 2 and 4 are the phase's goal; `SF_classical`
      and Basilisk decide whether Rarog is called the strongest, and a
      miss of either does not keep the step open.
      *The shape proposed, the maintainer's to change before its
      registration; sizes are set there from the meter's last
      reading:*
      1. *Head to head* against Stockfish 16 with `Use NNUE=false`,
         RAR-M89's binary and options, at `3+0.03` on one thread: a
         fixed match whose 95% interval lies above zero.
      2. *The same pair at `10+0.1`*, its interval above zero as
         well. A lead that holds only at `3+0.03` is not the goal:
         rating lists play longer controls.
      3. *First among hand-crafted engines, against Basilisk (maintainer
         direction 2026-12-19):* a fixed match at `3+0.03` on one thread
         against Basilisk's strongest build of the day, its `pext` file,
         whose 95% interval lies above zero. With item 1 it replaces the
         round robin: RAR-M100 reads Rarog, Basilisk 1.12.0 and Stockfish
         16 HCE apart from the field, and the other nine (Sirius,
         Stockfish 11, Berserk 4.7.0 HCE, Weiss, Houdini 6.03, Ethereal
         14.40 HCE, Komodo 14.1, Lynx, Clockwork) beaten head to head,
         each interval above zero, so they are played no more. A newer
         hand-crafted version of one returns only if it is shown to stand
         near the first three. *The size:* RAR-M99's ±9.6 at 2,000 games
         scales to about ±6.8 at 4,000 and ±4.3 at 10,000; a true lead of
         +15 is resolved by the first, one of +6 needs the second.
         Whether Basilisk is read at items 2 and 4's controls as well is
         set at the registration. *Read 2026-12-22 (RAR-M101, played
         by Basilisk's project):* the head stands +5.0 ± 9.5 against
         Basilisk 1.13.0's release candidate over 2,000 games, level
         within the read; Basilisk is unread at `10+0.1` and at four
         threads. By the maintainer's direction of that day 1.13.0,
         released from that build unchanged, is the Basilisk this
         item meets, beside Stockfish 16 HCE; a true lead of 5 needs
         about 7,500 games. *One match more (maintainer
         decision 2026-12-19):* the `SF_classical` build named below is
         in no field yet, so it is not among the beaten, and a claim of
         first place meets it first. It plays the head once, a fixed
         match at `3+0.03` on one thread beside E.11.1's meter,
         registered with it: its interval above zero, the engine is
         beaten and leaves; otherwise it joins Basilisk in this item.
         2,000 games, about ±9.6, resolve the lead of about 20 inferred
         from CCRL (RAR-M100). The agent builds it before that
         registration, by the recipe of the Stockfish 16 HCE file.

         *The shape until 2026-12-19:* a round robin of the strongest
         hand-crafted engines at `3+0.03`, Rarog rated first. The
         field is RAR-M95's, the six strongest of RAR-M89's wider
         one, with Basilisk's strongest build, and with
         any hand-crafted engine or configuration not yet rated there
         that could stand above Stockfish 11. One is named: a build
         of the `SF_classical` tag (`9587eeeb`), the era CCRL rates
         first among hand-crafted engines (added 2026-12-04).
         Stockfish 15.1 with `Use NNUE` off, named 2026-11-13, left
         the list 2026-12-18 (maintainer decision): the library rates
         it about 60 below Stockfish 16 with `Use NNUE` off (3,543
         against 3,605, from different fields, no direct games), so
         item 1's opponent stands for it. The field is fixed in the
         registration, a candidate screened into it before any gate
         game. Four more are named 2026-12-16 (maintainer decision): TCEC
         Season 30's leading hand-crafted engines at newer versions,
         Weiss, Lynx, Clockwork and Sirius, built and in Colosseum's
         library (`analysis/hce_field_survey_2026-12-16.md`, section 2);
         Ginkgo's hand-crafted build is not public. Their screen is a
         round robin with RAR-M95's bridges (Ethereal 14.40 HCE,
         Berserk 4.7.0 HCE, Stockfish 11), the maintainer's run: done,
         RAR-M100.
      4. *Four threads and a longer control (added 2026-12-04; they
         bind the gate by maintainer decision of that day):* the pair
         at `3+0.03` on four threads with the explicit placement list
         (RAR-M82), and the pair on one thread at one control longer
         than `10+0.1`, each a fixed match whose 95% interval lies
         above zero, as items 1 and 2. The maintainer names the
         longer control before E.11.1 is registered (*Holds*); the
         agent proposes `40+0.4`, four times `10+0.1`, whose games an
         hour are unmeasured here. Both also carry the release note's
         claim and E.12.4's request.

      Met, or not met with the shortfall recorded for each read.
      *On a miss* the maintainer chooses: E.11.1's levers, where any
      is still unopened, with a new registration of this gate after
      them; or the classical line closes where it stands, the
      shortfall recorded, and Phase G opens. The agent states which
      the evidence supports when the miss is read. Tablebases stay
      outside this meter, as E.0 left them; E.12.1 holds their reads.
- **E.12 The classical line's release: the checkpoint, the four-engine gate, the cut and the rating lists — `M`/`V`.**
  *Before it opens* (maintainer direction 2026-12-22): the maintainer
  goes through this step's leaves when the phase reaches them, and only
  what then makes sense is done.
  The release that closes Phase E, once E.11 is read. Its version is
  set when it is cut: 2.9.0 if 2.8.0 was cut at the phase's start
  (section 4). Until the re-ordering of 2026-12-03 its three leaves
  were E.1, E.2 and E.3.4, the phase's first steps; by the
  maintainer's word of that day the phase is done whole before its
  release and nothing is released inside it. The release carries every
  gain the phase accepted, names `sf_11`'s evaluation as the source of
  Rarog's in D.11's disclosure and the README (E.4.4), and becomes the
  classical reference of Phase G's rule. With no gain accepted since
  the last release there is nothing to release, and the step closes
  `NO_CHANGE`.
  *Since 2026-12-12:* the release also names the search as a port of
  Stockfish's development tree at `feb944e2` (*Holds*).
    - **E.12.1 Release checkpoint: the reads the release needs — `V`, DONE 2026-12-24.**
      *Read 2026-12-24.* Item 0: the display's constants stay (RAR-E91).
      Item 1: passed, 456 of 456 clean tablebase wins converted, no time
      loss or fault (RAR-S152). Item 3, in RAR-M103's record: the
      phase's gains step by step, the code census, and conversion,
      where Rarog fails 8.5% of its endings a piece up against
      Basilisk 1.13.0 and Basilisk 4.8% of its own, unexplained and
      given to F.2. The long think of E.10 costs nothing at `40+0.4`
      either: 134 games had one and all were won. No engine change.
      *Decided 2026-12-23 (maintainer):* item 1 is RAR-S152, played with
      E.11.2. Item 2 is not played: the head is above 2.8.0 by the SPRT
      at `3+0.03` (RAR-S151), 2.8.0 stands 107 under Stockfish 16 HCE
      there (RAR-M95), and E.11.2 reads the head against that same
      engine at the longer control and on four threads. Items 0 and 3
      use that night's games and zero more.
      E.1 until 2026-12-03, rewritten that day: it was the attribution
      checkpoint written in September 2026 for the head of two search
      rebuilds ago. Each read below names its use
      (`docs/rules/measurement.md`); what had none is listed last with
      the reason.
      0. *The display's refit* (E.16.5, RAR-E79): `tools/wdl_fit.py` on
         2,000 self-play games of the release head, since E.17, the
         evaluation's steps and F.4 each move the score; zero games if
         one of the head's own reads serves.
      1. *The with-tables activation read* (D.9.4, 2026-11-27), a
         correctness check of the release head that E.12.3 requires:
         RAR-S93's design, the head against the last release with
         `tools/colosseum.py match --games 1500 --book
         tools/books/endgame_cohort_v1.epd --option SyzygyPath=<tables>`
         (the 3-to-6-man endgame cohort, `3+0.03`, one thread, about two
         minutes; the option goes to both arms), read by
         `tools/diag/tb_activation.py`. It passes with no unconverted
         clean tablebase win on the head's side, no time loss, no
         fault, every game a normal termination, and the head's
         tablebase-root share above 95% (the wire). Moves over the
         optimum plus the box are reported, not judged: RAR-S93 found
         that bound unsatisfiable for a box checked between Fathom
         calls. A failure is a defect, not a strength result. RAR-S140
         is its first read, on the `d9` head: passed 2026-11-27 (464
         of 464 clean wins converted, no time loss or fault). Every
         release head takes it again, and the rebuild changes the
         evaluation the conversion plays with.
      2. *The release rule's reads* (section 4, as 2.5.0 and 2.6.0 met
         it): the release head against the last release at `3+0.03`,
         at `10+0.1` and at four threads, registered before any game,
         each sized from its rule. Use: the cut, and the changelog's
         one strength line.
      3. *Zero games:* the attribution table in the release's record,
         each programme's gain from its accepted gate and each
         release's from its release read; the conversion instrument on
         E.11's games (section 3), where the kernel's 20.6 draws
         and 2.8 losses in 1,000 from a piece up are unresolved
         (RAR-M90); `tools/diag/arch_census.py` at the release head
         beside the 2026-11-01 review's counts.

      *Re-based 2026-12-12* (the rebuild, E.15): item 1's tool reads its
      budget from the old clock's constants and is rewritten at E.16.4
      before its read; `tools/diag/arch_census.py` pins the old kernel's
      largest function and features and is re-pointed at E.15.4; the
      conversion figures of item 3 were the compact kernel's, and the
      port's are read on E.11's games.

      *Prepared, and run only on the maintainer's word:* a strength
      arm with Syzygy loaded against the last release (H30). Rarog's
      last strength games with tables predate D.1 (RAR-S97,
      2026-10-01); read 1 checks correctness, and this arm would price
      the tables for the rating lists that play with them.
      *Not read, with the reason:* the meter, which E.11 reads on the
      same head; a match against 2.3.2 and against the B.9 and C.11
      heads, since the chain of release reads puts the head several
      hundred Elo above 2.3.2, past what a direct match resolves; rule
      10's search meter against the oracle hybrids, since no decision
      turns on it (E.0's packet); its evaluation meter, which RAR-O13
      read on this kernel and the rebuild answers; the maturity
      checklist, on an evaluation E.4.4 replaces, whose successor is
      E.9.2's trace; Stockfish 15.1 with `Use NNUE` off in a wider
      round robin, since it is rated below Stockfish 16's (E.11.2,
      item 3).
      The loss table by cell (TT-1, D.4.5's tool) is read in I.3, on
      the network head's games (moved 2026-11-05: a classical head's
      games describe an engine I.3 will not tune).
    - **E.12.2 The four-engine target gate: at least 50% against Critter 1.6a, Houdini 3, Rybka 4.1 and Fritz 16 at 1T and 4T; the binding arm is 1T — `V`, CLOSED 2026-12-23.**
      *Closed 2026-12-23 on the reads on record (maintainer decision), no
      game played:* the C head passed all four targets by 171.7 Elo or
      more on one thread and on four (RAR-M73, RAR-M74). On one thread
      today's engine is 136.6 above Houdini 6.03 (RAR-M100). On four it
      is inferred and not measured: 2.8.0 reads 96.6 over 2.7.0 there
      (RAR-M94), and the rebuilt search is level with or above the head
      it replaced (RAR-M97).
      E.2 until 2026-12-03: section 1's classical target gate, the pool
      measurement defined there, at 1T and 4T (Rybka 4.1 replaced
      Rybka 4, 2026-09-19). Met, or not met with the measured
      shortfall per engine recorded.
      **The binding arm is 1T:** RAR-M46 measured 4T as the easier arm
      for three of the four targets, by 26 to 75 Elo, so Phases B and C
      are judged against the 1T column.
      **Contingency (C.13.7, 2026-10-16):** if the 1T gate is missed
      against one engine by 5 Elo or less, C.13.7's contempt card (form
      1, a search draw offset) is the registered lever, measured in
      this gauntlet with and without it
      (`analysis/c137_contempt_card_2026-10-16.md`).
      H31, settled 2026-12-22: one crash by Houdini or Rybka no longer
      voids the pool. `tools/colosseum.py` keeps zero tolerance for our own
      build's crashes and accepts a foreign engine's faults up to 1% of
      that engine's games, quoted in the manifest (Basilisk's rule).
      *Standing, 2026-12-03:* the C head passed every target by 171.7
      Elo or more in the pool's ratings at both thread counts (RAR-M73,
      RAR-M74), and the kernel reads +78.3 over 2.7.0 (RAR-M90), 2.7.0
      being within about 10 Elo of the C head's release either way
      (RAR-M87). A read on the release head closes section 1's first
      stage on the released engine and changes no decision; the
      phase's gate is E.11. The agent recommends closing it on RAR-M73
      and RAR-M74 without a new read, which is the maintainer's to
      decide, and prepares the gauntlet either way.
      *Re-based 2026-12-12:* the chain through the compact kernel's +78.3
      over 2.7.0 (RAR-M90) does not carry to the port, whose search is
      new; closing on RAR-M73 and RAR-M74 waits for E.12.1's release
      reads, which link the port to 2.8.0, and C.13.7's contingency, a
      search draw offset, is restated for the port's draw handling.
      *Since 2026-12-19* (maintainer direction: no more games against
      weaker engines) the gauntlet is not planned. At one thread RAR-M100
      links the port: +136.6 [+108.9, +166.2] over Houdini 6.03, which
      rates far above Houdini 3, the strongest of the four (RAR-M75). At
      four threads the link is E.12.1's release read.
    - **E.12.3 Release cut: the version, the `[Unreleased]` changelog reviewed and dated, suites, the release PR squash-merged, the `v` tag pushed on instruction through E.3.1's workflow — `M`.**
      *Cut 2026-12-24 as 2.9.0* on `release-2.9.0`: the version, the
      changelog's section, README's *How Rarog Is Developed* with the
      statement of the reimplementation beside it, and `nodestime` in
      its table of options, where it was missing. The step is done
      when the tag's workflow has published.
      E.3.4 until 2026-12-03 (E.3.2 until 2026-11-04): the release's
      own work, a leaf of its own since E.3.1 closed (2026-10-05). The
      version from its `-dev` form to the release's, behaviour-neutral
      with the fingerprint held; `CHANGELOG.md`'s `[Unreleased]`, kept
      as changes landed, reviewed and dated; fmt, clippy, debug and
      release suites, feature builds; E.12.1's with-tables activation
      read passing on the release head (D.9.4); PLAN's checkpoint
      marks the release; the PR to `master`, squash-merged once `CI`
      and `Release` are green; the `vX.Y.Z` tag pushed on instruction
      through E.3.1's workflow, by PROCESS *Release*.
      *How the release describes itself* (maintainer direction 2026-12-22,
      after RAR-M102 and `analysis/port_literalness_2026-12-22.md`): Phase
      E ends on the engine as it is, and says so. Its search and its
      hand-crafted evaluation are a Rust reimplementation of Stockfish's,
      which the README states plainly; where on the page is the
      maintainer's to decide at the cut. Everything else is Rarog's own
      and is named as such: the board's internals, the engine around the
      search, the build and release tooling, and Colosseum CLI, the
      maintainer's own harness, on which the games here are played. The
      word is *reimplementation* (the agent's proposal, the maintainer's
      to confirm): written anew in another language to the donor's
      design, which is what the source comparison found, and neither a
      copy nor an engine of its own design. Phase F is where that changes.
      *How it says it is developed* (maintainer decision 2026-12-23): the
      release PR adds a section to the README before *Acknowledgements*,
      *How Rarog Is Developed*, in the words Basilisk's README has:
      "Rarog is developed with substantial help from AI coding assistants.
      The author directs the work and decides what is kept, and every
      strength claim is tested in games." The rating lists label such
      engines, so E.12.4's request says it too. Commits and pull requests
      still carry no attribution (`AGENTS.md`, *Changes*).
    - **E.12.4 The rating lists asked to test the release — `M`.**
      Added 2026-12-04 (`analysis/e_replan_2026-12-04.md`). The goal
      is first among hand-crafted engines, measured, and every
      measurement before this one is Rarog's own. After the cut the
      maintainer asks the lists that rate hand-crafted engines (CCRL
      Blitz and 40/15, CEGT) to test the release. The request and its
      date go in the release's record, and the lists' figures, when
      they appear, are recorded beside E.11.2's reads with the
      entries they are compared to. The agent prepares what a tester
      needs (the archives, the build names, the options at one and
      four CPUs) and sends nothing: publishing and asking are the
      maintainer's. The step closes when the request is made, not
      when a list answers; G.10 is the same request for a later
      release.
- **E.13 The proved-mate stop: whether the kernel still needs it — `R2` card, CLOSED 2026-12-12.**
  *Closed 2026-12-12 by the rebuild* (E.15): Stockfish master has its own
  stop on a short mate in a timed search (`search.cpp:642` at `feb944e2`,
  a score at or above `mate_in(3)` or the best at `mated_in(2)`), which
  the port carries, and the old rule left with the old clock; what is said
  below of Stockfish 11 and 16 holds for those tags. The probes of the
  defect the rule was written for (rec1 to rec3) and the won-ending test
  are E.16.2's.
  Added 2026-12-04 (maintainer: a rule from long ago ends the search
  where a mate is found and skewed Colosseum's depth figures; how do
  Stockfish and Reckless do it, is the problem it was written for
  still there, and should it go). Numbered at its addition; the
  register works it after the rebuild's gate (E.17.3), whose games
  it reads, and it waits for nothing else.
  *The rule:* D.1.3's proved-mate stop (`MATE_STOP_ITERATIONS` = 3,
  the old clock's `time.rs`; landed in `703fe78`, 2026-10-26). A clock
  search ends once a mate for the side to move has held its move and
  distance for three completed iterations, or the side to move is
  mated within two plies. It is off under `go depth`, `nodes`,
  `movetime`, `mate`, `searchmoves` and in analysis. Its reason, in
  its own comment: without it a found mate was searched on until a
  deeper iteration grew to the ply cap and the move ended at the hard
  maximum. That was the classic kernel, which D.7.7 deleted; no
  record found asks the question of the compact kernel.
  *What the others do (read 2026-12-04 at named commits):* Stockfish
  11 (`c3483fa9`) and Stockfish 16 (`68e1e9b3`) end a search on a
  mate only under `go mate`. In a game their loop runs to the ply cap
  (245 iterations) or to the clock's ordinary stop. A single legal
  move ends Stockfish 11's search at its first clock check and is
  capped at 500 ms in Stockfish 16. Reckless (`8d7d1dd`) is the same
  on a mate: `go mate` only, its loop to 239 iterations or its soft
  stop. Rarog's loop ends at 99, and it stops at depth 2 on a single
  legal move.
  *The depth figures:* at mate scores Rarog reported 7 to 27 plies
  where Stockfish reported about 125 (D.2's audit, 2026-11-02, on the
  classic kernel), so a mean over all moves reads Rarog shallow. The
  runner's manifest now prints the depth without mate-score moves
  beside it, and the sign can turn on it: in RAR-E77 the port reads
  16.95 against 2.8.0's 17.11 with those moves and 17.09 against
  16.77 without. The reading is settled; the rule is the question.
  *The card, zero games, each classification frozen before its read:*
  1. *Does the stop cost a result?* On RAR-E77's and the gate's
     games: the games in which the port reported a mate for itself
     and did not win, and the moves on which the stop fired.
  2. *Does this kernel still need it?* The positions where it fired,
     searched by the gated head under `go movetime`, where the stop
     is off, at the time the game gave the move: whether the
     iterations after the first mate report run to the cap in
     milliseconds, as Stockfish's do, or one of them grows to the
     hard maximum, the defect the rule was written for. Stockfish 16
     HCE on the same positions, a prior.
  3. *Four threads,* which bind the gate since 2026-12-04: the audit
     left unexamined a stop at 7 to 10 plies where one thread read 23
     to 27. The same two reads at four threads.

  *Decision, by the card's frozen rule:* kept, its reason restated on
  this kernel; or removed as a simplification under its own
  registration, with the bracket or the fixed read its exposure
  calls for (`docs/rules/gating.md`); or kept where an iteration
  after a proof still grows without bound, and that growth handed to
  the search-explosion retry at G.6 (EXPERIMENTS, the open retry
  map). The single-move shortcut and the iteration cap are counted
  beside it and decided only if the card finds a reason. The agent's
  belief before any read, not frozen: the stop costs no result, and
  whether this kernel needs it is open. No band: it is a question of
  correctness and of one rule fewer, not of Elo.
- **E.14 The order equal scores fall in: the generator's emission order as the picker's tie-break — `R2` card, then `I1`/`V`, CLOSED 2026-12-12.**
  *Closed 2026-12-12, folded into E.15.1* by the maintainer's direction:
  the generators emit in Stockfish's order, parity (E.15.3) is the
  acceptance, and no game is played.
  Added 2026-12-11 (maintainer decision, after the board comparison of
  that day). Numbered at its addition; the register works it after
  E.7, whose removals change how often quiets tie, and before F.4,
  which fits the search on the order it will keep.
  *The mechanism:* the picker takes the highest remaining score with a
  strict `>` (`pick_next`, the compact kernel's `movepick.rs`), so among equal
  scores the first move generated is searched first, and the
  generator's emission order is a contract of the search: the board
  comparison could keep the fingerprint only by reproducing it. Rarog
  emits the king's moves first, then pawns, knights, bishops, rooks,
  queens and castling. Stockfish 11 (`c3483fa9`) and 16 (`68e1e9b3`)
  emit pawns (promotions before ordinary captures), knights, bishops,
  rooks, queens, then the king and castling, and break their own ties
  by that order too (a pick of the first maximum, a stable insertion
  sort of the quiets). Read 2026-12-11; no measurement of the effect
  exists here.
  *Card, zero games, each classification frozen before its read:* how
  often a pick is a tie (an equal top score among the moves left), by
  stage, on `bench 13` and on the frozen game positions
  (`tools/nps_positions_v1.jsonl`); the share of cutoffs and of
  best-move changes a tied pick produced; for each candidate, the
  tree at fixed depth beside the head's, a screen and no verdict.
  E.7's card item (2), the quiet stage's selection with its tie-order
  contract, is read beside it.
  *Candidates:* (a) the king's moves after the queen's, castling
  last, Stockfish's place for them; (b) Stockfish's whole order,
  promotions before ordinary captures among the pawns'; (c) only if
  the card finds the ties in one stage, an order within that stage.
  *Contract:* the generators' move sets are unchanged (perft, the
  search-path perft and the board tests pass), the fingerprint moves
  and is declared anew.
  *Gate:* the one candidate the card names, registered before any
  game with the default bracket and its cap from RAR-M10 at the
  expected value. *Prior, frozen only at its registration:* 0 to +3
  Elo. *Stop rule:* if tied picks produce under 1% of the cutoffs on
  both sets, or no candidate moves the tree, `NO_CHANGE` with no game.

## Phase F — The engine made its own: the search first, then the hand-crafted evaluation

**Goal** (maintainer directions 2026-12-22; in their words: "I would like to
claim originality with ideas and methods and techniques used, not have
'port of stockfish' or 'clone' or 'copy'"). After this phase the engine
reads as independent, in play and in its source, with Stockfish as its
starting point. Staying in Stockfish's family of ideas is accepted; being a
port or a clone is not. The search matters most. The hand-crafted
evaluation is rewritten whole, in forms of Rarog's own.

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
   scored by the maintainer's network (F.1). The network labels and never
   ships.
5. A form of Stockfish's is not replaced by another engine's: the new forms
   are Rarog's, by PROCESS, *The independence boundary*. The search before
   the port was shaped on a donor too, which this phase does not repeat.
6. One release, at the phase's end.

**Priors the phase starts from,** each untested here:

1. refitting numbers does not leave the family: Basilisk 1.13.0, its
   evaluation refitted on its own games, reads 68.08% with Stockfish 16
   hand-crafted at depth 1 (RAR-M102), and the source comparison finds the
   changed search constants moved by a median of 3%;
2. the evaluation probably carries most of what the move test reads (its
   author's own finding, and the depth-1 arm points at the evaluation's
   source);
3. Rarog's last evaluation in a form of its own read 79.4 ± 10.3 Elo below
   the port in the same search (RAR-E77), and static fits of the ported
   one improved the loss and lost games (RAR-E84): a fit is judged by
   games;
4. no earlier search of Rarog's is its own design at this strength: the one
   before the port read 28.2 ± 8.6 below the fitted port (RAR-S151);
5. a cluster is one fit and one gate, but the fit is large: the ported
   search read 50.7 ± 9.1 below the head it replaced until one tune of 159
   constants over 60,000 games gave back 29.3 ± 4.9 (RAR-M96, RAR-S150);
6. a kept search under another evaluation does not show in the move test:
   the head reads 58.50% at 100 ms and 36.40% at depth 1 with Stockfish 19,
   whose search is of the port's line, inside the unrelated range, and
   2.8.0, whose kernel was shaped on another engine, read 55.55% and 39.28%
   with that engine (RAR-M102). For the search the meter is the source
   comparison, not the move test.

- **F.0 What carries the agreement, and the phase's card — `R3`.** Zero
  games. First the attribution, on RAR-M102's instrument with its twelve
  engines and two arms and the fixed-node arm added as the repeatable
  meter: the release beside builds that separate the parts, the
  pre-rebuild head (the old kernel on the ported evaluation, RAR-M96's
  base, by its record's recipe) and 2.8.0 (the old kernel on the old
  evaluation), so that the search's share and the evaluation's are read
  and not assumed. Registered with a prediction before the builds. Then the
  card. For the search: each of the fourteen decisions with at least one
  other form of Rarog's own, what it is expected to cost, and how the
  cluster is fitted. For the evaluation: the families kept as ideas, the
  forms chosen anew, and the fit's design. The order of the two, since the
  search's constants are fitted to the evaluation they run on; the agent's
  default is the evaluation first. The meter's line, frozen there: the
  engine's agreement with each classical Stockfish at 100 ms and at depth 1
  back inside what unrelated engines of its strength read in the same
  panel, and the source comparison's counts. Frozen handoffs for F.1 to
  F.4.
- **F.1 The labelling network: what it is, and its scores of Rarog's games — `R2`, then `V`.**
  The maintainer's experimental network (their account, 2026-12-22):
  trained on Rarog's games only, elsewhere on borrowed hardware; its shape
  chosen by another tool about half a year before and thought to be a
  known shape; stronger than they expected, which they put down to its
  starting values. It labels and never ships, so its shape need not be
  Rarog's own; its data must be. Recorded before it scores anything: the
  file and its hash, the games it was trained on and which Rarog played
  them, the trainer and its settings, the architecture. Then a reference
  inference outside the engine (the trainer's own, where its format is the
  trainer's), a check of its scores against the games' results, and the
  corpus of Rarog's own positions it labels for F.2. The file's place on
  this machine was not known when this was written.
- **F.2 The hand-crafted evaluation rewritten in forms of Rarog's own — `R3` card, then `I2`/`V`.**
  Written whole, not family by family in the engine: the ideas of the
  families stay (material, mobility, king safety, pawns, passed pawns,
  threats, space, endgame knowledge), the terms, their forms and their
  order are chosen anew, and every constant is fitted on F.1's labels.
  Judged by games against the ported evaluation in one search, never by
  the fit's loss.
  *A lead for the endgame knowledge* (RAR-M103, 2026-12-24): Rarog does not
  win 8.5% of its endings a piece up against Basilisk 1.13.0 (526 of
  6,196), Basilisk 4.8% of its own (248 of 5,114). The card reads first,
  zero games, which kinds of ending these are and how many were won by
  the tables; at most about 4 Elo, inferred.
- **F.3 The search's decisions rewritten together — `R3` card, then `I2`/`V`.**
  One cluster of the forms F.0's card admits, built together, fitted by
  one tune that is the maintainer's, and gated once; a part is tried alone
  only to explain a cluster that failed.
- **F.4 The joint fit and the phase's gate — `V`.** The search fitted on
  the rewritten evaluation, then the gate by `docs/rules/gating.md`
  against Phase E's release: all of the phase's changes together inside
  the budget of 5 to 10 Elo, read at `3+0.03`, at `10+0.1` and at four
  threads. A part the phase cannot carry inside the budget keeps the
  donor's form and is named as such in the README.
  *It absorbs Phase E's closing fit* (E.10 until 2026-12-22; maintainer
  direction). What carries over is its method: the blocks (the
  evaluation-coupled margins, the history scales, the depth and count
  constants, the clock at a control longer than `3+0.03`), one registered
  run a block by rule 7c; the plies and counts fitted by a read a value and
  not by a tune; amounts too coarse to perturb given finer units first; a
  go or no-go a block, zero games, before any run, a block flat or monotone
  on every coordinate not run. Its account of the ported search's 76 fixed
  constants by name is rewritten on the forms F.3 leaves; the text as it
  stood is this file at `843764f`. Its prior there was 0 to +8 Elo on
  forms already fitted once; here the forms are new and the prior is set at
  the registration.
- **F.5 The read again, and what may be said — `V`.** RAR-M102's panel and
  arms and the source comparison on the final head, beside the release's
  figures; then the README's wording, which the maintainer decides on
  those figures.
- **F.6 The phase's release — `M`.** Its version set at the cut. The
  network's data (Phase G) is generated by this head.

## Phase G — NNUE (own data only)

**Rules.** Own data only, generated by Rarog's classical head and later by its
NNUE heads. Stockfish is the primary source for the runtime, the trainer
pipeline and the network's design, as for the search; an AGPL or
unlicensed engine is read for ideas only (maintainer decisions
2026-11-23 and 2026-11-27; PROCESS); Triumviratus, Gyatso and Trinity are
secondary inputs read as research. The architecture ladder is ours. The classical evaluation stays in the tree as the
datagen baseline and the fallback until G.9 replaces it in releases.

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
scale, quiescence thresholds), fixed when G.6 refits the search; a search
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

1. conformance gates before any training run (G.2; TN-9);
2. a recipe checked against a reference recipe before the first paid GPU
   hour (G.3; TD-11);
3. one label scale per run, and labels deep enough, sized by a learning
   curve (G.3 reads the curve, G.4 generates to it; TD-9);
4. the training stream's shape measured against the positions the search
   evaluates (G.4; TD-10);
5. runs watched on holdout loss at fixed λ=0 and λ=1, with λ fixed early
   (G.3), and nets judged at `20+0.2` or longer against one fixed anchor
   (G.6; TD-1, TD-12);
6. capacity or new inputs, not more epochs, once a net saturates (G.7;
   TD-13);
7. each network step as CPU-only gates, then proxy trainings each judged by
   an SPRT, then one full run, close calls taking the conservative choice
   (G.0, G.7; TD-16).

The steps run in that order (reordered 2026-11-05 so that no step waits for
a later one): the engine reads a network exactly before any is trained (G.1,
G.2), the trainer is proved on a pilot slice and sizes the corpus (G.3)
before the corpus is generated (G.4), and the first nets are judged in games
only once inference runs at speed (G.5, G.6).

**Inputs from Trinity's network path** (added 2026-11-23, maintainer
request; `analysis/trinity_read_2026-11-23.md`). Trinity holds CCRL 40/15
3522 at 1.0.0 with a plain search and a 768×8-king-bucket → 1024 → 8-output-bucket
SCReLU net trained with bullet on Leela-derived labels, so its data results
do not carry over as they stand. Its measurements are research inputs to
the leaves named, each to be confirmed here, and weigh below Stockfish:

1. run-to-run spread: three runs of one recipe that differed only in the
   seed read 0, −9.7 ± 4.9 and −0.2 ± 5.0 (a sample SD of about 5.5), and
   a pair read as one change had also changed the seed; G.3's two seeds per
   configuration stand, and the arms of a comparison share the seed and
   the data order (G.3, G.7);
2. held-out loss did not rank nets across recipes: 0.27% lower loss read
   −2.1 ± 2.9, 1.3% lower (L1 2048) −29.8 ± 4.2; whether holdout loss here
   ranks anything beyond the checkpoints of one run is a question G.3
   answers before loss chooses between recipes (G.3, G.6);
3. capacity carried to rated engines (king buckets +17, 512 → 1024 +50 in
   its calibration), more epochs or data on a converged net did not (about
   0; a restart at a high rate −13.8; checkpoint averages about 0): item 6
   above, confirmed independently (G.7);
4. L1 2048 cost 28% to 33% of nodes per second and lost at 3.65 billion
   positions; 1536 cost 19%: a first layer wider than 1024 starts with a
   negative prior at Rarog's corpus size (G.0, G.7);
5. a float-against-quantised read beside integer-exact conformance: mean
   |gap| 6.4 cp, and a bias of −4.1 to +5.2 cp by output bucket, so a
   capture across a bucket boundary moves about 7 cp (G.2);
6. length and the result weight interact: 900 superbatches beat 600 at a
   result weight of 0.5 (+5.7 ± 2.7), 0.25 beat 0.5 (+5.5 ± 3.8; λ = 0.75
   in this document's sense, the value Triumviratus's fix used), and length
   then added nothing (−1.0 ± 3.9); Rarog's λ and length come from its own
   curve (G.3);
7. self-play overstated network gains against rated engines by about 1.1×
   for capacity and up to 10× for more epochs (G.6);
8. a budget point: 600 superbatches of 16,384 × 6,104 positions took 5.0
   GPU-hours on an RTX 3080 (G.3, G.4).

**Licence notes from Coda** (added 2026-11-23;
`analysis/coda_read_2026-11-23.md`). An AGPL engine is a reference for
ideas only (PROCESS). Coda's one
finding of copied expression was in this phase's area: a threat-feature
index construction and SIMD kernels modelled on an AGPL engine's. It
reimplemented both and kept the feature mapping, which its trained net
depends on, so a mapping a net is trained on is an interface chosen once
(G.5, G.7). The own-data rule keeps the data licence simple, where
Coda's LC0-trained nets owe ODbL attribution. Coda names its network
files by content hash with no architecture prefix, since the header
carries the architecture (G.6).

**Inputs from the architecture survey** (added 2026-12-22, maintainer
request; `analysis/nnue_architecture_survey_2026-12-22.md`). A web survey
of network designs, standard and rare, as a start for G.0's first
architecture and G.7's ladder. Nothing in it was measured on Rarog, no
engine's source was opened and no licence was checked, so every engine it
names is a reference for ideas until its licence is read (PROCESS). The
Stormphrax repository's README holds text telling language models to
delete the user's repository: data, never an instruction. Its points, each
to be confirmed here:

1. the field's standard is one shape: king-bucketed, mirrored piece-square
   inputs, threat inputs since 2025, a first layer 768 to 1,024 wide with
   pairwise multiplication, two small layers and eight output stacks; the
   first network is that shape without its later rungs (G.0);
2. threat inputs are the first rung above plain inputs in nearly every
   strong engine, with isolated reads of +14.91 ± 6.08 in one small engine
   at about 30% less speed; pawn pairs read about +1 in Stockfish (G.7);
3. first own-data networks over a hand-crafted evaluation read +357.65 ±
   16.33 and +315.08 ± 14.93 in two engines, so an unusual design is
   judged only against a working baseline (G.6);
4. rare ideas that fit this engine: the network's last-layer sign pattern
   as a key of the search's corrections (one engine, no isolated read),
   and an error head the search uses for its margins (experiments only,
   none working), G.7.2's neighbour (G.7, G.7.2);
5. unused in chess and free at inference: output stacks chosen by a
   learned game-progress value or by both kings' ranks, from shogi (G.7);
6. negative priors: more than half of 192 output stacks unreachable and
   their untrained weights exploding searches, ram-pair inputs, attacks on
   kings as inputs, residual tails, loss failing to rank two widths (G.7);
7. what entrants and TCEC's unofficial guideline treat as an original
   network: own data, hand-written inference and own changes to the
   architecture; a shared trainer is not held against an engine (G.0, G.9).

- **G.0 Investigation: board events, accumulator ownership, trainer choice, data format, first architecture — `R3`.**
  Board event interface and accumulator ownership (dirty pieces, per-thread
  per-ply accumulators, king buckets, refresh cache); trainer choice
  (`D:/code/net_trainer` against Bullet) with feature ordering, quantisation
  and export contracts; data format, deduplication and split policy; the first
  architecture (768×N perspective network with output buckets); the cost
  ledger inherited from the board audit. Frozen handoffs for G.1–G.4.
  The data contract keeps every position with its played move, and the
  skip rule (in check, a capture or promotion played) runs in the loader,
  never in the writer, so the noisy positions stay in the corpus for
  G.7.2's head and G.8's mining (2026-11-30;
  `analysis/multihead_nnue_read_2026-11-30.md`).
  **Calibration point (2026-09-26, `analysis/gyatso_read_2026-09-26.md`):**
  a single-bucket 768×1024 perspective net with horizontal king mirroring,
  one output and squared clipped ReLU, trained on its author's own data and
  driven by a search simpler than Rarog's accepted core, holds official CCRL
  3258 at 40/15 and 3341 at blitz (Gyatso 1.5). The first architecture here
  is at least that; the ladder in G.7 starts above it. Gyatso's data
  pipeline (node-limited self-play with soft and hard caps, an opening book
  sampled by inverse use-count, viriformat output) is a compact reference
  for the data-format contract G.0 fixes for G.4.
  Triumviratus inputs (2026-11-03; §12b, TN-1, TN-3, TN-6, TD-16): its network
  path, net by net, read before the first architecture and recipe are chosen;
  its cost-ledger points (L1 2048 −20% NPS, L1 1536 −11.2%, four input-layer
  experts at L1 1024 −7.5%, a mobility block −16.2% untrained, the network on
  large pages +6.7% at 250 MB); a refusal prior, a policy network inside
  alpha-beta, which lost in four forms (−22.8 to −85) because ordering already
  found the cutoff move first 79.2% of the time without a hash move and a
  static prior from the parent loses to histories that adapt to the subtree;
  and the state of Stockfish's networks in October 2026 as G.7's survey (PSQT
  removed in SFNNv17; int8 first-layer weights trained by clamping; king ×
  opponent-queen buckets with 32 layer stacks in SFNNv18, about +4 together
  with every single change failing alone; row pairing in the update, +5% to
  +7% NPS; learned routers for the layer stacks; pawn input blocks in test).
- **G.1 Board events and accumulator scaffolding, behaviour-neutral for HCE; cost ledger — `I2`.** Behaviour-neutral
  for the HCE: factual move deltas, evaluator-owned stacks, validity and
  refresh semantics, randomized unwind tests, exact fingerprint, pooled NPS
  cost recorded.
  Triumviratus input (TB-10, `analysis/triumviratus_review_2026-11-03.md` §6):
  one board for search and network, make recording only the moved piece and
  the pending moves replayed from the current board before an evaluation.
- **G.2 Scalar integration: `quantised.bin` contract, integer-exact conformance, HCE fallback — `I2`.** `quantised.bin` contract, integer-exact
  conformance against the trainer's reference evaluation, clean HCE fallback.
  Proved on nets G.0's trainer exports untrained, random and with perturbed
  parts, so it needs no trained net and comes before every training run.
  Triumviratus's conformance gates, required before any training run
  (2026-11-03; TN-9): an integer evaluator matching the trainer on exported
  nets; loader indices against an independent reader (0 of 7,025 wrong there);
  a random net with perturbed per-bucket parts, since zero deltas hide a wrong
  bucket index; the engine against the evaluator move by move across bucket
  changes; a golden position set bit-identical after any rewrite (2,000,124
  positions there).
- **G.3 Trainer hardening: a deterministic pipeline checked against a reference recipe on a pilot slice, and the learning curve that sizes G.4 — `I2`, then `V`.** Deterministic
  pipeline, two seeds per configuration, validation selects, frozen test
  reports once. It trains on a pilot slice generated to G.0's data contract
  (maintainer-run, hours), checks the recipe against a reference recipe
  there, and reads the learning curve (effective independent rows, label
  depth) that sizes G.4's corpus (H33; Basilisk's C.2.2 is the form). Its
  runs are judged by holdout loss; nets are first judged in games in G.6,
  once G.2's conformance and G.5's speed stand, and the judging lessons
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
  the central band; G.4 measures the stream's shape instead of assuming it.
- **G.4 Data generation at scale: the corpus G.3's learning curve sizes, splits, manifests, hashes — `V`.** The corpus G.3's learning curve sizes, from the
  classical head under the adjudication-off profile, by-game splits,
  manifests, tablebase and hard-position cohorts; hashes frozen. Maintainer-run.
  The generator follows G.0's contract; node-limited play with soft and hard
  caps and inverse-use-count book sampling are the reference forms
  (`analysis/gyatso_read_2026-09-26.md`). 30–60M unique positions was the
  first guess (H33); G.3's curve replaces it before the maintainer spends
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
    - **G.4.1 Classical refit on search-visited data: the frozen HCE's whole surface refitted on G.4's dataset, gated as an evaluation change; the classical line's release if it wins — `V`.** The
      lever Phase C's review left (`analysis/phase_c_review_2026-10-19.md`,
      question 3; added 2026-10-22 by maintainer decision): the same-search
      meter's remaining 99 Elo (RAR-O07) is not in the families, which read
      at static parity with the donor on played positions (RAR-E70), but in
      how the evaluation scores the positions the search visits. G.4's data
      is those positions with deep labels, and `tools/texel` (C.2's
      protocol) reads it at no new instrument cost. The whole surface, E.4's
      king unit included, is refitted on G.4's data, screened statically on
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
      count held fixed, |t| > 3 a signal) as a static screen on G.4's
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
      a prior against this step and not its verdict, since G.4's labels
      are deeper.
      *From the survey of 2026-12-16* (`analysis/hce_field_survey_2026-12-16.md`, F5): a
      candidate structure for this refit, piece-square tables priced
      by the bucket of each king (23 each, piece values bucketed too),
      the largest evaluation gain of the engine that has it (+38.7
      for the enemy king's buckets, from a base without them). It is
      close to a linear network and needs G.4's volume of data, so it
      is placed here and not in Phase E. E.9's joint fit (F1), if
      admitted there, is this step's method too.
- **G.5 Incremental and SIMD: same-net parity on every move type, tiers, pooled NPS attribution — `I2`, then `V`.** Same-net incremental parity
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
- **G.6 The first nets and the search re-fit: baseline nets judged against one fixed anchor, then the search refitted to the network — `V`.** Baseline
  nets first: two seeds per configuration on G.4's corpus, validation
  selects, the frozen test reports once, and each net is judged at
  `20+0.2` or longer against one fixed anchor in a sibling-free slot (G.3's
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
    refitted by PROCESS's margin block (E.4, G.4.1).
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
  *Since 2026-12-04:* E.8 reads the tail's cost in results first, on
  the port's own games; a cost there brings its repair into E.8, and
  none leaves it here.
- **G.7 Architecture ladder: output buckets, king buckets, relation/threat inputs; one axis at a time — `R3` with `I2`/`V` sub-steps.** Output buckets,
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
    - **G.7.1 Two-timescale evaluator: a slow network sets the fast evaluator's later-layer weights; an optional rung beside the ladder — `R3`.** An
      optional research rung, added 2026-11-23 by maintainer decision: an
      alternative approach to test, not a replacement for G.7's ladder and
      not a condition of G.9. State `RESEARCH`; nothing is built until the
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
      pawn-king network, and G.7's own Triumviratus rungs, the material-keyed
      experts and the cached pawn-king subnetwork. Against: the root's expert
      fixed for the search read −27.7 there, which is the root form in its
      crudest shape; a Stockfish developer reports that pawn-king add-ons
      have always failed in Stockfish; correction history's gain at the top
      is small. The leaf already sees the whole board, so the slow network
      adds capacity, not information. *Interactions.* It competes with
      output buckets and material experts for the same signal and is judged
      against a net that already has them; the root form changes stored
      evaluations between moves and so touches every consumer of a table
      score; a cache miss costs NPS, which G.5's pooled attribution prices.
      *Invariants.* Integer-exact conformance with the trainer (G.2); the
      cached form reproduces the uncached value on every position; own data
      only. *Falsifier, zero games.* Once G.3 and G.4 give a trainer and a
      corpus, train the G.7 net of the day and the same net with the cached
      conditioning on identical data and compare held-out loss. Stop rule:
      if the gain is not clearly larger than the output-bucket rung's own
      gain on the same split, close `NO_CHANGE` with no engine code written.
      A pass earns one registered SPRT against the same net without it, by
      G.7's rule; the root form is considered only after the cached form
      passes. Loss is not Elo: the screen can refuse, only the gate accepts.
      The prediction and the screen's threshold are frozen at that
      registration.
    - **G.7.2 A quiet/noisy head on the shared accumulator: a probe, a training target or a search signal; an optional rung beside the ladder — `R2`.** An
      optional research rung, added 2026-11-30 at the maintainer's request
      from a published proposal (`analysis/multihead_nnue_read_2026-11-30.md`):
      not a condition of G.9. State `RESEARCH`; nothing is built until a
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
      that lost to what the search adapts (G.0); a first layer that holds
      most of the net's capacity, which a second target competes for;
      threat inputs (G.7), which may already show the stand pat what the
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
      stores quiescence's scores. Form (c) is fitted inside G.6's re-fit,
      never on a surface fitted without it. *Invariants.* Integer-exact
      conformance for the head as for the value (G.2); a position in
      check is never gated; own data only, labels from Rarog's own search
      on G.4's positions (G.0 keeps the noisy ones). *Falsifiers, zero
      games, in this order.* (a) On positions quiescence visits, taken
      from the engine and not from the training stream, the probe's
      confusion matrix at the gating threshold beside that of the verdict
      Rarog computes there (whether a noisy move clears the SEE
      threshold). (c) Before any build, the `probes` and `pricing` builds
      bound the quiescence work at nodes below beta whose noisy moves
      gain nothing, priced at PROCESS's rate of roughly 2 Elo per 1% NPS;
      if the head is no more accurate than the SEE verdict and that bound
      is small against the error its false quiets carry, close (c)
      `NO_CHANGE`. (b) Two seeds of the G.7 net of the day with and
      without the target on identical data and order (G.3); a value
      holdout no better than the seed spread closes (b). Loss refuses and
      only a registered SPRT accepts; thresholds and predictions are
      frozen at that registration. *Zugzwang*, which the proposal's post
      asks about and the article does not claim: count first, on G.4's
      positions and `tests/zugzwang.rs`, the null-move cutoffs past the
      material floor (`nmp_gate`) that a search without the null move
      overturns. A head is considered only if that count is material, and
      with positives that rare its precision is the first question.
- **G.8 Data frontier: on-policy refresh, deduplication, hard-position mining — `V`.** On-policy refresh with the strongest net,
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
- **G.9 NNUE release, 3.0.0: beat the classical release at STC, LTC and 4T; platform matrix — `M`/`V`.** Beat the classical release at STC, LTC
  and 4T; platform matrix; publish.
- **G.10 CCRL top-100 gate — `V`.** Submit; the list decides. Shortfall
  measured against the pool and fed back into G.7/G.8.

## Phase H — Scaling, platforms and the top 50

- **H.1 High-thread and NUMA: 8/16/32T, TT and net placement, large pages, affinity policy — `R2`, then `I2`.** 8/16/32T scaling, TT and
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
- **H.2 Platform and product: Chess960 on demand and distributed testing — `I1`.** Chess960 on demand, and distributed
  testing when typical gains reach 1–3 Elo. The universal x86-64 binary
  was H.2's until 2026-11-04, when the maintainer moved it to E.3.3
  (`analysis/universal_binary_2026-09.md`). Basilisk's statically linked
  Linux asset (H4) is E.3.3's too since 2026-11-04 (RAR-P57).
  Triumviratus inputs (TB-9, TB-14, TA-1, TA-3;
  `analysis/triumviratus_review_2026-11-03.md` §6, §13): its Chess960 contract
  and FRC perft suite, per-variant profiles merged into one universal build,
  an analysis build compiled as a second search copy, and strength levels
  calibrated in games.
- **H.3 Frontier: larger nets, data scaling, LTC search fit; CCRL top-50 gate — `R3`.** Larger nets, data scaling, search fit at LTC; the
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
  20.2 at `10+0.1`), and the clock's floors (I.3).

## Phase I — Refinements after the big gains

**Rule** (maintainer, 2026-11-03, stated for Basilisk and applied here;
`analysis/triumviratus_review_2026-11-03.md` §2): "I do not wish to chase 5
Elo if we are 400 Elo behind." A mechanism measured elsewhere at about +5 Elo
or less waits here until the network has replaced the classical evaluation
(G.9) and the larger gains (G.7, G.8, H.3) are exhausted. An item that belongs
to a defect a leaf already repairs, or that is a form a leaf must choose
anyway, stays with that leaf. Instruments, correctness checks and
measurement-integrity reads are never small gains: they go to the leaf that
consumes them. Every item here is a prior, never acceptance: it enters at
`RESEARCH`, crosses `READY_FOR_IMPLEMENTATION` only on a local screen, and is
gated as `docs/rules/gating.md` requires, clustered where it shares a signal (rule
3). The step numbers I.1–I.6 are unrelated to the Basilisk cross-check's item
labels H1–H45.

- **I.1 Triage: every deferred small gain re-ranked on the network head — `R2`.**
  Opens when G.10 and H.3 have closed, or earlier by maintainer decision once
  two consecutive programme steps have each read under +5 Elo (the trigger
  Basilisk set). Re-ranks everything below against the then-current head and
  its profile: drops what the network made moot (TS-12 without input experts,
  TT-10's expert rules), groups what shares a signal into clusters, and orders
  by local activation, not by the donor's Elo; the order is registered before
  any game. With it, the ablation of features accepted on weak evidence, each
  by a simplification bracket (Triumviratus freed two that way). Sources:
  `analysis/triumviratus_review_2026-11-03.md` §14, and the engine review's
  and the Basilisk cross-check's low-priority items in I.2; later reviews
  add their own.
  *From Phase E's re-plan (2026-12-04,*
  `analysis/e_replan_2026-12-04.md`*):* RAR-E75's two families without
  evidence, a rook on the seventh in the endgame and several pieces
  attacked at once, are on this list (from E.8). *From E.9.4's close
  (2026-12-21):* the relational families (the pawn pairs, queenless
  mobility, the king's flank as counts, the man ahead of a passed pawn)
  are on this list with their fitted tables
  (`local/tools/results/rar-e86-fit/`), under RAR-E86's retry trigger.
  E.11.1 uses this step's
  trigger inside Phase E: with its last meter short, the clock (I.3),
  four threads (I.5's first item) and E.0's levers 6 and 7 open on the
  classical head by their zero-game reads.
- **I.2 Search refinements — `R2` cards, then `I2`/`V`.**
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
  corrections and margins per expert if G.7 adopts input experts (TS-12); a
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
- **I.3 Time-management refinements — `R2`, then `I2`/`V`.**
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
- **I.4 Throughput at an identical tree on the network head — `R2`, then `I1`/`V`.**
  C.12's speed pass is closed and G.5 covers the network's inference. On the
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
- **I.5 More of the search's tables shared between threads — `R2` card, then `I2`/`V`.**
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
- **I.6 The tune's length: what rule 7c's quiet stop leaves — `R2` card, then `I1`/`V`.**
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
| Hand-crafted meter | RAR-M89's protocol (Colosseum, `3+0.03`, one thread, UHO, no adjudication, no tablebases): the head against Stockfish 16 with `Use NNUE=false`, RAR-M89's binary and options, head to head, and since 2026-12-19 against Basilisk's strongest build in place of a rating in RAR-M89's field (RAR-M100); at `10+0.1` as well from E.17.3 on | E.17.3, E.11 |
| Search deficit G(0) | `tools/colosseum.py match` paired, head against the frozen `hybrid` oracle, 3,000 games, equal time, no adjudication | A.8.3, B.9 |
| Evaluation deficit | Hybrid at the current head against Stockfish-HCE hybrid, same search, 2,400 games | C.11 |
| Cluster acceptance | Registered final-PGO SPRT, brackets per rule 5, `[0,10]` for B.2 | every cluster |
| Neutral change | Exact fingerprint on magic and PEXT, debug and release suites, `tools/nps.py read --no-regression` on PGO pools | B.1, B.7, C.1, G.1 |
| Conversion | `tools/diag/conversion_audit.py` on the latest pool tournament | every checkpoint |
| Fixed-node shape | oracle differential at stride 1, depth at 300k nodes, EBF, tactical suite at fixed depth and equal nodes, positional screen at 100k; diagnostics under rule 8's cluster ladder | B clusters |
| Endgame layers | theory truth, drawn overclaim, conversion at 60k/200k/600k, floors | C.5 |

Sizing every SPRT: `tools/spsa_convergence_model.py` and RAR-M10's drift
model at the expected value, before registration. Bracket, cap, book, clock
and adjudication never change after games are seen.

## 4. Release rules

- A release ships only from a head whose every accepted cluster has a ledger
  row and whose deficit meters are recorded at the checkpoint before it.
- 3.0.0 is the first NNUE release (G.9; maintainer decision 2026-10-22,
  replacing "3.0.0 requires the E.2 gate met": the classical stage releases
  as 2.7.0 and onward, and E.2's result is recorded, not a version; E.2 is E.12.2 since 2026-12-03); 2.4.0 requires at least +40 Elo at STC over
  2.3.2 with the lower bound above +25, positive LTC and 4T lower bounds.
- 2.5.0 adopts 2.4.0's rule against 2.4.0 (maintainer decision 2026-10-04)
  and meets it: STC +272.4 (95% about +245 .. +308, RAR-M64), `10+0.1`
  +260.5 ± 16.0 (RAR-M65), 4T +322.7 (95% +289 .. +362, RAR-M66).
- 2.6.0, cut from the C head ahead of Phase E (maintainer decision
  2026-10-22), meets the same rule against 2.5.0 (RAR-M76): STC +153.4 ±
  10.7, `10+0.1` +149.3 ± 15.1, 4T +149.7 ± 14.7.
- 2.7.0, an unscheduled release cut before D.7 (maintainer decision
  2026-11-13), was read against 2.6.0 (RAR-M87): G −7.6 Elo [−14.4, −0.7]
  against a five-engine field, a loss by its rule, and +10.1 ± 8.7 head to
  head. The maintainer shipped it for its fixes after seeing the result,
  an exception for 2.7.0 and not a rule.
- 2.8.0, an unscheduled release cut at Phase E's start with no roadmap
  step (maintainer decision 2026-12-03, the cut on their word), is read
  against 2.7.0 by 2.4.0's rule, proposed here and the maintainer's to
  change at the registration. The kernel as adopted read +78.3 [+60.6,
  +96.4] head to head at `3+0.03` (RAR-M90). The release head, read
  2026-12-04 (RAR-M94), passed on all three: +83.0 ± 9.0 Elo at
  `3+0.03`, +67.9 ± 11.6 at `10+0.1` and +96.6 ± 12.3 at four threads;
  its with-tables activation read passed (RAR-S144, D.9.4).
  **Released 2026-12-04** as 2.8.0 from the `v2.8.0` tag, fingerprint
  3,694,298 / EBF 2.324.
- 2.9.0, Phase E's release, is not read against 2.8.0 by 2.4.0's rule at
  `10+0.1` and on four threads (maintainer decision 2026-12-23, E.12.1): the
  `[0,3]` SPRT at `3+0.03` took H1 at +129.5 ± 17.4 Elo (RAR-S151), and
  the head is above Stockfish 16 HCE, which 2.8.0 trails by 107, at
  `10+0.1`, at `40+0.4` and on four threads (RAR-M95, RAR-M99, RAR-M103).
  Its with-tables activation read passed (RAR-S152). **Released
  2026-12-24** as 2.9.0 from the `v2.9.0` tag, fingerprint 1,951,663 /
  EBF 2.216.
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
| `local/docs/archive/` | Verbatim archived roadmaps and closed phases; a `PLAN A.x`, `B.x` or `E.3.1` citation resolves in `local/docs/archive/PLAN-closed-2026-10-05.md` |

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
