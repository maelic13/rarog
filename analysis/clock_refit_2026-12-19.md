# Does the clock need another fit, above all at `10+0.1`? (2026-12-19)

Research asked for by the maintainer on 2026-12-19, after Basilisk ported
the same clock and fitted it. No match was played. The zero-game reads are
on stored games; the one new read, self-play recordings whose results were
not looked at, is [RAR-R54](../docs/experiments/RAR-R54.md), registered
before it was made.

## Decision

**No change, and no re-fit now.** Nothing shows Elo left in the clock at
`10+0.1` that a run of reasonable size could find. One real misfit was
found, the falling-score factor is about 1.65 times too shallow for
Rarog's scores, and RAR-R51's own 60,000 games price its correction at
about +1 to +2 Elo, not told from zero.

## 1. Why theta's gain did not show at `10+0.1`

**Most likely because at `3+0.03` the gain was more time, and at `10+0.1`
there was no more time to give.** Each arm's time over its opponent's in
the same games, resampled by game (`q1_time.py`):

| Match | Control | Whole game | Moves 1–20 | Lowest clock, % of the base: arm, seeds | Elo |
|---|---|---:|---:|---:|---:|
| RAR-R49 | `3+0.03` | 1.014 | 1.138 | 13.8, 15.2 | +1.7 ± 8.3 |
| RAR-R50 | `3+0.03` | 1.057 | 1.285 | 7.5, 15.5 | +17.6 ± 6.1 |
| RAR-R52, A | `3+0.03` | 1.035 | 1.118 | 8.3, 12.9 | +9.7 ± 5.9 |
| RAR-R52, B | `3+0.03` | 1.052 | 1.279 | 6.1, 13.1 | +2.8 ± 6.1 |
| RAR-R53, theta | `3+0.03` | **1.042** | 1.154 | 7.3, 12.7 | +10.6 ± 4.8 |
| RAR-R53, theta | `10+0.1` | **1.011** | 1.156 | **3.3, 3.4** | +1.4 ± 5.6 |

- Theta moves the first twenty moves by the same 15% at both controls. If
  that were the gain it would show at both.
- At `3+0.03` the seeds kept about an eighth of the base to the end and
  theta plays nearly half of that. At `10+0.1` the seeds already keep 3.4%.
- **The size fits.** Elo on the whole game's time gives 155 ± 43 Elo a
  doubling over the six matches, where RAR-M92 measured 135 for node rate
  and RAR-M97 122 for double time at `10+0.1`. It expects +2.5 at
  `10+0.1`. Elo on the first twenty moves' time expects +7.2 there and
  fits the matches worse (χ² 20.6 against 11.3, on five).
- *How sure:* inferred. Neither model fits well; RAR-R50 and RAR-R52's B
  spend alike and read 15 Elo apart. The two reads of theta are 9.2 ± 7.4
  apart, so part of the difference may be noise.

- *Time is not all a clock gives.* Basilisk's new clock beat its old one
  while using less time (section 4), so the fit above holds for Rarog's
  arms, which share one form, and is no general rule.

**The two limits are not the reason either.** RAR-R51's 27% and 35% are
the fitted search's games on the seeds. On RAR-R53's games at `10+0.1`:

| | Seeds | Theta |
|---|---:|---:|
| `TmOptScaleTimeCap` sets the optimum, of all moves | 34% | **64%** |
| The same, moves 1–20; 21–40; 41–60; after 60 | 0; 2; 41; 87% | 0; 57; 100; 100% |
| The time those moves take, of the game's | 16% | 34% |
| `TmMaxTimeShare` sets the maximum | 47% | 55% |
| Moves that reached that maximum | **0** | **0** |

- **`TmMaxTimeShare` does nothing in play.** It set the maximum on 324,430
  moves of both arms and no move reached it. There is nothing to fit.
- **`TmOptScaleTimeCap` sets only where the clock settles** after about
  move 40, when a side lives on its increment. In a model of the clock
  that gives the measured arms' time through move 20 within 6%, raising
  it by half spends 1.5% more through move 80, worth at most 2.6 Elo, and
  takes the lowest clock a third lower; lowering it by a quarter spends
  1.4% less.

## 2. The falling-score factor is too shallow for Rarog

RAR-R54: at both controls the factor is off Stockfish's operating point,
by its frozen rule **mis-scaled**, and the other way from Basilisk's.

| | `3+0.03`: Stockfish 19, Rarog | `10+0.1`: Stockfish 19, Rarog |
|---|---:|---:|
| Searches at the floor | 74.4%, 77.9% | 75.1%, 81.0% |
| Searches at the ceiling | 7.3%, **3.8%** | 6.1%, **2.6%** |
| The weights' correction | ×1.63 [1.45, 1.78] | ×1.71 [1.59, 1.84] |

- *Why the other way:* Basilisk had scaled the weights up for its smaller
  score unit before it read them, and by too much. Rarog took
  Stockfish's numbers as they are, on a unit half Stockfish's size.
- *What the correction is worth:* RAR-R51's tune played both weights two
  steps up against two steps down for 60,000 games: +0.7 ± 1.5 Elo for
  the one, +0.3 ± 1.5 for the other. The correction is seven steps. Along
  a straight line that is **+1.8 ± 3.8 Elo**; if the best value is the
  corrected one, half, **+0.9 ± 1.9**. At `3+0.03`; nothing prices it at
  `10+0.1`.
- *The weights alone overshoot:* times 1.65 with the base kept they put
  8.7% and 6.4% of searches at the ceiling against Stockfish's 7.3% and
  6.1%, and 70% and 73% at the floor. The exact conversion also lowers the
  base to about zero, outside its option's range.
