# Cross-engine review of Rarog, Basilisk, and Manta

## Maintainer handoff

Before resuming roadmap work, read this review and present the maintainer with
the suggestions that fit the current branch, the cheapest useful check for
each, and the decision each check would support. Ask which suggestions, if any,
to schedule. Record that decision in the owning PLAN before starting any
adopted item. Use each engine's existing donor restrictions, verification
rules, and maintainer-run measurement process.

## Reviewed development state

| Engine | Snapshot | Work in progress |
|---|---|---|
| Rarog | [`7b46079` on e4-rebuild][rarog-plan] | E.4.4.4 has a fitted margin block. The extensions-reach candidate was reverted after RAR-S147. RAR-R43 informs the maintainer's open decision on the decided-ending stall and the bake before E.4.4.5. |
| Basilisk | [`22bfa15` on c9-freeze-classical][basilisk-plan] | The rebuilt HCE and the subsequent joint search fit are in the baseline. C.9 owns the classical freeze and this branch records C.10.3's cleanup inventory. |
| Manta | [`e564c17` on c0-search-programme-research][manta-plan] | Phase B has landed. The Stockfish 11-form evaluator, its output scale, and its throughput pass are frozen for C.0. C.0 awaits approval for search deficit research. Own-data evaluation fitting is in Phase D. |

This review uses recorded experiments and source contracts. Workload identities
were checked against the three Git trees. Timings and game results below come
from their original ledgers.

## Board measurements and their meaning

Manta's A.5.3 seven-engine `cross-engine-board-v3` session used an idle Ryzen 9
5950X and a 512-position corpus. Manta and Basilisk track the same corpus. The
timed units below are individual queries, in ns per operation. [A.5.3 record][manta-board-study] · [Board contract][manta-board-contract] · [Basilisk adapter contract][basilisk-board-contract]

| Operation | Manta (Zig) | Basilisk (C++) | Rarog (Rust) |
|---|---:|---:|---:|
| Capture SEE at threshold 0 | **10.25** | 10.47 | 13.89 |
| TT-move validation | **4.43** | 4.87 | — |
| Gives check | **2.83** | 6.56 | 8.01 |

Manta's capture SEE improved from 30.70 to 10.25 ns/op in Zig. Quiet SEE went
from 33.79 to 15.17 ns/op, TT validation from 6.95 to 4.43 ns/op, and
make/unmake from 17.20 to 15.09 ns/op. The rewrite shrank `PositionState` to
72 bytes, made pin and check information lazy, and refactored pin-aware SEE.
It fixed king ordering in SEE and kept the legality assertion off the
ReleaseFast path. Compressed PEXT+PDEP was measured at +0.08% and the plain
64-bit PEXT tables stayed. On the frozen real-search board trace, SEE's
marginal cost fell from 28.81 to 9.22 ns per source node. Total board replay
fell from 78.46 to 57.53 ns per source node (26.7%). MAN-B01 recorded a
**2.94%** whole-engine PGO throughput gain on the 200-position game cohort
(95% CI 2.64%–3.23%). [Manta Phase A history][manta-history] · [Board study][manta-board-study]

The 0.22 ns capture SEE difference between Manta and Basilisk is a weak
reason to change Basilisk's SEE. The larger gives-check difference is a
better investigation target. In a microbenchmark, repeated queries can reuse
check information. In the engine, setup, lazy fills and any extra work in
`makeMove` must be charged to their callers. Basilisk's BAS-P32 already
showed how the ranking changes when check hints are charged to make/unmake.
Its board rewrite improved pooled NPS by **3.21%** with an identical trace.
Rarog kept separate exact SEE and unmake changes worth **+0.51%** and
**+0.58%** pooled NPS under its own search. [Basilisk BAS-P32][basilisk-p32] · [Basilisk BAS-P30][basilisk-p30] · [Rarog board record][rarog-board]

### Board suggestions for Basilisk and Rarog

