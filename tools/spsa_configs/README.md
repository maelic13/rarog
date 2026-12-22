# SPSA surfaces

This directory holds the SPSA surface of a **registered** tune, one
`config_<group>.json` per group, converted to the tune's Colosseum files and
checked by `tools/spsa_config_to_colosseum.py <group> --rule7c --ceiling <N> --check`
(`tools/audit_spsa_coverage.ps1` left the tree at D.18's prune,
2026-12-03). An optional `fixed_<group>.json` holds UCI options applied
to both sides at fixed values. **The live group is `e174clock`** (PLAN
E.17.4 and E.17.5, the fit of the ported clock, registered by RAR-R51).
`e93lbblock` (PLAN E.9.3, PROCESS's margin block on a fitted
evaluation, registered by RAR-E89) was stopped on 2026-12-22 and is a
record; its seeds are still the engine's defaults.
`e17fit` (PLAN E.17, the fit of the ported search, registered by
RAR-S149 and baked at E.17.2), `e444block` (PLAN E.4.4.4, the margin block on the compact kernel,
registered by RAR-S145; its options left with that kernel at E.15.4),
`d711fit` and its pilot (PLAN D.7.11, the finishing fit, registered by
RAR-S135), `d76fit` and its pilot (PLAN D.7.6, the compact
kernel's first fit, registered by RAR-S128) and `d14block1` (PLAN D.1.4's
clock fit, registered by RAR-R15) are records, listed in
`historical.txt`. A tune build of the current head is
`./tools/build_test.ps1 -Suffix <name> -Tune`.
The groups that named the classic kernel's options were deleted with it
(PLAN D.7.7); their records keep their surfaces' recipes.

