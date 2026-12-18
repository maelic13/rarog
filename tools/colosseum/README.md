# Rarog's policy on Colosseum CLI

Committed run files for Colosseum CLI, staged as `tools/bin/colosseum-cli.exe`
by `tools/setup_tools.ps1` from the revision and SHA-256 in
`colosseum.pin.json`. They hold the conditions every Rarog measurement shares,
so a command line carries only what belongs to one experiment: the engines, the
cap, the seed and the run directory.

**Run them through `tools/colosseum.ps1`**, which carries the guards: an idle
host, the runner pin, each engine's sidecar, build-flavour and compiler
equality, `-ExpectRevision` and `-ExpectBench`, the advertised options, the tune
surface against the binary and the horizon, a tune's overlap, a run directory
the runner would refuse to resume, and a field-by-field check that the
configuration Colosseum resolves is the policy below. It writes a manifest that
hashes every input and, after the run, quotes the run's host load and, for a
fixed-node read, each side's node-budget figures. After the run it reads the exit code as the command's
verdict (an SPRT's H0 exits 1 and a cap stop 4; only an invalid, cancelled or
failed run ends the wrapper), reads the faults from `colosseum-cli status
--json` and refuses any it cannot read, and recounts the pentanomial from the
PGN, oriented by the journal's sides, against the runner's own count. An
existing `-Dir` resumes at the seed it recorded.
Calling `colosseum-cli.exe` directly, as the examples below do, skips all of
that and is for inspection, not for a measurement anyone will cite.

The harness is qualified in its own repository (Colosseum PLAN Phase 10, GUIDE
10.9r: scale, verdict, ratings and the SPSA recovery test, with Rarog as the
validation engine). Rarog trusts a released binary and repeats none of it. A
null pair is owed here only on the trigger PROCESS names — a scheduler or
CPU-topology change on this host, never a re-pin of the runner (maintainer
decision 2026-10-22) — and `calibrate-null.toml` is what runs it.

| File | Workflow | Bracket or size |
|---|---|---|
| `common.toml` | inherited conditions only, never run alone | — |
| `sprt-default.toml` | the ordinary gate | `[0, 3]` nElo |
| `sprt-removal.toml` | a removal or simplification | `[-1.75, 0.25]` |
| `sprt-repair.toml` | a repair of unknown sign | `[-5, 5]` |
| `sprt-wide.toml` | a genuinely large prior, stated in the registration | `[0, 10]` |
| `match-fixed.toml` | a measurement with an interval, never an acceptance | 2,000 games |
| `match-fixed-nodes.toml` | a fixed-node diagnostic (`-Mode match -Nodes <n>`): speed and time management removed, the equal-node companion of an equal-time read; never an acceptance | 2,000 games |
| `match-fixed-movetime.toml` | a fixed time a move (`-Mode match -MoveTimeMs <ms>`): speed kept, time management removed; never an acceptance | 2,000 games |
| `match-fixed-ltc.toml` | the same at the direction-check control `10+0.1` (with `-BaseMs 10000 -IncrementMs 100`) | 1,000 games |
| `spsa-tune.toml` | a tune | horizon per registration |
| `calibrate-null.toml` | the null pair, on its trigger | 30,000 games |
| `gauntlet.toml` | a rating gauntlet against a fixed field | per event |

Shared conditions: `3+0.03`, Hash 64, one thread, the UHO book in random order,
no adjudication, a 20 ms time margin, `--placement auto` with one physical core
of headroom (at more than one thread, auto gives each engine one logical CPU
per physical core since 0.6.0, and the wrapper requires it; an explicit list of
game cores with a game core left free stays accepted), and engine processes
kept per slot in every mode, gauntlets and datagen included (`colosseum.ps1`
refuses anything else). Gates run 14 concurrent games; a tune runs 15, because
both perturbation arms share one slot, at the runner's default overlap (1 at
30 games an iteration on 15 slots), so no slot waits for an iteration's
slowest game.

Per-side limits and a foreign arm, `-Mode match` only: `-NodesB` gives arm B
its own node budget beside `-Nodes` (equal work between kernels that count
nodes differently), `-MoveTimeMsB` its own move time beside `-MoveTimeMs`.
`-ForeignB` declares arm B an engine with no sidecar: its SHA-256 and `id name`
go in the manifest, arm A's sidecar is required and carries `-ExpectBench` and
`-ExpectRevision`. Without it, an arm with no sidecar is refused in a gate or
a match.

## Running one

```powershell
./tools/colosseum.ps1 -Mode sprt `
  -EngineA tools/test_engines/<candidate>.exe -EngineB tools/test_engines/<baseline>.exe `
  -NameA candidate -NameB baseline `
  -MaxPairs <cap from RAR-M10> -Seed <n> -Dir local/tools/results/<experiment>
