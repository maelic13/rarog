# Colosseum CLI 0.6.0 adopted: the card

PLAN E.18.2's card, 2026-12-16. It settles what Rarog changes to adopt the
released Colosseum CLI 0.6.0. It plays no games. It works from the
pre-release record `analysis/colosseum_cli_060_2026-12-15.md` (the
*record* below), E.18.1's RAR-M98, the release candidate's checks and the
release's changelog. E.18.3 makes the changes this card admits, and E.18.4
qualifies the re-pin.

## The released binary is the verified build

- **Release:** tag `v0.6.0` on `maelic13/colosseum-cli`, commit
  `3ae2fd2d0b4365dbc201c4a4fa17160f45f9ec90` ("Release 0.6.0"). Its tree,
  `086e6b8760d36be9a5e055ae2d1f6cc013b7893b`, is the release candidate
  `7b9d8031972de60258ae4314cd78ec2386f1fb66`'s; GitHub's API gives both.
- **Asset and executable:** `colosseum-cli-0.6.0-windows-x64.zip` is
  3,486,635 bytes, SHA-256
  5723F8D4C30BDC5DFB516279F7E7556C958C06E94A0BDEA87DB4CEBC320A3137. This is
  GitHub's asset digest, and the downloaded bytes hash the same. The
  `colosseum-cli.exe` inside is 9,515,520 bytes, SHA-256
  8D24E00E0D5D3A80D362CF12631FB9AB84B08C67C0A49C4A38CD651322E3C8E5. It
  prints `colosseum-cli 0.6.0 (3ae2fd2d0b4365dbc201c4a4fa17160f45f9ec90)`.
- **Byte comparison with the candidate:** the candidate's executable is
  the same size. 107 bytes differ, and every one is accounted for:
  - 76 are in two copies of the 40-character commit string (38 each; two
    characters happen to coincide);
  - 7 are in one `mov rcx, imm64` that holds the commit's last eight
    characters;
  - 8 are in the PE and debug-directory timestamps;
  - 16 are in the CodeView GUID.

  Nothing else differs, and `capabilities` differs only in its `build`
  line. Evidence: `local/tools/results/cli060-rc/release-v0.6.0/`, with
  `classify_diff.py`, `classify_diff.txt`, `imm_check.txt`, and
  `caps_rc.txt` beside `caps_rel.txt`.
- **What the candidate passed on 2026-12-16,** run through the wrapper
  with `-CliPath` and `-PinPath` on a staged copy
  (`local/tools/results/cli060-rc/rc-summary.txt`):
  - 95 of 95 guard cases;
  - a match, a fixed-node match, an SPRT, a gauntlet and an SPSA smoke,
    each recounted where the wrapper recounts;
  - the gauntlet's resolved configuration equal to `566cca9`'s;
  - every move's `c=` within 1 ms of the clock the moves imply;
  - `outside_share_max` in every game record;
  - `spsa read` equal to `tools/spsa_read.py` on RAR-S149;
  - RAR-S150's gate directory reported `refused` with the field named
    (`/openings/move_counters`);
  - the four-thread dry run placed on one logical CPU per core;
  - all 13 run files resolving.

  The first candidate, `3f0adae`, also passed the interrupt and resume
  tests, the period clocks with `movestogo` on every move, `winc`/`binc`
  from each side's own control, and the parity of `nps` against
  `nps_read.py`. That evidence is in its `rc1-3f0adae/`. The fix between
  the two candidates (`0ca334d`, a gauntlet run file's book, concurrency,
  placement and clock had been dropped) changed `tournament run`'s option
  handling and nothing those tests use.

## What Rarog changes, item by item

The numbers are the record's (*What Rarog changes at adoption*). Items 12 to
15 are new from the release's notes or from the maintainer's direction of
2026-12-16 to retire the tools 0.6.0 replaces.

1. **RAR-S149 and E.17 on 0.5.0:** settled. E.17.2 closed on 0.5.0
   (RAR-S150), so nothing open resumes a 0.5.0 run directory, and the
   *Holds* row waiting on it is resolved.
