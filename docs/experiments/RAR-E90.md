# RAR-E90 — The evaluation's constants fitted by games: one rule 7c tune of 58 coordinates at the head, then theta's gate against the seeds — REGISTERED 2026-12-22; ENDED UNDECIDED 2026-12-23: theta's gate stopped by the maintainer, nothing lands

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
- Disposition: withdrawn — theta's gate was ended undecided by the maintainer on 2026-12-23 at −0.9 ± 4.6 Elo (nElo −1.5 ± 7.8, LLR −0.58 between ±2.94) after 7,648 of at most 80,000 games, neither H0 nor H1 and nothing read as strength; the `10+0.1` read is not played, the seeds stay and PLAN E.9.5 closes `NO_CHANGE`. Before it the tune stopped quiet at its first checkpoint, 2,000 iterations, on 2026-12-23 (60,000 games; no fault, rail or clamped arm; the largest z 2.59 in size against the line 3.33; its own read of its gain −12.4 Elo, null SD 9.1, which is not a gate); theta's audit and explosion read found nothing that stops it.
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

## The tune's stop: quiet at 2,000 iterations (read 2026-12-23)

The maintainer's run, started 2026-12-23 00:32 and stopped by rule 7c after
60,000 games in 10.9 hours. The tune's figures decide the stop and the
gate's instrument, and nothing else.

- **Verdict STOP_QUIET** over iterations 1,000 to 2,000: the largest z
  +2.59 (`EvScaleBase`) against 3.33, the excess −11.1 (−1.0 SD) against
  21.5. No fault, time loss, rail or clamped arm. The floor: no coordinate
  above 5.0 Elo across a perturbation.
- **Its own read of its gain: −12.4 Elo** (null SD 9.1), 1.4 SD below zero.
  Under +10, so the gate is the `[0,3]` SPRT by the frozen rule.
- **Over the whole run** one coordinate passes the line, `EvFamilyScale9`
  (z +3.60); `EvLazyThreshold` reads +2.93 and `EvMidgameLimit` +2.70. The
  excess is +18.8 against 21.5. The signal lies in the first thousand
  iterations (+16.9) and not in the second. This read decides nothing.
- **Theta** is `local/tools/results/rar-e90-fit/theta-2000.txt`, SHA-256
  `FCF65DD3…3E26134F`; its values are the table below.
