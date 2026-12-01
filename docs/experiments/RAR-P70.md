# RAR-P70 — D.21's review: the node's threat maps at nodes that return before anything needs them — REGISTERED 2026-12-01, before the counting build; READ 2026-12-01: 34.65% of the node's builds need no reader, 0.55% of the samples, proposed; D.21 reopened with D.21.1

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the reviewing agent, before the
  counting binary was built. The read is the agent's: counts paired with
  samples already on disk, nothing timed, no games.
- Disposition: observation — read 2026-12-01: the falsifier clean and its control live; 9,210,176 of the node's 26,582,155 threat-map builds on the game positions (34.65%) sit at nodes that return at razoring, reverse futility or a null-move cut with the cut decided without the maps; N4, the maps built where they are first needed, bounds 0.55% of the samples, above D.21's neutral floor; D.21 reopened with D.21.1.
- **Kind:** a zero-game count for the review of D.21's close (PLAN D.21,
  RAR-P69), by RAR-P69's method. Evidence layer: call counts and shares of
  CPU samples. They are not NPS and not Elo, and a bound from them is a
  ceiling, not a prediction of a read.
- **Use:** one decision. The review found a neutral candidate RAR-P69 did
  not price; whether it clears D.21's frozen floor (0.4% of the samples)
  decides between confirming `NO_CHANGE` and reopening D.21 with one leaf.
  The counts on disk give its ceiling and not how much of it survives.
- **Baseline:** `d21` at `864c6da`, engine source of `dc8a179` and of
  `master` at `0c0e9ec` (`git diff 0c0e9ec 864c6da -- src` is empty),
  `bench 13` **3,694,298 / EBF 2.324**.

## The question

Read in source at the baseline (`src/search/compact/node.rs`): a node that
passes the table cut builds its threat maps (`board.threats()`, line 250)
and stores them in its stack frame. Between that line and ProbCut the maps
have one reader: reverse futility's margin, which takes one bit from them
(`unthreatened`, 328 sixteenths of margin). Razoring does not read them and
hands the node to quiescence, which builds its own. The null move's child
does not read its parent's frame for them: both of its readers (the
evaluation bonus and the fail-low reward) require the parent's move not to
be null. So a node that returns at razoring, at reverse futility or after a
null-move cut built the maps for that one bit, and where the cut holds for
either value of the bit, for nothing.

On disk for the 281 game positions: 26,582,155 node builds (RAR-P69), and
D.16.3.1's probes put razoring at 492,055 nodes, reverse futility at
8,425,408 and null-move cuts or verifications at 659,026: 36.0% of the
node's builds, 27.9% of all 34,337,295. Not on disk: how many of reverse
futility's cuts hold for either value of the bit.

## The four questions (AGENTS)

- **Mechanism.** None is changed here. The count prices one item, **N4:
  the node's threat maps built where they are first needed.** Reverse
  futility is asked with both values of the bit; when the two answers agree
  the maps are not built for it, and they are built after the null move,
  before ProbCut. No value changes: neutral, the fingerprint must hold.
  D.16.3.1's item 5 listed lazy threat maps as not an item ("nearly every
  node needs them"); that holds for nodes that reach their moves and was
  not counted for those that do not.
- **Interactions.** Under N4 a node's stack slot holds a stale value from
  its entry until its build. The slot's readers are the node's own history
  updates and its children's two updates of the parent's move, all after
  ProbCut begins, and the null move's child, which is gated off.
- **Invariants.** The counting build reproduces the fingerprint and every
  one of D.16.3.1's 281 searches, and its counters equal the totals on disk
  (the wire, below).
- **Falsifier.** The counting build poisons the slot: from a node's build
  until its null move is over the slot holds the complement of the maps,
  and a node that returns in between leaves it so. An exclusion search
  runs at its caller's ply after the caller's build and leaves the slot
  alone. If any reader uses the slot in that window the tree moves:
  `bench 13` off 3,694,298, or a game search off D.16.3.1's. One such move
  refutes N4 as a neutral item, and it is dropped. The positive control:
  with `RAROG_D21R_CONTROL` set the slot is never restored, every child
  reads the complement, and `bench 13` must move; if it does not, the
  falsifier is not live and N4's neutrality rests on the source reading
  alone, stated as untested.

## Instrument

- **Patch.** `analysis/arm_patches/d21r-rar-p70-counts.patch` (SHA-256
  `3133750d0a74532c563702fc020b421b5bbeac465a0ffb0a65d6b1784a6714b4`), 13
  counters behind the existing `diag` feature in `src/diag.rs` and
  `src/search/compact/node.rs`, the poison and its control; proved through
  a temporary index to apply to `dc8a179` and give the tree `6cb14c08…`.
  `cargo check` with and without the feature and `cargo clippy --features
  diag` give no warning. A throwaway: it is never committed to the engine.
