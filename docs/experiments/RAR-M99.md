# RAR-M99 — E.17.3's meter: the fitted port against Stockfish 16 HCE at `3+0.03` (4,000 games), `10+0.1` (2,000) and four threads (1,000), and against Basilisk 1.12.0 at `3+0.03` (2,000) — REGISTERED 2026-12-18, before any game; AMENDED 2026-12-18, before any game: no four-thread read, `10+0.1` at 1,000 games and last

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-18, before any game of these arms,
  with E.17.3's gate ([RAR-S151](RAR-S151.md)), whose command plays it
  after the gate's four reads. The maintainer's to play.
- Disposition: open — registered 2026-12-18, before any game; amended the same day, before any game, to three reads (amendment 1).
- **Kind:** the meter registered with E.17.3's gate (PLAN, *E.17.3*,
  rules 1 to 3), head to head against Stockfish 16 HCE, Phase E's target;
  and, by the maintainer's request of 2026-12-18, one read against
  Basilisk 1.12.0, the sibling's latest release, with the two engines'
  depth and speed in the same games. Observations with frozen uses;
  nothing here accepts a change. Evidence layer: Elo head to head on the
  clock; depth and node rate from the runner's per-move records, each
  engine counting its own nodes and plies.
- **Research question:** where does the rebuilt engine stand against
  Stockfish 16 HCE after its largest steps, at one thread on two controls
  and at four threads; and how far is it from Basilisk 1.12.0?
- **What the readings are for, frozen now:** rule 1 decides whether
  Phase E is re-ordered before E.6; rules 2 and 3 whether E.11.1 opens a
  clock fit at `10+0.1` or the threads' question E.16.3 left open; the
  Basilisk read sizes the distance to the sibling and decides nothing.
  Rule 4 of the meter, the price of speed, is not played here: it plays
  only when E.6.1's card or E.9.4.1's registration needs it (PLAN).

## Arms

- **`e173port`:** RAR-S151's candidate, `7f8d772`,
  `tools/test_engines/rarog-e175bake-pext-pgo.exe` (SHA-256
  `3651848D…F0ACC02`, `bench 13` 1,951,663), with its sidecar.
- **`sf16hce`, Stockfish 16 HCE:**
  `D:\chess\engines\stockfish-16-x64-bmi2-classical-pgo.exe` (SHA-256
  `041396A4…5442`, `id name Stockfish 16`), RAR-M89's file with its
  options `Use NNUE=false` and `Move Overhead=10`. A foreign arm.
- **`basilisk1120`, Basilisk 1.12.0:**
  `D:\chess\engines\basilisk\basilisk-1.12.0-windows-x64.exe` (SHA-256
  `616D90C0…6EA9B8C`, `id name Basilisk 1.12.0`), the maintainer's local
  build of tag `v1.12.0` (`ea1d58e`) from `D:\code\basilisk\build\dist`,
  copied into the engine library on 2026-12-18. Its `bench` reads
  3,175,461, the fingerprint the release notes give; it is not the
  published asset, which was not downloaded. `Move Overhead=10` (the
  fair-clock policy, also its default); its other options at their
  defaults, `LargePages` on. A foreign arm.

## The reads (frozen)

Each through `tools/colosseum.ps1 -Mode match -ForeignB` on the pinned
Colosseum CLI 0.6.0 (`8D24E00E…`, `3ae2fd2`), the meter's harness of
RAR-M89 to RAR-M92: Hash 128 on both sides and a 2,000 ms margin, the UHO
book in random order, no adjudication, no tables. Played after RAR-S151's
four reads, in this order.

| Read | Opponent | Control, threads | Games | Slots | Seed | Directory |
|---|---|---|---:|---:|---:|---|
| 1 | Stockfish 16 HCE | `3+0.03`, one | **4,000** | 14 | 2026121814 | `local/tools/results/rar-m99-sf16-stc` |
| 2 | Stockfish 16 HCE | `10+0.1`, one | **2,000** | 14 | 2026121815 | `local/tools/results/rar-m99-sf16-ltc` |
| 3 | Stockfish 16 HCE | `3+0.03`, four each | **1,000** | 3 | 2026121816 | `local/tools/results/rar-m99-sf16-4t` |
| 4 | Basilisk 1.12.0 | `3+0.03`, one | **2,000** | 14 | 2026121817 | `local/tools/results/rar-m99-basilisk` |

Read 3 gives each game four physical cores (`--cores-per-game 4`), one
logical CPU per core (the runner's auto placement at more than one
thread, which the wrapper requires; RAR-M82), three games at a time.

- **Why these sizes:** each is sized from the decision it feeds. Rule 1
  reads one gap against a line; rules 2 and 3 compare two gaps by their
  combined interval. Scaled from RAR-M92 (±11.8 Elo at 1,600 games
  against the same engine), read 1's 95% interval is about ±7.5, read 2's
  about ±9.5 (more draws at the longer control) and read 3's about ±12,
  so rule 2's combined interval is about ±12 and rule 3's about ±14: a
  difference of a dozen Elo between controls or thread counts, the size
  that would justify a fit of its own at E.11.1, reads apart from noise.
  Read 4 at 2,000 games, about ±10, sizes the distance to Basilisk and
  no more.
- **Validity:** as RAR-S151's; a read over the runner's allowance of
  faults or time losses goes to the maintainer with its record and is
  not re-run.
- **Read:** the runner's final `Elo` line (± its 95% interval), with
  `nElo` beside it; and for each side its non-mate depth, nodes a move,
  milliseconds a move and node rate from the manifest's `search:` lines
  (the non-mate depth, which the manifest prints beside the mean: moves
  with a mate score skew the mean differently by engine and thread
  count).

