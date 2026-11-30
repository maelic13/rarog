# RAR-R35 — D.11.3.4: the clock's constants fitted on Rarog, one rule 7c run over 19 clock coordinates at `10+0.1` (`rarog-d1134fit-tune.exe`, `16c656d`, bench 3,694,298), ceiling 6,000 iterations, a 16-iteration pilot first, and the keep reads of theta against the start at `10+0.1` and `3+0.03` — REGISTERED 2026-11-29, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-29 by the agent, before any game,
  the pilot's included. The maintainer delegated the night's runs on
  2026-11-29 ("you are allowed to start long runs, do measurements, sprt,
  spsa and more"), so the agent starts the pilot and the tune; the
  maintainer may stop, change and restart them.
- **Kind:** PLAN D.11.3.4, carrying out the maintainer's decision of
  2026-11-27 (D.11.2): the clock stays as an idea and its constants become
  Rarog's, fitted on Rarog's games. A tune whose purpose is ownership, so
  its acceptance is a harm rule, not a gain.
- Disposition: retained — stopped quiet at 423 iterations by the maintainer's decision; theta-423 against the start −2.3 [−11.2, +6.7] Elo at `3+0.03` and +3.6 [−4.2, +11.5] at `10+0.1`, no fault; baked 2026-11-30 (`6d73423`).
- **Inherits:** `analysis/d711_fit_2026-11-20.md`, section 1 (why the clock
  was left out of D.7.11's fit, and its retry rule: a clock fit is its own
  registration at `10+0.1` or longer, never inside a search fit); RAR-R34
  (the clock's form, its budget and five factors, read at `3+0.03` and
  `10+0.1`); RAR-R15 (Rarog's one earlier clock fit, live only on the
  scale); RAR-S135 (rule 7c's shape on this kernel, and its keep rule).
- **Hypothesis:** the clock's present values are a functional optimum for
  Rarog within a few Elo. A fit on Rarog's own games moves them where
  Rarog's search wants them, mostly along the shared scale (the time a
  move), and does not lose beyond about −15 Elo shown at either control.

## The engine before the fit

- `5200dae` made the budget's seven constants search parameters, tune
  options like the soft limit's fifteen (`TmOverheadMs`, `TmSoftLate`,
  `TmSoftEarlyCut`, `TmSoftRate`, `TmHardScale`, `TmIncrementShare`,
  `TmCyclicHardScale`). `c86c79a` holds the sudden-death soft share at
  zero or above, so its three coordinates take the engine's half-to-twice
  ranges with no corner where the share turns negative. Both are
  behaviour-neutral at their defaults: `bench 13` 3,694,298 / EBF 2.324,
  debug 558 and release 560 tests passed, the texel and tune library tests,
  fmt and clippy clean; the diag build's clock optimum on
  `tb_activation_budget_v1.json`'s 17 clocks unchanged to the 0.1 ms.

## Binary

`tools/test_engines/rarog-d1134fit-tune.exe`, built by
`./tools/build_test.ps1 -Suffix d1134fit -Tune` from the clean tree at
`16c656d` (engine source `c86c79a`), `cargo xtask build --tier pext --nopgo
--features tune`; `id name Rarog dev-20261129-16c656d1`; SHA-256
`aea7d62fdbf77cc83dedcb6aa41c77dd86154ea445e5170e052fffacd8baaaf4`; its
sidecar records `bench 13` **3,694,298**, the development fingerprint. Every
arm of the pilot, the tune and the keep reads is this binary. The activation
read used its `diag` twin, `rarog-d1134diag-tune.exe` (`-Features diag`,
the same tree, SHA-256 `19f7c719…72dd`, `bench 13` 3,694,298).

## Activation read (2026-11-29, before any game)

`tools/diag/tm_activation.py` on the diag twin: 300 positions of the UHO
book, a fresh game each, `10000+100` on both clocks, Hash 64, one thread;
the host idle (2.2% load, no engine, harness or build running). Outputs in
the ignored `analysis/artifacts/d1134-clock-2026-11-29/`
(`act_10000_100.*`, `act_nodesfloor_plus.*`, `act_evalfloor_plus.*`).

