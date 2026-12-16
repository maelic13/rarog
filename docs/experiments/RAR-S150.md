# RAR-S150 — E.17.2: RAR-S149's theta against its seeds on one tune build, the gate of 6,000 games at `3+0.03` (PROCESS, SPSA step 9) and the long control of 2,000 at `10+0.1` — REGISTERED 2026-12-16, before any game; READ 2026-12-16

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-16, before any game of these arms;
  both matches are the maintainer's, one command, about 2.4 hours on an
  idle host.
- Disposition: accepted — read 2026-12-16: the gate +29.3 ± 4.9 Elo
  over 6,000 games at `3+0.03`, the long control +61.6 ± 15.2 nElo over
  2,000 at `10+0.1` against its line of −13; no fault or time loss;
  theta baked (`d47bfec`, `bench 13` 1,951,663).
- **Kind:** the fit's gate, as RAR-S149's *How theta is gated* froze it
  and PROCESS's *SPSA go/no-go procedure* step 9 states it: theta against
  the seeds on the tune binary; and beside it the long control RAR-S149
  froze in the same section, item 4. Evidence layer: Elo in games on the
  clock, on a tune build without PGO, both sides alike.
- **Research question:** does theta (RAR-S149, stopped quiet at 2,000
  iterations) beat the seeds the port plays with, at `3+0.03`; and does
  it harm at `10+0.1`, where the seeds were fitted and the tune did not
  play?
- **What the reading is for, frozen now:** whether theta is baked into
  the port's seeds (an engine commit of its own) before E.17.4's card and
  E.17.3's gate, or the seeds stay.
- **Why this instrument, chosen before any game:** the tune's own read of
  its gain at the stop is +30.0 Elo (null SD 7.2), +10 or more, so by
  RAR-S149's frozen rule and PROCESS step 9 the gate is a fixed 6,000
  games passing when its 95% interval excludes zero, not the `[0,3]`
  SPRT. Not chosen here; recorded.
- **Before this registration** (RAR-S149, *Theta's audit and the
  explosion read*, 2026-12-16, zero games): seven full-step movers, no
  rail. The explosion read found nothing unfinished and two iteration
  jumps by the standing contract's clause (b), which the seeds make one
  ply later; **the maintainer ruled on 2026-12-16 that it is not an
  explosion** and the gate goes ahead. Whether clause (b) stays or is
  restated is a separate question, put to the maintainer for future
  reads; it changes nothing here.
- **Arms:** one binary on both sides,
  `tools/test_engines/rarog-e17fit-tune.exe` (RAR-S149's binary,
  `476c656`, `tune`, pext without PGO, SHA-256 `513798D8…CE866859`,
  `bench 13` 2,817,446 at its defaults).
  - `e17theta`: the 159 options of
    `local/tools/results/rar-s149-fit/theta-2000.txt` (SHA-256
    `51EF53BB…3EC68E607`), the checkpoint's rounded centres; the recipe
    is RAR-S149's audit table and that file. With them set, the binary's
    `bench 13` reads **1,951,663** (EBF 2.216, the dearest position 10.1%),
    read 2026-12-16 and equal to the sum of its 40 positions read apart.
  - `e17seed`: the build's defaults.
  Why one tune build: no build offset or profile difference between the
  arms, as RAR-S146 and RAR-R50; both play at the non-PGO speed.
- **Hypothesis:** the port's search constants, Stockfish's and fitted to
  a network at long controls, refitted to Rarog's hand-crafted
  evaluation at `3+0.03`, are worth Elo over the seeds.
- **Competing hypotheses:** (1) *the tune's read overstates:* +30.0 is
  a cross-fitted read of its gradients after a quiet stop, not a match;
  (2) *fitted to the short control:* the reductions and history
  amounts moved (`LmrTtPvBase`, `StatsQuietMalusDecay`) may pay at
  `3+0.03` and cost at `10+0.1`; (3) *no effect beyond noise.*