**Since 2026-11-13 a tune is one run read at checkpoints** (PLAN rule 7c):
`python tools/spsa_config_to_colosseum.py <group> --rule7c --ceiling 6000`
writes the group's files, and `./tools/colosseum.ps1 -Mode spsa -Engine
<tune.exe> -ConfigGroup <group> -Ceiling 6000 -Seed <n> -Dir
local/tools/results/<run>` plays it to each checkpoint and reads it there with
`tools/spsa_read.py`. `d14block1` was registered and run as blocks; its
`-Iterations` and `-TotalGames` lines are history, and its committed files
still `--check` in the block form (`--iterations`).

## `e93lbblock` — the margin block on the fitted evaluation, registered by RAR-E89

- **Surface:** PROCESS's 65 evaluation-coupled margins (*Evaluation
  change under a fitted search*, step 4), the list between the
  record's surface markers. `value` is `rarog-e93lbfit-tune.exe`'s
  default, the head's fitted value; `min_value` and `max_value` the
  listing's range, `step` range/16. That binary is the head with
  RAR-E84's Lb vector baked into the evaluation's weights. Generated
  by `local/analysis/artifacts/e89-refit-2026-12-21/surface.py`.
- **`fixed_e93lbblock.json`:** Hash 64, Threads 1, MultiPV 1.
- **Run:** `python tools/spsa_config_to_colosseum.py e93lbblock --rule7c
  --ceiling 6000` wrote the Colosseum files; the record's driver
  `local/analysis/artifacts/e89-refit-2026-12-21/run_e89.ps1` plays it
  (seed 2026122181, `local/tools/results/rar-e89-block`).

## `e174clock` — the fit of the ported clock, registered by RAR-R51

- **Surface:** 23 coordinates, RAR-R51's *Surface*: nine of the time
  budget's constants and fourteen of the search's own stops (the
  factors `check_iteration_time` multiplies the optimum by). `value` is
  `rarog-e174clock-tune.exe`'s default, `min_value` and `max_value` the
  listing's range, `step` range/16. Generated from the record's two
  lists and the binary's listing by
  `local/analysis/artifacts/e174-2026-12-17/gen_surface.py`, which
  fails unless every clock option the binary lists (`Tm*`, 50) is on
  the surface or among the record's 27 fixed constants.
- **`fixed_e174clock.json`:** Hash 64, Threads 1, MultiPV 1. No
  `clock_e174clock.json`: the tune plays the policy's `3+0.03`.
- **`e174clockA`, `e174clockB`:** the same surface on RAR-R52's two
  start arms (`rarog-e174startA-tune.exe`, `rarog-e174startB-tune.exe`),
  tune builds whose defaults for `TmOptScaleBase`, `TmOptConstBase` and
  `TmOptScalePlyExp` are that start, since a surface starts at its
  binary's own defaults. They differ from `e174clock` in those three
  values only (`gen_surface.py --group`). The tune plays exactly one of
  the three groups, the one RAR-R52's rule names.
- **Run:** `python tools/spsa_config_to_colosseum.py e174clock --rule7c
  --ceiling 6000` wrote the Colosseum files; RAR-R51's driver
  `local/analysis/artifacts/e174-2026-12-17/run_r51.ps1` plays it
  (seed 2026121701, `local/tools/results/rar-r51-clock`).

## `e17fit` — E.17's fit of the ported search, registered by RAR-S149

A record: E.17.2 (2026-12-16) baked this tune's centres at 2,000 as the
search's seeds, so its `value`s are the registration's, no longer the
engine's defaults.

- **Surface:** 159 coordinates, the list of RAR-S149's *Surface* less
  `MpCheckSee`, which its wire read dropped: the 65 evaluation-coupled
  margins (PROCESS's margin block since 2026-12-14) and 94 reduction,
  history and ordering amounts. `value` is `rarog-e17fit-tune.exe`'s
  default, `min_value` and `max_value` the listing's range, `step`
  range/16 and at least 1. Generated from the record's list and the
  binary's listing by
  `local/analysis/artifacts/e171-2026-12-14/surface.py`, which fails on
  a name the binary does not list.
- **`fixed_e17fit.json`:** Hash 64, Threads 1, MultiPV 1.
- **Run:** `python tools/spsa_config_to_colosseum.py e17fit --rule7c
  --ceiling 6000` wrote the Colosseum files; RAR-S149's driver
  `local/analysis/artifacts/e171-2026-12-14/run_s149.ps1` plays it
  (seed 2026121501, `local/tools/results/rar-s149-fit`).

## `e444block` — E.4.4.4's margin block, registered by RAR-S145

A record: the compact kernel and its options left the tree at E.15.4
(2026-12-12).

- **Surface:** PROCESS's margin block (*Evaluation change under a fitted
  search*, step 4), fixed for every evaluation unit: the 68 kernel
  options it names, in its order, and `LazyMargin`, 69 coordinates.
  `value` is `rarog-e444block-tune.exe`'s default, `min_value` and
  `max_value` the listing's range (half to twice the seed), `LazyMargin`
  `[700, 2800]` by the same rule, `step` range/16. Generated from the
  binary's listing by `local/analysis/artifacts/e444-2026-12-04/block.py`,
  which fails on a name the binary does not list.
- **`fixed_e444block.json`:** Hash 64, Threads 1, MultiPV 1.
- **Run:** `python tools/spsa_config_to_colosseum.py e444block --rule7c
  --ceiling 6000` wrote the Colosseum files; RAR-S145's driver
  `local/analysis/artifacts/e444-2026-12-04/run_s145.ps1` plays it
  (seed 2026120418, `local/tools/results/rar-s145-block`).

## `d711fit` — D.7.11's finishing fit, registered by RAR-S135

- **Surface:** 225 coordinates of the repaired kernel, the record's
  (`analysis/d711_fit_2026-11-20.md`, appendix): the 249 seed options of
  `rarog-d711fit-tune.exe` less sixteen whole-unit seeds and eight
  inactive on `bench 13` and `bench 17`. `value` is the engine's
  default (the first fit's baked centres), `min_value` and `max_value`
  the listing's range, `step` range/16 and at least 1. Generated from
  the binary's own listing and the activation read by
  `local/analysis/artifacts/d711-fit-2026-11-20/gen_config.py`, which fails
  on any difference from the record; audit with
  `./tools/audit_spsa_coverage.ps1 -TuneEngine
  tools/test_engines/rarog-d711fit-tune.exe`.
- **`fixed_d711fit.json`:** Hash 64, Threads 1, MultiPV 1.
- **`d711pilot`:** the same surface, converted for the pilot's ceiling
  of 64 iterations.
- **Run:** `python tools/spsa_config_to_colosseum.py d711fit --rule7c
  --ceiling 6000` and `d711pilot --rule7c --ceiling 64` wrote the
  Colosseum files. The pilot, the tune and the reads are run by
  RAR-S135's three drivers, `run_pilot.ps1`, `run_tune.ps1` and
  `run_read.ps1` in `local/analysis/artifacts/d711-fit-2026-11-20/`, which
  call `./tools/colosseum.ps1 -Mode spsa` (seed 2026113502,
  `local/tools/results/d711-fit`) and `-Mode match -CategoricalTuneBuild`.

## `d76fit` — D.7.6's fit of the compact kernel, registered by RAR-S128

A record: D.7.6.2 (2026-11-19) baked this tune's centres at 2,000 as the
kernel's seeds, so its `value`s are the registration's, no longer the
engine's defaults.

- **Surface:** 230 compact-kernel seeds, the active candidates of
  `analysis/d76_surface_2026-11-18.md` (246 seeds, 5 excluded by
  construction, 10 dropped by the activation read, and `KPickLateGood`,
  whose one step of room dies at iteration 894 of 6,000). `value` is the
  donor's seed, `min_value` and `max_value` the record's range rule, `step`
  range/16. The options are the `tune compact-kernel` build's (`K` and the
  seed's name in Pascal case); audit with `./tools/audit_spsa_coverage.ps1
  -TuneEngine tools/test_engines/rarog-d76fit-tune.exe`.
- **`fixed_d76fit.json`:** Hash 64, Threads 1, MultiPV 1.
- **`d76pilot`:** the same surface, converted for the pilot's ceiling of
  128 iterations (RAR-S128's amendment).
- **Run:** the pilot first, then rule 7c's one run to 6,000 iterations:
  `./tools/colosseum.ps1 -Mode spsa -Engine
  tools/test_engines/rarog-d76fit-tune.exe -ConfigGroup d76fit -Ceiling 6000
  -Seed 20261118 -Dir local/tools/results/d76-fit`.

## `d14block1` — D.1.4's clock fit, registered by RAR-R15

A record: D.7.9.1 (2026-11-20) replaced the clock these coordinates tuned
with the donor's, so the engine no longer has their options.

- **Surface:** the thirteen clock coordinates: the seven of 2.3.0, D.1.3's
  five and the cross-move slope `TmFallPrevSlope` (added 2026-10-22 before
  any game, RAR-R15's amendment). `value` is the engine default at
  `1f185cb`, the step the b43 rule, and `min_value` and `max_value` the
  declared range, except `TmOptScale`.
  That keeps its 2.3.0 range of 5000..20000: the engine's lower end of 2000
  exists for the harness wire check, and on the surface it would widen the
  step by a fifth. The activation read (RAR-R15) found no factor at one end
  on more than 90% of iterations, so all twelve stay.
- **`fixed_d14block1.json`:** Hash 64, Threads 1, MultiPV 1.
- **Run:** block 1 is 2,000 iterations × 30 games on
  `tools/test_engines/rarog-d13cluster7-tune.exe`, `colosseum.ps1 -Mode spsa
  -ConfigGroup d14block1 -Iterations 2000 -TotalGames 60000 -Seed
  20261023`. A second block starts with `-SeedFrom` only on rule 7c's count.
  Generated by `local/analysis/artifacts/d14-clock-fit-2026-10-22/gen_d14block1.py`
  from `src/search/params.rs`, then `tools/spsa_config_to_colosseum.py
  d14block1 --iterations 2000`. `--check` on both says whether the files
  are current.
- **Use:** theta is baked only for D.1.5's gate.

## Durable rules

1. Establish a strength-bearing mechanism and a positive prior before tuning
   its consumers. A clean schedule is necessary, not a go decision.
2. Keep categorical switches out of SPSA. Gate them independently, then tune
   continuous consumers under the accepted architecture.
3. Register the coordinate list, horizon, gain, fixed options and final-theta
   estimator before launch. Do not select a flattering checkpoint afterward.
4. SPSA produces a candidate. Bake it into a fresh PGO binary and accept it only
   after a paired SPRT against the pre-tune baseline.
5. Integer parameters need `step * c_t(N) >= 0.5`. With `gamma=0.102`,
   `c_t(5000) = 0.42` and `c_t(10000) = 0.39`, so either horizon needs
   `step >= 2`. A step-1 coordinate becomes unobservable around iteration 894
   while it keeps random-walking.
6. More coordinates are not free. Include parameters only when the mechanism,
   activation population and interaction justify the extra gradient noise.
7. Stop/resume correctness preserves an experiment; it does not justify
   running one. State is transactional, logs append, and the schedule is fixed
   at first launch.

Run the mechanical audit before registering a tune; `src/search/params.rs` is
the source of truth for defaults:

```powershell
./tools/audit_spsa_coverage.ps1
```

A group whose tune has been baked into the engine is listed in
`historical.txt`: its seeds are the registration's, kept as evidence, so the
audit no longer compares them with the defaults or requires every name to
still be declared. Everything not listed is live and must match `params.rs`
or, for the compact kernel's seeds, the tune build's options.

## Opening book and match conditions

A tune plays on Colosseum CLI with `tools/books/UHO_Lichess_4852_v1.epd` at
`3+0.03`, Hash 64 and one engine thread, the gates' book and time control, so
the tuner is less likely to learn an opening or time-control artifact that
disappears in confirmation. Rule 7c's shape is 30 games an iteration on 15
slots at the runner's default overlap, 1, which keeps every slot busy across
iterations (PLAN rule 7c; Colosseum CLI 0.6.0).

Once PLAN names the experiment, its surface and gates:

```powershell
./tools/build_test.ps1 -Suffix <name> -Tune
python tools/spsa_config_to_colosseum.py <group> --rule7c --ceiling <N>
./tools/colosseum.ps1 -Mode spsa -Engine tools/test_engines/<tune build>.exe -ConfigGroup <group> -Ceiling <N> -Seed <n> -Dir local/tools/results/<experiment> -DryRun
```
