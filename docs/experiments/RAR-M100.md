# RAR-M100 — The rebuilt engine in the hand-crafted field with TCEC's four added: the "HCE Frontier" Colosseum GUI round robin, twelve engines, 20,369 of 26,400 games at `3+0.03`, stopped — OBSERVED 2026-12-19: 3,611.8, first by 6.2 over Basilisk 1.12.0 (not resolved) and 17.6 over Stockfish 16 HCE; the other nine beaten

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** played by the maintainer in the Colosseum GUI
  (v1.2.2) on the match host, tournament "HCE Frontier"
  (`884ff6d0-4b77-42c8-8a54-e2ae170876d4`), in three sessions: 2026-12-18
  14:06 to 15:29 and 17:30 to 20:07 UTC, and 2026-12-19 13:57 to 13:59.
  Recorded by the agent from the GUI's database, opened read-only, at the
  maintainer's request.
- **Why:** the rebuilt engine's place in the hand-crafted field, and the
  screen E.11.2 asked for of the four engines added on 2026-12-16
  (`analysis/hce_field_survey_2026-12-16.md`).
- **Kind:** an observation. Nothing was registered, no prediction was
  frozen and the maintainer stopped the run at a point not fixed
  beforehand, so it accepts nothing and is not E.11.2's gate. That the
  host was idle throughout is not established.
- Disposition: observation — Rarog rates 3,611.8 [3,602.1, 3,620.0],
  first by the point estimate; its lead over Basilisk 1.12.0 is +6.2
  [−5.5, +18.3], not resolved, and over Stockfish 16 HCE +17.6 [+6.2,
  +28.3]. Each of the other nine is beaten head to head with its interval
  above zero. By the maintainer's direction of 2026-12-19 those nine leave
  the tests, and Basilisk and Stockfish 16 HCE stay.

## The field

Options are as in RAR-M89 to RAR-M95: move overhead 10 ms where an engine
has the option and it is not the default, Stockfish 16 `Use NNUE=false`,
Houdini 6.03 `NUMA Enabled=false`, Komodo 14.1 `OwnBook=false`. Clockwork
has a fixed 50 ms reserve and no option for it.

