# Rarog overnight board and search comparison

## Measurement plan

Compare original Rarog 70bd065 and the initial rewrite c2837ee with the
current Manta and Basilisk sources and the official Stockfish 11 and 16 tags.
Stockfish 16 runs its classical evaluator. Keep the primary board comparison
on the shared 512-position Manta and Basilisk corpus. Require the exact unit
and population for each column. Check legal, tactical and checking counts
against the independent oracle and validate identities per position where
the adapter supports them. Treat each engine's native move ordering and SEE
conventions as factors. Record semantic differences explicitly. Verify
bulk perft and exact make/unmake restoration. Charge required hint production
and distinguish first-touch and repeated-query results.

The board suite measures legal, tactical, quiet and staged generation,
make/unmake, captures and quiet threshold SEE, TT-move validation, bulk perft
and gives check. Track the hot footprint and the operations' mix in Rarog's
recorded search. Replay it in order and require exactly the same outputs on
behavior-neutral candidates. Use the transition-only and all-calls rows
together so a candidate cannot save by shifting work between them.

Use the same pinned P-core, input hashes, command options and release ISA
class. Archive executable hashes, compiler flags, sample order and raw
samples. Time one arm at a time, wait for the quiet host before starting a
pair, rotate order and use identical-binary controls. Use the fixed 200-FEN
cohort, 186,000-node budget, 64 MiB Hash, one thread and no tablebases for
engine reads. Compare both plain and PGO Rarog builds trained identically on
the standard bench. Verify one completed output per search and check actual
counted work against the counter rule in each engine. Compare total search
nanoseconds per counted move and report depth separately. Keep training off
the measured cohort and preparation off the timing host during timed runs.

## First round hypotheses

| Candidate | Prediction | Qualification |
|---|---|---|
| Static sniper masks for pin detection | Fewer occupancy-dependent slider lookups in legal and staged generation. The win may disappear in positions with many aligned sliders and few actual pins. | Match the independent pin walk, ordered move outputs and exact real trace. Require a reproducible gain in generation or replay with no corresponding transition or NPS loss. |
| Changed-square gating for gives-check | Ordinary moves whose vacated square and landing square cannot affect either line to the enemy king should bypass slider table lookups. Eager filtering previously cost more on some query mixes. | Per-move check parity, gives-check on the common corpus, first and repeated queries, then a make-plus-check mixed control. |
| Reused check and pin context | An exact cached context can help repeated queries and share pin work between legality and generation. Check fills and invalidation can raise transition cost on sparse users. | Match outputs and account for the first fill, repeat hits, reset, undo and null transition. Retain only if the weighted replay or engine benefits. |
| SEE attacker-set reuse | Avoid recomputing the full target attack set after each accepted recapture. Pins, king safety, en passant and promotion still require exact requalification. | Match the SEE differential and all trace thresholds. Measure short and long exchanges separately before comparing the frozen replay and calling search. |
| Compact piece-type layout | Combine both colors in six type bitboards. This saves 48 bytes and lets dead-material queries read the union directly. Per-color reads require an additional occupancy mask, so eval and generation could give back the gains. | Measure the resulting size and compare full board replay and search NPS. Use exact piece, mailbox, move, key and search-result parity. |
| Move metadata reuse in search | Keep the exact mover and victim available to the board transition and the search stack. Timing a later prefetch separately will show whether pruned moves currently pay for unnecessary board-key work or whether the earlier hint hides enough cache latency. | Compare metadata reuse and prefetch placement independently at identical node fingerprints and fixed-budget search throughput. |
| Prepared checker set on make | When the compact search already holds its direct-check masks, a regular move starting outside both visible king rays can only check with its destination piece. Use the existing mask to install the exact checker set, saving a second post-move calculation. | Assert agreement for every shortcut in a debug search. Check fixed-depth and fixed-node outputs. Compare plain and PGO engine runs, including against changed-square calculation without reuse. |
| Compressed slider attack payload | Store 16-bit ray-relative answers and deposit them after lookup. Smaller tables trade reduced cache traffic for a dependent instruction. Manta's result was neutral on its workload. | Verify every loaded attack mask and replay output. Keep only a repeatable gain on the host's measured board and search workload. |
| TT-move canonicalization and king safety | Use the bitboards for source ownership and target occupancy once, pass the decoded mover into the king-safety test, and limit safe ordinary non-king queries to the changed source ray. The earlier geometry-only variant did not establish a win. | Require canonical flag and legal verdict parity for stale table entries, check evasions and all specials. Verify the effect on both the TT column and real trace. |
| Generator color and target specialization | Branch on color once to give LLVM compile-time offsets and masks, and build one legal target mask for all non-pawn piece generators. Larger code may hurt the engine despite faster tight loops. | Preserve exact move order and contract. Measure cold and warm code through the common columns and recorded search before considering PGO. |
| Ordered list writes | Prove capacity once per target group then write moves in ascending square order. Compare scalar and pair-wise filling. The per-group popcount and reservation cost may cancel the avoided per-element bounds checks on small groups. | Require exact ordered trace and search results. Compare legal, quiet and staged generation, then pre-rewrite and current Rarog engine speed. |
| Separate rare move updates | Keep ordinary moves and captures on a compact transition path and outline the special cases. Inlining and instruction-cache use could improve. Perft and opening roots may pay for the extra calls on double pushes. | Pass special-move rollback tests and exact ordered replay. Compare mutation and perft separately and check that any gain carries into fixed-node search. |
| Fuse quiet generation and scoring | Write quiet scores directly as the board emits each move. RAR-P77 attributed 2.60% of the sampled search to the append stage and 9.92% to its scorer. Fusing the loops avoids an intermediate move list, with a possible cost in code size and load scheduling. | Confirm the complete searched tree and ordering. Isolate plain and PGO effects and compare against an equally qualified generator that still uses the two passes. |
| Resolve quiet history rows once | Use the current node's pawn key and continuation contexts to resolve immutable history rows before scoring any moves. Reuse one destination index for the five reads. | Compare exact scored order and fixed-depth fingerprints, then fixed-node throughput. Sparse quiet stages may pay back the saved addressing and conditionals. |
| Assign capture flags by target group | Most ordinary destinations in the common corpus are quiet. Use one flag for a group of all quiet or all capture targets and the exact per-target encoding for mixed groups. | Preserve flag bits and every move's order. Verify against color specialization and ordered list writes independently before combining changes. |
| Pack derived key updates into four lanes | Store the pawn, minor and two non-pawn keys together. Capture updates can apply both masked deltas and write the lanes once while undo keeps its exact saved keys. | Check key and HCE state restoration. Inspect generated code for combined loads and stores, and retain the layout only if the mutation gain survives the full trace. |
| Skip empty attacking slider families | The attacked-square predicate can skip an attack lookup when the relevant enemy bishops, rooks and queens are all absent. This should help sparse positions and costs an extra condition in populated ones. | Measure generation, king legality and SEE in isolation and across the full native replay. Require exact predicates after virtual captures. |

