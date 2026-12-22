# Colosseum CLI 0.7.0 adopted, with one set of tools for two engines

2026-12-22, a between-units change on the maintainer's direction of that day:
adopt the released 0.7.0 for speed reads and everything else it does, remove the
scripts and calculations of our own that it replaces, and use the same major tools
as Basilisk, on one agreed approach. The same day: what is rewritten is Python and
runs on Linux too. No strength or speed was measured. PROCESS, *Harness* and
*Speed reads*, hold the procedures; this is why they are what they are.

## The runner

- `v0.7.0` of `maelic13/colosseum-cli`, commit
  `cab6d1045ca05a757e1f5923cd61b938aceb1976`. The Windows x64 archive is SHA-256
  730888658CF4B8F691FDE08AF89D2CFD6ABCFE8971256840A2B06FF0B8C6DD80, its program
  EA16D94DA23A63D9254CDE99FB0CC3FD52B8BAA48322C37C92B75406905957DA. Both archives'
  hashes are the digests GitHub serves; the Linux build's are in
  `tools/colosseum/colosseum.pin.json`.
- Games are played, scored and placed as in 0.6.0 (the CLI project's reading of its
  own changes, 2026-12-21), so by the maintainer's decision of that day the re-pin
  owed the digests, the tools' tests and dry runs, and no further read.

## What went, and what does its job

| Was Rarog's | Now |
|---|---|
| `nps_read.py`, the read of `bench 13 3` | `colosseum-cli nps`, by `tools/nps.py` |
| `colosseum_recount.py`, run after every match | `colosseum-cli stats`; the report is trusted (2026-10-21) |
| The CPU topology read through the Windows API and `lscpu` | `colosseum-cli capabilities` |
| The parser of an engine's UCI options | `colosseum-cli engine inspect` |
| The manifest's copy of the results, 90 lines of formatting | `results.txt`, with speed and depth by side and by fifths since 0.7.0 |
| Four-thread speed ratios worked out by a script a study | `stats`, `sides` |
| Sixteen run files | Arguments, from constants in `tools/colosseum.py` |
| Generated tune files kept in Git | Made from the registered surface for each run |
| fastchess's opening order written out for Colosseum | The runner's own seeded order, `--book-start` |
| `colosseum.ps1`, `harness_common.ps1`, `setup_tools.ps1`, `datagen.ps1`, `build_test.ps1`, `nps_build_pool.ps1`, `spsa_config_to_colosseum.py` and their tests | `colosseum.py`, `harness.py`, `setup_tools.py`, `datagen.py`, `build_test.py`, `nps_pool.py`, `spsa_surface.py` and theirs |

What the runner does not do stays: the verdicts of rule 7c and of a speed read, a
build's sidecar against the registration, the refusal of a busy host, and the
conversion count.

## What the two projects agreed

Agreed between the two projects' sessions on 2026-12-21 and 2026-12-22; nothing had
to be referred for a decision.

- **From Basilisk:** the gauntlet's strictness (every engine by hash or bench, its
  options and place checked), faults of a foreign engine allowed up to 1% of its
  games, SPRT bounds checked as resolved, cyclic and ponder controls, a pause at a
  checkpoint, Welch's interval, the loaded read and its cohort, 15 games at once.
- **From Rarog:** a tune as a mode of the one wrapper, its surface checked against
  the binary, fixed nodes and move time, the game positions, the two-step rule.
- **The removal bracket is `[-5, 0]`.** Rarog's `[-1.75, 0.25]` came from fishtest
  and no gate of ours used it. By Wald's approximation at alpha = beta = 0.05 a
  removal that costs nothing needs about 12,800 pairs against 95,000, and a true
  −2.5 nElo passes 0.50 of the time against 0.01. That is the price.
- **Our own time losses** void a run above 0.5% of an engine's games in every mode;
  Basilisk's gauntlets had allowed none.
