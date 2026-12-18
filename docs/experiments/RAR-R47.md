# RAR-R47 — E.16.2's repair: a move that keeps failing high stops at twice its target — REGISTERED 2026-12-14

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a search or a game of this build.
  The agent runs the two reads without games; the maintainer runs the matches.
- **Kind:** a repair, gating case 2: fixed matches with a harm rule.
- Disposition: rejected — −19.6 ± 15.2 nElo over 2,000 games at `3+0.03`, below the harm rule's −13; the stop left the engine (`8be660b`) and rec3's long think stays open for E.10.
- **Use:** whether the stop stays in the engine.
- **The defect:** RAR-R46, part 1: one won ending thinks 132 s of a 180 s clock, 70 s
  of it in one re-search.
- **The repair** (`4af5ac5`): once the best move has failed high in the iteration
  under way, the search stops when it has spent `TmFailHighTarget` (2.0) times what
  the last completed iteration allowed the move. The move is already the one to play
  and better than was thought. It is checked during a search, not only between two.
  One line only; never while pondering; nothing changes without a clock.
- **Earlier answers:** RAR-R25 read the older form, checked between re-searches, on
  the old search: +4.3 ± 8.3 Elo at `3+0.03` and +4.9 ± 9.8 at `10+0.1`, no harm.
  RAR-R18: at the target itself, not twice it, it cost about 15. Neither transfers.
- **The other explanation:** the long think is worth its time because it finds the
  win. Then the stop costs Elo, and the harm rule shows it only if it is large.

| Arm | Source | `bench 13` | SHA-256 |
|---|---|---:|---|
| `e162stop` | `4af5ac5` | 2,817,446 | `5AB0458D28AC293F4CE7142E03CEC3576487F2578C37CB06C4B270E857DE4C1B` |
| `e162port` | `ee56972`, RAR-R46's file | 2,817,446 | `0E137F0A8DDEE310ED986D4F09D60CAD64919F371170FD43DC4B5C57618B64F1` |

Both `pext` PGO, one thread, Hash 64, no tables.

## The reads

1. **The probe,** zero games: RAR-R46's part 1 on `e162stop`. It must pass: no search
   at its maximum.
2. **The exposure,** zero games (`exposure.py`): 1,000 positions of RAR-M96's `3+0.03`
   games and 500 of its `10+0.1` games at the clocks they had; the share of searches
   the stop ends. Reported, and what the match is read against; it decides nothing.
3. **The matches,** the maintainer's, Colosseum, the UHO book, no adjudication, a 20 ms
   margin, 14 at a time: **2,000 games at `3+0.03`**, seed 2026121403, and **1,000 at
   `10+0.1`**, seed 2026121404. About an hour. No early stop and no extension.

**Harm rule, frozen** (RAR-R25's): the stop stays unless its nElo reads below **−13** at
`3+0.03` or below **−18** at `10+0.1`, or it loses a game on time. At a true zero either
alarm is false about one time in twenty; a true −20 nElo at `3+0.03` is caught about
four times in five. No gain is accepted from this read.

**If it is harmful** it leaves the engine, and rec3's long think is recorded as the
price of the ported clock: one move in a won ending, inside the clock's own maximum.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- The probe passes: 0.95. rec3 at `180000+2000` in 40 s [25, 60].
- Exposure: 1.5% of searches at `3+0.03` [0.4, 4], 1% at `10+0.1` [0.2, 3].
- Elo: +2 [−7, +11] at `3+0.03`, +2 [−10, +14] at `10+0.1`. Harm by the rule: 0.08.
- *Most likely failure:* the stop acts so seldom that the matches read only noise; it
  then stays, as a guard that costs nothing that can be seen.

## RESULT, the reads without games — 2026-12-14

- **The probe passes.** rec3 at `180000+2000` ends at 37.1 s, 28% of its maximum, where
  it took 132.2 s, on `a7a6`, which also pushes the passed pawn. rec1 there ends at 42.0 s
  on a won score (it took 55.1 s and had a mate in 21). The other searches are unchanged.
- **The stop is rare.** It ended 7 of 1,000 searches at `3+0.03` (0.7%), at a median of
  3.1 times the optimum, and none of 500 at `10+0.1`. The control at `3+0.03`, the port
  without it, reads 0 of 1,000, as it must; the one at `10+0.1` was cut by a time limit of
  mine and not repeated, since there is nothing there for it to check. 99.8 against 99.9
  ms a search. The searches start from a cleared game, which makes them longer than in
  play: 14.5% reach the maximum here and 2.3% of RAR-M96's moves did. So 0.7% is a rough
  figure for a game's moves, not a measured one.
- **The match at `10+0.1` is withdrawn, before any game of either match.** None in 500
  bounds the stop's share there below 0.6% of searches, so 1,000 games could only read
  noise; they would cost about 40 minutes and decide nothing. The match at `3+0.03`, which
  gating case 2 asks for, stands with its rule unchanged.
- *Calibration so far:* the probe, 0.95, held; rec3 at 37 s (40 [25, 60]) inside; exposure
  0.7% at `3+0.03` (1.5% [0.4, 4]) inside and 0% at `10+0.1` (1% [0.2, 3]) below its band.

## RESULT, the match — read 2026-12-14: harmful, removed

Played by the maintainer, 09:00 to 09:22, as registered. Colosseum's report, the stop
over the port without it:

| Games | Elo | nElo | W / D / L | Pentanomial | Faults |
|---:|---:|---:|---|---|---|
| 2,000 | **−10.4 ± 8.1** | **−19.6 ± 15.2** | 482 / 976 / 542 | [15, 258, 510, 206, 11] | none, no time loss |

- **By the frozen rule the stop goes:** −19.6 is below −13. It left in `8be660b`, which
  makes its four files `ee56972`'s again, byte for byte.
- **How sure:** the interval lies wholly below zero. The rule lets a harmless stop be
  thrown out about one time in twenty, so a false alarm is possible, and the size is not
  known well. No second match is played to rescue it.
- **Why, not tested:** depth, nodes and time a move are the same in both arms, so the
  stop bought nothing measurable elsewhere. It acts where the root's score is rising, and
  a search cut there may miss which move makes it rise: on rec3 the search it cut went
  on to change its move. Whether the older form, which looks only between re-searches,
  would also cost is unread on this search.
- **What stays open** (`docs/rules/gating.md`: a revert does not close the defect): one won
  ending of the probe's three takes the whole maximum at `180000+2000`. The maximum's own
  constants are in E.10's surface, and it is read there. It loses no time and, in this
  match, letting such searches run was the better play.

| Prediction | Read | |
|---|---|---|
| Elo at `3+0.03`: +2 [−7, +11] | −10.4 | miss, below the band |
| Harm by the rule: 0.08 | harm | miss |

The miss is in sign. It came from RAR-R25's +4.3 ± 8.3, an unresolved read of a milder
form on another search, taken as a centre, and from reading a rare event as a harmless
one: 0.7% of searches can still be the ones that matter.

Files: `local/analysis/artifacts/e162-2026-12-14/` (ignored): `exposure.py`,
`probe.py`, `run_e162.ps1`.