| Recipient | Candidate | Cheapest check before a port |
|---|---|---|
| Basilisk | Measure a lazy or shared check-information cache where the picker, legality checks or evaluation ask for the same answer. The current capture SEE is already close to Manta's in the shared session. | Count first fills and subsequent queries on a search trace. Time the check query **and** the affected make/unmake path with both warm and first-touch reads. Basilisk previously measured an eager enemy attack map and hinted make as losses. Keep those rejected forms off unless the conditions change. |
| Rarog | Find where the extra capture SEE and gives-check cost comes from. Start with repeated legality or pin lookups and ray checks. Rarog already restores derived keys on unmake and its search can supply a check hint to make. | Replay the frozen board stream first. Charge the producer of a check hint, then measure which consumers reuse it. Check the existing SEE oracle, discovered checks, en passant, and promotions before any pooled comparison. The earlier aligned-slider SEE proposal was dropped in Rarog. |
| Both | Screen reuse of the pins or king blockers already available to legality and evaluation. On the HCE side, measure a second king-shelter cache slot only if the existing single slot per side is thrashing. | Count repeated work and misses before changing layout. Check cache purity with warm and cold state, different king squares and castling rights, and exact evaluator outputs. Preserve allocation and state-size contracts. Require exact deterministic qualification and pooled measurements for a speed claim. |

## Other transfers worth proposing

| Priority | Transfer | Decision and scope |
|---|---|---|
| First | Common current-head throughput read | All three use the same 40 ordered bench positions and identify the same Colosseum CLI 0.5.0 executable. Rarog and Manta already share an identical 200-position JSONL. Add that as a second Basilisk cohort and retain its independent 1,000-position set for continuity. Share file/provenance validation and result schema before replacing any working wrapper. Report elapsed search time, completed depth, best move and reconciled work counts. Match host, core, ISA tier, PGO recipe per engine, hash and threads. Capture whether a node cap reports actual work or the last completed iteration. [Manta reader][manta-nps] · [Basilisk cohort reader][basilisk-cohort] · [Rarog node-budget note][rarog-process] |
| First | Rarog and Basilisk to Manta C.0 | Use Rarog's reciprocal search/evaluation oracle **as a diagnostic design** and Basilisk's node attribution to separate search decisions, board/eval work, and table traffic. Compare donor and current search on the same frozen HCE with score-scale checks and both equal-work and equal-clock diagnostics. Count quiets scored, delivered, searched and pruned before borrowing a quiet-stage policy. [Rarog oracle notes][rarog-oracle] · [Basilisk BAS-P69][basilisk-p69] |
| Next | Basilisk endgame and fitting checks to Manta, and to Rarog where the existing bracket lacks coverage | Start with the tablebase-labelled multi-budget bracket, per-position verdicts, and conversion regressions. Manta already audits conversion throws in game PGNs. The bracket covers rare endings by design. Take Basilisk's opening-start split, one-time held-out test claim, and explicit decision to discard a refit that improves static loss and fails to earn a game gate. BAS-E71 is the precedent (0.057% lower validation loss, −0.5 ± 1.9 Elo at 40,000 games). Apply it when the recipient's fit is due. [Basilisk endgame bracket][basilisk-endgame] · [Texel handbook][basilisk-texel] · [BAS-E71][basilisk-e71] |
| Later | TT layout and shared correction histories as Manta candidates | Price Basilisk's 32-byte three-entry cluster against Manta's four-entry layout with equal Hash memory and correct replacement, key and parallel semantics. In the scheduled SMP work, use Rarog's separate 1T and 4T evidence as an experiment design. Its shared pawn and non-pawn correction tables passed at 4T, saved about 12.6 MB per helper, and cost 0.37% 1T NPS. Use recipient counters and tuning. [Basilisk TT][basilisk-tt] · [Manta TT][manta-tt] · [Rarog RAR-S141 and RAR-P68][rarog-experiments] |
| Small documentation and tooling fixes | Borrow concise live orientation and explicit gate rulings | A short `plan_leaf` view would help Basilisk surface the active register without opening the whole PLAN. Basilisk's recorded endgame veto and maintainer ruling are a useful format for all three. Before Manta C.0, reconcile the legacy production references in `SEARCH_COVERAGE.md` with the Phase B checkpoint. For fresh Manta board traces, resolve the replay runner's default fingerprint (16,195,477) against the current 23,533,118. Retain the old trace as a labelled historical workload. [Rarog plan reader][rarog-plan-reader] · [BAS-E65][basilisk-e65] · [Manta coverage][manta-search-coverage] · [Manta replay runner][manta-replay] |

## Implications for language and design