## The rules, frozen (PLAN, *E.17.3*, the meter)

1. **The size of the gap.** The line is set again here, as PLAN asks,
   from E.15.6's read and E.17.2's gate, by the construction of
   2026-12-04: the inferred position minus the chain's error. The chain:
   2.8.0 at **−107.1** head to head (RAR-M95); the head's evaluation
   +79.4 over 2.8.0 (RAR-E77); the port against the head −28.4 with the
   rebuilt board (RAR-S148, after E.15.6's −50.7 without it, RAR-M96);
   the search's fit +29.3 (RAR-S150) and the clock's +10.6 (RAR-R53).
   Inferred position **−16**; with the 2026-12-04 margin of 16, **the
   line is 32 below.** Read 1's point estimate below −32 re-orders the
   phase before E.6 (the maintainer's to decide, on this read).
2. **The clock.** Read 2's gap wider than read 1's by more than their
   combined interval (√(h₁² + h₂²), each h the read's 95% half-width)
   opens at E.11.1 Stockfish's time manager fitted on Rarog at `10+0.1`,
   a block of E.10's brought forward. Otherwise the clock stays E.10's
   and H.3's.
3. **Threads.** Read 3's gap wider than read 1's by more than their
   combined interval opens at E.11.1 what E.16.3 left open. Otherwise it
   opens only where E.11.1's four-thread read is under the gate's line
   (maintainer decision 2026-12-04).
4. **Basilisk.** Read 4 decides nothing: it reports where the rebuilt
   engine stands against the sibling's latest release, and the two
   engines' depth and speed in the same games. Each engine counts its
   own nodes and plies, so the depth and node rate compare what each
   reports, not equal work; time a move is comparable.

## PRE-REGISTERED PREDICTION

- **Read 1:** the port **−38 Elo, 80% band [−60, −15]** against
  Stockfish 16 HCE at `3+0.03`; rule 1's line crossed, 0.6. *Basis:* the
  chain above at 1:1 gives −16, but a gain read against a predecessor
  transfers only in part against Stockfish 16 HCE: 2.8.0's +83.0 over
  2.7.0 (RAR-M94) became +57.7 here (RAR-M89 to RAR-M95), 0.70; at that
  rate the port's predicted +88 over 2.8.0 (RAR-S151, read 3) gives −45.
  The line is set by PLAN's construction and is not moved by this
  prediction.
- **Read 2:** **−35, band [−65, −5]**; rule 2 fires, 0.15. The port
  plays Stockfish's search and clock, so it should scale with
  Stockfish's own across controls.
- **Read 3:** **−35, band [−70, 0]**; rule 3 fires, 0.15. The port's
  threads are Stockfish's Lazy SMP (RAR-M97: 1.40 doublings for four
  threads).
- **Read 4:** the port **−33 Elo, 80% band [−60, −5]** against Basilisk
  1.12.0. *Basis:* Basilisk's build `76dd5f9e` read −23.9 against
  Stockfish 16 HCE (RAR-M95); 1.12.0 adds a rewritten board (+9% node
  rate) and a search tuned again, about +20, so Basilisk stands about
  −5 against Stockfish 16 HCE and the port about 33 below it. Depth and
  node rate are not predicted; they are described.
- **Falsifiers:** read 1 above −15 says the gains transferred whole; a
  read over its fault allowance says nothing.

## Full conditions

The command is RAR-S151's (`run_e173.ps1`, SHA-256 `7FDD924C…5D7083E8`):
the meter's four reads follow the gate's in one run, and `-Only
sf16-stc,sf16-ltc,sf16-4t,basilisk` plays them alone. Its `-DryRun`
passed on 2026-12-18 and `check_dryrun_e173.py` read the four resolved
configurations: the executables and labels, Hash 128 and the threads on
both sides, `Use NNUE=false` and `Move Overhead=10` on Stockfish 16 HCE,
`Move Overhead=10` on Basilisk, the clocks with a 2,000 ms margin on both
sides, the games and seeds above, 14 slots (three of four cores for
read 3, `one-logical-cpu-per-core`), no adjudication. The meter's reads
take about 3.4 hours of the command's 6.5.

## Amendment 1 (2026-12-18, before any game): the reads pruned to what decides something

- **The decision** (maintainer, 2026-12-18): the meter keeps three reads.

  | Read | Now | Why |
  |---|---|---|
  | 1, Stockfish 16 HCE at `3+0.03` | unchanged, 4,000 games, first | Rule 1. |
  | 4, Basilisk 1.12.0 at `3+0.03` | unchanged, 2,000 games, second | The maintainer's question. |
  | 2, Stockfish 16 HCE at `10+0.1` | **1,000 games** (was 2,000), seed 2026121815, **played last** | The maintainer needs the scaling to longer controls. At 1,000 games its 95% interval is about ±13 Elo, so rule 2's combined interval with read 1 is about ±15. |
  | 3, Stockfish 16 HCE on four threads | **dropped** | Rule 3 could only bring the threads' question forward; E.11.1's own four-thread read decides it and already binds E.11.2 (maintainer decision 2026-12-04). |

- **What does not change:** the arms, the harness (Hash 128, the 2,000 ms
  margin), the seeds and directories of the reads kept, rules 1, 2 and 4,
  and their predictions. Rule 3 and read 3's prediction are void, never
  scored.
- **The command** is RAR-S151's, amended the same way (`run_e173.ps1`,
  SHA-256 `A0CCED00…03C8B79B`): the gate's two reads, then this
  meter's, Stockfish 16 HCE at `10+0.1` last; `-Only
  sf16-stc,basilisk,sf16-ltc` plays them alone.

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e173-2026-12-18\run_e173.ps1
```
