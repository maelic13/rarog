# RAR-P69 — D.21's count: the work the search does and never reads, the quiet stage first — REGISTERED 2026-12-01, before the counting build; READ 2026-12-01: the quiet stage's work is read, D.21 `NO_CHANGE`; REVIEWED 2026-12-01: confirmed for the quiet stage, D.21 reopened by RAR-P70

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the agent, before the counting
  binary was built or D.16.3.1's samples were split inside the quiet stage.
  The read is the agent's: counts and a re-reading of existing samples,
  nothing timed, no games.
- Disposition: observation — read 2026-12-01: the quiet stage's work is read (a stage searches 2.4 of its 21 quiets; one in eleven makes none); no item clears its floor but N1, the key hint after the pruning rules (0.61%), which reverses D.7.8.12's item 1b (+1.12%) and is refuted by it; B2 dropped on three violations; D.21 closes `NO_CHANGE`. Reviewed 2026-12-01 (`analysis/d21_review_2026-12-01.md`): the reading of the quiet stage and the key-hint decision stand; D.21 was reopened the same day on an item outside the stage (RAR-P70).
- **Kind:** a zero-game census for a research leaf (PLAN D.21), by RAR-P63's
  method. Evidence layer: call counts and shares of CPU samples. They are
  not NPS and not Elo, and a bound from them is a ceiling, not a prediction
  of a read.
- **Baseline:** `d21` at `dc8a179`, engine source of `master` at `0c0e9ec`
  (`git diff 0c0e9ec dc8a179 -- src` is empty), `bench 13`
  **3,694,298 / EBF 2.324**.

## The question

PLAN D.21 asks what the kernel computes and never reads, the quiet stage
first: 14.5% of D.16.3.1's samples (generation 2.69%, scoring 11.80%), 0.257
stages a node of 19.8 quiets each, about one scored quiet in eight handed to
the search (RAR-P63's totals). Read in source at the baseline:

- The move loop's picker generates and scores every quiet when the stage is
  reached (`picker.rs`, `GenerateQuiets`): the node's quiet context (four
  slider loops among its maps) and six table reads a quiet.
- Late-move pruning and quiet futility (`rules.rs`) each skip the quiet
  they fire on and set `skip_quiets`, which ends the stage. Both read the
  quiet's pruning history (the quiet table and the one- and two-ply
  continuations), both rise with it (`lmp_history` 73, `fp_history_16` 436),
  and both exempt a move that gives direct check. So the first quiet a
  pruning rule meets is the best-ordered quiet that gives no direct check,
  and its fate depends on every score.
- Futility fires on the table's quiet move too, before any stage.
- Quiescence in check generates quiet evasions through the same picker; the
  root scores its quiets once an iteration in `score_root_moves`.

## The four questions (AGENTS)

