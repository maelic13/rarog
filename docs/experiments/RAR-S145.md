# RAR-S145 — E.4.4.4: the margin block on the port, one rule 7c run over PROCESS's 69 score-unit coordinates, `LazyMargin` among them, after rule 8's curvature sweep

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-04, before the tune build exists
  and before any reading. The wire read, the sweep and a smoke are the
  agent's, at zero games (the smoke plays 120 games read for faults
  only); the tune is the maintainer's.
- Disposition: open — the sweep opened the tune (2026-12-04); the block handed to the maintainer, no game played.
- **Kind:** PLAN E.4.4.4's one tune (maintainer decision 2026-12-04), the
  fit of the rebuilt evaluation's consumers before the unit's gate (rule
  7b): PROCESS, *Evaluation change under a fitted search*, step 4, by rule
  7c. It accepts nothing; theta is gated with the unit at E.4.4.5.
- **Why a fit:** the kernel's margins were fitted on Rarog's own
  evaluation (D.7.6, D.7.11), which E.4.4.2 deleted. RAR-E24's block read
  +19.3 ± 9.3 Elo over untuned margins after one evaluation family
  changed; here the evaluation changed whole, and under the donor's
  evaluation the kernel's rules fire on other populations (futility on
  7.0% of asks against 20.1%, the table's estimate on 54.5% against
  19.4%; RAR-O13's probes, one position). The unfitted unit read +79.4 ±
  10.3 over 2.8.0 (RAR-E77), which cleared it for this fit.
- **Rule 2:** search and evaluation coordinates never share a tune,
  `LazyMargin`, the evaluation's lazy threshold that the search sets,
  excepted (PROCESS). The evaluation's scale (684/1024) is not in the
  surface: multiplying the evaluation divides these coordinates, so it is
  the block's gauge. The family scales are E.9.4's.

## Prerequisite: `LazyMargin`'s range

`LazyMargin` is 1400 since E.4.4.2 (the donor's lazy threshold, in its
units) and its tune option was declared `100..=2000`, so the sweep's
1.5x and 2x points and the block's range could not reach above 2000. An
engine commit before this registration widens the declared range to
`100..=2800`, twice the seed, as the kernel's seeds' ranges reach
(`compact/tune.rs`, half to twice the seed). Only the `tune` build
declares or clamps the option; the default build is unchanged and its
`bench 13` must read 4,391,755.

## Binary

`./tools/build_test.ps1 -Suffix e444block -Tune` from a clean tree at
this registration's commit: `rarog-e444block-tune.exe`, pext without PGO,
`tune`. Its `bench 13` at its defaults must read **4,391,755**, and its
`uci` listing must hold the 69 names below with their defaults; its
SHA-256 and listing are recorded before any reading. The wire read, the
sweep, the smoke and the tune all use this one file.

## Surface (fixed by PROCESS, step 4)

The 68 kernel options PROCESS names, from `KWrapRawBase` to
`KWindowStable16`, and `LazyMargin`: **69 coordinates**. Out, as PROCESS
says: the fractions toward beta, plies, depths, counts, history units,
the SEE thresholds and exchange values, `KRfpMin16` and `KNmpMin16`.
Seeds are the binary's defaults (the port's kernel as RAR-E77 played it);
ranges are the binary's declared ones, half to twice each seed by the
kernel's rule, and `LazyMargin` `[700, 2800]` by the same rule; the step
is a sixteenth of the range, as D.7.6's surface. The config,
`tools/spsa_configs/config_e444block.json`, `fixed_e444block.json` (Hash
64, Threads 1, MultiPV 1) and `colosseum/e444block.*.toml` from
`spsa_config_to_colosseum.py e444block --rule7c --ceiling 6000` are
committed with the wire read and the sweep, before any game. The surface
is not cut by activation: PROCESS keeps it the same for every unit so
that its movement reads how far the evaluation's shape moved.

**Wire read (frozen, before the sweep):** for each coordinate, `bench 13`
at its seed plus and minus its perturbation (two steps, or the room it
has). An option the binary does not list, or refuses, stops everything
until fixed. A coordinate whose two readings both equal 4,391,755 is
named as inactive on the bench and stays in the surface.

## Curvature sweep (frozen; PLAN rule 8)

