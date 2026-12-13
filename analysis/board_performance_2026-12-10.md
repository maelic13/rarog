# Rarog board performance

*Added 2026-12-13:* the commits this packet names without code marks left the
repository with their branch. RAR-P78 says which bundle holds them.

## First measurement pass

The baseline is `70bd0653eac2de717a6249e2e9117742519879a2` on `e4-rebuild`.
This branch explores board changes at the maintainer's request. The initial
experiments preserve the existing board API and search inputs. Measure board
operations directly, and use the engine bench fingerprint to screen for
unexpected behavior changes. This is a board-only investigation outside Phase E.

Manta's A.5 work showed why an isolated query is insufficient. A cached result
can move work into a preceding mutation. Measure isolated queries alongside a
fixed, ordered board workload with a mutation-only control. Freeze one input
sequence and check that all builds produce the same moves and results. Use the
available 512-position Manta corpus for a second workload when the benchmark
accepts it. The early replay builds board sequences from positions and legal
moves. Production call frequencies come from a separately recorded trace.
Manta's record is in `docs/HISTORY.md` under A.5 at `e564c17`.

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

## Workload and screening results

Timings use Rust 1.100.1, the release profile with fat LTO, the PEXT backend
and `target-cpu=x86-64-v3` on an Intel Core Ultra 7 165H. Each pair uses one
pinned performance core and alternates arm order. The runner waited for a CPU
load of at most 12% before starting each pair. A block supplied seven samples
per class. The tables report median paired changes in elapsed time, so lower
values mean less time. These are plain builds and board playback timings.

The depth-eight baseline searched 261,202 nodes over 40 roots and supplied
1,935,536 replay records. Its 261,202 real makes included 100,686 ordinary
captures and 5,868 double pushes. It performed 437,761 threshold SEE calls,
219,577 threat calculations, 174,844 move-list calls, 99,689 check-mask fills,
and 55,736 canonical legal-move validations. Full `gives_check` occurred zero
times in this compact-search trace. The depth-nine replay has 1,005,278 source
nodes and 7,326,807 records. Recorded and ordinary source node counts agreed
at both depths. Playback checks ordered results, keys and checker sets.

| Screen | Observation |
|---|---|
| King-centred `gives_check` | Manta corpus replay spent 18.13% less time in `check-many` in the first four pairs. The follow-up with fused double-push and generalized unmake spent 13.08% less in that class over six pairs. |
| Extra ray filter | Static geometry reduced the repeated-check class by 9.14% from baseline and had a weaker result than the simpler combined-ray query. Filtering the post-make checker set had a 0.58% slower transition-only point estimate. |
| TT geometry | Both the line-table and small ray-table variants left the canonical legal-move class without a consistent improvement. |
| SEE | The boolean king predicate cost 2.17% more over the synthetic mixed workload. Leaper-first was inconclusive. The target-ray filter cost 4.67% more in the recorded SEE class and 6.59% more in recorded `all`. |
| Generic relocation | The combined check and generic relocation arm cut depth-eight recorded `all` time by 2.46%, with a range from 9.04% less to 2.56% more. On depth nine its paired median was 0.22% more. |
| Fused ordinary capture alone | Depth-eight `none` took 6.37% less time, with all five pairs faster by 2.03% to 13.91%. The `all` median was 0.60% less, with a range from 13.39% less to 0.35% more. |

## Repeating the corpus replay

`board_replay` defaults to Rarog's tracked board-v2 position suite. It also
accepts a text file with one FEN per line, such as Manta's
`tests/data/board_micro_positions.fen` at `e564c17`. Build both arms from the same
instrument source and equivalent flags. Require identical preflight and work
rows, and keep the raw sample rows from runs on the same core.

```powershell
cargo +1.100.1 bench --offline --bench board_replay -- --preflight-only
cargo +1.100.1 bench --offline --bench board_replay -- --positions path-to-corpus.fen
```

The recorded trace SHA-256 values are
`8dc7031519b045d7fc8a145fa2b5f23c573d4fa8ddfd748e1d4b8038f2477ebf`
for depth eight and
`8bac82fed3d68fbb75e6e625148687fd3921ad7e0118809b23caf6d301037190`
for depth nine. Recording and playback adapters were installed on scratch
exports. The committed corpus replay works directly with the board API.

## Accepted board changes and initial confirmation

Keep the king-centred check query and the fused ordinary capture. The check
query combines the relocated slider and discovered checkers in each ray lookup.
A fused capture writes the new occupant once and toggles total occupancy only
at the mover's source. Undo uses the same bitboard updates in reverse. The
normal piece-square sum, position keys and special-move paths retain their
semantics. The branch keeps the existing SEE and board representation.

