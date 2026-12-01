# RAR-P70 — D.21's review: the node's threat maps at nodes that return before anything needs them — REGISTERED 2026-12-01, before the counting build

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the reviewing agent, before the
  counting binary was built. The read is the agent's: counts paired with
  samples already on disk, nothing timed, no games.
- Disposition: open — registered 2026-12-01, before the counting build.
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

## Artifacts

`analysis/artifacts/d21-review-2026-12-01/` (ignored): the frozen scripts
and `SHA256SUMS_scripts.txt`, `resplit.json`, `resplit.log`,
`annotate_ctx.txt`, the check and clippy logs. Tracked:
`analysis/arm_patches/d21r-rar-p70-counts.patch`.
