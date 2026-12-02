# RAR-S143 — D.23.1's gate: the pawn history shared between a search's threads, at four threads, by SPRT `[0,5]` at `3+0.03` — REGISTERED 2026-12-03, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-03 by the agent, before any game,
  under the maintainer's delegation of 2026-12-02 (work through the night,
  long commands allowed). The agent starts the run after the smoke; the
  maintainer decides in the morning whether a run still open continues.
- Disposition: open — registered before any game.
- **Kind:** PLAN D.23.1's playing-strength gate at four threads, the read
  its card priced "as RAR-S141's". Evidence layer: games, nElo.
- **What it compares:** `d231shared`, the pawn history shared by one
  search's threads (`1b1ed90`), against `d231base`, the commit it was made
  on (`d241ff3`, whose engine inputs equal `master`'s at `60b37dd`, D.13's
  shared correction tables included). One thread plays the same (`bench
  13` exact), so the gate measures the sharing alone.
- **One-thread speed:** RAR-P73's verdict, READ: **pass** at step 1, +0.50% (+0.21% .. +0.78%), median run spread 0.51% (2026-12-02; possibly code layout).

## Arms (frozen)

Both are PEXT PGO builds by `tools/build_test.ps1`, each from a clean
throwaway worktree at its commit (sidecar `git_dirty: false`), rustc
1.100.0, built one after the other with no other engine work running:

| Arm | File | Commit | `id name` | Bench | SHA-256 |
| --- | --- | --- | --- | --- | --- |
| `d231shared` | `rarog-d231shared-pext-pgo.exe` | `1b1ed90` | `dev-20261202-1b1ed906` | 3,694,298 | `a83f7aabc74280b6549e3317a54c0bcce5513912989e75887e0cc8fd51851b41` |
| `d231base` | `rarog-d231base-pext-pgo.exe` | `d241ff3` | `dev-20261202-d241ff33` | 3,694,298 | `65513c98f82d8465f0d4bab20c189a76bf3de16dc52900e6051bbd21599d8804` |

## The gate (frozen)

- **Runner:** Colosseum CLI 0.5.0, the pinned build, through
  `tools/colosseum.ps1 -Mode sprt -Bracket default`, with `--elo1 5` passed
  to the CLI, so the test is `[0,5]`; the dry run reads the resolved bounds
  back.
- **Test:** pentanomial, `model=normalized`, α = β = 0.05, LLR bounds
  ±2.944, `[0,5]` nElo: RAR-S141's shape in every condition, as PLAN
  D.23.1 froze on 2026-12-02. The prior is not large (below), so `[0,5]`
  asks whether the sharing is worth about +5 nElo, and a smaller true gain
  is not bankable by it; inside this cap `[0,5]` decides more than `[0,3]`
  in both directions (RAR-S142's computation from RAR-M10).
- **Conditions:** both arms `Threads 4`, `3+0.03`, margin 20 ms, Hash 64,
  three games at a time on the explicit placement list
  `2,4,6,8,16,18,20,22,24,26,28,30` with `--cores-per-game 4` (one logical
  CPU per physical core, RAR-M82), the UHO book in random order, no
  adjudication.
- **Cap: 10,000 pairs** (20,000 games).
- **Seed** 2026120341, `tools/results/rar-s143-gate`. The smoke beside it
  uses seed 2026120342 and `tools/results/rar-s143-smoke`; neither seed
  occurs in an earlier registration or run directory (checked 2026-12-02).
- Bounds, cap, book and adjudication never change after a game is seen.

## Games to a decision (RAR-M10, fitted at one thread; a rough guide here)

As RAR-S141's table: inside the cap the gate resolves H1 only for a true
gain of about +6 or more, and H0 only for a true effect near −1 or below.
Three slots play about 1,000 games an hour at four threads, so the cap is
about 20 hours.

## Validity (frozen)

- Every game ends in a rules result.
- The wrapper refuses a run whose faults or time losses pass its ceiling
  (0.5% of the games); such a run is void and is reported, not read.
- A crash, an illegal move or a pattern of time losses stops the run as a
  correctness fault.
- Each arm's time losses are reported.

## Exposure

D.23.1 acts only at `Threads` above 1, as D.13. How large a share of rated
games that is, against the one-thread lists, is unmeasured.

## PRE-REGISTERED PREDICTION (frozen before any game)

+0 to +5 nElo at four threads, centre +2: the pawn history is read 4.4
times a node but written 0.16 (RAR-P72), and one structure's quiet-move
history is a weaker signal than its evaluation residual, which D.13 shared
for a gain past +5. H1 within the cap, about 0.2; the cap undecided, the
likeliest outcome (about 0.6); H0, about 0.2. Most likely failure: a real
but small gain the cap cannot resolve.

## Uses (frozen)

- **H1:** D.23.1 is accepted at four threads and closes `DONE` with
  RAR-P73's pass; D.23.2 may start.
- **H0:** not accepted. The change is reverted on `d17` and D.23.1 closes
  `NO_CHANGE`. *Retry trigger:* a read at eight threads or more, or the
  table sized by the thread count (Stockfish's form), registered as a new
  experiment. D.23.2 may still start: it is a separate candidate.
- **The cap without a decision:** "no gain of about +6 or more shown".
  D.23.1 is held with the change kept on `d17`: not accepted, not merged,
  not `NO_CHANGE`; the next read is the maintainer's to price. It is not
  read as probably fine.
- Nothing is forecast from a partial run, and the maintainer may end the
  run early; an early end is withdrawn, not read.

## The command

```
pwsh -NoProfile -File D:\code\rarog\analysis\artifacts\d231\run_s143.ps1
```

`run_s143.ps1` (ignored, in `analysis/artifacts/d231/`), SHA-256
`53d1a3f9d5f1c8a2db1b3014addb7a4ea3237105b4bcbc36d4fd4e2b0f759d93`, RAR-S141's launcher with this gate's arms, names and seeds: it
checks both binaries' SHA-256 first; retries a start once a minute, up to
30 times, only while the harness refuses a busy host before any game;
resumes an interrupted run with the same seed when run again; and logs the
manifest's exit code, status, time losses, faults, design and placement.
`-Smoke` runs the same shape for 3 pairs into its own directory with its
own seed.

Its `-DryRun` path passed every guard on 2026-12-03 (manifest
`colosseum_sprt_rar-s143-gate_20261203_000944`): the host idle, the pinned
runner, both benches 3,694,298, both arms PEXT PGO from rustc 1.100.0; the
resolved design reads `elo0=0 elo1=5 alpha=0.05 beta=0.05 model=normalized`,
10,000 pairs, both arms `Threads=4` and Hash 64, three slots, the explicit
placement list at four cores a game. No run directory was created.
