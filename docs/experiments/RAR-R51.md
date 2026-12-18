# RAR-R51 — E.17.4 and E.17.5: the ported clock fitted on Rarog, one rule 7c run over 23 of its constants at `3+0.03`, the budget's and the search's own stops, after its zero-game reads — REGISTERED 2026-12-17, before the tune build and any reading of it

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-17, before the tune build exists and
  before any reading of it. The zero-game reads and two runs of 120 games
  (read for time and faults only) are the agent's; the tune is the
  maintainer's, on their go.
- Disposition: accepted — the reads are done (2026-12-17): 22 of the 22 surface coordinates the wire can read are live and the 23rd on the real clock, the ten constants named dead read dead, no disaster, both runs of 120 games clean; the surface stands at 23. The tune started 2026-12-17 from RAR-R52's start A and stopped quiet at its first checkpoint, 2,000 iterations, on 2026-12-18 (no fault, time loss, rail or clamped arm; its own read of its gain +3.8 Elo); theta's audit found no full-step mover, rail or reversal; its gate and `10+0.1` read, RAR-R53 (E.17.5), passed on 2026-12-18 (+10.6 ± 4.8 Elo at `3+0.03`, +2.7 nElo at `10+0.1` against −9), and theta is baked (`7f8d772`).
- **Kind:** PLAN E.17.4's reads and E.17.5's one tune (rule 7b: a fit
  before the gate, argued below). It accepts nothing: theta is gated
  against the seeds (PROCESS, *SPSA go/no-go procedure*, step 9) under a
  registration of its own, written at the stop.
- **Card:** [`analysis/e174_clock_fit_2026-12-17.md`](../../analysis/e174_clock_fit_2026-12-17.md):
  the evidence, the hypotheses, the interaction map and the rule that
  chose the surface.
- **Baseline:** `search-rebuild`, engine source as at `27bcd1b`,
  `bench 13` **1,951,663**, RAR-S149's theta baked (E.17.2).
- **Why a fit before a gate (rule 7b):** the clock is Stockfish
  `feb944e2`'s, fitted to a network's scores at the donor's long controls,
  and three of its constants reshaped to the pre-rebuild head's spending
  read +17.6 ± 6.1 Elo over the seeds at `3+0.03` (RAR-R50, on Colosseum
  CLI 0.5.0). The maintainer decided on 2026-12-15 that the clock is
  fitted before E.17.3, whose gate would otherwise measure the seeds.

## What is not claimed

