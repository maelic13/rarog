# RAR-M105 — 2.9.0 among the hand-crafted engines and the first two networks: the "HCE and first NNUE 2026-12" Colosseum GUI round robin, twelve engines, 51,480 games at `3+0.03` — OBSERVED 2026-12-25: first of the ten hand-crafted, 10.5 over Basilisk 1.13.0, 29 below Dragon 1 and 90 below Stockfish 12

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** asked for and started by the maintainer in the
  Colosseum GUI (v1.2.2) on the match host, tournament
  `2b6486ad-cedc-45da-8f72-ec202f1e9c50`; the field was chosen with the
  agent, which created the tournament through Colosseum's own library.
  Played in one session, 2026-12-24 22:08 to 2026-12-25 08:11 UTC, and
  read by the agent from the GUI's database, opened read-only.
- **Why:** the release's rating in its field, and how far the first
  releases with a network stand above it.
- **Kind:** an observation at a length fixed beforehand. No prediction was
  frozen, so none is scored, and it accepts nothing. That the host was idle
  throughout is not established.
- Disposition: observation — Rarog 2.9.0 rates 3,626, third of twelve and
  first of the ten without a network: +10.5 [+3.4, +16.6] over Basilisk
  1.13.0 and +36.7 [+30.8, +43.6] over Stockfish 16 HCE in the fit; Dragon 1
  stands 29.4 above it and Stockfish 12 90.0. Against the same ten opponents
  Rarog fails 4.2% of its endings a piece up and Basilisk 2.6%.

## The field and the run

RAR-M100's conditions: one thread, Hash 128, 14 games at a time, no ponder,
adjudication, move cap or tablebases; UHO `UHO_Lichess_4852_v1.epd` in
random order, seed 20261224; 390 cycles of a colour-reversed pair, 780
games a pairing, 8,580 an engine. Options are RAR-M100's, with `OwnBook=false`
for Dragon 1 too. Eight engines are RAR-M100's files. The other four:

