# RAR-S142 — D.14's gate: a thread takes back its soft-stop vote, at four threads, by SPRT `[0,5]` at `3+0.03` — REGISTERED 2026-12-01, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the agent, before any game; the
  parameters and the prediction are the research session's, under the
  maintainer's delegation of 2026-11-30. The agent starts the run at once
  after the smoke; the maintainer, back at about 08:00, decides whether a
  run still open continues.
- Disposition: withdrawn — ended undecided by the maintainer at 2,413 pairs (4,826 games), before the cap, no fault or time loss; neither H0 nor H1 and nothing read as strength; the withdrawal removed (`944dbd1`), D.14 `NO_CHANGE`.
- **Kind:** PLAN D.14's playing-strength gate at four threads, the read the
  card priced "as D.13's was". Evidence layer: games, nElo.
- **What it compares:** `d14vote`, d14's head `737d2ef` built with the
  `vote-withdrawal` feature (a thread that has voted to stop and whose soft
  target is no longer met at a later completed iteration takes its vote
  back while the pool searches), against `d14base`, the same commit built
  without it, which is the source `d4f504a` was cut from in every
  behaviour (the branch compiles away). One thread plays the same (`bench
  13` exact for both), so the gate measures withdrawal alone.
- **The base lacks D.13.** `d14` is cut from `efbd651`, before D.13's
  shared correction tables (`e870ba9`, accepted at four threads by
  RAR-S141 on `d13`). As D.14's card says, the two are read separately,
  each against the same base `efbd651`, so that each four-thread result
  names its cause. How withdrawal and the shared tables interact is
  **unmeasured**, and nothing here measures it.

## Arms (frozen)

Both are PEXT PGO builds by `tools/build_test.ps1` from `737d2ef`, each from
a clean throwaway worktree (sidecar `git_dirty: false`), rustc 1.100.0,
built one after the other with nothing else running:

| Arm | File | Commit | Features | `id name` | Bench | SHA-256 |
| --- | --- | --- | --- | --- | --- | --- |
| `d14vote` | `rarog-d14vote-pext-pgo.exe` | `737d2ef` | `vote-withdrawal` | `dev-20261201-737d2efd` | 3,694,298 | `439e404a02d8aa403c9402f31816aa74f71899f68d7124015690baacbf4e73ab` |
| `d14base` | `rarog-d14base-pext-pgo.exe` | `737d2ef` | none | `dev-20261201-737d2efd` | 3,694,298 | `24339f74f3e3035954cb682f911ccb741759d59653c61d085446dc3c0b07e69a` |

## The gate (frozen)

- **Runner:** Colosseum CLI 0.5.0, the pinned build, through
  `tools/colosseum.ps1 -Mode sprt -Bracket default`, with `--elo1 5` passed
  to the CLI, so the test is `[0,5]`; the dry run reads the resolved bounds
  back. It runs from the `D:\code\rarog` checkout, where the gate binaries
  and the runner live; its `tools/` and `xtask/` equal `737d2ef`'s.
- **Test:** pentanomial, `model=normalized`, α = β = 0.05, LLR bounds
  ±2.944, `[0,5]` nElo: the same shape as RAR-S141 in every condition.
- **Why `[0,5]` and not the default `[0,3]`:** D.14's card priced this
  bracket, "as D.13's was". The research session's prior is **not** large:
  withdrawal changes the stop in about 3% of searches (RAR-R39: 13 of 300
  searches at four threads; 4 of 100 with the built arm). So the gate asks
  whether withdrawal is worth about +5 nElo. A smaller true gain is not
  bankable by it.
- **Against the letter of `docs/rules/gating.md`,** which widens the default
  only for a genuinely large prior: the departure is the research
  session's decision. Inside this cap `[0,5]` decides more than `[0,3]`
  in both directions: by RAR-M10, `[0,3]` reaches H1 within 20,000 games
  only at about +7.4 nElo or more and H0 only near −4.4 or below, against
  about +6 and −1 here. The rule guards against a wide bracket rejecting a
  small gain; here a true +2 drifts toward H0 at about 142,000 games, far
  past the cap, so inside the cap no small gain is rejected. It ends
  undecided and is held.
- **Conditions:** both arms `Threads 4`, `3+0.03`, margin 20 ms, Hash 64,
  three games at a time on the explicit placement list
  `2,4,6,8,16,18,20,22,24,26,28,30` with `--cores-per-game 4` (one logical
  CPU per physical core, RAR-M82), the UHO book in random order, no
  adjudication.
