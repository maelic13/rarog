# RAR-R48 — E.16.4: the ported search with tables loaded, without games: whether its tree explodes, the first move at 2+1, the answer on a nearly spent clock, four threads beside the tables — REGISTERED 2026-12-14

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a search of any of the four reads;
  the agent's, zero games, about an hour on an idle host.
- **Kind:** reads 1 and 4 counts and checks, reads 2 and 3 wall time. Not Elo.
- Disposition: observation — with tables the port explodes on 5 of 288 positions, the compact
  kernel on 57 and Stockfish 16 HCE on 9; no first move at `2+1` ran to its maximum; no answer
  came after its clock, and the guard on the walk through the tables is back by judgment.
- **Use:** E.16.4's questions that need no game: whether the port has a search explosion with
  tables that the old search did not have (D.9.3), and whether it needs back the old clock's
  two guards at a tablebase root (E.16.1, item 3d).
- **Arm:** the port, `9ab8f7d`, `bench 13` 2,817,446, SHA-256
  `ACE6920395D752EB77F600E74EBF0E219827C66224510CF6EBB465B9C32D7117`. Beside it in read 1 the
  compact kernel, `3e7e777`, `A8F618A0…C17D1653`, and Stockfish 16 with its hand-crafted
  evaluation. Tables: the local 3-to-6-man set, 510 WDL and 510 DTZ files, on an SSD.
- **Earlier answers:** D.9.3 (`analysis/d9_tablebase_policy_2026-11-25.md`): to depth 36 within
  30 million nodes the kernel left 4 of 48 roots short with tables and 3 without, and 5 of 96
  first moves at `2+1` ran to its hard limit of 88 s. RAR-R45: without tables the port has no
  explosion on 280 positions. RAR-S94 and RAR-S97: the kernel's walk of a line through the
  tables, begun with 58 ms on the clock, lost a game on time; a rule that it starts only with
  ten times `Move Overhead` in hand repaired it. **The port does not have that rule.**

| Read | Method (`tb_reads.py`) |
|---|---|
| 1. The tree | A fresh process a search, one thread, Hash 64, `go nodes 30000000`, with and without tables: D.9.2's 48 roots of seven and eight men to depth 36, and 240 positions of seven to ten men, one from each of 240 of RAR-M96's `10+0.1` games, to depth 24. An explosion is an iteration past depth 10, finished or not, that costs over 20 times the one before it and over 3 million nodes: RAR-R45's rule (b), with the unfinished iteration counted |
| 2. The first move | The 48 roots, the port alone, one search at a time, `wtime 120000 winc 1000`, with and without tables |
| 3. The short clock | Clocks of 60 to 400 ms, at one thread and at four, a fresh half of the 788 endings of three to six men for each, then the 48 roots outside the tables: wall time from `go` to `bestmove` |
| 4. Four threads | The 48 roots, three searches of 400 ms each: every line legal to its end, one answer a search, a clean exit (PROTO-15's trigger: the main thread now walks the tables at every printed line, beside the helpers' probes) |

**Rules, frozen:**

1. *A defect* is more explosions with tables than the compact kernel's, over the 288 positions;
   it is carded before E.17. Up to three more than Stockfish 16's is no finding; above that
   and not above the kernel's goes to F.6, which owns the question.
2. *A defect* is over 5 of 96 searches within 5% of their maximum, or an answer over 50 ms past
   it.
3. *The start rule comes back* if an answer arrives after the clock it had, in either thread
   count: the walk then starts only with ten times `Move Overhead` in hand, as RAR-S97 had it.
   Answers over 20 ms past the maximum are reported.
4. Any fault in read 4 is a defect.

One run of each; a read the host spoiled is run again and said so.

## RESULT — read 2026-12-14

The host was idle at the start. Rules 1, 2 and 4 find no defect, and rule 3 does not fire.
Its guard is put back all the same, below.

**1. The tree.** Positions with an explosion, of 288 (48 roots and 240 from games):

| | Tables on | Tables off | Short of the depth, on and off |
|---|---:|---:|---:|
| The port | **5** (1 and 4) | 10 (0 and 10) | 3 and 5 |
| The compact kernel | 57 (4 and 53) | 44 (1 and 43) | 83 and 80 |
| Stockfish 16, hand-crafted evaluation | 9 (1 and 8) | 6 (2 and 4) | 19 and 7 |

With tables the port explodes on fewer positions than either, so D.9.3's defect left with the
compact kernel. It is not without explosions: on these endings of seven to ten men they come
to 1.7% of positions with tables and 3.5% without, the reference's 3.1% and 2.1%. RAR-R45 found none in 280 positions, which were 40
of the bench and 240 from any part of a game.

**2. The first move at `2+1`.** None of 96 searches reached its maximum; the nearest took 18.9 s
of 29.0 (root 30 with tables). The kernel had run five to its limit of 88 s. Total time 222.0 s
without tables and 223.4 s with, the median ratio 1.01; root 26 alone took twice as long with
tables, 4.1 s against 1.6.