RAR-R50's +17.6 is not this fit's forecast. It was read on 0.5.0, where
every game started at ply 0; under 0.6.0 the book's move number reaches
the time manager and the seeds already spend more in the first ten moves
(113 ms a move against 95 in the 40 games of the re-pin's qualification).
RAR-R50's three values are a model's and are no seed here. Nothing is
claimed for `10+0.1` or longer: the fit plays `3+0.03`, and the other
control is read for harm.

## The engine before the fit

`27bcd1b` makes the search's own stops search parameters: the 24
literals of `check_iteration_time` (`src/search/manager.rs`) and the game's
first stability become `Tm*` options of the tune build, each declared with
a range under which no bound passes its partner. Two budget options take
finer units with the same values (`TmShortMtgRate`, 500 over 10,000;
`TmTimeAdvantageMul`, 900 over 1,000) and ranges of half to twice the seed.
Behaviour-neutral at the defaults: every scaled default equals its literal
bit for bit (`scaled_defaults_equal_their_literals`), and the checks of
that commit are in its message and in this record's *Results*.

## The reads (the agent's, before the tune; rules frozen here)

Scripts and outputs in the ignored
`local/analysis/artifacts/e174-2026-12-17/`.

1. **The wire** (`tm_probe.py sweep`, zero games). Nodes counted as time
   (`nodestime` 2,000 a millisecond) make a clock search deterministic at
   one thread. The probe plays 100 start positions (every other one of
   `tools/nps_positions_v1.jsonl`), three consecutive own moves each, on
   the clock the port's own spending leaves at that move at `3+0.03`
   (RAR-R50's `e17seed`), the move number the book's exit at move 8 plus
   the ply, increment 30 ms. The game's adjustment, which the mode
   inflates, is set back to a real game's by `TmAdjustLogMul` for each
   probe game. Each of the 50 clock options is read at its seed, two
   steps either side (a step is a sixteenth of its range) and at both
   ends of its range.
   - *Live:* at either two-step setting at least one search's node count
     differs from the seed's.
   - *A disaster:* the engine fails, or a search uses more than the clock
     it started on.
   - *Use:* a surface coordinate that reads dead is dropped and named. A
     fixed constant is never added after the reading. A disaster inside a
     surface coordinate's range narrows that range, named, before the
     conversion.
2. **The cut for the side behind** (`tm_advantage.py`, the real clock, a
   minute). Nodes-as-time skips the cut, so read 1 cannot see
   `TmTimeAdvantageMul`. On 24 positions with 20 s against 600 s the
   deficit's share is 0.935 and the optimum is multiplied by 0.58 at the
   option's low end (450) and by 0.16 at its seed (900). *Live:* the mean
   time of a search at 450 is at least twice the seed's.
3. **The seeds' spending on 0.6.0** (`clock_read.py` on 120 games of the
   tune build against itself with no option set, seed 11; scores not
   read): the mean time a move by ten-move band and through move 20,
   beside RAR-S150's 0.5.0 figures (95, 88, 75, 62, 51, 41 ms; 1,830 ms
   through move 20) and the pre-rebuild head's (129, 111, 78, 54, 41, 32;
   2,390). *Use:* it sizes the prediction's basis and re-bases RAR-R50's
   figure; it changes neither the surface nor the run.
4. **The smoke** (4 iterations of 30 games on the surface converted for a
   ceiling of 4, seed 7): read for faults, refused options, clamped arms
   and the rate only.

## Surface (frozen)

**23 coordinates.** Seeds are the tune binary's defaults, ranges its
declared ones, the step a sixteenth of the range; the files are generated
from this list and the binary's own listing by `gen_surface.py`, which
fails unless every clock option of the binary is in exactly one of the
two lists below.

<!-- surface -->

| Coordinate | Seed | Range | What it sets |
|---|---:|---|---|
| `TmMtgCap` | 50 | 10–100 | The moves the clock and its increments are shared over, above one second |
| `TmShortMtgRate` | 500 | 250–1,000 | That horizon under one second, per millisecond left: the reserve the clock settles at |
| `TmOptConstBase` | 29,869 | 15,000–60,000 | The optimum's growth with the ply, its level |
| `TmOptScaleBase` | 12,112 | 6,000–24,000 | The optimum's share of the time left at ply 0 |
| `TmOptScalePlyOffset` | 322,713 | 100,000–600,000 | Where the growth with the ply starts |
| `TmOptScalePlyExp` | 46,866 | 25,000–90,000 | How fast the optimum grows with the ply |
| `TmMaxConstBase` | 33,744 | 15,000–70,000 | The maximum's multiple of the optimum in the first moves, before its cap |
| `TmMaxScaleCap` | 6,873 | 3,500–14,000 | The maximum's multiple of the optimum at its cap, where 78% of moves stood on 0.5.0 |
| `TmTimeAdvantageMul` | 900 | 450–1,800 | How much of a clock deficit's share the optimum gives up |
| `TmFallingEvalPrev` | 230 | 115–460 | The falling score's slope against the last move's average score |
| `TmFallingEvalIter` | 110 | 55–220 | Its slope against the score four iterations back |
| `TmFallingEvalMin` | 576 | 288–1,000 | The factor at a steady score |
| `TmFallingEvalMax` | 1,728 | 1,000–3,456 | The factor at a collapsing score |
| `TmStableAtLow` | 639 | 320–1,278 | The stability at 4.96 iterations unchanged |
| `TmStableAtHigh` | 1,712 | 856–3,424 | The stability at 18.79 |
| `TmStableMin` | 629 | 314–1,000 | The stability of a best move that has just changed |
| `TmStableMax` | 1,544 | 1,000–3,088 | The stability of a best move long unchanged |
| `TmReductionDiv` | 2,284 | 1,142–4,568 | The level of the four factors' product against the optimum |
| `TmChangesKeep` | 500 | 250–1,000 | The share of the best-move changes an iteration keeps |
| `TmInstabilityPerChange` | 2,229 | 1,114–4,458 | The time a best-move change adds |
| `TmEffortAtHigh` | 714 | 357–1,428 | How much a best move with most of the nodes shortens the move |
| `TmEffortMax` | 838 | 766–1,200 | The effort factor of every other move |
| `TmIncreaseDepthShare` | 500 | 250–1,000 | The share of the iteration's time past which the next iteration repeats its depth |

