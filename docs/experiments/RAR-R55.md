# RAR-R55 — Basilisk's clock constants in Rarog against Rarog's fitted clock, on one tune build: 2,000 games at `10+0.1`, then 3,000 at `3+0.03`, for information — REGISTERED 2026-12-19, before any game; AMENDED the same day, before any game: both reads halved; PLAYED 2026-12-19: not told apart at either control, theta stays

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-19 by the agent, at the
  maintainer's request of that day: a match against Basilisk's constants
  "just for info". The agent had recommended against it on cost
  ([`analysis/clock_refit_2026-12-19.md`](../../analysis/clock_refit_2026-12-19.md)).
- Disposition: observation — played 2026-12-19: **not told apart**, by the frozen use 3: Basilisk's constants read +1.0 ± 7.8 Elo against Rarog's fitted clock at `10+0.1` over 2,000 games (predicted 0 [−6, +6], inside) and −4.1 ± 7.0 at `3+0.03` over 3,000 (predicted −5 [−11, +1], inside); no fault or time loss; theta stays and nothing is owed.
- **Kind:** an observation with a frozen use. It changes no default.
  Evidence layer: Elo in games on the clock, on a tune build without PGO,
  both sides alike.
- **Research question:** both engines run the same clock form with their
  own fits. Does Basilisk's fit, which spends less of the clock and
  spends it later, play better or worse in Rarog than Rarog's own?
- **Hypotheses:** (1) *more time wins:* Rarog's fit, which uses more of the
  clock at `3+0.03`, is ahead there and level at `10+0.1`; (2) *the later
  spending is better:* Basilisk's is level or ahead at `10+0.1`, where
  both use the whole clock; (3) no difference these games can see.

## Arms

One binary on both sides, `tools/test_engines/rarog-e174clock-tune.exe`
(RAR-R51's, SHA-256 `1D5CDAEF…0E9631A5`, `bench 13` 1,951,663 under any
clock). Its defaults are the port's first values, so what an arm does not
name stands at Stockfish's.

- **`r55basclock`:** 18 options, `arm.txt` (`AB6D9579…`): `TmOptScaleBase`
  13687, `TmOptConstBase` 33752, `TmOptConstLog` 37916, `TmOptConstMax`
  5543, `TmOptScaleTimeCap` 21927, `TmMaxConstBase` 29862,
  `TmMaxConstLog` 27087, `TmMaxConstMin` 27824, `TmMaxScaleCap` 6082,
  `TmMaxScalePlyDiv` 13958, `TmTimeAdvantageMul` 910,
  `TmStablePliesHigh` 1884, `TmInstabilityPerChange` 2040,
  `TmIncreaseDepthShare` 490, `TmFallingEvalBase` 2165,
  `TmFallingEvalMax` 1726, `TmFallingEvalPrev` 298, `TmFallingEvalIter`
  139.
- **`e175theta`:** the engine's fitted clock, RAR-R51's theta, 23 options
  (`theta-2000.txt`, `E14685C6…`).

**The mapping, checked against Basilisk's source** (`check_budget.py`): on
3,672 clocks at both controls the arm's optimum is within 1 ms of
Basilisk's formula and its maximum within 7.2 ms, the rounding of the
optimum times six. The two falling weights are Basilisk's 308 and 144
times 0.967, the ratio of the two engines' score units over the material
of RAR-R54's `3+0.03` searches.

**What it is not:** Basilisk's clock whole. Basilisk also ends a search on a
fail high past twice the optimum, which Rarog refuted for itself
(RAR-R47), and keeps two move overheads in reserve.

## The reads (frozen)

| Read | Control | Games | Seed | Directory |
|---|---|---:|---:|---|
| 1 | `10+0.1` | 2,000 | 2026121901 | `local/tools/results/rar-r55-ltc` |
| 2 | `3+0.03` | 3,000 | 2026121902 | `local/tools/results/rar-r55-stc` |

Colosseum CLI 0.6.0 (the pin), fixed matches, Hash 64, one thread, 20 ms
margin, 14 at a time, the UHO book in random order, no adjudication, no
tables: RAR-R53's conditions. The read is the runner's final `Elo` line,
whose ± is its 95% interval: about ±7.9 at read 1 and ±6.8 at read 2. No
early stop and no second run. Faults and time losses within the runner's
allowance of 1%; over it the run goes to the maintainer.

Beside the reads, deciding nothing: each arm's time by `q4_spend.py`.

## Use, frozen

1. **Read 1's interval wholly above zero** for Basilisk's constants: they
   become a candidate for the clock, to be gated under a registration of
   its own; read 2 says what they cost at `3+0.03`. Until then theta
   stays.
2. **Read 1's interval wholly below zero:** Rarog's fit is better at
   `10+0.1` too, and the question is closed.
3. **Anything else:** not told apart; theta stays, and nothing is owed.
4. Read 2 alone never makes a candidate: theta was fitted at that control.

## PRE-REGISTERED PREDICTION

For Basilisk's constants against theta:

- **Read 1: 0 Elo, 80% band [−6, +6]**; use 3 with 0.93, use 1 with 0.03.
- **Read 2: −5 Elo, 80% band [−11, +1]**; its interval wholly below zero,
  0.3. *Basis:* the clock's model puts theta 3% ahead in time over a game
  at `3+0.03` and level at `10+0.1`; 3% is about 6 Elo at 135 to 155 a
  doubling, less a little for the steeper falling factor, which RAR-R54
  asks for.