Test each mechanism separately before combining it. Recheck changes against
the original board and the preceding winner. Use the actual search trace and
engine fingerprints to prevent a speed result from shipping changed search
behavior. Compare remaining gaps in operation cost and per-node call rates
before choosing another round. Record whether a gap comes from a distinct
semantic contract or from an implementation that can be improved in Rust.

## Initial five-engine board results

The original whole-host guard rejected five complete blocks. A 20-second
probe of the performance cores selected logical CPU 14 and sibling 15
before the replacement timings. The replacement admitted each pair based on
pre-run activity, activity on the sibling, and target activity after
subtracting the measured process's CPU time. The experiment finished four
accepted pairs per opponent in 25 attempts. The original Rarog build was
the interleaved reference. Each timed process reported five samples per
column, and the table gives medians of the process medians in ns/op.

| Operation | Unit | Rarog original | Rarog rewrite | Manta | Basilisk | SF11 | SF16 HCE |
|---|---|---:|---:|---:|---:|---:|---:|
| Legal generation | Position | 53.092 | 53.251 | 29.134 | 27.485 | 69.514 | 62.899 |
| Tactical generation | Position | 14.677 | 14.724 | 10.688 | 11.581 | 12.748 | 13.175 |
| Quiet generation | Position | 53.453 | 53.072 | 27.669 | 26.739 | 65.177 | 65.536 |
| Staged generation | Position | 59.463 | 59.145 | 37.796 | 39.314 | 81.625 | 86.043 |
| Make/unmake | Move cycle | 15.267 | 14.300 | 12.072 | 15.099 | 22.038 | 21.102 |
| Capture SEE | Move | 9.619 | 9.564 | 7.997 | 8.049 | 5.120 | 4.978 |
| Quiet SEE | Move | 15.270 | 15.427 | 13.998 | 13.675 | 11.579 | 11.126 |
| TT-move test | Move | 5.845 | 5.956 | 3.694 | 3.641 | 5.005 | 5.165 |
| Bulk perft | Leaf | 3.612 | 3.627 | 3.120 | 2.692 | 4.505 | 4.191 |
| Gives check, warm | Move | 5.856 | 5.159 | 2.123 | 5.056 | 2.357 | 2.229 |

Builds use the BMI2/PEXT class. Manta is at 9cfa4dc3 and Basilisk at
57aaf3a1. The Stockfish sources are the official sf_11 (c3483fa9) and sf_16
(68e1e9b3) tags. The experiment-specific adapters verify the common board
census. SEE numbers show native operations. The capture result census is
325 for both Rarogs and Basilisk, 326 for Manta, and 339 for Stockfish.
Stockfish's TT validation also tests the native move encoding. Identical
counts alone cannot establish equal SEE outputs per move.

The paired Rarog medians are 8.62% less make/unmake time and 12.56% less
warm check-query time. Package load exceeded the old 12% running ceiling
on some locally clean pairs. In the two Rarog pairs also within that
ceiling, make/unmake took 11.61% and 5.12% less time and warm checking
took 13.91% and 11.21% less time. The locally clean A/A median changed
warm checking by 0.34% and one A/A pair differed by 33.89%. The three
A/A pairs clean under both filters were within 2.61% on warm checking.

