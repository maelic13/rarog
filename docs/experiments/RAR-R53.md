# RAR-R53 — E.17.5: RAR-R51's theta against the engine's seeds on one tune build, the gate of 6,000 games at `3+0.03` (PROCESS, SPSA step 9) and the read of 4,000 at `10+0.1` — REGISTERED 2026-12-18, before any game; READ 2026-12-18: the gate +10.6 ± 4.8 Elo, `10+0.1` +2.7 nElo, theta baked

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-18, before any game of these arms.
  Both matches are played by the agent in this session, on the
  maintainer's leave of 2026-12-17 ("run the gates, you are allowed long
  runs for this session"; the host idle overnight). One command, about
  3.5 hours.
- Disposition: accepted — read 2026-12-18: the gate +10.6 ± 4.8 Elo over 6,000 games at `3+0.03`, the read at `10+0.1` +2.7 ± 10.8 nElo over 4,000 against its line of −9; no fault or time loss; theta baked (`7f8d772`, `bench 13` 1,951,663, the clock probe identical to the tune binary's under theta).
- **Kind:** the clock fit's gate, as RAR-R51's *How theta is gated* and
  its amendment 1 froze it and PROCESS's *SPSA go/no-go procedure* step 9
  states it: theta against the seeds on the tune binary; and beside it
  the read at `10+0.1` RAR-R51 froze in the same section, item 4.
  Evidence layer: Elo in games on the clock, on a tune build without
  PGO, both sides alike.
- **Research question:** does theta (RAR-R51, stopped quiet at 2,000
  iterations) beat the seeds the engine plays with, at `3+0.03`; and does
  it harm at `10+0.1`, where the tune did not play?
- **What the reading is for, frozen now:** whether theta is baked into
  the clock's seeds (an engine commit of its own) before E.17.3's gate,
  or the seeds stay.
- **Why this instrument, chosen before any game:** RAR-R51's amendment 1
  makes PROCESS's choice read theta's whole distance from the seeds: the
  start's Elo in RAR-R52 (+9.7 ± 5.9, start A) plus the tune's own read
  of its gain at the stop (+3.8 Elo, null SD 2.6), **+13.5**, which is
  +10 or more. So the gate is a fixed 6,000 games passing when its 95%
  interval excludes zero, not the `[0,3]` SPRT. Not chosen here;
  recorded.
- **Before this registration** (zero games of these arms):
  - *The tune* (RAR-R51, from start A, seed 2026121701,
    `local/tools/results/rar-r51-clock`) **stopped quiet at its first
    checkpoint, 2,000 iterations**, on 2026-12-18 at 04:45 after 60,000
    games: over the window 1,000 to 2,000 the largest |z| 2.59
    (`TmShortMtgRate`) against the familywise line 3.06, Σz² − n −1.7
    against 13.6; no fault, no time loss, no rail, no clamped arm. The
    runner's read is `spsa-read.txt` in the run directory.
  - *Theta's audit* (`tools/spsa_theta_audit.py … --at 2000`,
    `local/analysis/artifacts/e174-2026-12-17/theta_audit_2000.txt`):
    **no full-step mover, no rail, no reversal**; mean z² over the whole
    run 0.902 against a null mean of 0.997 (p 0.58). One coordinate
    reaches |z| 2 over the whole run, `TmOptScalePlyExp` (+2.27), which
    moved 0.82 of a step further from the seeds the way start A had
    already taken it (46,866 → 62,500 → 65,843): the tune reads the
    spending profile's steeper fall with the move number as still a
    little short, and nothing more. `TmTimeAdvantageMul`, which PLAN
    asks to be read against 1,000 (above it the cut can pass the whole
    optimum), ends at 912. No finding becomes a registration.

  | Coordinate | Seed | Start A | Theta | Steps from the start |
  |---|---:|---:|---:|---:|
  | `TmMtgCap` | 50 | 50 | 49 | −0.24 |
  | `TmShortMtgRate` | 500 | 500 | 526 | +0.56 |
  | `TmOptConstBase` | 29,869 | 27,000 | 27,882 | +0.31 |
  | `TmOptScaleBase` | 12,112 | 11,000 | 11,062 | +0.05 |
  | `TmOptScalePlyOffset` | 322,713 | 322,713 | 315,984 | −0.22 |
  | `TmOptScalePlyExp` | 46,866 | 62,500 | 65,843 | +0.82 |
  | `TmMaxConstBase` | 33,744 | 33,744 | 34,941 | +0.35 |
  | `TmMaxScaleCap` | 6,873 | 6,873 | 6,443 | −0.66 |
  | `TmTimeAdvantageMul` | 900 | 900 | 912 | +0.14 |
  | `TmFallingEvalPrev` | 230 | 230 | 237 | +0.31 |
  | `TmFallingEvalIter` | 110 | 110 | 112 | +0.15 |
  | `TmFallingEvalMin` | 576 | 576 | 558 | −0.41 |
  | `TmFallingEvalMax` | 1,728 | 1,728 | 1,680 | −0.31 |
  | `TmStableAtLow` | 639 | 639 | 616 | −0.38 |
  | `TmStableAtHigh` | 1,712 | 1,712 | 1,713 | +0.01 |
  | `TmStableMin` | 629 | 629 | 629 | −0.00 |
  | `TmStableMax` | 1,544 | 1,544 | 1,519 | −0.19 |
  | `TmReductionDiv` | 2,284 | 2,284 | 2,276 | −0.04 |
  | `TmChangesKeep` | 500 | 500 | 491 | −0.19 |
  | `TmInstabilityPerChange` | 2,229 | 2,229 | 2,207 | −0.10 |
  | `TmEffortAtHigh` | 714 | 714 | 701 | −0.19 |
  | `TmEffortMax` | 838 | 838 | 847 | +0.32 |
  | `TmIncreaseDepthShare` | 500 | 500 | 479 | −0.44 |

  Seeds from `tools/spsa_configs/config_e174clock.json`, the start from
  `config_e174clockA.json`, steps in each coordinate's tune step.