| Factor (5,097 completed iterations) | At its low end | At its high end |
|---|---|---|
| Node share | `TmNodesFloor` 0.0% | share 0 0.0% |
| Score trend | `TmTrendLow` 55.8% | `TmTrendHigh` 42.8% |
| Best-move stability | just changed 23.1% | `TmPvFloor` 2.4% |
| Score stability | just moved 57.9% | `TmEvalFloor` 0.0% |
| Best-move changes | none 77.3% | — |

- No factor sits at one end on more than 90% of iterations (RAR-S47's
  rule), so every factor acts.
- Two floors never bind at their seeds. At the plus side of their
  perturbation (two steps), `TmNodesFloor` at 6,335 binds on **3.3%** of
  iterations, so the tune's plus arm acts and it is active one-sided, as
  RAR-S135 counted such seeds; `TmEvalFloor` at 9,267 binds on **0.1%**, so
  it is inert.
- The score trend's population here is a fresh game's, with no previous
  search. In games the factor sits at a clamp on 75% of the kernel's moves
  at `10+0.1` and its base and slope act on the rest (D.7.11's record,
  section 1, on the kernel of that day); both clamps and both terms join.
- The budget's terms act on every clock search by construction: the
  overhead, the soft share's three terms and the increment share set the
  soft bound the five factors multiply. The hard share does not act here:
  the mean search spent 335 ms against a hard bound of about 7 s, and no
  search ended on it. The movestogo multiple acts only under `movestogo`,
  which a sudden-death control never sends.

## Surface (frozen)

**19 coordinates**, in `tools/spsa_configs/config_d1134clock.json`, generated
from the binary's own `uci` listing by `gen_config.py` (in the artifacts):
each coordinate's `value` is the engine's default, `min_value` and
`max_value` the binary's listed range, `step` range/16 and at least 1.

| Coordinate | Start | Range | Step |
|---|---:|---|---:|
| `TmOverheadMs` | 15 | 8–30 | 1.375 |
| `TmSoftLate` | 594 | 297–1,188 | 55.69 |
| `TmSoftEarlyCut` | 492 | 246–984 | 46.13 |
| `TmSoftRate` | 386 | 193–772 | 36.19 |
| `TmIncrementShare` | 7,500 | 3,750–15,000 | 703.1 |
| `TmNodesBase` | 31,838 | 15,000–50,000 | 2,187.5 |
| `TmNodesSlope` | 26,554 | 10,000–40,000 | 1,875 |
| `TmNodesFloor` | 5,460 | 2,000–9,000 | 437.5 |
| `TmTrendBase` | 7,426 | 4,000–12,000 | 500 |
| `TmTrendSlope` | 1,189 | 0–3,000 | 187.5 |
| `TmTrendLow` | 7,214 | 4,000–10,000 | 375 |
| `TmTrendHigh` | 14,031 | 10,000–25,000 | 937.5 |
| `TmPvBase` | 12,881 | 8,000–20,000 | 750 |
| `TmPvSlope` | 440 | 0–2,000 | 125 |
| `TmPvFloor` | 7,160 | 4,000–10,000 | 375 |
| `TmEvalBase` | 12,664 | 8,000–20,000 | 750 |
| `TmEvalSlope` | 416 | 0–2,000 | 125 |
| `TmChangesBase` | 11,500 | 7,000–18,000 | 687.5 |
| `TmChangesScale` | 2,526 | 0–8,000 | 500 |

- `tools/spsa_configs/colosseum/d1134clock.*.toml` (ceiling 6,000) and
  `d1134pilot.*.toml` (ceiling 16) are the rule 7c conversions; the room
  report is empty at both, so every coordinate plays the full two steps.
- **Out, inert at this control (3):** `TmEvalFloor`, `TmHardScale`,
  `TmCyclicHardScale` (the activation read above). They keep their present
  values; no game at a sudden-death control can fit them. Their owners:
  PLAN H.3 for the hard share, and a `movestogo` control (CCRL's 40/15)
  for the cyclic multiple, each at its own registration.
- **Out, a guard (1):** `TmFailHighTarget`, Rarog's own seed since D.1.6
  (RAR-R25), not one of the 22.
- Six coordinates scale one product (the four factor bases and the trend's
  two clamps), and `TmSoftLate`, `TmIncrementShare` and `TmOverheadMs` move
  the same soft bound. The fit cannot tell them apart; their shared
  gradient is the time a move. They are fitted together because the
  decision makes every value Rarog's, and a value that random-walks along
  that ridge is as good as its start by construction.

## Fixed, not in the surface

`fixed_d1134clock.json` and `fixed_d1134pilot.json`: Hash 64, Threads 1,
MultiPV 1. Every search coordinate at the engine's default (D.7.11's
theta); `LazyMargin`, `AspMaxFails`, `TmFailHighTarget`; the evaluation.

