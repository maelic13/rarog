# RAR-R37 — D.20: the repaired `movestogo` budget (`c4fb29b`) against the head before it (`1ea53c3`), 2,000 games at `40/10` and 400 at `40/1` on fastchess, a time-loss rule and gating case 2's harm rule — REGISTERED 2026-11-30, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, before any game.
  The maintainer runs the reads from their own terminal.
- **Kind:** PLAN D.20's repair read. A repair whose change is confined to
  the clock under `movestogo` (gating case 2): sudden death is unchanged by
  construction (the sudden-death branch of `time::budget` is untouched,
  its tests pass as before, `bench 13` exact), so the read is played where
  the repair acts.
- Disposition: rejected — `40/10` nElo −32.05 ± 18.47 at 1,360 games, `40/1` −278.74 ± 34.05 at 400, no time loss by either arm; the cut long thinks cost strength.
- **Exposure:** every move of every game at a `movestogo` control (CCRL's
  40/15); none at the rated pool's sudden-death controls.

## The defect and the repair

RAR-R36's `40/10` read (2,000 games, fastchess) lost twelve games on time,
nine on the defaults of the day. D.20's card
(`analysis/artifacts/d1134-clock-2026-11-29/d20_period_spend.py` on that
read's PGN, `d20_period_spend.out`): with 20 to 40 moves to go the engine
spent on average **1.38 times** the share (the clock over the moves to go,
median 0.85), its clock fell to a median of 3,984 ms with 20 to go against
a fair 5,000, and it reached a period's last move with a **median of 114
ms** of the period's 10 s, under 100 ms on 2,745 of 5,665 sides.

`c4fb29b`, in the `movestogo` branch of `time::budget` only:

- the base takes **`TmCyclicShare` 0.72** (a new coordinate, about 1/1.38)
  of the period's clock per move to go;
- that clock is the time less one Move Overhead for each move left plus
  one, so every later move keeps its answer's latency;
- one move's hard bound is capped at `TmHardScale` (0.70) of the clock plus
  the increment's share, as in sudden death, so a period's last moves are
  never left without time;
- `TmCyclicHardScale` takes RAR-R36's 4.0.

Checks on `c4fb29b`: `bench 13` 3,694,298 / EBF 2.324; debug 559 and
release 561 tests passed, tune and texel library tests 305 and 307, fmt and
clippy clean; the cyclic tests rewritten for the new budget, and a test that
every moves-to-go count from 1 to 40 keeps the hard bound within the hard
share of the clock.

## Binaries

Both PGO pext gate builds by `./tools/build_test.ps1`, `bench 13` 3,694,298:

| Arm | Source | `id name` | SHA-256 |
|---|---|---|---|
| `d20cand` | `c4fb29b` | Rarog dev-20261130-c4fb29bd | `a585cd463615d1874ba1ba9bda400f5633e5c4775f0b545784d8e787445fdd62` |
| `d20base` | `1ea53c3` (a worktree, removed after) | Rarog dev-20261130-1ea53c3a | `13c38fe8e35b024b9f4f7896bdec4d280eaf59d71d5feb8db8cac91ad84a66af` |

## The reads

| Part | Control | Games | Seed | Runner |
|---|---|---:|---:|---|
| A | `40/10` | 2,000 | 2026113011 | `tools/sprt.ps1 -Mode fixed` (fastchess) |
| B | `40/1` | 400 | 2026113012 | the same |

Hash 64, one thread, the UHO book, no adjudication, 20 ms margin, 14 games
at a time. About 1.5 hours and 2 minutes.

## Rules (frozen)

1. **Time losses:** `d20cand` loses no game on time in A or B. One loss
   returns D.20 to its card with the game's clock read.
2. **Harm (gating case 2), A:** the repair is kept unless A's nElo point
   estimate lies below **−13** (a 5% false alarm at a true zero; catches a
   true −20 with probability about 0.82).
3. **The clock, A** (`d20_period_spend.py` per arm, reported, deciding
   nothing): `d20cand`'s median clock before a period's last move.
4. Both hold: D.20 closes, `TmCyclicHardScale` 4.0 and `TmCyclicShare` 0.72
   stay as committed, D.11.3.4 closes with them, and a `CHANGELOG.md`
   entry records the fixed defect.

## Prediction (frozen 2026-11-30, before any game)

- **A:** `d20cand` no time loss (0.85); `d20base` about as many as in
  RAR-R36 (9 to 12 a side pair, 0.8 of at least five). nElo +10, 80% band
  [−5, +30]: the base's losses alone are worth about +3, and a clock that
  no longer starves its last moves should play them better.
- **The clock:** `d20cand`'s median before a period's last move 400 ms or
  more (0.7).
- **B:** no time loss in either arm (0.6).
- **Most likely failure:** the share overcorrects and the engine banks
  clock it never uses, a small loss in A without time losses.

## Results (2026-11-30): rejected

| Part | Games | nElo | Elo | Time losses |
|---|---:|---|---|---|
| A, `40/10` (`sprt_d20cand_vs_d20base_20261130_145041`) | 1,360 of 2,000, stopped before its registered length | **−32.05 ± 18.47** | −18.15 ± 10.48 | none |
| B, `40/1` (`..._144911`) | 400 | **−278.74 ± 34.05** | −177.22 ± 25.68 | none |

- **Rule 1 holds, rule 2 fails at both controls:** no time loss by
  either arm, but both nElo point estimates lie far below −13. The repair
  is rejected and D.20 returns to its card.
- **Why, measured** (`recheck_fen.py` in
  `analysis/artifacts/d1134-clock-2026-11-29/`, each game's sides from its
  `[FEN]`): with ten or more moves to go `d20cand` went past three shares
  on 0.22% of moves and past four on 0.13%, against `d20base`'s 12.38% and
  8.51%; 244 against 260 ms a move, depth 21.90 against 21.87. The share
  of 0.72 and the hard bound of 4.0 bases cut the long thinks on the
  moves that need them. At `40/1` the reserve of one Move Overhead for
  each move left kept 410 of the period's 1,000 ms off the clock.
- **Correction:** per-arm figures read during the run from the first
  versions of these scripts (equal spend, depth and tails in both arms)
  were void: they took the first comment as White's, and 593 of the
  1,363 games open with Black to move, so they mixed the arms.
- **Calibration:** A's +10 [−5, +30] failed in sign and size; the miss
  is in mechanism (the long thinks, not the period's end, carry the
  strength). "`d20base` at least five time losses" (0.8) failed: none in
  1,360 games, so RAR-R36's twelve probably included host stalls. B's
  "no time loss" (0.6) held. The clock's median before a period's last
  move was not read.
- **Next:** D.20's second repair (`ce96aab`), which keeps the old
  allocation and guards only the hard bound; its gate is a new entry.