- **Cap: 10,000 pairs** (20,000 games).
- **Seed** 2026120143, `tools/results/rar-s142-gate`. The smoke beside it
  uses seed 2026120144 and `tools/results/rar-s142-smoke`; neither seed
  occurs in an earlier registration or run directory (checked 2026-12-01).
- Bounds, cap, book and adjudication never change after a game is seen.

## Games to a decision (RAR-M10, fitted at one thread; a rough guide here)

Drift a game ≈ 8.3e-6 × 5 × (true nElo − 2.5), as in RAR-S141:

| True nElo | Games to the decision |
| --- | --- |
| +10 | about 9,500 to H1 |
| +8 | about 12,900 to H1 |
| +6 | about 20,300 to H1 |
| +5 | about 28,400 to H1 |
| +3 | about 142,000 to H1 |
| +1 | about 47,300 to H0 |
| 0 | about 28,400 to H0 |
| −1 | about 20,300 to H0 |
| −2 | about 15,800 to H0 |

**Inside the cap the gate resolves H1 only for a true gain of about +6 or
more, and H0 only for a true effect near −1 or below.** Across the
prediction's range (−1 to +3) it most likely reaches the cap undecided.
RAR-S141 played about 1,100 games an hour in this shape, so the cap is
about 18 hours.

## Validity (frozen)

- Every game ends in a rules result.
- The wrapper refuses a run whose faults or time losses pass its ceiling
  (0.5% of the games); such a run is void and is reported, not read.
- A crash, an illegal move or a pattern of time losses stops the run as a
  correctness fault.
- Each arm's time losses are reported.

## Uses (frozen)

- **H1:** D.14 is accepted at four threads. A following engine commit
  makes withdrawal unconditional (the feature removed, `bench 13` exact at
  one thread), and the ARM ordering check stays owed before a release.
- **H0:** not accepted. `d4f504a` is reverted on `d14` and D.14 closes
  `NO_CHANGE`. *Retry trigger:* a read at eight threads or more, or a
  change to the soft-stop factors.
- **The cap without a decision:** "no gain of about +6 or more shown". D.14
  is held behind the feature, off by default: not accepted, not
  `NO_CHANGE`. The next read is the maintainer's to price. It is not read
  as probably fine.
- Nothing is forecast from a partial run.

## The command (dry-run 2026-12-01)

```
pwsh -NoProfile -File D:\code\rarog\analysis\artifacts\d14-gate-2026-12-01\run_s142.ps1
```

`run_s142.ps1` (ignored, in `analysis/artifacts/d14-gate-2026-12-01/`),
SHA-256 `e687655023ef7c0c62117ed757bd942e37c93fe5210959056e1616f26fafc454`.
It is RAR-S141's launcher with this record's arms, labels, seeds and
directories. It checks both binaries' SHA-256 first; retries a start once a
minute, up to 30 times, only while the harness refuses a busy host before
any game; resumes an interrupted run with the same seed when run again; and
logs the manifest's exit code, status, time losses, faults, design and
placement. `-Smoke` runs the same shape for 3 pairs into its own directory
with its own seed. It is launched in its own terminal, not from an agent's
tool call, and read from its files, not by polling the terminal.

Its `-DryRun` path passed every guard on 2026-12-01 (manifest
`colosseum_sprt_rar-s142-gate_20261201_044005`): host idle, the pinned
runner, both benches 3,694,298, equal flavor and compiler; the resolved
design reads `elo0=0 elo1=5 alpha=0.05 beta=0.05 model=normalized`,
10,000 pairs, both arms `Threads=4` and Hash 64, three slots, the
explicit placement list at four cores a game, seed 2026120143, both
SHA-256 as above. No run directory was created. The two arms share an
`id name` (one commit); the sidecars and the SHA-256 tell them apart.

## Mechanism

Rarog's soft stop at more than one thread is a vote: a thread whose soft
target is met at a completed iteration votes, and the pool stops when a
strict majority has voted. Without the feature a vote is kept to the end of
the search. With it, a thread that voted and whose soft target is no longer
met at a later completed iteration (its factors moved: the best move
changed, the score fell, the node share dropped) takes the vote back, and
may vote again later. **Active here:** at four threads the strict majority
is three votes; in about 3% of searches a vote is taken back before the
pool stops (RAR-R39's screen, 4.33%; the built arm, 4 of 100), and in
those searches the pool searches on past the point it would have stopped.

## Interactions

- **The clock:** the time a search keeps by a withdrawn vote is time later
  moves do not get; the soft-stop factors and the hard limit are
  unchanged, so a search with a withdrawn vote still stops at the hard
  limit.
- **The threshold:** Rarog's strict majority is kept (RAR-R04: exempting
  two threads cost −15.85 Elo); the donor's 65% is not taken.