The largest measured moves are implementation changes within one language.
Manta's board rewrite and Basilisk's exact board pass both show that. The
eval passes tell the same story. Basilisk's C++ material cache and proved
endgame shortcut gained 2.34% on pooled bench. Manta's Zig Phase B throughput
bundle gained **5.49% on bench** and **3.82% on the 200-position cohort** at
the same 23,533,118 fingerprint, with no reported best-move, depth or node
mismatches across 3,200 position reads. Rarog's incremental piece-square sum
paid on its bench, while Manta screened out its own incremental versions
because of their transition cost. A recipient's call mix can reverse the
decision even when the algorithm is sound. [Basilisk BAS-P64][basilisk-p64] · [Manta MAN-E23][manta-e23] · [Rarog RAR-P76][rarog-experiments]

Manta's B.2.1 cohort session illustrates the distinction between node cost and
useful search. The pre-B.2 Manta build measured 495.9 ns/node and mean depth
12.02, Basilisk 1.11.0 measured 551.5 ns/node and depth 16.53, and Rarog 2.8.0
measured 576.9 ns/node and depth 16.14. Stockfish 16 HCE measured 322.6 ns/node
and depth 16.36. These are historical binaries on a shared workload, with
different search logic and stopping behavior. The result supports a practical
lead for Manta's implementation on selected board queries. A language-only
estimate would need equivalent algorithms, cache placement and measured work
under matched build settings. [Manta Phase B history][manta-history] · [B.2.1 archived profile][manta-profile]

[rarog-plan]: https://github.com/maelic13/rarog/blob/7b46079e58e10b6a7d4a4cc1c385ae4a9266d10e/docs/PLAN.md
[rarog-experiments]: https://github.com/maelic13/rarog/blob/7b46079e58e10b6a7d4a4cc1c385ae4a9266d10e/docs/EXPERIMENTS.md
[rarog-process]: https://github.com/maelic13/rarog/blob/23b60bccb7f7a7272fcc4d381d3b2b75101d1a52/docs/PROCESS.md#L409
[rarog-board]: https://github.com/maelic13/rarog/commit/f474222
[rarog-oracle]: https://github.com/maelic13/rarog/blob/7b46079e58e10b6a7d4a4cc1c385ae4a9266d10e/tools/donor-eval/README.md
[rarog-plan-reader]: https://github.com/maelic13/rarog/blob/23b60bccb7f7a7272fcc4d381d3b2b75101d1a52/tools/diag/plan_leaf.py
[basilisk-plan]: https://github.com/maelic13/basilisk/blob/22bfa15fd28f77db8b46c76160350859ef5b5655/docs/PLAN.md
[basilisk-board-contract]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/tools/board_compare/CONTRACT.md
[basilisk-p30]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/docs/experiments/BAS-P30.md
[basilisk-p32]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/docs/experiments/BAS-P32.md
[basilisk-p64]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/docs/experiments/BAS-P64.md
[basilisk-p69]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/docs/experiments/BAS-P69.md
[basilisk-e65]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/docs/experiments/BAS-E65.md
[basilisk-e71]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/docs/experiments/BAS-E71.md
[basilisk-endgame]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/tools/diag/endgame_budget_bracket.py
[basilisk-cohort]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/tools/cohort_read.py
[basilisk-texel]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/tools/texel/HANDBOOK.md
[basilisk-tt]: https://github.com/maelic13/basilisk/blob/4720b51ea37c80bef3a5fcde58c2c0275fc8c29e/src/tt.h
[manta-plan]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/docs/PLAN.md
[manta-history]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/docs/HISTORY.md
[manta-board-study]: https://github.com/maelic13/manta/blob/1c4496584f9831bc450c3d955d0d7da0e16a49ab/docs/PLAN.md
[manta-board-contract]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/docs/BOARD_BENCHMARK.md
[manta-e23]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/docs/experiments/MAN-E23.md
[manta-nps]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/tools/nps_read.py
[manta-tt]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/src/search/tt.zig
[manta-search-coverage]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/docs/SEARCH_COVERAGE.md
[manta-replay]: https://github.com/maelic13/manta/blob/e564c17c0779042f50fbfce81e543e8ec79c361a/tools/diag/board_replay_run.py
[manta-profile]: https://github.com/maelic13/manta/blob/c7f3cef/analysis/b2_1_eval_speed_profile.md
