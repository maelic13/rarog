# RAR-P69 — D.21's count: the work the search does and never reads, the quiet stage first — REGISTERED 2026-12-01, before the counting build

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the agent, before the counting
  binary was built or D.16.3.1's samples were split inside the quiet stage.
  The read is the agent's: counts and a re-reading of existing samples,
  nothing timed, no games.
- Disposition: open — registered 2026-12-01, before the counting build.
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
