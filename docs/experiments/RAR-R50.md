# RAR-R50 — The port's clock reshaped to the pre-rebuild head's spending, a second time and on values checked by a smoke, against the port's own clock: 4,000 games at `3+0.03` on one tune build — REGISTERED 2026-12-15, before any game; PLAYED 2026-12-15: +17.6 ± 6.1 Elo, the port's clock is misfit at `3+0.03`

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-15, before any game of the match.
  The match is the maintainer's, one command, about 45 minutes on an idle
  host. It is not played while RAR-S149's tune runs.
- Disposition: observation — played 2026-12-15 without a fault or a time loss; the wire holds (1.285 times the seeds' time through move 20 against the 1.22 asked) and the reshaped clock reads +17.6 ± 6.1 Elo over the port's own, the interval wholly above zero: the port's clock is misfit at `3+0.03`. Nothing is baked. By the frozen use the agent recommends the clock's fit before E.17.3's gate; the maintainer decides.
- **Kind:** a diagnostic fixed match. It accepts nothing and bakes nothing:
  the reshaped values come from a model and are never the engine's.
- **Why:** RAR-R49 asked this question and says nothing: its reshaped
  clock spent 1.138 times the seeds' time through move 20, under the 1.15
  its wire asks. The question stands. Through its twentieth move the port
  spends 21% and 24% less than the pre-rebuild head (RAR-S149, read 4),
  the contrast RAR-R34 read at +30.0 ± 8.8 Elo on the old kernel.
- **Research question:** RAR-R49's. Is the port's own spending at
  `3+0.03` worse for the port than the head's spending would be?
- **Arms:** `tools/test_engines/rarog-e17fit-tune.exe` on both sides
  (RAR-S149's binary, `476c656`, SHA-256 `513798D8…CE866859`, `bench 13`
  2,817,446), so they differ only by UCI options.
  - `e17clock2`: `TmOptScaleBase=21000`, `TmOptConstBase=33000`,
    `TmOptScalePlyExp=62500` (seeds 12112, 29869, 46866; each inside its
    declared range).
  - `e17seed`: every seed.
- **Where the values come from**
  (`local/analysis/artifacts/e171-2026-12-14/r49_response.py`, a model):
  RAR-R49's 2,000 games replayed through `timeman.rs`'s formula, the cut
  for the side behind on the clock included, give each move's optimum. A
  move is then taken to use the seeds' ratio of time to optimum in its
  ten-move band, times the optimum's ratio to the seeds' to the power
  −0.26, the exponent RAR-R49's reshaped arm shows. In sample the model
  gives that arm 116, 94, 75, 58, 46, 38 ms a move by band against 115,
  92, 74, 56, 46, 38 played. The three values are the grid point nearest
  the head's profile, the seeds' bands times the head's ratio to the port
  (129, 111, 78, 54, 41, 32): the model gives 130, 110, 80, 52, 41, 35
  and 1.320 times the seeds' time through move 20. The maximum's
  constants are untouched.
- **The smoke, before this registration** (120 games, seed 11,
  `local/analysis/artifacts/e171-2026-12-14/r50-wire-smoke`; read for time
  and faults only, its score not read): `e17clock2` spends 130, 110, 77,
  53, 41, 34 ms a move by band and `e17seed` 96, 86, 81, 63, 52, 39;
  through move 20, 2,396 ms against 1,816, 1.320 times. The head's were
  2,388 and 2,392 (RAR-M96, RAR-S148). No fault and no time loss.
- **Run:** Colosseum `match`, 4,000 games, `3+0.03`, Hash 64, one thread,
  the UHO book in random order, no adjudication, no tables, seed
  2026121503, directory `local/tools/results/rar-r50-clock`. *Why 4,000:*
  RAR-R49's 2,000 gave ±8.3 Elo, wider than the effect predicted below;
  4,000 give about ±5.9.

  ```powershell
  ./tools/colosseum.ps1 -Mode match -CategoricalTuneBuild -EngineA tools/test_engines/rarog-e17fit-tune.exe -EngineB tools/test_engines/rarog-e17fit-tune.exe -NameA e17clock2 -NameB e17seed -OptionsA TmOptScaleBase=21000,TmOptConstBase=33000,TmOptScalePlyExp=62500 -ExpectBench 2817446,2817446 -Dir local/tools/results/rar-r50-clock -Games 4000 -Seed 2026121503
  ```

- **Validity:** every game a rules result. A time loss by `e17clock2` is a
  finding of its own (by the smoke its clock stands near 500 ms at move
  40, the seeds' near 930) and is reported with the result, not hidden in
  it. *The wire, read from the games before the result is used:*
  `e17clock2`'s mean time through move 20 is at least 1.22 times
  `e17seed`'s (the head's ratio to the port was 1.27 and 1.32); under
  that the match says nothing.
- **Use of the reading, frozen** (RAR-R49's, the interval's width apart):
  - *Interval wholly above zero:* the port's clock is misfit at `3+0.03`.
    The agent recommends that the clock's fit, a block of E.10's, is
    brought forward to before E.17.3's gate, and that E.17.3 reads the
    old head with that in view; the maintainer decides.
  - *Interval wholly below zero:* the head's spending is worse for this
    search than its own; the clock is not why the port trails, and the
    cyclic controls' result stays unexplained.
  - *Otherwise:* unresolved at about ±6 Elo; the clock stays E.10's, with
    this lead recorded there. No third match is owed.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-15, before any game):**
  `e17clock2` **+6 Elo**, 80% band **[−5, +17]**; the interval wholly above
  zero, 0.5; wholly below, 0.08. No time loss by either arm, 0.8. The wire
  holds (a ratio of 1.22 or more through move 20), 0.95. *Basis:*
  RAR-R49's +12 taken down by its own games: its reshape closed 44% of
  the distance to the head's spending and read +1.7 ± 8.3, which by its
  rule decides nothing and still moves a forecast. The search's own stops
  absorb part of any change to the optimum.
