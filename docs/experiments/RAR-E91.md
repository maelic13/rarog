# RAR-E91 — E.12.1's refit of the printed score and the win, draw and loss rates on the release head's own self-play, RAR-E90's 7,648 stopped gate games — REGISTERED 2026-12-24, before any fit

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-24 by the agent, before a fit of any
  kind on these games; no new game and no idle host needed.
- Disposition: open — registered 2026-12-24, before any fit.
- **Kind:** a fit of the display, RAR-E79's again. No search or time decision
  reads it, so it needs no game (`docs/rules/gating.md`, a repair's case 1:
  `bench 13` and every best move the same).
- **Use:** whether the eight constants `WDL_A` and `WDL_B` in
  `src/uci/info.rs` stay for the release. They were fitted on the port before
  its search was tuned (E.17), and RAR-E79's rule 4 owes the release head a fit.
- **The games:** `local/tools/results/rar-e90-gate/games.pgn` (SHA-256
  `27f411b8f8317d21868b8214c53097c88fbbc6e48997fb6868dbcf6925dce625`), `3+0.03`.
  The arm `seeds` is the head's evaluation and search on the tune build
  (`bench 13` 1,951,663); its opponent differs by 58 evaluation constants and
  stands −0.9 ± 4.6 Elo from it, so this is self-play but for that. Only the
  moves of `seeds` are fitted. RAR-M103's games are against other engines
  and are not used.
- **The method:** `tools/wdl_fit.py`'s, unchanged, the printed score undone
  by today's constants.

**Rules, frozen:**

1. Fitted on the odd games and read on the even ones, the refit's mean log
   loss must be lower than today's constants', with the 95% interval of the
   difference below zero. The interval is by game (2,000 resamples of whole
   games), since a game's moves share its result (RAR-E79's calibration).
2. The refit must also be visible: on all games, `a(m)` moves by 5% or more
   from today's at a material of 20, 40, 58 or 78.
3. Both hold: the constants fitted on all the games go in, with `bench 13`
   1,951,663 and its best moves unchanged. Either fails: today's stay, and
   the release needs no other fit.

## PRE-REGISTERED PREDICTION (frozen 2026-12-24)

- `a(m)` at 58 moves by −2% [−9%, +6%] (80% band); the largest move of the
  four materials 6% [2%, 14%].
- Mean log loss on the held-out half 0.0005 [0, 0.003] lower.
- The refit goes in: 0.45.
- *Basis:* the evaluation is the one RAR-E79 fitted on, but for a repair to
  bishop and knight mates; the search was tuned since and is stronger, which
  turns a given score into a win a little more often.
- *Most likely failure:* a gain too small to show, or shown and invisible.