| Engine | Binary (`D:\chess\engines\`) | SHA-256 | Note |
|---|---|---|---|
| Rarog 2.9.0 | `rarog\rarog-2.9.0-windows-x64-pext.exe` | `edd4076d…aefa` | the maintainer's build of 2026-12-24 23:05, before the first game; `bench 13` 1,951,663. Not compared with the published download |
| Basilisk 1.13.0 | `basilisk\basilisk-1.13.0-windows-x64-pext.exe` | `540021c6…53f7` | RAR-M103's file |
| Stockfish 12 | `stockfish\stockfish-12-x64-bmi2-pgo.exe` | `cda39b37…1ae0` | the first Stockfish release with a network. Built from tag `sf_12` with its default network `nn-82215d0fd0df`, `make profile-build ARCH=x86-64-bmi2 COMP=clang`, clang 23.1.8, static; `bench` 3,624,569 as in its release commit; 4.2% ± 1.1% faster than the official BMI2 file over 11 alternated benches. `Move Overhead` 10 |
| Dragon 1 | `dragon\dragon-64bit-avx2.exe` | `672e2ec4…48b5` | the first Komodo with a network, RAR-M75's file |

Lynx and Clockwork are out, so ten engines are hand-crafted and two play a
network.

Every game finished, none by a crash or on time: 33,818 mates, 9,803
repetitions, 4,017 insufficient material, 3,378 fifty-move draws, 464
stalemates.

## Ratings

The ratings are Colosseum's, Stockfish 11 fixed at 3,532 and the others
free. The intervals are of the distance to Stockfish 11, from 200 resamples
of colour-reversed pairs in RAR-M100's `rating.py`, whose own fit agrees with
the GUI's within one point. The last column is that fit on RAR-M89's scale,
the one RAR-M100 used.

| # | Engine | Rating | 95% | Score | RAR-M89's scale (RAR-M100) |
|---|---|---:|---|---:|---|
| 1 | Stockfish 12, network | 3,716 | [3,708, 3,724] | 72.4% | 3,725.1 |
| 2 | Dragon 1, network | 3,656 | [3,648, 3,662] | 64.4% | 3,664.5 |
| 3 | **Rarog 2.9.0** | **3,626** | [3,620, 3,633] | 60.3% | **3,635.2** (`0ba0402` 3,611.8) |
| 4 | Basilisk 1.13.0 | 3,616 | [3,608, 3,623] | 58.8% | 3,624.7 (1.12.0 3,605.6) |
| 5 | Stockfish 16 HCE | 3,590 | [3,583, 3,597] | 55.0% | 3,598.5 (3,594.2) |
| 6 | Sirius dev c2abbc57 | 3,564 | [3,558, 3,572] | 51.1% | 3,572.6 (3,553.0) |
| 7 | Berserk 4.7.0 HCE | 3,532 | [3,525, 3,539] | 46.4% | 3,540.6 (3,530.4) |
| 8 | Stockfish 11 | 3,532 | fixed | 46.3% | 3,540.4 (3,546.1) |
| 9 | Weiss 2.1-dev c735b8f | 3,475 | [3,467, 3,482] | 38.0% | 3,483.3 (3,480.1) |
| 10 | Ethereal 14.40 HCE | 3,463 | [3,455, 3,470] | 36.4% | 3,472.0 (3,474.2) |
| 11 | Houdini 6.03 | 3,459 | [3,452, 3,465] | 35.8% | 3,467.9 (3,474.3) |
| 12 | Komodo 14.1 | 3,453 | [3,447, 3,460] | 35.0% | 3,461.9 (3,468.9) |

Differences in the fit: Rarog over Basilisk +10.5 [+3.4, +16.6]; over
Stockfish 16 HCE +36.7 [+30.8, +43.6]; Basilisk over Stockfish 16 HCE +26.2
[+19.4, +33.9]; Dragon 1 over Rarog +29.4 [+21.8, +36.0]; Stockfish 12 over
Rarog +90.0 [+83.2, +96.9]. No pairing departs from the fit by more than 2.5
standard errors.

## Rarog and Basilisk, head to head

Elo with the 95% pentanomial interval, 390 pairs each.

| Opponent | Rarog W-D-L | Rarog | Basilisk W-D-L | Basilisk |
|---|---|---|---|---|
| Each other | 253-323-204 | **+21.9 [+5.4, +38.4]** | 204-323-253 | −21.9 |
| Stockfish 12 | 141-269-370 | −105.1 [−123.1, −87.7] | 151-274-355 | −93.0 [−111.3, −75.2] |
| Dragon 1 | 207-276-297 | −40.3 [−56.9, −23.9] | 226-226-328 | −45.7 [−63.3, −28.3] |
| Stockfish 16 HCE | 250-368-162 | +39.4 [+25.2, +53.6] | 283-312-185 | +43.9 [+27.7, +60.2] |
| Sirius | 306-308-166 | +63.0 [+47.2, +79.2] | 295-330-155 | +63.0 [+47.9, +78.4] |
| Berserk 4.7.0 HCE | 357-282-141 | +98.8 [+82.4, +115.6] | 343-276-161 | +82.6 [+66.3, +99.3] |
| Stockfish 11 | 335-334-111 | +102.7 [+87.2, +118.5] | 332-290-158 | +78.8 [+62.0, +96.1] |
| Weiss | 407-279-94 | +147.7 [+130.9, +165.2] | 387-290-103 | +132.6 [+116.2, +149.5] |
| Ethereal 14.40 HCE | 420-276-84 | +160.1 [+142.3, +178.8] | 409-269-102 | +144.5 [+127.0, +162.8] |
| Houdini 6.03 | 418-293-69 | +167.3 [+150.8, +184.5] | 442-251-87 | +170.6 [+151.9, +190.4] |
| Komodo 14.1 | 450-251-79 | +179.7 [+161.8, +198.6] | 421-261-98 | +153.1 [+134.7, +172.3] |

## Endings a piece up that were not won

`tools/diag/conversion_audit.py`'s classification, by chance, as in
RAR-M103:

| Opponent | Rarog | Basilisk |
|---|---:|---:|
| Each other | 20 of 255, 7.8% | 5 of 188, 2.7% |
| Stockfish 12 | 24 of 157, 15.3% | 9 of 149, 6.0% |
| Dragon 1 | 25 of 210, 11.9% | 14 of 211, 6.6% |
| Stockfish 16 HCE | 13 of 234, 5.6% | 4 of 250, 1.6% |
| The other seven | 61 of 2,334, 2.6% | 46 of 2,230, 2.1% |
| **The ten both met** | **123 of 2,935, 4.2% ± 0.7** | **73 of 2,840, 2.6% ± 0.6** |

## What it shows

- **RAR-M103's lead over Basilisk is repeated:** +10.0 ± 3.0 there over
  20,000 games, +10.5 [+3.4, +16.6] here through a field of twelve. The pair's
  own 780 games read higher, and their interval holds both figures.
- **First of the hand-crafted engines here,** on this machine, one thread and
  `3+0.03`. Stockfish's hand-crafted evaluation of 16 is resolved below both.
- **The first networks are still ahead,** Dragon 1 by about 30 and Stockfish
  12 by 90. Phase F's first network has to be worth about that much to reach
  the engines of autumn 2020 at this control; a distance, not a forecast.
- **Rarog converts worse than Basilisk in general, and not only against it.**
  Over the same ten opponents the difference is 1.6 ± 0.9 points of a
  hundred, and it is largest against the strongest defenders. RAR-M103 could
  not separate the two readings, having one pair of engines. At Basilisk's
  rate about 48 of Rarog's 7,800 games there would have been won, which is
  about 2 Elo, inferred. Still not shown: that those endings were winning; Rarog
  may reach more that are drawn.
- **Rarog loses less, Basilisk wins as much:** over the same ten Rarog has
  1,573 losses to Basilisk's 1,732, and 3,291 wins to 3,289. Rarog's lead is
  made of losses turned into draws. A description, no cause is given.
- **On CCRL's Blitz scale,** by RAR-M75's method on the five engines listed
  there on one CPU (list of 2026-12-22: Stockfish 12 3,657, Dragon 1 3,613,
  Stockfish 11 3,564, Komodo 14.1 3,481, Houdini 6 3,469): Rarog about 3,601
  and Basilisk about 3,594, each ± 73. Five points, a slope of 1.42 and
  Stockfish 11 the worst residual, so a planning figure: no list has rated
  2.9.0 here.

**Speed and depth,** the GUI's means (leads, not measurements): Rarog 2.50 M
nodes a second and depth 22.0; Basilisk 2.29 M and 19.7; Stockfish 12 2.50 M
and 22.9; Dragon 1 2.00 M and 15.8; Stockfish 16 HCE 2.79 M and 25.4.

**Artifacts:** `local/analysis/artifacts/hce-nnue-2026-12-25/`:
`hce_nnue.pgn`, the games exported from the database (`e8a244c2…`);
`tournament_config.json` (`1ffb2350…`); `rating.py` (`c68c3e2c…`) and
`rating.out` (`96c20948…`); `conversion.py` (`dcfa6c46…`),
`conversion.out` (`9fadb906…`) and `conversion.json` (`d2b88803…`).

**Retry trigger or `closed`:** closed as an observation. The field is played
again for a release whose evaluation or search changed, or if the maintainer
asks; RAR-M100's rule for the engines beaten stands otherwise.
