# RAR-E91 — E.12.1's refit of the printed score and the win, draw and loss rates on the release head's own self-play, RAR-E90's 7,648 stopped gate games — REGISTERED 2026-12-24, before any fit; READ the same day

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-24 by the agent, before a fit of any
  kind on these games; no new game and no idle host needed.
- Disposition: no-change — read 2026-12-24: the refit is a little better and moves
  the printed score by at most 4.3%, under the frozen 5%, so today's constants stay.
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

## RESULT — read 2026-12-24: rule 1 holds, rule 2 does not, the constants stay

375,664 positions of 7,648 games.

- **Rule 1 holds:** mean log loss 0.52826 for the refit and 0.53266 for today's
  constants on the even games, −0.00440 [−0.00696, −0.00206] by game.
- **Rule 2 fails:**

| Material | `a(m)` today | Refit, all games | Move |
|---:|---:|---:|---:|
| 20 | 196.7 | 192.6 | −2.1% |
| 40 | 163.0 | 161.9 | −0.7% |
| 58 | 153.7 | 147.0 | −4.3% |
| 78 | 149.5 | 147.2 | −1.5% |

- **Rule 3: today's constants stay,** and the release needs no other fit. No
  engine change.

*What the rules did not look at.* Rule 2 reads the printed score alone. The
win, draw and loss rates of `UCI_ShowWDL`, off by default, also use `b(m)`, and
there the refit is the better one: the widest gap between an observed and a
predicted rate is 0.046 against 0.086 today, both between −75 and −50. That is
most of rule 1's gain. It is recorded and not acted on: the
evaluation and the search are both rewritten in Phase E2, whose release refits the
display again. The refit, should it be wanted sooner:
`WDL_A` 11.24191649, 40.04435863, −139.89139373, 235.5984632;
`WDL_B` 67.22851894, −125.61771406, 107.85185006, 26.26087941.

| Prediction | Read | |
|---|---|---|
| `a(m)` at 58 by −2% [−9%, +6%] | −4.3% | inside |
| The largest of the four moves 6% [2%, 14%] | 4.3% | inside |
| Log loss 0.0005 [0, 0.003] lower | 0.0044 lower | miss, the gain larger |
| The refit goes in, 0.45 | it does not | |

Files: `local/analysis/artifacts/e121-display-2026-12-24/` (`read_e91.py`,
`read.txt`, `fit.json`).

## PRE-REGISTERED PREDICTION (frozen 2026-12-24)

- `a(m)` at 58 moves by −2% [−9%, +6%] (80% band); the largest move of the
  four materials 6% [2%, 14%].
- Mean log loss on the held-out half 0.0005 [0, 0.003] lower.
- The refit goes in: 0.45.
- *Basis:* the evaluation is the one RAR-E79 fitted on, but for a repair to
  bishop and knight mates; the search was tuned since and is stronger, which
  turns a given score into a win a little more often.
- *Most likely failure:* a gain too small to show, or shown and invisible.