2. **`spsa_read.py`'s clamp shares under overlap:** admitted, by
   retirement. The tool's measuring half moves to the runner. Its figures
   come from `spsa read --json` (schema `colosseum-spsa-read-v1`): each
   coordinate's z, centre, rounded value, perturbation, distance to its
   bound, outward z and clamp share, plus the largest |z|, the excess, the
   cross-fitted gains with their null SDs, the faults and the replay
   integrity. The runner counts clamps on the centres the arms stood on,
   so the defect leaves with the code that carried it.

   What stays in `spsa_read.py` is rule 7c's: the familywise line, the
   verdict, the floor, the rails, the forecast and its scoring, the
   record, theta's files and `--accept-faults`. The forecast's ratio still
   needs the gain schedule (`spsa-schedule.json`) and the window's mean D²
   (`games.jsonl`), which the runner's read does not report. The tests
   read a saved `spsa read --json`, as they already read a saved
   `spsa history --json`.

   *Test:* the rewritten reader matches the old one's verdict, z, excess,
   gain, floor and theta on RAR-S149's directory at 2,000. Its tests
   include an overlapped run's read.
3. **The overlap in the wrapper and rule 7c:** admitted.
   - **Policy:** the wrapper's check requires `settings.overlap` to equal
     the runner's default for the shape. That default is
     max(1, ⌈2 × slots ÷ games an iteration⌉), so 1 at rule 7c's 30 games
     on 15 slots. The check refuses `--overlap 0` and any other value
     unless the registration names it (`-Overlap N`, recorded).
   - **Manifest:** it records the overlap.
   - **Rule 7c's shape stays at 30 games an iteration on 15 slots.** The
     stop rule's window, line, floor and forecast were set and read at
     that shape (RAR-S145, RAR-S149). Overlap 1 already fills the slots:
     RAR-M98 read 0.9998 at this shape. A smaller iteration would change
     what one iteration's score means and has no evidence for it.
   - **Rule 7c restated:** the tune runs at overlap 1. Iteration k's arms
     stand on the centres after k − 1 updates. z is unchanged, because
     the signs are drawn independently of the centres. Theta is still a
     checkpoint's centres, and a stop at K still ends at K
     (`--stop-after-iteration`, which the record's smoke and interrupt
     tests checked).
4. **A period-clock mode:** not admitted now. No registered read asks for
   `40/x` on Colosseum. F.10's gate, CCRL `40/15`, is its first use, and a
   mode is added at that registration. The wrapper keeps refusing a
   `MovesPerPeriod` control, which is safe.
5. **`loss_table.py`'s tag forms:** admitted. It reads the standard
   `TimeControl` (`3+0.03`), a side's own `WhiteTimeControl` and
   `BlackTimeControl`, the fixed forms (`-`, `0.1/move`) and a period
   clock (`40/6`, `40/6+0.1`). It keeps reading 0.5.0's form, since a
   resumed run's `games.pgn` holds both. *Test:* a case for each form.
6. **`-CliPath` and `-PinPath` for `datagen.ps1` and the guards suite:**
   admitted. With them, a candidate runner is qualified through Rarog's
   own tools without editing the tree, as the wrapper allowed here.
   *Test:* the suite run once through its new parameters against the
   re-pinned runner.
7. **The clock reads the game ply, so these reads are re-based:**
   - **RAR-R49's and RAR-R50's spending figures**, read on 0.5.0, where
     every game started at move 1. They are context and are not compared
     with any 0.6.0 read. E.17.4 already reads the port's spending again
     first.
   - **E.17.3's meter and every later clock figure** are read on 0.6.0
     only.
   - **Games an hour** across the re-pin may move by about 3% on the UHO
     book (RAR-M88). Read here, not measured.
   - **Gates and Elo reads stay comparable,** since both sides see the
     same counters. So no null pair is owed (E.18.4).
