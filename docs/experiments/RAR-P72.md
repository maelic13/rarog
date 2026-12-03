# RAR-P72 — D.23's count: which tables Stockfish shares between threads, and each of Rarog's per-thread tables' reads and writes a node at one and four threads — READ 2026-12-02: the pawn history first, the continuation history second

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-02 by the agent. Not registered before the
  count: an observation recorded after it, with no prediction. The rule it
  feeds was frozen before it, in PLAN D.23's card (2026-12-01): rank the
  candidates from Stockfish's choice and the write rates, or close
  `NO_CHANGE`; a candidate writing many times the correction tables' rate
  a node, with its shared form past the one-thread no-regression line,
  stops before any game.
- Disposition: observation — no candidate writes many times the shared correction tables' rate a node (the continuation history 3.8 to 4.0 times, the quiet history 1.9 to 2.1, the others 0.5 to 0.7); Stockfish at `6808f781` shares the pawn and continuation histories and keeps the quiet, capture and continuation-correction tables per thread; ranked: D.23.1 the pawn history, then D.23.2 the continuation history; the quiet and noisy histories and the continuation correction are not candidates.
- **Kind:** a zero-game census for a research leaf (PLAN D.23), and a
  donor read. Evidence layer: call counts a node and a source reading.
  They are not NPS and not Elo.
- **Baseline:** `d17` at `a378db3`, engine source of `master` at `60b37dd`
  (`git diff 60b37dd a378db3 -- src` is empty), `bench 13`
  **3,694,298 / EBF 2.324**.

## What Stockfish shares (read at a named commit)

Stockfish at `6808f781` (2026-11-30, "Update default net to
nn-cffaa7088d7d.nnue"), read with `git -C D:\code\stockfish show
6808f781:src/<file>`:

- **Shared between the threads of a NUMA node** (`history.h`,
  `SharedHistories`; `thread.cpp` builds one per node, sized by the next
  power of two of its thread count): the correction history (pawn, minor
  piece and non-pawn entries in one `UnifiedCorrectionHistory`, its size
  scaled by the thread count), the **pawn history** (`PawnHistory`, 8,192
  rows times that power of two), and the **continuation history**
  (`ContinuationHistoryBlock`, fixed size). Shared entries are
  `RelaxedAtomic` 16-bit values (`StatsEntry<..., Shared = true>`); an
  update is a relaxed load and store, as Rarog's D.13.
- **Kept per thread** (`search.h`, `Worker`): the main (butterfly) history,
  the low-ply history, the capture history, the continuation correction
  history and the TT-move history.

The commits that introduced the sharing are not in the local clone, which
is shallow (84 commits). Third-party mirrors of Stockfish's commit log
(nextchessmove.com's dev-build pages, not read in the official repository)
date the shared correction history to 2025-12-23, the shared pawn history
to 2025-12-28 and the shared continuation history to 2026-06, the last
noted as costing about 6% of speed to false sharing and still gaining.
Those are priors only, unverified, and Stockfish's Elo is not evidence
about Rarog.

## The count

A `probes` build of the baseline with one patch
(`analysis/arm_patches/d23-rar-p72-counts.patch`, SHA-256
`b2c64299e04d10e4acdebd2759f520bd56654c1fea40597a624000e148a305b6`, on `a378db3`,
built in a throwaway worktree at `D:/code/rarog-d23probe`; it reverse-applies
cleanly to the built tree): thread 0 counts each history table's reads and writes, the
correction readings, its writes to the three shared keyed correction
tables (three a training) and to its own continuation correction, and its
own nodes, printed beside the rates line. The driver
(`analysis/artifacts/d23-count/d23_count.py`) plays the 40 `bench`
positions, each a new game, Hash 64, `go movetime 1000`, at one thread and
then at four. **The instrument checks itself on every search:** the
history writes plus the continuation-correction writes equal the build's
own `gravity` total, and the shared writes are three times its
`corr_update` fires; all 80 searches passed.

| Table (per thread today unless shared) | Bytes | Writes a node, 1T | 4T | Times the keyed correction's (4T) | Writes a node a MiB (4T) | Reads a node (4T) |
|---|---|---|---|---|---|---|
| Quiet history | 65,536 | 0.502 | 0.519 | 1.93 | 8.30 | 5.30 |
| Noisy history | 21,504 | 0.150 | 0.145 | 0.54 | 7.07 | 1.17 |
| Pawn history | 786,432 | 0.159 | 0.162 | 0.60 | 0.216 | 4.38 |
| Continuation history | 4,718,592 | 0.988 | 1.023 | 3.81 | 0.227 | 19.05 |
| Keyed correction, three tables, **shared since D.13** | 12,582,912 | 0.246 | 0.269 | 1.00 | 0.022 | 0.87 readings |
| Continuation correction | 4,718,592 | 0.161 | 0.176 | 0.66 | 0.039 | (in the readings) |

Thread 0 searched 76,579,281 nodes at one thread and 48,347,333 at four
(`counts.tsv`, `counts.txt`, `derived.txt`). The rates a node barely move
with the thread count.

## Reading

- **No candidate writes many times the correction's rate a node**: the
  continuation history about four times, the quiet history about two, the
  others under one. The falsifier's first half fires for none.
- **Density is where they differ.** Writes a node a MiB of table, a proxy
  for how often two threads land on the same cache line, is about 350
  times the keyed correction's for the quiet and noisy histories (small,
  hot tables) and about ten times for the pawn and continuation histories.
  The tables Stockfish keeps per thread are the dense ones; the ones it
  shares are not.
- **Mechanism.** The pawn history is keyed by the position's pawn structure,
  as the correction tables D.13 shared (RAR-S141, H1 at 2,468 games): what
  one thread learns about a structure, the others can use. The continuation
  history is keyed by the moves on a thread's own line, as the
  continuation correction D.13 kept per thread; Stockfish shares it all the
  same. Sharing it saves about 14 MB of tables at four threads, which may
  win or lose speed there.

**Ranked:** D.23.1, the pawn history shared; D.23.2, the continuation
history shared, after D.23.1's gate. Not candidates: the quiet and noisy
histories (density about 350 times the correction's, per thread in
Stockfish) and the continuation correction (per thread in Stockfish and by
D.13).

**Not a speed read.** At four threads, thread 0 searched about 1.21 M nodes
a second against 1.91 M at one. The run set no affinity, which lets
Windows place two threads on one core's SMT siblings (RAR-M82). It is
noted, not used: speed is each leaf's own pooled read.

## Files

The counting patch is `analysis/arm_patches/d23-rar-p72-counts.patch`
(tracked). `analysis/artifacts/` (ignored): `d23-probe-build.log`, `d23-count/` (`d23_count.py`,
`counts.tsv` with one row a search, `counts.txt`, `derived.txt`).