The largest stable board gaps are legal and quiet generation. Rarog pays
for an occupancy-dependent pin calculation on each isolated generate.
Manta's input preparation warms a lazy pin cache, its staged generator
specializes color and masks, and its move encoding omits the capture flag
from ordinary moves. Rarog keeps the flag and a release capacity check in
each fixed-list push. Those are source-level candidates for the gap.
Cold paired replay and isolated interventions determine their contribution.

Basilisk also recomputes pins with occupancy-dependent slider lookups and
tests individual pinned pieces in its full generator. Its lower time on
this workload places a limit on the pin-cache explanation. Its compile-time
color specialization and inexpensive move encoding make useful separate
controls. The depth-nine Rarog replay also prioritizes generation. Its
median generation-only elapsed increment over the same transition control
was about 27 ns per source node, with SEE at about 17 ns. It performed
845,072 generation calls and zero full gives-check calls. This prices the
two optimization targets in the actual Rarog search mix.

The Stockfish board adapters keep the native relaxed atomic node increment
inside make and eagerly rebuild both kings' blockers and direct check
masks. Stockfish 16 also clears its NNUE accumulator validity flags and
initializes the dirty-piece count on make, even for classical eval. The
atomic-only adapter ablation estimates the part of the native make gap
from counting. Other state costs remain in scope. [Stockfish 11 position
code](https://github.com/official-stockfish/Stockfish/blob/sf_11/src/position.cpp)
· [Stockfish 16 position code](https://github.com/official-stockfish/Stockfish/blob/sf_16/src/position.cpp)

## Initial whole-engine throughput

The eight-round CPU 14 matrix searched every build on all 200 FENs at the
same nominal 186,000-node budget. Excluding one FEN with a last report
below 5% of the budget on an arm leaves 199 shared positions in the rate.
The host log flagged 27 of 64 arms before or during a reading and 14
during a reading. The cross-engine table uses the nominal time measure.
Actual work is additionally verified for Manta and both Stockfish versions.

| Engine | Build | Median nominal Mnps | Mean last depth |
|---|---|---:|---:|
| Rarog original | Plain | 1.799 | 15.78 |
| Rarog rewrite | Plain | 1.824 | 15.78 |
| Rarog original | PGO | 2.274 | 15.78 |
| Rarog rewrite | PGO | 2.357 | 15.78 |
| Basilisk | Plain | 2.075 | 16.41 |
| Manta | Plain | 2.073 | 12.03 |
| Stockfish 11 | Plain | 2.764 | 14.74 |
| Stockfish 16 HCE | Plain | 2.737 | 16.36 |

| Paired comparison | Median NPS change | Full pair range |
|---|---:|---:|
| Rewrite over original, plain | −1.37% | −8.94% to +8.58% |
| Rewrite over original, PGO | +3.00% | −11.49% to +23.32% |
| PGO over plain, original | +26.93% | +14.20% to +41.15% |
| PGO over plain, rewrite | +30.36% | +14.01% to +52.17% |

The rewrite's throughput effect is unresolved. The three plain pairs
without a during-arm flag have a median of +0.01%. The six PGO pairs in
that filter have a median of +3.00%. Fully unflagged sample sizes fall to
two for each comparison. PGO itself took less elapsed time in all eight
pairs on each revision. All 32 Rarog cohort fingerprints and all 48
fresh-process check results matched. Stockfish's exact calibration
matched the direct UCI fingerprint on all 200 positions for each version.
Its exact work exceeds the nominal count by 0.072% for SF11 and 0.085%
for SF16. Manta's exact work equals the nominal count.

At this point the PGO Rarog rewrite takes about 424 ns per nominal node,
against about 362 ns for plain SF11 and 365 ns for plain SF16 HCE. The
prior RAR-P77 results attribute most of the corresponding gap on its
different workload to search and evaluation setup. The current native
replay and changes to search's use of board data will show how much of
the gap is addressable by this task.

## First exact native replay screens

The next four arms reproduced the depth-nine trace identity over all
7,326,807 records. Four accepted AB/BA process pairs per arm ran on
CPU 14. The baseline is the original rewrite, with a byte-identical copy
for the A/A check. Lower elapsed times are better.

| Candidate | Median ns/source-node change | Paired range |
|---|---:|---:|
| Static sniper pins | −0.83% | −1.84% to −0.49% |
| Changed-square post-move checker set | +5.51% | +5.41% to +5.82% |
| Lazy target-attack reuse in SEE | +2.58% | +2.31% to +3.12% |
| Eager target-attack reuse in SEE | +3.07% | +2.90% to +3.55% |
| Identical baseline executables | −1.98% | −3.72% to +0.29% |

Both SEE variants and the changed-square checker calculation lost across
the recorded mix. Static sniper pins remain a candidate for the generator
screen. Its total replay change is smaller than the control's median
difference. The separate search candidate that reuses already prepared
checker masks tests a different source of work reduction and stays open.
