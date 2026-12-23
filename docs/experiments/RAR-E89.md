# RAR-E89 — The fitted evaluation under a refitted search: PROCESS's margin block on RAR-E84's Lb vector, a read of what the refit returns, then the gate against the head — REGISTERED 2026-12-21; STOPPED 2026-12-22: 20 Elo under the head at 2,000 iterations, the tune ended by the maintainer

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent on the maintainer's
  decision of that day (PLAN E.9.3; RAR-E84 left the block to the
  maintainer), before the tune build and before any reading. The agent
  prepares the tune and its reads; the tune and every match are the
  maintainer's runs.
- **Baseline / candidate:** the head is the branch after E.9.4's close, the
  seeds' evaluation and the margins E.17 fitted, `bench 13` 1,951,663. The
  candidate is that tree with RAR-E84's Lb vector baked into the weight list
  (SHA-256 `A24398AE…36B40C`, the linear weights at the weakest prior, 175
  the largest move), the search's 65 evaluation-coupled margins then refitted
  to it.
- **Binary:** `./tools/build_test.ps1 -Suffix e93lbfit -Tune` from a commit
  of the baked vector over this registration's commit, in a throwaway
  worktree: `tools/test_engines/rarog-e93lbfit-tune.exe`, pext without PGO.
  Its `bench 13` at its defaults must read **2,121,607**, Lb's in RAR-E84,
  and its listing must hold the 65 names below. Its SHA-256 is recorded
  before any reading; every read below and the tune use this one file.
- Disposition: rejected — stopped by the maintainer 2026-12-22 at iteration 2,023, after the direction read: the fitted evaluation with the margins of iteration 2,000 reads −20.0 ± 9.7 Elo against the head over 2,000 games (untuned −21.7 ± 7.8), the refit returning nothing measurable; the registered return read and gate 2 are not played (a deviation, recorded) and nothing lands.
- **Research question:** does a search refitted to the fitted evaluation
  return what that evaluation lost in games (21.7 ± 7.8 Elo over 3,000,
  RAR-E84), and does the pair then beat the head?