- **The journal** (`audit_tune.py`, RAR-E89's, unchanged; `audit_tune.log`):
  2,000 whole iterations, all 30,000 pairs one opening with the colours
  swapped, every game on the centres one iteration earlier, the reader's z
  reproduced. The plus arm scores 0.4975, 1.43 standard errors from a half.

### Why the tune drew 27.7% of its games

Found by the journal audit and checked before the hand-over, since every
other set at this control drew 43% to 49% (RAR-S149's and RAR-E89's tunes
48.3% each). The share rose with the iterations, 22% in the first 200 to 30%
in the last. `draws_e90.py`, same folder:

- *Not a stale table:* a process that has searched under one arm's options
  and is given the other's searches the 40 bench positions as a fresh one
  does, node for node, on 4 of 4 pairs of arms.
- *Not the binary or the runner:* one point of tempo against the seeds, on
  both, draws 29 of 60 (48%).
- *The perturbation:* two pairs of arms with random signs at iteration 100's
  size, fixed options in an ordinary match, draw 23 of 120 (19%).

Two steps of a range of half to twice the seed is 19% of the seed at the
start, 12% at iteration 100 and 9% at 2,000 (medians), on all 58 values at
once, the piece values among them. Both arms then misjudge material and more
games are decided. The runner and the method are sound; the instrument was
blunter than the tunes of search margins (the null SD of its gain 9.1
against 7.2 and 4.6), so this quiet says less than theirs did. Theta and the
frozen gate are unchanged, and the gate plays fixed values.

### Theta's audit

Four full-step movers, no rail, no reversal. What each may show, a
hypothesis in every case:

- `EvFamilyScale9` (threats) 1024 to 1210, +1.94 steps, the one coordinate
  past the line over the run: this search wants threats weighed about a
  fifth more.
- `EvLazyThreshold` 1400 to 1592, +1.46 steps: fewer lazy exits. RAR-S146's
  fit moved the same threshold the same way under the search before the port
  (1400 to 1496).
- `EvMidgameLimit` 15258 to 17308, +1.43 steps: the full middlegame weight
  asks for more material, so a position tapers to the endgame values sooner.
- `EvFamilyScale10` (passed pawns) 1024 to 1122, +1.02 steps, z +2.03: not
  told from noise.

No term goes towards off, and no two movers cancel by construction.

### The explosion read: no finding

`explosion_e90.py`, RAR-E84's rule on RAR-R45's 280 positions, one binary
under both option sets, zero games. The seeds' `bench 13` is 1,951,663 and
their figures equal the head's stored ones, so the read counts.

| | Unfinished at depth 20 | Over 10 million nodes | Median nodes | Dearest |
|---|---:|---:|---:|---:|
| Seeds | 0 | 1 | 711,021 | 10,027,796 |
| Theta | 0 | 1 | 750,608 | 22,283,599 |

Theta's dearest position is the seeds' (bench position 9), at 2.2 times the
cost and three quarters of the cap: inside the rule, and named here.
Theta's `bench 13` is 2,175,196, its dearest position 13.3% of it (the
seeds' 10.1%). Trees to depth 12 are ×0.941 in total and ×0.943 in
geometric mean, past PROCESS's ±5% flag; a flag rejects nothing, and to
depth 16 they are ×0.991 and ×0.988. Node counts are not Elo.

### Theta (the recipe; rounded centres at iteration 2,000)

| Coordinate | Seed | Theta |
|---|---:|---:|
| `EvKingAttackWeight0` | 81 | 75 |
| `EvKingAttackWeight1` | 52 | 53 |
| `EvKingAttackWeight2` | 44 | 46 |
| `EvKingAttackWeight3` | 10 | 10 |
| `EvSafeCheck0` | 790 | 801 |
| `EvSafeCheck1` | 635 | 670 |
| `EvSafeCheck2` | 1080 | 1067 |
| `EvSafeCheck3` | 780 | 816 |
| `EvDangerWeakRing` | 185 | 179 |
| `EvDangerUnsafeChecks` | 148 | 146 |
| `EvDangerBlockers` | 98 | 102 |
| `EvDangerKingAttacks` | 69 | 72 |
| `EvDangerNoQueen` | 873 | 891 |
| `EvDangerKnightDefender` | 100 | 97 |
| `EvDangerConstant` | 37 | 34 |
| `EvDangerThreshold` | 100 | 101 |
| `EvDangerMapMgDiv` | 4096 | 4263 |
| `EvDangerMapEgDiv` | 16 | 15 |
| `EvComplexity0` | 9 | 9 |
| `EvComplexity1` | 11 | 11 |
| `EvComplexity2` | 9 | 9 |
| `EvComplexity3` | 12 | 12 |
| `EvComplexity4` | 21 | 23 |
| `EvComplexity5` | 51 | 53 |
| `EvComplexity6` | 43 | 40 |
| `EvComplexity7` | 100 | 93 |
| `EvInitiativeMgOffset` | 50 | 53 |
| `EvOppositeBishopsScale` | 22 | 21 |
| `EvScaleBase` | 36 | 39 |
| `EvPawnlessScale1` | 14 | 14 |
| `EvTempo` | 28 | 27 |
| `EvLazyThreshold` | 1400 | 1592 |
| `EvSpaceThreshold` | 12222 | 11892 |
| `EvMidgameLimit` | 15258 | 17308 |
| `EvEndgameLimit` | 3915 | 3758 |
| `EvPawnConnectedSupport` | 21 | 21 |
| `EvPassedWeightOffset` | 13 | 14 |
| `EvPassedTheirKingMul` | 19 | 19 |
| `EvPieceValueMg1` | 781 | 828 |
| `EvPieceValueMg2` | 825 | 886 |
| `EvPieceValueMg3` | 1276 | 1319 |
| `EvPieceValueMg4` | 2538 | 2692 |
| `EvPieceValueEg1` | 854 | 842 |
| `EvPieceValueEg2` | 915 | 913 |
| `EvPieceValueEg3` | 1380 | 1410 |
| `EvPieceValueEg4` | 2682 | 2752 |
| `EvFamilyScale1` | 1024 | 1090 |
| `EvFamilyScale2` | 1024 | 960 |
| `EvFamilyScale3` | 1024 | 1059 |
| `EvFamilyScale4` | 1024 | 969 |
| `EvFamilyScale5` | 1024 | 1038 |
| `EvFamilyScale6` | 1024 | 990 |
| `EvFamilyScale7` | 1024 | 1043 |
| `EvFamilyScale8` | 1024 | 1021 |
| `EvFamilyScale9` | 1024 | 1210 |
| `EvFamilyScale10` | 1024 | 1122 |
| `EvFamilyScale11` | 1024 | 1015 |
| `EvEndgameHalfScale` | 1024 | 996 |

### The gate's driver

`run_e90_gate.py`, in the same folder: the SPRT `[0,3]` nElo, cap 40,000
pairs, seed 2026122202, and where it accepts H1 the 2,000 games at `10+0.1`,
seed 2026122203. Both dry runs pass (`dryrun_gate.log`), 15 games at once.
The wire is live: theta with its queen at the range's floor scores 6 of 30
(−241 ± 125 Elo; `wire_gate.log`), read for the wire only.

### Calibration of the tune's lines (appended after the reading)

| Reading | Predicted | Read |
|---|---|---|
| Quiet at 2,000 | 0.5 | quiet |
| A rail stop | 0.1 | none |
| The tune's own read of its gain | +6 [0, +13] | −12.4: a miss, below the band |
| Full-step movers | 3 [0, 8] | 4: inside |
| `EvLazyThreshold` above 1,400 | 0.6 | 1592: a hit |
| The read is +10 or more | 0.25 | no |

The miss is in sign, on a figure whose null SD, 9.1, is wider than the band
it was given: the prediction took earlier tunes' precision (4.0 to 7.2) for
this one's. The gate's lines stay as frozen.

## Handed to the maintainer (2026-12-23)

One command, from the repository's root, on an idle host; the same command
resumes an interrupted run:

```powershell
.\.venv\Scripts\python.exe local\analysis\artifacts\e95-tune-2026-12-22\run_e90_gate.py
```

## The gate, ended undecided (2026-12-23)

The maintainer stopped the `[0,3]` SPRT after 82 minutes, with the score
in view and on the agent's word that stopping was reasonable: the pass had
become unlikely, and theta's values would be replaced in Phase F, which
rewrites the evaluation (F.2). That is a deviation from the frozen stop rule
("the gate once"), so it is recorded as undecided and not as an H0.

| Reading | Value |
|---|---|
| Games | 7,648 (3,824 pairs) of at most 80,000 |
| Theta against the seeds | **−0.9 ± 4.6 Elo**, nElo −1.5 ± 7.8 |
| W/D/L; pairs | 2034/3560/2054; [85, 970, 1751, 916, 102] |
| LLR | −0.58, between −2.94 and +2.94 |
| Draws | 46.5% |
| Faults, time losses | none |
| Nodes a second in the games | theta 2.002M, the seeds 2.029M: theta 1.3% slower |

The directory is `local/tools/results/rar-e90-gate` (`results.txt`,
`result.json`). The longer control was not played, since only an H1 opens it.

**What it says.** The interval holds a loss of 5 Elo and a gain of 3, so
theta is not shown to be better, equal or worse. The draw rate is that of
other matches here, which fits the reading above that the tune's 27.7% came
from the size of its perturbation.

**What follows,** as the registration froze it for a gate that does not
pass: the seeds stay, E.9.5 closes `NO_CHANGE`, and no second tune is run on
this surface. The family scales and the endgame half's scale left the code
(`ac5ff08`; the last commit that has them is `31c72a1`): production's
instructions are identical on the pext and the base build by
`code_compare.py`, and `bench 13` is 1,951,663 there and on the tune build,
whose `Ev` options fall from 58 to 46.

### Calibration of the gate's lines

| Reading | Predicted | Read |
|---|---|---|
| The gain as the gate reads it | +4 Elo [−1, +10] | −0.9 ± 4.6 at an early stop: inside the band, at its lower edge |
| The gate passes | 0.45 | undecided: not scored |
| `10+0.1`, if played, above −13 nElo | 0.8 | not played |

**The lesson for the next tune of an evaluation by games.** The step rule
came from search tunes, where many values moved at once still drew about
48%. Here it was carried over unread, the wire checked one value at a time,
and the smoke's 20 draws in 120 games were visible before the tune and not
compared with other runs. Two short matches, the two arms at the starting
perturbation and a control near the seeds, show it in minutes. Whether a
smaller step would have found a gain is untested.
