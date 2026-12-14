# RAR-R46 — E.16.2: the ported clock on the cyclic controls and on the fail-high stall's positions — REGISTERED 2026-12-14

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a search or a game of either
  part. The agent runs part 1; the maintainer runs part 2.
- **Kind:** correctness read of the clock, in two parts: a timed probe without
  games, and two fixed matches. Evidence layer: time, and Elo of the whole engine.
- Disposition: observation — no time loss and no move past its clock in 3,000 cyclic games, so the reserve stays out; a nearly spent clock could stop the first iteration, so the rule that it finishes is back (`9ab8f7d`); the fail-high stop was tried and refuted (RAR-R47).
- **Use:** E.16.2's decisions, three of them held there by E.16.1
  (`analysis/e161_guards_2026-12-12.md` §3): whether the port gets back the
  reserve under `Move Overhead`, the rule that the first iteration finishes, and
  the stop on a root that keeps failing high. Any of them restored is done before
  E.17's fit, whose games it would change.
- **Not read again:** `3+0.03` and `10+0.1`. RAR-M96's 3,000 games had no time
  loss, and E.16.1 read the port's lowest clock from them (111 and 57 ms, against
  36 and 37). The clock's code has not changed since.

## Arms

| Arm | Source | `bench 13` | SHA-256 |
|---|---|---:|---|
| `e162port` | `ee56972`, the port on the rebuilt board | 2,817,446 | `0E137F0A8DDEE310ED986D4F09D60CAD64919F371170FD43DC4B5C57618B64F1` |
| `e15base` | `3e7e777`, the pre-rebuild head, RAR-M96's file | 4,391,755 | `A8F618A084B6BA9C63877C279645FA37F34E23465AB04FC01B8F45DBC17D1653` |

Both `pext` PGO, one thread, Hash 64, no tables, `Move Overhead` 10.

## Part 1: the probe (zero games, idle host)

