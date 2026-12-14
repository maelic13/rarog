# RAR-M97 — E.16.3: the ported search on four threads: stalls, the stop and large pages without games, then what four threads are worth and whether they keep their clock — REGISTERED 2026-12-14

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before any game. Part 1 is the agent's, read
  the same day; part 2 is the maintainer's, about four and a half hours.
- **Kind:** observation, with two frozen uses. It accepts no change for strength.
- Disposition: observation — no stall, no time loss and no move past its clock at four
  threads, so the 30 ms stay out; four threads are worth 1.40 doublings [1.26, 1.55], not
  shown under the old search's 1.37.
- **Use:** whether the port gets back the 30 ms the old clock kept in reserve at several
  threads (E.16.1, item 3b: without it about 1.3% of four-thread games were forfeited on
  the old engine); and whether the ported threads are worth less than the old ones were,
  which would go to the maintainer beside E.4.4.5's four-thread meter.
- **Earlier answers:** RAR-M83 (four threads worth 1.37 doublings of the old search's own
  time, [1.18, 1.55]; Stockfish 18 1.54), RAR-M82 (one logical CPU a physical core),
  RAR-R41 (the stall), RAR-M94 (the four-thread form at `3+0.03`, no time loss).

| Arm | Source | `bench 13` | SHA-256 |
|---|---|---:|---|
| the port | `9ab8f7d` | 2,817,446 | `ACE6920395D752EB77F600E74EBF0E219827C66224510CF6EBB465B9C32D7117` |
| `e15base` | `3e7e777`, the pre-rebuild head, with the reserve | 4,391,755 | `A8F618A084B6BA9C63877C279645FA37F34E23465AB04FC01B8F45DBC17D1653` |

## Part 1: without games — READ 2026-12-14

The checks E.16.3's card prescribes; none carried a prediction. `checks.py`, three
engines at once, each on four physical cores; `checks.txt`.

| Check | Read |
|---|---|
| `go depth 13` on bench position 15, 30 tries at 4 threads and 30 at 2 | no stall; longest 0.14 and 0.22 s |
| The 40 bench positions to depth 18 at 4 threads, three tries each | no stall in 120; longest 1.96 s |
| *Control:* the compact kernel, position 15, depth 13, 4 threads, 12 tries | 10 stalls of 60 s, so the check can see one |
| Time past a move's maximum on clocks of 60 to 400 ms, 2,160 moves each | at 1 thread 1.5 ms at most, at 4 threads 1.6 ms |
| Node rate, 4 threads over 1, the bench positions | 3.75 times (3.18 and 11.92 million a second) |
| Large pages, Windows, `bench` at 4 threads | on |
| Large pages, Linux (WSL, kernel mode `madvise`), after a search at 4 threads | 166 of 170 MB of the large regions; the rest is the program, libc and the small heap; none with `LargePages` off |
| The PGO profile | the build's check names the port's two node functions and passed: both copies of each trained |
| The shared tables | one set by construction, sized by the threads (`the_tables_have_their_dimensions`); no test to rewrite |

So the stall of D.19 left with the compact kernel, and at four threads the stop is as
prompt as at one. That says the engine answers in time on an idle host; whether it does
over a thousand games is part 2's.

## Part 2: the matches

Colosseum CLI 0.5.0 as pinned, the UHO book in random order, no adjudication, a 20 ms
margin, 1,000 games a leg, in this order (`run_e163.ps1`):

| Leg | Arms | Control | Hash | At a time | Seed | About |
|---|---|---|---:|---:|---:|---|
| `threads` | the port at 1 thread against itself at 4 | `10+0.1` | 256 | 3 | 2026121411 | 2 h 40 min |
| `odds` | the port at 1 thread against itself at 1 thread with twice the time | `10+0.1`, `20+0.2` | 256 | 14 | 2026121412 | 55 min |
| `4t` | the port at 4 threads against `e15base` at 4 | `3+0.03` | 64 | 3 | 2026121413 | 50 min |

The four-thread legs use the list `2,4,6,8,16,18,20,22,24,26,28,30`, one logical CPU a
physical core. `odds` is what RAR-M83 took from RAR-M78: the worth of a doubling, which
has to be the port's own. `4t` is RAR-M94's form: the fast control is where a clock runs
lowest, and the arm with the reserve beside it says what is the host's.

**Rules, frozen:**

1. **The instrument:** `threads` is read only if four threads search at least 3.5 times
   one thread's nodes a second over the leg and 3.3 in each fifth of it (RAR-M83's floors).
2. **The reserve:** a time loss by the port at four threads in `threads` or `4t`, or a move
   there that takes longer than the clock it had, restores the 30 ms. An event within 60
   seconds of one by `e15base` or in another game, or under an install, an update or a scan
   in Windows' logs, is the host's, and the leg is played again once.
3. **What four threads are worth:** D is the gain of four threads over the gain of double
   time, by RAR-M83's method. If D's 95% upper bound is below 1.37, it is a finding for the
   maintainer. Otherwise E.16.3 has nothing left to repair and closes.
4. `4t`'s Elo is reported and decides nothing.
5. No early stop, no extension; an interrupted leg resumes at its seed.

**What it can see:** D to about ±0.2; and a forfeit rate of 1.3% a game, the old defect's,
with near certainty in either leg. None in 2,000 games bounds it under 0.15%.

### First attempt at `threads`: void, 2026-12-14

Started 12:04, stopped by the maintainer at 12:43 after 217 games. Another session on the
host compiled and ran test suites meanwhile (12:13, 12:15 and, almost without a break,
from 12:24:50), by its own log of commands.

