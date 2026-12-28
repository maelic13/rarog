# Rarog history

⚠ **THIS FILE IS HISTORY. It does not tell you what to do next.** Read
`GUIDE.md` for the current step and `PLAN.md` for what it involves.

## Numbering, and how to resolve an old reference

Three retired numbering schemes exist in the ledger, the analyses and source comments.
None of them is the current roadmap's, which uses lettered phases (`A.2.1`).

| Scheme | Where it appears | Resolve it in |
|---|---|---|
| Legacy Rarog phases 7–14 (`7.0b`, `8.2(a)`, `9.0a`, `10.3 speed pass`, `11.x`–`14`) | older source comments and tool prose, the oldest ledger rows, releases up to 2.3.1 | docs/archive/GUIDE-legacy-2026-07-29.md (the tracker) and docs/archive/PLAN-legacy-2026-07-29.md (§S6, rationale per item), both verbatim from the 2.3.1 release commit `a5fd288` |
| Phase 4 roadmap before the 2026-09-04 renumbering (`4.9b`) | ledger rows and analyses written 2026-08-11…2026-09-03 | docs/archive/GUIDE-phase4-tracker-2026-08-21.md; its old numbers map to the renumbered ones in section 13 of the archived Phase-4 PLAN |
| Phase 4 roadmap after the renumbering (`4.5`, `4.9a.4`, `4.11b.19`), Phases 5–9 | `EXPERIMENTS.md`, `analysis/*.md`, commits up to the 2026-09-09 archive | docs/archive/PLAN-phase4-2026-09-09.md and docs/archive/GUIDE-phase4-2026-09-09.md; the retired-to-current map is the number map below |
| Current roadmap (`A`–`E`, `E2`, `F`–`H`) | `PLAN.md`, `GUIDE.md`, ledger rows from RAR-M45 on | `PLAN.md` |

## The Phase-4 line, 2026-08-11 to 2026-09-09: what it established

The archived roadmap ran from the 2.3.2 release to the 2026-09-09 rewrite. Its
durable results, each with its ledger row:

| Result | Evidence |
|---|---|
| Search deficit against Stockfish's search with Rarog's evaluation: **250.8 ± 13.1 Elo** equal time, 355 equal nodes; LMR plus shallow pruning explain 272 ± 18 of it | `analysis/ablation_results.md`, RAR-S55…S70 |
| Evaluation deficit against Stockfish's classical HCE with the same search: **about 329 Elo** | RAR-O02 |
| Accepted strength: ProbCut move filter +15.56 ± 10.02; root LMR relief +2.33 ± 1.85; complete HCE refit +22.04 ± 7.51; TB-corrected labels +6.73 ± 3.82; hce-v3 refit +11.81 ± 5.33; board cluster with the SEE repair +12.12 ± 10.17 | RAR-S57/S58, RAR-S70, RAR-E06, RAR-E08, RAR-E12, RAR-E15 |
| Rejected or null: interior LMR contract changes, quiet SEE prune, the SearchCore rewrite (−9.76 ± 17.70, stopped), broad selectivity SPSA declined | 4.5, 4.6 dispositions in the archive |
| Board: SEE king legality, created pins and recapture promotions repaired against 41 external fixtures; fused relocation +17.5% make/unmake; caller-owned move-list delivery +2.48% NPS; generation constant-factor candidates measured −0.55% in search and reverted | RAR-M25…M44 |
| Endgame instruments: truth, drawn-overclaim, conversion, floors, occurrence and ranking tools with cohort digests and guard self-tests; registered family order v2; KBN-K conversion 19.4% → 96.9% from the mate drive | 4.9a, 4.10, 4.11 in the archive |
| Instruments: paired matched ablation against the frozen `hybrid` oracle; pooled-PGO NPS with null pairs; cross-engine board benchmark with harness parity; counter-unit discipline | `analysis/ablation_design.md`, `analysis/phase4_counter_spec.md`, `tools/nps_multibuild.ps1` |
| Fingerprint at the rewrite: `bench 13` **7,601,220 / EBF 2.474** | GUIDE checkpoint |

What it did not do, and why the roadmap was rewritten: it was about to spend
twenty-three frontier-research leaves on endgame recognisers worth ten to
thirty Elo while the measured search deficit had one candidate leaf; the
maintainer's assumption that endgames were the last missing evaluation piece
was contradicted by the 329-Elo same-search evaluation gap and by the
110–220-Elo pool deficit to the strongest HCE-era engines.

## Number map: retired leaves that continue in the current roadmap

Every identifier from the archived roadmap is retired. Where a retired open
leaf continues here, this is the mapping; everything else is history.