```

`-Bracket removal | repair | wide` picks the other three run files, `-Mode match`
a fixed-length measurement, `-Mode calibrate` the null pair, `-Mode spsa` a tune
and `-Mode gauntlet` a rating gauntlet. `-DryRun` stops after the checks.

The same run, called directly (no guards, no manifest):

```powershell
./tools/bin/colosseum-cli.exe --run-file tools/colosseum/sprt-default.toml `
  tools/test_engines/<candidate>.exe tools/test_engines/<baseline>.exe `
  --max-pairs <cap from RAR-M10> --seed <n> --dir local/tools/results/<experiment>
```

The cap, the seed and the directory stay on the command line: the cap belongs to
the registration in `docs/EXPERIMENTS.md`, and a seed is chosen and recorded per run.
Bounds, book and adjudication never change after games are seen.

`tournament` needs its command spelled on the command line, because its options
are parsed after the subcommand:

```powershell
./tools/bin/colosseum-cli.exe --run-file tools/colosseum/gauntlet.toml tournament run `
  --format gauntlet --engine <a>.exe --label "..." --rating <n> --fixed 2:<rating> ...
```

Inspect what a command will do before it plays anything, and keep the output
with the evidence:

```powershell
./tools/bin/colosseum-cli.exe --run-file tools/colosseum/sprt-default.toml `
  <a>.exe <b>.exe --max-pairs 40000 --seed 7 --dir local/tools/results/x --dry-run --json
```

## Tune surfaces

A registered surface lives in `tools/spsa_configs/config_<group>.json`. Convert
it once per horizon, because `c_end` is the perturbation at the end of the run:

```powershell
python tools/spsa_config_to_colosseum.py d76fit --rule7c --ceiling 6000
```

That writes `tools/spsa_configs/colosseum/<group>.tune.toml`, the coordinate
vector, and `<group>.run.toml`, which extends `spsa-tune.toml` and applies
`fixed_<group>.json` to both arms. `--check` fails when either file no longer
matches the JSON, so a surface cannot drift from its registration. Run a tune
with:

```powershell
./tools/colosseum.ps1 -Mode spsa -Engine tools/test_engines/rarog-d76fit-tune.exe `
  -ConfigGroup d76fit -Ceiling 6000 -Seed <n> -Dir local/tools/results/<experiment>
```

The wrapper re-runs `--check` before every tune, so a surface that has drifted
from its registration cannot be tuned by accident.

## The runner pin

`colosseum.pin.json` names the source revision and the SHA-256. Only the hash
can be enforced — a stripped release executable does not carry its revision —
so `setup_tools.ps1` and every wrapper run compare hashes and refuse a
mismatch rather than substituting a build. Since 2026-12-16 the pin is the
published release `v0.6.0` (`3ae2fd2`, whose `--version` names that commit, so
the pin holds the whole string; before it `cli-v0.5.0` at `8fa63cc` from
2026-11-01, `cli-v0.4.0` at
`9c72539` from 2026-10-22, `cli-v0.3.0` at `cb12cd3` from 2026-10-14,
`cli-v0.2.0` at `ca05dfa2` from 2026-09-25, and `cli-v0.1.0` at `40a15b1b`
from 2026-09-22):
its `archive` entry carries the
asset URL and the digest GitHub serves for it, checked on download, and the
top-level `sha256` is checked on the extracted executable. Re-pinning to a
later release is an edit to that one file.

The CLI has its own repository, `maelic13/colosseum-cli`, since 2026-11-14;
`maelic13/colosseum` is now the GUI. Releases there are tagged `v<version>`;
the `cli-v` tags above are the old repository's names for the same builds,
and 0.5.0 is the same asset, digest and size at the same revision.

The released 0.1.0 reported the same version string as the local build that
preceded it, so the hash is the only identity that separates builds; 0.2.0
reports its own version, and the hash stays the enforced identity. Each
re-pin is qualified the same way: `setup_tools.ps1` verifies both digests,
`tools/diag/test_colosseum_guards.ps1` passes, and the wrapper's `sprt`,
`match` and `spsa` dry runs resolve to policy in every checked field. 0.2.0
adds `spsa history` (the centre vector per iteration, read-only, live), the
`--seed-from` tune start (finished runs only; the wrapper's `-SeedFrom` since
2026-09-25, with its own source checks and manifest line; it does not expose it
yet), an option-drop warning kept in the run record, and resume reporting
fixes; its `history` output on the finished B.2.7 run rounds to that run's
`tuned-options.txt` on all 82 coordinates.

0.3.0 counts the start position for threefold repetition, as the Laws of
Chess do. It also keeps a tournament's engine processes per slot, as every
other command does, and writes engine input from one thread per engine. Its
re-pin was qualified as above (`test_colosseum_guards.ps1` 55/55 with the
new per-slot cases, dry runs of every mode). Beyond that, a 3,000-game
datagen pilot through `datagen.ps1` is identical to fastchess's in every
game. A 900-game fixed-node benchmark takes 28% less wall time than under
fastchess, while a full 569,664-game generation runs level with it (about
3,310 against 3,270 games a minute;
`analysis/c84_colosseum_datagen_gap_2026-10-14.md`).

