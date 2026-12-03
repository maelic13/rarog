# RAR-R41 — D.19's card: a multi-thread `go depth` on bench position 15, at two and four threads, with bounded helpers and two search variants, its clock under timed play, and how often games spend a clock that way — READ 2026-12-03

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-02 and 2026-12-03 by the agent, under the
  maintainer's delegation of 2026-12-02 (work through the night). Not
  registered before the counts: a zero-game card, an observation recorded
  after them, with no prediction. The questions are PLAN D.19's card,
  frozen on 2026-11-27.
- Disposition: observation — the `go depth` stall is not the helpers' unbounded depth (helpers held to the limit stall 3 of 30, to the limit plus two 8 of 30, against 5 of 30); it is a line carried to the line bound by extensions: the bound at four times the depth stalls 0 of 30, no extension past twice the depth 1 of 30, both moving the one-thread bench (−4.7%, −4.2%); it occurs at two threads (1 of 30); under a clock the position spends up to the hard limit, 70% of the clock, at four threads, and six times the control positions' time at one; in gate games a move spending half a healthy clock is rare (about one in 250 games a side at four threads); none of the card's candidates repairs it on the `go depth` path alone, and the two that work change the search everywhere.
- **Kind:** a zero-game card for a research leaf (PLAN D.19): stall counts
  with a fixed timeout and engine-reported times, not speed reads, on a
  host not held idle for timing. Evidence layer: counts of stalls and
  search times on one position; move times in gate games. Not Elo.
- **Engine:** `d241ff3` (the engine source of `master` at `60b37dd`,
  `bench 13` **3,694,298 / EBF 2.324**), the PEXT PGO build `pext-1.exe`
  of RAR-P73's base pool for the base counts and the timed reads, and a
  non-PGO release build of `d241ff3` with an experiment patch for the
  variants (below), whose unset mode reads 3,694,298.

## Method

- **Stall counts** (`analysis/artifacts/d19/pos_hang_threads.py`, RAR-P62's
  `pos_hang.py` with the thread count an argument): a fresh process per
  try, `ucinewgame`, `go depth 13` on bench position 15
  (`8/8/p1p5/1p5p/1P5P/P1P5/8/K1k5 w - - 0 1`), a stall being 15 s
  without an output line, then `stop`; 30 tries a configuration.