<!-- /surface -->

## Fixed (27), each for its cause

<!-- fixed -->

| Constant | Seed | Why it stays fixed |
|---|---:|---|
| `TmReductionBase` | 1,468 | A gauge: it and the stability's four values and start, all times `k`, change nothing |
| `TmStableStart` | 0.85 | In that gauge, and read by a game's first move only |
| `TmStablePliesLow`, `TmStablePliesHigh` | 4.96, 18.79 | The line's anchors: the two values at them carry any line |
| `TmFallingEvalBase` | 11.48 | A gauge: the factor's five numbers times `k` are `TmReductionDiv` over `k` |
| `TmInstabilityBase` | 1.077 | The same beside `TmInstabilityPerChange` |
| `TmEffortAtLow` | 0.969 | The same beside the effort's line and bound |
| `TmEffortLow`, `TmEffortHigh` | 75,800, 104,510 | The line's anchors |
| `TmEffortMin` | 0.693 | Dead: the line reaches it at a share of 106.9% of the nodes |
| `TmAdjustLogMul`, `TmAdjustOffset` | 0.3272, 0.4141 | One number at one control, set once a game; the multiplier is the level's slope across controls, and the offset is the optimum's level again |
| `TmOptConstLog` | 0.00033554 | A slope across controls: ±5% of the constant inside a `3+0.03` game, +23% at two minutes |
| `TmMaxConstLog` | 3.0608 | A slope across controls, beside `TmMaxConstBase` |
| `TmOptConstMax` | 0.004905 | Dead: reached on a clock of 10^5.7 seconds |
| `TmOptScaleTimeCap` | 0.19404 | Dead here: it decided 0.0% of 449,798 moves at `3+0.03` (27.1% at `10+0.1`) |
| `TmMaxTimeShare` | 0.8097 | Dead here: 0.0% at `3+0.03` (35.2% at `10+0.1`) |
| `TmMtgOptBase`, `TmMtgOptPlyDiv`, `TmMtgOptTimeCap`, `TmMtgMaxBase`, `TmMtgMaxPerMove` | | Dead here: read only under `movestogo` |
| `TmPonderDivisor` | 4 | Dead here: read only when pondering |
| `TmMaxConstMin` | 3.1441 | Under 841 ms, where it holds, the ply has carried the multiple to its cap |
| `TmMaxScalePlyDiv` | 12.352 | Beside `TmMaxConstBase`: over the few plies before the cap its term is a level |
| `TmShortClockMs` | 1,000 | Tied: its product with the rate is the horizon's cap, and apart from them it makes the horizon jump |
| `TmOverheadMoves` | 2 | A count; one more moves the time left by under 1% |

<!-- /fixed -->

Also fixed, and no option of any build: `Move Overhead` 10 ms, the single
legal move's 500 ms, the poll every 512 calls. Hash 64, Threads 1, MultiPV
1 (`fixed_e174clock.json`). Every search constant at its baked value.

## Shape (rule 7c, kept whole)