- **A slow build or disturbed cycles** void a speed read (PROCESS). Read again by
  this rule, RAR-P83's closing read of game positions is a REPEAT: one build of
  eight was 3.43% under its arm's median. Its `bench 13` reads, which decided, are
  not touched.
- **Tune shapes:** rule 7c's stays the only named one.
- **The tune reader** is Basilisk's form, which takes every figure from the runner,
  with neutral names; Rarog's also read the journal and the history. The shared one
  gives the verdict, lines, forecast, gain and theta of all 12 recorded reads of nine
  tunes of the two projects.
- **No list of hashes holds the files together** (maintainer, 2026-12-22): agreement
  and a diff do.

## Two corrections

- PROCESS said since 2026-12-05 that a one-binary match gives per-move figures to
  the wrong side in half its slots. In 5,500 games of `rar-s146-theta`,
  `rar-m97-threads`, `rar-e88-cp` and `rar-r52-profile` the longest `t=` of each
  colour equals the journal's `charged_elapsed` maximum of that colour within 2 ms,
  with no exception, and `stats` reads `rar-m97-threads` at 4.09 times one thread.
  The warning is withdrawn; what RAR-S146's smokes saw is not explained.
- A pool of four builds is one image in four files since 2026-11-23 at the latest
  (RAR-P74), so the interval of a speed read holds process noise only.

## How it was checked

- 33 tests of the harness (six of them dry runs of every mode with staged builds),
  11 of the speed read's rule and the pools, 16 of the tune reader, 5 of the theta
  audit.
- Short real runs of each mode on Windows, for the tools and not for a number:
  a match at fixed nodes, a capped SPRT, a null pair, a ponder match, a gauntlet
  of three, a tune of six iterations with its read, two disjoint corpus segments
  sharing no opening, both speed reads with tiny budgets, and a match interrupted
  and resumed at its seed.
- On Linux (WSL 2, Ubuntu 24.04, Python 3.12), from a fresh clone: the engine's 32
  test suites; the PGO and tune builds, both at the fingerprint 1,951,663; staging; a
  match by options, four threads against one (3.89 times), an SPRT, a null pair, a
  tune with its read and audit, a corpus; every test in `tools/diag`. Nothing there is
  a measurement: under WSL the outer system decides the cores.
- The tune file made from `config_e93lbblock.json` has the committed file's
  parameters. The speed rule gives Basilisk's two loaded reads of 2026-12-21 the
  figures their own session reported: +2.72% [+2.22, +3.22] and +2.69%
  [+2.04, +3.35], both met.

## Linux and macOS

Asked by the maintainer on 2026-12-22, who may leave Windows. What stands between
Rarog and Linux:

1. *Speed reads.* A pool's builds are the same bytes on Linux, and the runner refuses
   them (`nps_pool.py` too). The replicates of one binary asked of the CLI project
   would settle it.
2. *Opponents.* The kept engines are Windows programs. Stockfish 16 HCE and Basilisk,
   the two still played, build on Linux; their readings start afresh. A closed
   one (Houdini, Fritz, Rybka, Critter, Komodo, Dragon) needs a Linux version of its
   own or Wine; that was not looked into.
3. *`tools/diag/code_compare.py`* reads Windows programs only; the next Rust update
   needs it.
4. *Python 3.15* with `chess`, `numpy` and `pytest`, which Ubuntu 24.04 does not
   carry; the tools passed on 3.12.
5. *Paths:* `book_source` in `tools/project.json`, the tablebases and the position
   store in commands.

On macOS the engine builds and is tested by CI and the runner plays, but no process
can be pinned, so gates are not to be trusted there (RAR-M48); there are no `pext` or
`avx2` tiers. The tools are prepared for it and have not been run on a Mac.

## Open

- Basilisk takes the tools up after its two registered runs on 0.6.0, on its own
  maintainer's word.
- Several copies of one binary in an arm: asked of the CLI when a read needs it (a
  Linux pool, or one binary by its options).
