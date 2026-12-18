# RAR-M98 — E.18.1: Colosseum CLI 0.6.0's pre-release build `566cca9` on Colosseum's recovery tune at the default overlap, with its gate and a slot check, for the CLI project before its release — REGISTERED 2026-12-15, before any game; PLAYED 2026-12-16: every frozen line met, the gate H1 at 289 pairs, +45.9 ± 18.8 Elo over the detuned start

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-15, before any game. The run is the
  maintainer's, one command, about 7.8 hours of an idle host, chained
  behind RAR-S149's resumed tune.
- Disposition: observation — played 2026-12-16: the overlapped tune completed 45,000 games with no fault and its journal rule clean, its gate accepted H1 at 289 pairs (+45.9 ± 18.8 Elo over the detuned start), slot fill 0.9998 and 6,154 games an hour, 1.25 times the synchronous run's; every frozen line met, and it is reported to the Colosseum CLI project as verified. It says nothing of Rarog's strength.
- **Kind:** a harness qualification for the Colosseum CLI project (PLAN
  E.18.1). It accepts nothing for Rarog's strength and changes no engine
  input and no tracked tool; the pinned runner stays 0.5.0.
- **Use:** the CLI project's release of 0.6.0 (PLAN, *Holds*): whether a
  tune that overlaps its iterations recovers a detuned engine's strength as
  the synchronous tune did, and what slot use it reaches at Rarog's shape.
  For Rarog, the games an hour re-price the tunes after the re-pin (E.17.5,
  E.10).
- **Earlier answers:** `analysis/colosseum_cli_060_2026-12-15.md`, the
  record of the build's cheap checks, which prepared this run and proposed
  its lines; RAR-M62 (30 games on 15 slots); RAR-M88 (the runners' speed).
- **The build:** `colosseum-cli 0.6.0-dev`, revision `566cca9`, SHA-256
  D2362DBCE8000DE683FBA4F043EBFF73310A94E21315CAD5B253FEBA1BC6D0BB, the
  byte copy and temporary pin in `local/tools/colosseum-0.6.0-dev-566cca9/`
  (hashed again 2026-12-15). It is the CLI's `master` on that day, local and
  remote, so the record's cheap checks stand and none is owed again.
  *Not in it:* the CLI's steps 5, 18 and 19 (placement for engines with more
  than one thread and the `nps` scaling sweep), on a branch not merged, and
  its open steps 6, 7 and 16.
- **The engine:** `tools/weather-factory/tuner/rarog-b23core-tune.exe`,
  SHA-256 25467C638E58615E7B13DD766EA51825B3AFFADDD2F3EAF7962B6023BD2FDA0E,
  the build of the recorded synchronous tune. It is not the port.