- Colosseum CLI 0.6.0 (the pin), `spsa`, **30 games an iteration on 15
  slots** at the runner's default overlap, 1; **`3+0.03`**, the harness's
  20 ms margin, the UHO book, no adjudication; the perturbation two steps,
  graded by room; `r_end` 0.00155; **ceiling 6,000 iterations (180,000
  games)**; checkpoints at **2,000 and every 1,000**, window 1,000, read by
  the runner's `spsa read` and `tools/spsa_read.py`.
- **The test at each checkpoint:** each coordinate's z over the last 1,000
  iterations; live when any |z| passes the familywise 5% line for the
  surface's count or `Σ z² − n ≥ 2·√(2n)`; otherwise quiet.
- **The stop:** quiet (theta that checkpoint's rounded centres), a rail, a
  fault (RAR-S135's rule: no fixed fault limit, a fault reads FAULT at the
  next checkpoint and the tune stops there for the maintainer), the
  ceiling, or the maintainer's `STOP` in the run directory at a
  checkpoint. A time loss by an arm is reported with the read, not hidden
  in it: a perturbed clock that loses on time is a finding about its
  coordinate.
- **No pilot.** A pilot of 128 iterations resolves no coordinate
  (RAR-S149's reason), and the wire read answers what a pilot's liveness
  would.
- **Hours, estimated:** about 11 to the first checkpoint, 5.5 for each
  further 1,000 iterations, 33 to the ceiling, from RAR-S149's 13.5 hours
  on 0.5.0 and 0.6.0's 1.24 times the games an hour (RAR-M98: 1.25). The
  smoke's rate is recorded beside it.

## How theta is gated (E.17.5; its registration is written at the stop)

In this order:

1. **Theta's audit** (`tools/spsa_theta_audit.py`): full-step movers,
   rails, reversals, a line on each.
2. **No explosion read is owed.** The clock moves no tree: `bench 13` is
   1,951,663 under any theta, checked at the bake.
3. **The gate:** theta against the seeds on the tune binary at `3+0.03`,
   the instrument chosen by PROCESS's rule from the tune's own read of its
   gain, before any gate game: at +10 Elo or more a fixed 6,000 games,
   passing when the 95% interval excludes zero; otherwise the `[0,3]` SPRT.
4. **The other control:** theta against the seeds on the tune binary,
   **4,000 games at `10+0.1`**, with a harm line of **−9 nElo**. The
   standard error at 4,000 games is about 5.5 nElo (RAR-S94's interval,
   scaled), so the line is a 5% false alarm at a true zero and catches a
   true −10 with 0.57, −15 with 0.86 and −20 with 0.98. *Why twice
   E.17.2's 2,000:* a level fitted at one control and carried to another
   is this fit's named failure, and the read costs about three hours once.
   Theta under the line is not baked.
5. **The bake:** theta into `src/search/params.rs`, a clean PGO build
   whose `bench 13` is 1,951,663 and whose `tm_probe.py run` equals the
   tune binary's with theta set, search for search.
6. *Read beside the gate, at no cost:* theta's time through move 20 and
   its lowest clock against the seeds', from the gate's games. It
   describes the fit and decides nothing.

## What this run cannot fit, and where each goes

- **The three slopes across controls** (`TmAdjustLogMul`, `TmOptConstLog`,
  `TmMaxConstLog`, with `TmAdjustOffset`). One control cannot fit a slope.
  *Where:* E.10's clock block at a longer control, the bases held at this
  fit's theta, so that two controls fix two numbers; earlier at E.11.1 if
  E.17.3's meter finds the gap at `10+0.1` the wider (its rule 2).
- **The clock's share on the optimum and on the maximum**
  (`TmOptScaleTimeCap`, `TmMaxTimeShare`). Dead at `3+0.03`; they decide
  27% and 35% of the moves at `10+0.1` and, by the formula, most of a
  game's late moves where the increment is large against the clock, as at
  the rating lists' blitz control. *Where:* the same block.
- **The five `movestogo` constants.** Dead at any increment control and
  read on every move of a `40/x` control, as CCRL 40/15 is. *Where:* a
  tune at a cyclic control, its own registration; it waits for the
  wrapper's period-clock mode (the runner plays period clocks since
  0.6.0; `analysis/colosseum_cli_060_2026-12-15.md`, item 4).
- **`Move Overhead`.** No tune can set it: on this host's harness, with no
  lag, a fit would drive it to zero, and the reserve is there for a
  tester's interface and network. It stays the default 10 ms. At
  `3+0.03` it is a third of the increment, which is why the reserve and
  the two shares above read differently here than at `10+0.1`.
- **`TmPonderDivisor`.** Read only when pondering; no gate ponders.
- **The root average's weights** (`AvgMinWeight`, `AvgMaxWeight`,
  `AvgMssMaxWeight`). They feed the falling-score factor and also place
  the aspiration window, so they move the tree: E.10's search block.
