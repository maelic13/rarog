# RAR-S148 — E.16.4: the ported search with tables in games: the activation read, the same endgames on a nearly spent clock, and whole games at `3+0.03` — REGISTERED 2026-12-14, before any game

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14; the games are the maintainer's, one command,
  about half an hour on an idle host.
- **Kind:** a correctness read. Conversions, time losses, terminations; it accepts nothing for
  strength, and Elo is context.
- Disposition: accepted — the correctness read passed: every clean tablebase win won, no time
  loss or fault in 5,000 games; −28.4 ± 9.0 Elo in whole games, context, made before the tables.
- **Use:** whether the port wins its tablebase wins and keeps its clock with tables loaded,
  which is E.12.1's release check too; and whether the old clock's rule at a root ranked by
  DTZ, the optimum as its limit (E.16.1, item 3d), is wanted back. No game of the port has had
  tables.
- **Earlier answers:** RAR-S93, RAR-S140 and RAR-S144, the first leg's form, passed by the
  old engines. RAR-S94: one game lost on time with tables, in the walk through them at 58 ms.
  RAR-R48: the port without games; the walk's guard is in this binary.

| Arm | Source | `bench 13` | SHA-256 |
|---|---|---:|---|
| `e164port` | engine source `2b6492a`, built at `f540078`, the port with the walk's guard | 2,817,446 | `5CC80805834538230A6A1C105863A4DC23018CD4FBD52CEC4AFC7E5C9805E962` |
| `e15base` | `3e7e777`, the pre-rebuild head, with both of the old guards | 4,391,755 | `A8F618A084B6BA9C63877C279645FA37F34E23465AB04FC01B8F45DBC17D1653` |

Colosseum CLI 0.5.0 as pinned, Hash 64, one thread, 14 at a time, a 20 ms margin,
`SyzygyPath=D:/chess/tablebases/syzygy3456` on both sides (510 WDL, 510 DTZ files), no
adjudication (`run_e164.ps1`):

| Leg | Openings | Control | Games | Seed | About |
|---|---|---|---:|---:|---|
| `cohort` | `endgame_cohort_v1.epd`, every start in the tables | `3+0.03` | 1,500 | 2026121421 | 3 min |
| `low` | the same | `0.3+0.03` | 1,500 | 2026121422 | 2 min |
| `games` | the UHO book | `3+0.03` | 2,000 | 2026121423 | 22 min |

`cohort` keeps its clocks near 2 to 3 s, so it cannot see a slow table read on a spent clock
(RAR-S97); `low` (`tools/colosseum/tb-activation-short.toml`) is there for that, and `games` for the passage into the tables that rated
games make.

**Read by** `tools/diag/tb_activation.py`, rewritten for the port's clock and held to the
engine's own table of bounds by its test; the port alone is held to the maximum.

**Rules, frozen:**

1. *The wire:* in `cohort` at least 95% of the port's moves from a tablebase root, or the leg
   says nothing.
2. *Conversion:* a clean tablebase win the port did not win, in `cohort` or `games`, is a defect.
   In `low`, more than three beyond `e15base`'s is one.
3. *The clock:* a time loss by the port, or a move longer than the clock it had, is a defect.
   At a root in the tables it brings back the optimum as the limit there. It is the host's, and
   the leg is played again once, if `e15base` or another game has one within 60 seconds, or if
   anything else ran on the host then: an install, an update, a scan, or another session's work.
4. Any other fault or abnormal end by the port is a defect.
5. Reported, not judged: moves past the maximum by more than the walk's 5 ms, and Elo.
6. No early stop, no extension; an interrupted leg resumes at its seed. A defect is carded
   before E.17; without one E.16.4 closes.

**What it can see:** no time loss in 2,000 whole games bounds the rate under 0.15% a game.

## RESULT — played and read 2026-12-14: passed, no defect