| Retired | Continues as | Note |
|---|---|---|
| 4.12 (20 endgame functions) | C.5 (8 leaves) | rescoped from function coverage to conversion and generic scaling |
| 4.13, 4.14 (labels, refit cycles) | C.2, C.8 | inside the evaluation programme |
| 4.13a (HCE audit) | C.0 | |
| 4.15, 4.15a–c, 4.16, 4.18 (search audits, SPSA, cleanup) | B.0–B.9 | replaced by the search programme |
| 4.17 (time management) | D.1 | |
| 4.19, 4.20 (checkpoint, release) | E.1–E.3 | |
| A.3.4, A.5, A.6, A.7 (before 2026-09-10) | A.9, A.8, A.5, A.6 | Phase A reordered so the numbering matches execution: improvements, instrument and analysis, then the version bump, then baselines on the bumped binary, then the release. Only open leaves moved; A.1-A.3 keep their numbers |
| 4.21 (universal binary) | G.2 | investigated under A.4 and deferred 2026-09-10 as optional; `analysis/universal_binary_2026-09.md` holds the design and the revival triggers |
| Phase 5, 6, 7 (NNUE runway, baseline, frontier) | F | |
| Phase 8 (scaling) | G | |
| Phase 9 (classical fallback) | dropped | the classical evaluation stays as datagen baseline and fallback by construction |
| D.4 (tablebase policy, numbered so until 2026-11-01) | D.7, then D.9 | renumbered when D.4, D.5 and D.6 were added from `analysis/engine_review_2026-11-01.md`, and again on 2026-11-03 (next row); a record from before 2026-11-01 that names D.4 means the tablebase leaf |
| E.3.2 (the 2.7.0 release cut, numbered so until 2026-11-04) | E.3.4 | renumbered when E.3.2 (build names) and E.3.3 (the universal binary, from G.2) were placed before the cut (maintainer decision 2026-11-04); `analysis/basilisk_crosscheck_2026-11-02.md` keeps the old number |
| D.6.11, D.6.12, D.6.14, D.6.18, D.6.19 (open strength candidates until 2026-11-05) | E.4 (its refit list), G.2, H.2, H.2, H.2 | moved 2026-11-05 when the roadmap was checked for order and duplicates (maintainer request): the piece-term definitions belong to the classical unit that refits them, `Hash` at any size is a product question, and the other three were ranked low by their own records, which Phase H's rule sends to H. Their numbers are retired, not reused; records before 2026-11-05 keep them |
| D.8.17 (the simplification programme's comment pass) | D.5.16 | merged 2026-11-05: both rewrote the same comments (TT-13, BOARD-10); the number is retired |
| F.2 (data generation), F.2.1 (classical refit), F.4 (scalar integration), F.3's baseline nets, as numbered until 2026-11-05 | F.4, F.4.1, F.2, F.6 | reordered 2026-11-05 so that no step waits for a later one: conformance before any training (Triumviratus TN-9), the trainer proved on a pilot slice and the corpus sized by its learning curve before the corpus is generated (H33), nets judged in games only once inference runs at speed. F.0, F.1, F.3 (narrowed to the trainer) and F.5 to F.10 keep their numbers. Records before 2026-11-05, `analysis/triumviratus_review_2026-11-03.md` and `analysis/basilisk_crosscheck_2026-11-02.md` among them, use the old F.2 and F.4 |
| D.4.5's read (the loss table by cell), and E.1's re-read of it | H.3 | 2026-11-05: D.4.5 closed as an instrument, the C head's run withdrawn before any reading (`analysis/loss_table_card_2026-11-05.md` §11); its consumer, H.3, reads it on the network head's games |
| D.4–D.9 as numbered 2026-11-01 to 2026-11-03: D.4 repairs, D.5 strength candidates, D.6 simplification, D.7 tablebase policy, D.8 Linux large pages, D.9 instruments | D.5, D.6, D.8, D.9, D.7, D.4, every sub-step number kept (D.4.19 is D.5.19, D.5.15 is D.6.15, D.6.13 is D.8.13, D.9.3 is D.4.3) | renumbered 2026-11-03 so that the numbering is the order of work (maintainer decision). The tracked documents were rewritten to the new numbers in the same commit, except this file's dated records, the archives, the records from before 2026-11-01 and `analysis/d5_item15_verdict_probe.patch` (a recipe, kept byte for byte); the old numbers also survive in commit messages, PR texts and untracked artifacts' notes |
| D.7 (large pages on Linux, numbered so from 2026-11-03 to 2026-11-13) | D.10 | renumbered 2026-11-13 (maintainer decision) when the search-shape step took D.7, so that it runs before the simplification programme; a record from those dates that names D.7 means large pages |
| E.3.0 (the originality disclosure, numbered so from 2026-10-23 to 2026-11-13) | D.11 | moved 2026-11-13 (maintainer decision) into Phase D as its last leaf; `analysis/originality_review_2.6.0_2026-10-22.md`, `analysis/pst_orientation_2026-10-23.md` and `analysis/triumviratus_review_2026-11-03.md` keep the old number |
| D.7.7 (the gate), D.7.8 (the problem review), D.7.9 (adoption), D.7.10 (Stockfish's form), as numbered from 2026-11-13 to 2026-11-19 | D.7.13; D.7.8's repairs and the review of D.6 after D.7; D.7.14, the classic kernel's deletion being D.7.7; D.7.15 | renumbered 2026-11-19 (maintainer decisions on `analysis/d7_audit_2026-11-19.md`) so that D.7's open steps run in ascending order: the deletion, the audit's repairs, clock use, the pre-fit read, the finishing fit, the score's calibration, the gate, adoption, the fallback; records written before that date keep the old numbers |
| D.6.28 (clock use) | D.7.9 | moved 2026-11-19 with its text (maintainer decision): a time manager changed after the fit would move the fit's baseline, and its constants join the fit's surface |
| D.7.8.7 (correction tables shared between threads) | D.13 | moved 2026-11-20 with its card (maintainer decision): thread work that leaves one thread's play unchanged, built after D.7; the number is retired |
| E.1 (the attribution checkpoint), E.2 (the four-engine target gate), E.3.4 (the release cut), as numbered until 2026-12-03 | E.12.1, E.12.2, E.12.3 | renumbered 2026-12-03 (maintainer direction: Phase E's largest expected gains first, and the phase done whole before its release) when the phase's release was placed at its end; E.12.1 was rewritten as the release's checkpoint, each read with its use, and E.3 closed as the release machinery. For some hours of that day, on the branch only, they were E.6.1 to E.6.3, a release after the rebuild's gate; no step is numbered E.6. A record written before that date keeps the old number |
| E.4.1 (the tuner before any fit), E.4.2 (endgame knowledge), E.4.5 (the fitting method), E.5 (the kernel's mechanisms priced), as numbered until 2026-12-03 | E.9.2, E.8, E.9.1, E.7 | renumbered 2026-12-03 into Phase E's order of work, by expected gain after the rebuild; E.4.2's Syzygy screen and its scale candidates run in E.4.4.4 (E.4.4.3 until 2026-12-04); `analysis/d21_review_2026-12-01.md` names E.5 and RAR-E75 names E.4.2 |
| E.4.3 (the king-danger index rebuilt in the donor's structure) | E.4.4.1 | folded 2026-12-03 on E.4.0's decision (2026-11-24): the port carries the donor's attack maps and danger index, and EVAL-13's regulariser is a candidate in E.9.3; its text is `docs/PLAN.md` at `f7ee461`; the number is retired |
| E.4.4.2 (the port's cost and its tree), E.4.4.3 (the sweep and the tune), E.4.4.4 (the gate), as numbered until 2026-12-04 | E.4.4.3, E.4.4.4, E.4.4.5 | renumbered 2026-12-04 on E.4.4.0's packet (`analysis/e440_port_definition_2026-12-04.md`; the maintainer's instruction for that session allowed E.4's re-ordering and re-numbering): the switch of the kernel to the port became its own leaf, E.4.4.2, after the port built beside the present evaluation (E.4.4.1), and E.4.4.0 records the research that defined both; none of the three renumbered leaves had started; RAR-E75 names E.4.4.3's sweep, and a record written before that date keeps the old number |
| E.11 (the hand-crafted gate, a leaf until 2026-12-04) | E.11.2 | 2026-12-04, Phase E's re-plan (`analysis/e_replan_2026-12-04.md`; the maintainer's directions of that day allowed every open step's re-ordering and re-numbering): E.11 keeps its number as the step and has two leaves, E.11.1, a last meter that can still open work, and E.11.2, the gate. E.6 (E.6.1 and E.6.2, the port's evaluation at the donor's cost) and E.12.4 (the rating lists asked to test the release) are new; E.6 is the number the row for E.1 to E.3.4 says no step held. No other open number changed. Work that moved between steps that stay: E.4.4.4's tune of the scale and the family scales to E.9.4, its endgame candidates to E.8 and E.9.4, E.7's refit to E.10, RAR-E75's two families without evidence from E.8 to H.1's list. A record written before that date that names E.11 means the gate. E.13 (the proved-mate stop's card) was added later the same day on the maintainer's direction: the phase's next unused number, worked after E.4.4.5 by the register's order |
| E.9.4 (the evaluation's constants tuned by games, numbered so from 2026-12-03 to 2026-12-06) | E.9.5 | renumbered 2026-12-06 (maintainer decision) when the relational forms took E.9.4, so that every static fit precedes the tune by games; a record from those dates that names E.9.4 means E.9.5 |
| E.4.4.4 (the paired run, the sweep and the tune), E.7 (the kernel's mechanisms priced), E.13 (the proved-mate stop), E.14 (the generator's order as the picker's tie-break), closed 2026-12-12 | E.16.6 and E.17; E.16.7; E.16.2; E.15.1 | 2026-12-12, Phase E re-planned around the search's rebuild (E.15; the maintainer's direction of that day allowed every remaining step to be rebuilt, re-ordered and re-numbered, nothing useful dropped): the four closed with the compact kernel and the old clock, their numbers retired. E.4.4.4's fit (RAR-S145's theta, RAR-S146) was the kernel's and is not baked, its stall (RAR-R42, RAR-R43, RAR-S147) is read again on the port at E.16.6, and its role as the unit's fit is E.17's; E.7's surviving question, the search side's node cost beside Stockfish 16's, is E.16.7's; E.13's rule left with the old clock, Stockfish master stopping a timed search on a short mate by its own rule, and its probes are E.16.2's; E.14 was folded into E.15.1 by the maintainer's direction, parity its acceptance. New the same day: E.15.7 (the tree-neutral speed pass), E.16 (E.16.1 to E.16.7, what the old search guaranteed, owed on the port) and E.17 (E.17.1 and E.17.2, the margin fit); E.15 to E.17 are worked before E.4.4.5, which since then gates the rebuilt engine whole. No open number changed. A record written before that date keeps the old meanings |
| E.4.4.5 (the gate of the rebuilt evaluation, and since 2026-12-12 of the rebuilt engine), numbered so from 2026-12-04 to 2026-12-14 | E.17.3 | 2026-12-14 (maintainer decision): E.4.4 closed with the evaluation's own work done, and the gate, which judges the fitted search with it, follows the fit it waits for; the number is retired. E.16.7's match that prices speed joined it the same day. A record written before that date that names E.4.4.5 means E.17.3 |
| Phases F (NNUE), G (scaling, platforms) and H (refinements) and every leaf in them, as lettered until 2026-12-22 | Phases G, H and I, each leaf keeping its number (F.7.2 is G.7.2, H.3 is I.3) | relettered 2026-12-22 (maintainer direction) when a new Phase F, the engine made its own, was placed before the network. A record written before that date keeps the old letter; that day's own records (RAR-M102, its card and the architecture survey) carry the new ones |
| E.19 and E.19.1 to E.19.3 (the engine made its own), numbered so for some hours of 2026-12-22 | Phase F: F.0, then F.2 and F.3, then F.5 | moved out of Phase E the same day by the maintainer's second direction: Phase E finishes on the engine as it is, an open reimplementation of Stockfish's search and hand-crafted evaluation |
| E.10 (the closing fit of the search's constant table), numbered so until 2026-12-22 | F.4, the joint fit of Phase F | absorbed 2026-12-22 (maintainer direction): Phase F rewrites the forms the fit would have tuned, so the fit follows them. E.10 is since that day the won ending's long think, a line of the old step carried from E.16.2. A dated statement of Phase E's order keeps the number it was written with |
| Phase F (the engine made its own), G (the network), H (scaling, platforms) and I (refinements), as lettered from 2026-12-22 to 2026-12-24 | Phases E2, F, G and H, each leaf keeping its number (F.2 is E2.2, G.7.2 is F.7.2, H.3 is G.3, I.1 is H.1) | relettered 2026-12-24 (maintainer direction): the phase before the network takes the name Basilisk's plan gives its own, E2, so the network is Phase F again, scaling G and refinements H, as they were until 2026-12-22. **So a record from before 2026-12-22 reads right as it stands, and one written from 2026-12-22 to 2026-12-24 is one letter ahead.** PLAN, GUIDE, PROCESS, the open retry map and the records of 2026-12-24 were rewritten; the rows above, the dated entries below and the older records were not |
| E2.1, an open step of Phase E2 from 2026-12-22 to 2026-12-25 | E2.2.2 | withdrawn 2026-12-25 on the maintainer's direction: what the rewritten evaluation's constants are fitted to is the evaluation's card's to choose, from Rarog's own games alone |
| F.3 (trainer hardening), F.4 (data generation), F.4.1 (the classical refit) and F.5 (incremental and SIMD), as numbered from 2026-11-05 to 2026-12-27 | F.4, F.5, F.5.1, F.3 | renumbered 2026-12-27 (maintainer decision): inference at speed comes directly after the scalar network, since it needs no trained network and runs while the pilot's data is generated. F.0 to F.2 and F.6 to F.10 keep their numbers. A record written before that day keeps the old numbers, RAR-M102 among them; F.0's card and RAR-M107, written that day, carry the new ones |

## Completed current-roadmap work (dated records; PLAN owns IDs)

- **2026-12-28 — F.3.1 closed: the network's evaluation is fast on x64.**
  Its sums are kept from move to move, its output is summed in code the
  compiler turns into vector instructions, and every build can check itself
  against the evaluation from nothing. It closed in safe code alone; one
  `unsafe` block came after the close, for +5.19% of speed (`7e112b5a`,
  maintainer decision 2026-12-28, the floor now 18). The network
  engine runs at −11.37% [−11.56, −11.18] nodes a second against the
  classical one on a trained but weak network's tree; without a network the
  engine plays as before, at 1,951,663 (RAR-P88). F.3 stays open for the ARM
  tier, F.3.2, which waits for the maintainer's ARM machines. Zero games.

- **2026-12-28 — F.2 closed: the engine evaluates with a network, from a
  file or inside the build.** One hidden layer in exact integers, held to a
  Python reference on four small networks and to the trainer's own file;
  the trainer is a crate of Rarog's own on Bullet, pinned at `ba82af5b`.
  Without a network the classical evaluation plays, at the unchanged
  fingerprint 1,951,663. The first form cost the classical build 1.14% of
  speed; an oversized stack frame was found and removed the same night; the final
  build reads −0.41% [−0.83, +0.02], a pass by the registered rule and no
  proof of no cost (RAR-P88). No network ships yet, and how a release holds
  one waits for the maintainer. Zero games.

- **2026-12-28 — F.1 closed: the make hands back the men it moved and took,
  and each thread's evaluator keeps them.** The network's accumulators will
  be brought up to date from that record; until there is a network the
  classical evaluation plays, at the unchanged fingerprint 1,951,663. The
  first form read the board after the make and lost 0.83% of speed, a
  compact one 0.69%; the kept form reads −0.18% [−0.52, +0.15] against the
  engine before it (RAR-P87). Zero games.

- **2026-12-27 — F.0 closed: the network's card.**
  `analysis/f0_network_card_2026-12-27.md`, zero games, attacked by an
  independent reviewer before it was frozen. It fixes how a move reaches the
  network and who owns the accumulators, the trainer (Bullet as a pinned
  library in a crate of Rarog's own), the data (whole games packed in
  viriformat) and the first architecture: 768 mirrored inputs, 1,024 for
  each perspective, eight outputs. It found that under a node limit the
  search reports from the interrupted iteration, 621 of 1,000 searches of
  2.9.0 ending on a window's bound (RAR-M107), so labels need a soft node
  limit first. The maintainer answered its questions the same day, and the
  fast inference step moved before the trainer's.

- **2026-12-27 — Phase E2 closed with the engine unchanged; its text left
  PLAN.** The maintainer closed the phase after its last candidate, the
  cheaper combiner of RAR-E107, was stopped level. No change gained at a
  registered gate, so the evaluation and the search are the release's and
  nothing was released; the search's tune, the joint fit, the read of the
  agreement and the release were not run. The engine's one addition is the
  search recorder, a feature the normal build leaves out; the head is
  2.9.0's engine as `2.10.0-dev` at fingerprint 1,951,663. What the phase
  found: no read made without games chose a candidate that gained
  (RAR-E103), and what a combiner over the evaluation's terms knows is
  worth strength that its cost a node takes back (RAR-E106, RAR-E107).
  Phase E2's steps, the register, the checkpoint, the holds and the order
  of work as they stood are verbatim in
  `docs/archive/PLAN-phase-E2-2026-12-27.md` under `local/` and in
  `docs/PLAN.md` at `cd332a2`. Phase F opens on a new branch.
  The closing sweep untracked and moved to `local/` 28 of 583 files (1.6 MB)
  that nothing kept names any more: 10 ledger records, 5 analyses and an arm
  patch, the surface of a tune withdrawn unrun, the four tools that read the
  search recorder's records and the move-agreement test with its positions,
  with their tests. Every one is in the sweep's parent commit, `ef4ca63`
  (`git show ef4ca63:<path>`), and EXPERIMENTS keeps every row.
  Phase E2's steps and how each closed:
  - **E2.0** What carries the agreement, and the phase's card: DONE 2026-12-24; the evaluation carries the agreement in play and the search none (RAR-M104).
  - **E2.2** The hand-crafted evaluation rewritten in forms of Rarog's own: NO_CHANGE 2026-12-27. Weights from a neutral start read −24.9 ± 7.9 (RAR-E92, E2.2.1); the card froze table families in tiers (E2.2.2) and rule 10 stopped them before one was built (E2.2.3); of the present form's improvements a step against the static fits read −34.2 ± 5.2 (RAR-E98), a scale for endings with few pawns −4.0 ± 3.1 (RAR-E102), a table of material pairs −0.2 ± 1.9 when stopped (RAR-E104), a combiner over the terms −9.1 ± 4.6 at the clock and +5.9 ± 2.9 at equal nodes (RAR-E106) and its cheaper form +0.0 ± 4.3 when stopped (RAR-E107); the gate (E2.2.4) was not run.
  - **E2.3** The search's decisions rewritten together: NO_CHANGE 2026-12-27. The card (E2.3.1) and the recorder with its pricing and records (E2.3.2) are in; the one form built from them, a measured rule for quiet moves, read −148.1 ± 15.6 (RAR-E100, E2.3.3); the tune and its gate (E2.3.4) were not run.
  - **E2.4** The joint fit and the phase's gate: CLOSED 2026-12-27, not run; what it carried is in PLAN's holds.
  - **E2.5** The read again, and what may be said: CLOSED 2026-12-27, not run; the figures are the release's (RAR-M102, RAR-M104).
  - **E2.6** The phase's release: CLOSED 2026-12-27; no release.

- **2026-12-25 — E2.2.2 closed: the evaluation's card.**
  `analysis/e222_evaluation_card_2026-12-25.md`, zero games. Three reads
  came first (RAR-E94, RAR-M106): where the present evaluation's
  prediction misses its own games' results; a ladder of table forms
  fitted from zero, which reaches the present evaluation's loss; and
  the endings a piece up that were not won, whose lead dissolved. The
  card makes a family's own form a table of states fitted from zero,
  defines the families of the first two tiers, leaves the rest as
  candidates each on a note and a test, reads every tier against
  RAR-E92's candidate, and stops the rewrite at the first tier that
  plays inside the unrelated range, where rule 8 is the maintainer's
  to apply. Two reviews changed it: the drafts' tables for pawns, the
  king, threats and pieces could not say what the port's families say.

- **2026-12-25 — E2.3.1 closed: the search's card.**
  `analysis/e231_search_card_2026-12-25.md`, zero games: the port's
  margins are to become widths of the evaluation's error measured on
  Rarog's own searches, with a level on each left to the fit;
  thirteen of the fourteen decisions get a form, ten of them in the
  seventeen parts built first, and the table is kept and named. The
  read found that nothing in the
  engine records a search decision, so the instrument (E2.3.2) comes
  before any figure, and a part's last detail is fixed in a note when
  it is built (E2.3.3). Two reviews against the source changed the
  draft: 71 findings in the first, 16 new false statements and gaps
  in the second.

- **2026-12-25 — E2.2.1 closed: independent weights in the port's form
  cost about 25 Elo; the phase's order and its line for the source set.**
  RAR-E92 fitted the port's evaluation form from a neutral start on the
  results of its own games and read −24.9 ± 7.9 Elo against 2.9.0 over
  3,000 games, on a held-out loss 1.37% lower; by RAR-M104's rule the
  engine is then inside the unrelated range at depth 1 and outside it by
  under a point at 200,000 nodes. RAR-E93, the margin block on those
  weights, was registered and withdrawn unrun. The maintainer's directions
  of the day: the evaluation's forms are built whatever the choice of
  target reads, and the source is judged as original enough not to be
  called a clone or a copy, not counted (Phase E2's rules 7 and 8). The
  agent, asked to decide the order, set the evaluation and the search to
  be built side by side and joined by E2.4's fit, on the record's four
  margin blocks after an evaluation change (+6.3 ± 2.9 Elo pooled).

- **2026-12-24 — E2.0 closed: the evaluation carries the agreement with
  Stockfish, the search none of it; the phase's card frozen.** The branch
  `e2-own-forms` opened with the version's bump to `2.10.0-dev` (`411dc14`,
  bench unmoved). RAR-M104 read the release, the pre-rebuild head (the old
  search on the ported evaluation) and 2.8.0 on RAR-M102's panel at depth 1,
  at 200,000 nodes and at 100 ms, zero games, registered with its
  prediction before any search (`aed83b8`). The old search on the ported
  evaluation agrees with Stockfish 10, 11 and 16 hand-crafted as the
  release does at fixed nodes (65.78% against 65.94%; 2.8.0 59.46%) and on
  80.81% with Stockfish 11 at depth 1, where the release reads 60.17%. The
  prediction had the search carrying the timed agreement and was refuted.
  The card, `analysis/e20_card_2026-12-24.md`, answers the maintainer's
  question of that day: the search is built a form at a time and fitted
  and judged as one cluster; the evaluation is replaced whole, after the
  fit's method is tested on the port's own form (E2.2.1). It splits E2.2
  and E2.3 into their steps, freezes the line E2.5 reads against, and
  corrects PLAN's prior 3: 2.8.0's evaluation was largely in the donor's
  design on weights of Rarog's own, not in a form of its own. The
  similarity tool's report gained `--beside`.

- **2026-12-24 — Phase E closed; its text left PLAN; the later phases
  relettered.** The maintainer closed the phase with its release: E.12.3 with
  the cut, the merge and the tag following on their word, and E.12.4, asking
  the rating lists, taken over by them with no date. PLAN went from 5,539
  lines to about 1,500. Phase E's steps, the first section, the register,
  the checkpoint, the holds and the order of work as they stood are verbatim
  in `docs/archive/PLAN-phase-E-2026-12-24.md` under `local/` and in
  `docs/PLAN.md` at `223eb5e`. The same day the maintainer renamed Phase F to
  E2, and the phases after it moved back a letter (the number map above).
  The closing sweep untracked and moved to `local/` 172 of 717 files (1.6 MB)
  that nothing kept names any more: 83 ledger records, 24 analyses, 54
  surfaces of closed tunes and 11 study tools with their tests. Every one is
  in the sweep's parent commit, `5f2b105` (`git show 5f2b105:<path>`), and
  EXPERIMENTS keeps every row. Before it the sweep's tool was repaired
  (`8175755`): it did not read a link that starts with `../`, and would have
  taken a document PLAN links to.
  Phase E's steps and how each closed:
  - **E.0** Where the remaining strength is: speed, search, evaluation and how they fit each other, against the strongest hand-crafted engines: DONE 2026-11-23.
  - **E.3** The release flow: tag-driven releases, build names and the universal binary: DONE 2026-11-04.
  - **E.4** The hand-crafted evaluation rebuilt in its donor's shape: the phase's largest lever, first in its order: CLOSED 2026-12-14; +79.4 ± 10.3 over 2.8.0, unfitted (RAR-E77).
  - **E.6** The port's evaluation at the donor's cost: the node read against Stockfish 16's, then behaviour-neutral passes: DONE 2026-12-20; +5.01% speed, with the picker's part (RAR-P83).
  - **E.7** The kernel's own mechanisms priced on the clock, under the rebuilt evaluation: CLOSED 2026-12-12.
  - **E.8** The evaluation's structure beside the port's: endgame knowledge where the port loses, and the donor's later terms: DONE 2026-12-20; one repair, bishop and knight against king; no strength.
  - **E.9** The evaluation fitted: static cycles on the port's own games, relational forms, then its constants and family scales by games: NO_CHANGE 2026-12-23; no fit moved the engine (RAR-E84, RAR-E86, RAR-E88, RAR-E90).
  - **E.10** The long think in a won ending: whether it is a defect, and its repair if it is: NO_CHANGE 2026-12-23; no win was lost to one, at `40+0.4` either (RAR-R56, RAR-M103).
  - **E.11** The hand-crafted gate: above Stockfish 16's hand-crafted evaluation and first in the field: DONE 2026-12-24; every read met (RAR-M99, RAR-M103).
  - **E.12** The classical line's release: the checkpoint, the four-engine gate, the cut and the rating lists: DONE 2026-12-24; 2.9.0; the maintainer asks the rating lists themselves.
  - **E.13** The proved-mate stop: whether the kernel still needs it: CLOSED 2026-12-12.
  - **E.14** The order equal scores fall in: the generator's emission order as the picker's tie-break: CLOSED 2026-12-12.
  - **E.15** The search rebuilt whole in Stockfish master's form: DONE 2026-12-14; unfitted, 50.7 ± 9.1 under the search it replaced (RAR-M96); the new board +17.19% speed (RAR-P80).
  - **E.16** What the old search guaranteed, owed again on the port: DONE 2026-12-14.
  - **E.17** The fit of the ported search: its margins and the amounts beside them, on Rarog's evaluation: DONE 2026-12-18; the search +29.3 ± 4.9 (RAR-S150), the clock +10.6 ± 4.8 (RAR-R53), +28.2 ± 8.6 over the engine before the rebuild (RAR-S151).
  - **E.18** Colosseum CLI 0.6.0: verified before its release, then adopted: DONE 2026-12-16; RAR-M98.

- **2026-12-24 — Rarog 2.9.0 released, Phase E's release.** The phase's goal
  was met the same day: above Stockfish 16's hand-crafted evaluation at
  `3+0.03`, `10+0.1` and `40+0.4` on one thread and at `3+0.03` on four
  (RAR-M99, RAR-M103), and first among hand-crafted engines by the gate's
  rule, 10.0 ± 3.0 Elo over Basilisk 1.13.0 in 20,000 games. The release
  carries everything on `master` since 2.8.0, to `15c2dcd` (PR #44): the
  search, the evaluation, the clock and the board rebuilt (E.4.4, E.15 to
  E.17), the speed passes (E.6) and the Linux ARM download on musl
  (RAR-P84); `rustc 1.100.1`; fingerprint 1,951,663 / EBF 2.216. Over
  2.8.0 the SPRT read +129.5 ± 17.4 Elo at its stop (RAR-S151); no longer
  control and no four-thread match against 2.8.0 was played, by the
  maintainer's decision. The with-tables activation read passed
  (RAR-S152). README says for the first time how the engine is
  developed. E.12.4, asking the rating lists, follows.

- **2026-12-14 — E.15.8 done: the board written again from nothing.**
  One commit, `7882f9c`, the tree and every answer unchanged (RAR-P80;
  the card is `analysis/e158_board_2026-12-13.md`). Basilisk's board was
  the main source: a state a ply that undo leaves behind, one coding of
  men and moves, and a position's shared facts found once. The second
  exchange test, generator, null move and draw rules, the wrapper that
  translated between codings, and their tests and benches are gone. The
  pooled PGO read is +17.19% [+16.69, +17.69] on `pext` and +18.74%
  [+18.37, +19.11] on `avx2`; on one recorded search the board takes 83.1
  ns a node, from 102.3, beside Basilisk's 79.8. With it landed two tool
  fixes the work needed: the PGO guard reads a function's largest count,
  and the evaluation bridge takes the clock at any width.

- **2026-12-13 — E.16.1 done: one decision on each guard the port does
  not carry.** Ten items, worked 2026-12-12 without a game
  (`analysis/e161_guards_2026-12-12.md`). One rule returned: material
  neither side can mate with is a draw below the root (`55b628b`,
  RAR-R44), the port's one departure from Stockfish, given to the oracle
  too; the fingerprint is 2,817,446 / EBF 2.264. The draw verdict's
  guard, the bound line, the old clock's guards that RAR-M96's games
  could judge and the options Rarog has no use for stayed out. The rest
  of the clock's guards, the tablebase box and the display are held by
  name under E.16.2 to E.16.5. The maintainer decided two items:
  Stockfish's form of MultiPV's answer and of both thread votes stands,
  and the halfmove-clock contract is restated to the port's form.

- **2026-12-12 — E.15 done: the search rebuilt whole as a port of
  Stockfish's development tree (maintainer direction of that day).**
  On `search-rebuild`, cut from `e4-rebuild` with `board-speed` merged
  (`3e7e777`, its fingerprint 4,391,755 reproduced). The search, the
  move picker, the histories and correction histories, the
  transposition table, the time management and Lazy SMP are
  Stockfish's at `feb944e2`, written from an inventory of that tree
  with its constants as seeds in one table (`src/search/params.rs`);
  Rarog keeps its board, the port of `sf_11`'s evaluation, its UCI
  shell and its Syzygy layer. The board emits moves in Stockfish's
  order, its lists equal to Stockfish's on 116,447 positions, and
  answers Stockfish's position queries, equal on 42,959 states. An
  oracle outside the tree, Stockfish at `feb944e2` reading Rarog's
  evaluation and keys, gave the port one tree to equal: at one thread
  the port's node counts, best moves and scores equal it on the 200
  game positions at depth 12 and the 40 bench positions at depth 13,
  checked again after the old kernel's removal and after the speed
  pass. The compact kernel, its table and its three features left the
  tree (`6e6f1a1`); the fingerprint is 2,875,125 / EBF 2.265. The
  evaluation's conversion into the search stays 684/1024 (RAR-O15:
  flat from 861 to 1448 of 1024, about 60 Elo lost at half and at
  twice). A tree-neutral pass made `bench 13` 19.6% faster on plain
  builds (`2eba1da`). Unfitted, the port reads −50.7 ± 9.1 Elo against
  the pre-rebuild head at `3+0.03` and −33.5 ± 11.3 at `10+0.1`, with
  no time loss or fault in 3,000 games (RAR-M96; predicted −85
  [−140, −30] and −70 [−130, −15]). The read accepts nothing: by the
  maintainer's decision the rebuild is the line, with one fit of the
  evaluation-coupled margins (E.17) after what the old search
  guaranteed is checked on the port (E.16). Phase E was re-planned
  around it the same day: E.4.4.4, E.7, E.13 and E.14 closed, E.16
  and E.17 added (the number map above).

- **2026-12-04 — Phase E re-planned for the maintainer's goal of that
  day: first among hand-crafted engines in the world, measured.**
  Research and planning only, no engine change and no game
  (`analysis/e_replan_2026-12-04.md`). The directions named three
  programmes, static fits in cycles, tunes by games and speed, and
  allowed every open step to be re-ordered and re-numbered. No open
  number changed but the gate's. Added: E.6, the port's evaluation at
  the donor's cost (E.6.1 its read and card, E.6.2 its neutral passes);
  E.11.1, a last meter before the gate, which is E.11.2; E.12.4, the
  rating lists asked to test the release; a four-thread read in
  E.4.4.5's meter; a zero-game bound and the donor's later terms
  (`9587eeeb`) in E.8. Changed: E.4.4.4's one tune is PROCESS's margin
  block with the evaluation's scale fixed, and the family scales wait
  for E.9.4; E.9.1 chooses the objective and no longer decides whether
  a static cycle runs, cycle 1 running by the maintainer's direction;
  E.7 runs no tune of its own, its removals gated as switches and
  refitted in E.10. Not taken up, each with its reason in the packet: a
  neutral pass on the search side (its one item read −4.74%, D.16.3),
  the board rebuilt, Stockfish 16's second lazy stage as a speed item
  and `sf_16`'s evaluation whole; RAR-E75's two families without
  evidence went to H.1's list. What it rests on: the unfitted port read
  +79.4 ± 10.3 over 2.8.0 (RAR-E77), so it stands about 24 below
  Stockfish 16 HCE, inferred; over it the steps' bands sum to 53 at
  their middles and about 31 at the agent's expectations, where an
  interval above zero needs 32. No rating list rates Stockfish 16 with
  its network off, so the gate stays Rarog's own field. RAR-P77 was
  registered for the port's node beside Stockfish 16's, and its first
  read puts the evaluation's excess in its entry and set-up, not in a
  term. The order was proposed, nothing built until approved.
  *Approved by the maintainer the same day*, who bound the gate's reads
  at four threads and at one longer control (E.11.2, item 4) and
  returned two procedure questions to the agent, open in PLAN's holds
  with its recommendation: the margin block as E.4.4.4's one tune, and
  a flagged unit that passes gate 1 carrying its margins to E.10.
  RAR-P77's timed passes ran twice and both runs tripped the read's
  stop rule; read as ranges, the port's node costs 1.25 to 1.27 times
  Stockfish 16 HCE's, the evaluation's excess (+19 to +21 ns) is all
  in its entry and set-up, and the search side's is +78 to +81.
  *Two further directions of the maintainer that day.* The evaluation
  is to be Rarog's own: its constants recalculated in Rarog's units
  and the final multiplication by 684/1024 dropped, then moved by the
  fits. It was entered first in E.4.4.4 and moved the same day, by
  the maintainer's decision, to just before the first fit (E.9.2), so
  that E.6 and E.8 still rewrite the code against the exact check on
  the donor's values; the agent had reported that Basilisk kept its
  one conversion and made its constants its own by fitting alone.
  The maintainer also decided that inside Phase E a flagged unit that
  passes gate 1 carries its margins to E.10 (PROCESS, step 4), and
  RAR-P77 closed on its ranges with no third run. The maintainer then
  took the margin block as E.4.4.4's one tune, and left the gate's
  longer control to be decided at E.11.1, with a reminder there. And E.13 was added, a card on the proved-mate
  stop of D.1.3, which Stockfish 11, Stockfish 16 and Reckless do not
  have under a clock and which was written for the classic kernel.

- **2026-12-04 — E.4.4.0 done: the parity port defined at halfmove
  clock 0 and given a tracked fixture; E.4.4 re-ordered.** Research
  only, no engine change (`analysis/e440_port_definition_2026-12-04.md`,
  RAR-E76). E.4.4.1 had been marked ready on E.4.0's handoff and was
  not. The table it was held to, the bridge's on B.0's 10,039 positions,
  leaves 139 of 371 branches of `sf_11`'s `endgame.cpp` untaken, six
  drawing rules, and was not tracked. `sf_11`'s scale factor reads the
  halfmove clock, which Rarog's evaluator may not, and E.4.0's packet
  had said the donor carries no second damping. The port now equals the
  donor at clock 0. `tests/data/eval-parity-sf11-v1.tsv` (`ed73c361`)
  holds 6,081 positions that take every branch a pool of 356,719 does,
  each value agreed by the bridge's DLL, a second build of the tag and,
  to its printed precision, the release binary; the recipe is in
  `tools/donor-eval` (`38192a5`).
  The bridge at clock 0 is the port inside the kernel: `bench 13`
  5,009,058 / EBF 2.353 against the clock-reading arm's 36,676,948, and
  trees 1.164 times the head's at depth 14 on the game positions against
  1.217, with three decided endings still above ten times. E.4.4 was
  re-ordered: the port beside the present evaluation (E.4.4.1), the
  switch (E.4.4.2, new), then the cost, the tune and the gate as E.4.4.3
  to E.4.4.5, rule 8's paired run opening E.4.4.4. No game was played:
  RAR-O13's `sf_11` arm ran the clock-reading function, and nothing yet
  says what the clock-0 function scores. RAR-O14, registered the same
  day, reads it at equal nodes before the port is written.

- **2026-12-04 — Rarog 2.8.0 released (maintainer decision 2026-12-03),
  an unscheduled release at Phase E's start.** It carries everything on
  `master` since 2.7.0, to `f7ee461` (PR #32): the compact kernel D.7
  adopted and Phase D's repairs; `rustc 1.100.1`; fingerprint 3,694,298
  / EBF 2.324. The registered reads against 2.7.0 passed 2.4.0's rule
  (RAR-M94): +83.0 ± 9.0 Elo at `3+0.03`, +67.9 ± 11.6 at `10+0.1` and
  +96.6 ± 12.3 at four threads, each inside its predicted band; the
  with-tables activation read passed (RAR-S144). The first launch was
  refused before any game by the harness's compiler check, and 2.7.0 was
  rebuilt with the same compiler as the head. The release branch moved
  the version to 2.8.0 and dated the changelog. Phase E follows from the
  release commit, E.4.4 first.

- **2026-12-03 — Phase E opened, re-ordered and re-numbered; the goal
  set at its end.** By the maintainer's direction (the largest expected
  gains first; the phase done whole before its release; it ends above
  Stockfish 16's hand-crafted evaluation and first among hand-crafted
  engines), Phase E's open steps were put in their order of work:
  E.4.4, the evaluation rebuilt in `sf_11`'s form, first; E.7, the
  kernel's mechanisms priced (E.5 until then); E.8, endgame knowledge
  beside the donor's (E.4.2); E.9, the evaluation fitted (E.4.5 and
  E.4.1), with a new leaf, E.9.4, for the constants no static fit
  reaches, tuned by games; E.10, the search's closing fit, new; E.11,
  the hand-crafted gate, new; and E.12, the phase's release (E.1, E.2
  and E.3.4). E.4.3 folded into E.4.4.1, and E.3 closed as the release
  machinery it was since 2026-11-04. 2.8.0 is to be cut from the head
  at the phase's start, unscheduled and without a roadmap step, as
  2.7.0 was, and nothing is released inside the phase. The order
  replaces "classical work resumes after the release" (maintainer
  decisions 2026-10-22, 2026-11-24 and 2026-11-26). The steps' bands,
  summed at their middles, end about 13 Elo below Stockfish 16 HCE,
  inferred and not measured, and PLAN says so. The same change names
  `f7ee461` (PR #32, Rust 1.100.1) as `master`'s landed state and
  drops the hold on the three `oracle/*` tags, which are gone from the
  remote and from this clone (checked 2026-12-03).
- **2026-12-03 — Phase D closed; D.18 done.** By the maintainer's word
  D.18 closed `DONE` the day its work was done, with three things of its
  own left as holds in PLAN: the three `oracle/*` tags, deleted by the
  maintainer once `d17` is on `master`; a backup for `local/`, which the
  maintainer set up the same day; and the maintainer's own look at what
  the remote holds. PLAN's Phase D is now
  its summary. D.18's last text and the entries cut from the register,
  the checkpoint, the holds and the order of work are appended to
  `docs/archive/PLAN-phase-D-2026-12-03.md` under `local/` and are in
  `docs/PLAN.md` at `5682198`. Phase E is the active phase: its nine
  open leaves have register rows, each at `RESEARCH`, and no step of it
  starts before the maintainer decides the release and the next steps,
  after the merge. Before the close
  `tools/diag/test_colosseum_guards.ps1` was freed of the builds it had
  named (`5682198`): it held three binaries by name, two of their
  fingerprints and the `d76fit` surface, and so had stopped passing when
  those builds left the staging folder and their tunes were adopted. It
  now takes the newest staged pair of PGO builds and tune build, reads
  the fingerprints from the sidecars and registers a surface made from
  the tune build's own options; 94 of 94 cases on three different trios
  of builds, two of the cases new (a seed off the build's default, a
  coordinate it does not expose). The phase's second sweep (parent
  `3a21f74`) untracked the two files nothing kept names any more and
  moved them to `local/` at the same paths: D.18's card
  (`analysis/d18_prune_card_2026-12-03.md`) and
  `tools/oracle-hybrids/pgn_limits.py`, RAR-O09's reader of a fastchess
  PGN. 632 files are tracked.

- **2026-12-03 — The tree pruned: the first closing sweep (D.18).** By
  maintainer direction the tree holds the engine, what builds, tests and
  releases it, the documents and the tools in use, and no other engine's
  code; everything else worth keeping is under `local/`, ignored by Git
  and backed up outside it, at the path it had in the tree.
  `tools/diag/phase_sweep.py --apply` untracked and moved 519 of 1,159
  files (5.7 MB): 265 of 456 ledger records, 111 analyses, the 13 files of
  `analysis/archive/` and the Triumviratus snapshot's two manifests, all 41
  arm recipes, the 9 files of `docs/archive/`, 74 study scripts and data
  files under `tools/`, `tools/oracle-hce-ffi/` and
  `docs/uci_specification.txt`. What stayed is
  what PLAN's open work, PROCESS, the rules, the open retry map or kept
  code names. EXPERIMENTS keeps every row; 400 links to swept files became
  plain text. **Every swept file is in the sweep's parent commit,
  `70c1d71`** (`git show 70c1d71:<path>`), whatever happens to `local/`.
  The five patches against Stockfish (`tools/donor-eval/`,
  `tools/oracle-hybrids/`, `tools/diag/patches/`) left in the next commit
  and are in `70c1d71` and on `master` at `60b37dd`. The untracked
  evidence moved under `local/` the same day by rename, 19 GB of run
  outputs from `tools/results/` and 11 GB of raw evidence from
  `analysis/artifacts/`, with the oracle package, and the harness writes
  there since. **A record or analysis written before this date names those
  folders by their old paths: read them under `local/`.** The three
  `oracle/*` tags, which held a snapshot of Stockfish, were bundled into
  `local/refs/` for deletion.

- **2026-12-03 — Phase D's text left PLAN (D.18).** PLAN had reached
  8,543 lines and 644 KB, most of it closed steps every session paid to
  load. By maintainer decision PLAN holds the open work and a summary of
  each closed phase, and is reduced at each phase's close; D.18 is Phase
  D's last open step, so its reduction came with it. Phase D's steps, the
  checkpoint's older entries and the settled ordering decisions are
  verbatim in `docs/archive/PLAN-phase-D-2026-12-03.md` under `local/`
  and in `docs/PLAN.md` at `cbd138a`, the commit before the cut. PLAN is
  2,200 lines and 166 KB after it. The procedure is PROCESS, *Phase close
  and the local folder*. Phase D's steps and how each closed:
  - **D.1** Time management: soft and hard bounds, the node-fraction multiplier, the forfeit margin: DONE 2026-10-26.
  - **D.2** Lazy SMP at 4 and 8 threads: diversity, the shared table and correction, soft-stop voting: DONE 2026-11-04.
  - **D.3** Engine lifecycle and protocol robustness; the move to `src/uci/`: DONE 2026-11-04.
  - **D.4** Instruments from the Triumviratus review: integrity reads, a search-path perft, pruning and reduction pricing: DONE 2026-11-06.
  - **D.5** Behaviour-neutral repairs from the engine review: the table handle, the helper lifecycle, `Hash` at any size: DONE 2026-11-08.
  - **D.6** Strength candidates from the engine review, each behind a screen and a registered gate: DONE 2026-11-23.
  - **D.7** Search shape: the search rebuilt whole as one compact kernel, the classic kernel deleted: DONE 2026-11-21.
  - **D.8** Simplification programme: about 860 source lines fewer, the largest file halved: DONE 2026-11-24.
  - **D.9** Tablebase policy: probing depth and limits, WDL and DTZ in conversion: DONE 2026-11-27.
  - **D.10** Large pages on Linux for the big tables: DONE 2026-11-27.
  - **D.11** Originality disclosure: the donor material named, the licence settled, the notices shipped: DONE 2026-11-30.
  - **D.12** Board review and rebuild against the donors' boards: CLOSED 2026-12-01.
  - **D.13** Correction tables shared between threads: CLOSED 2026-12-01.
  - **D.14** The donor's thread vote on the new clock: NO_CHANGE 2026-12-01.
  - **D.15** Release packaging from Basilisk 1.11.0: DONE 2026-12-01.
  - **D.16** Speed read on game positions against the bench read: DONE 2026-11-24.
  - **D.17** GitHub-hosted runners as a test lane for self-play SPRTs and tunes: NO_CHANGE 2026-12-02.
  - **D.18** The repository pruned to the lean engine and the documents that matter: open on this date; this entry is its work.
  - **D.19** A multi-thread `go depth` that ends: D.9.3's search explosion, the donors' behaviour too; carried to F.6: NO_CHANGE 2026-12-03.
  - **D.20** The clock under `movestogo`: no time losses at cyclic controls: NO_CHANGE 2026-11-30.
  - **D.21** Work the search does and never reads: the quiet stage first: NO_CHANGE 2026-12-01.
  - **D.22** Strength under a cyclic control against the field, Rarog and Basilisk in one test: NO_CHANGE 2026-12-02.
  - **D.23** More of the search's tables shared between threads; the rest moved to H.5: NO_CHANGE 2026-12-03.

- **2026-11-25 — The agent rules split into a core and six modules; agents
  orient from PLAN** (`analysis/agent_rules_inventory_2026-11-25.md`).
  `AGENTS.md` had reached 29,399 bytes, and a tool that cuts a rule file at
  24,000 bytes, as Antigravity documents, drops its last sections: the end
  of *Gating*, then *Documents*, *Sequencing and holds* and *Handing work
  back*. The core every tool loads now fits an 18,000-byte budget that
  `tools/diag/check_rules.py` enforces, and the rules for particular work
  are in `docs/rules/`, read in full on the triggers the core's index
  states. `tools/diag/rules_inventory.py` accounts for all 210 statements
  of the old file. Four incident notes left the rules for this record:
  fastchess and weather-factory were reviewed at 2.5.0 on 2026-10-04 and
  kept, and kept again as backup only on 2026-10-14 when datagen moved to
  Colosseum; the rule to get only the information a use needs came after
  RAR-O09's four matches were cut to the one PLAN's rule reads; the
  pull-request refspec became a standing one because on 2026-10-11 this
  clone held none and the check failed; and a ref stopped being a record's
  only carrier because on 2026-09-27, 71 cited commits were on no ref.
  The same day the maintainer decided that GUIDE is the maintainer's board
  and that agents orient from PLAN: its *Active workflow register* is the
  order of work, `tools/diag/plan_leaf.py` prints it with the current
  leaf's lines, and the mapping of classes to models moved into the core,
  which `tools/diag/check_guide.py` holds equal to GUIDE's.

- **2026-11-19 — D.7 audited, the first fit stopped and baked, D.7 reworked**
  (`analysis/d7_audit_2026-11-19.md`, RAR-S129; maintainer decisions the
  same day). The compact kernel is a faithful port: one fold defect
  (ProbCut's exchange bar left in evaluation units) and seven smaller
  departures, each now a step of D.7.8. RAR-S128's tune was sound and
  stopped live at its 2,000 checkpoint by the maintainer: the centres
  +56.8 ± 9.5 Elo over the donor's seeds, the two wrapper coordinates
  alone +24.9 ± 9.0, baked in as the kernel's seeds (D.7.6.2, compact
  fingerprint 3,488,485 / EBF 2.336). At equal nodes the unfitted kernel
  read −11.6 ± 10.0 against the donor's hybrid, a read the root driver's
  rule on an interrupted iteration clouds. Decided: no gate at this
  state; the classic kernel deleted before the repairs; clock use moved
  into D.7; Rarog's own dropped forms not retried unless the gate fails;
  the kernel's scale left free and the printed score calibrated at the
  boundary; every D.6 step reviewed on the new kernel after D.7.

- **2026-11-13 — The Basilisk check after 2.7.0** (`analysis/basilisk_check_2026-11-13.md`;
  maintainer decision: after the release, before D.7). Basilisk's B.4 to
  B.6 work read against Rarog: two new cards (D.6.29, a stalemate
  quiescence never scores; D.6.30, a proven mate a later iteration can
  overwrite), new evidence for D.6.28 (2.7.0's field gap sits in the
  low-clock band its horizon rule shapes), BOARD-9 and H.4, and a list of
  departures for D.7.0. Nothing ported; no Basilisk cluster gain counts
  as evidence for one of its pieces here.

- **2026-11-13 — Rarog 2.7.0 released (maintainer decision), an unscheduled
  release before D.7.** It carries D.1's clock, D.3's protocol repairs,
  D.5's behaviour-neutral repairs, D.6.15's draw verdicts, D.6.1, D.6.2,
  D.6.7 and D.6.8, the build names and the universal x64 download (PRs #12 to #18;
  #18 is `638b56d`, the release #19, `3c57a89`, tagged `v2.7.0`); `rustc 1.100.0`; fingerprint 9,077,016 / EBF
  2.481. The registered read against 2.6.0 (RAR-M87) found a loss, G −7.6
  Elo [−14.4, −0.7] against a five-engine field, and +10.1 ± 8.7 head to
  head; the maintainer decided after the result to ship it for its fixes,
  an exception for 2.7.0. The release branch moved the version to 2.7.0
  and dated the changelog. The Basilisk check for new ports follows, before
  D.7.

- **2026-11-01 — Engine review (`analysis/engine_review_2026-11-01.md`), the
  input to Phase D's new leaves.** Eight parallel reviews of the board, the
  kernel, the driver and lazy SMP, the table and caches, the evaluation, the
  shell, a Rust census and the architecture, each verified against the source
  and the donors (Reckless `aec5cb2e`, Stockfish `sf_11` and `9587eeeb`), with
  the reports archived under `analysis/artifacts/engine-review-2026-11-01/`.
  No memory-safety defect, no search-state corruption, no board defect against
  python-chess (60,000 positions, 62 M move triples); the release assembly has
  no `memcpy` on the node path. Found: four shell defects reproduced live (a
  zero or negative clock searches without limit, `setoption` during a search
  wedges stdin, EOF never ends an infinite search, a non-UTF-8 line exits
  silently); the PGO profile covering only the single-thread copy of the
  kernel, so every multi-thread search runs untrained code; six unrecorded
  kernel and board deviations with strength potential (castling neither quiet
  nor noisy, quiet queen promotions invisible to quiescence, null-move and
  ProbCut children typed cut nodes, a fail-low node storing its least-bad
  move, the exclusion search on the refined estimate, captures generated
  before the TT move); the endgame scale on the whole tapered score; and the
  architecture counts repeated from B.2.0 (29,190 lines, tests 23%,
  instrumentation 10%, two cycles). PLAN: D.2 gains the PGO and shared-backend
  reads, D.3 the eight defects (`READY_FOR_IMPLEMENTATION`), new D.4 (neutral
  repairs), D.5 (gated candidates) and D.6 (simplification); the tablebase
  leaf D.4 became D.7; E.1 and E.4 take their inputs; PROCESS names both
  Stockfish commits. No engine source changed; fingerprint 13,987,223 / EBF
  2.565 unchanged.
- **2026-10-22 — Rarog 2.6.0 released (maintainer decision), from the C head
  ahead of Phase E.** The evaluation programme's work reached `master` in
  `138d867` (PR #10, "Fit search to evaluation") after PRs #7–#9; the release
  branch moved the version to 2.6.0 and dated the changelog. Head to head
  against 2.5.0 (RAR-M76): +153.4 ± 10.7 Elo at `3+0.03`, +149.3 ± 15.1 at
  `10+0.1`, +149.7 ± 14.7 with four threads, meeting the release rule 2.5.0
  met; fingerprint 13,987,223 / EBF 2.565, `rustc 1.99.1`. The macOS PGO
  build needed one fix before it (`b758287`: Fathom's C compiled without
  PGO flags). E.3's fallback version becomes 2.7.0.

- **2026-10-22 — PLAN C.11 DONE, and PHASE C IS CLOSED.** The evaluation
  programme, 2026-10-05 to 2026-10-22, each step's record verbatim in
  `docs/archive/PLAN-closed-2026-10-22.md`. Accepted units, each gated at
  `3+0.03` against its predecessor: C.2's refit (RAR-E24, +35.9 ± 9.3 Elo),
  C.3's king safety (RAR-E25, +32.7 ± 8.9), C.5.2's opposite-bishop rule
  (RAR-E29), C.4.3's threats (RAR-E32, +13.0 ± 5.3), C.6's pawns and passers
  (RAR-E42, +6.4 ± 3.6), C.8's two refit cycles (RAR-E60 +11.0 ± 4.9,
  RAR-E61 +6.7 ± 3.7), C.12's speed pass (RAR-S99, +42.3 ± 9.5, +22.5%
  NPS) and C.10's search tune (RAR-S105, +4.5 ± 2.9); C.7, C.9 and C.13's
  research leads closed `NO_CHANGE`. C.11's checkpoint: the same-search
  evaluation deficit +99.2 ± 16.6 Elo (RAR-O07; +181.7 at the start), the
  pool at 1T 3,428.8 (+142.3 ± 24.8 over the B.9 head, RAR-M73) and at 4T
  3,433.7 (+93.7 ± 25.5, RAR-M74, the thread scaling fallen and held for
  D.2), bench NPS +28.92% over the B.9 head (RAR-P39), the evaluation 21.1%
  of search samples (RAR-P40); the king-danger lead closed as the index's
  structure (RAR-E73), and the classical evaluation frozen at engine source
  `9fb525e` (13,987,223 / EBF 2.565). The toolchain moved to `rustc 1.99.1`
  (RAR-P36–P38, −1.6% NPS, kept by maintainer decision). A wider field
  (RAR-M75) rates the C head 3,478.9, fourth of nine, CCRL Blitz-equivalent
  3,475 ± 82.

- **2026-10-06 — Allocation and copy audit of the per-node code.** Every
  clone, lock, `Arc` and `unsafe` site in `src/` was traced to where it
  runs, and the fat-LTO pext assembly of `dcf15c5` (fingerprint exact) was
  searched for `memcpy` and allocator calls. No borrow was settled by a
  clone, a lock or `unsafe`: `Board` clones are per search, locks sit
  outside the search, and the 19 `unsafe` sites are FFI, intrinsics or
  measured keeps. `negamax`, `quiescence` and `evaluate` carry no `memcpy`,
  so the copies RAR-M44 and RAR-P27 found are gone. One per-node
  allocation remained, the rule-50 mate test in check, fixed in `6433760`
  (NPS read −0.24%, no regression). One latent hazard, the transposition
  table's `Clone`, went to D.2 as an input. A 4 KB copy per root visit and
  the search frames' stack probes stay, as RAR-P27 left them.

- **2026-10-06 — The Basilisk review's four suspicions checked in Rarog**
  (`analysis/basilisk_review_2026-10-06.md`). Known-win evaluations cannot
  enter the decisive band (every static evaluation is clamped below it), and
  a position repeating the game history is scored a draw before any stored
  result: no defect in either. `bench` printed the node count as nps for a
  position solved in under 1 ms; fixed with a decisive-band guard and a
  repetition regression test in `0827ab9`. The hard time maximum is the
  donor's, but Rarog runs into it on won endings where Stockfish 19 does
  not (rec1 and rec2 at 52–58% of the clock); D.1.1 is pulled forward
  ahead of Phase C's first gates by maintainer decision.

- **2026-10-06 — C.0.3's read (RAR-E19): the lazy path stays.** Playing the
  full evaluation where the gate now skips it (`LazyMargin` 2000 against 600,
  one tune build, 2,000 games) read **−104.5 ± 10.6 Elo**, against a frozen
  prediction of −8 [−20, +4]. The speed cost is about 11 Elo of it; the rest
  is the frozen search growing its tree on the full function (+63% nodes at
  depth 14 on a middlegame position) and searching shallower. Harm by the
  registered rule: the shortcut stays at 600 and C.0.3 returns to research.

- **2026-10-05 — PLAN C.0.1 DONE: the evaluation meter at the start of
  Phase C (RAR-O05).** Stockfish's classical evaluation over Rarog's current
  one, both inside Stockfish's search: **+181.7 ± 19.0 Elo at equal nodes**
  (1,000 games) and +266.3 ± 19.9 at equal time (980 games; the match was
  interrupted by an application update at 982 and is recorded, not
  replayed). Every reading fell inside its frozen 80% band. The equal-node
  figure replaces RAR-O02's "about 329" as Phase C's meter baseline; it is
  150 or more, so the programme's premise and order of work stand.

- **2026-10-05 — Documents restructured so sessions read less (maintainer
  request).** PLAN, PROCESS, HISTORY and EXPERIMENTS moved to `docs/`; GUIDE
  stays at the root. Closed Phases A and B and step E.3.1 moved verbatim to
  `docs/archive/PLAN-closed-2026-10-05.md` (PLAN 240 KB → 57 KB), after
  B.9's search freeze became a Phase C rule and the archive-tag item a
  self-contained GUIDE hold. GUIDE's board is generated from PLAN's step
  heads by `tools/diag/guide_board.py`, and `check_guide.py` fails on a stale
  board. The ledger became an index plus 244 entry files in
  `docs/experiments/` (index 604 KB → 53 KB), held in step by
  `check_guide.py`; the split also repaired three tables whose blank lines
  had left 48 rows unrendered on GitHub and six rows whose extra cells GitHub
  dropped. Every move was checked to keep the removed text verbatim.

- **2026-10-05 — `dev` reopened at 2.6.0-dev; PLAN E.3.1 DONE; tags
  reviewed.** `d6998db` bumps the version to 2.6.0-dev (PROCESS *Release*
  step 6): `bench 13` 11,171,726 / EBF 2.512 unchanged, `id name Rarog
  2.6.0-dev`, fmt and clippy clean, debug 374 and release 375 tests
  passing. E.3.1's owed exit check was met by the 2.5.0 release itself:
  PR #4's candidate run and the `v2.5.0` tag run each built nine assets at
  one fingerprint, and the tag run published them. The maintainer decided
  that `dev` reaches `master` by merge commits from now on, so development
  commits stay on `master` and need no archive tag. The three `archive/pr*`
  tags cut for the squash merges of #2–#4, which now preserve the commits
  the entry below found on no ref, retire once the next merge carries
  their chains into `master` (`e887c3f` joins them to `dev`). The four
  `arm/*` tags are retired: their patches change the deleted 2.4.0 search,
  and every commit only they held is in the 2026-09-27 bundle.
  `CHANGELOG.md`'s `[Unreleased]` now collects changes as they land
  (AGENTS, *Changes*). Record: B.10's *Ref review after the release*, now in
  `docs/archive/PLAN-closed-2026-10-05.md`.

- **2026-10-05 — PLAN B.10 DONE: Rarog 2.5.0 released, and PHASE B IS CLOSED.**
  The search release, from the frozen B.9 head (engine source `ee02ed1`,
  11,171,726 / EBF 2.512), licensed under 2.4.0's rule against 2.4.0:
  +272.4 at `3+0.03` 1T, +260.5 ± 16.0 at `10+0.1`, +322.7 at 4T (RAR-M64,
  RAR-M65, RAR-M66). It is the first release cut by E.3.1's tag-driven
  workflow. Its first tag run failed every cell on the declared
  fingerprint: the workflow read GUIDE's Released baseline row (2.4.0's
  7,601,220) instead of the Development head row; nothing was published.
  The repair, by one PR to `master`: the workflow reads the declared
  fingerprint through `cargo xtask declared-fingerprint`, runs on every PR
  to `master` as a candidate build, and `release-check` requires the release
  commit to mark its own version released, as 2.4.0's release commit did by
  hand. Phase B's lasting output is the search itself: the measured
  equal-time search deficit, 248 Elo at 2.4.0, closed (G(0) +24.24 ± 8.01).
  The squash merges that carried 2.5.0 to `master` left the B-phase
  commits the ledger cites on no ref; they are held by this machine's local
  history until preserved.

- **2026-10-04 — PLAN E.3.1 IMPLEMENTED: the tag-driven release flow,
  before the 2.5.0 tag.** `release.yml` replaces `build.yml`: a `vX.Y.Z` tag
  push validates (`cargo xtask release-check`: tag = `Cargo.toml` version,
  commit on `origin/master`, dated `CHANGELOG.md` section, whose body is the
  notes), builds the nine PGO assets read-only, asserts one `bench 13`
  fingerprint across them equal to GUIDE's checkpoint, then publishes in one
  write job. A manual dispatch rehearses without publishing. The GitHub form
  is never typed into again, and nothing exists on GitHub until every cell
  passed. The `v2.5.0` tag pushed at `bd1c1a5` before this landed (no release
  existed) is deleted and re-pushed on the commit that carries the workflow.
  The three reviewed local branches (`b33-block1-probe`, `b33-gate`,
  `diag/b23-theta3900`) were deleted; their diffs live in `analysis/arm_patches/`.

- **2026-10-04 — PLAN B.10 IMPLEMENTED: Rarog 2.5.0 prepared; Phase B closes
  with the `v2.5.0` tag.** `3575558` bumps the version to 2.5.0 on the frozen
  B.9 head (engine source `ee02ed1`), reproducing `bench 13` 11,171,726 / EBF
  2.512, with clippy clean and debug 374 / release 375 tests passing. The
  release is licensed under 2.4.0's rule, which the maintainer adopted for
  2.5.0 on 2026-10-04, by three direct reads against the 2.4.0 release:
  **+272.4 at `3+0.03` on one thread** (400 games, RAR-M64), **+260.5 ± 16.0
  at `10+0.1`** (1,000 games, RAR-M65) and **+322.7 on four threads** (400
  games, RAR-M66). **What 2.5.0 contains**, each individually gated: the
  selectivity core (+65.09 ± 23.26 unfitted, +138.60 ± 30.66 fitted) and its
  re-tune (+13.1 ± 5.4), cluster 2 (+50.5 ± 10.9), cluster 3 (+4.4 ± 2.9),
  the tablebase repair (+11.4 ± 8.5 with tables) and the speed pass
  (+35.5 ± 9.0) — sequential gates under different baselines, **not
  additive**; plus `MultiPV`, the cleanup and the protocol and time-loss
  repairs the changelog lists. It runs at 73.8% of 2.4.0's bench speed and
  beats the frozen oracle by +24.24 ± 8.01. The tag-and-branch review
  recommends deleting three local diagnostic branches, whose diffs are now in
  `analysis/arm_patches/`, and keeps the `arm/*` and `oracle/*` tags with
  their retirement conditions. The PR, merge, tag and GitHub release are the
  maintainer's.
- **2026-10-03 — PLAN B.9 CLOSED: the Phase B record; the search head frozen.**
  The B.9 head (engine source `ee02ed1`, 11,171,726 / EBF 2.512, binary
  `aac92114…` built at `24aefb4`) beats the frozen oracle by **+24.24 ± 8.01
  Elo** (RAR-O04), where 2.4.0 lost by 247.97 ± 10.89 (RAR-O03): the measured
  equal-time search deficit, the programme's target, is closed, a move of
  +272.2 ± 13.5. It rates **3,286.5 ± 15.7** at 1T on the held scale against
  2.4.0's 3,001 and passes every E.2 target at 1T, Houdini 3 at 55.4%
  (RAR-M64). It runs 26.23% slower than 2.4.0 in pooled bench NPS (RAR-P35)
  and about 2 plies shallower than the oracle in their games. Attributed Elo
  per cluster from the gates: the selectivity core +65.09 and +138.60
  (B.2.4a/b), the B.2.7 re-tune +13.1, cluster 2 +50.5, cluster 3 +4.4, the
  speed pass +35.5 (sum +307 ± 41 over differing baselines), the tablebase
  repair +11.4 with tables; directly, +272.4 head-to-head over 2.4.0. `ablate`
  was removed. The budget table's B row (120–200 planned) is corrected to 272
  ± 14 measured. PLAN B.9 holds the readings, the attribution table, the
  calibration and the freeze. Also found while preparing B.9: RAR-O03's depth
  figures had been mis-attributed, corrected in `e5d359e` and `408e3a9`.

  GUIDE's checkpoint carried the B-phase closures in two cells until B.9
  closed; they are moved here verbatim.

  *Current step, as it read before B.9 closed:* **B.9** (`V`), `RESEARCH`: the
  checkpoint (G(0), depth/EBF, NPS, conversion, pool gauntlet; remove
  `ablate`; freeze the search head); not started. **B.8 closed 2026-10-03:**
  the B.1 search, the arm features `b2core`, `b3proof` and `b4quiet`, 64 dead
  coordinates, the fourteen decided switches, 73 unowned counters and the dead
  PVS guard removed in eight engine commits, each at `bench 13` 11,171,726 /
  EBF 2.512; the no-regression read (RAR-P34) +1.16% NPS (95% t-interval
  +0.72% .. +1.59%); what each removed item did, how it was decided and how to
  restore it is in `analysis/b8_removed_2026-10-03.md`; acceptance waits on
  the auditor's verification. **B.7.3 closed 2026-10-03, `NO_CHANGE`
  (RAR-P33):** the SEE recapturer's exact rewrite (`8fc8ff9`, oracle test of
  4,411,664 comparisons, bench exact) read **−2.09%** NPS (95% t-interval
  −2.34% .. −1.84%) against the head's pool, closed by step 1 of the two-step
  read and reverted in `7e6e0ef`; B.7 closed with it. Phase C carries speed as
  a secondary requirement from 2026-10-03 (PLAN, Phase C's goal). **B.7 closed
  2026-10-02 by the maintainer, its sweep verified by the auditor from the
  artifacts (RAR-P31), and confirmed in games (RAR-S98): H1 at 1,051 pairs,
  +35.5 ± 9.0 Elo against the head before B.7, +16.7% nodes a second inside
  the games.** The speed pass, B.7.2.1–B.7.2.20 on the board. **Accepted
  (RAR-P28):** candidate 1, the quiet-stage early exit (`5fe42cf`), +8.85%
  NPS; candidate 2, the in-place scored list (`0d95763`), +6.93% over it;
  bench exact. The re-profile leaves `pick_next` at 6.26%. Candidate 3, the
  scan layout, closed `NO_CHANGE` by the maintainer after its falsifier read
  `s` = 1.106 and 1.093. **B.7.2.13, the audit's screen, done 2026-10-02
  (RAR-P30):** the TT prefetch before the make (A) read +1.48% (CI +0.91% ..
  +2.41%) and goes forward; the correction-slot prefetch (I) read +0.14%
  (−0.29% .. +0.75%), between the bounds, and is implemented after A by the
  maintainer's decision; the history-row prefetch (D, −1.87%) and the static
  attack tables (B, −0.49%) close `NO_CHANGE`; all four together +1.71%.
  **B.7.2.14–B.7.2.16 done 2026-10-02 (RAR-P31):** A (`a42fadc`) accepted at
  +1.69% (95% CI +1.56% .. +1.89%), bench exact. **B.7.2.17–B.7.2.20 done
  2026-10-02:** I read +0.37% over A, under the floor, and was reverted
  (`bec1292`, `NO_CHANGE`); the total, A's pool against the c2 pool again,
  +1.78% (+0.92% .. +2.56%). Profiled 2026-10-01 (RAR-P27,
  `analysis/b72_profile_2026-10-01.md`). **B.6 closed 2026-10-01, `NO_CHANGE`,
  by the maintainer** (RAR-S95, `analysis/b6_research_2026-10-01.md`): the
  finished tunes' journals show no gradient left where each stopped (RAR-S78's
  second half and every later block read as random walks; only
  `QsFutilityMargin` still travels), a read that cannot see a gain of a few
  Elo; a restart was estimated at +3 ± 3 Elo for 12.5 hours a block plus a
  gate, so the joint search SPSA is C.10, after the classical evaluation.
  **B.5 closed 2026-10-01 with B.5.2**: the maintainer kept B.5.2.1 (RAR-S93
  converted 453 of 453 clean tablebase wins on both sides; RAR-S94 H1 at 776
  pairs, +11.4 ± 8.5 Elo with tables). Two registered stop conditions had
  fired by their letter. The box rule is recorded as unsatisfiable for a box
  checked between Fathom calls: a replay put the 50 overruns on single calls
  of up to 16 ms that the page cache misses, so a predictive box was not
  built. The cold-table time loss at a 7-man root goes to D.3. Out of band
  2026-10-01: the last `info` line always describes `bestmove` (`97ea52d`, the
  flaky threaded test's cause, now with a deterministic test), the legacy
  search builds again (`2326153`), and a test-suite audit is recorded under
  B.8 for the maintainer's decision. **B.5.2.1 done 2026-10-01**: the root
  keeps its DTZ-best group, probes are off at a DTZ root and bound-correct
  elsewhere, tablebase values are decisive and print `cp ±20000`, the hard
  limit is the optimum at a DTZ root, PVs extend through the tables and give
  the ponder move; KQvK/KRvK are committed so CI tests it; bench 11,171,726
  after every commit. The stop rule refuted moving band values by ply in the
  table (window arithmetic reaches the band without tables), so the table
  keeps them as stored. **B.5.2's investigation closed 2026-10-01,
  `READY_FOR_IMPLEMENTATION`**: the one-move PV has three causes (the root
  cut, the single-move shortcut stopping at depth 2, the at-once zeroing-child
  probe); probed tablebase values were never decisive and the TT ignored their
  band; without the cut a tablebase root fell into a won-endgame time sink (30
  s of 60, D.1's input), so the root's hard limit becomes the optimum; Fathom
  is safe for root DTZ probes beside helper WDL probes; the extension costs
  1.3–7.5 ms warm. The fixture (KQvK, KRvK, 14,080 bytes) waits on the
  maintainer's licence decision. **B.5.4 closed 2026-10-01, `NO_CHANGE`**:
  optimism read −5.6 ± 9.4 Elo in RAR-S92's 2,000 games; the donors' gain did
  not transfer to a classical evaluation. **B.5.1 closed 2026-10-01,
  `NO_CHANGE` on both cards**: (a) the premise was false, because the default
  search has given the TT-cutoff history bonus since B.2 in Reckless's form,
  fitted twice; (b) draw-score randomisation (`CoreDrawJitter`) read −1.2 ±
  9.4 Elo in RAR-S91's 2,000 games against a prediction of +1 ± 10, so it is
  undecidable at this budget and stays off
  (`analysis/b51_research_2026-09-30.md`). **B.5's root cluster closed
  2026-09-30, `NO_CHANGE`**: one-retry aspiration was rejected at −18.3 ± 6.9
  (RAR-S89) and lost the same at `10+0.1`; a window twice as wide read −25.4 ±
  9.2 and a narrower one +2.1 ± 9.2 (RAR-S90), so the loop is kept and no tune
  is owed; zero-game reads had pointed the other way. The research's inventory
  leaves the time management multipliers (D.1) and six single coordinates
  (B.6) as what was never re-fitted on this search
  (`analysis/b5_research_2026-09-30.md`). **B.4 closed 2026-09-30**: RAR-S88's
  gate accepted H1 at 10,705 pairs, +4.4 ± 2.9 Elo; theta baked, evasion
  pruning on and `b4quiet` the default in `5a5c150` (11,171,726 / EBF 2.512).
  **B.4.3 closed 2026-09-30**: the tune's block 1 moved one coordinate a full
  step (`QsFutilityMargin` 150 → 178) and the stop rule ended it; evasion
  pruning was adopted by RAR-S87 at +7.8 ± 9.4 Elo (quiescence history off at
  −4.7 ± 9.4); the sweep read 2026-09-29 found `QsSeeClampHi`, `QsDeltaMargin`
  and `QsStandPatLerp` curved, and the preparation's review added
  `CoreRazorSquare` and `CoreNmpBase` and took `CoreRfpLinear` off its rail.
  **B.4.2 closed 2026-09-29**: the unfitted paired run read +0.7 ± 9.3 Elo in
  2,000 games; the component ablation puts the failed floors on the
  interpolation pair through the estimate B.2's reverse futility was fitted
  on, so the estimate's first consumers join B.4.3's surface; the
  implementation was reviewed with no defect and CI covers the arm. **B.4.1
  closed 2026-09-29**: the arm at its defaults reads 10,226,874 / EBF 2.519,
  WAC 236 / 270, canaries 92 with none lost, time-to-depth 0.85×; floors
  failed on depth-14 nodes, agreement and b15's cost, as B.3.2's did; T3 and
  T4's switches default off by the canary rule. Earlier: **research amendment
  1 closed 2026-09-29** (packet, RAR-S85) after T1 (`ac018d4`) tripped the
  canary rule on 2026-09-28 — the rule is kept (0 of 12 neutral perturbations
  of the head lose a canary), Q1 becomes the Stockfish stored-bit form, Q2's
  seeds the Stockfish pair 583 / 562; the amended T1 reads bench 10,953,303,
  WAC 235, canaries 92 with none of the 91 lost, and its commit must reproduce
  those numbers. **B.4's research closed 2026-09-28** (RAR-S85,
  `analysis/b4_research_2026-09-28.md`): on the cluster-2 head the quiescence
  reads 0.33 qnodes per interior node against the oracle's 0.58, WAC 232/266
  at 100k/400k, 91/116 canaries, branching 1.800; contract Q1–Q9, screens and
  predictions registered; the diag counters landed in the engine commit. **B.3
  closed 2026-09-27**: B.3.5's ponder race fixed in `ef1a24b` (bench
  unchanged; ponder-on smoke 400 games, 0 faults). **B.3.4 closed
  2026-09-27**: RAR-S84's gate accepted H1 at 804 pairs, +50.5 ± 10.9 Elo, the
  direction read +48.1 ± 9.5; theta baked and `b3proof` the default in
  `f53ca7d`. **B.2 closed 2026-09-25**: B.2.7's re-tune (RAR-S78) was baked
  (`52c46df`, 7,435,006 / EBF 2.457) and its `[0,3]` gate accepted H1 at +13.1
  ± 5.4 Elo in 3,081 pairs. **B.3.1** (cluster 2 implementation, `I2`) was
  **implemented on 2026-09-23**: the `b3proof` arm reads 7,479,114 / EBF 2.467
  with the off arm exact, and CI covers it
  (`analysis/b3_research_2026-09-23.md`, *Final implementation record*).
  **B.3.2** closed 2026-09-24 (paired run +18.4 ± 9.4 Elo; RAR-S80's
  categoricals adopt `SingularTtDepthMargin=2` alone); **B.3.3**: the bake
  (`3ca9aab`, arm 7,978,292 / EBF 2.465) and the curvature sweep are done (3
  of 7 coordinates curved, `analysis/b33_sweep_2026-09-24.md`). B.2.6 closed
  2026-09-22. **E.3.1** (tag-driven release flow, `I1`, added 2026-09-22) is
  independent tooling that may land at any point before E.3

  *Active experiment, as it read before B.9 closed:* **RAR-S73** (B.2
  selectivity core: B.2.4a passed 2026-09-16, +65.09 ± 23.26; RAR-S75 finished
  2026-09-20 (5,000 iterations, theta baked at 7,185,678); RAR-S76 peek at
  3,900 +118.72 ± 10.62; RAR-M55 and RAR-M56 (B.2.3.2 closed: fitted +97.69,
  unfitted −7.12 vs Rybka 4.1), **B.2.4b passed 2026-09-20, +138.60 ± 30.66**;
  RAR-S77 (B.2.3.3) passed, +4.43 ± 2.90; RAR-S78 (B.2.7) tune finished
  2026-09-24, theta baked, **gate H1 2026-09-25, +13.1 ± 5.4 Elo** in 3,081
  pairs, B.2 closed; close-out audit 2026-09-21,
  `analysis/b2_audit_2026-09-21.md`); **RAR-M45, RAR-M46, RAR-O03 and RAR-M48
  all resolved 2026-09-11**; RAR-M49 conversion re-read and RAR-M50 (B.0
  measurements) recorded 2026-09-13; RAR-M54 (Super Rating Tournament read, 42
  engines) recorded 2026-09-15, nothing moves. **D.2's premise is contradicted
  by RAR-M46 and the leaf needs re-scoping**
- **2026-10-03 — PLAN B.8: the B.1 search deleted** in `84de712`, with the
  `b2core` umbrella that selected it. It was the 2.4.0 search that
  `--no-default-features` compiled; its last fingerprint was 7,590,542 /
  EBF 2.473, at `10d0e83` (the record: `analysis/b8_removed_2026-10-03.md`).
- **2026-09-29 — PLAN B.4.1 CLOSED: the quiescence cluster implemented behind
  `b4quiet`.** The PV bit carried on depth-0 stores (Stockfish form), fail-high
  interpolation at 583 / 562, the count rule with check and recapture escapes,
  the SEE threshold on every capture, margins as coordinates, and evasion
  pruning and quiescence noisy history as switches, both off by the canary
  rule; two research amendments on the way (the PV-subtree marking and the
  check exemption each lost canaries). The arm reads 10,226,874 / EBF 2.519,
  WAC 236 / 270, time-to-depth 0.85×; its paired run is B.4.2's.
- **2026-09-27 — PLAN B.7.1 CLOSED: allocation guard.** A counting-allocator
  test (`8836013`) holds per-node search code to AGENTS' no-allocation rule:
  allocations may grow per iteration, never per node, and a planted
  per-node allocation fails it. Every allocation left in a search is at the
  root node; B.7's own work moved to B.7.2.
- **2026-09-27 — PLAN B.3.5 CLOSED, B.3 closed with it.** `go ponder` with
  `ponderhit` or `stop` in the same write never got a `bestmove`: a `stop`
  made the queued `go` stale and a `ponderhit` was erased as the search
  started. Both signals are scoped to their `go`'s epoch (`ef1a24b`), with
  race tests at Threads 1 and 4 that fail on the old code; bench unchanged
  at 12,897,901 / EBF 2.523.
- **2026-09-27 — PLAN B.3.4 CLOSED: cluster 2 accepted.** The `b3proof` arm (NMP
  with a verification region, ProbCut with the TT gate, graded singular
  extensions with Rarog's multi-cut rule, the −3 negative extension, LDSE, the
  LMR singular term, a per-line extension budget), fitted by RAR-S82/S83 in
  blocks from the measured singular margin, passed its `[0,3]` gate against
  the B.2.7 head at 804 pairs, **+50.5 ± 10.9 Elo** (RAR-S84), and became the
  default build at **12,897,901 / EBF 2.523**. B.3.5 (the ponder race) stays open
  under B.3.
- **2026-09-25 — PLAN B.2.7 CLOSED, B.2 closed with it.** The Colosseum re-tune
  of all 82 `CoreParams` coordinates from B.2.3's theta (RAR-S78, 150,000
  games) was baked at **7,435,006 / EBF 2.457** and accepted by its `[0,3]`
  gate at +13.1 ± 5.4 Elo in 3,081 pairs. Ten coordinates moved a full
  step, led by LMR terms B.2.3 had left near their seeds.
- **2026-09-20 — PLAN B.2 CLOSED (first close; reopened for B.2.7).** B.2.3's SPSA finished at N = 5,000
  (160,000 games) and its theta was baked; B.2.4a (+65.09 ± 23.26) and B.2.4b
  (+138.60 ± 30.66) accepted the fitted selectivity core, which became the
  default build at **7,185,678 / EBF 2.444**. RAR-S77 measured the tune's last
  1,100 iterations at +4.43 ± 2.90. B.2.5 then fixed seven UCI `info` defects,
  two of them reported in GitHub issue maelic13/rarog#1, and B.2.8 removed the
  start-up stalls that cost games on time.
- **2026-09-15 — PLAN B.2.2.4 and B.2.2 CLOSED:** the screen ladder for
  B.3–B.5 is written into rule 8. The paired run governs, the floors are
  diagnostics, time-to-depth replaces pooled NPS, a positional screen and the
  canary regression rule are added, and a curvature sweep precedes any SPSA.
- **2026-09-15 — PLAN B.2.2.3 CLOSED, RAR-S73:** the curvature sweep found
  three curved coordinates (`CoreLmpSquare`, `CoreLmrQuiet`,
  `CoreCorrUpdateSlope`), so B.2.3 runs; P6 read +5.59% against < 3%.
- **2026-09-15 — PLAN B.2.2.2 CLOSED, RAR-S74:** six paired runs adopted no
  switch, kept mate-residual training (+15 Elo), and reverted the clamp
  conversion (−7.64) to four SPSA coordinates at the donor's seeds;
  `b2core` 4,706,910 / EBF 2.391 again at `308abe9`.
- **2026-09-15 — PLAN B.2.2.1 CLOSED, RAR-S74: the seed-scale clamps
  converted and five categorical switches on the `b2core` arm.** Two LMR
  clamps still in the donor's evaluation units were converted (×0.457),
  moving the candidate's bench from 4,706,910 to 6,586,667 / EBF 2.433;
  five `CoreParams` switches (razoring guards, mate-range residual
  training, singular-node training, the donor's full-depth branch,
  reductions in check and at the root) landed one commit each with a
  constructing test, defaults at today's behaviour; a `b2core,tune` PGO
  build and the run commands were handed over and RAR-S74 registered
  before any game. The five runs then read −2.6, −15.1, +2.3, +1.7 and
  −3.8 Elo for the switches: nothing adopted, and refusing mate-range
  residuals in correction training costs about 15 Elo, so the donor's
  admission stands.
- **2026-09-15 — PLAN B.2.0.2 CLOSED, RAR-P26: MultiPV.** `option name
  MultiPV` (1–256), clamped to the root set after `searchmoves` and the
  tablebase filter. Above one line a cold root loop searches each line with
  the ranked moves excluded through the existing root restriction, keeps the
  ranked lines in score order, and takes `bestmove`, ponder and the time
  signals from line 1; helpers search one line and do not vote. At the
  default nothing moved: both fingerprints, the depth-10 `info` stream on
  both arms, pooled NPS +0.62% [−0.29%, +1.18%]. Two defects the frozen
  contract did not name were found and fixed before commit: lines after the
  first searched a ply shallower than reported (the excluded stored root
  move fed IIR; fixed as Stockfish and Reckless do, by not storing later
  lines' root result and giving them their own root TT move), and a stopped
  depth filled unsearched lines from root records carrying fail-low bounds
  (found in a 4-thread `go infinite` session; fixed to use the last
  completed depth's reported lines, with a node-stopped regression test).
- **2026-09-14 — PLAN B.2.1 CLOSED, RAR-S73: the selectivity core implemented
  behind `b2core` and accepted by its reviewer.** Sixteen commits: the
  `Searcher` split (ticket 0), the diag-only decision trace, the umbrella,
  then tickets 1–8 in the handoff's order (threats and stack producers; TT
  eval store, node-typed cutoff, five-bit age and replacement refusal;
  threat-keyed histories and the staged picker with shadow continuation
  corrections; correction tables and the corrected-eval formula; razoring,
  reverse futility and hindsight; move-loop pruning with direct checks
  surviving the skip; late-move reductions in the donor's shape; the history
  update policy), tests and CI. Off arm exact at every commit (7,601,220 /
  EBF 2.474, pooled NPS −0.13%); candidate 4,706,910 / EBF 2.391 unfitted
  with 80 `CoreParams` coordinates. Three defects found by the cluster's own
  tests and instruments (rule-50 damping stored with the eval, the quiet skip
  dropping a late mating check, a budget-chaotic KBNK anchor). A separate
  reviewer (`analysis/b21_review_2026-09-14.md`) upheld the four resolutions,
  found no defect, and left a speed warning for B.2.2: a single-build screen
  read the candidate at about 0.71x of the off arm against a 0.90x pooled floor. B.2.3 and B.2.4 are
  registered with B.0's predictions verbatim; no game has been played.
- **2026-09-14 — PLAN B.2.0.1 CLOSED, RAR-M53: the documents restructured, each
  to one purpose.** The two retired trackers were recovered and archived
  (the review had called one lost and the other a duplicate; neither was);
  PLAN's closed leaves became one line each with their text archived;
  EXPERIMENTS became one row per experiment with prose records in
  `analysis/ledger_records_2026-09-14.md`; PROCESS kept procedures and took
  the independence boundary and the registration template; `analysis/` got
  an index and an archive; `check_guide.py` fails on dead paths in current
  documents; GUIDE and AGENTS were shortened, AGENTS after the maintainer
  approved the draft. The ticket that untracked six logo variants was
  reverted at the maintainer's instruction: logos stay tracked. The same
  session withdrew B.0's null-calibration hold, which contradicted RAR-M03.
- **2026-09-14 — PLAN B.2.0 CLOSED, RAR-P25: the architecture review's twelve
  upgrades landed behaviour-neutral.** The review
  (`analysis/architecture_review_2026-09.md`, RAR-M51) found the layering
  sound and the weight in comments, public surface and duplication. The
  upgrades: dead aliases and counters deleted; visibility narrowed to what
  external crates use, one move-generation API, private `Board` fields; one
  definition each of the duplicated helpers; a tagged `EngineCommand` with its
  own `ClearHash`; an `InfoSink` output port for the search; the table's
  replacement policy written once over both backends (NPS +0.04% on its own);
  the texel tuner as its own Cargo workspace; a tools index; retired step
  numbers removed from the owned source, configuration and tools. Fingerprint
  7,601,220 / EBF 2.474 exact at every engine commit; pooled NPS +0.21%
  [−0.34%, +0.68%] against the B.1 pool. The `Searcher` split it designed went
  to B.2.1 as ticket 0.
- **2026-09-14 — PLAN B.1 CLOSED, RAR-P24: the search restructure, exact
  fingerprint and 6.30% faster.** Seven engine commits split `search.rs` into
  `src/search/` modules, introduced `NodeType {Root, Pv, NonPv}`, `ThreadData`,
  `SharedContext` and a sentinel `PlyArray` stack, removed the 44 parameters
  inert at default, the root-confidence subsystem, the SMP iteration skip and
  TT provenance (`evidence.rs`), and re-keyed the diagnostic counters. Every
  commit reproduced 7,601,220 / EBF 2.474 on magic and PEXT with all 40
  positions identical; the B.0 section 11 baselines reproduced exactly; pooled
  PGO NPS +6.30% [+5.78%, +6.84%], the removed per-node work. RAR-S65–S69 were
  superseded by B.2.
- **2026-09-13 — PLAN B.0 DONE, `NO_CHANGE` to source, RAR-M50: the search
  programme's investigation.** `analysis/search_programme_2026-09-13.md`.
  Rarog's branching factor over depths 4–14 is 1.630, below the oracle's 1.736
  and Reckless's 1.697, so the deficit is not per-ply growth; it is decision
  quality at a fixed budget (WAC at 100k nodes: oracle 242, Reckless 224,
  Rarog 200; median depth at 300k nodes 16 against 19). 46.7% of LMR
  reductions land in quiescence and 1.3% are re-searched. Decisions: node
  types with runtime `cut_node`; `ThreadData` and `SharedContext` without
  changing table ownership; `evidence.rs` deleted; frozen handoffs for B.1–B.3
  and B.2's prediction (+35 Elo after fitting, 90% [+5, +70]).
- **2026-09-11 — PLAN A.9 DONE: Rarog 2.4.0 released, and PHASE A IS CLOSED.**
  `dev` squashed into `master` as one `Version 2.4.0` commit, which ran the CI
  matrix for the first time on the 1.98.1 pin and **discharged that standing
  hold**; the tag then triggered the release CI and its per-tier PGO assets,
  each `verify-isa` clean with the `bench 13` fingerprint reproduced. The
  release is licensed by **RAR-E16: +54.77 ± 17.04 Elo over 2.3.2**, H1
  accepted at 742 games, with a 400-game 4T direction check at +79.53 ± 21.21
  and zero forfeits — and the ledger's own caution stands, that an SPRT which
  stops at 4.6% of its cap reports an effect biased upward, so the honest
  reading is "clearly and substantially positive, magnitude not settled".
  **What 2.4.0 contains**, each individually gated: the ProbCut move filter
  (+15.44 ± 8.06), root-only LMR relief (+2.33 ± 1.85 over 56,928 games), two
  complete HCE refits (+22.04 ± 7.51 and +11.81 ± 5.33), tablebase-corrected
  training labels (+6.73 ± 3.82) and the board cluster (+12.12 ± 10.17) —
  sequential gates under different baselines, **not additive**. Plus the SEE
  and boundary repairs, the KBN-K mate drive (19.4% → 96.9% conversion), the
  `go`-parse clock origin, the startup CPU advisory, argv-as-commands and the
  `help` command. **Phase A's lasting output is not the release but the
  instruments**: a document set a checker keeps honest, and four baselines on
  the released binary that Phase B and C are measured against.

- **2026-09-11 — PLAN A.7 and A.8 COMPLETE: 2.4.0 bumped, all four baselines
  measured on it.** The version bump moved `Cargo.toml` to 2.4.0
  with `bench 13` unmoved at **7,601,220 / EBF 2.474**, and A.8 then measured
  the released engine rather than a predecessor of it. **A.8.1 (RAR-M45)**,
  twelve engines, 600 games per pair, 39,600 games, **zero forfeits and zero
  crashes**: Houdini 3 −224, Critter 1.6a −184, Houdini 1.5a −179, Fritz 16
  −147, Rybka 4 −99, Basilisk 1.10.0 −23, Basilisk 1.9.3 **−9**, Rarog 2.3.2
  **+70**. Two frozen predictions scored 4-of-6 and 3-of-3, both misses in the
  direction of Rarog being stronger, and the ±40 drift check passed on all
  eleven unchanged opponents. **A.8.2 (RAR-M46)** then refuted its own
  prediction *in sign*: 4T deficits are 26 to 75 Elo **smaller** than 1T
  against three of four targets, Rarog beats Basilisk 1.10.0 at 4T (**+25**)
  having lost at 1T, and the performance rating is 3034 against a frozen 3003.
  **A.8.3 (RAR-O03)** put G(0) at **−247.97 ± 10.89** with the evaluation
  proved constant three ways, and found the depth gap is only **0.97 ply**
  (corrected 2026-10-03 to 1.4 non-mate plies: the reading mis-attributed
  Black-to-move openings; RAR-O03 carries the correction) — so
  most of a 248-Elo deficit is decision quality, not depth, which corroborates
  the matched ablation from an independent direction. **A.8.4 (RAR-M48)** set
  the speed baseline at **3.19 MNPS** pooled median with the instrument
  resolving ±0.2%; its first attempt was discarded because the host was at
  12–16% CPU, and re-measuring the same binary idle moved it 2.3%. **Two
  planning consequences:** D.2's premise is contradicted and the leaf needs
  re-scoping against modern engines, and E.2's binding arm is **1T, not 4T**.

- **2026-09-10 — PLAN A.3.3 to A.6 CLOSED.** The time-forfeit repair started
  the search clock at `go` parse as both donors do: RAR-R11 measured **zero
  forfeits in 10,000 games** at −0.69 ± 3.62, and the competing overhead-sweep
  explanation was refuted at −81. **A.4** fixed what the universal-binary
  investigation found in the system actually shipped — the `cc` 1.3.0 → 1.4.5
  bump with the MSRV lockstep repaired (RAR-P21), a startup CPU advisory for
  the slow-PEXT trap, the measured `pext`-over-`base` figure of **+6.65%**
  (RAR-P22, showing chaining had overstated it by 0.50 pp), README asset
  guidance carrying those numbers, and argv handling so `rarog bench 13` no
  longer exits 0 having done nothing. Every A.4 change reproduced 7,601,220.
  **A.5** rebuilt the conversion instrument on PGN rather than Colosseum and
  reproduced its seed exactly (RAR-M47); **A.6** concluded that **Phase A
  refactors nothing**, handing its findings to B.1 and C.1.

- **2026-09-10 — Deleted-branch arms preserved.**
  An audit of every SHA cited in
  this file found 122 tokens: 84 reachable, 9 not our commits or already gone,
  and **29 dangling** — cited by a row but reachable from no branch or tag. Six
  were experiment arms with a tight, meaningful diff; their patches now live in
  `analysis/arm_patches/`, each verified to apply to a reachable baseline and to
  depend only on blobs that survive a prune. Thirteen touched no `src/` file and
  needed nothing: their content is already in the documents they edited. Nine sit
  deep on a 113-commit line that forked from `a5fd288` and was never merged, so a
  diff to any reachable base is a whole-branch snapshot rather than a recipe;
  those rows are closed findings, and RAR-S20, the only one with a
  parameter recipe, already carries its seven values and both fingerprints inline.
  That line is unreachable from refs but still held by the reflog, so `git gc`
  does not remove it. `analysis/arm_patches/README.md` has the detail.

  **Three cited SHAs were already gone before this audit** — two in RAR-P16
  and `7693010` (RAR-S54). All three rows anticipated it and
  carry their recipes, which is why nothing was lost.
- **2026-09-09 — Test-engine store cleared.**
  `tools/test_engines/` held 183
  executables, 181 of them built on the retired 1.97.1 pin and 73 of those with
  no manifest at all, so they could not be used in a gate anyway — `sprt.ps1`
  refuses a pair whose compilers differ and warns when equality is not
  checkable. All of them were deleted on maintainer instruction after the A.3.1
  bump; rows that cite a path under `tools/test_engines/` now rest on their
  recorded recipe and fingerprint, which is what the ledger's own rule requires
  of them. Rebuild from the row when a binary is needed again. **Kept:** the two
  RAR-E16 gate arms, `tools/test_engines/ablate/` (the frozen matched-ablation
  oracle and its HCE glue, which B.9 still needs and which is not cheaply
  rebuilt), and `rarog-43b-cand.diff`, a recipe rather than an artifact.
- **2026-09-09 — PLAN A.1 to A.3.2 CLOSED: the reset itself.** New PLAN, GUIDE
  and HISTORY with the Phase-4 line archived and a mechanical checker
  (`check_guide.py`); twelve superseded tracked files removed; seven branches
  tagged and deleted with the oracle package archived; and a 42-parameter,
  55-seed feature inventory. The toolchain was pinned to **1.98.1** and
  qualified behaviour-neutral (RAR-P18). **RAR-E16, the consolidation release
  gate, accepted H1 at 742 games: +54.77 ± 17.04 Elo over 2.3.2**, with a
  400-game 4T direction check at +79.53 ± 21.21 and zero forfeits. Its lower
  bound of +37.73 cleared the section-4 rule, licensing **2.4.0**.

- **2026-09-09 — PLAN 4.11b.18 CLOSED, RAR-M42; SECTION 4.11b COMPLETE:**
  endgame evidence refreshed against the accepted board head. Layer-1 theory is
  identical on all 19 families — no clean win newly discarded — and floors PASS
  on both arms, the 4.11 head reproducing the registered aggregate exactly.
  The registered 4.12 order was **rederived** and reproduces
  `endgame_ranking_v2.json` across all twenty families, with the accepted head
  matching, so no renumbering is needed. Conversion alone would have said
  "nothing changed": its four families are bare-king and byte-identical, while
  the frozen corpus splits 34.5% of both-sides positions differing against 0.0%
  bare-king, because SEE fires only where captures exist. Evidence versioned as
  `endgame_drawn_census_v2.json` and `endgame_truth_baseline_v2.json`; every v1
  artifact and the floors file untouched. Owed: KRP-KB win-preserving -2.2 SE,
  non-blocking, owner 4.12.6. 4.12.1 is next.

- **2026-09-08 — PLAN 4.11b.17 ACCEPTED, RAR-E15:** the integrated 4.11b board
  cluster passes its playing gate. H1 accepted at **1,950 games**, 12% of the
  16,000 cap: Elo **+12.12 +/- 10.17**, nElo **+18.40 +/- 15.42**, LLR 2.96 of
  +/-2.94, LOS 99.03%, W-D-L 530-958-462, one timeout at 0.051% (below RAR-M14's
  floor). Bounds `[-5,5]` and every setting were registered before games and
  match the run manifest exactly. **The registered prior was badly wrong** — it
  predicted -4 to +4 nElo by treating a +10.14% node increase as a tax, but the
  tree grew because the search stopped pruning incorrectly, which is the
  opposite sign from widening a search. **RAR-M10 predicted 1,925 games against
  1,950 actual**, validating it outside its stated +/-6 nElo range. Magnitude is
  imprecise at +/-10.17 Elo and no subcomponent is credited. The development
  fingerprint 7,601,220 / EBF 2.474 now has its integrated verdict and is the
  accepted foundation for 4.12. 4.11b.18 is next.

- **2026-09-08 — PLAN 4.11b.16 QUALIFIED, RAR-M41:** the integrated board
  cluster banks **+1.421%** whole-search NPS, 95% [+0.953%, +1.764%], under
  production pooled-PGO settings on a verified-idle host, with behaviour
  identical to the baseline throughout. A null pair of two same-revision PGO
  builds measured +0.222% [-0.130%, +0.630%], confirming the instrument is
  unbiased and setting the effective floor empirically rather than by
  assertion. 91/96 pairs faster, max host busy 9.11%. Correctness matrix passed
  in full, including 72 tests under the PEXT backend and the fingerprint on all
  six binaries. Projected half-width ~0.5%, measured 0.405% — a calibration hit
  after RAR-M33's miss. No Elo claimed; the playing gate is 4.11b.17, which is
  next.

- **2026-09-08 — PLAN 4.11b.15 closed `NO_CHANGE`, RAR-M40:** all four draw
  policies kept, each dispositioned independently with its own retry trigger.
  RAR-S18's two losing arms do not isolate any single part, and that is stated
  rather than glossed. Cross-null repetition resolves structurally: the full
  hash includes side to move so crossing a null yields only false negatives,
  and the arbiter path never sees nulls at all. Partial root-awareness already
  exists via the `ply > 0` guard. Key separation audited clean and now pinned
  by two tests; proving the identity test live took three sabotage attempts.
  Engine untouched at 7,601,220 / EBF 2.474; debug 282 / release 283, fmt and
  Clippy clean. No games. 4.11b.16 is next.

- **2026-09-08 — PLAN 4.11b.14 closed `NO_CHANGE`, RAR-M39:** no larger
  representation change is justified. No board region exceeds 6.7%, so the
  leaf's own gate for opening an implementation is not met. Six type boards
  would save 48 bytes of a 264-byte Board that was never near a cache boundary,
  while taxing 208 `pieces()` sites, 102 of them in the 29.49% eval region.
  Per-ply state copying would cost 33 KiB against the current 3 KiB and leave
  L1. Legality is already amortized at 517:1 fast-to-full check calls. Only a
  compile-time footprint guard was added, proven live by adding a field.
  Neutral at 7,601,220 / EBF 2.474; debug 280 / release 281, fmt and Clippy
  clean. No games. 4.11b.15 is next.

- **2026-09-08 — PLAN 4.11b.13 done, RAR-M38:** the change reserves `MAX_PLY`
  of history headroom on the root before the hot path, with worker clones
  inheriting it through `Board::clone`'s capacity preservation. The gap was
  real but invisible to the instrument that looked for it: peak depth is
  game plies plus search depth, so an ordinary 64-move game reallocates on the
  next search, yet RAR-M30 saw zero growth because bench starts every position
  from FEN with empty history. `is_legal` audited and found to have no
  production callers; its canonicalization trap is now documented and pinned.
  Five contract tests, the clone one proven to fail on regression. Neutral at
  7,601,220 / EBF 2.474; debug 280 / release 281, fmt and Clippy clean. No
  speed claim, no games. 4.11b.14 is next.

- **2026-09-08 — PLAN 4.11b.12 closed `NO_CHANGE`, RAR-M37:** king-square
  caching is not prototyped. The refreshed profile reads the lookup at 0.502%,
  whose 2x-local ceiling of 0.25% is two to four times smaller than the
  measured width of the instrument that would have to accept it, so the best
  possible version cannot be distinguished from zero by any budget used here.
  No floor was declared, deliberately: the number was already exposed twice and
  a threshold chosen now would be fitted to the result. `king_sq` is one
  bitboard load plus a tzcnt; a cache would add maintenance across castling,
  undo, worker cloning and consistency reconstruction for at most a quarter of
  a percent. No engine change, no games. 4.11b.13 is next.

- **2026-09-08 — board profile recipe recovered and refreshed, RAR-M36:**
  RAR-M30's per-sample attribution turned out to be a side effect of xperf
  failing to find the PDB, which a later fix then fixed — silently switching the
  report to per-function aggregation and making the summarizer resolve function
  END addresses while reporting "100% resolved". The recipe is to deny xperf
  symbols deliberately (empty symbol path AND symcache AND no adjacent PDB).
  Refreshed shares at head: make/unmake 6.677% (was 7.143%), SEE 5.239%,
  generation 6.556%, check queries 5.179%, king square lookup 0.502%. The drop
  in make/unmake is 4.11b.9, measured by an instrument that knew nothing about
  it. A stale `piece_relocation_helpers` marker was fixed for `::move_piece`.
  Per-function view shows `see_recapturer` 4.35% vs `see_ge_impl` 0.87%,
  supporting RAR-M35's redirect. No engine change, no games.

- **2026-09-08 — PLAN 4.11b.11 closed `NO_CHANGE`, RAR-M35:** incremental SEE
  attacker maintenance was built, proven correct and still rejected. `bench 13`
  exact, all 41 external fixtures passing, and a debug equivalence assertion on
  every SEE call -- proven live by deliberate sabotage -- held across 275/275
  debug tests. But the registered stage-1 screen measured `threshold SEE only`
  at -2.92 / -10.42 / -0.69%, zero rounds up against a required +5%, so stage 2
  never ran and the change was withdrawn. A leaf premise was wrong: the two
  per-step `attackers_to_color` calls are not duplicates -- the second is the
  mandatory per-candidate king-legality test, which is where SEE cost actually
  sits and where future work should aim. No games, no Elo. 4.11b.12 is next.

- **2026-09-08 — PLAN 4.11b.10 closed `NO_CHANGE`, RAR-M34:** shared pin/check
  state is not worth building because there is nothing left to share.
  `compute_pinned` and `check_info` query different king squares against
  different slider colours; SEE king safety runs on the evolving exchange
  occupancy, where reuse is barred by the 4.11b.5 contract; and one pinned set
  per node across capture/quiet stages already exists (422,246 staged quiet
  generations at zero extra `compute_pinned`). Activation is low anyway:
  0.274 and 0.295 calls per node against SEE's 0.993. Counters exact at stride
  1 with nodes unchanged at 7,601,220. No ETW re-profile requested — it needs
  elevation and cannot change a structural finding. No code, no games, no Elo.
  4.11b.11 is next and owes an SEE re-baseline.

- **2026-09-07 — PLAN 4.11b.9 ACCEPTED, RAR-M33:** the change fuses ordinary
  quiet relocation behind `Board::move_piece`. Behaviour-neutral — both builds
  fingerprint 7,601,220 / EBF 2.474 and 640/640 paired root answers match
  including full PV and ponder. Isolated make/unmake +16.33/+17.30/+19.32%;
  full-search median +0.876%, 95% [+0.050%, +2.055%], excluding zero on a
  verified-idle host (max 11.80% CPU busy). Debug 275 / release 276 tests, fmt
  and Clippy clean. Interval half-width came out at 1.003% against a registered
  0.33–0.46% — a power-projection miss, recorded. No Elo claimed; PGO
  qualification is 4.11b.16 and the playing gate 4.11b.17. 4.11b.10 is next.

- **2026-09-07 — RAR-M32 VOIDED (superseded by RAR-M33):** the earlier
  measurement ran while a Manta SPRT held the host at ~50% CPU busy; the same
  baseline code re-measured 40.7% faster once idle. Its `NO_CHANGE` disposition
  is withdrawn. The harness recorded that load and nothing asserted on it, so
  the runner now fails on host load instead of annotating it. Retained below
  with explicit supersession rather than deleted.

- **2026-09-07 — PLAN 4.11b.9 originally closed `NO_CHANGE`, RAR-M32 (VOID):** the fused
  ordinary-relocation path was semantically exact (both builds 7,601,220 /
  EBF 2.474; 240 paired root answers match including full PV and ponder) and
  gained +16.28/+15.21/+15.27% on the isolated make/unmake primitive, but its
  full-search median of +1.016% carried a bootstrap interval of -0.450% to
  +3.609% and failed the rule frozen before timing. Emitted code
  grew (`make_move_inner` 468 -> 568 instrs), so LLVM was not already fusing
  it; the miss is instrument power, not mechanism. Production path withdrawn,
  `src/` byte-identical to the baseline; per-piece-class test retained.
  Debug 275 / release 276 tests, fmt and Clippy pass. No games.
  4.11b.10 is next; a powered retry belongs to 4.11b.16.

- **2026-09-07 — PLAN 4.11b.8 closed by withdrawal, RAR-M31:** the withdrawal
  restores the prior pin calculation and retains the independent oracle.
  This supersedes the retention below, not the historical local gains; useful
  whole-search value remains uncertain. Debug 274 / release 275 tests, fmt,
  Clippy, fresh before/after fingerprints and 20 profile identities pass.
  No new timing/games. 4.11b.9 is next; conditional retry belongs to 4.11b.10.

- **2026-09-07 — measured work within PLAN 4.11b.8, RAR-M31:** simplified pin discovery;
  local legal/capture/staged generation gains 8.54%/11.43%/7.41%.
  Generic/PEXT search estimates +0.57%/+1.45% are inconclusive. Debug/release,
  independent board/pin oracles, PEXT checks, fmt and Clippy pass; fingerprints
  and 480 paired root answers match. Strength gate remains 4.11b.17.
  Evidence: `analysis/movegen_2026-09-07.md`. Leaf remains open: the later
  research contract requires a prospective whole-search floor absent from
  this run. Next is 4.11b.8 research disposition, before 4.11b.9.

- **2026-09-07 — PLAN 4.11b.7, RAR-M30:** profiled 20 frozen roots in five
  actual-search cohorts. Native samples put generation/legality at **6.751%**,
  make/unmake at **7.143%**, check queries at **5.177%**, and SEE at **5.304%**
  of full process time. Sixty instrumentation-off searches match their recorded
  depth, seldepth, nodes, score and best move; PV and ponder were not compared.
  The 30.6M diagnostic nodes show checked make dominates plain make and history
  grows zero times. Evidence: `analysis/board_search_profile_2026-09-07.md`.
  Next is 4.11b.8.

- **2026-09-07 — PLAN 4.11b.6, RAR-M29:** added neutral board-owned SEE
  values, proved production identity and the benchmark wire, and restored the
  normalized three-engine SEE comparison. All adapters agree on values and ten
  verdicts; medians are **44.923/58.335/40.823 M captures/s** for Rarog/
  Basilisk/Reckless, with Rarog's 12.20% scatter recorded. Full engine/tool
  checks pass; no fitting or games. Evidence:
  `analysis/see_value_injection_2026-09-07.md`. Next is 4.11b.7.

- **2026-09-07 — PLAN 4.11b.5, RAR-M28:** repaired evolving SEE legality,
  selected-king handling and recapture promotion accounting.
  All 41 independent fixtures and 1,802-capture parity checks pass; complete
  debug/release suites, Python, fmt and Clippy pass. Production fingerprint
  **7,601,220 / EBF 2.474**; playing qualification remains at 4.11b.17.
  Evidence: `analysis/see_repair_2026-09-06.md`. Next is 4.11b.6.

- **2026-09-06 — PLAN 4.11b.4, RAR-M27:** inventoried every SEE caller and
  special-move policy; added 18 external legal capture-tree fixtures. Confirmed
  king parity debt and found newly created pin/recapture-promotion defects;
  all three have failing acceptance tests owned by 4.11b.5. Eight Rust tests
  pass per profile (three explicit debt ignores), five Python checks and
  fmt/clippy pass. No engine code changed. Contract/evidence:
  `analysis/see_contract_2026-09-06.md`. Next is 4.11b.5.

- **2026-09-06 — PLAN 4.11b.3, RAR-M26:** made malformed non-ASCII UCI move
  tokens reject before byte indexing, retaining the controlled fatal UCI
  position policy instead of panicking. Defined `u16` fullmove saturation at
  65,535 for real/null black moves, with both colors and undo paths tested;
  65,536 is rejected. Debug/release suites, fmt and clippy pass; exact
  default-feature `bench 13` remains 6,901,489 / EBF 2.458. Next is 4.11b.4.

- **2026-09-06 — PLAN 4.11b.2, RAR-M25:** added the versioned board-v2
  external-oracle corpus and isolated benchmark without changing the frozen
  cross-engine v1 benchmark. The ten cases cover checks/evasions, EP,
  promotions, all castles, sparse material and long histories. Rarog's
  identity/perft/divide/state paths, magic/PEXT coordinate rays and a
  zero-allocation guard pass; the structural preflight negative controls reject
  wrong moves, work and state. Raw samples and a full local manifest are at
  `analysis/artifacts/board-v2-20260906/`. No engine or strength claim. Next
  is 4.11b.3.

- **2026-09-06 — PLAN 4.11.10, RAR-M24:** reran preserved RAR-E08
  baseline/head and RAR-E08/E12-candidate binaries through the repaired v2
  truth runner. RAR-E08 aggregate conversion is corrected from its invalid v1
  value to 1255/1372 -> 1254/1372; the KQ-KP 400-position regression survives
  exactly at -3.79 pp. RAR-E12 aggregate conversion is 1254/1372 ->
  1278/1372, but its KQ-KP conversion is 96/98 -> 94/98 despite improved DTZ
  progress. RAR-E11 is superseded in full: reference 1361/1372, current head
  1276/1372, reference worse in no family. The archive is self-reproducing at
  `analysis/artifacts/conversion-claims-correction-20260906.zip`; no engine
  change or strength claim. Next is board work at 4.11b.2.

- **2026-09-06 — PLAN 4.11.9, RAR-M23:** paired the archived 4.9a.4 reports
  over their identical 19-family cohort and established the mate drive's
  promotion closure. Six families change; KBP-KB and KBP-KN each fall one net
  conversion and now carry debt at 4.12.7/4.12.9. The old material-shed
  instrument makes this a historical causal matrix, not current conversion
  floors. Preserved reports, derivation and matrix in
  `analysis/artifacts/mate-drive-promotion-closure-20260906.zip`. No engine
  change, game or strength claim; its remaining conversion correction completed
  later as RAR-M24.

- **2026-09-06 — PLAN 4.11.8, RAR-M22:** audited all 1,202,619 source games
  for `hce-v2` and the `hce-v3` source of `hce-v3-tb`, at the hash-pinned
  8,000-node datagen budget with 3–6-man Syzygy. Raw game-result contradiction:
  hce-v2 26,316/134,948 clean wins (4.39% of all games); hce-v3 source
  54,186/266,490 (8.99%). `hce-v3-tb`'s 125,643 corrected ≤6-man rows remain
  distinct from this game-level instrument. Preserved reports/provenance in
  `analysis/artifacts/datagen-label-audit-20260906.zip`; 19 audit-tool tests
  passed. No engine change or strength claim. 4.13.1 owns row-level lineage.

- **2026-09-06 — PLAN 4.11.7, RAR-M21:** completed the authorized
  60k/200k/600k conversion bracket, all 19 families and both engines.
  Net reference deficit 85/27/16 of 1372 initially won starts. Both historical
  60k reports reproduced exactly. Preserved six reports, paired FEN changes,
  provenance and validation in `analysis/artifacts/budget-transfer-20260905.zip`.
  Debug/release tests, fmt, Clippy and 156 tooling tests passed. No engine
  change. 4.11.8 later completed as RAR-M22.

## Closed work through 2.3.2

Phases 0–3 built the engine, the harness, the correctness programme, the
search wave and the reproducible build/CI/PGO line, through 2.3.0 and the
2.3.1 ARM64 patch. The closed Phase-4 line shipped 2.3.2: broad selectivity
fit **+15.33 ± 7.34 nElo**, zero-reduction LMR floor **+9.13 ± 5.45 nElo**,
anchored Texel refresh **+11.56 ± 5.19 Elo**, the NMP mate-score clamp as a
correctness repair, AArch64 TT prefetch at **+1.42% NPS**, and the executable
ISA contract. Those three strength results used different estimators and are
not additive.

**Its item numbers 4.0–4.10 are retired** and are not reused by later
trackers. Ten abandoned parameters were removed with their accepted defaults
hardwired at the call sites; the root-gap observation stays in diagnostics but
cannot enter root confidence, because null-window rival scores made it
degenerate. Full detail and the retained-inert ownership table are in section 3
of docs/archive/PLAN-phase4-2026-09-09.md.