- **Variants**, one experiment build whose variable `D19_MODE` picks the
  variant at run time, never committed (recipe:
  `analysis/artifacts/d19/d19_variants_patch.py` and
  `d19_mechanism_patch.py`, applied in that order to `d241ff3`):
  - `helper_cap`: helpers keep the `go depth` limit; `helper_cap2`: the
    limit plus two plies (PLAN D.19's proposal);
  - `fails4`: under `go depth` the window opens fully on a side after 4
    fails, not `AspMaxFails` (20);
  - `ext2x`: no singular search and no extension at a node whose ply is
    at least twice the iteration's depth (Stockfish's guard "to avoid
    search getting stuck": every extension at `sf_16`, `68e1e9b3`,
    `src/search.cpp` step 15; at `6808f781` it bounds only the late-move
    re-search's extension);
  - `lb4`: the line bound at four times the iteration's depth, not eight.
- **Timed searches** (`timed_tail.py`): position 15 and four control bench
  positions (1, 8, 20, 30), ten searches each from a new game, at
  `go wtime/btime 10000 winc/binc 100` and `60000/600`, one and four
  threads, Hash 64; the search's wall time and its last completed depth.
- **Games** (`long_moves.py`): each side's clock rebuilt from the
  `TimeControl` tag and the move times Colosseum records, in RAR-S141's
  and RAR-S142's four-thread gates (2,472 and 4,828 games) and RAR-S136's
  one-thread gate (1,066 games), all at `3+0.03`; moves spending a share
  of a clock of at least 1,500 ms before them.

## Results

**Stalls at `go depth 13`** (30 tries each; the finished tries' median
and longest time):

| Build and mode | Threads | Stalls | Finished: median, longest |
|---|---|---|---|
| base (PGO) | 4 | 4 | 0.8 s, 22.0 s |
| base (PGO) | 2 | 1 | 0.4 s, 1.8 s |
| experiment, no mode | 4 | 5 | 1.2 s, 3.5 s |
| `helper_cap` | 4 | 3 | 1.1 s, 17.7 s |
| `helper_cap2` | 4 | 8 | 1.0 s, 15.4 s |
| `fails4` | 4 | 4 | 0.2 s, 0.7 s |
| `ext2x` | 4 | 1 | 0.8 s, 4.1 s |
| `lb4` | 4 | **0** | 1.0 s, 4.1 s |

`bench 13` at one thread: no mode **3,694,298**; `ext2x` 3,539,836
(−4.2%); `lb4` 3,520,291 (−4.7%).

What a stall is, read from its last lines: the main thread fails low again
and again at depth 11 to 13, each re-search costing about twice the last
(at two threads 10.7 M, 14.5 M, 19.9 M, 38.8 M, 78.3 M, 169 M nodes)
while the bound sinks 300 to 600 cp a step, with seldepth about 110. Under
`fails4` the window opens after four fails, yet the stalled tries print
nothing after depth 12: the main thread stays inside one root search for
more than 15 s. The window walk multiplies the cost; the cost is the tree.

**Under a clock** (ten searches each; wall time):

| Clock | Threads | Position 15: median, range | Controls: median of the four medians |
|---|---|---|---|
| `10+0.1` | 1 | 1.3 s, 0.86–1.73 s | 0.35 s |
| `10+0.1` | 4 | 2.8 s, 0.66–7.06 s (four at 7,055 ms) | 0.33 s |
| `60+0.6` | 1 | 9.96 s, every search | 1.31 s |
| `60+0.6` | 4 | 34 s, 10.0–42.4 s (five at 42,439 ms) | 1.47 s |

7,055 ms and 42,439 ms are the hard limit, 70% of the clock. At one thread
and `60+0.6` every search completes depth 17 at 1.7 s and spends the
remaining 8.3 s on depth 18, failing low three times. The search under a
clock is the same tree: on this position it spends the clock failing low,
at one thread too, once the depth is high enough.

**In games** (moves spending a share of a clock of at least 1,500 ms):

| Gate | Threads | ≥ 30% | ≥ 50% | ≥ 65% |
|---|---|---|---|---|
| RAR-S141 (both arms) | 4 | 405 of 374,431 moves | 18 | 5 |
| RAR-S142 (both arms) | 4 | 847 of 758,393 | 37 | 13 |
| RAR-S136, `d713kern` | 1 | 114 of 70,062 | 7 | 3 |
| RAR-S136, `d7classic` | 1 | 47 of 69,875 | 0 | 0 |

A move spending half a healthy clock comes about once in 250 games a side
at four threads, and one spending the hard limit about once in 1,000.
Whether those moves are this mechanism is not read: the games record no
position per move.

## Reading

- **Card question 1:** two threads stall too (1 of 30), less often than
  four.
- **Card question 2:** a timed search on the position spends its clock
  failing low, up to the hard limit at four threads; in games such moves
  are rare at `3+0.03`. That makes the repair a strength question, as the
  card said it would, but one whose exposure in the gate games is small.
- **Card question 3, refuted:** helpers bounded under `go depth` do not
  remove the stall (3 and 8 of 30 against 5). The trigger PLAN named, the
  helpers' unbounded depth, was a reading of the code, and it is wrong.
- **Mechanism, by intervention:** the line bound at four times the depth
  removes the stall (0 of 30), and `sf_16`'s guard (no extension past
  twice the depth) almost removes it (1 of 30). The stall is a line carried
  to the line bound, eight times the depth, by extensions; the shared
  table at more than one thread is what lets the tree reach it at depth
  13, since one thread does not stall at that depth. Both interventions
  change the one-thread tree (`bench 13` −4.7% and −4.2%), so neither is a
  repair "on the `go depth` path alone"; LINE_BOUND's own comment records
  that four times the depth lost a minor in the KBNK anchor.