- **Binary.** `cargo xtask build --tier pext --nopgo --features diag` in a
  detached worktree of `dc8a179` with the patch at `D:/code/rarog-d21r`,
  copied to `analysis/artifacts/d21-review-2026-12-01/` with its hash.
  Counts do not depend on PGO.
- **Workloads.** RAR-P69's two, by its runner with the control added:
  `bench 13`; E.0's 281 game positions, one process, one thread, Hash 128,
  `go nodes 150000`, the table carried, by D.16.3.1's `drive_nodes.py`
  unchanged; then `bench 13` again with the control variable set.
- **The samples.** D.16.3.1's 42,055, read again by call site
  (`resplit.py`): of the 889 in `threats`, **662 are the node's own build**
  (`node.rs:245` at `4ea670f`), 177 quiescence's, 50 an out-of-line copy.
  A build costs the same at both inlined sites, 24.9 and 24.8 samples a
  million builds, so a share of builds is a share of those samples.
- **Scripts,** frozen with this registration, in
  `analysis/artifacts/d21-review-2026-12-01/`: `mkpatch_d21r.py`
  `1c5ad650…`, `run_counts_d21r.py` and `report_d21r.py` (hashes in
  `SHA256SUMS_scripts.txt` there), `resplit.py` and `annotate.py` (already
  run: they read existing samples).
- **Nothing is timed.** The host need not be idle.

## Wire

- Both workloads: every reverse-futility exit is decided without the bit
  or lies in the band; every null-move exit likewise; the null moves tried
  are `board_make_null_calls`; each counter dumps 40 and 281 times.
- The game positions, when all 281 searches equal D.16.3.1's drive: the
  node's builds are RAR-P69's 26,582,155; razoring's exits are 492,055;
  reverse futility's exits, with its fires at razored nodes, are 8,425,408;
  null moves tried are 862,032; null-move cuts with verifications entered
  are 659,026.
- The fingerprint and the 281 searches are the falsifier, not the wire.

## Exposure, stated

Seen before this registration: all of RAR-P69 and its outputs; D.16.3.1's
packet and probe totals (quoted above); the samples by call site and the
disassembly of the quiet-scoring loop (`resplit.log`, `annotate_ctx.txt`);
the pruning seeds in source (`rfp_unthreatened_16` 328, `rfp_min_16` 13).
Unexposed: every counter of the patch on either workload, and whether the
poisoned slot moves either tree.

## Decision (frozen)

The bound is a share of D.16.3.1's samples times a share of work on the
game positions, computed by `report_d21r.py`: the node's own threat-map
samples (662 of 42,055, 1.57%) times the share of the node's builds that
sit at a razoring exit, a reverse-futility exit decided without the bit, or
a null-move exit at a node whose reverse-futility test was decided without
the bit.

1. **Void** if a wire fails; the counts are repaired and taken again.
2. **Dropped** if the poisoned slot moves `bench 13` or any game search:
   N4 is then not neutral as stated, and the counts are not read.
3. **At 0.4% or more, N4 is a neutral item above D.21's frozen floor.**
   D.21's rule 1 (RAR-P69) then makes it a leaf, D.21.1, and D.21 does not
   close `NO_CHANGE`: the review reopens it.
4. **Under 0.4%, N4 is listed** and, for this item, `NO_CHANGE` stands.

**Reported, not deciding:** the same shares on `bench 13`; the band's share
of the nodes that reach the test; the ceiling with every exit counted.

## PRE-REGISTERED PREDICTION (frozen before exposure)

1. The poisoned slot moves neither tree: `bench 13` reads 3,694,298 and all
   281 searches equal D.16.3.1's. 0.9.
2. The control moves `bench 13`. 0.97.
3. Every wire passes. 0.9, given 1.
4. Reverse futility cuts at no razored node (the two rules need the
   estimate on opposite sides of the window). 0.8.
5. The band (the two values of the bit disagree) holds 3% to 9% of the
   nodes that reach the test, and 4% to 15% of reverse futility's exits.
   0.5: the band is 20.5 centipawns wide from depth 2 and 5.6 at depth 1.
6. Null-move exits: 640,000 to 659,026, at least 85% of them at a node
   whose test was decided without the bit. 0.7.
7. **The builds no reader needs: 8.2M to 9.2M, 31% to 35% of the node's
   builds; N4's bound 0.47% to 0.55%, at or above the floor with 0.85.**
8. **Outcome:** N4 proposed, the falsifier live; D.21 reopened with one
   leaf. 0.75.
9. **Most likely failure mode:** reverse futility's cuts crowd its margin
   more than a wide estimate distribution suggests, the band takes over a
   third of them and the bound falls under the floor; after that, a reader
   of the slot the source reading missed.

## Result: the read (2026-12-01)

Read by `run_counts_d21r.py` and `report_d21r.py`, unchanged since
registration (`SHA256SUMS_scripts.txt` verifies), on the counting binary
`rarog-dev-20261201-m-dc8a1795-windows-x64-pext-nopgo-diag-d21r.exe`
(SHA-256 `bf03d17c…bb0f22`), built after the registration's commit
(`7739f36`) from the detached worktree of `dc8a179` with the patch (tree
`6cb14c08…`) at `D:/code/rarog-d21r`. The full output is `report.txt`.

