# RAR-R49 — The port's clock reshaped to spend as the pre-rebuild head does, against the port's own clock: 2,000 games at `3+0.03` on one tune build — REGISTERED 2026-12-14, before any game; PLAYED 2026-12-14, its wire short: the match says nothing

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before any game. The match is the
  maintainer's, one command, about 25 minutes on an idle host. It is not
  played while RAR-S149's tune runs.
- Disposition: inconclusive — played 2026-12-14 without a fault; the reshaped clock spent 1.138 times the seeds' time through move 20 against the 1.15 its wire asks, so by its frozen rule the match says nothing (+1.7 ± 8.3 Elo, recorded and not used). RAR-R50 plays the question again at the head's spending.
- **Kind:** a diagnostic fixed match. It accepts nothing and bakes nothing:
  the reshaped values come from a model and are never the engine's.
- **Why:** RAR-S149's read 4 fired its rule. Through its twentieth move
  the port spends 1,877 ms against the head's 2,388 in RAR-M96's games and
  1,816 against 2,392 in RAR-S148's, 21% and 24% less; from move 31 on it
  spends more. By ten-move bands in RAR-S148's games the port's mean time
  a move is 92, 89, 77, 63, 50, 39 ms and the head's 126, 113, 79, 55, 40,
  30. The head's clock was fitted on Rarog at this control; the port's is
  Stockfish's, unfitted. On the old kernel a clock that moved the first
  twenty moves' share from 0.60 to 0.75 of the base read +30.0 ± 8.8 Elo
  at `3+0.03` (RAR-R34), and the port is level or ahead of the head on
  both cyclic controls, where a clock has little freedom (RAR-R46).
- **Research question:** is the port's own spending at `3+0.03` worse for
  the port than the head's spending would be?
- **Arms:** `tools/test_engines/rarog-e17fit-tune.exe` on both sides
  (RAR-S149's binary, `476c656`, SHA-256 `513798D8…CE866859`, `bench 13`
  2,817,446), so they differ only by UCI options.
  - `e17clock`: `TmOptScaleBase=20000`, `TmOptConstBase=48000`,
    `TmOptScalePlyExp=32500` (seeds 12112, 29869, 46866; each inside its
    declared range).
  - `e17seed`: every seed.
- **Where the values come from**
  (`local/analysis/artifacts/e171-2026-12-14/clock_shape.py`, a model and
  not a measurement): `timeman.rs`'s optimum at `3+0.03`, a move taken to
  use a constant multiple of it, the multiple fitted to the port's first
  band. At the seeds the model then runs 8% to 31% over the port's later
  bands, so it is used for ratios only. The three values are the grid
  point whose ratio to the seeds' model is nearest the observed ratio of
  the head to the port by band (1.37, 1.27, 1.03, 0.87, 0.80, 0.77): the
  model gives 1.34, 1.11, 0.98, 0.91, 0.82, 0.64. The maximum's constants
  are untouched.
- **Run:** Colosseum `match`, 2,000 games, `3+0.03`, Hash 64, one thread,
  the UHO book in random order, no adjudication, no tables, seed
  2026121502, directory `local/tools/results/rar-r49-clock`.

  ```powershell
  ./tools/colosseum.ps1 -Mode match -CategoricalTuneBuild -EngineA tools/test_engines/rarog-e17fit-tune.exe -EngineB tools/test_engines/rarog-e17fit-tune.exe -NameA e17clock -NameB e17seed -OptionsA TmOptScaleBase=20000,TmOptConstBase=48000,TmOptScalePlyExp=32500 -ExpectBench 2817446,2817446 -Dir local/tools/results/rar-r49-clock -Games 2000 -Seed 2026121502
  ```

- **Validity:** every game a rules result. A time loss by `e17clock` is a
  finding of its own (the reshaped clock leaves less for the late moves)
  and is reported with the result, not hidden in it. *The wire, read from
  the games before the result is used:* `e17clock`'s mean time through
  move 20 is at least 1.15 times `e17seed`'s; under that the options did
  not reshape the clock and the match says nothing.
- **Use of the reading, frozen:**
  - *Interval wholly above zero:* the port's clock is misfit at `3+0.03`.
    The agent recommends that the clock's fit, a block of E.10's, is
    brought forward to before E.17.3's gate, and that E.17.3 reads the
    old head with that in view; the maintainer decides.
  - *Interval wholly below zero:* the head's spending is worse for this
    search than its own; the clock is not why the port trails, and the
    cyclic controls' result stays unexplained.
  - *Otherwise:* unresolved at ±9 Elo; the clock stays E.10's, with this
    lead recorded there.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-14, before any game):**
  `e17clock` **+12 Elo**, 80% band **[−6, +32]**; the interval wholly above
  zero, 0.45; wholly below, 0.05. No time loss by either arm, 0.9. The wire
  holds (a ratio of 1.15 or more through move 20), 0.85. *Basis:* RAR-R34's
  +30 for a like contrast, taken down because there a whole time manager
  changed and here three constants of one formula, because Stockfish's
  own stops (a falling score, an unstable best move) still act on top,
  and because the model is crude past move 30.
- **Most likely failure:** the reshaped arm starves its late moves and
  gives back in endings what it gains in the opening.
- **Evidence layer:** games, on a tune build without PGO, both sides
  alike. It says nothing of `10+0.1`.

## RESULT — read 2026-12-15: the wire is short, the match says nothing

- **Run:** the registered command, 2,000 games in 22 minutes,
  `local/tools/results/rar-r49-clock`; `faults: none`, `time losses: none`
  (its `results.txt`).
- **The wire, read first** (`clock_read.py` on the games;
  `local/analysis/artifacts/e171-2026-12-14/r49_clock_read.txt`):
  `e17clock`'s mean time through move 20 is 2,070 ms against `e17seed`'s
  1,819, **1.138 times, under the 1.15 the rule asks.** By ten-move bands
  `e17clock` spends 115, 92, 74, 56, 46, 38 ms a move and `e17seed` 94,
  88, 76, 62, 51, 42. The reshape closed 44% of the distance to the
  head's 2,390.
- **By the frozen rule the match says nothing,** and none of the three
  uses is taken. The score is kept for the record only: `e17clock` 498
  wins, 1,014 draws, 488 losses, pentanomial [21, 213, 515, 237, 14],
  +1.7 ± 8.3 Elo (the harness's line at 2,000 games).
- **Why the reshape fell short** (`r49_response.py` beside the read: each
  move's optimum recomputed by `timeman.rs`'s formula from the clocks the
  per-move times give; `r49_response.txt`): through move 20 the optimum
  moved as the model said, 1.32 and 1.10 times the seeds' by band against
  a modelled 1.34 and 1.11. The time used moved by less, 1.22 and 1.05,
  because the search overruns a larger optimum by less: time over optimum
  is 1.55 and 1.38 in the seeds' first two bands and 1.44 and 1.31 in the
  reshaped arm's. The model took the overrun for one constant. It also
  left out the formula's cut for the side behind on the clock, which the
  reshaped arm is from its first moves.
- **The rule, looked at afterwards and not changed:** a threshold on a
  continuous quantity made a near miss a void match. It stands for this
  record. RAR-R50 plays the question again on values from a model that
  reproduces both arms of these games, checked on a smoke before its
  registration.
- **PREDICTION CALIBRATION:** the wire holding (0.85): **missed**, 1.138.
  No time loss by either arm (0.9): held. The Elo and its interval's
  class are not scored, since the match says nothing by its rule; for the
  record, +1.7 lies inside the band [−6, +32] and the interval straddles
  zero, the class given 0.5.
