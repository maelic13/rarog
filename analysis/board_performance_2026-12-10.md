# Rarog board performance

## First measurement pass

The baseline is `70bd0653eac2de717a6249e2e9117742519879a2` on `e4-rebuild`.
This branch explores board changes at the maintainer's request. The initial
experiments preserve the existing board API and search inputs. Measure board
operations directly, and use the engine bench fingerprint only to screen for
unexpected behavior changes. The branch does not advance Phase E.

Manta's A.5 work showed why an isolated query is insufficient. A cached result
can move work into a preceding mutation. Measure isolated queries alongside a
fixed, ordered board workload with a mutation-only control. Freeze one input
sequence and check that all builds produce the same moves and results. Use the
available 512-position Manta corpus for a second workload when the benchmark
accepts it. The early replay is a board workload built from positions and legal
moves. It does not claim to reproduce production call frequencies.

| Candidate | Mechanism | Prediction and falsifier |
|---|---|---|
| Exact check query | Project post-move friendly slider sets onto rays from the enemy king. Combine direct and discovered checks for each direction. | Single-check queries with sliders should need fewer lookups. Keep the candidate only if the isolated check row improves consistently without a mixed-workload regression. Validate check answers against actual post-move checkers. |
| Threshold exchange | Avoid work in the existing exact legality check or filter slider work before a recapture. Preserve the threshold result, tactical flags and king safety. | A candidate should improve capture or quiet threshold SEE and avoid a regression in the other class. Repeated null or mixed results leave the baseline in place. |
| Move and undo | Fuse relocation for moves whose piece identity stays the same, especially captures and double pawn pushes. Use existing incremental keys and piece-square operations. | Mutation should improve across fixed boards and the evolving workload without moving work to check generation. Board state, clocks, hashes and raw move ordering must match. |

Build the arms with the same pinned compiler, LTO profile, target and features.
Freeze and hash each executable before timing. Use the same nonzero logical
processor for both arms and keep each paired block short. Alternate arm order
and retain raw samples. Use the median paired ratio and show its spread. A
screened change needs deterministic board qualification and an unchanged
fixed-depth fingerprint before the branch describes it as behavior-preserving.
Unconfirmed microbenchmark wins and reference-engine timings do not establish
an engine speed or strength gain.