- **Most likely failure:** the reshaped arm starves its late moves and
  gives back in endings what it gains in the opening.
- **Evidence layer:** games, on a tune build without PGO, both sides
  alike. It says nothing of `10+0.1`.

## RESULT — read 2026-12-15: the wire holds, +17.6 ± 6.1 Elo, the port's clock is misfit at `3+0.03`

- **Run:** the registered command, 4,000 games in 45 minutes,
  `local/tools/results/rar-r50-clock`; seed 2026121503, the binary's
  SHA-256 read again and the same; `faults: none`, `time losses: none`
  (its `results.txt`). Only `e17clock2` carried the three options (its
  `resolved-config.json`).
- **The wire, read first** (`clock_read.py` on the games;
  `local/analysis/artifacts/e171-2026-12-14/r50_clock_read.txt`):
  `e17clock2`'s mean time through move 20 is 2,373 ms against `e17seed`'s
  1,847, **1.285 times, over the 1.22 the rule asks.** By ten-move bands
  `e17clock2` spends 129, 108, 78, 53, 40, 34 ms a move and `e17seed` 95,
  89, 77, 61, 50, 42. Through move 40 it is 3,694 ms against 3,242, 1.139
  times.
- **The score:** `e17clock2` 1,083 wins, 2,037 draws, 880 losses,
  pentanomial [29, 409, 939, 576, 47], **+17.6 ± 6.1 Elo** (the harness's
  line at 4,000 games).
- **By the frozen use,** the interval is wholly above zero: the port's
  clock is misfit at `3+0.03`. The agent recommends that the clock's fit,
  a block of E.10's, is brought forward to before E.17.3's gate, and that
  E.17.3 reads the old head with this in view; the maintainer decides.
  Nothing is baked: the three values are a model's.
- **What the match does not say:**
  - Nothing of `10+0.1`; a fit brought forward owes its own read there.
  - Not earlier against more: over a whole game `e17clock2` uses 4,783 ms
    against 4,524, 5.7% more of its clock, beside using it earlier.
  - Not the share of the port's 28.4 ± 9.0 Elo below the old head
    (RAR-S148): this is the port against itself, and a difference in
    self-play is not the difference against another search.
  - Whether the reshaped arm gave anything back in endings, the failure
    named above, was not read; the whole-game score is the net.
- **RAR-S149's tune** plays the seeds' clock on both sides of every pair
  and is not changed by this result.
- **PREDICTION CALIBRATION:** +6 Elo, band [−5, +17]: **missed high**,
  +17.6 lies 0.6 over the band's end. The interval wholly above zero
  (0.5): happened. No time loss by either arm (0.8): held. The wire
  holding (0.95): held, 1.285 against the smoke's 1.320. *Why low:*
  RAR-R49's +1.7 ± 8.3 took the forecast down from +12 to +6; by this
  result its reshape, 44% of the distance, was worth about +8, inside
  its own interval, and the first forecast was the nearer.
