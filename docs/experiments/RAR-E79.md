# RAR-E79 — E.16.5: the printed score and the win, draw and loss rates refitted to the ported search, on games already played — REGISTERED 2026-12-14

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a fit of any kind on these games; the
  agent's, no new game and no idle host needed.
- **Kind:** a fit of the display. No search or time decision reads it, so it has no strength
  gate (gating case 1: `bench 13` exact).
- Disposition: accepted — by the maintainer's decision of 2026-12-14, against the rule's letter: the
  refit is far better than the old constants and breaks its frozen limit by 0.002, a limit a true
  model would break 98 times in 100. In the engine at `6f4b63b`, the display alone.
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

## RESULT — read 2026-12-14: rule 1 fails by its letter, and could not have passed

309,191 moves, 203,955 of them fitted. Fitted on the odd games, read on the even ones:

| Constants | Mean log loss | Widest gap between an observed and a predicted rate, bands of 2,000 positions or more |
|---|---:|---|
| The refit | **0.4837** | **0.032**, wins at +150 to +175 |
| The old ones | 0.6232 | 0.300, the same band |

**By rule 1 the old constants stay,** since 0.032 is over 0.03. That was not
followed; the decision is below.

**The limit was wrong, not the fit.** All the moves of a game share its result, so a band's
error comes from its 500 to 900 games and not from its thousands of positions: about 0.022 on a
win or loss rate (`noise.py`, a diagnosis made after the read). At those errors a true model
would break 0.03 in some band about 98 times in 100, with a median widest gap of 0.046 and 0.065
one time in twenty. I set the limit without working that out. The other way round, fitted on
the even games and read on the odd, the widest gap is 0.044, inside the same noise. One gap is
more than noise, and small: within 25 points of zero 94% of the games are drawn and the model
says 91%, the two-curve form's own limit.

**Recommended: take the refit all the same.** It moves the display alone, the old constants are
wrong by up to 0.30 where it is off by what chance allows, and no match could make the rule as
written pass. **Decided by the maintainer, 2026-12-14: yes.** It is in at `6f4b63b`, with release and
debug tests passing.

| | Old constants | The refit, all 2,000 games |
|---|---|---|
| `WDL_A` | −145.41690682, 467.7359744, −495.45731177, 256.82923484 | −75.28305488, 256.14974318, −299.94090551, 272.73717513 |
| `WDL_B` | 43.96743966, −59.72730625, 26.90952593, 33.4824991 | 41.61129049, −72.99574153, 74.83982111, 25.50391978 |
| `a(m)` at 20, 58 and 78 | 136, 84, 83 | 197, 154, 150 |
| A queen up at the start, depth 14 | about 2,640 | 1,484 |
| Games won at +100 to +125, and at +75 to +100 (held out) | 30%, 21% | 58%, 42% |

**Rule 3 holds** with the refit in a working tree: `bench 13` 2,817,446 with every position's
nodes and score as before, and the same best move on three positions at depth 16. Two tests of
the display had assumed the old scale and are freed of it in a commit of their own.

**The rest of E.16.5:** `hashfull` counts the current entries of the first thousand clusters and
is held by its test; the info lines' format tests pass, the bound, the rates and the
millisecond floor among them.

| Prediction | Read | |
|---|---|---|
| `a` at 58: 170 [120, 240]; at 78: 165 [115, 240]; at 20: 200 [130, 320] | 154, 150, 197 | inside |
| A queen up 1,300 [900, 1,900] | 1,484 | inside |
| Rule 1 passes, 0.85 | it fails | miss |
| Log loss 0.03 [0.01, 0.08] lower | 0.14 lower | miss, the gain larger |

*Calibration:* the first miss is of the instrument: positions were counted where games had to
be. A later refit's limit is stated in its by-game errors.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- The score at which half the games are won, `a(m)`: 170 at material 58 [120, 240], where the
  old constants say 84; at 78, 165 [115, 240], for 83; at 20, 200 [130, 320], for 136.
- A queen up at the start prints 1,300 [900, 1,900].
- Rule 1 passes: 0.85. Log loss on the held-out half 0.03 [0.01, 0.08] lower.
- *Basis:* the old kernel's wrapper handed its search 0.50 to 0.82 of the evaluation, and the
  port is handed all of it.
- *Most likely failure:* a band far from zero in endings, where a cubic in material alone
  smooths over what kind of ending it is.

Files: `local/analysis/artifacts/e165-2026-12-14/` (ignored): `held_out.txt`, `noise.py`,
`noise.txt`, `fit.json`, `fit.txt`, `constants.patch`, `info-d712.rs` (the constants undone).