## Shape (rule 7c, kept whole)

- Colosseum CLI 0.5.0 (the pin), `spsa`, **30 games an iteration on 15
  slots**, **`10+0.1`** (`-BaseMs 10000 -IncrementMs 100`), the harness's
  20 ms margin, the UHO book, no adjudication; the perturbation two steps;
  `r_end` 0.00155; **ceiling 6,000 iterations (180,000 games)**;
  checkpoints at **2,000 and every 1,000**, window 1,000, read by
  `tools/spsa_read.py`.
- **The control.** `10+0.1` is the shortest control D.7.11's retry rule
  allows. At `3+0.03` 31% of the kernel's sides fall under 100 ms, a regime
  no rated control has, and a fit there would fit the time a move to it.
  A longer control costs more hours a checkpoint than the night allows.
- **The test at each checkpoint:** each coordinate's z over the last 1,000
  iterations; live when any |z| passes the familywise 5% line for 19
  coordinates or `Σ z² − n ≥ 2·√(2n)`; otherwise quiet.
- **The stop:** quiet (theta that checkpoint's rounded centres), a rail, a
  fault (below), the ceiling, or the maintainer's `STOP` in the run
  directory at a checkpoint. A stopped tune is never extended.
- **Hours, estimated** from D.7.11's figure of about 1,300 games an hour at
  `10+0.1` on 15 slots: about **46 hours to the first checkpoint**, 23 for
  each further 1,000 iterations, 138 to the ceiling. The pilot measures the
  rate, and the hours are restated from it in an amendment before the
  tune's first game.
- Pause and resume: one Ctrl+C in the tune's terminal pauses it at a whole
  iteration; the same command resumes it at its seed, schedule and
  checkpoints.

## The fault rule

RAR-S135's, unchanged: no fixed fault limit; the runner's own allowance
stays; a fault reads FAULT at the next checkpoint and the tune stops there.
A time loss whose `failed-games` table shows the losing search held longer
than its slack is the host's and is accepted; a search that overran its
own deadline with no hold is the engine's, and returns D.11.3.4 to its
registration.

## The pilot

- **16 iterations of 30 games** (480 games) on `d1134pilot`, the same
  surface converted for a ceiling of 16 (`-Ceiling 16 -AllowShortRun
  -FirstCheckpoint 16 -Window 16`), `tools/results/d1134-pilot`, seed
  2026112901.
- **Its uses:** the run proved end to end on this build at `10+0.1`, the
  rate, and the first perturbations played unclamped. It is shorter than
  RAR-S135's 64: the runner and its pause were proved there, and a night's
  hours go to the tune.
- **Pass:** every option accepted by the runner; no first arm clamped; no
  fault; the rate recorded.
- **Its theta is never used.**

## The keep reads (the gate)

The tune build on both sides (`colosseum.ps1 -Mode match
-CategoricalTuneBuild`): theta at the stop against the engine's defaults,
both on the binary above, Hash 64, one thread, the UHO book, no
adjudication.

| Read | Games | Seed | Directory |
|---|---:|---:|---|
| At `10+0.1`, the fit's control | 2,000 | 2026112903 | `tools/results/rar-r35-keep-10` |
| At `3+0.03`, the rated meter | 2,000 | 2026112904 | `tools/results/rar-r35-keep-3` |

- **The rule: theta is baked unless either 95% interval lies wholly below
  zero** (D.7.8's keep rule, RAR-S135's read). It catches a true −15 Elo
  about nine times in ten at each control. "Baked" means no harm beyond
  about −15 shown, not a gain.
- No forecast is made from a read, and theta is never chosen by one.
- If a read fails, theta is not baked, the clock keeps its present values,
  and the failure goes to the maintainer with the read: a narrower surface
  (the scale alone) or a longer control is a new registration.

## Prediction (frozen 2026-11-29, before any game)

- **The pilot:** passes, at 1,100 to 1,500 games an hour (0.8).
- **The first checkpoint:** quiet at 2,000 iterations (0.6). If live, the
  live coordinates are on the scale (a base, a clamp, `TmSoftLate` or
  `TmIncrementShare`) (0.75 given live).
- **Movement:** at the stop at least 12 of the 19 centres lie within two
  steps of their starts (0.7).
- **The keep reads:** theta against the start **+2 Elo at `10+0.1`, 80%
  band [−5, +9]**, and **0 at `3+0.03`, 80% band [−8, +6]**; baked by the
  rule (0.85).
- **Most likely failure:** none harmful, a read at noise level. Next most
  likely: the time a move fitted to `10+0.1` costs at `3+0.03`.
- **Falsifiers:** a fault the engine owns; a rail; either keep read wholly
  below zero.

## Decisions taken for the maintainer (2026-11-29)

Taken by the agent under the night's delegation, each open to change and a
restart:

1. The control, `10+0.1` (above).
2. The surface, 19 of the 22, with three inert coordinates and the guard
   left out (above).
3. The soft share's floor at zero (`c86c79a`), so the soft share's three
   coordinates take the engine's half-to-twice ranges with no rail near
   the start.
4. The gate, the keep rule at both controls (above).
5. The pilot at 16 iterations, not 64.

## Amendment 1 (2026-11-29, before any game)

The pilot's dry run refused the first form: in `spsa` mode `colosseum.ps1`
passes no clock to the runner, so the run file's policy, `3+0.03`, would
have played, and the policy guard caught it (`-BaseMs 10000` against a
resolved 3,000 ms). `tools/spsa_config_to_colosseum.py` now reads an
optional `clock_<group>.json` and writes the clock into the run file;
`clock_d1134clock.json` and `clock_d1134pilot.json` set 10,000 ms + 100 ms,
and both dry runs resolve `TC: 10000ms + 100ms`, 15 slots, 19
coordinates. Nothing else changes. The drivers are
`analysis/artifacts/d1134-clock-2026-11-29/run_r35.ps1 -Run pilot|tune`.

## Amendment 2 (2026-11-29, the pilot read, before the tune's first game)

- **The pilot passed.** `tools/results/d1134-pilot`, seed 2026112901: 16
  iterations, 480 games from 22:14:48 to 22:36:28 UTC, **1,330 games an
  hour**, host 0.4% at the start; every option accepted, no first arm
  clamped (`arm_clamps: none`), no rail warning, 480 of 480 games ended
  normally, no time loss or fault. Its read at 16 is quiet (max |z| 1.69
  against the line 3.00), which decides nothing at 480 games; its theta is
  not used. Prediction calibration: the pass and the rate (1,100 to 1,500)
  held.
- **Hours, restated from the pilot's rate:** **45.1 hours to the first
  checkpoint** (60,000 games), 22.6 for each further 1,000 iterations,
  135 to the ceiling. Each keep read takes about 1.5 hours at `10+0.1` and
  half an hour at `3+0.03`.

## Amendment 3 (2026-11-30, the maintainer's stop at iteration 423)

- **The decision.** The maintainer stopped the tune at the first
  completed iteration after a pause (Ctrl+C, 2026-11-30 about 08:25 UTC),
  with the rule: a gradient keeps it running; none, and these centres are
  Rarog's fit (the present values are already shown good, RAR-R34). It
  overrides rule 7c's 2,000-iteration minimum for this tune only.
- **The read at 423** (`tools/spsa_read.py --at 423 --first 423 --window
  423 --record`, the whole run as one window, 12,690 games, no fault):
  **quiet**. No |z| over the familywise line (3.00; largest 2.08,
  `TmEvalBase`), `sum z^2 - n` +10.4 (+1.7 SD, line 12.3). Floor: no
  coordinate worth more than 5.4 Elo across a perturbation. The tune's
  own gain read +0.2 Elo (null SD 1.2); its forecast for 2,000 more
  iterations at most +4.4 +/- 2.6, which decides nothing. The record is
  in `spsa-read.jsonl`, theta in `theta-423.txt`.
- **Theta (the rounded centres):** `TmOverheadMs` 15, `TmSoftLate` 616,
  `TmSoftEarlyCut` 474, `TmSoftRate` 390, `TmIncrementShare` 7,684,
  `TmNodesBase` 31,706, `TmNodesSlope` 26,218, `TmNodesFloor` 5,502,
  `TmTrendBase` 7,216, `TmTrendSlope` 1,258, `TmTrendLow` 7,115,
  `TmTrendHigh` 14,117, `TmPvBase` 12,599, `TmPvSlope` 426, `TmPvFloor`
  7,127, `TmEvalBase` 12,990, `TmEvalSlope` 408, `TmChangesBase` 11,620,
  `TmChangesScale` 2,605. Every coordinate lies within about 0.5 steps of
  its start: a short fit whose read finds no direction, not a converged
  one.
- **The keep reads** are unchanged but for the centres' iteration: theta
  at 423 against the start, `run_keep.ps1 -At 423 -First 423 -Window
  423`, `-Control 10` and `-Control 3`, both dry-run 2026-11-30 (centres
  sha256 `871D6CCB…0748930`). The maintainer runs them in their own
  terminal.
- **Calibration so far:** the first-checkpoint prediction (quiet at 2,000,
  0.6) is not scored, the checkpoint having moved to 423; the movement
  prediction (at least 12 of 19 within two steps) held, all 19.
- **Still not Rarog's:** `TmEvalFloor`, `TmHardScale` and
  `TmCyclicHardScale`, inert at `10+0.1`, keep their present values. They
  need their own registration.

## Results (2026-11-30): both keep reads pass, theta-423 baked

Theta at 423 (`d1134at423`) against the start (`d1134start`), the tune
build on both sides, 2,000 games each, no adjudication, Hash 64, one
thread; the maintainer ran both from their own terminal. From each run's
`results.txt` and manifest; the interval is the pentanomial 95%, computed
from the recorded pentanomial.

| Read | W-D-L | Score | Elo, 95% | Pentanomial | Faults, time losses |
|---|---|---|---|---|---|
| `3+0.03` (`rar-r35-keep-3`, seed 2026112904, host 2.2%) | 502-983-515 | 49.68% | **−2.3** [−11.2, +6.7] | 30, 241, 463, 244, 22 | none, none |
| `10+0.1` (`rar-r35-keep-10`, seed 2026112903, host 0.7%) | 491-1039-470 | 50.53% | **+3.6** [−4.2, +11.5] | 9, 211, 544, 222, 14 | none, none |

- **The rule holds:** neither interval lies wholly below zero, so theta
  is baked: `6d73423` sets the 19 defaults to theta-423 (`TmOverheadMs`
  stays 15). `bench 13` 3,694,298 / EBF 2.324, unchanged (the clock never
  acts at a depth limit); debug 558 and release 560 tests passed, the
  tune and texel library tests 304 and 306, fmt and clippy clean. One
  test asserted only that the trend slope's seed equals its default,
  which the fit breaks; `cb47f96`, before the bake, makes it test that
  the factor reads the slope it is given.
- **The clock spends as before:** at `3+0.03` 65.2 against 64.7 ms and
  99,564 against 100,117 nodes a move; at `10+0.1` 211.8 against 210.7
  ms and 334,660 against 336,811 nodes; depth equal at both. The soft
  share's new values give the first move of `3+0.03` 55.9 ms of optimum
  against 43.6 (`tb_activation_budget_v1.json`, remade from the baked
  head), and the factors' moves offset it over a game.
- **Calibration:** the keep reads (+2 at `10+0.1`, 80% band [−5, +9];
  0 at `3+0.03`, [−8, +6]) held, and "baked" (0.85) held. The
  movement prediction held. The checkpoint prediction is not scored.
- **Meaning:** no harm beyond about −11 Elo at `3+0.03` and −4 at
  `10+0.1` shown, and no gain shown. The 19 values are Rarog's by the
  maintainer's decision (Amendment 3): a short fit on Rarog's games whose
  read found no direction, kept by its harm rule.
- **Not covered:** `TmEvalFloor`, `TmHardScale` and `TmCyclicHardScale`
  keep their present values; no `movestogo` control was played (the
  harness has none; fastchess will play them).

## Seeds and directories (frozen)
| Run | Seed | Directory |
|---|---:|---|
| Pilot | 2026112901 | `tools/results/d1134-pilot` |
| Tune | 2026112902 | `tools/results/d1134-fit` |
| Keep read at `10+0.1` | 2026112903 | `tools/results/rar-r35-keep-10` |
| Keep read at `3+0.03` | 2026112904 | `tools/results/rar-r35-keep-3` |
