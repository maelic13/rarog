# RAR-R46 — E.16.2: the ported clock on the cyclic controls and on the fail-high stall's positions — REGISTERED 2026-12-14

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a search or a game of either
  part. The agent runs part 1; the maintainer runs part 2.
- **Kind:** correctness read of the clock, in two parts: a timed probe without
  games, and two fixed matches. Evidence layer: time, and Elo of the whole engine.
- Disposition: open — part 1 is the agent's, part 2 the maintainer's.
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