- The arm leaves more of its clock unspent than theta at `3+0.03` (0.9).
- No time loss by either arm (0.9).
- *Falsifier of hypothesis 1:* read 2 at or above zero.

**Exposure before this registration:** RAR-R53's reads of theta against
the port's first values; the zero-game reads of both engines' stored
games; the two dry runs; and the deterministic clock probe, on which the
two arms differ in 296 of its 298 shared searches. No game of these two
arms has been played.

## The command

About 80 minutes for read 1 and 35 minutes for read 2, on an idle host.
`run_r55.ps1` (`5F415FB0…`) checks the binary and both option files;
the same command resumes a stopped read with its stored games and skips a
completed one (Amendment 2). Its dry run passed on
2026-12-19, and `check_dryrun_r55.py` found each arm carrying exactly its
file's options plus Hash 64 and Threads 1, at the registered clocks, games
and seeds.

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\r55-2026-12-19\run_r55.ps1
```

`-Only ltc` or `-Only stc` plays one read.

**Artifacts:** `local/analysis/artifacts/r55-2026-12-19/`; the runs, `local/tools/results/rar-r55-ltc`
and `rar-r55-stc`.

## Amendment 1 (2026-12-19, before any game): both reads halved

The maintainer wants a direction and not a gate. Read 1 goes from 4,000
games to 2,000 and read 2 from 6,000 to 3,000; the sizes, intervals, times
and launcher's hash above are the amended ones. The arms, seeds, order and
uses stand, and so do the predicted sizes; the chances that depend on the
interval's width are set again for it (use 3 was 0.9, use 1 0.05, read 2's
interval below zero 0.5). *What it costs:* a true difference under about 8
Elo at `10+0.1`, or 7 at `3+0.03`, will usually read as use 3, and a point
estimate inside its interval ranks nothing. The dry run and the options'
check passed again on the halved reads.

## Amendment 2 (2026-12-19, after 243 games of read 1): the launcher resumes

The maintainer stopped read 1 with 243 of its 2,000 games stored, no fault
among them, and the launcher (`2B4645D9…`) refused to go on because the
directory held games. Colosseum itself resumes: its dry run on that
directory answers `resume`, "the stored configuration is this one". The
launcher now does too (`5F415FB0…`), skips a completed read, and refuses a
directory whose status it does not know. Arms, sizes, seeds, uses and
predictions are untouched, and the 243 games count: this is the one
registered read in two sittings, not a second run. The running score was
on the maintainer's screen and in the log the agent read; a fixed size
leaves it nothing to decide.

## RESULT — played 2026-12-19: not told apart at either control, theta stays

The maintainer's run, read 1 in two sittings (Amendment 2). For
Basilisk's constants against theta:

| | Read 1, `10+0.1` | Read 2, `3+0.03` |
|---|---:|---:|
| Games | 2,000 | 3,000 |
| **Elo, 95%** | **+1.0 ± 7.8** | **−4.1 ± 7.0** |
| nElo, 95% | +2.0 ± 15.2 | −7.2 ± 12.4 |
| Pentanomial | 9, 227, 517, 243, 4 | 27, 381, 724, 336, 32 |
| Faults, time losses | 0, 0 | 0, 0 |
| Book seed | 2026121901 | 2026121902 |

Both runs completed, the recount of each `games.pgn` agrees with the
runner, and both sittings of read 1 carry one configuration
(`bc63dbbd…`) and one binary.

**Use 3 applies:** read 1's interval holds zero, so the two fits are not
told apart, theta stays, no default changes and nothing is owed. This is
not a finding that they are equal: at `10+0.1` a difference of up to about
9 Elo for Basilisk's constants, or 7 for theta, fits these games. Read 2
alone makes no candidate (use 4), and its sign ranks nothing.

**How each spent its clock** (`spend_r55.py`, deciding nothing):

| | `10+0.1`, Basilisk's | theta | `3+0.03`, Basilisk's | theta |
|---|---:|---:|---:|---:|
| Base spent through move 20 | 0.810 | 0.868 | 0.746 | 0.807 |
| Mean ms a move | 214.2 | 214.4 | 62.6 | 64.6 |
| Time used, of all it had | 93.6% | 93.8% | 87.7% | 90.5% |
| Unspent at the end, % of base | 10.7 | 10.5 | 20.2 | 15.5 |

The arm did what it was built to do: it spends later at both controls, the
same total at `10+0.1`, and 3% less at `3+0.03`, as the model had it.

**The hypotheses:** the third, no difference these games can see, stands.
The first, that more time wins, has its pattern in the point estimates,
level at `10+0.1` and behind at `3+0.03` where less time is used, and its
falsifier did not fire; the intervals do not establish it. The second,
that later spending is better, gets no support and is not refuted.

- **PREDICTION CALIBRATION:** read 1, 0 [−6, +6]: +1.0, **inside**. Read 2,
  −5 [−11, +1]: −4.1, **inside**. Use 3 (0.93): happened; use 1 (0.03): did
  not. Read 2's interval wholly below zero (0.3): did not happen. More
  clock left unspent at `3+0.03` (0.9): happened. No time loss (0.9): none.

**Evidence layer:** Elo in games on the clock, one tune build without PGO,
one thread. It says nothing about Basilisk's clock in Basilisk, nor about
longer controls.

**Retry trigger or `closed`:** closed. If E.10 registers a clock block,
these constants are one prior for it, not a result.
