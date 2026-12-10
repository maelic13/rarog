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

## Second measurement pass

Screened separately, before inspecting any timing of the implementations:

- Compare the combined direct and discovered check query with a variant that
  skips occupancy-dependent lookup when its unobstructed ray has no friendly
  slider. The small table trades a load and a branch for each skipped lookup.
- Apply the same unobstructed-ray filter to calculating the precise checker
  set after a make. The mutation-only replay measures whether the skips pay.
- In out-of-check legal-move validation, an ordinary non-king move can newly
  expose only a slider through its source square. Compare directional ray masks
  with the earlier line-table lookup. Keep king, en passant and in-check paths
  exact. Require a consistent gain in the legal-query row and no regression
  in the mixed replay before keeping either geometry representation.

## Search workload confirmation

Record one baseline fixed-depth search through the standard 40 positions.
Check it against an uninstrumented binary before replaying its board calls.
The ordered stream holds original thresholds, move encodings, exact results,
and real and null transitions. Build playback without recording hooks. Replay
every transition in every class, with `none` as the transition control and
`all` as the primary timed result. Use paired process medians, compare repeats
on the same pin and record the per-pair range.

Two final variants get separate screens before any combination. A fused
ordinary capture keeps the destination occupied and toggles total occupancy
only at the source. It should reduce mutation time without added work for a
quiet move. SEE may skip target slider lookups when no current attacker is on
the corresponding unobstructed ray. Its benefit must survive the extra tests
on a mixed workload, especially when captures have no legal recapture.