- **Arms:** one binary on both sides,
  `tools/test_engines/rarog-e174clock-tune.exe` (RAR-R51's binary,
  `0c1ba01`, `tune`, pext without PGO, SHA-256 `1D5CDAEF…0E9631A5`,
  `bench 13` 1,951,663 under any clock setting).
  - `e175theta`: the 23 options of
    `local/tools/results/rar-r51-clock/theta-2000.txt` (SHA-256
    `E14685C6…ADE644`), the checkpoint's rounded centres.
  - `e175seed`: the build's defaults, the engine's seeds.
  Why the seeds' binary and not start A's: amendment 1, so the gate
  measures what a bake changes.
- **Hypothesis:** the ported clock refitted on Rarog at `3+0.03` from
  RAR-R50's spending profile is worth Elo over the seeds.
- **Competing hypotheses:** (1) *the gain is start A's alone:* the tune
  moved no coordinate a step, so theta reads about start A's +9.7 and
  the tune added nothing measurable; (2) *fitted to the short control:*
  spending more early may cost at `10+0.1`, where the base is larger
  against the increment; (3) *no effect beyond noise.*
- **Interacting mechanisms / consumers:** the clock alone; the search's
  constants are theta of RAR-S149 (baked, `d47bfec`) on both sides.
- **Exposure before this registration:** RAR-R51's reads, RAR-R52's two
  matches, the tune's checkpoint read and an interim read at iteration
  970 (quiet, deciding nothing), the audit, and the two dry runs below,
  which play nothing. No game of these two arms has been played.

## PRE-REGISTERED PREDICTION

RAR-R51's, frozen 2026-12-17 and not moved here: theta over the seeds,
as the gate reads it, **+9 Elo, 80% band [+2, +20]**; the gate passes,
0.75. **At `10+0.1`: +4 Elo, 80% band [−6, +14]**; the harm line
crossed, 0.08. What theta does (read beside the gate): it spends at
least 1.03 times the seeds' time through move 20 (0.7); its median
lowest clock is under the seeds' (0.65). Nothing is added to it.

## The gate (frozen)

- **Run:** Colosseum `match`, **6,000 games**, `3+0.03` with a 20 ms
  margin, Hash 64, one thread, 14 at a time, the UHO book in random
  order, no adjudication, no tables, seed **2026121801**, directory
  `local/tools/results/rar-r53-gate`, `-CategoricalTuneBuild`. The
  runner is the pinned Colosseum CLI 0.6.0 (`8D24E00E…`, `3ae2fd2`).
- **Read:** the runner's final `Elo` line, whose ± is its 95% interval.
  **The gate passes when the interval's lower end is above zero**
  (estimate minus half-width > 0); otherwise it fails. Never changed
  after the first game; no early stop.
- **Validity:** every game a rules result; faults and time losses within
  the runner's allowance (60 of each for 6,000 games), reported with
  the result. Over the allowance, or an abnormal game, the run goes to
  the maintainer with its record.
