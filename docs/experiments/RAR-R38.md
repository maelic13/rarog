# RAR-R38 — D.20's second repair: the old `movestogo` allocation with only the hard bound guarded (`ce96aab`, built at `87f0cba`) against the head before any repair (`1ea53c3`), 2,000 games at `40/10` and 400 at `40/1` on fastchess — REGISTERED 2026-11-30, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent after reviewing the
  repair, before any game. The maintainer runs the reads from their own
  terminal.
- **Kind:** PLAN D.20's gate, gating case 2: a repair confined to the clock
  under `movestogo`. Sudden death is unchanged by construction (its branch
  of `time::budget` untouched, its tests as before, `bench 13` exact).
- Disposition: withdrawn — stopped by the maintainer's decision 2026-11-30; B (`40/1`) nElo −17.42 ± 34.05, passed; A (`40/10`) stopped at 1,355 games, −8.86 ± 18.74 at its last report (1,320); no time loss by either arm; the repair not adopted, the old budget kept.
- **Exposure:** every move at a `movestogo` control (CCRL's 40/15); none at
  the rated pool's sudden-death controls.
- **Inherits:** RAR-R36 (twelve time losses at `40/10`, each loser's period
  fully spent, eleven with one to four moves to go); RAR-R37 (the first
  repair, rejected: cutting the long thinks cost nElo 32 at `40/10` and 279
  at `40/1`).

## The change (`ce96aab`)

The cyclic base and soft bound are `1ea53c3`'s exactly (the whole share,
`main / movestogo` plus the increment's share). Only the hard bound is
guarded: it leaves each later move of the period a floor of Move Overhead
plus `TmCyclicMinSearchMs` (5 ms, a new tune coordinate; the floor is offset
by the increment each move receives), and it never passes `TmHardScale`
(0.70) of the main clock plus the increment's share, which binds only with
five or fewer moves to go. `TmCyclicHardScale` is 4.0 (RAR-R36, read
harmless on this allocation). Implemented by another agent session and
reviewed (PLAN D.20, *Reviewed 2026-11-30*): every check reproduced, and
pinned probes on bench position 15 show the old allocation kept where the
guard does not bind and the floor kept where it does.

## Binaries

PGO pext gate builds by `./tools/build_test.ps1`, `bench 13` 3,694,298:

| Arm | Source | `id name` | SHA-256 |
|---|---|---|---|
| `d20b` | `87f0cba` (engine `ce96aab`) | Rarog dev-20261130-87f0cba3 | `c9dbe469f26bb8d5e47c79f824291d771adbe818d014f5f44f92dd4135a6ec82` |
| `d20base` | `1ea53c3` (RAR-R37's) | Rarog dev-20261130-1ea53c3a | `13c38fe8e35b024b9f4f7896bdec4d280eaf59d71d5feb8db8cac91ad84a66af` |

## The reads

| Part | Control | Games | Seed |
|---|---|---:|---:|
| A | `40/10` | 2,000 | 2026113021 |
| B | `40/1` | 400 | 2026113022 |

`tools/sprt.ps1 -Mode fixed` (fastchess), Hash 64, one thread, the UHO
book, no adjudication, 20 ms margin, 14 games at a time; about 1.5 hours
and 2 minutes. A read runs to its registered length.

## Rules (frozen)

1. **Time losses:** `d20b` loses no game on time in A or B. One loss
   returns D.20 to its card with the game's clock read (sides from `[FEN]`).
2. **Harm, A (gating case 2):** kept unless A's nElo point estimate lies
   below **−13**.
3. **Harm, B:** kept unless B's 95% interval lies wholly below zero (400
   games resolve only a large loss, the kind RAR-R37 showed at this
   control).
4. Both hold: D.20 closes, D.11.3.4 closes with `TmCyclicHardScale` 4.0,
   and `CHANGELOG.md` records the fixed defect.

## Prediction (frozen 2026-11-30, before any game)

- **A:** nElo 0, 80% band [−10, +12]; kept (0.85). `d20b` no time loss
  (0.9); `d20base` zero to five (RAR-R37 saw none in 1,360 games).
- **B:** nElo 0, 80% band [−35, +35]; kept (0.9); no time loss in either
  arm (0.75).
- **Most likely failure:** the `TmHardScale` cap on a period's last five
  moves cuts a long think the old code needed, a small loss in A.

## Results and the stop (2026-11-30)

| Part | Games | nElo | Elo | Time losses |
|---|---:|---|---|---|
| B, `40/1` (`sprt_d20b_vs_d20base_20261130_164816`) | 400 | −17.42 ± 34.05 | −10.43 ± 20.42 | none |
| A, `40/10` (`..._165001`), last report | 1,320 (stopped at 1,355 of 2,000) | −8.86 ± 18.74 | −4.47 ± 9.47 | none |

- **B passed** its rule (the interval not wholly below zero).
- **A was stopped by the maintainer before its registered length,** so
  rule 2 is not read. While it ran, the time losses that had opened D.20
  were traced to the host (RAR-R36, *The losses were the host's*): the
  old budget had lost no game on time in 2,755 games since (RAR-R37's
  1,360, this entry's 1,395). With no defect to buy back, the maintainer
  chose the old budget over a repair that read level or slightly worse;
  its last report lay above the −13 line.
- `ce96aab` is not adopted. The old budget returns (`fec8f22`), with
  `TmCyclicHardScale` 4.0 (RAR-R36), and D.20 closes `NO_CHANGE`.
- **Calibration:** A's "kept" (0.85) not scored; B's prediction held;
  `d20base` zero to five time losses held (none).