- **D.13's shared correction tables:** absent from both arms; the
  interaction is unmeasured (above).
- **Memory ordering:** with the feature the vote is published and read with
  `AcqRel` and a withdrawal published with `Release`. x86 hides an ordering
  bug; the ARM host's check is owed and is not part of this gate.
- **One thread:** nothing changes (the fingerprint; a single thread's vote
  stops the pool at once).

## Invariants

- `bench 13` 3,694,298 / EBF 2.324 at one thread with the feature off and
  on, on both backends (D.14's implementation record).
- A thread holds at most one vote; a withdrawn vote leaves the count; a
  stopped pool keeps its votes; without the feature a vote is never taken
  back (unit tests on `d4f504a`).

## Falsifier

The cheapest refutation is this gate's H0: a four-thread effect near −1
nElo or below.

## Exposure

D.14 acts only at `Threads` above 1. Rated play there is CCRL's four-thread
list and any multi-thread use; how large a share of rated games that is,
against the one-thread lists, is unmeasured.

## PRE-REGISTERED PREDICTION (frozen before any game)

The research session's: −1 to +3 nElo at four threads; H1 inside the cap
about 0.1; the cap undecided the likeliest outcome; H0 about 0.15. Most
likely failure: an effect too small for the cap.

## Result

**Ended undecided on 2026-12-01 by the maintainer, before the cap: neither
H0 nor H1.** Nothing is read from the partial run as strength: no
estimate and no forecast.

- **Started** 2026-12-01 at 04:43:53 local (`started_utc 2026-12-01
  03:43:53Z`, manifest
  `colosseum_sprt_rar-s142-gate_20261201_044352`), on the first attempt,
  after the 3-pair smoke (6 games, no fault, no time loss).
- **Interrupted** 2026-12-01 at about 08:53 local on the maintainer's
  instruction ("stop now"), by one Ctrl-C in its terminal. The runner
  let the games in flight finish and exited; no runner or engine
  process was left. The checkpoint (`checkpoint.json`, written 08:53:21)
  holds **2,251 committed pairs, 4,502 games**; `games.jsonl` and
  `games.pgn` hold 4,506 games, every one with a normal termination.
  The manifest has no `exit_code` or `run_status` line, because the
  launcher was stopped with the runner.
- **Resumed** by the maintainer with the same launcher and seed: a dry
  run at 08:55 local, then the run at 09:11 local (manifest
  `colosseum_sprt_rar-s142-gate_20261201_091145`). The launcher's log
  (`run_s142.log`, local time stamped with a `Z`):

  ```
  2026-12-01 09:11:41Z rar-s142-gate: attempt 1 (resuming)
  resuming: 4506 of 20000 games complete, 15494 to play
  ```

- **Stopped** by the maintainer at about 09:29 local, and ended there
  (maintainer decision 2026-12-01, below). The last checkpoint
  (`checkpoint.json`, written 09:29:26):

  ```
  "official_pairs":2413,"post_terminal_pairs":0
  "faults":{"engine_a":0,"engine_b":0,"infrastructure":0,"time_losses_a":0,"time_losses_b":0}
  "journal":{...,"records":4826,...}
  ```

  **2,413 committed pairs, 4,826 games**, no fault, no time loss;
  `games.jsonl` and `games.pgn` hold 4,828 games, every one with a
  normal termination, the last two after the checkpoint. The last
  progress line in the log reads `faults time: 0-0; other: 0-0; 0 of
  24 allowed`. The manifest has no `exit_code` or `run_status` line,
  because the launcher was stopped with the runner. No runner or
  engine process was left (checked 2026-12-01).
- **The maintainer's decision, 2026-12-01:** the run is ended, not
  resumed, and the withdrawal code is removed. Rarog's strict-majority
  vote is the working, measured system. Withdrawal tested another
  approach with a small prior (the stop changes in about 3% of
  searches, RAR-R39), and this gate could show only a gain of about
  +6 nElo or more. This ends the run before any frozen use applies.
  The cap-undecided use, which would have kept the code behind the
  feature, never fired, because the cap was not reached.
- **What follows:** `d4f504a` is reverted (`944dbd1`, engine inputs
  equal to `efbd651`'s, `bench 13` 3,694,298 on both backends), and
  D.14 closes `NO_CHANGE`. The ARM ordering check is no longer owed.
  *Retry trigger:* a read at eight threads or more, where the vote
  thresholds also differ, or a change to the soft-stop factors.
