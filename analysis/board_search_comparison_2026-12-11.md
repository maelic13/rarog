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
| Couple prepared history rows with the selected board producer | Hoist quiet-history row addresses and absent-continuation checks out of the per-move scorer. Run the same row code with the selected generation combination, then add prepared checks or mover metadata in separate arms. | Test row-index equivalence, particularly missing and first/last rows. Verify every bench tree, compare the clean combinations on the same core, and confirm the chosen pair under independent PGO and the held-out fixed-node cohort. |
| Resolve quiet history rows once | Use the current node's pawn key and continuation contexts to resolve immutable history rows before scoring any moves. Reuse one destination index for the five reads. | Compare exact scored order and fixed-depth fingerprints, then fixed-node throughput. Sparse quiet stages may pay back the saved addressing and conditionals. |
| Assign capture flags by target group | Most ordinary destinations in the common corpus are quiet. Use one flag for a group of all quiet or all capture targets and the exact per-target encoding for mixed groups. | Preserve flag bits and every move's order. Verify against color specialization and ordered list writes independently before combining changes. |
| Pack derived key updates into four lanes | Store the pawn, minor and two non-pawn keys together. Capture updates can apply both masked deltas and write the lanes once while undo keeps its exact saved keys. | Check key and HCE state restoration. Inspect generated code for combined loads and stores, and retain the layout only if the mutation gain survives the full trace. |
| Skip empty attacking slider families | The attacked-square predicate can skip an attack lookup when the relevant enemy bishops, rooks and queens are all absent. This should help sparse positions and costs an extra condition in populated ones. | Measure generation, king legality and SEE in isolation and across the full native replay. Require exact predicates after virtual captures. |
| Count legal leaf targets | Bulk perft needs the number of legal moves at the final level. Count ordinary target sets directly while retaining individual treatment for king safety, promotion and other specials. | Match every perft root and start-position perft, and verify that the move-producing paths preserve order and throughput. |
| Carry leaf counting into the generation combination | Leaf counting shares legal target sets with move generation. The cursor still handles the intermediate lists on recursive levels. | Compare against leaf counting and the generation combination individually. Require complete ordered replay and independent perft depths before delivering the combined code. |
| Preserve ordinary emission loops when counting perft leaves | The first count sink routes ordinary groups through new closures. An alternate count sink uses a constant gate so normal sinks keep the original ordered emission loops. | Confirm code generation and exact counts, then measure its quiet and staged timings directly against both the existing count sink and the combined generator. |
| Emit directly from compact slider rays | Keep qualifying rook and bishop destinations in their packed PEXT-indexed ray mask. Compare scalar emission and SSSE3 batching against the same packed table with PDEP reconstruction. | Cover ordered flags and destination codes, sparse and mixed masks, and storage near the list limit. Check complete replay, warm and cold generation, and portable fallback. |
| Pack batches of knight moves | A qualifying same-flag knight group can extract at most eight candidate lanes and shuffle pre-encoded words into ascending destination order. The scratch tables add 5 KiB. | Check all source squares, sparse and mixed groups, bounded tail writes and ordered replay. Measure full and quiet stages alongside the scalar list. |
| Write a legal list through a local cursor | Remove the per-move release bounds branch. The 256-entry physical index is masked, the actual length remains local, and an invalid length fails before publication. | Match complete ordered output and exercise capacity and overflow. Compare with the checked baseline and per-target batching on full and staged controls. |
| Narrow capture pawn sources | Use backward pawn shifts from legal target and en-passant masks so the staged generator walks only pawns with a possible capture. Keep source and destination visitation order. | Require exact ordered real-search replay and special-move checks. Look for an effect on tactical generation with neutral quiet generation. |
| Combine fixed-list cursor with capture source filtering | The cursor targets full and quiet emission. The capture source filter targets a separate tactical producer. Test their joint code generation and operation mix. | Compare the combined candidate with the same baseline on warm and cold compounds. Require exact native search replay and deterministic traces. |
| Recheck static pin scans and cache on the combined generator | The first static pin scan helped the independent tactical column and hurt staging. Changing the emitter and pawn walk can change that interaction. Compare both fresh static scans and lazy caching of the static result. | Match native replay and verify cache validity across make, undo, null moves and cloned roots. Charge mutation and first-use cache population in the cold compound before comparing throughput. |
| Carry pin alternatives into the loop-preserving leaf build | The loop-preserving perft variant recovered most generation time lost in the first count implementation. Recheck static pins and lazy static pins with those normal loops in place. | Use the same newly-created child inputs and compare to the unmodified loop-preserving build and Manta. Keep the transition and generation totals together and check native search context. |
| Use the fixed-list cursor in dedicated tactical generation | The first cursor leaves the no-pin tactical path on checked pushes. Route both tactical paths through the same safe cursor and publish before appending staged queen promotions. | Validate support for both pin paths, the en-passant and promotion order and capacity. Compare directly against the cursor-plus-filter candidate. |
| Inline ordinary pawn captures | In the cold full-generator executable, Rarog calls a promotion helper from both pawn capture loops. Manta emits ordinary captures inline. Let the compiler specialize on each known capture or quiet flag. | Check the emitted code and match move order. Measure full generation after a transition and native staged captures. |
| Inline empty-stage handling for pawn captures | The first forced-inline build outlined its free-pawn capture stage, including empty inputs. Keep its two ordered loops inline and send only promotions through the existing helper. | Inspect the actual cold binary for calls on either empty stages or ordinary emissions. Require unchanged ordered replay and compare fresh-child timings. |
| Hoist non-pawn destination masks | Intersect legal check targets and the stage occupancy mask once before scanning knights and sliders, as in Manta. | Verify every move and flag, then test full, quiet and staged timings against the matching binary. |
| Mask king destinations from prepared threats | When search already holds its exact danger set, filter the entire set of king destinations before emitting any moves. The fallback keeps the per-square attack query and lifted king occupancy. | In debug reconstruct the complete king destination mask independently. Match ordered replay and time native stages and search where the caller supplies the hint. |
| Reuse prepared king danger in the combined generator | Combine the loop-preserving count, cursor and pawn-source filter with the supplied king-danger mask, then measure static pins in a separate arm. | Compare directly against the same combined board in native replay and depth-13 search. Keep the ordering, check and cold-generation oracles. |
| Compute king danger once for at least four targets | Full moves without prepared threats can pay for many slider probes. The threshold applies to 334 of the 512 frozen full-generation roots, with a median of two enemy slider lookups in the shared danger calculation on those roots. | Keep per-square checks below the threshold and the existing per-square debug oracle for the shared map. Compare with the prepared-mask build on fresh-child generation and in ordinary search. |
| Bound search repetition history once | Read adjacent undo records from the end of one bounded window. The release image still checks one history index per iteration in the upcoming repetition scan and in the nested repeat path. | Compare exact draw and cycle answers, including null, halfmove and strict root boundaries. Test native replay with draw calls and compare whole-engine throughput at the same search tree. |
| Reuse the captured mailbox byte in undo | Make already reads the encoded victim. Keep that value for undo while using the decoded type for the physical update. | Preserve captured-piece identity, compare native replay and test fresh transitions. |
| Fuse double-push relocation | A double push is an ordinary pawn relocation followed by the existing en passant state check. Reuse the ordinary piece update on make and unmake. | Keep en passant normalization and hash changes identical. Verify keys plus attack, special move and undo tests. Measure common transition replay and bulk perft independently. |
| Index pin x-rays directly with PEXT | Replace the dependent pair of lookups in each pin direction family with one lookup and PDEP. The secondary packed tables add about 211 KiB. | Verify every full-ray occupancy against a coordinate scan, including edge blockers. Keep the existing Magic backend and compare native replay, generation and fresh transitions. |
| Cache each king square on the board | Make, pin detection and threat queries can load a square directly before indexing the attack tables. King moves pay to maintain the cached coordinate and the board grows by up to eight bytes. | Preserve king bitboards, check the cached squares against setup and every transition, and test the extra write and footprint in the recorded board mix and clean engine. |
| Dispatch the three slider loops on any slider pin | Only 10 of the 512 roots contain a pinned friendly slider. One guard can select loops without individual pin branches while preserving bishops, rooks and queens in the original order. | Test the mixed fallback on pinned corpus positions, require exact ordered replay, and time the full and quiet stages alongside actual search replay. |
| Skip SEE recapture king queries on untouched rays | On a previously safe nonmoving king, a recapture can only expose a new attacker by removing a blocker from one of that king's empty-board rays. Use the original occupancy and walk the exact fallback whenever that proof is unavailable. | Assert each shortcut against the reference, match the ordered replay and legal-recapture tests, and retime capture/quiet threshold SEE separately. |
| Check SEE recapture safety through present snipers | A slider on a matching empty-board king ray attacks exactly when none of the squares between it and the king are occupied. Test present snipers and exact leapers directly instead of doing both dependent slider table lookups. | Exclude the replaced target piece from the attacker set while retaining its square as a blocker. Debug-compare every verdict with the native predicate, pass ordered replay and measure capture and quiet SEE. |
| Skip SEE leaper tests for an originally safe unmoved king | Outside the contested square original pieces only disappear in the simulated exchange. Leapers cannot newly attack an originally safe king that stays on its square. Continue checking both slider directions. | Fall back for a king recapture or a king initially in check. Debug-check the complete legality predicate and confirm both SEE policies' result sequences. |
| Resolve the first SEE material bound before simulating occupancy | An obviously profitable exchange can return before computing hypothetical occupancy. The common non-promotion loop can use the occupant's material directly. | Match the previous threshold function in debug and preserve exact ordered results with every tested material scale. Measure capture and quiet SEE separately and check the emitted code. |
| Measure the price of exact SEE recapture legality | A diagnostic uses the same cheapest-piece order and thresholds while skipping the recapture king-safety check. This intentionally changes some answers. | Keep unmodified corpus preflight as a control, retain both sets of result checksums, and time the diagnostic only in the board microbenchmark. The scratch UCI build is disabled. |
| Compute slider rays with Hyperbola Quintessence | Test a compact byte-reversal backend with a rank lookup and a separately built SIMD variant. This removes the large attack lookup from the measured slider path. | Compare every square and blocker subset with the existing backend, require exact ordered replay and measure generation alongside SEE and mutation. [Stockfish's current implementation](https://github.com/official-stockfish/Stockfish/blob/master/src/attacks.h) |
| Compute both slider attack sets together | Keep PEXT for callers needing a single kind or early exit. Use one combined AVX2 diagonal, antidiagonal and file calculation at sites that always request both sets. | Compare both sets independently with the coordinate-ray oracle. Verify native make/unmake, SEE and generation before selecting a backend. |
| Store reversible state by child ply | A history entry contains the current keys, checker set and scalar state. Pop to expose the parent instead of storing those fields back into the physical board. Reads now depend on the current stack index. | Validate board initialization, clone reserve, all move categories, exact repetition and null semantics. Check isolated mutation, loaded generation, exact native replay and plain search together. |
| Decode the one-byte mailbox directly | With role in the low three bits and color in bit three, an exhaustive enum match may eliminate the dependent type-table load. Color and type remain independently available from the mailbox. | Confirm code generation and preserve capture undo and every legality decision. Time make/unmake, TT validation and SEE against the software fallback. |
| Isolate auxiliary key and PSQ transition cost | Diagnose the extra work in Rarog's native transition by omitting the minor and non-pawn keys and the incremental piece-square total. Preserve the pawn and full keys and all physical and rule state. The scratch engine executable is disabled. | Compare the transition-only common workload with a same-binary control. Verify that every physical state and principal key is unchanged. Use the result for cost attribution only. |
| Prebias each PEXT subtable address | The Rarog generator disassembly shows a dependent add after PEXT. Manta loads the subtable pointer before PEXT and uses it as the indexed-load base. Keep the existing attack payload and change only lookup addressing. | Check the emitted address calculation, pass exact ordered and cross-backend output, and measure mutation with both warm and cold generation. |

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

## Cold child comparison

The shared file selects 509 parent moves and four distinct legal replies
per child. Each adapter verified the same move sequence, reply verdicts
and digests. Native make and undo are always timed. The three timed modes
use zero, one or four gives-check queries on the newly created child.
Localized background load interrupted the CPU 14 run. A separate
20-second idle probe selected CPU 18 with sibling 19. Each value below
is a median across four matched pairs in the replacement session, in
nanoseconds per parent transition.

| Engine | Mutation | Mutation and first check | Mutation and four checks |
|---|---:|---:|---:|
| Rarog original | 19.136 | 20.637 | 49.610 |
| Rarog rewrite | 18.021 | 19.556 | 30.556 |
| Manta | 13.079 | 17.405 | 25.216 |
| Basilisk | 18.205 | 20.678 | 37.980 |
| Stockfish 11 | 25.377 | 27.084 | 32.733 |
| Stockfish 16 HCE | 22.969 | 24.135 | 29.169 |
| Rarog original A/A copy | 19.299 | 20.943 | 50.308 |

Manta's first query charges more work after the transition, consistent
with its lazy check cache. Its compound elapsed time still leads. Both
Stockfish versions pay for their eager check information during make.
These compound measurements keep producer work in the comparison.

The generation variant uses the same fresh child positions and validates
14,514 full legal moves, partitioned into 1,105 tactical moves and 13,409
quiets by two external references.

| Engine | Mutation | Mutation and legal generation | Mutation and both stage lists |
|---|---:|---:|---:|
| Rarog original | 19.294 | 73.159 | 81.989 |
| Rarog rewrite | 17.883 | 76.484 | 84.278 |
| Manta | 13.221 | 47.054 | 55.597 |
| Rarog original A/A copy | 18.982 | 72.931 | 80.825 |

Manta's generation advantage persisted on newly created positions. The
median elapsed increments over mutation alone were 33.83 and 42.43 ns
for Manta, and 58.60 and 66.21 ns for the Rarog rewrite. The rewrite
was slower than original Rarog on all four pairs in both generation
compounds. The paired medians were +4.84% for full generation and +3.89%
for staged generation. The patch changes no generator logic, so a
specific generator mechanism is still unproven for that regression.
Both generation comparisons and their A/A also passed the 12% package
sensitivity threshold.

## First paired Rust generation screen

Four CPU18 pairs per arm with an unchanged executable as control. Entries
are paired percentage changes in elapsed time from the unchanged control.
Negative values are faster. Raw positions and move counts matched before
timing, and the complete ordered D9 replay passed for each arm.

| Candidate | Full legal | Captures | Quiets | Staged |
|---|---:|---:|---:|---:|
| Scalar batches | −9.22% | +0.54% | −17.94% | −5.14% |
| Two-move batches | −7.27% | +1.20% | −18.23% | −10.01% |
| Color specialization and common mask | −3.61% | +3.72% | −8.73% | −4.23% |
| Lazy pin cache | −2.67% | −21.35% | −10.32% | −4.65% |
| Static pin snipers | −4.56% | −17.68% | −2.00% | +7.32% |
| Six shared type boards | −2.58% | −4.99% | +0.32% | +4.00% |
| Branchless capture flag loop | +3.28% | −0.63% | +0.91% | +0.23% |
| Identical executable copy | +0.43% | +0.36% | +0.30% | +0.34% |

Both batching variants reduced legal and quiet time in all four pairs.
Two-move batches cut staged time by 7.48% to 13.61% across the pairs.
The legal result for color specialization crossed zero. The warmed pin
cache and static snipers both helped the capture column, so tracing when
pins are shared and invalidated determines whether either result survives
actual nodes. Run cold transitions and native replay before selecting an
implementation or claiming a total speedup.

## First paired Rust query screen

The warmed check cache measured 2.793 ns versus 5.360 ns across the
unchanged control runs. In its own four pairs, elapsed time fell 47.98%
with a range of 46.66% to 48.49%. Measure the first and fourth queries
after a move to charge cache production and compare with caller-owned
check masks. The separate eager check-rewrite candidate increased time
18.66%.

The targeted TT legality path fell from 6.387 to 5.648 ns in the
aggregated table, with a paired median of −11.15% and a range from
−12.58% to −6.49%. The native result is comparable within this experiment
because every arm produced the same 28,170-query result checksum
`39a1586a440b551a`; the cross-engine inputs have different encodings and
validation policies. The identical-binary contrast ranged from −10.29%
to +5.45%, so confirm the candidate on ordered native replay.

The packed u16 table with PDEP reconstruction increased `gives_check`
time 8.30% in the four paired rounds. Capture and quiet SEE variants in
this screen showed no repeatable gain beyond the corresponding
identical-binary ranges. The cold and native confirmations remain open.

## First paired Rust mutation screen

Four CPU18 pairs ran per arm except for lazy pins, which completed two
before the retry limit. Outlining rare moves had a −3.29% paired median
on make/unmake (−4.60% to +0.44%) and increased staged generation by
2.96% in the same campaign. Derived-key lanes had a −0.19% mutation
median. Six type boards and packed PEXT reconstruction showed mixed
mutation results and increased staged generation by 4.01% and 4.18%.

The warmed check cache charged +3.03% during mutation and +10.77% in the
staged column. Its large isolated warm query gain needs a cold compound
and meaningful query frequency to justify carrying it in the board.
The identical-binary medians were +0.44% for mutation and −0.19% for
staged generation. These screens do not qualify a faster transition.

## Stockfish move-counter attribution

The scratch Stockfish ablations remove only the relaxed node-counter
increment in `Position::do_move`. The paired preflights matched before
timing. Other state production, including the eager pin and check setup,
is retained.

| Board transition | Native ns | Counter omitted ns | Paired elapsed change | Pairs |
|---|---:|---:|---:|---:|
| Stockfish 11 | 22.601 | 20.196 | −10.55% | 4 |
| Stockfish 16 HCE | 22.206 | 20.423 | −7.92% | 4 |

The direct native medians include the matching identical-binary arms.
Stockfish 11's four A/A pairs had a −2.15% median. Stockfish 16's A/A
reached only two pairs before the load retry limit, at −2.52% and +4.44%,
so retain that caveat and the four actual ablation pairs separately.
These are board-only price estimates. The whole-engine runs retain the
shipping increments and normal search bookkeeping.

## Portable timing process length

The first portable attempt used 41 passes per process. Most short
mutation-only processes consumed roughly 0.4 seconds, so one 15.6-ms
CPU accounting tick could move the local 5% guard by about four percentage
points. The first mode's attempt logs were kept and the run was stopped.
The replacement uses 161 passes per process with the same four matched
pairs, fixture, affinity and load thresholds. Process length was chosen
from CPU accounting resolution before evaluating the timing differences.

## Shared depth-eight replay

Each arm verified 697,710 canonical transition or generation events and
the exact digest `a7ea5f6d3a1d9d8e` against the portable sidecar. Timed
passes retained every one of the recorded 261,202 real and 2,385 null
make/unmake pairs. Generation included 1,331 complete, 119,631 tactical
and 49,574 quiet lists. The exporter omitted 4,308 stage calls whose
promotion partition differed and recorded every excluded event.

These are accepted-process medians in ns per source real move. The
rewrite median pools its reference runs from all six paired contrasts.

| Engine | Transitions | + Full legal | + Tactical | + Quiet | + All generation |
|---|---:|---:|---:|---:|---:|
| Rarog original | 24.821 | 25.014 | 40.493 | 39.718 | 52.908 |
| Rarog rewrite | 23.516 | 23.719 | 39.166 | 36.778 | 51.444 |
| Manta | 22.679 | 22.654 | 34.674 | 34.028 | 44.621 |
| Basilisk | 25.269 | 25.485 | 37.494 | 35.428 | 47.129 |
| Stockfish 11 | 34.431 | 34.398 | 48.748 | 50.727 | 62.938 |
| Stockfish 16 HCE | 34.648 | 34.526 | 48.608 | 50.509 | 62.665 |
| Rarog rewrite A/A copy | 23.557 | 23.712 | 39.005 | 38.184 | 51.740 |

The paired rewrite improvement against original Rarog was about 5%
with transitions alone and 3% with all matching generation. Against
the rewrite, Manta took 3.41% less elapsed time with transitions alone
and 13.33% less with generation. Basilisk took 7.68% more in transitions
and 8.72% less with generation. These totals use each engine's normal
position upkeep. The neutral trace withholds Rarog's native prepared
threats and pins. The native depth-nine replay measures that caller
contract separately.

Manta's paired advantage was 11.44% in the tactical compound and 9.53%
in the quiet compound. Tactical generation appears more than twice as
often as quiet generation in this workload. The A/A contrast was
−0.03% for tactical and +4.06% for quiet, with accepted ranges from
−0.33% to +0.17% and −3.59% to +4.83%. Basilisk's 3.45% quiet contrast
is within that quiet control spread. The full-legal column adds only
1,331 calls across the entire replay, and its small standalone increment
is hard to resolve across separate timing groups. The cold 509-transition
test has a full generation after every transition and isolates it better.

## Structural generator screen

A load-only recheck selected CPU10/11 with 19 of 20 joint idle windows.
All six candidates and the identical binary completed four matched pairs
on that core. The entries are paired changes in elapsed time from the
unchanged build. Negative values are faster.

| Candidate | Full legal | Captures | Quiets | Staged |
|---|---:|---:|---:|---:|
| Fixed-list cursor | −19.15% | −1.28% | −28.73% | −21.83% |
| Pawn capture source filter | −0.13% | −20.98% | −0.38% | −6.14% |
| Shared destination mask | +0.47% | +1.51% | −4.87% | +4.44% |
| Inline pawn flag helper | −1.85% | +0.90% | +2.19% | +2.80% |
| One dispatch for all slider pins | +2.76% | +0.83% | +4.47% | +13.54% |
| SSSE3 knight groups | −1.98% | +1.87% | −1.59% | −1.95% |
| Identical executable copy | +0.33% | +0.39% | −0.09% | +1.50% |

The cursor's four staged results ranged from −25.04% to −18.85%. Its
full and quiet medians reached 45.159 and 39.605 ns per generation. The
pawn filter's four tactical results ranged from −22.46% to −19.77%, for
a 12.459 ns median. The cold full-generator disassembly confirms that
the cursor eliminates its 12 static per-write capacity comparisons,
keeps the count in registers and validates the whole result before
publishing it. The exact ordered D9 replay passes for both candidates.
Measure their combined output and native search before keeping either.

## Layout, SEE and perft follow-ups

The ply-indexed state stack was 4.20% slower on warm make/unmake, with
all four pairs slower. Prebiased PEXT pointers removed the dependent
offset addition in the bishop and rook test-binary loops. Full generation
changed by −0.62% in the paired median, with a range from −1.19% to
+4.01%. The staged median increased 3.70%. The oriented mailbox showed
an initial −2.09% make/unmake median with a −3.09% to −0.66% range.
Check it against loaded replay before adopting the representation.

Explicitly inlining ordinary free-pawn emissions achieved the expected
machine shape, including skipping both empty directions. The full legal
median improved 0.83% in its four pairs and the staged median changed
+0.24%. The A/A control only reached two pairs. The exact SEE experiment
that skips legality queries for untouched king rays completed three pairs
and showed a large quiet SEE regression. It did not qualify.

Counting legal leaf targets brought bulk perft from 3.934 to 2.306 ns
per leaf while retaining the shared 969,767-leaf oracle. The paired median
was −41.18%, with a range from −43.55% to −37.30%. The four A/A controls
range from −6.03% to +2.52%. Qualify leaf counting independently from
normal move generation and confirm its interaction with the cursor.
The scratch leaf-count build passed all 48 `board_correctness` tests
with the Magic backend in debug and all 48 with PEXT in release. The
release assertions include seven deeper fixtures totaling 37,412,630
leaves. The cursor's separate capacity test filled every slot and checked
that a 257th move cannot publish a wrapped list.

Removing auxiliary key and piece-square updates reduced warm make/unmake
from 15.061 to 13.729 ns in the diagnostic build. The four paired results
ranged from −9.37% to −8.14%, with a median of −8.34%. Two A/A pairs
reached the load guard before the retry limit. Both diagnostic and base
preserved the full and pawn key fingerprint `976dbf3516d91626` through
all 527,174 portable transitions. This indicates the cost of the omitted
updates and their undo storage in this build. The diagnostic has a
different accounting contract from Rarog's engine.

Direct SSSE3 slider emission reduced the paired staged median 13.30%
within the compact-table family. It reached 58.505 ns, compared with
49.617 ns for the cursor on the separate same-core native-table screen.
The compact family has a broad A/A range of −11.68% to +22.49% and the
compact-table reconstruction variant had previously regressed some query
columns. Keep the staged observation separate from production selection.

## First native search combination screen

All eleven build preflights matched depth, score, node count and
reported effective branching factor on each of the 40 depth-13 bench
positions. The total is 4,391,755 nodes for every arm. This bench does
not emit best moves or principal variations. Check those on the separate
UCI cohort before treating a candidate as fully qualified.

The prepared history row arm took 1,965 versus 2,320 ms, 1,963 versus
2,196 ms, and 1,965 versus 2,220 ms across the three accepted pairs. The
two pairs with similar package load saved 10.61% and 11.49%. Keeping the
other pair gives a range from −15.30% to −10.61%. The three A/A times
changed by −2.51%, −0.50% and +3.31%. All 27 positions that searched at
least 50,000 nodes were faster in all three history pairs. No A/A
position met the same consistency test. The arm resolves five typed
side rows and the optional continuation contexts once per quiet stage,
so each move can reuse the same `piece * 64 + destination` index.

This compares non-PGO bench builds. The earlier RAR-P77 samples came
from another workload and a PGO build. They attributed 9.92% to scoring
and 2.60% to appending, and cannot explain the entire observed gain
here. CPU10/11 developed sustained foreign load during the fourth
round. The screening stop keeps all complete and rejected pairs. Test
the history arm in clean board combinations and the independent PGO
cohort. Other preliminary arms were mixed or smaller, including the
board-only combinations, and remain subject to the native replay and
paired qualification.

In the exact plain control executable, the quiet loop calls an out-of-line
scorer at `0x14003d200` for each retained move. The callee saves eight
registers, reserves 216 stack bytes, copies a 64-byte continuation context
and walks a branch-heavy iterator over four optional rows. In the exact
row-prepared executable, the loop at `0x140026360` has no calls. It uses
one shared move index for the five history table loads. The optional
contexts are resolved before the loop. These instructions show that the
change also improves compiler inlining and loop shape. Compare the same
source change under PGO to establish how much carries over.

## Clean search combinations

The outcome-blind affinity probe selected CPU18/19 with 19 of 20 joint
idle windows. All five contrasts completed four accepted pairs with
identical per-position depth, score, nodes and EBF. The combined build
also passes the targeted Magic history test for the first and last
rows, both colors, zero rows, intermittent missing contexts and reuse
of a real row at offset zero.

| Plain candidate | Median ns/node | Paired elapsed change | Pair range |
|---|---:|---:|---:|
| History row preparation | 438.549 | −10.06% | −10.63% to −8.91% |
| History rows, generation cursor and pawn-source filter | 447.771 | −10.83% | −10.98% to −4.66% |
| Same combination with perft leaf counting | 433.995 | −11.51% | −12.48% to −11.41% |
| Same combination with prepared checks in search | 435.247 | −12.25% | −16.27% to −8.85% |
| Identical executable copy | 490.123 | +0.10% | −1.37% to +0.84% |

The control medians across the first four contrasts were 488.529 to
496.157 ns/node. The combined point estimates improve on the history
loop result. Direct pairs can resolve the smaller incremental changes
between these versions. The leaf-count improvement uses its separate
perft workload.

## Combined board emission

The ordered replay passed for all three board combinations. The CPU18
paired warm screen confirmed four comparisons for each arm. The entries
are elapsed changes from the unchanged control.

| Board change | Full legal | Captures | Quiets | Staged | Perft |
|---|---:|---:|---:|---:|---:|
| Cursor and pawn-source filter | −17.25% | −20.33% | −27.24% | −25.33% | −8.83% |
| Extend the cursor to tactical emission | −17.54% | −19.13% | −27.44% | −25.87% | −6.94% |
| Cursor, pawn filter and the first leaf-count sink | −14.62% | −22.17% | −19.93% | −15.46% | −42.05% |
| Identical executable copy | −0.48% | +1.63% | +0.66% | +1.34% | +1.16% |

The cursor and pawn-source combination measured 45.368, 12.380, 39.576
and 46.091 ns across the four generation columns. Extending the cursor
to the tactical emitter adds code and produced similar results. The
first leaf-count implementation reached 2.281 ns per leaf but quiet and
staged medians were 43.793 and 51.950 ns. A second formulation keeps the
ordinary per-move output loops and tests whether it preserves leaf
counting without that measured generation tradeoff.

Testing present enemy snipers with between-square masks measured
9.919 versus 10.265 ns on capture SEE, a −3.49% paired median with
a range from −7.00% to +0.07%. Quiet SEE measured 16.839 versus 15.685
ns with the same native result checksums. The quiet regression leaves
the shipping SEE unchanged at this step.

## Follow-up perft, pins and slider backends

The loop-preserving leaf count measured 2.273 ns per leaf alongside
45.236 ns for the staged compound. Its control measured 3.534 ns per
leaf and 45.431 ns staged. The first count sink measured 2.263 ns per
leaf and 51.160 ns staged under the same protocol. The new form keeps
ordinary output close to the cursor-and-pawn control and retains the
large perft improvement. Full legal generation was 46.332 versus 45.355
ns and still merits a direct cold check.

On the earlier count formulation, static pins lowered capture generation
from 12.188 to 10.966 ns. Caching the static result reached 10.127 ns and
brought the warmed staged compound to 42.736 ns. These repeated calls
can start with the pins already available. The next cold test includes
the mutation and invalidation before each generation.

Both Hyperbola builds passed ordered replay and the exhaustive slider
occupancy test. The benchmark executables' read-only data fell from
1,004,470 to about 143,840 bytes. LLVM already vectorized the source
scalar diagonal query, while the explicit SSSE3 build changed the source
bit broadcast and reversal. On this core the PEXT control still leads
the comparable warm columns. The explicit variant measured 59.211 vs
54.709 ns full legal, 74.228 vs 61.637 ns staged and 16.111 vs 15.188 ns
make/unmake. Test loaded replay before attributing the result solely to
lookup arithmetic.

Moving the initial SEE material check ahead of occupancy did not speed
up the tested build. Capture time rose from 10.318 to 10.572 ns and
quiet time from 15.790 to 17.007 ns. The board-only diagnostic with
recapture king safety omitted took 7.205 and 14.328 ns respectively.
Its capture and quiet output checksums differ from the exact policy.
Skipping legality can also change the length of the exchange sequence,
so these numbers describe the weaker policy rather than the isolated
cost of a single predicate. The shipped code retains its exact policy.

## Final whole-engine matrix protocol

The next matrix pairs original Rarog, the initial rewrite and the
selected candidate separately within Plain and PGO. It also measures all
four peer engines under both build flavors. The predeclared order uses
12 repetitions per arm in mirrored blocks with four same-binary control
pairs. Freeze executable, profile, source and parity-proof hashes in the
run directory before timing.

Use the strict local CPU and SMT-sibling checks because brief package
bursts have occurred even when the pinned core was mostly idle. Keep a
separate sensitivity analysis for blocks whose foreign package load was
at most 10% before and throughout each timed arm. A rejected or interrupted
block is preserved and retried. Accepted blocks survive a restart and
the frozen core, input set, order and acceptance policy stay fixed.

## Load-qualified board refinements

The loop-preserving perft build was 0.50% slower than the first perft
build in direct depth-13 search pairs (range 0.00% to 1.71%). Its
same-binary control was 0.40% slower (−0.05% to +1.17%). The first
version with prepared checker reuse was 1.57% slower in this direct
comparison (−0.21% to +4.78%). Keep the loop-preserving form for its
generation and perft results. Its depth-13 proof matches depth, score
and node count. The held-out UCI protocol checks best moves and PVs
separately.

For fresh children, every iteration pays for the source transition
before generation. The following guarded medians are ns per paired
transition. Each row has four accepted comparisons.

| Board | Make/unmake | With full legal generation | With staged generation |
|---|---:|---:|---:|
| Rust with loop-preserving perft | 18.181 | 60.442 | 63.282 |
| Add static pins | 17.864 | 59.109 | 64.230 |
| Cache static pins lazily | 18.306 | 58.421 | 66.418 |
| Manta | 13.087 | 46.983 | 55.541 |
| Identical Rust executable copy | 18.279 | 60.638 | 63.789 |

Relative to the first rewrite's 84.278 ns, the loop-preserving Rust
build reduces staged compound time by about 25%. Of its 7.741 ns
gap to Manta, 5.094 ns is also present in the mutation-only column.
The lazy pin cache helps repeated-position generation, but the
fresh-child staged column is 3.136 ns slower than the uncached Rust
baseline. Search replay includes another mix of repeated board work.

The complete native depth-nine trace produced the following elapsed
changes against the first rewrite with the same replay instrumentation.
Every arm preserved the ordered replay and contributed four accepted
pairs.

| Candidate | Median | Paired range |
|---|---:|---:|
| Move cursor and pawn-source filter | −2.97% | −3.47% to −2.58% |
| Add loop-preserving perft | −3.31% | −6.52% to −2.73% |
| Add static pins | −4.01% | −4.13% to −3.66% |
| Add lazy cache for static pins | −3.77% | −3.94% to −1.54% |
| King-danger mask alone | −2.27% | −3.07% to −1.74% |
| TT move legality formulation | +0.56% | +0.06% to +0.95% |
| Oriented mailbox | +0.16% | −2.53% to +0.86% |
| SSSE3 Hyperbola | +12.32% | +11.89% to +13.08% |
| AVX2 paired rays with PEXT single rays | +4.72% | +4.28% to +5.05% |
| Identical executable copy | −0.36% | −0.55% to −0.22% |

The AVX2 pair has the same exhaustive coordinate-ray answers as PEXT.
It also increased warm staged time from 62.465 to 65.541 ns. Retain
PEXT for this CPU. Compare the king-danger candidates directly
against the loop-perft board because the separate native gains may
overlap.

The direct king-mask comparison kept the loop-preserving perft build as
the control. Each row used four load-qualified pairs. The clean engine
preserved all 40 depth-13 scores and node counts. Static pins improved
the recorded board operation mix more than the king mask alone, while
the clean engine showed the clearer gain with the king mask alone.

| Candidate | Native D9 all-calls | Clean depth-13 search | Clean paired range |
|---|---:|---:|---:|
| Prepared king-danger mask | −1.92% | −4.48% | −9.56% to −2.83% |
| Prepared mask and static pins | −2.99% | −0.89% | −3.44% to +1.98% |
| Identical executable copy | −0.05% | −0.32% | −1.52% to +3.00% |

On the native generation-only replay, the mask reduced elapsed time
3.71% (1.31% to 4.21%) and the static-pin combination reduced it 5.73%
(4.71% to 6.12%). The A/A changed −0.24%. The selected search
combination uses the mask with the existing pin calculation.

The SEE variant that tries to skip leaper checks around an unmoved,
initially safe king passed exact ordered replay. Its warm capture and
quiet medians were 10.996 and 17.119 ns, up from 10.313 and 15.712 ns.
Keep the existing exact recapture safety path.

## Repetition, dense king moves and mutation

The CPU14 campaign selected its core from idle telemetry only. Each
direct comparison below has four accepted pairs against the prepared
king-mask build.

| Candidate | Native D9 all-calls | Clean depth-13 search | Isolated result |
|---|---:|---:|---|
| Bounded repetition tail | +0.60% | +0.75% | Draw-call replay +2.34% |
| Dense king danger fallback | +0.46% | −0.03% | Fresh full generation −2.83% |
| Reuse captured mailbox byte | +0.17% | — | Warm make/unmake +2.80% |
| Fused double-push relocation | +0.96% | — | Warm make/unmake −0.55%, bulk perft +0.96% |
| Identical executable copy | −0.44% | +1.77% | Draw-call replay +0.11% |

The compact repetition iterator removed two bounds branches from
release assembly. Its draw-call regression held in every accepted
pair, and the full replay also favored the existing traversal.
The dense fallback saved 1.622 ns in fresh full generation, with every
pair faster. Fresh staged generation ranged from −5.63% to +2.94%.
Test the same fallback with its compile-time use limited to full
generation to see if the full benefit carries without the staged cost.

The warmed mailbox and double-push candidates both reduced staged
generation elapsed, even though neither changes the generator. Their
native replay and target transition rows give the more direct evidence
for selecting a change.

## Selected pin lookup

The packed table passed all 1,119,744 full-ray occupancies against an
independent coordinate scan, including edge blockers. The native
replay and depth-13 search preserved all ordered board results and
the recorded search scores and node counts.

| Candidate | Native D9 all-calls | Clean depth-13 search | Fresh full | Fresh staged |
|---|---:|---:|---:|---:|
| Packed PEXT pin x-rays | −1.14% | −0.91% | +1.06% | −6.62% |
| Cached king coordinates | +0.57% | −0.19% | −0.89% | −4.96% |
| Dense fallback limited to full generation | −0.09% | −0.38% | −2.45% | −4.03% |
| Identical executable copy | +0.14% | −0.40% | +0.05% | −0.15% |

Each column above uses four accepted pairs. The packed-table ranges
were −1.87% to −0.07% in all-calls replay, −1.50% to −0.27% in clean
search and −7.80% to −5.19% for fresh staged generation. The separate
generation-only replay yielded −1.50% (−1.62% to −1.44%) across three
accepted pairs, with two accepted A/A pairs. It reached its load retry
limit before four. Because the packed table has the clearest native
and staged improvements, it is the selected candidate. The existing
Magic pin calculation remains the backend for non-PEXT builds.

Fresh make/unmake plus staged generation measured 58.796 ns with the
pin table, versus 63.392 ns for the preceding Rust build and 53.645 ns
for Manta. Make/unmake alone measured 16.834 and 12.352 ns respectively.
The king-coordinate cache grew the board from 272 to 280 bytes and
increased mutation time in three of four pairs. The full-only fallback
helped full generation and stayed within the clean engine's A/A
range. The selected source uses the prepared map when available
and individual king-destination probes otherwise.
