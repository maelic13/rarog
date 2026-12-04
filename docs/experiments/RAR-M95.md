# RAR-M95 — The 2.8.0 release head in the "Frontier HCE" field: a six-engine Colosseum GUI round robin, 12,000 games at `3+0.03`, finished — OBSERVED 2026-12-03: 3,485.4, −107.1 head to head with Stockfish 16 HCE

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** played 2026-12-03 20:16 to 22:35 UTC by the maintainer
  in the Colosseum GUI (v1.2.1), tournament "Frontier HCE"
  (`5a43f20d-5a0c-4b44-b676-63f625dfbf3c`), on the match host. Recorded by
  the agent from the GUI's database, opened read-only, at the maintainer's
  request.
- **Why:** where `master` at `f7ee461` stands against the hand-crafted
  frontier and Basilisk's latest build, before the 2.8.0 release reads.
- **Kind:** an observation. Nothing was registered and no prediction was
  frozen, so it accepts and rejects nothing. RAR-M94's and RAR-S144's
  predictions were frozen and committed before this result was read. That
  the host was idle is not established: the agent's session ran light
  reads during it, no build and no game.
- Disposition: observation — the release head rates 3,485.4 [3,477.5,
  3,493.7] on RAR-M89's scale and reads −107.1 [−125.6, −89.1] head to
  head with Stockfish 16 HCE, no change resolved since D.7; Basilisk's
  build rates 3,586.4 and reads +103.7 [+86.8, +121.2] head to head
  against it; no fault.

## The field

| Engine | Binary | SHA-256 | Note |
|---|---|---|---|
| Rarog dev-20261203-f7ee4617 | `D:\chess\engines\rarog\rarog-dev-20261203-f7ee4617-windows-x64-pext.exe` | `002beda6…2412` | the maintainer's build of `master` at `f7ee461`, the 2.8.0 release head's engine; fingerprint 3,694,298 since `64993ff` |
| Basilisk dev-20261203-76dd5f9e | `basilisk-dev-20261203-76dd5f9e-windows-x64-pext.exe` | `24c49b6d…b4eb` | Basilisk at `76dd5f9e`, "Split the node's time", after its refit on its own games (2026-11-27) |
| Stockfish 16 HCE | `stockfish-16-x64-bmi2-classical-pgo.exe` | `041396a4…5442` | RAR-M89's file and options |
| Stockfish 11 | `stockfish-11-x64-bmi2.exe` | `271b62dc…5b02` | RAR-M89's file and options |
| Berserk 4.7.0 HCE | `berserk-4.7.0-hce-native-pgo.exe` | `2f1d85fa…57bf` | RAR-M89's engine |
| Houdini 6.03 | `Houdini_6.03_Pro_pext_x64.exe` | `e5c0fdc5…b7cbb` | RAR-M89's engine |

## The run

Round robin, 400 cycles of two colour-reversed games (12,000 games, 400
pairs a pairing), all finished. `3+0.03`, one thread, Hash 128, 14 games at
a time, no ponder, no adjudication, no move cap, no tablebases; UHO
`UHO_Lichess_4852_v1.epd` in random order, eight plies, seed 202612032116.
Every game ended by the rules: 7,770 mates, 2,321 repetitions, 1,262
insufficient material, 578 fifty-move draws, 69 stalemates. The GUI's
forfeit column is empty for every engine.

## Ratings

RAR-M93's `rating.py` with this run's id: Bradley–Terry on game scores on
RAR-M89's scale, the four engines RAR-M89 rated keeping their RAR-M89 mean
(3,538.1), every engine free; 95% intervals from 200 resamples of
colour-reversed pairs. The intervals hold this field's noise only: two
fields with different anchors differ by about ten on this scale (RAR-M91).