- **No `go depth`-only repair** among the candidates the card named.
  Either intervention could be confined to a multi-thread `go depth`,
  keeping `bench 13` and timed play as they are, but that makes a
  fixed-depth search a different search from a timed one and leaves the
  timed waste above in place: a symptom hidden, not a repair. A repair is
  a change to the whole search and takes a game gate
  (`docs/rules/gating.md`, repair case 3: it changes shared search
  signals in the rated configuration).

## Files

`analysis/artifacts/d19/` (ignored): the scripts named above, the two
patch recipes, `variants.sha256` (the experiment builds' SHA-256), the
stall outputs `base-4t.out`, `base-2t.out` and `var-<mode>-4t.out`, the
timed reads `timed-<threads>t-<wtime>.tsv` and `.txt`, and the game counts
`long15-*.txt`; the addendum's driver, outputs and hashes under `foreign/`.

## Addendum 2026-12-03: Stockfish and Reckless on the same position

Asked by the maintainer ("do Stockfish and Reckless have this problem?").
An observation recorded after the counts, as the card's. Same script
(`pos_hang_threads.py`), same position, a fresh process per try, a stall
being 15 s without an output line; each engine at its own default hash
(the script sets none). The host was not checked idle first (RAR-S143 had
just stopped; no match, build or other session's job was running): these
are stall counts, not speed reads. Binaries: Stockfish 19's release
(`stockfish-19-windows-x86-64-universal.exe`, SHA-256
`45bc8e49…bcbd0`) and Reckless's development build of `8d7d1dd8`
(`reckless-dev-20261126-8d7d1dd8-windows-avx2-pgo.exe`, SHA-256
`427673f9…a0aa8d`), the commit whose source was read; both hashes in full
in `analysis/artifacts/d19/foreign/engines.sha256`.

| Engine | `go depth` | Threads | Stalls | Finished at four threads: median, longest | A stall's last line |
|---|---|---|---|---|---|
| Stockfish 19 | 13 | 1 / 4 | 0 of 10 / 0 of 30 | 0.1 s, 0.3 s | — |
| Stockfish 19 | 25 | 1 / 4 | 0 of 10 / 0 of 30 | 0.2 s, 0.6 s | — |
| Stockfish 19 | 35 | 1 / 4 | 0 of 10 / 0 of 30 | 0.4 s, 1.1 s | — |
| Reckless `8d7d1dd8` | 13 | 1 / 4 | 0 of 10 / 0 of 30 | 0.1 s, 0.2 s | — |
| Reckless `8d7d1dd8` | 25 | 1 | 3 of 3 (stopped after 3: one thread repeats itself) | — | depth 22, seldepth 87, −7,693 upper bound |
| Reckless `8d7d1dd8` | 25 | 4 | 10 of 10 | — | depths 14 to 21; eight inside a window walk, bounds from −1,109 to −7,446 |

One more Reckless try at one thread with a 240 s stall: depth 22
completes at 50.7 s (−7,763), depth 23 at 54.1 s (−1,242, its window
swinging between −1,682 and −7,067 on the way), then depth 24 prints
nothing for 240 s; `stop` answers at once (`bestmove a1a2`). Stockfish
scores the position about −950 to −1,100 cp from depth 25 to 35, with
seldepth 46 at depth 35.

**Reading** (another engine's behaviour is a prior about the mechanism,
not evidence about Rarog's tree). Reckless has the stall, at one thread and at four, with
Rarog's signature: an iteration failing low again and again, each
re-search dearer, the score swinging by thousands of centipawns between
a lost-pawn-ending estimate and a promotion; four threads reach it at a
lower depth than one, as in Rarog. Stockfish does not have it on this
position up to depth 35. In their source (read at `6808f781` and
`8d7d1dd`), neither guards an extension by ply on the main path:
Stockfish keeps a ply guard only on the late-move re-search's extension,
Reckless none, and both extend the TT move by up to three plies on a
singular result. So the extension guard is not what separates the
engine that stalls from the one that does not; that weakens this card's
reading of the mechanism (a line carried to the line bound by
extensions) as the whole story, though `ext2x` and `lb4` remain the only
interventions measured that remove the stall in Rarog. The score's
instability on this position (an evaluation far from the searched
result, so the aspiration window chases it) is the common factor between
Rarog and Reckless; it is not measured here.