- **Interacting mechanisms / consumers:** RAR-S149's surface: the
  65 evaluation-coupled margins, the correction's weights and updates,
  reductions, history updates and ordering; the clock is the seeds' on
  both sides (RAR-R50's misfit is E.17.4's, not this read's).
- **Exposure before this registration:** RAR-S149's reads, its tune's
  checkpoint read, the audit and the explosion read; the two dry runs
  below, which play nothing. No game of these two arms has been played.

## PRE-REGISTERED PREDICTION

RAR-S149's, frozen 2026-12-14 and not moved here: theta over the seeds,
as the gate reads it, **+20 Elo, 80% band [+6, +45]**; +10 or more, 0.75;
under +5, 0.12. The gate passes, 0.8. `10+0.1` reads above −13 nElo,
0.8. Nothing is added to it.

## The gate (frozen)

- **Run:** Colosseum `match`, **6,000 games**, `3+0.03` with a 20 ms
  margin, Hash 64, one thread, 14 at a time, the UHO book in random
  order, no adjudication, no tables, seed **2026121604**, directory
  `local/tools/results/rar-s150-gate`, `-CategoricalTuneBuild`. The
  runner is the pinned Colosseum CLI 0.5.0 (`81EA6CBA…`, `8fa63cc`).
- **Read:** the runner's final `Elo` line, whose ± is its 95% interval.
  **The gate passes when the interval's lower end is above zero**
  (estimate minus half-width > 0); otherwise it fails. Never changed
  after the first game; no early stop.
- **Validity:** every game a rules result; faults and time losses within
  the runner's allowance (60 of each for 6,000 games), reported with
  the result. Over the allowance, or an abnormal game, the run goes to
  the maintainer with its record.

## The long control (frozen)

- **Run:** Colosseum `match`, **2,000 games**, `10+0.1` with a 20 ms
  margin (`tools/colosseum/match-fixed-ltc.toml`), otherwise as the
  gate, seed **2026121605**, directory `local/tools/results/rar-s150-ltc`.
  It starts only after the gate has completed.
- **Read:** the runner's final `nElo` point estimate against the harm
  line **−13 nElo** (`docs/rules/gating.md`'s fixed-read threshold: at
  about ±7.8 nElo of standard error, a 5% false alarm at a true zero;
  it catches a true −10 with about 0.36 and −20 with 0.82, so above the
  line means no harm beyond roughly −20 nElo). Its Elo line is reported
  beside it.

## Use of the readings, frozen

1. **The gate passes and the long control reads at or above −13 nElo:**
   theta is baked, an engine commit of its own: the 159 seeds in
   `src/search/params.rs` set to theta, and a fresh clean PGO build whose
   `bench 13` must read **1,951,663**, which becomes the development
   head's fingerprint.
2. **The gate passes and the long control reads below −13 nElo:** theta
   is not baked; the maintainer decides (RAR-S149, *How theta is gated*,
   item 4).
3. **The gate fails** (the interval reaches zero or below): the seeds
   stay and E.17's fit closes `NO_CHANGE` (RAR-S149, item 5). The long
   control, already played, is recorded and decides nothing.
4. The long control never rescues a failed gate, and the gate is never
   played again.

## Full conditions

The driver `local/analysis/artifacts/e172-2026-12-16/run_s150.ps1`
(SHA-256 `3AC0F239…83BF47E0`) checks the binary's and theta's SHA-256,
refuses a directory that holds games, plays the gate and then the long
control, and retries a start refused for a busy host once a minute,
before any game. Its `-DryRun` passed on 2026-12-16 for both
(`dryrun_s150.log` beside it): the runner pinned, both fingerprints
2,817,446, the categorical waiver recorded, the resolved configuration
the policy's in every checked field; read from the two resolved
configurations, arm A carries theta's 159 values exactly and Hash and
Threads, arm B Hash and Threads only, one executable, `3000+30` and
`10000+100` on both sides, 6,000 and 2,000 games, seeds 2026121604 and
2026121605, no adjudication. The maintainer's command:
`pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e172-2026-12-16\run_s150.ps1`.

## The readings (2026-12-16): the gate passes, the long control is above its line, theta is baked

Played by the maintainer with the registered command on 2026-12-16,
the gate first and the long control after it, both to their full count.
Read by the frozen lines above; nothing was changed after a game.

**Identity, checked from the run records before the read:** both runs
`completed`, one executable on both sides,
`tools/test_engines/rarog-e17fit-tune.exe`, whose SHA-256 still reads
`513798D8…CE866859`, theta's file still `51EF53BB…3EC68E607`. Arm A's
options in both resolved configurations are theta's 159 values exactly
plus Hash 64 and Threads 1, arm B's Hash and Threads only; seeds
2026121604 and 2026121605; `3000+30` and `10000+100` with a 20 ms margin
on both sides; 14 at a time; no adjudication.

### The gate: RAR-S149's theta (`e17theta`) against the port's seeds (`e17seed`), 6,000 games at `3+0.03`

The runner's final line (`run.log`, `local/tools/results/rar-s150-gate`):
`Elo +29.3 +/- 4.9`, `nElo +52.3 +/- 8.8`, W/D/L 1787/2930/1283,
pentanomial `[29, 550, 1397, 936, 88]`, score 3252/6000 (54.2%), 6,000
paired. `results.txt`: `faults: none`, `time losses: none`.

- **Passes:** the interval's lower end is +24.4, above zero.
- **Prediction** (+20 Elo, 80% band [+6, +45]): +29.3 is inside the band
  and above the point; "+10 or more" (0.75) and "the gate passes" (0.8)
  held, "under +5" (0.12) did not occur. The tune's own read at its stop,
  +30.0 (null SD 7.2), sits beside it; competing hypothesis (1), that the
  tune's read overstates, is not supported at this size.
- **Context, not read:** e17theta searched 124,447 nodes a move against
  129,481 (0.961 times) at 2.08 M against 2.16 M nodes a second, the
  same 59.8 ms against 60.0 ms a move; non-mate depth 19.72 against 19.66
  mean, 16 median both.

### The long control: the same pair, 2,000 games at `10+0.1`

The runner's final line (`local/tools/results/rar-s150-ltc`):
`Elo +30.7 +/- 7.6`, `nElo +61.6 +/- 15.2`, W/D/L 571/1034/395,
pentanomial `[5, 144, 536, 300, 15]`, score 1088/2000 (54.4%), 2,000
paired; `faults: none`, `time losses: none`.

- **Above the harm line:** +61.6 nElo against −13. Competing hypothesis
  (2), that the fit pays short and costs long, is refuted at this size:
  the long control reads as large as the gate.
- **Prediction** ("`10+0.1` reads above −13 nElo", 0.8): held.
- **Context, not read:** 435,969 nodes a move against 450,485 (0.968),
  205.4 ms against 205.9 ms a move.

### Use, by the frozen rule 1

The gate passes and the long control reads at or above −13 nElo, so
theta is baked: an engine commit of its own, ``d47bfec``, setting the
159 seeds in `src/search/params.rs` to theta (142 values move; 17 round
to their seeds), and a fresh clean PGO build from it whose `bench 13`
reads **1,951,663 / EBF 2.216**, as registered (`tools/test_engines/rarog-e17bake-pext-pgo.exe`, SHA-256 `A4513BBE…E2F38870`, built 2026-12-16 from the clean tree at `d47bfec`; the count read again on the copied file). That count becomes the development head's
fingerprint. Two tests changed with it, each for its own cause:

- *Before the bake, in its own commit* (`c8b6115`): the anchor that the root
  promotes to a queen in `2k2rr1/6P1/2P5/7p/1B2p3/4P3/5K2/8 w` failed under
  theta, which keeps `g7f8r` on a depth-16 fail-high (+381 lower bound)
  where `g7f8q` alone reaches depth 19 at +311. Both lines reach one
  position after `Rxf8+ Bxf8`, so it is noise between two transposing
  lines, not the try-order defect the anchor was written for; it was folded
  into its sister anchor (either promotion, a win), which now also asserts
  the transposition. It passes at the seeds (a throwaway worktree at
  `c8b6115`) and under theta.
- *In the bake:* the nine pinned trees at depth 9 were the reference
  search's, which cannot take theta, so they pin the fitted search's own
  trees now; the oracle's node-for-node equality holds at the seeds, at
  `c8b6115` and before. The reduction table's test reads the new scale,
  3010 (2872 before), its values computed independently.

E.17's fit of the search is done; the clock's fit (E.17.4,
E.17.5) and E.17.3's gate follow on Colosseum CLI 0.6.0.

**Evidence layer:** Elo in games on the clock, both arms on one tune
build without PGO; the baked PGO build has played no game.
