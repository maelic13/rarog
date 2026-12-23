# RAR-R56 — Does a search that spends its whole maximum in a won ending cost wins? Stored games at `10+0.1` and `3+0.03`, and won endings searched again at 18 times their clocks — REGISTERED 2026-12-23

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-23 by the agent (PLAN E.10), before
  any outcome was read. The agent runs it, about ten minutes.
- Disposition: open — registered 2026-12-23, before any outcome was read.
- **Kind:** research, zero games: a defect's cost read from games already
  played, and timed searches. Evidence layer: game results of stored
  matches, observational; time. It changes nothing in the engine.
- **Use:** E.10's one decision. Not serious, the step closes and is
  skipped (maintainer direction 2026-12-22); serious, a repair is designed.
- **The defect** (RAR-R46, RAR-R47): at `180000+2000` one won rook ending
  (rec3) took the clock's whole maximum, 132 s, 70 s of it in one
  re-search. A stop on such a search read −10.4 ± 8.1 Elo and left.
- **Hypotheses:** (1) *harmless:* the search spends its maximum when the
  score or the best move is still moving, and the time buys what it
  should; (2) *harmful:* the time is wasted on a won game, and the moves
  after it are starved enough to give wins away; (3) harmless at the short
  controls we play and harmful at the lists' long ones.

## A correction before the read

PLAN said that none of 324,430 moves at `10+0.1` reached its maximum. The
analysis it rests on (`analysis/clock_refit_2026-12-19.md`, section 1) says
that of the moves whose maximum *the clock's share* sets, and not of all.
The reader's check below finds the maximum reached on the seeds' arm of the
same games: 985 of 318,680 moves within 3 ms of it (0.31%), and 3,981 of
445,260 at `3+0.03` (0.89%). Reaching it is the clock's ordinary work. So
PLAN's proposed line, more than one search in ten thousand, would have
called every version of this clock serious; the line here is what such a
search costs.

## Data and tools (frozen)

The head's clock is theta's (`7f8d772`) in every arm read; the search is the
head's but for speed passes that leave the tree alone.

| Control | Games | Match and the arm read |
|---|---:|---|
| `10+0.1` | 7,000 | `rar-r53-ltc` and `rar-r55-ltc`, `e175theta`; `rar-m99-sf16-ltc`, `e173port` |
| `3+0.03` | 22,648 | `rar-r53-gate` and `rar-r55-stc`, `e175theta`; `rar-m99-sf16-stc` and `rar-m99-basilisk`, `e173port`; `rar-e90-gate`, `seeds` |

In `local/analysis/artifacts/e10-long-think-2026-12-23/`: `read_games.py`
(`805e58d4…`) and `long_control.py` (`277c10ba…`), whose engine is
the head, `rarog-dev-20261222-fb617dee-windows-x64-pext.exe`
(`610D1C99…`). *Checked before this registration,* on the seeds' arm of
RAR-R53, which the read does not use, and with no outcome looked at: over
763,940 moves the recomputed maximum is overrun by 1 ms at most, so the
clock and the formula are rebuilt exactly.

## Read 1: the games

- **Won:** the side's own previous printed score is +200 or more, or a mate
  for it. **Ending:** neither side has more than 8 points of pieces (knight
  and bishop 3, rook 5, queen 9). **Reached:** the move took at least 98%
  of its recomputed maximum and had a choice.
- **A treated game** has a reached search in a won ending, and is classed by
  the first: the score band (200, 300, 500, 1000 up) and the men (to 5, 6
  and 7, 8 up). **Control games** stood in a won ending of the same class
  and reached the maximum in none.
- **The ceiling:** the points the treated games fell short of a win, all of
  them, as Elo over all games read. A perfect repair could not return more.
- **The excess:** those points less what the control games of the same
  classes lost, with a 95% interval resampled by game. *Its bias:* a search
  reaches its maximum where the position is hard, so the excess overstates
  the harm. It is an upper reading, not an effect.

## Read 2: longer clocks

No game of this search exists at a control longer than `10+0.1`. One won
ending a game, up to 1,200, drawn at random from the `10+0.1` games, is
searched twice from a fresh process: at the clocks the game had, and at 18
times them (`180+1.8`). The share that reaches the maximum is compared
pair by pair. *Its limit:* a fresh process has an empty table, so both
shares run high; the comparison is between the two. rec1 to rec3 are run
once at RAR-R46's two controls, for the record; they give a side a whole
clock at move 72 and later, which no game does.

## Rules (frozen)

1. **Serious** if a game was lost on time after such a search, or if at
   either control the excess is 1.0 Elo or more with its interval wholly
   above zero.
2. **Not answered for long controls** if in read 2 the longer clocks reach
   the maximum more than twice as often and the discordant pairs say so at
   5% (two-sided sign test). Then E.10 stays open, and a match at a longer
   control is put to the maintainer with its cost.
3. **Otherwise not serious:** E.10 closes `NO_CHANGE`.

*Why 1 Elo:* a repair owes a gate of up to 6,000 pairs that lets a true −5
through two times in three, so a defect smaller than that cannot be told
from its repair's own cost.

## PRE-REGISTERED PREDICTION (frozen 2026-12-23)

| Reading | Prediction, 80% band |
|---|---|
| Moves that reach the maximum, `10+0.1`; `3+0.03` | 0.35% [0.2, 0.7]; 1.0% [0.6, 1.6] |
| Moves in won endings that do, `10+0.1` | 0.4% [0.1, 1.5] |
| Treated games of 7,000 at `10+0.1` | 100 [30, 300] |
| The ceiling at `10+0.1` | 1.5 Elo [0.3, 4] |
| The excess at `10+0.1` | +0.3 Elo [−0.3, +1.0] |
| Time losses after such a search | none, 0.97 |
| Read 2's shares, long over short | 1.0 [0.5, 2.0] |
| rec3 at `180000+2000` reaches its maximum again | 0.8 |
| Serious by rule 1; not answered by rule 2 | 0.08; 0.1 |

- *Basis:* the seeds' arm above; theta's maximum has a lower cap (6.443
  against 6.873 optima) and its budget is spent earlier; RAR-R47 found that
  letting such searches run was the better play.
- *Most likely failure:* the treated games are too few and the excess's
  interval is wide; the ceiling then carries the decision's sense, though
  rule 1 decides.

## Read 2's first run, void (2026-12-23)

Read 2 was started at 13:43 while another project's build used the whole
processor: the agent printed the load, 100%, and did not stop on it. A
timed search that shares its core ends at its maximum for the host's reason
and not the engine's, so neither part is read. Its figures had been seen
when this was written: 9.25% of the searches at the games' clocks reached
the maximum and 6.75% at 18 times them, and rec3 reached it at
`180000+2000`. Files: `void-busy-host/`.

It is run again whole, `long_control.py` and its 1,200 positions unchanged,
by `run_read2.py`: it starts only after 60 quiet seconds by the harness's
own check, and a run beside which a build or another engine appears is void
again, its figures unshown. The rules and the prediction stand.