- **The plies' anchors and the counts** (`TmStablePliesLow`,
  `TmStablePliesHigh`, `TmEffortLow`, `TmEffortHigh`, `TmOverheadMoves`,
  `TmShortClockMs`): no freedom of their own on this surface. E.10 reads
  them only if its theta audit shows a line at a bound.

## PRE-REGISTERED PREDICTION (frozen 2026-12-17, before the tune build and any reading of it)

- **Read 1, the wire:** all 23 surface coordinates but
  `TmTimeAdvantageMul`, which the mode cannot read, are live (0.8); the
  ten constants named dead read dead (0.85); no disaster at any setting
  (0.8). *Most likely miss:* `TmFallingEvalMax` or `TmStableMax` dead at
  two steps, a bound the probe's searches do not reach.
- **Read 2:** live, the ratio between 2.5 and 5 (0.85).
- **Read 3:** the seeds on 0.6.0 spend 105 to 120 ms a move in their
  first ten moves (0.75) and 1,880 to 2,020 ms through move 20 (0.7).
  *Known before freezing:* 113 and 1,935 in 40 games of the re-pin's
  qualification.
- **Read 4, the smoke:** no fault, no refused option, no clamped arm
  (0.9); 5,000 to 6,500 games an hour (0.7).
- **The tune:** quiet at its first checkpoint, 2,000 iterations (0.55); no
  rail (0.85); no time loss by either arm (0.8); its own read of its gain
  +8 Elo, +10 or more with 0.4.
- **Theta over the seeds at `3+0.03`: +9 Elo, 80% band [+2, +20]**; the
  gate passes (0.75). *Basis:* RAR-R50's +17.6 for the shape alone on
  0.5.0, halved because 0.6.0 has moved the seeds' first ten moves most
  of the way to the head's (95 to about 113 against 129); the stops,
  never fitted to this evaluation or this depth, and the reserve add; a
  refit of a clock already fitted gave nothing (RAR-R35).
- **At `10+0.1`: +4 Elo, 80% band [−6, +14]**; the harm line crossed
  (0.08).
- **What theta does** (read 6 of the gate): theta spends at least 1.03
  times the seeds' time through move 20 (0.7); its median lowest clock is
  under the seeds' (0.65); one of the two falling-score slopes ends a
  full step above its seed (0.35).
- **Most likely failure:** the gain is small and the gate's SPRT runs
  long. Next: a level right for `3+0.03` costs at `10+0.1`.
- **Falsifiers:** a fault the engine owns; a rail; the gate at H0, which
  leaves the seeds; the harm line crossed, which leaves the seeds and
  goes to the maintainer with both reads (a narrower surface or a longer
  control is a new registration).

## Seeds and directories (frozen)

| Run | Seed | Directory |
|---|---:|---|
| Read 3, the seeds' spending | 11 | `local/analysis/artifacts/e174-2026-12-17/seeds` |
| Read 4, the smoke | 7 | `local/analysis/artifacts/e174-2026-12-17/smoke` |
| The tune | 2026121701 | `local/tools/results/rar-r51-clock` |
## RESULTS — the reads, 2026-12-17 (before any game of the tune)

