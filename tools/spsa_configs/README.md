# SPSA surfaces

This directory holds the SPSA surface of a **registered** tune, one
`config_<name>.json` a surface: each coordinate's seed (`value`), range and
`step`, and `engine_default` where the seed is not the engine's own.
`fixed_<name>.json` holds options both sides play, over `tools/project.json`'s
`tune_fixed_options`; `clock_<name>.json` another control than `3+0.03`.
`tools/colosseum.py spsa --surface <name>` makes the runner's tune file from these
for each run. The surfaces of older tunes, and the
files generated for them under `colosseum/`, are in
`local/tools/spsa_configs/` since 2026-12-24; those of the last two accepted
fits, `e17fit` and `e174clock`, stay here. **No group is live:** both
are records of tunes that were accepted, `e174clock` (RAR-R51) and `e17fit`
(RAR-S149, baked at E.17.2). A third, `e92margins`, was registered by RAR-E93
and withdrawn unrun on 2026-12-25; its files are in `local/tools/spsa_configs/`
since 2026-12-27. The other surfaces' sections of this file went with
them; they are in it at `5f2b105`. A tune build of the current head is
`python tools/build_test.py <name> --tune`.

**A tune is one run read at checkpoints** (PLAN rule 7c). The commands in the two
sections below are those of their day; today's is at the end of this file.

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
- **Run:** RAR-R51's driver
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
- **Run:** RAR-S149's driver
  `local/analysis/artifacts/e171-2026-12-14/run_s149.ps1` plays it
  (seed 2026121501, `local/tools/results/rar-s149-fit`).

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

`tools/colosseum.py spsa` refuses a surface that does not match the tune build's
own options, defaults and ranges.

## Opening book and match conditions

A tune plays on Colosseum CLI with `tools/books/UHO_Lichess_4852_v1.epd` at
`3+0.03`, Hash 64 and one engine thread, the gates' book and time control, so
the tuner is less likely to learn an opening or time-control artifact that
disappears in confirmation. Rule 7c's shape is 30 games an iteration on 15
slots at the runner's default overlap, 1, which keeps every slot busy across
iterations (PLAN rule 7c; Colosseum CLI 0.6.0).

Once PLAN names the experiment, its surface and gates:

```powershell
python tools/build_test.py <name> --tune
python tools/spsa_surface.py <surface> --ceiling <N>
python tools/colosseum.py spsa tools/test_engines/rarog-<name>-tune.exe --bench-a <n> --surface <surface> `
  --ceiling <N> --seed <n> --dir local/tools/results/<experiment> --dry-run
```
