# RAR-R49 — The port's clock reshaped to spend as the pre-rebuild head does, against the port's own clock: 2,000 games at `3+0.03` on one tune build — REGISTERED 2026-12-14, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before any game. The match is the
  maintainer's, one command, about 25 minutes on an idle host. It is not
  played while RAR-S149's tune runs.
- Disposition: open — registered; not played.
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
