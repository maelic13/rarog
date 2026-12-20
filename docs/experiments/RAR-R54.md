# RAR-R54 — Is the clock's falling-score factor scaled to Rarog's scores? Self-play recordings of the fitted clock at `3+0.03` and `10+0.1` against Stockfish 19's own, no match and no score read — REGISTERED 2026-12-19, before any recording; READ 2026-12-19: mis-scaled, about 1.65 times too shallow, its correction priced at +1.8 ± 3.8 Elo, no change

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-19 by the agent, on the
  maintainer's request of that day to find out whether the clock needs
  another fit. The recordings are the agent's, about ten minutes on an
  idle host.
- Disposition: observation — read 2026-12-19: **mis-scaled** by the frozen rule, too shallow: to sit at its limits as often as Stockfish's, the factor's two weights would be multiplied by 1.63 [1.45, 1.78] at `3+0.03` and 1.71 [1.59, 1.84] at `10+0.1` (predicted 1.15 [0.9, 1.5], a miss high); RAR-R51's 60,000 games price the correction at +1.8 ± 3.8 Elo, so no match is recommended and nothing changes.
- **Kind:** research, a read of the clock's inputs. It changes no default
  and plays no match: the games' results are not read.
- **Research question:** the clock's falling-score factor is
  `(11.48 + U) / 100` held between two limits, `U` a weighted sum of two
  score drops in the search's own units. The form and first weights are
  Stockfish's, whose scores are another size: an even-chance score is 304
  in Stockfish's units and 154 in Rarog's at material 58. Does Rarog's
  factor sit at its floor and its ceiling as often as Stockfish's does?
- **Why asked:** Basilisk found the same factor about 1.7 times too steep
  for its scores on such recordings (its clock packet of 2026-12-14,
  section 13.16). A prior, not evidence for Rarog.
- **Hypotheses:** (1) the factor is off scale, and RAR-R51's tune, which
  moved the two weights by a third and a sixth of a step, could not see
  it; (2) it is near enough to scale, by the fit or by chance.

## The recordings (frozen)

Basilisk's recorder `tools/diag/clock_signals.py` (SHA-256 `58c0643e…`,
read-only, run from its place): an engine plays itself, one process a
side, Threads 1, Hash 64, the UHO book from its first line, the tool
keeping the clocks; 15 games at a time.