| Engine | Binary (`D:\chess\engines\`) | SHA-256 | Note |
|---|---|---|---|
| Rarog dev-20261218-0ba04022 | `rarog\rarog-dev-20261218-0ba04022-windows-x64-pext.exe` | `736cde33…7e19` | the maintainer's build of `master` at `0ba0402`; its `bench` was not read on this file |
| Basilisk 1.12.0 | `basilisk\basilisk-1.12.0-windows-x64-pext.exe` | `009755ec…6e38` | the single-tier `pext` build; RAR-M99 played the universal one |
| Stockfish 16 HCE | `stockfish-16-x64-bmi2-classical-pgo.exe` | `041396a4…5442` | RAR-M89's file |
| Stockfish 11 | `stockfish\stockfish-11-x64-bmi2.exe` | `271b62dc…5b02` | RAR-M89's file |
| Berserk 4.7.0 HCE | `berserk-4.7.0-hce-native-pgo.exe` | `2f1d85fa…57bf` | RAR-M89's file |
| Houdini 6.03 | `houdini\Houdini_6.03_Pro_pext_x64.exe` | `e5c0fdc5…7cbb` | RAR-M89's file |
| Ethereal 14.40 HCE | `Ethereal-14.40-pext-pgo.exe` | `317a21db…bcd8` | RAR-M89's engine |
| Komodo 14.1 | `komodo\komodo-14.1-64bit-bmi2.exe` | `0d32bcbd…77fd` | RAR-M91's file |
| Sirius, Weiss, Lynx, Clockwork | the survey's four files | `554bce83…`, `ec81cd42…`, `4887a053…`, `60413687…` | first games in this field |

## The run

Round robin, planned as 200 cycles of two colour-reversed games (400 games
a pair); stopped with 20,369 games finished, 11 discarded at the stop and
6,020 not played. 10,183 complete colour-reversed pairs, 154 or 155 a
pairing; the three games without a partner are left out. `3+0.03`, one
thread, Hash 128, 14 games at a time, no ponder, no adjudication, no move
cap, no tablebases; UHO `UHO_Lichess_4852_v1.epd` in random order, eight
plies, seed 20261218. Every finished game ended by the rules: 13,375
mates, 4,220 repetitions, 1,525 insufficient material, 1,035 fifty-move
draws, 214 stalemates. The GUI's forfeit column is empty for every engine.

## Ratings

RAR-M95's `rating.py` with this run's id: Bradley–Terry on game scores on
RAR-M89's scale, the five engines RAR-M89 rated keeping their RAR-M89 mean
(3,523.9), every engine free; 95% intervals from 200 resamples of
colour-reversed pairs. The GUI's own ratings are 3,598, 3,592 and 3,581
for the first three, on its own scale and in the same order.

| # | Engine | Rating | Score | Earlier |
|---|---|---|---|---|
| 1 | **Rarog dev-20261218-0ba04022** | **3,611.8** [3,602.1, 3,620.0] | 64.2% | 2.8.0's head 3,485.4 (RAR-M95) |
| 2 | Basilisk 1.12.0 | 3,605.6 [3,597.2, 3,614.6] | 63.3% | `76dd5f9e` 3,586.4 (RAR-M95) |
| 3 | Stockfish 16 HCE | 3,594.2 [3,587.1, 3,600.3] | 61.7% | 3,604.7 (RAR-M89) |
| 4 | Sirius dev c2abbc57 | 3,553.0 [3,545.3, 3,562.3] | 55.6% | |
| 5 | Stockfish 11 | 3,546.1 [3,538.8, 3,553.7] | 54.6% | 3,542.4 (RAR-M89) |
| 6 | Berserk 4.7.0 HCE | 3,530.4 [3,521.5, 3,538.4] | 52.2% | 3,543.6 (RAR-M89) |
| 7 | Weiss 2.1-dev c735b8f | 3,480.1 [3,471.6, 3,488.4] | 44.5% | |
| 8 | Houdini 6.03 | 3,474.3 [3,467.0, 3,481.7] | 43.7% | 3,461.7 (RAR-M89) |
| 9 | Ethereal 14.40 HCE | 3,474.2 [3,467.3, 3,481.2] | 43.7% | 3,466.9 (RAR-M89) |
| 10 | Komodo 14.1 | 3,468.9 [3,460.5, 3,478.2] | 42.9% | 3,468.8 (RAR-M91) |
| 11 | Lynx 1.11.0-dev 85f0be30 | 3,456.0 [3,447.5, 3,464.2] | 41.0% | |
| 12 | Clockwork dev-20261209 4194bd68 | 3,398.9 [3,390.2, 3,410.5] | 32.8% | |

The differences at the top, from the same resamples: Rarog over Basilisk
+6.2 [−5.5, +18.3], Rarog over Stockfish 16 HCE +17.6 [+6.2, +28.3],
Basilisk over Stockfish 16 HCE +11.4 [+1.2, +22.0]. Rarog is first in 173
of the 200 resamples and Basilisk in 27.

## Rarog head to head

Elo with the 95% pentanomial interval, 154 or 155 colour-reversed pairs.

| Opponent | W-D-L | Elo |
|---|---|---|
| Basilisk 1.12.0 | 88-123-97 | −10.2 [−34.1, +13.7] |
| Stockfish 16 HCE | 94-131-83 | +12.4 [−12.4, +37.4] |
| Sirius dev c2abbc57 | 114-116-80 | +38.3 [+15.2, +61.6] |
| Stockfish 11 | 122-130-56 | +75.6 [+51.2, +100.8] |
| Berserk 4.7.0 HCE | 123-137-48 | +86.3 [+61.6, +112.0] |
| Houdini 6.03 | 161-104-45 | +136.6 [+108.9, +166.2] |
| Ethereal 14.40 HCE | 162-102-44 | +140.3 [+110.8, +171.8] |
| Weiss 2.1-dev c735b8f | 162-109-39 | +145.9 [+120.1, +173.3] |
| Komodo 14.1 | 170-93-45 | +149.6 [+122.5, +178.6] |
| Lynx 1.11.0-dev 85f0be30 | 166-105-37 | +155.1 [+126.3, +186.0] |
| Clockwork dev-20261209 4194bd68 | 200-84-24 | +225.7 [+195.9, +258.8] |

Basilisk 1.12.0 over Stockfish 16 HCE: 102-129-77, +28.3 [+3.7, +53.1].

## What it shows

- **The rebuild carried into the field.** The engine rates 126 above
  2.8.0's head on this scale; two fields with different anchors differ by
  about ten on it (RAR-M91).
- **Three engines stand apart, and first among them is not settled.**
  Third place is 41 above fourth. Over Stockfish 16 HCE the lead is
  resolved here in the fit, and head to head in RAR-M99 (+28.6 ± 6.4 at
  `3+0.03`, +37.3 ± 11.2 at `10+0.1`). Over Basilisk 1.12.0 it is not
  resolved in this run.
- **The two reads against Basilisk lie apart.** RAR-M99 read +20.0 ± 9.6
  over 2,000 games; these 308 games read −10.2 ± 23.9, a difference of
  30.2 ± 25.8. Weighting RAR-M99 with this run's fitted difference, which
  lies 13.8 ± 15.3 from it, gives about +15 ± 7: computed after both were
  seen, so a planning figure and not a result. Rarog is probably ahead,
  by little.
- **A lead on why, open:** Rarog's reported node rate is 1.17 times
  Basilisk's in RAR-M99 and 1.02 times in this run's games of the pair.
  Basilisk's universal binary is 0.58% slower than its `pext` build on its
  bench (Basilisk's BAS-P20), far too little to explain it; Rarog's two
  builds differ as well, and the two runners average the rate differently
  (all nodes over all time against the mean of each game's rate). No cause
  is given. The next read against Basilisk should use its `pext` build,
  the stronger one.
- **The nine others are beaten** at `3+0.03` on one thread, the closest of
  them Sirius at +38.3 [+15.2, +61.6] head to head and 58.8 in the fit.
- **What "first in the world" still lacks:** Basilisk resolved, four
  threads, a control longer than `10+0.1`, and the `SF_classical` build
  E.11.2 names, which is in no field yet. CCRL Blitz rates a Stockfish of
  that era 45 above Stockfish 11, which here would be about 3,591, level
  with third place: inferred, no game.

Speed and depth by engine, each engine's mean of per-game values; leads,
not measurements, since every engine counts nodes and depth its own way.

| Engine | NPS | Depth | Move ms |
|---|---|---|---|
| Ethereal 14.40 HCE | 3.003M | 19.48 | 73.9 |
| Weiss 2.1-dev c735b8f | 2.502M | 17.97 | 75.5 |
| Berserk 4.7.0 HCE | 2.421M | 19.81 | 73.5 |
| Houdini 6.03 | 2.371M | 13.82 | 68.2 |
| Stockfish 11 | 2.209M | 21.28 | 72.7 |
| Stockfish 16 HCE | 2.182M | 24.70 | 73.3 |
| Komodo 14.1 | 2.082M | 15.43 | 69.8 |
| Sirius dev c2abbc57 | 2.061M | 18.35 | 76.3 |
| **Rarog dev-20261218-0ba04022** | **1.823M** | **20.33** | 71.7 |
| Basilisk 1.12.0 | 1.767M | 19.17 | 74.9 |
| Lynx 1.11.0-dev 85f0be30 | 1.617M | 14.78 | 76.5 |
| Clockwork dev-20261209 4194bd68 | 1.611M | 20.80 | 76.0 |

**Artifacts:** `local/analysis/artifacts/hce-frontier-2026-12-19/`:
`hce_frontier.pgn`, the 20,369 games exported from the database
(`16e34b70…`); `tournament_config.json` (`17c974eb…`); `rating.py`
(RAR-M95's with this run's id and anchors, `a35ac5c7…`) and its output
`rating.out` (`dedb3cad…`).

**Retry trigger or `closed`:** closed as an observation. The nine beaten
engines are played again only if a newer hand-crafted version of one is
shown to stand near the first three, or if the maintainer asks.