- **Beside it, deciding nothing** (RAR-R51's item 6): `clock_read.py` on
  the gate's games, theta's time through move 20 and its lowest clock
  against the seeds'.

## The read at `10+0.1` (frozen)

- **Run:** Colosseum `match`, **4,000 games**, `10+0.1` with a 20 ms
  margin (`tools/colosseum/match-fixed-ltc.toml`), otherwise as the
  gate, seed **2026121802**, directory `local/tools/results/rar-r53-ltc`.
  It starts only after the gate has completed.
- **Read:** the runner's final `nElo` point estimate against the harm
  line **−9 nElo** (RAR-R51, item 4: at about 5.5 nElo of standard
  error a 5% false alarm at a true zero; it catches a true −10 with
  0.57, −15 with 0.86 and −20 with 0.98). Its Elo line is reported
  beside it. Validity as the gate's, its allowance 40 of each.

## Use of the readings, frozen

1. **The gate passes and the read at `10+0.1` is at or above −9 nElo:**
   theta is baked, an engine commit of its own: the 23 seeds in
   `src/search/params.rs` set to theta, and a fresh clean PGO build whose
   `bench 13` must read **1,951,663** and whose `tm_probe.py run` must
   equal the tune binary's with theta set, search for search. Its
   binary is in the candidate E.17.3 gates.
2. **The gate passes and the read at `10+0.1` is below −9 nElo:** theta
   is not baked; the seeds stay and both reads go to the maintainer
   (RAR-R51, item 4 and its falsifiers).
3. **The gate fails** (the interval reaches zero or below): the seeds
   stay and E.17.5 closes `NO_CHANGE`. The read at `10+0.1`, already
   played, is recorded and decides nothing.
4. The read at `10+0.1` never rescues a failed gate, and the gate is
   never played again.

## Full conditions

The driver `local/analysis/artifacts/e175-2026-12-18/run_r53.ps1`
(SHA-256 `CF7D2DB4…2CD53D62`) checks the binary's and theta's SHA-256,
refuses a directory that holds games, plays the gate and then the read
at `10+0.1`, and retries a start refused for a busy host once a minute,
before any game. Its `-DryRun` passed on 2026-12-18
(`dryrun_r53.log` beside it): the runner pinned, both fingerprints
1,951,663, the categorical waiver recorded, the resolved configuration
the policy's in every checked field. `check_dryrun_r53.py` beside it
read the two resolved configurations and found arm A carrying theta's
23 values exactly and Hash 64 and Threads 1, arm B Hash and Threads
only, one executable, `3000+30` and `10000+100` with a 20 ms margin on
both sides, 6,000 and 4,000 games, seeds 2026121801 and 2026121802, 14
at a time, no adjudication. The command:

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e175-2026-12-18\run_r53.ps1 -At 2000 -ThetaSha E14685C6F98C75D3EE8522437909B054E95340FCCF3226B22E86883993ADE644 -Instrument fixed
```

## The readings (2026-12-18): the gate passes, the read at `10+0.1` is above its line, theta is baked

Played by the agent with the registered command on 2026-12-18, on the
maintainer's leave of the night before, the gate from 04:53 to 06:00 and
the read at `10+0.1` from 06:00 to 08:41 local time, both to their full
count. Read by the frozen lines above; nothing was changed after a game.

**Identity, checked from the run records before the read:** both runs
`completed` with exit 0, `host_idle_waived` false, one executable on both
sides, `tools/test_engines/rarog-e174clock-tune.exe`, SHA-256
`1D5CDAEF…0E9631A5` in both manifests; arm A's command line carries
theta's 23 values exactly and Hash 64 and Threads 1, arm B Hash and
Threads only; seeds 2026121801 and 2026121802; the runner `8D24E00E…`.

### The gate: theta (`e175theta`) against the seeds (`e175seed`), 6,000 games at `3+0.03`

| | Read |
|---|---|
| Elo | **+10.6 ± 4.8** (95%), the interval +5.8 to +15.4 |
| nElo | +19.3 ± 8.8 |
| Pentanomial | [49, 614, 1497, 785, 55] |
| Theta's games | 1,610 won, 2,963 drawn, 1,427 lost |
| Faults, time losses | none, none (allowance 60 each) |

**The gate passes:** the interval's lower end, +5.8, is above zero.

### The read at `10+0.1`, 4,000 games

| | Read |
|---|---|
| nElo | **+2.7 ± 10.8**, against the harm line −9 |
| Elo | +1.4 ± 5.6 |
| Pentanomial | [19, 457, 1026, 485, 13] |
| Theta's games | 975 won, 2,066 drawn, 959 lost |
| Faults, time losses | none, none (allowance 40 each) |

**Above the line:** theta does no harm at `10+0.1` that this read can see,
and gains nothing it can see either.

### Beside the gate, deciding nothing (RAR-R51's item 6)

`clock_read.py` and `clock_low.py` on both matches'
games (`local/analysis/artifacts/e175-2026-12-18/r53_clock_read_gate.txt`
and `r53_clock_read_ltc.txt`):

| | `3+0.03`, theta | seeds | `10+0.1`, theta | seeds |
|---|---:|---:|---:|---:|
| Time through move 20, mean ms | 2,383 | 2,066 | 8,578 | 7,419 |
| Theta over the seeds | 1.153 | | 1.156 | |
| Mean ms a move, moves 1–10 / 11–20 / 21–30 / 31–40 | 132 / 106 / 78 / 53 | 113 / 94 / 76 / 58 | 478 / 379 / 268 / 169 | 405 / 337 / 270 / 204 |
| Lowest clock, median ms | 188 | 350 | 230 | 242 |
| Lowest clock, 1% / least ms | 87 / 78 | 119 / 109 | 64 / 57 | 64 / 58 |

Theta spends more in the opening and less after move 30, at both
controls; at `3+0.03` it runs its clock lower, never under 78 ms.

### The prediction, scored

| Frozen (RAR-R51) | Read | |
|---|---|---|
| Theta over the seeds +9 Elo, 80% band [+2, +20] | +10.6 | inside |
| The gate passes, 0.75 | passes | happened |
| At `10+0.1` +4 Elo, 80% band [−6, +14] | +1.4 | inside |
| The harm line crossed, 0.08 | not crossed | did not happen |
| Theta spends at least 1.03 times the seeds' time through move 20, 0.7 | 1.153 | happened |
| Its median lowest clock under the seeds', 0.65 | 188 against 350 ms | happened |

The tune's own read of its gain was +3.8 and start A's +9.7 over the
seeds: the gate's +10.6 is near their sum (+13.5) and near start A's
alone, so the competing hypothesis that the gain is mostly start A's
stands beside the hypothesis; the two are not separated by these reads.
`10+0.1` gains nothing measurable: the fit is a `3+0.03` fit, as
RAR-R51 says, and its slopes across controls are E.10's.

### Use, by the frozen rule 1

The gate passes and the read at `10+0.1` is at or above −9 nElo, so theta
is baked, an engine commit of its own, **`7f8d772`**: the 23 seeds in
`src/search/params.rs` set to theta (22 values move; `TmStableMin` rounds
to its seed) and the literal table of `scaled_defaults_equal_their_literals`
with them. Two tests changed before it, in their own commit
(**`badb547`**), each reading a constant it had assumed (the changes'
keep share of one half, the horizon of 50 moves); both pass at the
seeds. In the bake, `the_bounds_equal_the_reference`'s rows were the
reference's constants' and are the fitted constants' now, 16 of 28
moved, recomputed by `tm_rows.py`, a replay of `init` written apart from
the engine that reproduces all 28 reference rows at the seeds
(`local/analysis/artifacts/e175-2026-12-18/`); the engine's first
failing row under theta, (1248, 8040), was the replay's. Qualified on
the final tree: `cargo fmt --check`, `cargo clippy --all-features
--all-targets` without a warning, `cargo test` (405 passed) and
`cargo test --release` (406), the release `--lib` tests with `texel`
(175) and with `tune` (177), none failing.

The clean PGO build from `7f8d772` (`tools/test_engines/rarog-e175bake-pext-pgo.exe`,
SHA-256 `3651848D…F0ACC02`, `git_dirty` false) reads `bench 13`
**1,951,663 / EBF 2.216**, as registered: the clock moves no tree. Its
`tm_probe.py run` and the tune binary's with theta's 23 values set are
**identical**, 299 searches of 195,523,982 nodes, node for node, depth for
depth and move for move; the seeds' probe (E.17.4's sweep) differs from
the baked build on every search, so the probe separates the two clocks.

**Evidence layer:** Elo in games on the clock, both arms on one tune build
without PGO; the baked PGO build has played no game. E.17.5 is done; the
baked build is the candidate E.17.3 gates.