The D.1 probe's method (RAR-R13, RAR-R25, RAR-R27, RAR-R28): wall time from `go`
to `bestmove`, a fresh process a search, on rec1 to rec3 at `60000+600` and
`180000+2000`, and on the won ending (rec1's position) at `30000+300`, each twice.

**Rule, frozen:** no search reaches its maximum. One that does is the stall the
old stop at twice the target was built for, and that stop is then restored.

*One bar of the old probe is left out, decided now:* rec2 under 2 seconds tested
the old stop on a proved mate, which E.16.1 kept out on its own evidence, and the
reference engine itself took 1.5 and 2.7 s there. rec2's times are reported.

## Part 2: the matches (the maintainer's, about 55 minutes)

| Part | Control | Games | Seed |
|---|---|---:|---:|
| A | `40/10` | 1,000 | 2026121401 |
| B | `40/1` | 2,000 | 2026121402 |

`tools/sprt.ps1 -Mode fixed` on fastchess, since Colosseum CLI 0.5.0 has no clock
by moves; the UHO book in random order, no adjudication, a 20 ms margin, 14 games
at a time. No early stop and no extension. Driver: `run_r46.ps1`, which checks
both hashes and the host and reads each part with `read_cyclic.py`.

*The reader was checked* on RAR-R36's and RAR-R37's kept games: it finds the
twelve time losses on record there, nine and three by arm, and the recorded scores.

*A wire check after the registration:* 28 games at `40/1` between RAR-M96's two older
files went through the runner and the reader; no rule fired and they are not read for
anything else. The older port file has the same clock, lowest 6 ms there.

**Rules, frozen** (E.16.1's, for the port's arm):

1. A time loss, or a move that takes longer than the clock it had, restores the
   reserve.
2. A move with a choice that ends inside the first iteration restores the rule
   that the first iteration finishes.
3. *The host's faults are not the engine's:* such an event within 60 seconds of
   one in another game, by either arm, or in a minute for which Windows' logs show
   an install, an update or a scan, is the host's. That part is then played again
   once, whole, and the second run is read.
4. Elo accepts and rejects nothing. If `40/10`'s interval lies wholly below
   RAR-M96's −50.7 at `3+0.03`, the two shares of a moves-to-go clock are named in
   E.10's surface as the first coordinates to read; otherwise nothing follows.

**What zero events says:** none in 1,000 and 2,000 games bounds the rate below
0.3% and 0.15% of games, at 95%.

## RESULT, part 1 — read 2026-12-14: the rule fires on rec3

Each search twice, the two runs alike in depth and score but at rec3 `60000+600`:

| Clock | Position | Time | × optimum | Share of the maximum |
|---|---|---:|---:|---:|
| `60000+600` | rec1 | 6.2 s | 1.11 | 16% |
| | rec2 | 1.7 s | 0.31 | 4% |
| | rec3 | 5.3 and 6.1 s | 1.01 and 1.16 | 15% and 17% |
| `180000+2000` | rec1 | 55.1 s | 2.69 | 39% |
| | rec2 | 3.5 s | 0.18 | 3% |
| | **rec3** | **132.2 s** | **6.87** | **100%** |
| `30000+300` | the won ending | 4.8 s | 1.92 | 28% |

**What rec3 is** (`trace_rec3.txt`): a won rook ending whose score climbs 822 to
1,487 over depths 37 to 45 on the move `a7a6`. At depth 45 it fails high at 22 s; the
next window, 281 million nodes and 70 s, fails high again on `a7a5`, and two more
windows reach the maximum at 132 s. Both moves push the passed pawn. It is not the
kernel's explosion, where iteration after iteration ran away: the iterations before
it grow by a fifth.

**By the rule** the stop on a root that keeps failing high is restored. The old form
looked only when a window returned: here it would have stopped at 93 s. The form
restored looks during a window too, at twice the target, once the move has failed
high (`4af5ac5`). Whether it stays is RAR-R47's. *It did not:* −19.6 ± 15.2 nElo,
removed in `8be660b`. The arm of part 2 never had it.

*The instrument:* the first attempts refused to start, because the old probe's idle
check averages a Windows counter that read −1 to 28% a second while nothing ran. The
harness's own check replaced it, 0.2% over ten seconds, before any search was timed.

*Calibration:* "no search at its maximum", 0.85, missed. rec1 at 1.1 and 2.7 (2.2
[0.6, 4]) and the won ending at 4.8 s (5 [2, 9]) inside; rec3 at 1.1 inside and 6.9
outside (1.3 [0.4, 3]). The basis took the reference engine's times on a network's
evaluation, whose score in this ending hardly moves; on ours it climbs.

## RESULT, part 2 — read 2026-12-14

Played by the maintainer as registered, A from 09:22 to 10:11 and B from 10:12 to 10:20
local time. The port over the pre-rebuild head, fastchess's report:

| Part | Games | Elo | nElo | Pentanomial | Time losses |
|---|---:|---:|---:|---|---|
| A, `40/10` | 1,000 | +6.3 ± 11.5 | +11.8 ± 21.5 | [5, 111, 252, 125, 7] | none |
| B, `40/1` | 2,000 | **+14.6 ± 9.8** | +22.8 ± 15.2 | [37, 214, 423, 280, 46] | none |

The clock (`c10.read.txt`, `c1.read.txt`), the port beside the old head:

| | A: port, old | B: port, old |
|---|---|---|
| Moves past the clock they had | 0, 0 | 0, 0 |
| Lowest clock of any game | 6, 20 ms | 5, 21 ms |
| Median clock after a period's last move | 65, 25 ms | 27, 25 ms |
| Most any move ran past its maximum | 1 ms | 16 ms |
| Moves reported at depth 1, with a choice | 0, 1 | 2, 0 |

**Rule 1 does not fire:** no time loss and no move past its clock in 3,000 games. The
reserve stays out.

**Rule 2 fires, and the reader could not have said why.** It counts moves reported at depth
1, which a finished first iteration gives too: the old head, which had the guard, has one in A. Both of the
port's were a period's last move on 28 and 29 ms with 1 ms allowed, took under a
millisecond, scored as the moves around them did, and their games were won. So the
question was put to the engine (`first_iteration.py`, zero games, 14 at once): a period's
last move with 11 to 30 ms on the clock, 42 positions, 35,280 searches.

| Engine | Ended at depth 1 | Stopped inside the first iteration |
|---|---:|---:|
| The port | 3,775 | **402** |
| The old head, with the guard | 15,889 | 0 |
| The port with the guard back (`9ab8f7d`) | 3,827 | 0 |
| The reference at `feb944e2`, on our evaluation | 25,755 | 16,164 |
| Stockfish 19 | 28,908 | 11,082 |

The reference has no such rule (`SearchManager::check_time` at `feb944e2` reads the clock from
the first node) and is stopped there far more often, so this is its behaviour and not a fault
of the port. It is departed from because the guard is free, not because games showed harm:
none of the 3,000 did.

A search stopped there, some at one node, answers with the first move generated. The rule is
restored: time does not end a search before its first iteration does. `stop` still does, and
so does a node budget, which E.16.1 left as it is. `bench 13` is 2,817,446, so by gating
case 1 no match is owed. It costs nothing that can be seen: a whole `go depth 1` on the
bench positions takes 46 nodes at the median and 448 at most, 0.6 ms at most from `go` to
`bestmove`. The matches' arm did not have it; it can only have cost that arm.

**Rule 3 was not needed. Rule 4:** A's interval is not below −50.7, so nothing follows from
Elo. The cyclic controls show no weakness of the new clock. What the gain over RAR-M96's
−50.7 and −33.5 comes from, the board or the control, these matches do not separate.

| Prediction | Read | |
|---|---|---|
| No time loss: `40/10` 0.9, `40/1` 0.75 | none | hit |
| A move past its clock, 0.25 | none | hit |
| A move inside the first iteration, 0.2, at `40/1` | shown by the probe; the two moves of the games had finished theirs | miss |
| Elo `40/10`: −10 [−35, +15] | +6.3 | inside |
| Elo `40/1`: −15 [−50, +20] | +14.6 | inside, near its edge |

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- **Part 1:** no search at its maximum, 0.85. rec1 about 2.2 times its optimum
  [0.6, 4] and rec3 1.3 [0.4, 3]; the won ending 5 s [2, 9]. *Basis:* the
  reference took 2.2 and 3.0 times on rec1 and 1.3 on rec3 in the D.1 probe, and
  the won ending took 5.99 s on a slower build.
- **Part 2, time losses by the port:** none at `40/10`, 0.9; none at `40/1`, 0.75.
  **A move past its clock,** either control: 0.25. **A move inside the first
  iteration:** 0.2, at `40/1` if anywhere, where a period's last move can have a
  maximum of 1 ms.
- **Part 2, Elo of the port:** `40/10` −10 [−35, +15]; `40/1` −15 [−50, +20].
  *Basis:* −50.7 and −33.5 in RAR-M96 for the same search on the old board, plus
  about 30 and 25 for a node rate 17% higher (RAR-P80).
- *Most likely failure:* the host, not the clock, causes the first event at `40/1`.

Files: `local/analysis/artifacts/e162-2026-12-14/` (ignored): `probe.py`,
`clock.py` (the port's bounds, checked on rows of its own test), `run_r46.ps1`,
`read_cyclic.py`.
