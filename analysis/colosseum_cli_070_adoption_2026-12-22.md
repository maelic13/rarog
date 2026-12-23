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

## Three rules made one, on the maintainer's word

Repairs, compiler updates and null pairs; the wording is in `docs/rules/gating.md` and
PROCESS. Share of true effects rejected and mean games, simulated with normal
increments, 20,000 runs a cell; Basilisk's own simulation agrees within 0.01:

| Rule for a repair | true 0 | −5 nElo | −10 | −20 |
|---|---|---|---|---|
| Rarog's fixed read, 1,000 pairs, line −13 | 0.05, 2,000 | 0.15, 2,000 | 0.35, 2,000 | 0.82, 2,000 |
| `[-5,5]`, cap 1,500 (now, exposure under 2%) | 0.06, 2,914 | 0.20, 2,832 | 0.46, 2,576 | 0.93, 1,783 |
| `[-5,5]`, cap 6,000 (Rarog's case 3) | 0.33, 8,053 | 0.84, 6,089 | 0.99, 3,638 | 1.00, 1,824 |
| `[-10,0]`, cap 6,000 (now, the rest) | 0.04, 6,031 | 0.33, 8,060 | 0.84, 6,097 | 1.00, 2,432 |

A long symmetric SPRT asks whether a repair is good, not whether it harms, and throws
out a neutral one a third of the time. Repairs already decided stand as played.

`tools/diag/code_compare.py` is shared for the compiler rule. It reads Linux programs
too: two Linux builds of one source under names of different length differ in 3,919
bytes and read as the same instructions, and one changed constant is found.

## Four files of one image are still needed

Asked by the maintainer: is one build a side enough, now that the four are one image?
Read from the kept searches of 13 reads of the new kind with four files a side, 26
arms, two of them Basilisk's.

- A file keeps a speed of its own. In seven reads of one base pool on 2026-12-20 its
  second file was faster than its third every time, by 0.2 to 0.8%.
- Without the two arms holding a file about 1% or more off, the lasting spread between
  files is 0.13% (sd) and a cycle's noise in one file 0.38%. With them the lasting
  spread is 0.38%.
- One file a side against all four, over the 208 pairs: sd 0.52%, at most 2.81%.

| A side | sd of the difference | slow file |
|---|---:|---|
| 4 files, 2 cycles (now) | 0.21% | seen |
| 1 file, 8 cycles, the same reading time | 0.26% | not seen |
| 1 file, 2 cycles, a quarter of the time | 0.42% | not seen |
| 4 files, 6 cycles (now, extended) | 0.14% | seen |
| 1 file, 24 cycles, the same reading time | 0.21% | not seen |

The three builds saved cost 45 to 66 seconds a pool. The runner also gives no interval
with one file a side. So the pool of four stays.

### Why files of one image differ

Tested the same day on copies identical to the last byte, `bench 13`, one thread, the
files in random order on fixed cores. Other work ran on the host during part of the
second test and of the third; the quiet rounds alone say the same.

| Test | Result | So |
|---|---|---|
| The slow file of RAR-P83's closing read, search by search | about 3% slow in all of its 400 processes, evenly from first to last | no burst of the host |
| Windows' load address: four chosen addresses, four files at each | the groups level within 0.3%; files at one address up to 1% apart | not the address |
| A hard link to each of 16 files, which shares the file's pages in memory | the same speed as the file, r = 0.86 (0.83 on quiet rounds) | not the name |
| The same bytes written again | speeds changed, by up to 0.9%; chi-squared 74 over 16 files | not the bytes |

What is left is the physical memory the file was loaded into, which Windows keeps and
uses for every start. That is by elimination: the physical addresses were not read,
which needs an administrator's tool. The 3.5% case did not occur in 120 fresh copies
of six runs each, so that it has this cause is likely and not shown. Scripts and
timings: `local/analysis/artifacts/file-speed-2026-12-22/`.

## Two corrections

- PROCESS said since 2026-12-05 that a one-binary match gives per-move figures to
  the wrong side in half its slots. In 5,500 games of `rar-s146-theta`,
  `rar-m97-threads`, `rar-e88-cp` and `rar-r52-profile` the longest `t=` of each
  colour equals the journal's `charged_elapsed` maximum of that colour within 2 ms,
  with no exception, and `stats` reads `rar-m97-threads` at 4.09 times one thread.
  The warning is withdrawn; what RAR-S146's smokes saw is not explained.
- A pool of four builds is one image in four files since 2026-11-23 at the latest
  (RAR-P74): in three pools of 2026-12-20, 20 to 24 bytes of 2 million differ, all in
  the linker's stamps, and `.text`, `.data` and `.pdata` are identical. So a
  read's interval holds noise and each file's own placement, not differences in code.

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
3. *Python 3.15* with `chess`, `numpy` and `pytest`, which Ubuntu 24.04 does not
   carry; the tools passed on 3.12.
4. *Paths:* `book_source` in `tools/project.json`, the tablebases and the position
   store in commands.

On macOS the engine builds and is tested by CI and the runner plays, but no process
can be pinned, so gates are not to be trusted there (RAR-M48); there are no `pext` or
`avx2` tiers. The tools are prepared for it and have not been run on a Mac.

## Open

- Basilisk takes the tools up after its two registered runs on 0.6.0, on its own
  maintainer's word.
- Several copies of one binary in an arm: asked of the CLI when a read needs it (a
  Linux pool, or one binary by its options).
