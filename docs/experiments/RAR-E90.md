# RAR-E90 — The evaluation's constants fitted by games: one rule 7c tune of 58 coordinates at the head, then theta's gate against the seeds — REGISTERED 2026-12-22

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-22 by the agent (PLAN E.9.5), before
  the tune build and before any reading. The agent prepares the tune and
  its reads; the tune and every match are the maintainer's runs.
- **Baseline:** the head, engine source as at `50b06e2`: the seeds'
  evaluation (Stockfish 11's values) under the search E.17 fitted, `bench
  13` 1,951,663. RAR-E84's fits and RAR-E89's block landed nothing, so the
  tune starts from the seeds.
- **Binary:** `python tools/build_test.py e95fit --tune` from a clean tree
  at this registration's commit: `tools/test_engines/rarog-e95fit-tune.exe`,
  pext without PGO. Its `bench 13` at its defaults must read **1,951,663**
  and its listing must hold the 58 names below with the defaults and ranges
  RAR-E87 recorded. Its SHA-256 is recorded before any reading; every read
  below, the tune and the gate use this one file.
- **Runner:** Colosseum CLI 0.7.0 (`v0.7.0`, `cab6d10`), pinned 2026-12-22,
  through `tools/colosseum.py`. It is the first tune here on this release.
- Disposition: open — registered 2026-12-22, before the tune build and any reading.
- **Research question:** do the evaluation's own constants, set by games in
  another search at longer controls, sit off their optimum under this
  search by enough for one tune to collect it and a gate to bank it?
- **Hypothesis and competitors:** the card's
  (`analysis/e95_eval_tune_surface_2026-12-21.md`). H1: some constants (the
  king danger's level, the tempo, the lazy gate, the halves' balance) are
  misfit and one tune collects a few Elo. H2: the values are near enough
  that the tune reads quiet and its gate reads H0. H3: what a tune finds is
  the search's margins seen from the other side, which E.10 would collect.
- **Interacting mechanisms:** the search's 65 evaluation-coupled margins
  meet every static evaluation and are held at the head's values here
  (PLAN rule 2: no search coordinate in an evaluation tune); E.10 refits
  them afterwards. The lazy gate changes the cost of a node, which the
  clock prices.

## What was read before this registration

Zero games; none of it is Elo.

- **RAR-E87** (2026-12-21, on `rarog-e95sweep-tune.exe`, `b4e3bfa`): all 58
  coordinates move `bench 13` at two steps either side and none runs away;
  of the sweep's five the mobility scale reads curved by one solve past a
  floor of 8, the other four monotone. By its frozen rule the preparation
  opened; the instrument says nothing of a gain. The engine's source has
  changed once since, the removal of an unused feature with production's
  instructions identical (`1ce51f9`), so the sweep is not repeated and the
  wire is.
- **The piece values are the evaluation's alone.** The search counts
  material by the board's exchange values (`src/board/material.rs`), which
  no option moves; the evaluation's material and phase come from its own
  piece values throughout (`src/eval/classical/material.rs`). The eight
  piece-value coordinates therefore move no search constant.
- **Static fits do not reach play** (RAR-E84, RAR-E88, RAR-E89): the
  evaluation fitted on results lost at every length, and its margins
  refitted returned nothing measurable. A tune by games is the method that
  set the seeds.

## Surface (frozen): 58 coordinates

The card's table whole. Seeds are the tune binary's defaults, which are
the head's values; ranges its declared ones, half to twice the seed; the
step a sixteenth of the range and at least 1 (RAR-S145's rule). **One range
is narrowed:** `EvEndgameLimit` ends at 7,628 for 7,830, so that it cannot
meet `EvMidgameLimit`'s least value, 7,629; the engine refuses the two
crossed. The material scale and the initiative's scale are no coordinates
(the card: the common scale and a repeat). Every search option stays at
its default. Group `e95fit`; Hash 64, Threads 1, MultiPV 1.

<!-- surface -->
- `EvKingAttackWeight0`, `EvKingAttackWeight1`, `EvKingAttackWeight2`,
  `EvKingAttackWeight3`; `EvSafeCheck0`, `EvSafeCheck1`, `EvSafeCheck2`,
  `EvSafeCheck3`; `EvDangerWeakRing`, `EvDangerUnsafeChecks`,
  `EvDangerBlockers`, `EvDangerKingAttacks`, `EvDangerNoQueen`,
  `EvDangerKnightDefender`, `EvDangerConstant`, `EvDangerThreshold`,
  `EvDangerMapMgDiv`, `EvDangerMapEgDiv`.
- `EvComplexity0`, `EvComplexity1`, `EvComplexity2`, `EvComplexity3`,
  `EvComplexity4`, `EvComplexity5`, `EvComplexity6`, `EvComplexity7`,
  `EvInitiativeMgOffset`.
- `EvOppositeBishopsScale`, `EvScaleBase`, `EvPawnlessScale1`.
- `EvTempo`, `EvLazyThreshold`, `EvSpaceThreshold`, `EvMidgameLimit`,
  `EvEndgameLimit`.
- `EvPawnConnectedSupport`, `EvPassedWeightOffset`, `EvPassedTheirKingMul`.
- `EvPieceValueMg1`, `EvPieceValueMg2`, `EvPieceValueMg3`,
  `EvPieceValueMg4`, `EvPieceValueEg1`, `EvPieceValueEg2`,
  `EvPieceValueEg3`, `EvPieceValueEg4`.
- `EvFamilyScale1`, `EvFamilyScale2`, `EvFamilyScale3`, `EvFamilyScale4`,
  `EvFamilyScale5`, `EvFamilyScale6`, `EvFamilyScale7`, `EvFamilyScale8`,
  `EvFamilyScale9`, `EvFamilyScale10`, `EvFamilyScale11`.
- `EvEndgameHalfScale`.
<!-- /surface -->

## Before any game (frozen)

1. **The wire:** `bench 13` at each seed plus and minus its perturbation
   (two steps, or the room it has), a fresh process each, 120 seconds at
   most. An option the binary does not list or refuses stops everything. A
   coordinate neither of whose readings moves the bench leaves the surface
   and is named (RAR-E87's rule). A reading past 120 seconds is a runaway,
   named, and RAR-R45's growth read is run at that setting before the
   smoke.
2. **The files:** `tools/spsa_configs/config_e95fit.json` and
   `fixed_e95fit.json`; `python tools/spsa_surface.py e95fit --ceiling
   6000` for the runner's tune file, the coordinates without two steps of
   room named; then the tune's own command with `--dry-run`.
3. **The smoke:** 4 iterations of 30 games on the surface at a ceiling of
   4 (`--other-shape`, read once at 4 over 4), seed 7, on an idle host,
   read for its exit, faults, refused options and clamped first arms. Its
   journal is also read by RAR-E89's audit script, because no tune here has
   run on CLI 0.7.0: whole iterations of 30, each pair one opening with the
   colours swapped, each iteration's arms on the centres the runner's
   overlap prescribes. A time loss, a fault or a journal that does not
   read so stops the hand-over until explained.

## The run (frozen)

- **Rule 7c's shape, unchanged:** `tools/colosseum.py spsa`, 30 games an
  iteration on 15 slots at the runner's default overlap, `3+0.03`, Hash
  64, one thread, the UHO book, no adjudication, no tables; perturbation
  two steps, graded by room; `r_end` 0.00155; checkpoints at 2,000 and
  every 1,000, read by `tools/spsa_read.py`; ceiling **6,000 iterations
  (180,000 games)**.
- **Seed** 2026122201; directory `local/tools/results/rar-e90-fit`; the
  driver `local/analysis/artifacts/e95-tune-2026-12-22/run_e90.py` (the
  binary's SHA-256 checked, a start refused for a busy host retried once a
  minute, no fixed fault limit).
- **The test at each checkpoint:** rule 7c's, at the familywise 5% line
  for the surface's final count. Quiet stops the tune, and theta is that
  checkpoint's rounded centres. A centre within one perturbation of a
  bound with its z outward past the line stops for a new registration of
  that range. Faults stop for the maintainer. The maintainer may stop at
  any checkpoint.
- **Cost:** about 11 hours to the first checkpoint at the rate RAR-E89's
  tune played (5,400 to 5,500 games an hour), 5.5 hours for each further
  thousand iterations, 33 at the ceiling.

## How theta is gated (frozen; the drivers are written at the stop)

1. **Audit** (`tools/spsa_theta_audit.py`), each full-step mover given a
   line.
2. **The explosion read** of the tune binary under theta on RAR-R45's 280
   positions by RAR-E84's rule, before any gate game (PLAN, *Standing
   contracts*). A finding goes to the maintainer before the gate.
3. **The gate** (PROCESS, *SPSA go/no-go procedure*, step 9): theta against
   the seeds on the tune binary at `3+0.03`, seed 2026122202,
   `local/tools/results/rar-e90-gate`. Where the tune's own read of its
   gain at the stop is +10 Elo or more, a fixed **6,000 games**, passing
   when the 95% interval excludes zero. Otherwise SPRT `[0,3]` nElo,
   normalized pentanomial GSPRT, α = β = 0.05, cap **40,000 pairs**
   (RAR-S146's, about 15 hours at the cap); the cap reads as H0. The tune's
   read chooses the instrument before any gate game. Both sides are one
   file, so the report's ratio of their speeds is theta's own doing; it is
   quoted with the result.
4. **The longer control:** 2,000 games of theta against the seeds at
   `10+0.1` on the tune binary, seed 2026122203,
   `local/tools/results/rar-e90-ltc`. Below −13 nElo the fit does not land
   and the maintainer decides: the seeds were set at long controls and the
   tune plays short.
5. **What follows.** A pass: theta lands as an engine commit of its own,
   multiplied into the constants, and the family scales and the endgame
   half's scale leave the code (maintainer direction 2026-12-04). That
   fold rounds, so the landed build need not reproduce the tune binary's
   count under theta; how it is checked against the tune binary under
   theta is registered with the landing, before it is built. H0, the cap
   or a failed fixed gate: the seeds stay, E.9.5 closes `NO_CHANGE`, the
   scales leave the code unused, and no second tune is run on this
   surface.

**Stop rule:** the tune once, the gate once, the longer control once. No
coordinate, range, size or arm is added after a game is seen. A fault of
the harness is handled by PROCESS's *Harness* policy, by reference.

## What is not claimed

The tune's own figures and its z decide the stop and the gate's
instrument, and nothing else. The gate measures theta under the head's
margins at `3+0.03` on a build without PGO; it says nothing of the
margins' refit (E.10), of more than one thread, or of a static fit.

## PRE-REGISTERED PREDICTION (frozen 2026-12-22, before any reading)

| Reading | Prediction, 80% band |
|---|---|
| The tune build's `bench 13` is 1,951,663 and its listing RAR-E87's | 0.97 |
| The wire: coordinates that move the bench; a runaway | 58 of 58 [56, 58]; none 0.95 |
| The smoke ends clean, and its journal reads as 0.6.0's did | 0.9; 0.8 |
| The tune reads quiet at 2,000 | 0.5 |
| A rail stop | 0.1 |
| The tune's own read of its gain at the stop | +6 Elo [0, +13] |
| Full-step movers at the stop | 3 [0, 8] |
| `EvLazyThreshold` ends above 1,400 | 0.6 |
| The tune's read is +10 or more, so the gate is the fixed one | 0.25 |
| The gain as the gate reads it | +4 Elo [−1, +10] |
| The gate passes | 0.45 |
| `10+0.1`, if played, reads above −13 nElo | 0.8 |

- *Basis:* PLAN's planning prior of 0 to +8 and the card's +4. The seeds
  were set by games, but in another search and at controls far longer than
  `3+0.03`, where the king's terms, the tempo and the lazy gate plausibly
  want other values. The tunes on record whose own read met a gate agreed
  with it (RAR-S146: +6.4 against +5.9 ± 3.4; RAR-S150: +30.0 against
  +29.3 ± 4.9), and a margin block of 65 on a moved evaluation read live at
  2,000 (RAR-E89). The lazy gate read best above its seed on another
  search (RAR-S145's sweep).
- *Most likely failure:* a quiet stop at 2,000 with a gain of 2 or 3 Elo,
  which the SPRT then takes most of its cap to refuse or accept.
- *What would make the agent recommend stopping early:* live reads past
  4,000 with the tune's own gain still under +5; time losses the host does
  not explain.
- *Evidence layers:* the wire and the tune's figures explain and stop;
  only the gate, Elo in games on the clock, accepts.

## Readings (2026-12-22, before any game of the tune)

Zero games but the smoke's 120. Node counts are not Elo.

- **The binary:** `tools/test_engines/rarog-e95fit-tune.exe`, built by
  `python tools/build_test.py e95fit --tune` from a clean tree at `35f1197`,
  this registration's commit (pext, no PGO, `tune`, rustc 1.100.1), SHA-256
  `CAA68E8C…C6960D18`, `bench 13` **1,951,663** at its defaults. Its listing
  holds 349 spin options, the same as RAR-E87's binary; the surface's 58
  have that listing's defaults and ranges.
- **The wire** (`local/analysis/artifacts/e95-tune-2026-12-22/surface.py`,
  `wire.json`): **58 of 58 move the bench**, both readings of each; no
  option refused, no reading past 120 seconds. The readings run from
  1,822,480 to 3,264,110, 108 of the 116 above the seeds' count, as RAR-E87
  read them. Nothing leaves the surface.
- **The files:** `tools/spsa_configs/config_e95fit.json` (58 coordinates,
  SHA-256 `5DF555FA…46A4D0D8`) and `fixed_e95fit.json`. Every coordinate
  has two steps of room, and no perturbation passes a quarter of its seed.
  `EvEndgameLimit` ranges over 1,957 to 7,628, its step 354.4. The tune's
  command with `--dry-run` passes every check (`dryrun_tune.log`): 15 games
  at once, overlap 1, reads at 2,000 to 6,000 over 1,000 iterations, no
  first arm outside its range.
- **The smoke** (`run_e90.py smoke`, seed 7,
  `local/tools/results/rar-e90-smoke`, exit 0): 4 of 4 iterations, 120
  games, no time loss, no fault, no refused option, no clamped arm, no
  rail; the host 1.0% busy before the first game. Its journal, read by
  RAR-E89's audit script: four whole iterations of 30, no game twice, all
  60 pairs one opening with the colours swapped, every game's arms on the
  centres of one iteration earlier, and the centres moving on every
  coordinate at each update. The 0.7.0 journal reads as 0.6.0's did. The
  script's later parts need a checkpoint's read and stop on four
  iterations; they are run at the first checkpoint. A game took 8.9 to 9.5
  seconds of a slot.

### Calibration of the reads' predictions (appended after the readings)

The bench and the listing (0.97): as predicted. The wire, 58 of 58 with a
band of 56 to 58 and no runaway (0.95): 58, none. The smoke clean (0.9) and
its journal as before (0.8): both. Nothing here was in doubt enough to
teach anything; the tune's lines are scored at its stop.

## Handed to the maintainer (2026-12-22)

One command, from the repository's root, on an idle host; the same command
resumes a paused run:

```powershell
.\.venv\Scripts\python.exe local\analysis\artifacts\e95-tune-2026-12-22\run_e90.py tune
```

It checks the binary's SHA-256, waits out a busy host a minute at a time,
plays to each checkpoint and prints rule 7c's verdict there. A file named
`STOP` in `local/tools/results/rar-e90-fit` stops it at the next
checkpoint with theta written; one Ctrl+C pauses it between checkpoints,
which is not a theta.
