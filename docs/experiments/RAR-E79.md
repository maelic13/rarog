# RAR-E79 — E.16.5: the printed score and the win, draw and loss rates refitted to the ported search, on games already played — REGISTERED 2026-12-14

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a fit of any kind on these games; the
  agent's, no new game and no idle host needed.
- **Kind:** a fit of the display. No search or time decision reads it, so it has no strength
  gate (gating case 1: `bench 13` exact).
- Disposition: open — registered, not fitted.
- **Use:** the eight constants of `WDL_A` and `WDL_B` in `src/uci/info.rs`, which turn the
  search's score into the printed one (+100 is an even chance of winning) and into
  `UCI_ShowWDL`'s rates. They were fitted to the compact kernel (D.7.12). A queen up prints
  2642.
- **The games:** RAR-R47's 2,000 at `3+0.03`, both sides, SHA-256 of `games.pgn`
  `c8b963d10e5f084d2ac1c63e60da0cefa0fd93ef7edb806d026cb5570dd54ff3`. Both arms are the port on
  the rebuilt board with today's evaluation, tree and conversion; one stopped some fail highs
  earlier and read −10.4 Elo, so this is self-play but for that. E.16.5's card asked for one
  match of 2,000 games; these answer it, and no match is played.
- **The obstacle, and the method:** the games record the *printed* score, already through the
  old constants. `tools/wdl_fit.py` is taught to undo them (`--printed-by`): the search's score
  is the printed one times the old `a(m)` over 100, at the same material, off by at most half a
  printed point. Then D.7.12's fit unchanged: maximum likelihood for each material count with
  300 positions, then a cubic.

**Rules, frozen:**

1. Fitted on the odd games and read on the even ones, the new constants must have a lower mean
   log loss there than the old; and in every band of 25 printed points between −300 and +300
   with at least 2,000 positions the observed and the predicted win, draw and loss rates must
   agree within 0.03.
2. Then the constants are fitted on all 2,000 games and go in. If rule 1 fails, the old ones
   stay and the form of the model goes back to research.
3. `bench 13` stays 2,817,446, and every best move of it the same.
4. The fit is for this head. E.17, the evaluation's steps and E.10 each move it, so it is run
   again on the release head's own games; nothing between is owed a refit.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- The score at which half the games are won, `a(m)`: 170 at material 58 [120, 240], where the
  old constants say 84; at 78, 165 [115, 240], for 83; at 20, 200 [130, 320], for 136.
- A queen up at the start prints 1,300 [900, 1,900].
- Rule 1 passes: 0.85. Log loss on the held-out half 0.03 [0.01, 0.08] lower.
- *Basis:* the old kernel's wrapper handed its search 0.50 to 0.82 of the evaluation, and the
  port is handed all of it.
- *Most likely failure:* a band far from zero in endings, where a cubic in material alone
  smooths over what kind of ending it is.