- **The control, played earlier:** Colosseum's Phase 10 qualification,
  section 4, `local/tools/results/colosseum-qual-recovery`: the synchronous
  tune of four detuned constants (`local/tools/results/colosseum-qual-recovery.toml`,
  SHA-256 FC276080…53129206), 45,000 games in 9.16 hours, 4,913 games an
  hour, slot fill 0.797; its gate accepted H1 at 252 pairs, +57.7 ± 22.4
  Elo (the record's figures).
- **Run:** `local/tools/results/cli060-preview/run_recovery_chain.ps1`
  (SHA-256 22504E7B…AE39030F), without `-WithVsDefault`: no use needs the
  read against the engine's defaults. Each step waits for an idle host and
  writes a new directory under `local/tools/results/cli060-preview/`. Its
  dry run on 2026-12-15 exited 0 with every step resolving
  (`local/analysis/artifacts/e171-2026-12-14/e181_chain_dry.log`):
  1. `slotfill-g8`: 8 games an iteration on 15 slots, overlap 4, 120
     iterations, seed 1215008; about 10 minutes.
  2. `recovery-overlap`: the recorded tune's command with nothing changed
     but the runner; 30 games an iteration on 15 slots, overlap 1, 1,500
     iterations, seed 47; about 7.5 hours.
  3. `recovery-overlap-sprt`: `sprt --apply` on the tune's `result.json`,
     nElo `[0, 10]`, alpha and beta 0.05, cap 8,000 pairs, 14 slots, seed
     49, the recorded design; minutes.

  ```powershell
  pwsh -NoProfile -File D:\code\rarog\local\tools\results\cli060-preview\run_recovery_chain.ps1
  ```

- **Validity:** the chain stops at a step that does not exit as a finished
  one, and the same command resumes it. The tune's resolved configuration
  differs from the recorded one only in `settings.overlap`, the book's
  `move_counters` and the engine's path (`scripts/diff_resolved.py`); any
  other difference and the run says nothing of the overlap.
- **The lines, frozen** (the record's, unchanged):
  - *Integrity.* The tune completes 1,500 iterations with no fault; the
    journal rule holds on both tunes (`scripts/check_overlap_journal.py`);
    `spsa read`'s integrity is exact and `tools/spsa_read.py`'s move check
    passes.
  - *The result.* The gate accepts H1. How far each coordinate travels
    back is evidence, not a criterion.
  - *Slot use.* Slot fill at least 0.95 over the tune and over the slot
    check, and at least 5,650 games an hour over the tune, 1.15 times the
    synchronous run's. Its confound: the book's move counters reach the
    engine under 0.6.0, which moves game length by about 3%.
  - *Beside it.* `spsa read` and `tools/spsa_read.py` on the finished tune:
    where an arm clamps, their clamp shares differ until the record's item
    2 is repaired.
- **Use of the reading, frozen:**
  - *Integrity holds and the gate accepts H1:* the overlapped tune is
    reported to the CLI project as verified, with the figures.
  - *The gate at H0 or its cap, or integrity broken:* a failure, reported
    to the CLI project with its evidence. By its own decision record a
    cost found here returns the default to no overlap; the decision is
    theirs.
  - *Slot use under a line, the rest holding:* reported as a shortfall
    against the CLI's own figure of 1.24 times. It does not fail the
    result.
  - It can show a gross failure of an overlapped tune. It cannot rank two
    healthy tunes, and says nothing of the CLI's steps after `566cca9`.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-15, before any game):** the
  tune complete with no fault and both journals clean, 0.9. The gate at
  H1, 0.9, inside 400 pairs. Slot fill at least 0.95 over the tune, 0.85
  (expected 0.97); over the slot check, 0.75. At least 5,650 games an
  hour, 0.85 (expected 6,000). *Basis:* the mechanism passed every smoke
  of the record; overlap 1 plays an arm on a centre one iteration old,
  small against a tune of 1,500 that started 10 `c_end` away; the CLI's
  own check read 1.24 times.
- **Most likely failure:** the slot check under 0.95 at eight games an
  iteration, or a disturbed host in a run of 7.5 hours.
- **Evidence layer:** the harness's behaviour, and games on a tune build
  of the compact kernel. No figure here is Elo for the port.

## RESULT — read 2026-12-16

The maintainer ran the chain behind RAR-S149's tune, which stopped at its
first checkpoint at 01:54 local time on 2026-12-16; the chain started at
01:55 and ended at 09:29 (`chain-summary.txt` stamps local time with a
`Z`). Every step exited 0. Nothing else ran on the host; no file of the
three run directories was touched before the chain ended.

**Identity, re-read after the run.** The runner's SHA-256 is D2362DBC…
C6D0BB, the tune file's FC276080…53129206, and the engine's hash
25467C63…2FDA0E stands in the control's run record, the tune's and the
gate's.

**Validity.** `scripts/diff_resolved.py`, the control's resolved
configuration against the tune's
(`local/analysis/artifacts/e181-2026-12-16/diff_resolved.txt`): the
overlap (absent to 1), the book's three `move_counters` leaves and the
engine's path, as registered, **and two leaves the registration did not
name**: `tune.path`, the same file moved under `local/` (its hash above),
and `execution.hash_memory.formula`, a label whose multiplication sign
became an `x`. Neither is played. The rule as registered named three
differences and was written too narrowly; it is not changed here. The
agent reads the run as valid and reports the two leaves with it.

| Line | Frozen | Read | |
|---|---|---|---|
| The tune completes with no fault | 1,500 iterations | 1,500 iterations, 45,000 games, 7.31 hours; no fault, no time loss, no rail, no clamped arm | met |
| The journal rule, the tune | holds | `check_overlap_journal.py` exit 0, problems none: every game's `center_updates` is max(0, k − 1), at most 2 iterations in flight, 15 games at once at most | met |
| The journal rule, the slot check | holds | exit 0, problems none: 120 iterations, 960 games, overlap 4, at most 4 iterations in flight | met |
| `spsa read`'s integrity | exact | worst deviation 0.0 against the checkpoint's centres and `result.json`'s after each of 1,500 iterations (tolerance 1e-6) | met |
| `tools/spsa_read.py`'s move check | passes | worst error 1.3e-13; the two reads agree on every figure both define (`compare_reads.py`, exit 0) | met |
| The gate | H1 | H1 at 578 games, 289 pairs, LLR 2.96 in [−2.94, 2.94]; no fault | met |
| Slot fill, the tune | at least 0.95 | 0.9998 (every slot busy for 0.9995 of the span) | met |
| Slot fill, the slot check | at least 0.95 | 0.995 (every slot busy for 0.987) | met |
| Games an hour, the tune | at least 5,650 | 6,154, 1.253 times the synchronous run's 4,913 | met |

**The tune.** From the detuned start 105 / 2,400 / 165 / 4,050
(`CoreRfpLinear`, `CoreLmpSquare`, `CoreFpLinear`, `CoreLmrQuiet`) it ended
on 20 / 2,650 / 108 / 2,792. The engine's defaults are 50 / 1,351 / 90 /
2,432 and the synchronous tune ended on 16 / 2,275 / 184 / 1,148: three
tunes of this start have three end points, which is the registration's
reason for making the gate the criterion and the travel evidence only.

**The gate** (`recovery-overlap-sprt/results.txt`): Elo +45.9 +/- 18.8;
nElo +70.0 +/- 28.3 over 578 paired games; Ptnml [8, 47, 119, 91, 24];
faults: none; time losses: none. 28 games finished after the boundary
and are kept outside the sample by the runner.

**By the frozen use:** integrity holds and the gate accepted H1, so the
overlapped tune is reported to the Colosseum CLI project as verified,
with these figures.

**What it does not say.**
- Whether the whole loss came back. The detuned start read −56.2 ± 10.2
  Elo against the defaults in September on the earlier runner
  (`local/tools/results/colosseum-qual-detune2`, 371 wins, 937 draws and
  692 losses of 2,000); the gate reads +45.9 ± 18.8 over that start. The
  intervals overlap, and a gate bounded at 0 and 10 nElo passes a partial
  recovery too. The read against the engine's defaults (`-WithVsDefault`,
  2,000 games, about 25 minutes) was not registered and was not played;
  the same chain command with that switch plays only it.
- Which of the two tunes is better: +45.9 ± 18.8 here and +57.7 ± 22.4
  for the synchronous one cannot be ranked.
- Anything of the CLI's steps after `566cca9`, or of Rarog's strength.
- The rate's confound stands as registered: under 0.6.0 the book's move
  counters reach the engine. Mean game length here was 8.77 s; the
  synchronous run's was not read again.

**Prediction, scored.** The tune complete with no fault and both journals
clean (0.9): yes. The gate at H1 inside 400 pairs (0.9): yes, at 289.
Slot fill at least 0.95 over the tune (0.85, expected 0.97): yes, 0.9998,
above the expectation. Over the slot check (0.75): yes, 0.995. At least
5,650 games an hour (0.85, expected 6,000): yes, 6,154. The named
failure, the slot check under 0.95, did not occur.

**Evidence.** The chain's logs, summary and the three run directories in
`local/tools/results/cli060-preview/` (`slotfill-g8`, `recovery-overlap`,
`recovery-overlap-sprt`); the reads of this section in
`local/analysis/artifacts/e181-2026-12-16/`.