- **Hypothesis (the maintainer's):** the fitted evaluation predicts results
  better (+1.03% of held-out loss on its own games, +0.72% on a field's),
  and its loss in games is the search's margins, fitted to the seeds five
  days ago, misfit to it; the further an evaluation moves the more they
  misfit, and the more a refit returns. Lb is the test at full size.
  *Competing:* (1) the direction is wrong for play, the seeds having been
  set by games, and the margins carry little of the loss (RAR-E84's
  conclusion; the tempo's part was read and is nothing, RAR-E88); (2) the
  margins carry a part, and a block of 65 returns less than the whole.
- **Why Lb and not L8:** the two are not told apart in games (8.4 ± 10.7
  Elo). Lb is the hypothesis at its largest, and what it predicts there, a
  return of 22 Elo or more against a few, is the widest gap a read of 3,000
  games can see. L8 is the likelier to end above the head; that is not the
  question asked.

## What was read before this registration

Zero games; scores are not Elo.

- **The ledger's record of static fits.** Every fit that gained did so
  before any refit of the search (RAR-E12, RAR-E24, RAR-E25, RAR-E60,
  RAR-E61). A block ran twice after an evaluation change and measured
  +19.3 ± 9.3 Elo over the untuned margins (RAR-E24) and −0.9 ± 9.0
  (RAR-E25); the block on the port read +6.4 by the tune's own figure
  (RAR-S145). A fit better on paper lost in games three times (RAR-E04,
  RAR-E67, RAR-E84), and none of those was given a refit: no record here
  shows a refit returning a loss, and none shows it failing to.
- **What the margins guard** (`residual.py`, 3,487 of 4,000 field positions
  scored by every engine without a mate): each engine's depth-10 score less
  its own depth-1 and depth-4 scores. Against the seeds the spread is ×1.00
  and ×0.99 for Lb, ×1.02 and ×0.98 for L8, ×1.01 and ×1.00 for L7. By this
  coarse measure (printed scores, depth 1 standing for the static
  evaluation, no positive control) the fitted arms' shallow scores sit no
  further from their deeper ones than the seeds' do.

## Surface (frozen): PROCESS's block, 65 coordinates

PROCESS, *Evaluation change under a fitted search*, step 4, unchanged. The
seeds are the tune binary's defaults, which are the head's fitted values;
ranges its declared ones; the step a sixteenth of the range and at least 1
(RAR-S145's rule). Evaluation weights are fixed, the 58 `Ev` options at
their defaults. Group `e93lbblock`, `fixed_e93lbblock.json` Hash 64,
Threads 1, MultiPV 1.

<!-- surface -->
- `EvalMaterialDiv`.
- `CorrPawnWeight`, `CorrMinorWeight`, `CorrNonPawnWeight`,
  `CorrCont2Weight`, `CorrCont4Weight`, `CorrCont6Weight`;
  `CorrUpdateMinor`, `CorrUpdateNonPawn`, `CorrUpdateCont2`,
  `CorrUpdateCont4`, `CorrUpdateCont6`, `CorrUpdateBestMove`,
  `CorrUpdateNoBestMove`, `MulticutCorr`; `LmrCorrDiv`, `FutCorrDiv`,
  `SeCorrDiv`.
- `HindsightEvalSum`; `EvalDiffMin`, `EvalDiffMax`, `EvalDiffOffset`,
  `EvalDiffMain`, `EvalDiffPawn`; `RazorMargin`; `FutMultBase`,
  `FutMultMax`, `FutMultNoTtHit`, `FutImproving`, `FutOppWorsening`;
  `NmpFailHighBonus`, `NmpDepthMul`, `NmpImproving`, `NmpBase`,
  `NmpREvalDiv`, `NmpNearMiss`; `ProbcutMargin`, `ProbcutImproving`,
  `SmallProbcutMargin`.
- `CapFutBase`, `CapFutLmrDepth`, `CapFutHist`; `QuietFutBase`,
  `QuietFutLmrDepth`, `QuietFutAboveAlpha`; `SeBetaDepth`, `SeBetaTtPv`,
  `SeDoublePv`, `SeDoubleQuietTt`, `SeDoubleTtMoveHist`, `SeDoubleDeep`,
  `SeTripleBase`, `SeTriplePv`, `SeTripleQuietTt`, `SeTripleTtPv`,
  `SeTripleDeep`; `LmrAlphaEvalMin`, `LmrAlphaEvalMax`, `LmrDeeperMargin`,
  `LmrShallowerMargin`.
- `FlEvalMargin`, `FlParentEvalMargin`.
- `QsFutilityMargin`.
- `AspDeltaMssDiv`, `AspGrowth`.
<!-- /surface -->

## Before any game (frozen)

1. **The wire:** `bench 13` at each seed plus and minus its perturbation
   (two steps, or the room it has), a fresh process each, 120 seconds at
   most. An option the binary does not list or refuses stops everything. A
   coordinate neither of whose readings moves the bench is named and
   **stays**: the surface is PROCESS's, the same for every unit. A reading
   past 120 seconds is a runaway, named, and RAR-R45's growth read is run at
   that setting before the smoke.
2. **PLAN rule 8's sweep**, RAR-S149's driver on `NmpBase`, `SeBetaDepth`,
   `EvalMaterialDiv`, `FutMultBase` and `RazorMargin` at 0.5x to 2x: `bench
   13` and WAC at 100,000 nodes, the floor first. It is recorded and stops
   nothing: the block is PROCESS's step after a failed first read and the
   maintainer's order, and its test is the read below.
3. **The files:** `tools/spsa_config_to_colosseum.py e93lbblock --rule7c
   --ceiling 6000`, then `--check`; the coordinates without two steps of
   room named.
4. **The smoke:** 4 iterations of 30 games on the surface converted for a
   ceiling of 4, seed 7, on an idle host, read for its exit, faults, refused
   options and clamped first arms only. A time loss or a fault stops the
   hand-over until explained.

## The run (frozen)

- **Rule 7c's shape, unchanged:** Colosseum `spsa` on the pinned CLI 0.6.0,
  30 games an iteration on 15 slots, `3+0.03`, Hash 64, one thread, the UHO
  book, no adjudication, no tables; perturbation two steps, graded by room;
  `r_end` 0.00155; checkpoints at 2,000 and every 1,000, read by
  `tools/spsa_read.py`; ceiling **6,000 iterations (180,000 games)**.
- **Seed** 2026122181; directory `local/tools/results/rar-e89-block`; the
  driver `local/analysis/artifacts/e89-refit-2026-12-21/run_e89.ps1`
  (RAR-S149's: the binary's SHA-256 checked, a start refused for a busy
  host retried once a minute, no fixed fault limit).
- **The test at each checkpoint:** rule 7c's, at the familywise 5% line for
  65 coordinates. Quiet stops the tune, and theta is that checkpoint's
  rounded centres. A centre within one perturbation of a bound with its z
  outward past the line stops for a new registration of that range. Faults
  stop for the maintainer. The maintainer may stop at any checkpoint.

## After the stop (frozen; the drivers are written at the stop)

1. **Audit** (`tools/spsa_theta_audit.py`), each full-step mover given a
   line, and **the explosion read** of the tune binary under theta on
   RAR-R45's 280 positions by RAR-E84's rule, before any game. A finding is
   recorded and reported.
2. **What the refit returns:** theta against the binary's defaults on the
   tune binary, a fixed match of **3,000 games** at `3+0.03` (seed
   2026122182, `local/tools/results/rar-e89-return`). The standard error is
   about 3.7 Elo. **The line is +13 Elo.**
   - Below it the refit does not return the loss: no gate is played, the
     fitted evaluation stays out, and static fits of this evaluation stay
     closed under RAR-E84's retry trigger. *Power:* a true return of 22 Elo
     reads below the line about once in a hundred; a true 6 reads above it
     about three times in a hundred.
   - At or above it gate 2 is played.
3. **Gate 2** (PROCESS, step 5): the candidate with theta baked, a fresh
   clean PGO build whose `bench 13` reproduces the tune binary's count under
   theta, against the head's PGO build: SPRT `[0,3]` nElo, normalized
   pentanomial GSPRT, α = β = 0.05, cap **20,000 pairs** (seed 2026122183,
   `local/tools/results/rar-e89-gate2`). *Cap check (RAR-M10):* a true +4
   Elo reaches the upper bound in about 23,000 games, inside the cap. H1:
   the vector and its margins land as an engine commit, and E.9.5 starts
   from that head. H0 or the cap: nothing lands. A read at or above the
   line with H0 at the gate says a part of the loss was the margins' and
   leaves L8 for the maintainer, a new registration.
4. **The longer control:** a landed pair against the head, 1,000 games at
   `10+0.1` (`match-fixed-ltc.toml`, seed 2026122184). A negative read
   reopens the landing for the maintainer.

**Stop rule:** the tune once, the read once, the gate once. No coordinate,
line, size or arm is added after a game is seen. A fault of the harness is
handled by PROCESS's *Harness* policy, by reference.

## What is not claimed

The read's line tests whether this block returns Lb's loss. It does not
test a refit of the whole search (the histories, the depths and counts),
which E.10 owes on the final evaluation, nor any other vector. The tune's
own figures and its z decide the stop and nothing else.

## PRE-REGISTERED PREDICTION (frozen 2026-12-21, before any reading)

| Reading | Prediction, 80% band |
|---|---|
| The tune build's `bench 13` at its defaults is 2,121,607 | 0.9 |
| The wire: coordinates that move the bench; a runaway | 64 of 65 [61, 65]; none 0.9 |
| The sweep's floor in WAC solves; a curved coordinate among the five | 8 [4, 12]; 0.5 |
| The smoke ends clean | 0.9 |
| The tune reads quiet at 2,000 | 0.6 |
| The tune's own read of its gain at the stop | +5 Elo [0, +12] |
| Full-step movers at the stop | 2 [0, 6] |
| What the refit returns, 3,000 games | +5 Elo [−3, +13] |
| The read is at or above +13 | 0.1 |
| Gate 2 is played and reads H1 | 0.05 |

- *Basis:* the blocks measured so far (+19.3 ± 9.3, −0.9 ± 9.0, and +6.4 by
  a tune's own read); RAR-S149's 159 coordinates and RAR-S145's 69 both read
  quiet at 2,000; the read above finds the fitted arms' shallow scores no
  further from their deeper ones; RAR-E88 closed the one cheap part of the
  question.
- *Most likely failure:* the read lands between +6 and +13, a part of the
  loss returned and the question not closed for a shorter step.
- *Evidence layers:* the wire, the sweep and the tune's figures explain and
  stop; the fixed read is Elo on the clock and decides only whether gate 2
  is played; only gate 2 accepts.

## AMENDMENT 1 — 2026-12-21, before any reading of the sweep

The tune binary declares each option's range around the value it had before
E.17's fit, and the seeds have moved since. So for each of the five swept
coordinates one registered point lies outside its option's range: 2x for
`NmpBase` (766 over 736), `EvalMaterialDiv` (185,680 over 181,298),
`FutMultBase` (94 over 90) and `RazorMargin` (692 over 678), and 0.5x for
`SeBetaDepth` (440 under 473). The driver refused at its guard, before any
reading. **Such a point is read at the range's end and named.** The engine
could take no other value there, and the tune's own arms are held to the same
ranges. Nothing else changes: the sweep is recorded and stops nothing.

## Readings (2026-12-21, before any game of the tune)

Zero games but the smoke's 120. Node counts and WAC solves are not Elo.

- **Binary:** `rarog-e93lbfit-tune.exe`, SHA-256
  `FDFD510915BAE212092F0171E33178083E2E5C7B82D8468A973B64F22857E93A`, built
  from a commit of the baked vector over `3d2e336`, not dirty. The baked
  weight list reproduces the vector and the head's the seeds'
  (`bake_params.py --check`, each). **`bench 13` at its defaults is
  2,121,607**, Lb's. It lists the 65 names.
- **The head after E.9.4's close** compiles, with the feature gone, to the
  same instructions as `fc5ebec` with it off (`code_compare.py`, 0 of 817
  chunks moved), `bench 13` 1,951,663.
- **Wire:** 65 of 65 coordinates move the bench and none runs away. No
  coordinate lacks two steps of room.
- **Sweep** (amendment 1's points): the floor is 12 WAC solves. `NmpBase`,
  `SeBetaDepth`, `EvalMaterialDiv` and `FutMultBase` read flat;
  `RazorMargin` monotone (222 solved at half the seed, 261 at the range's
  end, 246 at the seed). No coordinate reads curved. It stops nothing, as
  registered; by itself it is no evidence that the margins sit away from
  their best for this evaluation.
- **Files:** `e93lbblock` converted for a ceiling of 6,000 and `--check`
  passes; the harness's dry run of the tune passes its preflight.
- **Smoke:** 4 iterations, 120 games, exit 0, no fault and no time loss, no
  refused option, no arm clamped, none at a rail.

**Calibration of the reads' predictions.** The bench (0.9): true. The wire
(64 of 65, none runaway): 65, inside. The floor (8, band to 12): 12, at the
band's edge. A curved coordinate (0.5): none. The smoke (0.9): clean.

**Handed to the maintainer (2026-12-21):** the tune, one command, the driver
`local/analysis/artifacts/e89-refit-2026-12-21/run_e89.ps1 -Run tune`. At
the smoke's rate of 4,557 games an hour the first checkpoint, 60,000 games,
is about 13 hours; at the rate of the day's matches, about 11.6.

**Artifacts.** `local/analysis/artifacts/e89-refit-2026-12-21/` (the
drivers, `residual.log`, `wire.json`, the smoke),
`local/tools/results/e89-sweep-2026-12-21/`.

## The tune's first checkpoint: live at 2,000 iterations (read 2026-12-22)

The tune started 2026-12-21 23:01 and reached iteration 2,000 after 60,000
games with no fault, no clamped arm and no rail. The tune's figures decide
the stop and nothing else; they are not a gate.

- **Verdict: CONTINUE.** No coordinate passes the familywise line (max |z|
  2.85 against 3.36, `FutImproving`), and the window is live by its sum:
  `Σz² − n` is +27.6 against the line 22.8. Over the whole run the mean z² is
  1.994 against a null 95% bound of 1.296.
- **The tune's own read of its gain since iteration 0: +10.9 Elo** (null SD
  4.6); its forecast for the next 2,000 iterations is at most +5.1 ± 2.1.
- **Travel:** the centres moved by 4.1% of their seeds on average and 12.7%
  at most. The audit names three full-step movers (`FutImproving` 2438 →
  2128, `EvalDiffMin` −178 → −197, `NmpDepthMul` 14 → 15.4) and no
  reversal; by the rounded centres 25 of 65 moved half a step or more.
- The maintainer paused the tune at iteration 2,023 on 2026-12-22 for the
  read below. Its command resumes it.

**Calibration so far.** "Quiet at 2,000" (0.6): false, the window is live.
The own read (+5, band to +12): +10.9 at this checkpoint, inside. Full-step
movers (2, band to 6): 3 at this checkpoint, inside.

## AMENDMENT 2 — 2026-12-22, after the first checkpoint and before any game of this read

At the maintainer's request, one read is added while the tune is paused: **the
centres at iteration 2,000 on the fitted evaluation against the head**, a
fixed match of **2,000 games** at `3+0.03` (seed 2026122185,
`local/tools/results/rar-e89-direction-2000`), the matches' conditions of
RAR-E88 otherwise.

- **Arms:** `rarog-e93lbfit-tune.exe` with the 65 values of
  `theta-2000.txt` set, against `rarog-e93headfit-tune.exe`, a tune build of
  the head at this amendment's commit at its defaults (`bench 13`
  1,951,663): the seeds' evaluation with the margins E.17 fitted. Both are
  pext builds without PGO from the same engine inputs, differing in the
  baked weight list and the 65 values. PROCESS's step 10 plays such a read
  on the tune build with the tune paused, from values copied out of the run
  directory, which is only read.
- **What it decides: nothing.** The stop rule above added no read after a
  game was seen, and this one is added after 60,000. It therefore changes no
  rule of this record: the tune resumes and stops by rule 7c (the maintainer
  may stop it at any checkpoint, as before), theta is the stop's centres, the
  return read at the stop keeps its line of +13 Elo, and gate 2 alone
  accepts. The read says where the pair stands after 2,000 iterations,
  within about ±9 Elo.
- **Prediction (frozen):** −14 Elo [−23, −5] against the head. Untuned the
  vector read −21.7 ± 7.8 (RAR-E84, PGO builds); a tune's own read of its
  gain runs high, so about +6 of the +10.9 is expected to be real. At or
  above zero: 0.03.

## AMENDMENT 3 — 2026-12-22, before any game of the read: its arms are PGO builds

The harness refuses a match between two different tune builds: a tune build
plays a match only as one binary on both sides, differing by options, because
two builds carry a build offset. The dry run of amendment 2's arms stopped
there, before any game. The read's arms are therefore the gate's kind:

- **the candidate**, a PGO pext build of the head's tree with the Lb vector
  and the 65 centres of iteration 2,000 baked
  (`rarog-e93lbt2k-pext-pgo.exe`, from its own commit in a throwaway
  worktree); its `bench 13` must equal the tune binary's with the same 65
  values set, which is the check of the bake;
- **the head**, `rarog-e94base-pext-pgo.exe`, RAR-E88's base (`bench 13`
  1,951,663; the same instructions as the head, RAR-E89's readings).

The head's tune build of amendment 2 (`rarog-e93headfit-tune.exe`, `bench
13` 1,951,663) was built and is not used. The games, the seed, the
directory, what the read decides (nothing) and its prediction are unchanged.

## AMENDMENT 4 — 2026-12-22, before any game of the read: the head arm is built again

A Windows SDK installation ran on the host this morning (10:01 to about
10:05, not the agent's) and rewrote the SDK's libraries, so a build made
after it and one made before it may differ in what they link. Whether the
version changed is not known. The head arm is therefore built again beside
the candidate: `rarog-e93headpgo-pext-pgo.exe`, a PGO pext build of the tree
at `c0aff60`, in place of `rarog-e94base-pext-pgo.exe`. Nothing else changes.

**The read's builds (2026-12-22, before any game).**

- The tune binary with the 65 centres of iteration 2,000 set reads `bench
  13` **1,951,750** (its defaults 2,121,607). By chance that is 87 nodes
  from the head's 1,951,663; the driver holds each arm to its own count.
- **Candidate:** `rarog-e93lbt2k-pext-pgo.exe` (`5675127C…5B0F90`), from a
  commit of the Lb vector and those centres over `c0aff60`, not dirty,
  `bench 13` 1,951,750: the bake reproduces the tune binary under the same
  values. The weight list reproduces the vector (`bake_params.py --check`);
  59 of the 65 constants differ from the head's.
- **Head:** `rarog-e93headpgo-pext-pgo.exe` (`EB5E469D…F56042`), built at
  `c0aff60`, not dirty, `bench 13` 1,951,663.

## The direction read (played 2026-12-22): the pair at 2,000 iterations is 20 Elo under the head

Evidence layer: Elo in games on the clock at `3+0.03`, PGO `pext` builds, one
thread, 2,000 games, Colosseum's figures. By amendment 2 it decides nothing
in this record.

| Arm | Elo against the head | nElo | Pentanomial |
|---|---|---|---|
| Lb with the centres of iteration 2,000 | **−20.0 ± 9.7** | −31.5 ± 15.2 | 51, 284, 423, 213, 29 |

No fault and no time loss; both sides searched 2.42 to 2.43 million nodes a
second and to the same depth. Manifest:
`local/tools/results/colosseum_match_rar-e89-direction-2000_20261222_102318.manifest.txt`.

- The pair is below the head with the interval clear of zero (−29.7 to
  −10.3), after a refit of 60,000 games.
- Against the vector's untuned read (−21.7 ± 7.8, RAR-E84, other builds and
  another day) the refit has returned 1.7 Elo with about ±12 on the
  difference: nothing told apart from zero, and a return of the whole loss
  is outside it.
- The tune's own read of its gain (+10.9) is not borne out by the games;
  such a read runs high, as the prediction allowed.

**Calibration.** −14 [−23, −5] predicted: −20.0 is inside the band, below its
centre. "At or above zero" (0.03): false.

## CLOSE — stopped by the maintainer, 2026-12-22

**Deviation.** After the direction read the maintainer ended the tune where
it was paused, at iteration 2,023, between checkpoints. By rule 7c a run
stopped there has no theta, so the read of what the refit returns (the line
+13 Elo) and gate 2 are not played, and the record closes on the direction
read, which was registered to decide nothing. Nothing lands, and nothing
could have landed without gate 2, so no acceptance rule is touched. What is
given up is the tune's later travel, which its own forecast put at +5.1 ±
2.1 Elo at most over the next 2,000 iterations, against about 20 to recover.

**What the record supports, under these conditions.**

- After 60,000 games of refitting the 65 evaluation-coupled margins, the
  fitted evaluation is still below the head with the interval clear of zero
  (−20.0 ± 9.7 Elo), and what the refit returned (1.7 Elo, about ±12) is not
  told apart from nothing. The hypothesis, that the vector's loss is the
  margins' misfit and returns when they are refitted, is not supported at
  its largest size.
- RAR-E84's dose read stood: for this evaluation a margin block did not
  turn a static fit that lost its first read into a gain.
- The centres moved little (4.1% of their seeds on average, three by a full
  step), and the zero-game read before the registration had found the fitted
  arms' shallow scores no further from their deeper ones than the seeds'.

**Not tested.** A refit of the whole search (the histories, the depths and
counts), which E.10 owes on the final evaluation. A tune run to its quiet
stop: the window at 2,000 was live. A search for the margins that is not
local: the tune moves from the head's values by small steps, so a distant
set better suited to this evaluation is not excluded; the head's own margins
were found the same way.

**Calibration.** "Quiet at 2,000" (0.6): false. The tune's own read (+5,
band to +12): +10.9, inside, and not borne out in games. What the refit
returns (+5, band −3 to +13): the registered read was not played; the nearest
figure, the direction read against the untuned read, is +1.7 with about ±12,
inside. "At or above +13" (0.1) and "gate 2 reads H1" (0.05): not played.

**Lesson, conditional.** A read that is 20 Elo under the head is not rescued
by this block. The cheap order held: the dose read first, and a block only
for an arm that does not lose it.

**Retry trigger** (ledger, section 9): a margin block on a static fit that
lost its first read is not repeated on these grounds; a fitted evaluation
gets the block after an untuned read at or above the head, or inside E.10.

**Artifacts.** `local/tools/results/rar-e89-block/` (the tune, stopped at
2,023 iterations, 60,690 games), `local/tools/results/rar-e89-direction-2000/`
(the read), `local/analysis/artifacts/e89-refit-2026-12-21/` (the drivers,
`theta-2000.txt`, `audit-2000.log`). The candidates' commits lived in
throwaway worktrees and are not kept.

## ADDENDUM — the tune's journal audited for faults of the method (2026-12-22)

At the maintainer's request, since this was the first production tune on the
released CLI 0.6.0 and its overlapped iterations. Zero games; the driver is
`audit_tune.py`, its output `audit_tune.log`. It recounts no result.

- **The journal rule holds.** 60,690 games in 2,023 whole iterations of 30,
  in order, every game once, every pair one opening with the colours
  swapped, and every game's `center_updates` equal to max(0, k − 1), the
  overlap's rule. The runner's replay of the centres from the journal
  deviates by 0.0 of a move.
- **The two arms were treated alike.** The plus arm scored 0.4993 ± 0.0015
  over all games; no slot of the 15 stands out (the furthest −2.0 standard
  errors) and the median game is 9.58 to 9.65 seconds on every slot.
- **The signs are balanced and independent**, as far as the centres' moves
  show them (1,780 iterations with D ≠ 0): the largest pairwise correlation
  is 0.093 over 2,080 pairs, the size chance gives, and no coordinate's
  sign follows its own previous one.
- **The reader's z is reproduced exactly** from those signs and the
  journal's D (largest difference 0.0000).
- **The gradient is real and repeats.** z over the first thousand
  iterations and over the second agree across the 65 coordinates with a
  correlation of +0.40 (0.125 under no relation), each half is live by its
  own sum (+28.9 and +27.6 against 22.8), and the centres' net travel has
  the sign of the whole run's z on 95% of coordinates. Arms that had not
  received their values could not show this.
- **The host:** the think time and the game length are flat through the
  night (39.6 ms, 9.6 s). The share of a slot taken from outside is raised
  in the first hour and the last, when the maintainer was at the machine
  (535 and 413 games over 0.10 against about 170 an hour between). Both
  arms share it by the pairing, and no game was lost on time.

**Correction.** The direction read's section says the tune's own read of its
gain "is not borne out by the games; such a read runs high". Neither half is
supported. The two earlier tunes whose own read met a gate agree with it
(+6.4 against +5.9 ± 3.4, RAR-S146; +30.0 against +29.3 ± 4.9, RAR-S150;
both synchronous, on CLI 0.5.0). And the return here is the difference of
two matches on different builds and days, +1.7 with about ±12, which does
not exclude the own read's +10.9. What the direction read does show stands:
the pair is 20 Elo under the head.

**Not shown by this audit:** that the centres' travel is worth the Elo the
tune reads for it on the released runner. Only a match of theta against the
defaults on the one tune binary shows that, the read this record registered
for the stop and did not play; RAR-M98 showed it for the pre-release build
at this overlap.