8. **Node budgets:** settled as a measurement rule; the engine is not
   changed.
   - **Why the port overshoots:** it checks its stop every min(512,
     budget ÷ 1024) calls of its poll (`src/search/manager.rs`,
     `check_time_manager`, Stockfish's own rule). A move can therefore
     report up to about one interval's nodes over its budget: on the
     record's fixed-node match, largest 20,100 at 20,000, on 95% of
     moves.
   - **What replaces RAR-O09's "budget plus one" for Rarog:** a
     fixed-node read's validity line for the port is no move over 1.01
     times its side's budget. The runner's `node_budget` figures (each
     side's largest and how many moves were over) are quoted in the
     wrapper's manifest for every `-Nodes` run.
   - **A tighter line** can be registered by a read that needs one.
     Another engine keeps the tolerance its own preparation measured.
   - *Test:* the manifest's line on the qualification's fixed-node match.
9. **Costs:** re-priced from RAR-M98, Rarog's tune shape on Rarog's host:
   6,154 games an hour at overlap 1, against 4,913 synchronous (1.25
   times).
   - A rule-7c segment of 1,000 iterations (30,000 games) takes about 4.9
     hours instead of about 6.1.
   - The first checkpoint (60,000 games) takes about 9.8 hours instead of
     12.2.
   - E.10's blocks, E.17.5 and later tunes are priced at this rate at
     their registrations.
   - The 3% that item 7 names can move it either way.
10. **The request list** (`local/analysis/colosseum_requests_2026-11-13.md`)
    is restated there:
    - **Delivered by 0.6.0:** 1 (overlap), 2 (move counters), 3 (Linux
      Arm and macOS Intel archives), 4 (period clocks), 5 (one logical CPU
      per core at more than one thread), 6 (host load recorded), 7 (the
      clock on every move), 11 (`winc`/`binc`), 12 (a match's score), 13
      (node budgets), and 9's measuring half (`spsa read`).
    - **Declined by design:** 9's verdict ("it states no verdict"), which
      stays in `spsa_read.py`, and 10's wait for an idle host ("no run
      waits for a quiet host"), which stays the wrapper's refusal.
    - **Open:** 8 (the conversion read).
11. **Small things:** admitted. A gauntlet's manifest leaves out the
    `pentanomial` line, which a tournament's record does not keep in one
    place. `-BaseMs` stays a check of the run file's clock, as its help
    says.
12. **Placement at more than one thread:** admitted.
    - **What changed:** 0.6.0's `--placement auto` gives a multi-thread
      engine one logical CPU per physical core, the fix RAR-M82 asked for.
      Rated multi-thread reads had needed an explicit CPU list.
    - **The wrapper's check:** under `auto` at Threads above 1, it now
      requires the resolved policy's
      `siblings = one-logical-cpu-per-core`, so an older runner cannot
      pass silently.
    - **The manifest:** it names the rule.
    - **Explicit lists:** they stay accepted.
13. **Host load during the run:** admitted, as a record.
    - **What 0.6.0 records:** each slot's share of CPU time taken by work
      that is not the run's engines (mean, 95th percentile and highest),
      and each game's highest share in its journal.
    - **The manifest:** it quotes the run's summary.
    - **The wrapper's refusal of a busy host before the run stays:** the
      runner records, it never refuses.
14. **`sprt --preset` removed:** no change. Neither the wrapper nor any run
    file uses it (checked with `rg`).
15. **Tools 0.6.0 replaces (the maintainer's direction, 2026-12-16):**
    - **Retired now:**
      - `tools/diag/nodes_per_move.py`: any `match` now writes `n=`, `t=`
        and `c=` on every move, and `stats` gives the nodes a move.
      - The measuring half of `tools/spsa_read.py` (item 2).
      - `tools/nps_read.py`'s game-position read, `--positions`: the
        runner's `nps --dir --positions-file --state cold
        --cold-init-depth 1` with the pools as `--a-build`/`--b-build`
        reads it. The parity read on 2026-12-16 agrees, on pools
        `2191ab2` and `9f3c512` at 186,000 nodes, two cycles. The arms'
        levels agree within 0.11%, and both reads accept the change
        (`nps_read.py` +1.21% [+0.77, +1.65], the runner +1.02% [+0.88,
        +1.15]), with no divergent search. `nps_read.py`'s pooled
        `bench 13 3` read stays, since it reads the engine's own `bench`.
        `nps_positions.py` stays and freezes the sets.
    - **Held for the maintainer's word:** the backup runners, which
      `docs/rules/measurement.md` keeps until a maintainer decision
      recorded there. These are fastchess and weather-factory's
      `tools/sprt.ps1`, `tools/spsa.ps1` and `tools/gauntlet.ps1`, their
      console filter `tools/watch.ps1`, the cross-check
      `tools/diag/colosseum_parity.py`, and `datagen.ps1 -Runner fastchess`.
      0.6.0 covers each of them, but whether Rarog keeps a second runner
      is a decision about independence, not about features.
    - **Kept:**
      - `tools/diag/colosseum_recount.py`, the independent recount.
      - The wrapper's idle refusal (item 13).
      - `tools/spsa_theta_audit.py` and `tools/spsa_config_to_colosseum.py`,
        which the runner does not do.

## For E.18.4

The re-pin's qualification:

- `setup_tools.ps1`'s two digests;
- the guards suite, through its new parameters;
- the wrapper's dry run of every mode;
- a real match, a fixed-node match, an SPRT and a tune smoke through the
  wrapper, with their recounts;
- a `datagen.ps1` run.

No null pair: item 7 gives the reason. The checkpoint names the new runner.

## Addendum, 2026-12-16: the maintainer widened the retirement

The same evening the maintainer directed that every tool Colosseum CLI 0.6.0
can replace be replaced, fastchess and weather-factory included, keeping the
better approach where Rarog's and the runner's differ. E.18.3 therefore also
made these changes, beyond item 15 above:

- **The backup runners are retired:** `tools/sprt.ps1`, `tools/spsa.ps1`,
  `tools/gauntlet.ps1`, `tools/watch.ps1`, `tools/diag/colosseum_parity.py`
  with its test and fixture, `tools/diag/test_sprt_limits.ps1`, and
  `datagen.ps1 -Runner fastchess` with the `datagen-v1` and `datagen-v3`
  contracts that only it ran. `setup_tools.ps1` stages the runner and the
  book alone, and `pyproject.toml` loses weather-factory's group. The
  runners' working folders moved to `local/tools/weather-factory/` and
  `local/tools/bin/fastchess.exe`, kept and not deleted: they hold old tune
  archives, and the old engines that RAR-M98's record names. Nothing open
  needed either runner. Their one remaining role was a second opinion on a
  surprising result, which is now brought to the maintainer and decided
  together, with no forced re-run (maintainer decision 2026-12-17; PROCESS,
  *Harness*). Basilisk's ponder-match tool is not adopted: no Rarog rated
  configuration plays ponder (maintainer decision 2026-12-17).
- **The idle check reads the host through the runner.** It calls
  `colosseum-cli host-load` in place of Rarog's own GetSystemTimes reading.
  The wire was proved live: eight spinning processes on 32 logical CPUs read
  25.5% against 25% expected, and the idle host read 0.6%. The wrapper's
  refusal of a busy host stays its own, since the runner never refuses.
- **`spsa_read.py` takes its statistics from the runner:** `spsa read --json`
  for the window and for each scored forecast's segment, and `spsa history`
  for the centres and clamp counts. Rarog's sign regeneration, gradient,
  cross-fitted gain, null and move check are gone; the runner checks the
  journal's replay instead.
  - *Parity at 2,000 on the eleven recorded tunes on disk:* every verdict,
    max |z|, excess, gain, coordinate's z, theta, rail, floor and forecast is
    identical. Only the null SDs differ, because the runner draws its own
    signs for them.
  - *Overlapped runs:* the clamp shares are the runner's.
  - *Not changed:* the rail rule keeps Rarog's reading of a centre near both
    bounds of a narrow range (either push outward), so it is not the
    runner's `outward_z`.
- **`loss_table.py` reads the runner's `c=`** where the PGN has it.
  Rebuilding the clock from `t=` drifts up to 76 ms over a game, the rounding
  of `t=` to whole milliseconds. Period refills were checked against `c=` on
  a 10-moves-in-3-seconds run.
- **Stale rows of `tools/README.md` go:** 34 rows named tools no longer in
  the tree. The retired ones are among them, and the rest left at earlier
  prunes.
- **Kept, with the reason:**
  - `nps_read.py`'s pooled `bench 13 3` read, because the runner cannot run
    an engine's `bench`;
  - `tools/diag/colosseum_recount.py`, which checks the runner and is not
    replaced by it;
  - `spsa_read.py`'s rule-7c layer, since the runner states no verdict;
  - `spsa_theta_audit.py` and `spsa_config_to_colosseum.py`, whose jobs the
    runner does not do;
  - the wrapper's guards.
- **The resume control in the guards suite:** it used a directory holding a
  seed and nothing else. 0.6.0's dry run reports such a directory refused, so
  the control now checks that the seed is carried before the runner refuses,
  and a new case requires that refusal.
