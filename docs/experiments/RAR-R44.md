# RAR-R44 — Two draw rules the port of Stockfish's search does not carry: the draw verdict that takes no correction, and dead material scored as a draw

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-12 (PLAN E.16.1, items 1 and 2), before the instrumented build and before any count; run by the agent.
- **Kind:** zero-game screen, node counts and move choices at one thread, deterministic. Evidence layer: draws misread, tree shape and whether a move keeps the tables' result. Not Elo.
- Disposition: open — registered 2026-12-12.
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