**3. The short clock.**

| Root | Threads | Moves | Past the maximum: median, p99, most | Least clock left |
|---|---:|---:|---:|---:|
| In the tables, first visit | 1 | 394 | 0.2, 45.4, **51.8 ms** | 35.6 ms |
| | 4 | 394 | 0.3, 31.8, 40.4 ms | **22.5 ms** |
| In the tables, second visit | 1 | 394 | 0.1, 7.5, 30.1 ms | 53.4 ms |
| | 4 | 394 | 0.2, 12.9, 30.1 ms | 46.7 ms |
| Outside them | 1 | 288 | 0.3, 1.6, 2.6 ms | 54.4 ms |
| | 4 | 288 | −0.8, 2.4, 2.6 ms | 55.5 ms |

No answer came after its clock, so the rule does not ask for the guard.

**The guard is put back by judgment,** as E.16.2 did with the first iteration. The long answers
are the walk's: 18 of the 20 longest carry its notice, and they are longer on a first visit,
which is what a read that misses the cache looks like. 52 ms past the maximum is nearly the
whole of a 60 ms clock, and 58 ms is where the same walk lost RAR-S94's game. What it guards is
the displayed line alone. Under a clock the walk now starts only with ten times `Move Overhead`
left (`WALK_RESERVE` in `src/search/tb.rs`, RAR-S97's value); `bench 13` is exact, so by
gating case 1 no strength match is owed (`2b6492a`). Read 3 run again on it: at 60 ms at least
55.7 ms are left, where 22.5 were, and the most any answer ran past its maximum is 20.4 ms. By
then more of the tables were in the cache, so only the 60 ms figure is the guard's alone. The old clock's other rule, the optimum as the limit
at a root ranked by DTZ, is not put back: nothing here asks for it, and RAR-S148 reads it.

**4. Four threads beside the tables.** 144 searches, 10,930 lines, every one legal to its end;
one answer each, every exit clean.

**D.9's triggers on the port:**

| Item | State |
|---|---|
| TT-11, a stored tablebase score past the fifty-move limit | Closed: the port moves the band by ply and downgrades it at the counter (`value_from_tt`, tested at 90 and 91) |
| Cursed wins and blessed losses at ±2 | Closed: the port scores them so (`WDL_TO_VALUE`, `probe_tb`) |
| PROTO-9 and PROTO-14, the limit and the depth gate | Held by the port's form and by `tests/syzygy_fixture.rs` |
| PROTO-10, one uninterruptible root ranking | Not fired: no time loss. The ranking is not in the walk's guard |
| PROTO-11, Fathom's exit when a map fails | Not fired |
| PROTO-15, root probes beside helpers | Not fired (read 4) |
| D.9.2, the probe after the table cutoff | Closed: the port's order |

| Prediction | Read | |
|---|---|---|
| Explosions with tables, the port 2 [0, 6] | 5 | inside |
| The kernel 12 [5, 30] | 57 | miss, high |
| Stockfish 16 2 [0, 8] | 9 | miss, high |
| The port without tables 1 [0, 4] | 10 | miss, high |
| At the maximum at `2+1`: 3 [0, 8] | 0 | inside |
| Ratio of time 1.0 [0.8, 1.25] | 1.01 | hit |
| An answer past its clock, 0.35 | none | |
| Past the maximum in the tables: median 3 ms [0, 6], most 25 [8, 80] | 0.2 to 0.3, 51.8 | inside |
| A fault in read 4, 0.03 | none | hit |

*Calibration:* three misses with one cause: the counts were scaled from D.9.2's 48 roots and
RAR-R45's ordinary positions, and endings from games explode more often than either.

## PRE-REGISTERED PREDICTION (frozen 2026-12-14)

- Explosions with tables, of 288: the port 2 [0, 6], the kernel 12 [5, 30], Stockfish 16 2
  [0, 8]. The port without tables 1 [0, 4]. P(rule 1 fires) 0.05.
- At the maximum at `2+1`: 3 of 96 [0, 8]; P(over 5) 0.15. The median ratio of time with
  tables to without, 1.0 [0.8, 1.25].
- An answer past its clock in read 3: 0.35, at 60 ms if anywhere. Past the maximum at a root in
  the tables: median 3 ms [0, 6], most 25 ms [8, 80].
- A fault in read 4: 0.03.
- *Basis:* the port's tree equals that of a search which passes most of these roots but meets
  the wall on root 30 at depth 38; its walk is bounded at 5 ms only between table reads, and
  single reads of 16 and 54 ms are on record (RAR-S93, RAR-S94).
- *Most likely failure:* reads come from the operating system's cache and the short clock looks
  better than a machine with cold tables would.

Files: `local/analysis/artifacts/e164-2026-12-14/` (ignored): `tb_reads.py` and each read's
`.json` and `.txt`.