0.4.0 changes reporting only: no game is played, paired, scored or tested
differently. A two-engine run's record (`run-record.json`, schema 6) keeps
under `results` each engine's games by colour, how the counted games ended,
faults and time losses by engine, and each engine's search: depth with and
without mate scores, nodes and milliseconds a move, nodes per second, and
the harness hold beside each move (`h=`) as percentiles with the moves over
the margin. `colosseum.ps1` copies them into the run's manifest, so a ledger
row quotes the runner's figures and nobody re-derives them from `games.pgn`.
A tournament's record adds every pair (W/D/L, Elo with its interval, the
pentanomial) and the standings, and `datagen.ps1` keeps the termination
counts. Two sides with one name, as in a categorical match, share one search
line because the PGN names them alike. A tune now counts the iterations on
which each coordinate's arm was clamped at a range end (`result.json`
schema 4, `tune_audit`), and its dry run lists `rail_warnings`, the
coordinates whose first arms `seed ± c_0` already leave the range. The
wrapper records both in the manifest and `spsa_block_rule.py` printed the
clamps beside its verdict (the block rule retired 2026-11-13 with the blocks;
`spsa_read.py` reports each coordinate's clamped share at every checkpoint). Neither is a refusal. The re-pin was qualified as
above: both digests through `setup_tools.ps1`, `test_colosseum_guards.ps1`
58/58 with the new reporting cases, a real `match` and an `spsa` dry run
through the wrapper, and a `datagen.ps1` run. No null pair was played: a
re-pin owes none. No fastchess cross-check was run either: a release that
changes reporting only owes none (maintainer decisions 2026-10-22;
PROCESS, *Harness*).

0.5.0 also changes reporting only. Every count is in games: an SPRT's
progress, cap, post-terminal evidence and the game at which a boundary was
reached, and `--progress-every`, now 20 games by default, the old 10 pairs.
The console keeps each command's short report and names `results.txt` in the
run directory, which holds the colour split, terminations, faults and
search as text; `run-record.json` and every JSON interface are unchanged.
The wrapper adds `results_file:` and the file's hash to the manifest, prints
its path at the end and states the cap and the pairs in games. Two sides of
one name, which the wrapper never plays because the arms' names must differ,
are reported as `name (A)` and `name (B)` with one search line each; under
0.4.0 they shared one. The re-pin was qualified as before: both digests
through `setup_tools.ps1`, `test_colosseum_guards.ps1` 69/69, a fixed-node
`match` and a capped `sprt` through the wrapper (each recount of
`games.pgn` agreeing), an unlabelled one-binary `match` whose recount and
manifest lines keep the two sides apart, and a `datagen.ps1` run. No null
pair or fastchess cross-check was owed.

0.6.0 changes what Rarog plays and reads. A tune overlaps its iterations
(1.25 times the games an hour on Rarog's tune shape, RAR-M98); an EPD book's
move counters reach the engines, so a clock figure read on 0.5.0 is not
compared with one read on 0.6.0, while gates stay fair (E.18.2's card); each
move's comment ends with the mover's clock after it (`c=`) and the
`TimeControl` tag has the standard form, both read by `loss_table.py`; a run
record keeps the host load and a fixed-node run each side's node budget; and
`spsa read` reports a tune's gradient figures, on which `spsa_read.py` now
gives rule 7c's verdict. `nps` reads the game positions and the thread
scaling. Before its tag the release candidate was checked through Rarog's
tools (95 of 95 guard cases, every wrapper mode, the interrupt tests, the
period clocks, the per-move clock to 1 ms, `spsa read` against Rarog's reader,
`nps` against `nps_read.py`), and the released executable differs from it only
by the commit compiled into it. The re-pin was qualified on 2026-12-16 (E.18.4,
`local/tools/results/e18-repin/`): both digests through `setup_tools.ps1`,
`test_colosseum_guards.ps1` 100/100 with the overlap and refused-directory
cases, the wrapper's dry run of every mode (four SPRT brackets, four match
kinds, four threads, a null pair, the production tune at overlap 1, a
gauntlet), a real `3+0.03` match, a 20,000-node match, a capped SPRT and a
gauntlet through the wrapper (each recount agreeing, no fault), a tune smoke
read at its checkpoint through the runner's `spsa read`, and a 64-game
`datagen.ps1` run. No null pair was owed.

## Retired: fastchess and weather-factory

`tools/sprt.ps1`, `tools/spsa.ps1`, `tools/gauntlet.ps1`, `tools/watch.ps1`,
the parity checker and `datagen.ps1 -Runner fastchess` were retired with the
two runners on 2026-12-16 (maintainer direction, PLAN E.18.3), when Colosseum
CLI 0.6.0 did every job they did. PROCESS's *Harness* section says how a
surprising result and a re-pin are checked without a second runner. The one
implementation of every guard stays in `tools/harness_common.ps1`.