- Being at Stockfish's operating point is a reason to look, not evidence
  of Elo.
- *The settled-move constants:* Rarog's best move has stood 1.12 and 1.18
  times as many iterations as Stockfish's, outside the rule's 10%. Rarog
  also completes more of them, 16 against 14 and 18 against 16 at the
  median, and the share of the depth is about the same. Nothing is owed.

## 3. Does anything justify a re-fit

No. What each candidate could give, and what it would take to see it, at
the rates of RAR-R53 (about 5,400 games an hour at `3+0.03`, 1,500 at
`10+0.1`):

| Candidate | Likely size | To see it |
|---|---|---|
| A tune at `10+0.1` over the clock | Under the +1.4 ± 5.6 a 15% reshape read there; no spare time left | About 40 hours for 60,000 games, then its gate |
| The two limits on the surface | 0 for one, at most 2.6 for the other, with a lower clock | The same tune |
| The falling weights ×1.65 | +1 to +2 | ±1.8 takes about 43,000 games at `3+0.03`, 8 hours, or 39,000 at `10+0.1`, 26 hours |
| Basilisk's constants as a third arm | Between the seeds and theta, which 4,000 games did not tell apart | ±3 takes about 14,000 games at `10+0.1`, 9 hours |

**Basilisk's constants, checked.** The mapping is right: the
1.13 on the optimum and its inverse on the maximum's constants reproduce
its budget (`TmMaxConstMin` rounds to 27,824, not 27,823). Every constant
not listed must be set to Stockfish's value by hand, since Rarog's defaults
are theta, or the arm played on RAR-R51's tune binary, whose defaults they
are. Its two weights in Rarog's units are about 298 and 139 (×0.97 over the
recordings' material). In the model it spends 0.82 of the base through
move 20 at `10+0.1`, between the seeds' 0.75 and theta's 0.91.

## 4. How the two engines spend their time, measured

Added the same day, when the maintainer asked whether the games had been
read. The first version of this note had taken Basilisk's figures from its
record; these are recomputed from both engines' stored games by one script
(`q4_spend.py`), which reproduces that record's.

| Clock, and whose games | Base spent through move 20 | Time used, of all it had | Unspent at the end, % of base | ms a move |
|---|---:|---:|---:|---:|
| **`3+0.03`** | | | | |
| Rarog's fit (RAR-R53) | 0.794 | 90.3% | 16.0 | 64.0 |
| The port's first values (RAR-R53) | 0.689 | 86.4% | 22.3 | 61.4 |
| Basilisk's new clock (BAS-S75) | 0.760 | **86.4%** | 21.1 | 66.7 |
| Basilisk's old clock (BAS-S75) | 0.770 | 91.7% | 12.6 | 70.7 |
| Stockfish 16 HCE (RAR-M99) | 0.890 | 93.7% | 10.3 | 66.2 |
| **`10+0.1`** | | | | |
| Rarog's fit (RAR-R53) | 0.858 | 93.5% | 11.1 | 211.6 |
| Basilisk's new clock (BAS-M43) | 0.820 | 91.7% | 12.9 | 230.5 |
| Basilisk's old clock (BAS-M43) | 0.780 | 92.8% | 11.2 | 233.0 |
| Stockfish 16 HCE (RAR-M99) | 0.883 | 94.6% | 9.2 | 212.0 |

Milliseconds a move compare only inside one match, since games differ in
length.

- **Basilisk's new clock does spend less,** and beat its old one by +13.8 ±
  10.7 and +12.2 ± 7.9 Elo with 6% and 1% less time a move.
- **But the Basilisk Rarog has met is 1.12.0, on the old clock.** In
  RAR-M99's games it used slightly more time than Rarog, 68.3 ms a move
  against 67.3, less of it before move 20 (0.774 of the base against
  0.814) and more from move 20 to 40. RAR-M100's field says the same, 74.9
  against 71.7. No game has met Rarog with the new clock.
- So Basilisk's strength in those matches is no evidence for spending
  less. What is evidence is its new clock against its old, on Basilisk.
  The maintainer asked for its constants to be played in Rarog, and they
  were, the same day ([RAR-R55](../docs/experiments/RAR-R55.md)): +1.0 ±
  7.8 Elo against theta at `10+0.1` and −4.1 ± 7.0 at `3+0.03`, not told
  apart. The decision stands: no change.

## What reopens it

- E.11.1's reads at `10+0.1`, the longer control or four threads under the
  gate's line, or narrower than the `3+0.03` lead by more than their
  combined interval: the clock's block as PLAN has it.
- **After the evaluation's last fit,** before E.10: RAR-R54's read again,
  ten minutes, since a new evaluation moves the size of its scores.
- If E.10's clock block is registered: `TmMaxTimeShare` stays off it; the
  two falling weights move as one scale, started from today's value, with
  ×1.65 inside the range.

## Evidence layer

Time and limits from stored games, the budget recomputed by the engine's
formula; the factor's shares from recordings, with the last move's score
standing in for its average on both sides; Elo only where a stored match is
named. No rated control was read: the clock's behaviour at two minutes and
longer is open.

**Artifacts:** `local/analysis/artifacts/clock-refit-2026-12-19/`:
`q1_time.py` (`f35dee28…`) and `.txt`, `q1_fit.py` and `.txt`,
`q2_falling.py` (`5de34c44…`), `q2_read.json` (`a4ac6b64…`), `q3_price.py`
(`07a09b28…`) and `.txt`, and the two recordings.