20:51 to 21:19, the host idle at each start; no other session ran a command meanwhile, and
Windows' logs show no install, update or scan. `s148_read.txt`.

| Leg | Games | Clean wins won, port and `e15base` | Time losses | Port's lowest clock | Port's moves over the maximum and the walk's 5 ms | Elo of the port |
|---|---:|---:|---:|---:|---:|---:|
| `cohort` | 1,500 | 454 of 454, 454 of 454 | 0 | 233 ms | 1, by 41 ms | every pair split |
| `low` | 1,500 | 453 of 453, 453 of 453 | 0 | 281 ms | 2, 31 ms at most | every pair split |
| `games` | 2,000 | 320 of 320, 373 of 373 | 0 | 89 ms | 10, 29 ms at most | **−28.4 ± 9.0** (nElo −48.1 ± 15.2) |

- **Rules 1 to 4:** every move of `cohort` is from a tablebase root; no win missed, no time
  loss, no move past its clock, no fault, in any leg. Every game ended normally.
- **The optimum as the limit at a root ranked by DTZ stays out:** nothing asks for it.
- **In the tables the port plays perfectly:** of the 2,000 whole games 1,212 reached them, 302
  won for the port, 304 lost and 606 drawn at the first such position, and all 1,212 ended so.
  Without tables 27 of RAR-M96's 1,195 did not.
- **What `low` did not show.** It was made for a nearly spent clock, and no clock fell under
  281 ms: both engines spend less than the increment. Under 200 ms there are the 1,565 moves of
  `games` and RAR-R48's searches from 60 ms, none lost.

**The Elo, context by the registration.** −28.4 is not a loss to the tables. All of it is made
before them: the games that reached them are level, 302 won and 304 lost, and the 788 that did
not stand at 133 to 294. It is what RAR-M96 leaves one to expect: −50.7 ± 9.1 at this control
without tables, on a board since made faster; in these games the port runs 1.19 times
`e15base`'s node rate, there 1.05, and at 2 Elo for 1% that is about 26 Elo. An inference: the
rebuilt board has no one-thread match at `3+0.03` without tables, so a small effect of the
tables either way is not excluded. The port is unfitted until E.17.

| Prediction | Read | |
|---|---|---|
| `cohort`: share 100%, about 455 wins, none missed, no time loss, pairs split | 100%, 454, none, none, split | hit |
| Mean time at a tablebase root 45 ms [30, 70] | 52 | hit |
| `low`: no time loss 0.85, missed wins 0 [0, 3] | none, 0 | hit |
| `low`: moves over the maximum 20 [2, 150] | 2 | inside, at its edge |
| `games`: no time loss 0.93, none missed 0.9 | none, none | hit |
| `games`: Elo +5 [−20, +30] | −28.4 | miss, low |

*Calibration:* the Elo was centred on RAR-M97's +8.0, read at four threads, against the
arithmetic above, which was to hand and gives about −25.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- `cohort`: share 100%; about 455 clean wins a side, none unconverted, 0.95; no time loss,
  0.98; every pair split, so Elo undefined or within ±2. The port's mean time at a tablebase
  root 45 ms [30, 70].
- `low`: no time loss by the port, 0.85; unconverted wins 0 [0, 3]; moves past the maximum by
  more than the walk's share 20 [2, 150] of about 25,000.
- `games`: no time loss by the port, 0.93; none unconverted, 0.9; Elo +5 [−20, +30], with no
  one-thread read of the rebuilt board at this control behind it.
- *Basis:* RAR-R48 (no answer after its clock in 2,152 moves on 60 to 400 ms), RAR-S140 and
  RAR-S144, RAR-M97's +8.0 at four threads.
- *Most likely failure:* a cold table read in the root's ranking, which nothing interrupts, at
  a few tens of milliseconds in `low`.

Files: `local/analysis/artifacts/e164-2026-12-14/` (ignored): `run_e164.ps1`,
`s148_read.txt` and each leg's `_read.json`.