| Stretch, by the games' end | Games | 1 thread, M nodes/s | 4 threads | Longest wait beyond the engine's own clock | Time losses |
|---|---:|---:|---:|---:|---:|
| 12:04 to 12:13 | 47 | 2.78 | 11.42 | 1.2 ms | 0 |
| 12:13 to 12:16:30 | 20 | 2.48 | 9.59 | 57 ms | 0 |
| 12:16:30 to 12:24:50 | 47 | 2.80 | 11.28 | 3.7 ms | 0 |
| 12:24:50 to the end | 103 | 1.46 | 5.63 | 480 ms | 6 |

All six time losses, two by one thread and four by four, fall in the last stretch, where
the engines had half their speed. They are the host's and say nothing on the reserve. Rule 2
names installs, updates and scans and not a compile, so this is a judgment, made on the
speeds and the other session's log and not on the score, which the progress lines had
shown. The leg starts again from its first game at the same seed, and this is the one
replay rule 2 allows.

*Added before the replay:* the ratio of rule 1 does not see such a load (it read 3.9 in the
last stretch), so a fifth of `threads` in which one thread searches under 2.4 million nodes
a second, 85% of the clean stretches, is a loaded one and the leg is not read.

The games are kept in `local/tools/results/rar-m97-threads-void-20261214/`.

### The result: no time loss, the reserve stays out, no finding — READ 2026-12-14

Played 14:42 to 19:36 from the first game, the host idle at each start. `m97_read.txt`.

| Leg, 1,000 games | Elo | Time losses | Lowest clock of a game, the port | Moves past their clock |
|---|---:|---:|---:|---:|
| `threads`, four threads over one | +171.5 ± 10.0 | 0 | 57 ms at four, 60 at one | 0 |
| `odds`, double time over single | +122.2 ± 10.5 | 0 | 83 and 70 ms | 0 |
| `4t`, the port over `e15base` | +8.0 ± 11.4 | 0 | 111 ms (`e15base` 34) | 0 |

1. **The instrument is valid:** four threads search 4.09 times one thread's nodes a second,
   4.08 to 4.09 in the fifths. One thread keeps 2.80 to 2.85 million a second in every
   fifth, over the 2.4 added before the replay.
2. **The reserve stays out:** no time loss and no move past its clock in 2,000 games of the
   port at four threads, so a forfeit rate over 0.15% a game is excluded at 95%. A move ran
   past its maximum by 1 ms at most at `10+0.1`. At `3+0.03` one ran 272 ms past it with 351
   ms left (game 795, 19:25:04), at half the usual node rate; a move of game 798 four
   seconds later was as slow, so it is read as the host's, an inference. The next was 6 ms,
   that move of game 798.
3. **Four threads are worth D = 1.40 doublings** [1.26, 1.55]. The upper bound is over 1.37,
   so no finding: nothing says the port's threads are worth less than the old search's
   (1.37 [1.18, 1.55]), and Stockfish 18's 1.54 is inside the interval too.
4. `4t` decides nothing. It is not a gain of the threads: the rebuilt board has not been
   read at one thread at this control.

**A fault of the reader, repaired before this was written:** RAR-M81's pattern for a move's
comment took no minus sign, and a hold is recorded as −1 ms where the engine's rounded time
passes the arrival. 4.5% to 8.0% of the moves were dropped, so the first printing
(`m97_read-dropped-moves.txt`) showed clocks at 0 and 15 moves past their clock, none of
them real. With every move read, the rebuilt clocks agree with the runner's, and the
verdicts of rules 1 and 3 are unchanged. RAR-M83's and RAR-M94's games have no such hold;
RAR-M96's reader allowed it.

| Prediction | Read | |
|---|---|---|
| No time loss at four threads, 0.85 | none | hit |
| No move past its clock, 0.8 | none | hit |
| Node rate 3.75 [3.55, 4.0] | 4.09 | miss, high |
| Four threads +120 [+100, +140] | +171.5 | miss, high |
| Double time +84 [+68, +100] | +122.2 | miss, high |
| D 1.43 [1.2, 1.7] | 1.40 | hit |
| `4t` −5 [−35, +25] | +8.0 | inside |

*Calibration:* two misses of magnitude with one cause: Stockfish's +134 and +87 were taken as
the port's scale, and the port gains about 1.4 times as much from both. The ratio, which is
what the rule reads, held. Why the scale differs is not read. The node rate was taken from
part 1's bench positions; RAR-M83's match form had read 4.02.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- No time loss at four threads: 0.85. No move past its clock: 0.8.
- The node rate, four threads over one: 3.75 [3.55, 4.0]; the instrument valid, 0.93.
- Four threads: +120 Elo [+100, +140]. Double time: +84 [+68, +100]. D 1.43 [1.2, 1.7];
  P(a finding by rule 3) 0.05. *Basis:* RAR-M83's Stockfish read +134 and +87, whose search
  and sharing of tables these are, shaded for our thread pool.
- `4t`: −5 Elo [−35, +25]. *Basis:* RAR-M96's −50.7 at `3+0.03` plus about 30 for the board,
  and something for more tables shared between threads.
- *Most likely failure:* a burst of the desktop app during a leg, seen as a slow fifth.

Files: `local/analysis/artifacts/e163-2026-12-14/` (ignored): `checks.py`,
`pages_linux.py`, `run_e163.ps1` (its dry run passed for all three legs), `m97_read.py`,
which reproduces RAR-M83's 4.02 times and +139.0 and RAR-M94's +96.6 on their kept games.
