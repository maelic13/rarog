# RAR-R44 — Two draw rules the port of Stockfish's search does not carry: the draw verdict that takes no correction, and dead material scored as a draw

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-12 (PLAN E.16.1, items 1 and 2), before the instrumented build and before any count; run by the agent.
- **Kind:** zero-game screen, node counts and move choices at one thread, deterministic. Evidence layer: draws misread, tree shape and whether a move keeps the tables' result. Not Elo.
- Disposition: retained — read 2026-12-12: dead material scored as a draw is restored by the frozen rule (confined; 13 positions keep the tables' result only with it, 3 only without it, p = 0.021), in the engine as `55b628b`, `bench 13` 2,817,446 / EBF 2.264; the draw verdict without a correction is kept out (8 to 7). No strength is claimed.
- **Baseline:** `search-rebuild` at `0c2e7b0`, whose engine is `2eba1da`'s, `bench 13` **2,875,125 / EBF 2.265**.
- **Research question:** does either rule, absent from Stockfish and so from the port, protect anything on the port that is worth a departure from node parity with the oracle?
- **The rules, as the old kernel had them** (`3e7e777`):
  - *V, the verdict* (D.6.15): where the evaluation's own value function returns exactly 0 (a drawn king and pawn, two knights against a bare king, a stalemated bare king), the static evaluation is 0 with no correction.
  - *D, dead material* (`Board::is_dead_material`, in the compact kernel since D.7.4): a node below the root with material neither side can mate with is a draw, scored before the table is read.
- **Arms**, one instrumented build in a detached worktree outside the tree, the two rules behind environment switches read once: **0** neither (must reproduce 2,875,125), **V**, **D**, **VD**. The build counts static evaluations at verdicts and at dead material and how far the corrected value lies from 0.
- **Reads:**
  1. *Activity:* the counters on `bench 13`'s forty positions and on the 200 game positions at depth 12 (`tools/nps_positions_v1.jsonl`).
  2. *Confinement:* the same 240 positions, a fresh process each, node count by arm. A position whose arm-0 search meets no node of the rule's domain must keep its count exactly.
  3. *Misreads:* the root's score on drawn roots of each domain the arbiter plays on: 100 drawn KPK and 100 KNNK positions and 100 of two lone minors (KN-KN, KB-KN, KB-KB), and the four wrong-bishop draws and the one-drawing-move position of D.6.15's fixtures, at depths 8, 10, 12 and 14. A misread is a score beyond ±75 search units, D.6.15's line.
  4. *Move choice:* `go nodes 100000`, about a move's budget at `3+0.03` (RAR-M96: 136,069), a fresh process a position, on the 788 endings of `tools/books/endgame_cohort_v1.epd` and on 800 positions one exchange from a domain (KP-KN, KP-KB, KNP-KN, KNP-KB, KBP-KN, KBP-KB, KNN-KP and KPP-KN, 50 won and 50 drawn each where the family has them, quiet, drawn by a fixed seed). The move keeps the tables' result or does not (Syzygy WDL with the fifty-move rule, the clock at 0).
- **Rule, frozen:** a rule is restored only if it is *confined* (read 2 clean) **and** it changes something the engine plays by: on read 4, over both sets together, more positions keep the tables' result with it than without, by an exact two-sided sign test on the discordant positions at 5%. A rule that only straightens a drawn root's displayed score (read 3) is kept out: a root in either domain is drawn whatever the score, so no result depends on it. If a rule *loses* results by the same test it is kept out and that is recorded. VD is read for interaction and decides nothing alone.
- **PRE-REGISTERED PREDICTION, frozen before the build:**
  - Arm 0 reproduces 2,875,125 (0.99).
  - At least 90% of verdict evaluations carry a correction that moves them off 0 (0.85); the mean distance is 10 to 80 search units (0.7).
  - Both rules are confined (0.9 each).
  - Misreads on arm 0 in under 5% of read 3's searches outside the five fixtures (0.6); V removes most of those in KPK and KNNK (0.8).
  - V restored by the rule: 0.12. D restored: 0.12. Basis: in D.6.15's own read the verdicts were confined to 8 of 40 bench positions and were expected to be worth about zero in games, and a draw is a draw at ±20.
- **Falsifiers:** arm 0 off the fingerprint voids the build. A position without the domain that moves means the switch is not the rule.
- **Stop rule:** one run of each read. No second cohort, no other threshold.
- **Use:** E.16.1's items 1 and 2. A restored rule would be repair case 1 of `docs/rules/gating.md`, read 2 its differential, and the oracle would get the same rule.
- **Addendum, registered 2026-12-12 after reads 1 to 4 were seen and before read 5:** reads 1 to 4 leave D passing the frozen rule (confined; 13 to 3, p = 0.021) and V not. Two tests then failed on the engine with D: `kqks_shortest_mate_is_reported_at_depth_11` and `a_mate_score_matches_the_line_it_reports`, a king and queen and a king and rook against a bare king whose mate now shows deeper than the tests' depths. No read above measures how soon a mate is found. Read 5 does, and **it can only take D out**:
  5. *Elementary mates:* 200 KQ-K and 200 KR-K positions, won, the strong side to move, quiet, drawn by seed 20261213; arms 0 and D of the same build, a fresh process each, `go nodes 3000000`; the nodes at the first exact line with a mate for the side to move, a position without one counted at the budget.
  - *Rule, frozen:* D is **withdrawn**, whatever read 4 says, if the positions where it needs more nodes outnumber those where it needs fewer by an exact two-sided sign test at 5% and the median ratio of nodes is above 1.1; or if fewer positions show a mate within 100,000 nodes by the same test. Otherwise D stands, and the two tests' depths, which are preconditions and not the contract they test, are restated in their own commit with this read as the measurement.
  - *Prediction, frozen:* D withdrawn 0.35. Median ratio 1.05, 80% band 0.85 to 1.4. Basis: two failures of nine tests in one direction, against a rule that only makes the losing of the last piece exactly a draw.
- **Result (read 2026-12-12 by the agent, after the registration commit `38336ee`, read 5 after the addendum's, `5fba70b`; one run of each read):** the build is `2eba1da` with `r44.patch` (SHA-256 `5CFF63B1…81CD3EC7`; `rarog-r44.exe`, SHA-256 `60AFA89C…92E98A12`, plain release, `rustc 1.100.1`). Arm 0 reproduces 2,875,125 / EBF 2.265, and 2,350,061 and 8,417,410 nodes on the two sets of read 2, E.15.3's totals.
  1. *Activity.*

     | Set | Verdict evaluations, positions | Moved off 0 | Mean distance, largest | Dead-material nodes, positions | Mean distance from 0, largest |
     |---|---|---|---|---|---|
     | bench, depth 13 | 86 in 3 of 40 | 86 (100%) | 33.9, 66 | 55 in 3 of 40 | 37.5, 138 |
     | game positions, depth 12 | 15,169 in 23 of 200 | 13,070 (86.2%) | 41.5, 375 | 29,845 in 29 of 200 | 32.2, 367 |

  2. *Confinement.* Clean for both: every position whose count moves met the domain on arm 0.

     | Arm | bench: nodes, moved | game positions: nodes, moved |
     |---|---|---|
     | V | 2,308,130, 2 of the 3 | 8,382,415, 13 of the 23 |
     | D | 2,362,688, 2 of the 3 | 8,490,992, 25 of the 29 |
     | VD | 2,317,339, 3 of the 4 | 8,466,457, 25 of the 33 |

  3. *Misreads* beyond ±75, four depths a root:

     | Roots | 0 | V | D | VD |
     |---|---|---|---|---|
     | KP-K, 400 searches | 0 | 3 | 0 | 0 |
     | KNN-K, 400 | 1 | 3 | 0 | 0 |
     | two lone minors, 400 | 0 | 0 | 0 | 0 |
     | wrong bishop, 16 | 2 | 3 | 2 | 3 |
     | one drawing move, 4 | 4 | 4 | 4 | 4 |

  4. *Move choice,* positions whose move keeps the tables' result, and the discordant ones as "only with the rule, only without it":

     | Set | 0 | V | D | VD |
     |---|---|---|---|---|
     | cohort, 788 | 775 | 776 (2, 1) | 776 (3, 2) | 773 (1, 3) |
     | one exchange away, 800 | 769 | 769 (6, 6) | 778 (10, 1) | 770 (6, 5) |
     | both, exact sign test | | 8 to 7, p = 1.00 | **13 to 3, p = 0.021** | 7 to 8, p = 1.00 |

  5. *Elementary mates* (`r44_mates.txt`), nodes to the first mate score:

     | Set | Median nodes, 0 and D | D later, sooner | Median ratio | Mate within 100,000 nodes, 0 and D |
     |---|---|---|---|---|
     | KQ-K, 200 | 98,341 and 90,429 | 86, 103 (p = 0.24) | 0.989 | 102 and 106 |
     | KR-K, 200 | 338,912 and 334,620 | 76, 118 (p = 0.003) | 0.916 | 39 and 43 |
     | both | | 162, 221 (p = 0.003) | 0.956 | 141 and 149 (p = 0.15) |

     One KR-K position shows no mate in 3 million nodes under D, none under 0. D is not withdrawn: mates come sooner, if anything.

- **The frozen rule, applied as written:** V is confined and changes nothing the engine plays by: kept out. D is confined and passes the test: restored.
- **What the test is worth.** It is thin, and the record should say so. Two rules were tested at 5% each, so one false pass in about ten such screens is expected; D changed the move in 246 of the 800 near positions for 11 that changed in result; and the two rules together read 7 to 8, which the rule says decides nothing but which does not look like a steady gain. What carries D beside the test is that it is true: the tables hold no decisive result in any of 9,466,010 placements of two lone minors outside the corners (`dead_truth.py`, after the read).
- **Exposure** (RAR-M96's games, `exposure.py`): 40 of 2,000 at `3+0.03` and 18 of 1,000 at `10+0.1` played on in four-man dead material; 195 and 112 ended by insufficient material; 141 and 70 reached KP-K, 1 and 1 KNN-K.
- **Implementation check:** the engine's D equals arm D (2,817,446), and the oracle with the rule written separately (`DeadMaterialDraw`) equals the engine on all 480 searches of E.15.3's four reads (8,490,992, 2,362,688, 8,400,501 and 2,696,749 nodes); with the rule off the oracle returns 8,417,410. The oracle is `local/oracle/stockfish-feb944e2-rarog-hce.patch` (SHA-256 `5A481541…6235FE81`) on Stockfish `feb944e2`, built as `sf-oracle.exe` (`7ED35B04…666286DD`); the build before the rule is kept beside it as `sf-oracle-nodead.exe`. The tests pass, 434 in release and 433 in debug, and `bench 13` is the same on the base and AVX2 builds.
- **PREDICTION CALIBRATION (appended after exposure):** arm 0 on the fingerprint (0.99): held. At least 90% of verdicts moved (0.85): missed, 86.2% over both sets. Mean distance 10 to 80 (0.7): held. Both confined (0.9 each): held. Misreads under 5% outside the fixtures (0.6): held, 1 of 1,200. V removes most of those in KP-K and KNN-K (0.8): missed, there was one to remove and V had six. Read 5: D withdrawn (0.35): not; the median ratio 0.956 against 1.05 [0.85, 1.4], inside, on the other side of 1. V restored (0.12): not. **D restored (0.12): observed,** the outcome given one chance in eight; the basis spoke of draws scored at ±20, and the correction took dead material as far as 367.
- **Limits:** one node budget, one thread, no tables loaded in the engine, positions of three to six men. The node's cost of the test is unmeasured.
- **Retry trigger:** V, if a later evaluation makes more endings an exact verdict (E.8, item 4), on the moves that keep the result and not on the score. D: none.
- **Artifacts:** `local/analysis/artifacts/e161-2026-12-12/` (`make_patch.py`, `r44.patch`, `r44_read.py`, `r44_read.txt`, `r44_raw.json`, `r44_mates.py`, `r44_mates.json`, `dead_truth.txt`, `exposure.txt`).