Zero games, on the same binary, before the tune. Evidence path
`analysis/e444_sweep_2026-12-04.md`, raw results under
`local/tools/results/e444-sweep-2026-12-04/`, driver
`local/analysis/artifacts/e444-2026-12-04/sweep.py` (D.7.6's, with these
coordinates and two guards: the defaults' `bench 13` and every point
inside its option's range).

- **Coordinates (five, one a mechanism):** `LazyMargin` (1400, the
  evaluation's own threshold, required by the step); `KRfpSquare16`
  (8812, reverse futility), `KFpLinear16` (420, move-loop futility) and
  `KSingularPerPly1024` (419, the singular margin), the three D.7.6
  swept, so their shapes can be read beside D.7.6's on Rarog's
  evaluation; `KProbcutMargin` (99, ProbCut's plain score margin). Each
  is compared with, or multiplies, a score, so each moves with the
  evaluation's scale.
- **Points:** 0.5x, 0.75x, 1x, 1.5x and 2x the seed, rounded by the
  driver's `round` (half to even): `LazyMargin` 700, 1050, 1400, 2100,
  2800; `KRfpSquare16` 4406, 6609, 8812, 13218, 17624; `KFpLinear16` 210,
  315, 420, 630, 840; `KSingularPerPly1024` 210, 314, 419, 628, 838;
  `KProbcutMargin` 50, 74, 99, 148, 198. At each, `bench 13` and WAC
  solved at 100,000 nodes (`local/tools/diag/fixed_budget_probe.py nodes
  100000 src/wac.epd`).
- **Floor, read before any point:** WAC at the seed and one unit either
  side on each of the five, eleven readings; the floor is their range.
- **Classification on WAC, per coordinate:** *flat* when the five
  points' range is within the floor; otherwise *curved* when the maximum
  occurs only at interior points; otherwise *monotone*. `bench 13` is
  reported and does not classify.
- **Rule:** any curved coordinate opens the tune. Flat or monotone on all
  five skips it, and the unit goes to its gate on its seeds, which needs
  the maintainer to waive rule 2's fit for this unit: the agent stops and
  asks.

## The smoke, in place of a pilot

PROCESS's SPSA step 5 asks a sensitivity pilot of a nontrivial surface,
to choose and re-audit coordinates. This surface is fixed by PROCESS and
no pilot reading can change it, so the pilot's one remaining use, the
run proved end to end, is taken by a smoke: 4 iterations of 30 games on
`e444block` converted for a ceiling of 4 (`-Ceiling 4 -AllowShortRun
-FirstCheckpoint 4 -Window 4`), seed 7, in
`local/analysis/artifacts/e444-2026-12-04/smoke-block`, read for its exit,
faults, refused options and clamped first arms only; its scores and
centres are not read.

## Run (frozen)

- **Rule 7c's shape:** Colosseum `spsa`, 30 games an iteration on 15
  slots, `3+0.03`, Hash 64, one thread, the UHO book, no adjudication;
  the perturbation two steps, graded by room; `r_end` 0.00155;
  checkpoints at 2,000 and every 1,000, read by `tools/spsa_read.py`.
- **Ceiling 6,000 iterations (180,000 games), argued:** PROCESS reads the
  block at 2,000 iterations, written for one family's change. Here the
  evaluation changed whole, so the margins' optimum can have moved
  further, and a cap at 2,000 would stop a still-live run with its gain
  uncollected. Rule 7c's quiet test stops the run at 2,000 when the
  gradients are gone, so the higher ceiling costs hours only while a
  gradient persists. About 11 hours to the first checkpoint and 31 to
  the ceiling at RAR-S128's rate (5,734 games an hour on 14 slots).
- **Seed** 2026120418, directory `local/tools/results/rar-s145-block`,
  the driver `local/analysis/artifacts/e444-2026-12-04/run_s145.ps1`
  (the binary's SHA-256 checked; a start refused for a busy host retried
  once a minute; no fixed fault limit, PROCESS step 11).
- **The test at each checkpoint:** each coordinate's z over the last
  1,000 iterations; live when any |z| passes the familywise 5% line for
  69 coordinates or `Σ z² − n ≥ 2·√(2n)`; otherwise quiet. Quiet stops
  the tune and theta is that checkpoint's rounded centres; live runs
  1,000 more. A centre within one perturbation of a bound with its z
  outward past the familywise line stops for a new registration of that
  range. Faults stop for the maintainer.
- **Each read records** every z, the tune's own gain read, the stop's
  floor in Elo and a frozen forecast for the next 2,000 iterations.
- **Use:** theta, after `tools/spsa_theta_audit.py`, is baked into the
  candidate E.4.4.5 gates against 2.8.0: the unit with its fitted
  margins, one gate (rule 3). This run accepts nothing.

## PRE-REGISTERED PREDICTION (frozen 2026-12-04, before any reading)

- *Wire read:* at least 64 of the 69 move the bench (0.8).
- *Sweep:* the floor 3 to 8 WAC solves (0.7); at least one coordinate
  curved (0.8); at least three curved (0.4); `LazyMargin` not curved
  (0.65); `KRfpSquare16` and `KFpLinear16` monotone again, as on Rarog's
  evaluation in D.7.6 (0.5).
- *Tune:* live at the 2,000 checkpoint (0.7); stopped by 4,000 (0.6);
  the tune's own gain read at its stop **+8 Elo, 80% band [0, +20]**
  over the seeds, PLAN's planning prior of 0 to +20 frozen here. Most
  likely failure: a quiet read at 2,000 whose floor is near 10 Elo, as
  the 82-coordinate blocks' was, so a real gain below it goes uncollected
  until E.10.
- Not Elo: WAC and bench nodes explain and screen; the gate at E.4.4.5
  measures.

## Readings and amendments (2026-12-04, before any game of the tune)

- **The binary:** `tools/test_engines/rarog-e444block-tune.exe`, built
  from a clean tree at `b4e1924`, `id name Rarog dev-20261204-b4e19246`,
  SHA-256 `D13F7B3D8C64D79957154D41B8DD7E0369F7C49CF50FB0B77124B728E6C16A0C`,
  `bench 13` 4,391,755; its listing holds the 69 names. `2a4d71d`, after
  the build, renames the evaluation's conversion and comments only
  (`to_search_units`), so the binary is the head's behaviour.
- **The surface files** (`902418d`): `config_e444block.json` (69
  coordinates, seeds and ranges from the listing, `LazyMargin`
  `[700, 2800]`), `fixed_e444block.json`, and the rule 7c conversion at
  6,000, which names no coordinate short of two steps of room; its
  `--check` passes. PROCESS step 8's `tools/audit_spsa_coverage.ps1` left
  the tree at D.18's prune (`e81a366`, 2026-12-03); what it checked, the
  surface against the binary, is the listing guard of `block.py` and the
  converter's `--check`.
- **Wire read:** 69 of 69 move the bench; none inactive
  (`analysis/e444_sweep_2026-12-04.md`).
- **Sweep:** floor 5; `LazyMargin` and `KSingularPerPly1024` curved,
  `KRfpSquare16`, `KFpLinear16` and `KProbcutMargin` monotone. **A curved
  coordinate opens the tune.** Full table and calibration:
  `analysis/e444_sweep_2026-12-04.md`.
- **Smoke** (`local/analysis/artifacts/e444-2026-12-04/smoke-block`, seed
  7, exit 0): 4 of 4 iterations, 120 games, faults `time: 0-0; other:
  0-0`, `clamped none`, every option accepted. Its rate, 4,717 games an
  hour on 15 slots, restates the hours: **about 12.7 hours to the 2,000
  checkpoint**, 6.4 for each 1,000 after, 38 to the ceiling.
- **Found, not predicted: the runaway trees.** At plus or minus two
  steps, 17 of the 69 coordinates send the fixed-depth `bench 13` past
  120 seconds, every case on bench position 15 (D.19's stalled pawn
  ending, F.6) or 39, both decided. In play the clock bounds every
  search; the smoke lost no game on time. PLAN's direction for that tail
  stands (E.8 reads its cost in results first), so it does not hold the
  tune. **Amendment to the use, before any game:** after the theta
  audit, each coordinate that moved a full step is read on positions 15
  and 39 at depth 13 with theta against the seeds, and one whose move
  lowers either by an order of magnitude is reported as possibly fitted
  around the tail. That reading changes no theta (PROCESS step 9).
- **The evaluation's conversion is kept** (maintainer decision
  2026-12-04): the tune runs with 684/1024 fixed, as registered.

## Handed to the maintainer (2026-12-04)

The driver `local/analysis/artifacts/e444-2026-12-04/run_s145.ps1`
(`-Run tune`, the default) checks the binary's SHA-256, passes no fixed
fault limit and retries a start refused for a busy host once a minute. Its
`-DryRun` passed: the runner pinned (colosseum-cli 0.5.0, `81EA6CBA…`),
the fingerprint as registered, the surface verified at 69 coordinates for
the 6,000 ceiling, the resolved configuration the policy's in every
checked field, `3+0.03`, 15 slots, no adjudication, seed 2026120418. It
plays to the 2,000 checkpoint and stops there for the read
(`tools/spsa_read.py`); the same command resumes it.

`pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e444-2026-12-04\run_s145.ps1`