**The falsifier: clean, and live.** With the stack slot poisoned from each
node's build until its null move was over, and left poisoned at every
early return, `bench 13` read 3,694,298 and **all 281 searches equal
D.16.3.1's** in best move, depth and nodes: nothing reads the slot in that
window. With the slot never restored (the control) `bench 13` read
5,181,896.

**Wire: passed, all 15 lines.** `bench 13` dumped 40 times a counter and
the game positions 281 times. On the game positions the node's builds are
RAR-P69's 26,582,155, razoring's exits 492,055, reverse futility's exits
8,425,408 with none at a razored node, null moves tried 862,032 and
null-move cuts with verifications entered 646,069 + 12,957 = 659,026, all
equal to D.16.3.1's probe totals.

| The node's threat-map builds | Game positions | `bench 13` |
|---|---:|---:|
| All | 26,582,155 | 2,378,709 |
| At a razoring exit | 492,055 (1.85%) | 40,491 (1.70%) |
| At a reverse-futility exit | 8,425,408 (31.70%) | 755,265 (31.75%) |
| of them decided without the bit | 8,110,866 (96.27%) | 735,225 (97.35%) |
| of them in the band | 314,542 (3.73%) | 20,040 (2.65%) |
| Nodes in the band, of those reaching the test | 1,206,169 (4.62%) | 103,288 (4.42%) |
| Null moves tried; cut; verified of verifications | 862,032; 646,069; 12,869 of 12,957 | 73,770; 51,662; 391 of 397 |
| At a null-move exit; of them without the bit | 658,938 (2.48%); 607,255 | 52,053 (2.19%); 46,771 |
| **Builds no reader needs** | **9,210,176 (34.65%)** | 822,487 (34.58%) |
| With every exit counted | 9,576,401 (36.03%) | 847,809 (35.64%) |

**The bound, by the frozen rule (game positions): 0.55%** (662 of 42,055
samples × 34.65%); 0.57% with every exit counted; `bench 13` beside it
0.54%.

**The decision: N4 is a neutral item above D.21's floor (rule 3).** D.21's
rule 1 makes it a leaf, D.21.1, and D.21 does not close `NO_CHANGE`: the
review (`analysis/d21_review_2026-12-01.md`) reopens it. The review's other
findings, read from samples and counts already on disk, are there and not
here.

## PREDICTION CALIBRATION (appended after exposure)

The prediction above is not rewritten.

| # | Predicted | Observed (game positions) | |
|---|---|---|---|
| 1 | The poisoned slot moves neither tree | 3,694,298; 281 of 281 | hit |
| 2 | The control moves `bench 13` | 5,181,896 | hit |
| 3 | Every wire passes | all 15 | hit |
| 4 | Reverse futility cuts at no razored node | 0 | hit |
| 5 | The band 3% to 9% of nodes reaching the test; 4% to 15% of the exits | 4.62%; **3.73%** | the exits' share missed low |
| 6 | Null-move exits 640,000 to 659,026; at least 85% without the bit | 658,938; 92.2% | hit |
| 7 | 8.2M to 9.2M builds, 31% to 35%; the bound 0.47% to 0.55% | **9,210,176**, 34.65%; 0.55% | the count over the band's edge by 10,176; share and bound hit |
| 8 | N4 proposed, the falsifier live; D.21 reopened | so | hit |
| 9 | Failure mode: the band takes over a third of the cuts, or a missed reader | neither | — |

Six of eight hit in full, two at an edge.

- **Items 5 and 7.** Reverse futility's cuts crowd its margin less than I
  allowed: 96.27% hold for either value of the bit, so the item keeps
  nearly its whole ceiling (0.55% of 0.57%). A miss in magnitude, toward
  the item.
- **Confidence.** Items given 0.8 or more (1 to 4, and 7's floor): all hit.

## Conditional lesson

On this kernel a third of the nodes that pass the table cut return before
their moves. Work placed above those returns is paid at every one of them,
so a census of unread work starts from where nodes end, not from the
largest row of the profile: RAR-P69 priced the quiet stage, where the work
is read, and D.16.3.1 had set this item aside on "nearly every node needs
them" without the count.

## Artifacts

`analysis/artifacts/d21-review-2026-12-01/` (ignored): the binary and
`SHA256SUMS.txt`, the frozen scripts and `SHA256SUMS_scripts.txt`,
`counts_bench13.json`, `counts_games.json`, `counts_bench13_control.json`,
`drive_games.jsonl`, `report.txt`, `run_counts.log`, `resplit.json`,
`resplit.log`, `annotate_ctx.txt`, the build, check and clippy logs, and
`SHA256SUMS_run.txt` over the outputs. Tracked:
`analysis/arm_patches/d21r-rar-p70-counts.patch`; the registration is
`7739f36`.