| # | Engine | Rating | Score | RAR-M89 |
|---|---|---|---|---|
| 1 | Stockfish 16 HCE | 3,600.4 [3,593.7, 3,605.6] | 60.6% | 3,604.7 |
| 2 | Basilisk dev-20261203-76dd5f9e | 3,586.4 [3,577.2, 3,593.4] | 58.3% | |
| 3 | Stockfish 11 | 3,540.3 [3,535.3, 3,545.4] | 50.5% | 3,542.4 |
| 4 | Berserk 4.7.0 HCE | 3,537.6 [3,532.1, 3,543.5] | 50.0% | 3,543.6 |
| 5 | **Rarog dev-20261203-f7ee4617** | **3,485.4** [3,477.5, 3,493.7] | 41.2% | |
| 6 | Houdini 6.03 | 3,474.0 [3,469.2, 3,480.4] | 39.4% | 3,461.7 |

## Head to head

400 colour-reversed pairs each; Elo with the 95% pentanomial interval.

| Pairing | W-D-L | Elo | Earlier read |
|---|---|---|---|
| Release head – Stockfish 16 HCE | 141-279-380 | −107.1 [−125.6, −89.1] | −101.1 (RAR-M93, the `d9` head) |
| Release head – Basilisk dev-20261203-76dd5f9e | 146-276-378 | −103.7 [−121.2, −86.8] | −77.2 against `41d952f` (RAR-M93) |
| Release head – Stockfish 11 | 202-259-339 | −60.1 [−78.3, −42.2] | −45.5 (RAR-M93) |
| Release head – Berserk 4.7.0 HCE | 213-259-328 | −50.3 [−67.8, −33.1] | |
| Release head – Houdini 6.03 | 275-273-252 | +10.0 [−7.6, +27.7] | |
| Basilisk's build – Stockfish 16 HCE | 206-333-261 | −23.9 [−39.1, −8.8] | −25.2 for `41d952f` (RAR-M93) |
| Basilisk's build – Stockfish 11 | 321-295-184 | +60.1 [+43.7, +76.8] | +28.0 for `41d952f` |

## What it shows

- **The meter has not moved since D.7, and the phase's gap is about 105.**
  −107.1 head to head with Stockfish 16 HCE against −101.1 (RAR-M93),
  −103.3 (RAR-M91) and −100.6 (RAR-M90). It is the starting point of
  Phase E's arithmetic, which assumed −101.
- **A small drop since the `d9` head is possible and not resolved.**
  Against the two Stockfishes, the pairings both runs played, the release
  head reads 6.0 and 14.6 Elo lower than the `d9` head, each about one
  combined standard error (about 13.5). Since the `d9` head the
  fingerprint has not changed; the one play change at one thread is the
  clock refitted on Rarog (D.11.3.4, whose keep read was −2.3 [−11.2,
  +6.7] at `3+0.03`, RAR-R35), beside the speed passes. RAR-M94's first
  read, the release head against 2.7.0, is the read that can show it.
- **Basilisk's build is the field's second engine and Rarog's nearest
  rival for first among hand-crafted engines.** It reads 14 below
  Stockfish 16 HCE in the fit, −23.9 head to head, and +103.7 over the
  release head; against Stockfish 11 its build reads 32 better than
  `41d952f` did, against Stockfish 16 HCE about the same. E.11's field
  question is a moving target.
- **Speed:** the release head plays the slowest node rate in the field.

Speed and depth by engine, each engine's mean of per-game values; leads,
not measurements, since every engine counts nodes and depth its own way.

| Engine | NPS | Depth | Move ms |
|---|---|---|---|
| Houdini 6.03 | 2.236M | 13.70 | 67.6 |
| Berserk 4.7.0 HCE | 2.191M | 19.30 | 73.3 |
| Stockfish 11 | 2.083M | 20.72 | 71.4 |
| Stockfish 16 HCE | 2.027M | 24.05 | 72.3 |
| Basilisk dev-20261203-76dd5f9e | 1.570M | 18.92 | 72.3 |
| **Rarog dev-20261203-f7ee4617** | **1.485M** | **15.07** | 74.0 |

**Artifacts:** `local/analysis/artifacts/frontier-hce-2026-12-03/`:
`frontier_hce.pgn`, the 12,000 games exported from the database
(`467f32bf…`); `tournament_config.json` (`53157fd8…`); `rating.py`
(RAR-M93's with this run's id and anchors, `48316acb…`) and its output
`rating.out` (`1c2ef550…`).

**Retry trigger or `closed`:** closed as an observation.
