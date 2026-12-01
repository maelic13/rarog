# RAR-S141 — D.13's gate: the pawn and non-pawn correction tables shared between threads, at four threads, by SPRT `[0,5]` at `3+0.03` — REGISTERED 2026-12-01, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the agent, before any game; the
  parameters are the research session's, under the maintainer's delegation
  of 2026-11-30. The agent starts the run when the research session says
  so, after D.14's builds have stopped; the maintainer, back at about
  08:00, decides whether a run still open continues.
- Disposition: accepted — H1 at 2,468 games (LLR 2.946), W/D/L 648/1291/529, no fault or time loss; D.13 accepted at four threads; it does not close before RAR-P68's one-thread verdict.
- **Kind:** PLAN D.13's playing-strength gate at four threads, the read the
  card of 2026-11-19 priced. Evidence layer: games, nElo.
- **What it compares:** `d13shared`, the three keyed correction tables
  shared by one search's threads (`e870ba9`), against `d13base`, the source
  it was cut from (`efbd651`, engine inputs equal to `b7c06c0`'s). One
  thread plays the same (`bench 13` exact), so the gate measures the
  sharing alone.

## Arms (frozen)

Both are PEXT PGO builds by `tools/build_test.ps1`, each from a clean
throwaway worktree at its commit (sidecar `git_dirty: false`), rustc
1.100.0:

| Arm | File | Commit | `id name` | Bench | SHA-256 |
| --- | --- | --- | --- | --- | --- |
| `d13shared` | `rarog-d13shared-pext-pgo.exe` | `e870ba9` | `dev-20261201-e870ba9a` | 3,694,298 | `2de267122afe5768b4f468f8010f0825dbb84176a952e1c87e983463369faf44` |
| `d13base` | `rarog-d13base-pext-pgo.exe` | `efbd651` | `dev-20261201-efbd6513` | 3,694,298 | `80bd76b93b5731e23866320a1b8697edcd32aac48f8aba3fb69fb65e49569d21` |

## The gate (frozen)

- **Runner:** Colosseum CLI 0.5.0, the pinned build, through
  `tools/colosseum.ps1 -Mode sprt -Bracket default`, with `--elo1 5` passed
  to the CLI, so the test is `[0,5]`; the dry run reads the resolved bounds
  back.
- **Test:** pentanomial, `model=normalized`, α = β = 0.05, LLR bounds
  ±2.944, `[0,5]` nElo. Wider than the default `[0,3]` because the card of
  2026-11-19 priced exactly this bracket for a prior of +5 to +10 at four
  threads, and the maintainer decided the build from that card.
- **Conditions:** both arms `Threads 4`, `3+0.03`, margin 20 ms, Hash 64,
  three games at a time on the explicit placement list
  `2,4,6,8,16,18,20,22,24,26,28,30` with `--cores-per-game 4` (one logical
  CPU per physical core, RAR-M82; RAR-S136's four-thread read), the UHO book
  in random order, no adjudication.
- **Cap: 10,000 pairs** (20,000 games, the card's upper figure).
- **Seed** 2026120141, `tools/results/rar-s141-gate`. The smoke beside it
  uses seed 2026120142 and `tools/results/rar-s141-smoke`; neither seed
  occurs in an earlier registration or run directory (checked 2026-12-01).
- Bounds, cap, book and adjudication never change after a game is seen.

## Games to a decision (RAR-M10, fitted at one thread; a rough guide here)

Drift a game ≈ 8.3e-6 × 5 × (true nElo − 2.5):

| True nElo | Games to the decision |
| --- | --- |
| +10 | about 9,500 to H1 |
| +8 | about 12,900 to H1 |
| +6 | about 20,300 to H1 |
| +5 | about 28,400 to H1 |
| +3.5 | about 71,000 to H1 |
| +1 | about 47,300 to H0 |
| 0 | about 28,400 to H0 |
| −1 | about 20,300 to H0 |
| −2 | about 15,800 to H0 |

**Inside the cap the gate resolves H1 only for a true gain of about +6 or
more, and H0 only for a true effect near −1 or below.** At the
prediction's centre (+3.5) it most likely reaches the cap undecided. At
four threads three slots play about 1,000 games an hour (RAR-S136's
four-thread read: 2,000 games in about 2 hours), so the cap is about 20
hours; by about 08:00 the run banks roughly 5,000 games.

## Validity (frozen)

- Every game ends in a rules result.
- The wrapper refuses a run whose faults or time losses pass its ceiling
  (0.5% of the games); such a run is void and is reported, not read.
- A crash, an illegal move or a pattern of time losses stops the run as a
  correctness fault.
- Each arm's time losses are reported.

## Uses (frozen)

- **H1:** D.13 is accepted at four threads.
- **H0:** not accepted. The change is reverted on `d13` and D.13 closes
  `NO_CHANGE`. *Retry trigger:* a many-thread read (eight threads or more),
  or later thread-scaling work.
- **The cap without a decision:** "no gain of about +6 or more shown". D.13
  is held with the change kept on `d13`: not accepted, not merged, not
  `NO_CHANGE`. The next read is the maintainer's to price. It is not read as
  probably fine.
- Nothing is forecast from a partial run.
- RAR-P68's registered one-thread verdict is still owed from a clean read;
  D.13 cannot close before it.

## The command (dry-run 2026-12-01)

```
pwsh -NoProfile -File D:\code\rarog\analysis\artifacts\d13-gate-2026-12-01\run_s141.ps1
```

`run_s141.ps1` (ignored, in `analysis/artifacts/d13-gate-2026-12-01/`),
SHA-256 `faa996dbb45b63bfb73bca454fc84a81e49a64f3c151bc708ad70bd68a62d855`.
It checks both binaries' SHA-256 first; retries a start once a minute, up
to 30 times, only while the harness refuses a busy host before any game,
so a burst from the desktop app cannot end the launch; resumes an
interrupted run with the same seed when run again; and logs the manifest's
exit code, status, time losses, faults, design and placement. `-Smoke`
runs the same shape for 3 pairs into its own directory with its own seed.
It is launched in its own terminal, not from an agent's tool call, and
read from its files, not by polling the terminal.

Its `-DryRun` path passed every guard on 2026-12-01 (manifest
`colosseum_sprt_rar-s141-gate_20261201_015346`): the resolved design reads
`elo0=0 elo1=5 alpha=0.05 beta=0.05 model=normalized`, 10,000 pairs,
both arms `Threads=4` and Hash 64, three slots, the explicit placement list
at four cores a game, both SHA-256 and benches as above. No run directory
was created.

## Mechanism

Each thread of a search trains the pawn and non-pawn correction tables on
the residual between its search score and its static evaluation. Shared,
every thread's residuals reach every other thread's evaluation at once, so
a structure one thread has learnt about is corrected on all four; per
thread, each learnt its own quarter. **Active here:** the tables are read at
every node that evaluates and trained at every node that stores a result
with a usable residual, on every thread; at four threads three of every
four trainings a thread now sees come from the others.

## Interactions

- **The transposition table:** already shared; corrected evaluations stored
  in it now come from tables trained by all threads, so a stored static
  evaluation and a fresh one agree more often across threads.
- **Lazy SMP's diversity:** threads that correct alike may search alike;
  the helpers' staggered root orders and the reduction jitter are
  unchanged.
- **The continuation correction:** stays per thread, so its weight against
  the shared tables shifts toward the shared part at four threads.
- **Races:** a training racing another thread's may be lost, never torn
  (one relaxed 16-bit load and store); at four threads a lost update is
  one of many to the same slot.
- **One thread:** nothing changes (the fingerprint).

## Invariants

- `bench 13` 3,694,298 / EBF 2.324 at one thread on both backends.
- One set of tables per search at any thread count (construct tests; four
  handles at four threads); a new game clears it once; the continuation
  table per thread.
- No allocation, lock or reference count per node (the allocation guard at
  one and four threads).
- Memory: three helpers 37.75 MB lighter (RAR-P68's implementation record).

## Falsifier

The cheapest refutation is this gate's H0: a four-thread effect near −1
nElo or below. RAR-P68's provisional one-thread screen (no gross loss,
−0.49% [−1.03%, +0.05%] on a noisy host) did not fire.

## Exposure

D.13 acts only at `Threads` above 1. Rated play there is CCRL's
four-thread list and any multi-thread use; how large a share of rated games
that is, against the one-thread lists, is unmeasured.

## PRE-REGISTERED PREDICTION (frozen before any game)

+1 to +6 nElo at four threads; H1 within the cap, about 0.35; the cap
undecided, the likeliest outcome; H0, unlikely. Most likely failure: a real
but small gain the cap cannot resolve.

## Result

Read 2026-12-01 from the files, by the agent; the research session read
them first. The run started at 02:16:37 local (`started_utc
2026-12-01 01:16:37Z`) and stopped at the boundary at 04:30:59 local
(`completed_utc 2026-12-01 03:30:59Z`; the launcher's log stamps local
time with a `Z`). Manifest
`tools/results/colosseum_sprt_rar-s141-gate_20261201_021636.manifest.txt`:

```
exit_code:        0 (H1 accepted)
run_status:       completed
scored_games:     2468
completed_pairs:  1234 (2468 paired games)
pentanomial:      10, 244, 617, 343, 20 (recount of games.pgn agrees)
faults:           time: 0-0; other: 0-0; 0 of 12 allowed
time_losses:      d13shared 0, d13base 0
test_design:      SPRT elo0=0 elo1=5 alpha=0.05 beta=0.05 model=normalized
placement:        explicit (2,4,6,8,16,18,20,22,24,26,28,30), one logical CPU per physical core
```

The runner's closing lines (`run_s141.log`):

```
SPRT [0.00, 5.00] completed - H1 accepted: the gain is at least 5.00 normalized Elo
official sample: 2468 games; post-terminal: 4 games
LLR 2.945592 in [-2.944439, 2.944439]
```

- **H1 accepted** at 2,468 games: W/D/L 648/1291/529 for `d13shared`,
  pentanomial `[10, 244, 617, 343, 20]`. The 4 games played past the
  boundary are kept as evidence and excluded from the sample.
- **Validity held:** every game ended in a rules result (Checkmate
  1,177, Threefold 833, InsufficientMaterial 247, FiftyMove 186,
  Stalemate 25), no fault, no time loss by either arm, exit 0, the
  registered placement and design. `results.txt` SHA-256
  `62497eab…`, `games.pgn` `59c31de3…`.
- **Size:** the runner's estimate at the stop, nElo +31.6 ± 13.7 (Elo
  +16.8 ± 7.3), is the estimate of a stopped SPRT. The stopping rule
  biases it high. It is not D.13's size, which this gate does not
  measure: the gate shows a gain of at least about +5 nElo at four
  threads.
- **Reported only, not Elo:** in the games `d13shared` searched 8.59 M
  nodes a second against `d13base`'s 8.50 M, 548,102 nodes a move
  against 542,780, and 19.01 plies deep without mate scores against
  19.11.
- **The prediction** (+1 to +6 nElo; H1 within the cap about 0.35; the
  cap undecided the likeliest) **missed on its likeliest outcome.** The
  gate decided at 2,468 games, well under the about 9,500 the RAR-M10
  table gives at +10. That is evidence of an effect above the
  predicted range, though how far above is not measured, for the
  reason above.

**Use, as frozen:** D.13 is accepted at four threads. It does not close:
RAR-P68's registered one-thread verdict is still owed from a clean read,
and its provisional screen (no gross loss, −0.49% [−1.03%, +0.05%] on a
noisy host) stands as recorded.