- **Mechanism.** None is changed here. The census prices these items:
  - **Q1, the stage skipped before generation (B1).** At the moment a stage
    is generated, late-move pruning or futility evaluated with the largest
    pruning history any quiet can have (8,192 + 2 × 15,320 = 38,832) and the
    move count the first quiet will get would prune any quiet that gives no
    direct check. Then every quiet but the direct checks ranked above the
    first other quiet is dropped anyway. Skipping the stage drops those
    checks too and changes futility's returned value (it reads the first
    quiet's history): a playing change.
  - **Q2, scoring skipped after generation (B2).** The same test with the
    largest pruning history among the stage's own quiets that give no direct
    check, read before any is scored. Generation is still paid, and the
    three table reads a quiet that the bound needs. A playing change, for
    the same two reasons.
  - **N1, the key hint after the pruning rules.** The move loop and
    quiescence ask the table for a move's child before their pruning rules
    (RAR-P63: 31.6% of hints for moves pruned before the make, 0.61% of the
    samples). Asked after the rules instead, no answer changes: neutral.
  - **N2, the quiet context's slider maps built only for a piece that has a
    quiet.** The bishop's offense map loops over the opponent's rooks, the
    queen's over their loose bishops and rooks; a stage with no bishop (or
    queen) quiet reads neither. Neutral (H.4's lead from the Basilisk check).
  - **N3, the table cut's threat maps.** A table cut that rewards a quiet
    builds the threat maps, and the node builds them again when the cut does
    not return. Neutral.
  - Reported, not an item: the evaluations a node and their callers
    (D.16.3.1's unknown), the threat-map builds a node, and every stage that
    makes no quiet and ends on a pruning rule (the population a perfect
    advance test would take: an oracle, not an option).
- **Interactions.** The counters observe and steer nothing. B2's scan reads
  history and the node's check masks, which it shares with the move loop
  (same values; a count of check-mask builds would move, and none is read
  here).
- **Invariants.** The counting build reproduces the fingerprint, and each
  family of site counters sums to a counter the tree or D.16.3.1's probes
  already hold (the wire, below).
- **Falsifier.** For B1 and B2: a quiet that gives no direct check passing
  both rules in a stage the bound marked (`d21_m_b1_violations`,
  `d21_m_b2_violations`). One such quiet refutes that bound, and its item is
  dropped.

## Instrument

- **Patch.** `analysis/arm_patches/d21-rar-p69-counts.patch` (SHA-256
  `5fad317c3d0f66d00fa5c8ecfe325ea6a8e324325d711b0bd42f81976faa318d`), 67
  counters behind the existing `diag` feature in seven files, one of them
  new (`src/search/compact/d21.rs`); proved through a temporary index to
  apply to `dc8a179` and give the tree `44a8fc32…`. `cargo check` with and
  without the feature and `cargo clippy --features diag` give no warning. A
  throwaway: it is never committed to the engine.
- **Binary.** `cargo xtask build --tier pext --nopgo --features diag` in a
  detached worktree of `dc8a179` with the patch at `D:/code/rarog-d21` (a
  short path: RAR-P63's first build failed to link at a long one), copied to
  `analysis/artifacts/d21-2026-12-01/` with its hash. Counts do not depend
  on PGO.
- **Workloads.** RAR-P63's two: (1) `bench 13` by `tools/diag/bench_counters.py`'s
  runner; (2) E.0's 281 game positions, one process, one thread, Hash 128,
  `go nodes 150000`, the table carried, by D.16.3.1's `drive_nodes.py`
  unchanged. A bound pairs a share of D.16.3.1's samples with a share of
  work on workload (2), the one the samples were taken on.
- **The samples.** D.16.3.1's 42,055 samples of the PGO pext build of
  `4ea670f`, symbolised again with every inlined frame and charged by the
  frames of the chain: quiet generation; quiet scoring (D.16.3.1's P1) split
  into the quiet context (the bishop's map at line 193 of `movepick.rs` at
  `4ea670f`, the queen's at lines 195 to 197), a quiet's score and the rest
  of the loop; threat maps; the key hint; the evaluation. `4ea670f`'s quiet
  stage is the head's in behaviour (same fingerprint); its code has moved
  since, and D.12.5 and D.12.2.2 made the exchange test and unmake about 1%
  cheaper, so a share of today's time would be a little larger than the
  share read here.
- **Scripts,** frozen with this registration, in
  `analysis/artifacts/d21-2026-12-01/`: `run_counts.py` `e1cfd301…`
  (RAR-P63's, unchanged but its first line), `split_profile.py` `0427701b…`,
  `report.py` `36a2c707…`, `mkpatch_node.py` `7976f2d2…` (the node's,
  quiescence's and the evaluation's hooks; the rest of the patch was
  written by hand).
- **Nothing is timed.** The host need not be idle.

## Wire

- `bench 13` on the counting build reads 3,694,298 and dumps 40 times a
  counter; the game positions dump 281 times.
- On both workloads: every stage that has a quiet ends one way (a cutoff,
  late-move pruning, futility, the list, a stop); the quiet generations of
  the pickers and the root are `board_gen_staged_quiet_calls`; the hints
  less the moves pruned after them are `board_make_plain_calls`, less at
  most two a search; each fire of late-move pruning or futility ends a stage
  or comes before one; the evaluations by site are the evaluations; quiets
  handed over are at least the quiets made.
- On the game positions, when all 281 searches equal D.16.3.1's drive: the
  fires of late-move pruning and futility and the quiets scored equal
  D.16.3.1's probe totals (1,236,821, 4,120,847 and 204,496,421).
- The violation counters are reported with the wire and decide their items,
  not the wire.

## Exposure, stated

Seen before this registration: RAR-P63's record and packet (its totals,
quoted in PLAN D.21); D.16.3.1's packet, its function-level items (P1 11.80%,
P4 2.11%) and its probe totals on the game positions (late-move pruning
1,236,821 of 32,458,199 asks, futility 4,120,847 of 31,221,378, history
pruning 1,467,256, the exchange margin 6,257,874, bad-noisy futility
1,616,855, quiescence's stop 1,108,262 and exchange 2,909,927, quiets scored
204,496,421, noisy moves scored 36,064,529); the pruning seeds and the
history tables' bounds in source. Unexposed: every counter of the patch on
either workload, and the split of the quiet stage's samples.

## Decision (frozen)

A bound is a share of D.16.3.1's samples times a share of work on the game
positions, computed by `report.py`:

- Q1: (quiet generation + quiet scoring) × the share of all scored quiets
  that sit in B1's stages. Q2: quiet scoring × the share in B2's stages.
  Weighting by scored quiets charges the context, a cost a stage, by the
  stage's size; it is a ceiling either way.
- N1: the key hint's samples × the share of hints for moves pruned before
  the make. N2: each map's samples × the share of its live builds (the loop
  has a piece to visit) whose stage has no quiet of that piece. N3: the
  threat maps' samples × the table cut's share of the builds.

1. **A neutral item** at **0.4%** or more is proposed; every proposed one
   goes into one new leaf, D.21.1, `READY_FOR_IMPLEMENTATION`,
   behaviour-neutral, read as one summed change against one baseline by
   PROCESS's pooled read (D.12's lesson). Under 0.4% it is listed.
2. **A playing item** is dropped if its violation counter is not zero. At
   **2%** or more it becomes a new leaf, D.21.2, in `RESEARCH` with a card:
   a playing change registered and gated as `docs/rules/gating.md` requires,
   priced at RAR-M92's rate (2% is about +3 Elo, the size a `[0,3]` gate is
   set for). Under 2% it is listed.
3. **With nothing proposed, D.21 closes `NO_CHANGE`.** The step's own stop
   rule (PLAN D.21) is these two floors.
4. **Void** if a wire fails; the counts are then repaired and taken again
   before any item is read.

**Reported, not deciding:** every rate a node on both workloads; the
evaluations a node by caller and the share the table supplies; threat-map
builds a node; the oracle's ceiling; where each stage ends and at which
quiet.

## PRE-REGISTERED PREDICTION (frozen before exposure)

1. The wire passes and all 281 searches equal D.16.3.1's. 0.8.
2. The move loop's stages: 0.20 to 0.26 a node, 90% to 98% of all quiet
   generations. 0.6.
3. A stage scores 17 to 23 quiets, hands over 2 to 4 and makes 1.0 to 2.0.
   0.5.
4. Stages end on futility 30% to 45%, late-move pruning 8% to 15%, a cutoff
   15% to 30%, the list 20% to 35%. 0.4.
5. Futility ends at the first quiet in 80% to 95% of its ends; late-move
   pruning in 10% to 40%. 0.5.
6. Stages that make no quiet: 45% to 65%, holding 50% to 70% of the scored
   quiets. 0.5.
7. The first quiet handed gives direct check in 3% to 8% of stages. 0.5.
8. **B1 marks under 3% of stages, Q1's bound is under 0.5%, listed.** 0.8:
   at the table's bound futility's value rises by about 1,030 centipawns.
9. **B2 marks 10% to 25% of stages; Q2's bound 1.0% to 3.0%; at 2% or more
   with 0.4.** No violation of either bound: 0.95.
10. The oracle's ceiling: 6% to 9% of the samples. 0.5.
11. **Hints for moves pruned before the make: 28% to 35%; N1's bound 0.5%
    to 0.7%, proposed.** 0.6.
12. The bishop's map live in 60% to 85% of builds, unused in 30% to 50% of
    those; the queen's live in 70% to 95%, unused in 25% to 50%; both maps
    0.2% to 0.6% of the samples; N2 under 0.4%, listed. 0.5.
13. The table cut's builds under 1% of threat-map builds; N3 listed. 0.8.
    Threat-map builds 0.55 to 0.85 a node. 0.5.
14. Evaluations 0.45 to 0.70 a node, quiescence's 45% to 65% of them; the
    table supplies the raw evaluation at 15% to 30% of entries that need
    one. 0.4.
15. **Outcome:** N1 proposed alone, D.21.1; Q2 listed or at the floor; D.21
    does not close `NO_CHANGE`. 0.4.
16. **Most likely failure mode:** futility's value rises 27 centipawns for
    each 1,024 of history, so the largest pruning history among twenty
    quiets clears alpha almost always where the first quiet's does not; B2
    then marks under 5% of stages and only N1 stands.

## Result: the read (2026-12-01)

Read by `report.py` (`36a2c707…`), `run_counts.py` (`e1cfd301…`) and
`split_profile.py` (`0427701b…`), unchanged since registration, on the
counting binary
`rarog-dev-20261201-m-dc8a1795-windows-x64-pext-nopgo-diag.exe` (SHA-256
`fbd7fe65…81632`), built after the registration's commit (`ba889d2`) from
the detached worktree of `dc8a179` with the patch (tree `44a8fc32…`) at
`D:/code/rarog-d21`. The full output is `report.txt`.

**Wire: passed, all 22 lines.** `bench 13` read 3,694,298 and dumped 40
times a counter; the game positions dumped 281 times; **all 281 searches
equal D.16.3.1's** in best move, depth and nodes. On the game positions the
fires of late-move pruning and futility and the quiets scored equal
D.16.3.1's probe totals exactly (1,236,821, 4,120,847, 204,496,421).
Violations: B1 none on either workload; **B2 three** on the game positions
(none on `bench 13`).

| A node (a move made) | Game positions, 40,419,702 | `bench 13`, 3,694,299 |
|---|---:|---:|
| The move loop's quiet stages; share of quiet generations | 0.238; 92.5% | 0.245; 88.8% |
| A stage: quiets scored, handed over, made | 20.93, 3.51, 2.38 | 20.41, 3.53, 2.31 |
| Handed over / scored; made / scored | 16.4%; 11.2% | 16.8%; 11.3% |
| Stages ending on a cutoff, late-move pruning, futility, the list | 31.4%, 13.1%, 43.7%, 11.8% | 33.8%, 15.5%, 35.3%, 15.4% |
| of them at the first quiet handed over | 78.1%, 10.6%, 13.3%, — | 78.8%, 9.5%, 13.5%, — |
| The quiet a pruning or cutoff end falls on, mean | 3.28 | 3.42 |
| Fires before any stage (on the table's quiet move) | 0, 0 | 0, 0 |
| The first quiet handed over gives direct check | 16.8% | 20.8% |
| **Stages that make no quiet; their share of the scored** | **9.0%; 10.9%** | 8.3%; 10.7% |
| B1 (the table bound): stages; scored share; stages making a quiet | 0.59%; 0.92%; 21,163 | 0.36%; 0.49%; 1,025 |
| B2 (the stage's own bound): stages; scored share; making a quiet | 7.49%; 9.13%; 87,000 | 7.21%; 9.46%; 9,834 |
| Context builds: the bishop's map live, unused of live | 70.5%, 53.2% | 73.2%, 67.1% |
| the queen's map live, unused of live | 53.6%, 72.4% | 43.6%, 61.5% |
| Threat-map builds: all, node, table cut, quiescence | 0.850, 0.658, 0.015, 0.177 | 0.859, 0.644, 0.012, 0.203 |
| **Evaluations**: all, the node's, quiescence's | **0.483**, 0.262, 0.221 | 0.500, 0.260, 0.240 |
| Raw evaluation from the table: node, quiescence | 54.3%, 12.4% | 52.7%, 12.3% |
| Key hints; for moves pruned before the make | 1.463; 31.6% | 1.505; 33.6% |
| by late-move, futility, bad-noisy, history, exchange; quiescence's stop, exchange | 2.1, 7.0, 2.7, 2.5, 10.6; 1.9, 4.9% | 2.4, 5.6, 2.5, 3.0, 12.7; 2.0, 5.4% |

D.16.3.1's 42,055 samples, by the frozen split: quiet generation 2.69%;
quiet scoring 11.78% (D.16.3.1's P1 read 11.80%): a quiet's score 9.25%,
the context 2.01% (the bishop's map 0.21%, the queen's 0.12%), the loop
0.52%; threat maps 2.11%; the key hint 1.94%; the evaluation 25.90%.

**Bounds, by the frozen rules (game positions):**

| Item | Bound | By the rule |
|---|---:|---|
| N1 the key hint after the pruning rules | 0.61% (1.94% × 31.6%) | at 0.4% or more: proposed |
| N2 the slider maps only for a piece with a quiet | 0.20% | listed |
| N3 the table cut's threat maps reused | 0.04% | listed |
| Q1 the stage skipped on the table bound (B1) | 0.13% | listed |
| Q2 scoring skipped on the stage's own bound (B2) | — (1.06% without the violations) | dropped: three violations; under 2% either way |
| Reported: every stage that makes no quiet and ends on pruning, known in advance | 1.56% | an oracle, not an item |

**The decision: D.21 closes `NO_CHANGE`; N1 is not made a leaf.** By the
frozen arithmetic N1 is proposed, but it is the exact form D.7.8.12 already
measured and replaced: item 1 put the hint before the push and the make,
after the pruning rules (`1ff6522`), and item 1b moved it up to where the
move is picked, before the rules (`0690de9`), **+1.12% (+0.93 to +1.31)**
by PROCESS's pooled read, accepted
(`analysis/d7812_profile_2026-11-20.md`, PLAN D.7.8.12). N1 undoes item 1b:
its 0.61% is the cost of the pruned moves' hints alone and leaves out the
lead the early hint buys every made move, which that read priced at more
than the whole bound. The registration's search for precedent missed it
(it searched the leaf's terms, not the hint's placement). That is a
refutation by an earlier measurement, not insufficient evidence; the
maintainer may overrule it, and the recipe is one line moved back. The
middle form, the hint after the cheap rules and before the exchange test
(late-move, futility, bad-noisy and history pruning and quiescence's stop,
16.1% of hints), bounds **0.31%**: under the floor, listed. With no item
proposed, the frozen rule 3 closes the leaf.

Reported, not deciding: D.16.3.1's unknown, the evaluations a node, is
**0.483** on the game positions (the node 0.262, quiescence 0.221; the table
supplies 41% of raw evaluations), so the kernel's 107.1 ns of evaluation a
node is about 222 ns a call; Stockfish 16's count is still unread, so
whether its +31.5 ns is a count or a cost stays open. Read after the counts,
exploratory and untested: 402 samples (0.96%) of the context's 845 sit on
one line, the loop that copies four continuation contexts from the stack
(`movepick.rs:225` at `4ea670f`), too many for four loads; skid from the
check-mask call before it is the likely reading, unconfirmed. Untested
too: the three B2 violations are most likely the histories moving inside
the stage, as the searches of the earlier quiets update the same tables,
so a bound taken at the stage's start does not hold to its end.

## PREDICTION CALIBRATION (appended after exposure)

The prediction above is not rewritten.

| # | Predicted | Observed (game positions) | |
|---|---|---|---|
| 1 | The wire passes, 281 searches equal | Passed; 281 of 281 | hit |
| 2 | Stages 0.20 to 0.26 a node, 90% to 98% of generations | 0.238; 92.5% | hit |
| 3 | Scored 17 to 23, handed 2 to 4, made 1.0 to 2.0 | 20.93, 3.51, **2.38** | made missed high |
| 4 | Futility 30–45%, late-move 8–15%, cutoff 15–30%, list 20–35% | 43.7%, 13.1%, **31.4%, 11.8%** | cutoff high, list low |
| 5 | Futility at the first quiet 80–95%; late-move 10–40% | **13.3%**; 10.6% | futility missed, by a factor of six |
| 6 | No quiet made: 45–65% of stages, 50–70% of the scored | **9.0%, 10.9%** | missed, by a factor of five |
| 7 | First quiet a direct check 3–8% | **16.8%** | missed high |
| 8 | B1 under 3% of stages, Q1 under 0.5%, listed | 0.59%, 0.13%, listed | hit |
| 9 | B2 10–25% of stages; Q2 1.0–3.0%; no violation, 0.95 | **7.49%**; 1.06%; **three violations** | stages low; the violation forecast missed |
| 10 | The oracle 6–9% | **1.56%** | missed low |
| 11 | Pruned hints 28–35%; N1 0.5–0.7%, proposed | 31.6%; 0.61%, proposed by the arithmetic | hit; the item refuted by precedent |
| 12 | Bishop's map live 60–85%, unused 30–50%; queen's live 70–95%, unused 25–50%; maps 0.2–0.6%; N2 listed | 70.5%, **53.2%**; **53.6%, 72.4%**; 0.33%; listed | three bands missed, the item hit |
| 13 | Table cut under 1% of builds; N3 listed; builds 0.55–0.85 | **1.8%**; listed; 0.850 | the share missed, the rest hit |
| 14 | Evaluations 0.45–0.70, quiescence 45–65%, the table 15–30% | 0.483, 45.7%, **41%** | the table's share missed high |
| 15 | N1 alone proposed; Q2 listed or at the floor; not `NO_CHANGE` | N1 proposed by the arithmetic and refuted; Q2 dropped; `NO_CHANGE` | missed |
| 16 | Failure mode: B2 under 5% of stages | 7.49%; the failure was elsewhere | missed |

Four of sixteen hit in full, seven in part, five missed.

- **Which assumption failed, items 5, 6 and 10.** I took PLAN's "one scored
  quiet in eight handed over" to mean most stages are thrown away whole. A
  stage hands over 3.5 quiets and searches 2.4; futility fires at the first
  quiet in one end in eight, because the best-ordered quiets carry the
  highest histories and clear its margin. The work is read: the scores
  order the two or three quiets the search makes. A miss in mechanism; the
  instrument was right.
- **Item 7.** Quiet ordering rewards a direct check (`pick_check_square`),
  so a check is first in one stage in six, not one in twenty.
- **Item 9's violations.** I treated a bound on the histories at the
  stage's start as a bound to its end; the search inside the stage writes
  the tables it reads. A miss in mechanism, caught by the falsifier the
  registration set.
- **Item 11 and the outcome.** The number hit; the item was already
  measured the other way. The miss was in the search for precedent, not in
  the count: an item's bound counted its cost and not what its present form
  buys.
- **Confidence.** Items given 0.8 or more: two hit and two missed (the
  violations, 0.95, and the table cut's share of builds).

## Conditional lesson

On this kernel the quiet stage's work is read: the scores choose the two or
three quiets a stage searches, and only one stage in eleven is thrown away
whole. What the stage costs is the price of a scored quiet (D.16.3.1's 9.73
ns against Stockfish 16's 3.31), which PLAN gives to E.5, not work the
search never uses. And a bound that removes work prices only the work: an
item that moves work earlier or later must also count what the placement
buys, from the read that set it.

## Retry trigger

Skipping the quiet stage or its scoring on a history bound: a pruning rule
that reads no history (then B1 is exact for late-move pruning), or a change
that makes most stages end at their first quiet (no-quiet stages above 30%
of stages). The key hint after the rules: a change that makes the make's
table load cheap enough that a profile shows the cluster's first load under
1% of samples, the condition under which item 1b's lead would no longer
pay. In `docs/EXPERIMENTS.md`, section 9.

## Artifacts

`analysis/artifacts/d21-2026-12-01/` (ignored): the binary and
`SHA256SUMS.txt`, the frozen scripts and `SHA256SUMS_scripts.txt`,
`counts_bench13.json`, `counts_games.json`, `drive_games.jsonl`,
`split.json`, `report.txt`, `run_counts.log`, `split.log`, the build, check
and clippy logs, and `SHA256SUMS_run.txt` over the outputs. Tracked:
`analysis/arm_patches/d21-rar-p69-counts.patch`; the registration is
`ba889d2`.

## Review (2026-12-01)

An independent review (`analysis/d21_review_2026-12-01.md`) read the patch
against the source and the outputs again. Nothing above is rewritten; what
it changes:

- **Stands:** the instrument (its counters also equal D.16.3.1's probes
  for the node's and quiescence's threat-map builds and for the
  evaluations, which no wire tied), the reading of the quiet stage, and
  the decision on N1 (item 1b is the exact reverse, on the same rule
  order).
- **Corrected, the sample split:** 235 of the 845 samples charged to the
  quiet context are per-quiet tests inside the scoring loop, which the
  line table puts on the context's last line. The context is 1.45% of the
  samples and a quiet's score 9.81%. The 402 samples read as likely skid
  are those 235, the context's own check-mask build (72) and its four
  stack loads (89). N2's bound does not move.
- **Settled by the source, still untested by intervention:** the B2
  violations can only be the histories moving, since every other input of
  the two rules is fixed or moves toward pruning inside a stage.
- **Superseded, the close:** outside the quiet stage one neutral item
  clears the 0.4% floor (the node's threat maps at nodes that return
  before their moves, 0.55%, RAR-P70), so by this record's rule 1 D.21
  does not close `NO_CHANGE`; it was reopened with D.21.1.