| Recording | Engine | Control | Games |
|---|---|---|---:|
| `own-3s` | `rarog-e175bake-pext-pgo.exe` (`3651848d…`, `7f8d772`, the head's clock), no option set | `3+0.03` | 300 |
| `own-10s` | the same | `10+0.1` | 120 |
| `donor-3s` | Stockfish 19, Basilisk's stored recording (`b2d0bacc…`) | `3+0.03` | 60 |
| `donor-10s` | the same (`c24869ad…`) | `10+0.1` | 120 |

Stockfish 19's clock is the port's origin in every constant read here
(`sf_19` and `feb944e2` compared in `src/search.cpp` and
`src/timeman.cpp`). A recording with a failed game, or a time loss, is
reported; with more than 1% of either it is void and made once again.

## The read (frozen)

`local/analysis/artifacts/clock-refit-2026-12-19/q2_falling.py`
(`5de34c44…`), written and checked on the donor's recordings alone: the
donor against itself returns a scale of 1.000, and with its weights
doubled 0.500, at both controls.

- **Units:** a printed score becomes the search's own by each engine's
  win-rate polynomial, read from its source.
- **Population:** Basilisk's: searches with an earlier own search, five
  completed iterations, a final score that is no mate and inside ±200
  printed, and an earlier final score that is no mate.
- **The stand-in:** the last move's final score stands for its average,
  which no engine prints, on both sides alike. Both engines form the
  average by one rule. Basilisk measured the stand-in's own error on its
  factor at 2% to 6% of the scale.
- **The scale `c`:** what Rarog's two weights would be multiplied by for
  its factor to sit at the floor and the ceiling as often as
  Stockfish's, at one control, with its 95% interval resampled by game.
- **The stability line:** `rho`, Rarog's mean number of iterations since
  the best move last changed over Stockfish's.

## Use, frozen

1. **Scaled:** at both controls Rarog's share at the floor is within five
   points of Stockfish's and its share at the ceiling within 0.75 to 1.33
   times. Nothing is owed.
2. **Mis-scaled:** at both controls the interval of `c` lies wholly above
   1.25, or wholly below 0.80. The two weights become a candidate arm,
   proposed to the maintainer with its cost; nothing is changed here. *The
   line:* two steps of either weight, about a fifth, changed at most 14
   of 298 searches and 1% of the time in RAR-R51's wire read, so a
   smaller error cannot pay for a match.
3. **Not shown:** anything else. Nothing is owed.
4. `rho` within 0.9 to 1.1 at both controls keeps the stability line;
   outside, it is reported, and decides nothing alone.

## PRE-REGISTERED PREDICTION

- `c` at `3+0.03` **1.15, 80% band [0.9, 1.5]**; at `10+0.1` the same
  band. *Basis:* Basilisk's converted weight, 3.01, carried from its unit
  (138 at material 58) to Rarog's (154) is 2.70, 1.14 times theta's 2.37;
  both evaluations are hand-crafted.
- Scaled 0.45, mis-scaled 0.2, not shown 0.35.
- `rho` within 0.9 to 1.1 at both controls: 0.65.
- *Falsifier of hypothesis 2:* use 2.

**Exposure before this registration:** the zero-game read of the stored
clock matches' time use (`q1_time.py` beside the reader). No Rarog
recording exists and no score drop of Rarog's has been computed.

## The command

```powershell
D:\code\rarog\.venv\Scripts\python.exe -B D:\code\basilisk\tools\diag\clock_signals.py record --engine D:\code\rarog\tools\test_engines\rarog-e175bake-pext-pgo.exe --base-ms 3000 --inc-ms 30 --games 300 --workers 15 --out D:\code\rarog\local\analysis\artifacts\clock-refit-2026-12-19\own-3s.jsonl
```

`own-10s.jsonl` the same with 10000, 100 and 120 games.

## RESULT — read 2026-12-19: the factor is mis-scaled, too shallow, at both controls

- **Run:** the registered commands from `93b2b8a`, 15:23 to 15:31 local, on
  an idle host (under 4% CPU before the start): 300 games and 39,101
  searches at `3+0.03`, 120 and 15,808 at `10+0.1`; no failed game, no
  time loss. Recordings `own-3s.jsonl` `7c20aca4…`, `own-10s.jsonl`
  `92681e29…`. The reader unchanged (`5de34c44…`), run once:
  `q2_read.json` `a4ac6b64…`.

| | `3+0.03` | `10+0.1` |
|---|---:|---:|
| Searches read, Stockfish 19 and Rarog | 5,416; 27,479 | 10,901; 11,832 |
| At the floor | 74.4%; 77.9% | 75.1%; 81.0% |
| At the ceiling | 7.3%; 3.8% | 6.1%; 2.6% |
| `c` [95%] | **1.63** [1.45, 1.78] | **1.71** [1.59, 1.84] |
| Iterations since the best move changed | 9.4; 10.5 | 12.2; 14.4 |
| `rho` [95%] | 1.12 [1.06, 1.18] | 1.18 [1.09, 1.29] |
| Median depth | 14; 16 | 16; 18 |

- **By use 2, mis-scaled:** both intervals of `c` lie wholly above 1.25.
  Stockfish's numbers were taken as they are on a score unit half
  Stockfish's size, and Rarog's scores do not swing twice as far to make
  it up.
- **By use 4, `rho` is outside 0.9 to 1.1** and is reported: Rarog
  completes more iterations, and the share of the depth is about equal.
- **The candidate and its price, as use 2 asks.** The two weights times
  1.65 (391 and 185). RAR-R51 played each two steps up against two steps
  down for 60,000 games: z +0.85 and +0.43 over the whole run, +0.7 ± 1.5
  and +0.3 ± 1.5 Elo. The correction is 7.1 steps of each: +1.8 ± 3.8 Elo
  along a straight line, +0.9 ± 1.9 if the best value is the corrected
  one. Resolving +1.8 takes about 43,000 games at `3+0.03`, 8 hours, or
  39,000 at `10+0.1`, 26 hours. The exact conversion would also lower the
  factor's base to about zero, which its option's range does not reach. **The agent recommends against playing it.**
- **PREDICTION CALIBRATION:** `c` 1.15 [0.9, 1.5]: **missed high** at both
  controls. "Mis-scaled" (0.2): happened. `rho` inside the line (0.65):
  **missed.** *Why:* the basis carried Basilisk's corrected weight over by
  the score unit, which assumes that both hand-crafted evaluations swing
  alike from move to move. Rarog's swings less.
- **Where it goes:** [`analysis/clock_refit_2026-12-19.md`](../../analysis/clock_refit_2026-12-19.md),
  the decision on the clock. The read is repeated after the evaluation's
  last fit, before E.10.

**Retry trigger or `closed`:** a new evaluation fit landed, or E.10's
clock block at its registration.