| Workload | Median time change | Six paired results |
|---|---:|---:|
| Depth-nine recorded replay, transition control | −4.15% | −6.64% to −2.62% |
| Depth-nine recorded replay, all timed board calls | −1.77% | −4.22% to +21.79% |
| Manta corpus, check query once per visit | −9.22% | −14.17% to −6.56% |
| Manta corpus, multiple check queries per visit | −14.29% | −20.48% to −9.75% |
| Manta corpus, all timed replay operations | −3.45% | −6.94% to +2.06% |

The recorded transition control fell from a median 37.86 to 36.17 ns per
source node. Benefits in the query and transition classes reproduced. The
mixed recorded result varied between pairs, and full `gives_check` was absent
from the recorded search. A production NPS or strength gain is still unmeasured.

Validation covered 98 board and SEE tests in debug with magic and 98 in release
with PEXT. The final candidate matched the complete depth-nine record, rejected
an incorrect expected source node count, and matched `bench 13` at 4,391,755
nodes and 2.341 geometric mean EBF. Start-position `perft(5)` returned 4,865,609.
`cargo fmt --check` and `cargo clippy --all-targets --all-features -- -D warnings`
passed. Raw pairs, trace files, manifests and the scratch trace adapter are in
`local/analysis/artifacts/board-performance-2026-12-10/` in this worktree.

## Idle-host repeat

The maintainer reported that Firefox had been playing video during the early
work. Repeat the final comparison under the quieter host condition before
treating the mixed result as reproducible. Freeze the same depth-nine trace,
PEXT binaries and CPU 12. Alternate arm order over 12 pairs for `none` and
`all`, including an identical-baseline-binary control for each class. Start a
pair only at 6% whole-host CPU or below. Retain all completed samples and report
pair medians, their spread, and how often the candidate wins. Repeat on the
512-position corpus and recheck contenders on the same recorded workload.

Expect the ordinary capture path to retain a transition-cost gain and the
king-centred query to retain a repeated-query gain. Whole-board speed is the
open question. Prefer the implementation with a stable task-specific gain and
no clear penalty across the full board workload. The identical-binary runs
show the session's noise floor.

### Results with Firefox closed

The depth-nine replays ran on logical CPU 12 and the 512-position Manta
corpus ran on logical CPU 10. The executable hashes and input hashes were
recorded before each run. Each row has 12 pairs and reports change in
elapsed time. Every timed pair passed the 6% whole-host load gate at entry.

| Workload | Median time change | Pair range | Faster pairs |
|---|---:|---:|---:|
| Depth-nine recorded replay, transition control | −4.23% | −11.15% to −0.38% | 12/12 |
| Depth-nine recorded replay, all timed board calls | −1.81% | −19.85% to +1.87% | 10/12 |
| Manta corpus, check query once per visit | −7.23% | −8.79% to +3.24% | 10/12 |
| Manta corpus, multiple check queries per visit | −12.45% | −15.74% to −3.34% | 12/12 |
| Manta corpus, all timed replay operations | +0.55% | −7.07% to +3.30% | 6/12 |
| Identical baseline binaries, transition control | +0.43% | −2.00% to +10.69% | 3/12 |
| Identical baseline binaries, all timed board calls | −0.03% | −4.63% to +33.66% | 6/12 |

The median transition time moved from 37.84 to 35.98 ns per source node.
Across all timed board calls it moved from 97.35 to 95.61 ns per source node.
These are medians for the individual builds. The percentage column uses
the median of the paired ratios. The identical-binary arms used the same
SHA-256 and still showed occasional large differences. The early mixed
Manta-corpus gain did not reproduce. The gains that did reproduce were the
repeated check query, the trace's transition control, and a smaller gain
across the recorded search's mix of calls.

### Contender repeat

The depth-eight comparisons use the original board as the reference. The
depth-nine comparisons test additions to the accepted board in c2837ee.
All rows replay the full mix of timed board calls and passed exact preflight.

| Candidate | Reference | Median time change | Pair range | Faster pairs |
|---|---|---:|---:|---:|
| King-centred query with general relocation | Original, depth eight | −0.13% | −2.70% to +0.91% | 4/5 |
| Fused ordinary capture alone | Original, depth eight | −0.58% | −1.31% to +2.16% | 3/5 |
| SEE target-ray filter | Original, depth eight | +3.83% | +0.82% to +5.17% | 0/5 |
| Fused double-pawn push | Accepted, depth nine | +1.09% | −9.65% to +7.28% | 2/6 |
| SEE leapers first | Accepted, depth nine | +0.67% | −0.86% to +4.23% | 1/6 |

Retain c2837ee. Captures accounted for 38.5% of real makes in the
depth-eight trace. Double pushes accounted for 2.2% and the extra fast
path gave inconsistent results. Both SEE changes cost time across the
recorded mix. All 40 `bench 13` positions independently matched in
completed depth, score and visited nodes. Timings cover one Intel host and
plain PEXT builds. The magic backend was covered by correctness tests.
Whole-engine NPS and Elo remain unmeasured.

The quiet-host manifests, raw samples and paired ratios are in
`local/analysis/artifacts/board-performance-2026-12-10/idle/` in this
worktree.
