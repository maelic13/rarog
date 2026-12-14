# RAR-R48 — E.16.4: the ported search with tables loaded, without games: whether its tree explodes, the first move at 2+1, the answer on a nearly spent clock, four threads beside the tables — REGISTERED 2026-12-14

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14, before a search of any of the four reads;
  the agent's, zero games, about an hour on an idle host.
- **Kind:** reads 1 and 4 counts and checks, reads 2 and 3 wall time. Not Elo.
- Disposition: open — registered, not read.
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

Files: `local/analysis/artifacts/e164-2026-12-14/` (ignored): `tb_reads.py`.
