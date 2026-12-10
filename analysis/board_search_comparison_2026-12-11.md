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

Test each mechanism separately before combining it. Recheck changes against
the original board and the preceding winner. Use the actual search trace and
engine fingerprints to prevent a speed result from shipping changed search
behavior. Compare remaining gaps in operation cost and per-node call rates
before choosing another round. Record whether a gap comes from a distinct
semantic contract or from an implementation that can be improved in Rust.