**The binary.** `tools/test_engines/rarog-e174clock-tune.exe`, built by
`./tools/build_test.ps1 -Suffix e174clock -Tune` from the clean tree at
`0c1ba01` (this registration's commit; engine source `27bcd1b`), `cargo
xtask build --tier pext --nopgo --features tune`; `id name Rarog
dev-20261217-0c1ba019`; SHA-256
`1D5CDAEF7B9941A59B57D8E38A57BF035776D43659AE8BCB1AED63C80E9631A5`; its
sidecar records `bench 13` **1,951,663**; 50 clock options listed.

**`27bcd1b`'s checks.** `bench 13` 1,951,663 on a plain build of its tree;
`tm_probe.py run` (298 clock searches, nodes as time, no compensation) the
same node, depth and move on every search as `rarog-e17bake-pext-pgo.exe`
(`d47bfec`), for the plain build and for the tune build at its defaults;
debug 405 and release 406 tests, the tune and texel library tests 177 and
175, fmt and clippy clean.

**Read 1, the wire** (`wire/sweep.json`, `wire_summary.txt`; 201 runs of
298 searches, 135.6 ms a search at the seeds, none over its clock).
Searches whose node count changes at two steps below and above the seed,
and the nodes spent against the seeds':

| Surface coordinate | Minus | Plus | | Surface coordinate | Minus | Plus |
|---|---|---|---|---|---|---|
| `TmMtgCap` | 174, ×0.96 | 166, ×1.09 | | `TmStableAtLow` | 69, ×1.02 | 100, ×0.98 |
| `TmShortMtgRate` | 48, ×0.99 | 51, ×1.01 | | `TmStableAtHigh` | 110, ×1.04 | 91, ×1.02 |
| `TmOptConstBase` | 233, ×0.90 | 209, ×1.14 | | `TmStableMin` | 105, ×1.02 | 173, ×0.97 |
| `TmOptScaleBase` | 165, ×0.98 | 176, ×1.09 | | `TmStableMax` | 46, ×1.01 | 19, ×1.00 |
| `TmOptScalePlyOffset` | 55, ×1.01 | 55, ×1.01 | | `TmReductionDiv` | 241, ×1.15 | 250, ×0.87 |
| `TmOptScalePlyExp` | 265, ×0.87 | 270, ×1.19 | | `TmChangesKeep` | 126, ×0.93 | 139, ×1.03 |
| `TmMaxConstBase` | 12, ×0.99 | 8, ×1.00 | | `TmInstabilityPerChange` | 83, ×0.95 | 92, ×1.03 |
| `TmMaxScaleCap` | 70, ×0.96 | 39, ×1.01 | | `TmEffortAtHigh` | 74, ×1.02 | 40, ×1.03 |
| `TmFallingEvalPrev` | 14, ×0.99 | 12, ×1.01 | | `TmEffortMax` | 108, ×1.01 | 99, ×1.01 |
| `TmFallingEvalIter` | 5, ×1.00 | 8, ×1.00 | | `TmIncreaseDepthShare` | 216, ×0.94 | 144, ×1.04 |
| `TmFallingEvalMin` | 101, ×0.93 | 93, ×1.03 | | `TmTimeAdvantageMul` | 0 | 0 (read 2) |
| `TmFallingEvalMax` | 227, ×0.91 | 175, ×1.05 | | | | |

- **Live:** all 22 surface coordinates the mode can read. **Dead at two
  steps and at both range ends:** `TmOptScaleTimeCap`, `TmMaxTimeShare`,
  the five `TmMtg*`, `TmPonderDivisor`; `TmOptConstMax` and `TmEffortMin`
  at two steps (the first binds only at its range's low end, the second
  on 1 search at its high end); and `TmMaxConstMin`, fixed for another
  cause. The gauges and anchors read live, as gauges do. **No disaster**
  at any of the 200 settings. The surface stands at 23.
- **A caution on the counts.** A probe game's first search has no last
  move, and the falling-score factor then stands at its upper bound,
  1.728 against 0.576 at a steady score, as on a real game's first move.
  A third of the probe's searches are such, one in about 75 of a game's.
  `TmFallingEvalMax` moves 57 to 66 of the 100 first searches and, where
  the first is unchanged, a later search in 4 games of 100
  (`wire_later_moves.txt`); the two slopes move no first search and a
  later one in 4 to 10 games. So in a game `TmFallingEvalMax` is mostly
  the time of the first move out of the book, three times a steady
  move's share, and the tune fits it as that and as the answer to a
  collapsing score together.
- **Nodes-as-time's adjustment**, compensated as registered: uncompensated
  the probe's searches take 249 ms each, 1.84 times as many nodes.

**Read 2, the cut for the side behind** (`advantage.txt`): the mean
search takes 962 ms at 450, 346 ms at the seed and 4.9 ms at 1,350;
**2.78 times** between the first two, so the coordinate is live. *Found
beside it:* above 1,000 the cut can pass the whole optimum, since the
factor is `1 − mul × share`: at 1,350 and a deficit's share of 0.935 the
optimum is its floor of 1 ms. Not a disaster by the frozen rule, and the
first arms reach 1,069, where it takes a share over 0.935. The range
stays; theta's audit reads this coordinate against 1,000.

**Read 3, the seeds' spending on 0.6.0** (`seeds/`, 120 games, no fault
or time loss, `seeds_clock_read.txt`; one side carried
`TmPonderDivisor=5`, which no search reads, because the wrapper asks the
sides of a tune build to differ by an option):

| | First ten moves | 11–20 | 21–30 | 31–40 | 41–50 | 51–60 | Through move 20 | Whole game |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| The seeds on 0.6.0, two sides | 114, 114 | 87, 91 | 75, 76 | 57, 58 | 49, 47 | 40, 40 | 2,008, 2,053 | 4,623, 4,646 |
| The seeds on 0.5.0 (RAR-S150) | 95 | 88 | 75 | 62 | 51 | 41 | 1,830 | 4,483 |
| RAR-R50's reshaped arm, 0.5.0 | 129 | 108 | 78 | 53 | 40 | 34 | 2,373 | 4,783 |
| The pre-rebuild head, 0.5.0 (RAR-R49, in RAR-S148's games) | 126 | 113 | 79 | 55 | 40 | 30 | 2,392 | |

(The head's bands quoted in read 3's rule above, 129 and 111 onward, are
RAR-R50's model of them; these are the measured ones.) On 0.6.0 the seeds
spend 20% more in their first ten moves and 11% more through move 20
than on 0.5.0: of the 560 ms between the port and the head through move
20, 360 are left, and of the 31 ms a move in the first ten, 12. A side's lowest clock is 350 ms at the median (479 on 0.5.0);
53.6% of moves are made under one second; a move takes its maximum on
0.74% of moves, 4.9% of the time, and on 0.41% the maximum was set by
its constant and not the cap (`seeds_budget_activation.txt`). **RAR-R50's
+17.6 is a 0.5.0 figure and is not the size of what is left**; the
frozen prediction already stands at half of it. The score of the 120
games is not read, by the rule; for the record the two identical sides
stand 41–29 with 50 draws, an interval of +34.9 ± 31.3 Elo around a
difference that is zero by construction.

**Read 4, the smoke** (`smoke/`, 4 iterations, 120 games): every option
accepted, no fault, no time loss, no arm clamped, no rail; 5,465 games an
hour by its fourth iteration. **Hours, restated:** about 11 to the first
checkpoint, 5.5 for each further 1,000 iterations, 33 to the ceiling.

**The files.** `gen_surface.py` wrote `config_e174clock.json` from this
record's lists and the binary's listing (50 clock options: 23 on the
surface, 27 fixed, none in neither); the conversion's room report is
empty, so every coordinate plays two full steps; `--check` passes; the
tune's command resolves in a dry run (15 slots, `3+0.03`, 23 coordinates,
the fingerprint and the revision matching).

**Corrected, 2026-12-17:** the budget's activation figures quoted in
*Fixed* and in the card were first computed with every game starting at
ply 0; a game whose book line leaves Black to move starts at ply 1.
Recomputed with the ply from each game's FEN: `TmOptScaleTimeCap` decides
0.0% at `3+0.03` and 27.2% at `10+0.1` (27.1% before), `TmMaxTimeShare`
0.0% and 35.2%, the maximum's cap 78.6% and 95.6% (78.2%, 95.2%), a move
at its maximum 1.10% and 0.29% of moves (1.24%, 0.38%). No cause in
*Fixed* changes.

**PREDICTION CALIBRATION, the reads:** read 1's three (0.8, 0.85, 0.8):
all held, and neither bound named as the likely miss read dead. Read 2
(0.85): held, 2.78. Read 3: the first ten moves (0.75) held, 114; through
move 20 (0.7) **missed high** by 10 ms, 2,030 against a band ending at
2,020. Read 4 (0.9, 0.7): held, 5,465 by the last iteration. The tune's
and the gate's are scored at E.17.5.

## The command (the maintainer's, on their go)

One command; one Ctrl+C pauses it at a whole iteration and the same
command resumes it; a file named `STOP` in
`local/tools/results/rar-r51-clock` stops it at the next checkpoint.

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e174-2026-12-17\run_r51.ps1 -Run tune
```

It checks the binary's SHA-256, then calls `./tools/colosseum.ps1 -Mode
spsa -Engine tools/test_engines/rarog-e174clock-tune.exe -ConfigGroup
e174clock -Ceiling 6000 -Seed 2026121701 -ExpectBench 1951663
-ExpectRevision 0c1ba01 -Dir local/tools/results/rar-r51-clock`, retrying
once a minute only while the harness refuses a busy host.
## Amendment 1 (2026-12-17, before any game of the tune): the tune starts at RAR-R52's verdict

- **The decision** (maintainer direction 2026-12-17): a tune starts from
  the best state known. [RAR-R52](RAR-R52.md) plays two candidate starts
  against the seeds first, 4,000 games each, and names the start by its
  frozen rule: the eligible candidate with the higher Elo, else the
  seeds.
- **What changes:** the starting values of three coordinates.

  | Start | `TmOptScaleBase` | `TmOptConstBase` | `TmOptScalePlyExp` | Binary | Surface |
  |---|---:|---:|---:|---|---|
  | The seeds | 12,112 | 29,869 | 46,866 | `rarog-e174clock-tune.exe` | `e174clock` |
  | A, RAR-R50's profile on 0.6.0 | 11,000 | 27,000 | 62,500 | `rarog-e174startA-tune.exe` | `e174clockA` |
  | B, RAR-R50's numbers | 21,000 | 33,000 | 62,500 | `rarog-e174startB-tune.exe` | `e174clockB` |

- **What does not:** the 23 coordinates, their ranges and steps, the 27
  fixed constants, the shape, the checkpoints, the stop, the fault rule,
  the seed 2026121701 and the directory.
- **The gate, whatever the start:** theta against the engine's seeds on
  `rarog-e174clock-tune.exe`, every one of the 23 values set as an
  option, so that it measures what a bake would change. PROCESS's choice
  of the instrument reads theta's whole distance from the seeds: the
  start's Elo in RAR-R52 plus the tune's own read of its gain.
- **The prediction above is not rewritten.** It stands for theta over the
  seeds from any start.
- **The command** (the maintainer's, on their go; it replaces the one
  above): the check, about 90 minutes, then the tune from the start the
  rule names. One Ctrl+C pauses the tune at a whole iteration and the
  same command resumes it, the finished matches not played again.

  ```powershell
  pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e174-2026-12-17\run_r51.ps1 -Run chain
  ```

  `-Run check` plays the matches alone and `-Run tune` the tune alone,
  from the verdict's start or from `-Start seeds`, `A` or `B`. Every path
  resolves in a dry run.
