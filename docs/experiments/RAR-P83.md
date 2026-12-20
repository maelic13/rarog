# RAR-P83 — Behaviour-neutral speed-ups across the engine, one night, each read alone by PROCESS's pooled read — REGISTERED 2026-12-19

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-19 by the agent, on the maintainer's word of
  that evening: a night of the idle host for E.6, "even things which might have
  smaller chance of success", and past E.6's own items "general speed ups of the
  engine in any place where there is potential". Zero games.
- **Kind:** performance qualification of behaviour-neutral changes. Evidence layer:
  nodes a second on `bench 13`. None is Elo.
- Disposition: open — registered 2026-12-19, before any candidate's pooled read.
- **Research question:** which neutral changes outside E.6.1's three items make the
  fitted engine faster, and by how much together?
- **Use:** a candidate that is accepted lands on `e6-evaluation-speed`; any other is
  left out. The whole is then read once more.
- **The base:** RAR-P82's registered commit, engine source as on `master` at
  `0ba0402`, `bench 13` 1,951,663.
- **What a candidate must show before its read:** `bench 13` exact, `cargo test`
  green, no build warning. Evaluation changes also pass
  `tests/classical_parity.rs`, which is among the tests.
- **The rule,** PROCESS's *NPS work* unchanged: four `pext` PGO builds an arm, step 1
  (two cycles) accepts at +0.9% and closes at +0.1%, between them step 2 (six cycles)
  accepts at +0.5% with the lower bound above zero. A disturbed step is repeated once.
  Each candidate is read alone against the base. A change accepted under +1% may be
  code layout (PROCESS) and is marked so.
- **The closing read:** everything accepted, in one tree with fresh builds, against
  the base: step 1 and step 2 both, whatever step 1 says, on `bench 13`; then
  PROCESS's game-position read, and `avx2`'s no-regression read, since a release
  ships that tier too. The closing figure is the one quoted: choosing the best of many
  reads leans each chosen one high. If the whole reads under half the sum of its
  parts, the parts are read again on top of each other and the ones that add nothing
  leave.
- **The candidates known now,** from RAR-P82's samples split by function over the
  whole engine (the search's side 51.2%, of it the picker 26.6% of all samples with
  what it calls; the board 21.3%; the table 4.7%) and from the source:
  1. *pages:* the main history (256 KB) and the material table get large pages, by
     lowering the page allocator's threshold from 512 KB to 256 KB.
  2. *frame:* a ply's frame in one cache line, its history places as 16-bit indices,
     and the frames indexed by a byte, so that no read of one is bounds-checked.
  3. *pawnline:* a pawn-table entry on two cache lines, the first holding what every
     evaluation reads.
  4. *sort32:* the picker's counting sort on 32-bit scores, eight at a time, not
     64-bit words four at a time.
  5. *tables:* the picker takes the worker, not a fresh bundle of four references a
     move.
  6. *Build flags:* LLVM's ext-TSP block placement, 64-byte function alignment and
     the branch and inlining thresholds, through `xtask`'s tier flags.

  Others may be added during the night, each named here with its result. Not tried
  again, because they were read: history prefetches and the mailbox table (E.15.7),
  vector sliders, compressed slider tables, large pages for the slider tables
  (`analysis/e158_board_2026-12-13.md`).
- **Named 2026-12-20, before its read,** a memory change read on game positions and
  not on `bench 13` (PROCESS, *The game-position read*): *earlykey*, the child's table
  entry asked for as soon as the picker hands a move out, not when it is made, in the
  main search and in quiescence (`earlyboth`) and in quiescence alone (`earlyq`). The
  table of `bench 13` is small and stays in the cache, so the bench shows its cost and
  not its use: it must also pass the bench's no-regression check. Predicted +0.4%
  [−0.6, +1.4] on game positions, accepted 0.3.
- **Stop rule:** the night. The closing reads keep two hours of it.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-19, before any read):** accepted alone:
  *pages* 0.35, *frame* 0.45, *pawnline* 0.2, *sort32* 0.35, *tables* 0.15, any
  build flag 0.25. The whole, with what RAR-P82 accepts, over the base **+2.5%**
  [+0.5%, +5.5%]. Most likely failure: the items read under +0.5% each, since RAR-P80's
  night took the larger ones.
- **Files:** `local/analysis/artifacts/e61-2026-12-19/` (ignored): `items/` holds each
  candidate's edit script, patch and proofs, `pools/` the binaries, `reads/` the reads.
