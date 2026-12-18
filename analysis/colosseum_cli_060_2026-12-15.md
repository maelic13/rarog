# Colosseum CLI 0.6.0 checked against Rarog before its release

PLAN E.18's record, 2026-12-15. A pre-release build of Colosseum CLI 0.6.0
was run through Rarog's wrapper and tools to see whether every change since
0.5.0 works as Rarog expects. No engine source and no tracked tool changed;
the pinned runner stays 0.5.0. What is still owed before the CLI's release is
E.18.1's recovery tune (below, *Prepared*); what Rarog changes at adoption is
E.18.2's card.

## The build and how it was run

- `colosseum-cli 0.6.0-dev`, revision `566cca9` on `maelic13/colosseum-cli`
  master (the CLI's changelog section *Unreleased*), SHA-256
  D2362DBCE8000DE683FBA4F043EBFF73310A94E21315CAD5B253FEBA1BC6D0BB,
  8,542,720 bytes. A byte copy and a temporary pin naming it are in
  `local/tools/colosseum-0.6.0-dev-566cca9/`; `tools/colosseum/colosseum.pin.json`
  was not touched.
- Through `tools/colosseum.ps1 -CliPath <copy> -PinPath <temporary pin>`
  wherever the wrapper can express the run; directly with the CLI where it
  cannot (period clocks, interrupt tests, the recovery tune's off-policy
  surface). Every run directory, log and helper script is in
  `local/tools/results/cli060-preview/` (scripts in its `scripts/`), and the
  wrapper's manifests are `local/tools/results/colosseum_*_wrapper-*_20261215_*`
  and `colosseum_spsa_e17fit-dry_20261215_140941`.
- Engines: the gate builds `rarog-e164-pext-pgo` and `rarog-e162final-pext-pgo`,
  the tune builds `rarog-e17fit-tune` (E.17's) and `rarog-b23core-tune`
  (SHA-256 25467C63…, the build of Colosseum's recorded recovery tune), all
  from `tools/test_engines` or `tools/weather-factory/tuner`.
- Functional checks at 4 to 8 slots; not timed reads, and no figure below
  except the slot fill of the synchronous control is a measurement of
  speed.

## What was checked, and the result

| Change since 0.5.0 | Check | Result |
|---|---|---|
| Every wrapper guard | `tools/diag/test_colosseum_guards.ps1`, a copy that adds `-CliPath`/`-PinPath` to each wrapper call (the tracked suite takes neither) | 95 of 95 cases behave; every manifest names `0.6.0-dev`, D2362DBC… |
| Shared run machinery (refactor) | Real runs through the wrapper: a `3+0.03` match (40 games), a fixed-node match (20,000 nodes, 40 games), a capped `[0,3]` SPRT (24 pairs), a two-engine gauntlet (16 games), an SPSA smoke | All complete with the expected exit (the SPRT 4, "cap reached"); each recount of `games.pgn` agrees with the runner |
| A match's paired score in `results.txt` and `official_sample` | The two matches and the SPRT | `results.txt` opens with Elo, nElo and the pentanomial; `official_sample.pentanomial` holds [0, 2, 9, 9, 0] where 0.5.0 wrote zeros; `results.paired` present |
| Node-budget compliance | The fixed-node match | Both sides: budget 20,000, largest 20,100, 2,662 of 2,801 moves over; a count of the PGN's `n=` agrees (5,324 of 5,602 moves, largest 20,100). PGN `TimeControl "-"`, `WhiteNodeBudget` |
| SPSA overlap, its default | `spsa plan` at 11 shapes; the wrapper's dry run of E.17's production tune (`e17fit`, ceiling 6,000) | Every default is max(1, ⌈2 × slots / games per iteration⌉): 30×15 1, 32×14 1, 28×14 1, 64×30 1, 16×15 2, 32×32 2, 30×30 2, 14×15 3, 8×15 4, 6×15 5, 2×15 15. The production tune resolves `settings.overlap` 1 and passes the policy check. The wall time is games × seconds ÷ slots; `--overlap 0` reports the wave shape and its warning as before and writes no `overlap`; an overlap below twice the slots gives no estimate and names the smallest that fills |
| SPSA overlap, the rule | `scripts/check_overlap_journal.py` on the overlapped runs (overlap 2, 80 and 120 games) | Every game's `center_updates` is max(0, k − L); at most L + 1 iterations in flight; no game started before iteration k − L − 1 completed; iterations whole, in order, each game once. Control, the recorded synchronous recovery tune: slot fill 0.797, 4,912.6 games an hour |
| SPSA through the wrapper under overlap | `-Mode spsa -AllowShortRun` on E.17's 159-coordinate surface converted at ceiling 40, 4 games an iteration on 4 slots, checkpoints 20/30/40 | Overlap 2; the segment stopped at iteration 20 exactly (exit 6); `spsa_read.py` read it (STOP_QUIET, theta written); the manifest does not record the overlap |
| Stopping: abandon after the grace | `scripts/run_interrupt_test.ps1` (8 slots, 8 games an iteration, overlap 2), one Ctrl+C, `--stop-grace-secs 2` | Exit 6 2.08 s after it; 7 whole iterations kept (56 games); no engine process at exit or 2 s later |
| Resume after an abandon | The same directory, `--stop-after-iteration 15` | Replayed 7, played the abandoned iterations again, stopped at 15 (exit 6), 120 games; journal rule clean; `spsa read` integrity 0.0 against the checkpoint's and `result.json`'s centres; `spsa_read.py`'s move check 4.7e-13 |
| Stopping: default grace | One Ctrl+C at 4 committed iterations | The 2 in flight committed (6, so L more), exit 6 15.84 s later |
| Stopping: second interrupt | Two Ctrl+C | Exit 0.05 s after the second; 4 iterations kept |
| Stop before the first commit | Ctrl+C with no iteration committed, grace 1 s | Exit 6 after 1.08 s, `cancelled`, no tuned values (0.5.0: exit 3, `aborted`) |
| SPSA fault totals | The smoke's `checkpoint.json` and `status --json` | Both carry `engine_a`, `engine_b`, `time_losses_a`, `time_losses_b` and `infrastructure`. The fix adding the infrastructure count to the per-invocation total was read in the diff; no infrastructure fault was provoked |
| `spsa read` | Against `tools/spsa_read.py` on RAR-S149's run directory (1,529 iterations, 159 coordinates, window 529–1529), read-only | Equal within the reader's rounding: max \|z\| 3.4334, excess 26.99 (1.51 SD), a coordinate's SE 1.154 Elo, gain since iteration 0 29.73; every coordinate's z within 4.9e-5, centres, clamp shares and rounded values identical; faults equal; integrity 0.0. Null SDs at 40 draws read 9.08 and 6.61; at 400, the CLI's 7.03, 6.46 and 7.29 (seeds 1 to 3) against Rarog's 7.12, so sampling. RAR-S149's `checkpoint.json` and `games.jsonl` hashed the same before and after |
| `spsa status` (schema 2) | The smoke | Figures in place of the heuristics; the overlap stated |
| Moves-per-period clocks | Both sides of Rarog behind `scripts/uci_log_proxy.py`, which logs every line sent; 10 moves in 3 s, 8 games | On all 1,257 engine moves of 16 engine-games `movestogo` runs 10 … 1 and repeats; all 118 period ends refill the clock (base ≤ clock ≤ previous + base); no increment sent. PGN `TimeControl "10/3"`; no fault (`scripts/check_mpp_log.py`) |
| The same, without the relay | Rarog itself, 40 moves in 6 s, 32 games | No time loss, no fault |
| Period clocks through the wrapper | A dry run with `--a/--b-moves-per-period` in `-ExtraArgs` | Refused by the policy check: the resolved control is `MovesPerPeriod`, the policy expects `Increment` |
| `winc`/`binc` with a clock per side | Proxy match, A `3+0.03`, B `4+0.04`, 4 games | Every `go` reads `winc 30 binc 40` with A White (261) or `winc 40 binc 30` with B White (358). The PGN carries `WhiteTimeControl` and `BlackTimeControl` and no `TimeControl` |
| An EPD opening's move counters | The proxy's `position` lines; the production dry run | The book's counters reach the engine (`… w KQkq - 0 8`); `openings.move_counters` records 2,632,036 lines with FEN fields, all of the UHO book |
| Resume of a 0.5.0 EPD-book run | A copy of RAR-S149's directory | Refused live, exit 2, no game: stored configuration 43e98be7…, requested d2f7017d…. The dry run on the same directory passes, reads it as synchronous (wave shape) and does not say the resume will be refused |
| `book slice` and datagen | Datagen's opening sequence `tools/texel/data/phase_book_v1-s10403.order.epd` | Four-field EPD with no counters, so its games still start at `0 1` and datagen is unchanged, by inspection. `datagen.ps1` was not run: it reads the pin from a fixed path |
| Tournament interrupted at its last game | Not checked here (the CLI's own test) | — |

## What Rarog changes at adoption (E.18.2's card settles each)

1. **RAR-S149 and E.17 end on 0.5.0.** A 0.5.0 run directory from the EPD
   book is refused on resume by 0.6.0 (above), so E.17's tune and its gates
   finish on the pinned runner, and the re-pin follows E.17.
2. **`tools/spsa_read.py` counts clamps on the wrong centres under overlap.**
   `arm_clamped` (lines 236–239) builds iteration k's arms on `centres[k]`;
   with an overlap L they stand on `centres[max(0, k − L)]`
   (`settings.overlap` in `resolved-config.json`, or each game's
   `center_updates`). z, the excess, the gain and the move check do not use
   the arms and are unchanged. `tools/diag/test_spsa_read.py` needs an
   overlapped case.
3. **The wrapper and rule 7c.** The manifest does not record
   `settings.overlap` or the dry run's `overlap_shape`, and the policy
   check does not pin the overlap, so a rule-7c tune now runs at overlap 1
   without a word in its record. Rule 7c's 30 games on 15 slots was chosen
   to fill waves, which overlap no longer needs; the card says whether the
   shape stays and states the overlap rule 7c uses.
4. **Period clocks.** The wrapper refuses them (safe). A mode and run file
   for them are owed if Rarog is to play CCRL-shaped `40/x` reads on
   Colosseum (F.10's gate is CCRL 40/15).
5. **`tools/diag/loss_table.py`** reads `3+0.03` but fails on the new tag
   forms: a clock per side (no `TimeControl` tag, KeyError), fixed nodes or
   depth (`-`) and a period clock (`40/6`).
6. **Pre-release checks without editing the tree.** `datagen.ps1` and
   `test_colosseum_guards.ps1` take no `-CliPath`/`-PinPath`, so a candidate
   build cannot be qualified through them as the wrapper was here.
7. **The clock reads the game ply.** The port's time manager scales its
   bounds by the game ply (`src/search/timeman.rs`, the optimum and maximum
   scales), and under 0.6.0 a game starts at the book's move number (move 2
   to 9 on UHO, 98.2% of its lines at 5 to 9) where 0.5.0 started every
   game at move 1. Gates stay fair,
   both sides seeing the same, but a clock figure read on 0.5.0 (RAR-R49,
   RAR-R50, E.17.3's meter) is not comparable with one read on 0.6.0, and
   games an hour across the re-pin shift by about 3% on this book (RAR-M88).
   The card names which reads are re-based.
8. **Node budgets.** The port reports up to 100 nodes over a fixed-node
   budget on 95% of moves (above), where the old kernel never reported
   more than its budget (RAR-O09's preparation, 240 positions at 130,000).
   RAR-O09's validity rule for Rarog, no move over its budget plus one,
   would fail on it; the rule or the engine's stop check
   is to be settled before the next fixed-node read that uses it.
9. **Costs.** A rule-7c tune plays about 1.24 times the games an hour
   (Colosseum's check; E.18.1 measures it on Rarog's shape), so the hours
   priced for E.10's blocks and later tunes are re-priced.
10. **The request list** (`local/analysis/colosseum_requests_2026-11-13.md`):
    0.6.0 delivers requests 1 (overlap), 2 (move counters), 4 (period
    clocks), 11 (`winc`/`binc`), 12 (a match's score), 13 (node budgets) and
    the measurement half of 9 (`spsa read`); its changelog does not mention
    3, 5, 6, 7, 8 or 10. The list's status is restated.
11. **Small things.** A gauntlet's manifest line `pentanomial` reads zeros,
    as under 0.5.0 (RAR-M90's manifest), because a tournament's record keeps
    its pentanomials per pair; the wrapper can leave the line out. The
    wrapper's `-BaseMs` checks the run file's clock and does not set it.

## For the Colosseum CLI project

Nothing found that the CLI does wrong. One suggestion: a dry run against an
existing run directory resolves without saying whether the run would resume,
and the live refusal names only the two configuration hashes, not the field
that differs (here `openings.move_counters`). Every 0.5.0 EPD-book run will
meet it once.

## Prepared for E.18.1: the recovery tune at the default overlap

What Colosseum's own decision record (`docs/architecture/spsa-overlap-decision.md`
in the CLI's repository, *The default*) still owes: Phase 10 qualification
section 4's recovery tune at the default overlap, against the recorded
synchronous one, gated as 4c was. It can show a gross failure, not rank two
healthy tunes. The smokes above verify the mechanism; this verifies the
result, a detuned engine's strength recovered, and measures slot use over a
full tune at Rarog's shape.

The chain is `local/tools/results/cli060-preview/run_recovery_chain.ps1`
(SHA-256 22504E7B…; executed once with `-DryRun`, every step resolving). It
waits for an idle host before each step and tees the runner's output. Its
steps, each a new directory under `local/tools/results/cli060-preview/`:

1. `slotfill-g8`: the other branch of the default, 8 games an iteration on
   15 slots (overlap 4), 120 iterations, 960 games, about 10 minutes:
   `spsa rarog-b23core-tune.exe --tune colosseum-qual-recovery.toml --r-end
   0.03 --iterations 120 --games-per-iteration 8 --base-ms 3000
   --increment-ms 30 --margin-ms 20 --option Hash=64 --option Threads=1
   --book UHO_Lichess_4852_v1.epd --book-order random --placement auto
   --seed 1215008 --concurrency 15`.
2. `recovery-overlap`: the recorded tune's command with nothing changed but
   the runner: `--total-games 45000 --games-per-iteration 30` and
   `--seed 47`, the vector of `local/tools/results/colosseum-qual-recovery.toml`
   (CoreRfpLinear 105, CoreLmpSquare 2400, CoreFpLinear 165, CoreLmrQuiet
   4050; their own `min`, `max` and `c_end`). Its resolved configuration
   differs from the recorded one only in `settings.overlap` (1), the book's
   `move_counters` and the engine's path (the same bytes). About 7.5 hours
   at about 6,000 games an hour; the recorded run took 9.16.
3. `recovery-overlap-sprt`: `sprt --apply recovery-overlap/result.json
   --max-pairs 8000 --model normalized --elo0 0 --elo1 10 --alpha 0.05
   --beta 0.05`, `3+0.03` per side, the same book, `--seed 49
   --concurrency 14`: the recorded design (its dry run on the recorded
   `result.json` resolves exactly the recorded vectors). Minutes.
4. Optional, `-WithVsDefault`: the tuned vector against the engine's
   defaults, 2,000 games, seed 50 (recorded: +9.6 ± 10.0), about 25 minutes.

**Its lines, proposed here and frozen, with its prediction, at its
registration before any game:**

- *Integrity.* The tune completes 1,500 iterations with no fault; the
  journal rule holds (`check_overlap_journal.py`); `spsa read`'s integrity
  is exact and `spsa_read.py`'s move check passes.
- *The result.* The gate accepts H1. The recorded synchronous tune's gate
  accepted H1 at 252 pairs, +57.7 ± 22.4 Elo. H0 or the cap is a failure,
  reported to the Colosseum CLI project with its evidence (its own
  decision: a cost found there returns the default to 0). How far each
  coordinate travels back is evidence, not a criterion: Phase 10 found a
  per-coordinate criterion the wrong instrument at this budget.
- *Slot use.* Slot fill at least 0.95 over the tune and over the slot check,
  and at least 1.15 times the recorded synchronous run's 4,913 games an
  hour (5,650), with its confound named: the book's counters now reach the
  engine, which moves game length by about 3% (item 7 above).
- *Beside it.* `spsa read` and `spsa_read.py` on the finished tune: where an
  arm clamps, their clamp shares differ until item 2 is repaired.

If the CLI has moved past `566cca9` when E.18.1 opens, the checks in the
table that the change can touch run again on the candidate first (the
guards suite, the wrapper's runs, the interrupt tests, the period clock;
about half an hour), and the registration names the candidate's revision
and SHA-256.

E.18.1 ends with a report to the Colosseum CLI project: this record's table
and E.18.1's figures, what was verified and how. Its release follows, and
Rarog adopts the release (E.18.2 to E.18.4), never this build.
