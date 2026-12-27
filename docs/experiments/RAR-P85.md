# RAR-P85 — Rarog's own Syzygy prober in place of Fathom: the same answers, and its speed — REGISTERED 2026-12-27, before any of its code

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-27 by the agent, at the maintainer's direction of
  that day: write the tablebase prober in Rust inside Rarog and remove Fathom with
  everything that exists only for it. Zero games.
- Disposition: open — every registered read is taken (2026-12-27) and awaits the maintainer's
  decision: equality passes, both engine speed reads pass, the WDL probe rate against Fathom
  is not resolved.
- **Kind:** implementation with deterministic qualification, then performance
  qualification. Evidence layers: equality of tablebase answers, probes a second, nodes a
  second. None of them is Elo.
- **Use:** the maintainer decides from it whether the new prober replaces Fathom and
  Fathom leaves the tree.
- **Plan:** [`analysis/native_syzygy_2026-12-27.md`](../../analysis/native_syzygy_2026-12-27.md)
  holds the research, the design, the stages and the tests. This record holds what is
  measured, the rules and the predictions.
- **Baseline / candidate:** `master` at `e79a0aca`, `bench 13` 1,951,663. The candidate is
  the branch `syzygy-native`. The last commit that links both probers is named here when
  it exists; the equality reads and the probe-rate read are taken at it, the speed reads
  at the head.
- **Hypothesis / proposed mechanism:** a prober on Rarog's own board gives Fathom's
  answers on every table and is not slower. The decoding is the same work; the rest is
  less: no copy of the board across the FFI, no second move generator, no recount of the
  men at every table probe.
- **Competing hypotheses:** it is slower, because the board's make and unmake cost more
  in the capture search than Fathom's small copied position, or because bounds checks sit
  in the decoder's loops. It is wrong in a corner only larger tables hold: wide DTZ
  values, three or more leading pawns, five men of one kind, an index past 32 bits.
- **Interacting mechanisms / consumers:** the root ranking, the in-search WDL probe and
  the transposition table entries it writes, the variation's walk, the clock check after
  a probe, `tbhits`, the loader's notice.
- **An earlier decision this follows:** D.9 closed the port `NO_CHANGE` on 2026-11-25,
  for a crate with its own move generator and a board conversion at every probe, and
  named a maintainer decision among its triggers. That trigger fired; the crate's three
  costs do not apply to code written on Rarog's board. D.9's "cheapest test then" is the
  equality read below.

## The gate

A replacement that must not change a move: gating.md's first repair class, no games.
Its proofs are the unchanged `bench 13`, which loads no tables and so cannot reach the
prober, and the equality read, which covers what the bench cannot. CCRL plays with 4- to
6-man tables and Rarog's pools with none, so no gate Rarog plays would see this code.

## The reads

1. **The fingerprint.** `bench 13` after every engine commit on the branch.
2. **Equality with Fathom**, both probers in one test binary, `RAROG_SYZYGY_PATH` at a
   real set. For every table under the path, at least 100,000 sampled legal positions
   with both sides to move, and every legal position of the 3-man tables; for tables with
   pawns on both sides at least one sample in twenty carries an en-passant square the
   board keeps. Compared: the position's WDL, and every legal move's distance from the
   root, the list Fathom's root probe returns. On the MacBook the 3-, 4- and 5-man set
   (290 files); on the x64 host the 6-man set and the 7-man tables the maintainer selects.
3. **A second answer key.** Stockfish's prober at `feb944e2`, through a driver of ours
   (`tools/syzygy_oracle/`), on the same positions: its WDL and its single-position DTZ
   against the new prober's.
4. **Probe rate**, `benches/syzygy.rs`, one thread, warm tables, the host idle: WDL probes
   a second and root move lists a second, Fathom and the new prober in one binary on the
   same positions, with their sums required to agree. Stockfish's prober through the
   driver as a third arm, built without PGO as the bench is. First the instrument: each
   prober against itself.
5. **The ordinary speed read, without tables** (PROCESS, *Speed reads*): a pool of
   `master` against a pool of the head, `python tools/nps.py read --no-regression`.
6. **The same read with tables:** `SyzygyPath` at the 6-man set given to both arms by
   `--base-option` and `--cand-option`. Of the read's 200 positions, 19 have six men or
   fewer and 12 more have seven or eight.
7. **A diagnostic, where the oracle can be built:** node parity against it on tablebase
   roots with the same `SyzygyPath`. It answers whether Rarog uses the tables as
   Stockfish does, which so far is code reading only. It accepts nothing.

## Rules, fixed before any code

- **Equality.** Accepted with no difference unexplained on every table read. A
  difference that is not a defect of the new code stops the work: the second answer key
  says whether Fathom is wrong, and a deviation from Fathom gets its own commit and the
  maintainer's decision. One difference is by construction and is not counted: with an
  incomplete set the new root ranking can answer where Fathom's root probe failed,
  because it does not read the root's own DTZ value.
- **The fingerprint.** Any other count than 1,951,663 stops the work.
- **Probe rate, the instrument.** Good when each prober against itself is within ±1.5%.
  If not, repeated once; failing again, the read is recorded as unable to resolve the
  question.
- **Probe rate, WDL, the new prober against Fathom.** No loss at −3% or better. A loss at
  −8% or worse: the prober is profiled and repaired before Fathom is removed, and read
  again. Between: reported, and read 6 decides.
- **Probe rate, the root list and the Stockfish arm.** Reported, with no verdict. If
  Stockfish's WDL rate is more than 10% above the new prober's, a follow-up to find the
  cause is proposed to the maintainer.
- **Reads 5 and 6.** PROCESS's `--no-regression` verdict, unchanged: `PASS` is required
  of both. `FAIL` stops the work. A read the rule does not judge is repeated once as
  PROCESS says and then goes to the maintainer.
- **Seven men.** Only the selected tables are read. The record names them, and says that
  the rest of the 7-man set is untested.

## Prediction

Frozen 2026-12-27, before any of the prober's code exists.

| Quantity | Predicted | 90% interval | Probability |
|---|---|---|---|
| `bench 13` after every engine commit | 1,951,663 | | unchanged 0.98 |
| A difference found at 6 or 7 men after the 5-man set is clean | | | 0.20 |
| A real defect found in Fathom | | | 0.03 |
| Stockfish's prober and Fathom disagree somewhere | | | 0.03 |
| WDL probes a second, new against Fathom | **+10%** | −15% to +40% | no loss 0.75, a loss 0.10 |
| Root lists a second, new against Fathom | **+20%** | −20% to +80% | |
| WDL probes a second, new against Stockfish's | **+15%** | −15% to +60% | new at least equal 0.70 |
| Read 5, without tables | **0.0%** | −0.6% to +0.6% | `PASS` 0.90 |
| Read 6, with tables | **+0.1%** | −0.8% to +1.0% | `PASS` 0.85 |

Basis. The new prober skips the board's conversion, Fathom's own move generation and the
ten popcounts Fathom spends on the material key at every table probe, and pays for the
board's full make and unmake in the capture search; which of the two weighs more is not
known, hence the wide interval. Stockfish's capture search has no window and its make is
heavier, but it is built by another compiler, so confidence there is low. Read 5 changes
no code the bench or a search without tables runs; what can move it is code placement
(Basilisk's BAS-P20 read −0.58% on identical hot code). Read 6 sees the prober only in
the positions that reach the tables.

Most likely failure: a defect in a path that only 6- or 7-man tables hold. Second: the
capture search slower than Fathom's because of the board's make.

## Conditions

- **Hosts:** the MacBook (Apple M4) for the implementation and the 3- to 5-man equality
  read; the x64 host for the 6- and 7-man equality reads and every timed read. No number
  timed on the MacBook is a result of this record.
- **Toolchain:** Rust 1.100.1, the pinned one. The runner is the pinned Colosseum CLI.
- **Stockfish** at `feb944e2`, read and built from a clone under `local/`, never tracked.
  The driver is Rarog's own file; the record names its SHA-256 when it exists.
- **Tables:** the standard Syzygy sets. The paths on each host are recorded with the
  runs.

## Added after the freeze, before any code (2026-12-27)

The prediction above stands as frozen. Three things are added.

- **Evidence found later the same day.** Stockfish's capture search had a window until
  its rewrite of 2016-11-05 (`c0bb0415`), which dropped it and reported equal speed on a
  tablebase bench and in a 5,000-game match. That speaks for a small difference between
  the two capture searches, so for the lower half of the interval of the Stockfish arm.
- **A rule for the Stockfish arm's other side.** If Stockfish's WDL rate is more than
  10% below the new prober's, a follow-up is proposed to the maintainer: the window
  patched into Stockfish alone, the patch under `local/`, read in Stockfish against
  itself. The three-arm read cannot say what the window is worth to Stockfish, since the
  arms differ in compiler and in the board's make as well; only that follow-up could
  support offering it upstream.
- **A `master` that moves.** Another branch, `e2-own-forms`, may reach `master` first.
  The branch then merges `master` before the reads, the fingerprint to reproduce is that
  `master`'s, and the base pool of reads 5 and 6 is built from it.

## Result

### Read 2 on the MacBook: the 3-, 4- and 5-man set (2026-12-27)

`cargo test --test syzygy_differential a_real_set -- --ignored`, exit 0: 145 tables of
each kind, every file opened. **No difference** from Fathom in 18,391,168 positions
(100,000 sampled a table, and every legal position of the five 3-man tables) and in
239,381,919 distances of root moves; no position without an answer. KPvKP, KPPvKP and the
four other tables with pawns on both sides had 8,330 positions each with an en-passant
square.

### Read 3 on the MacBook: the second answer key (2026-12-27)

`python3 tools/syzygy_oracle/oracle.py check`, exit 0: Stockfish's prober at `feb944e2` on
the same 18,391,168 positions, its WDL and its single-position DTZ. **No difference.** The
driver is `tools/syzygy_oracle/driver.cpp`, SHA-256
`25025319c74614f8d6d2207ea71d0007d1c2955b9d6f7a4c03bbacb89ce6957c`, built with
Apple clang 21, `-O3 -flto`, no profile.

It counts 476 fewer positions with en passant (49,504 of 49,980): in those a knight or
another pawn checks the king, so the capture is illegal, and Stockfish drops the square
when it reads the FEN where Rarog's board keeps it and generates no capture. No game
reaches such a position.

The sums in `tests/fixtures/syzygy/golden.tsv` (145 `real` lines, 8 `committed`) cover the
first 10,000 sampled positions of each table (2,000 for `committed`), which are among those
of both reads; the real set's test takes 3 seconds here, within the plan's minute.

What these two reads do not cover: six and seven men, and with them wide distance values.

### Read 4's instrument, changed before any read (2026-12-27)

The first form of `benches/syzygy.rs` asked for the same 580 positions again and again.
The decoder's branches follow the data, and a processor learns those of a few hundred
positions, which no search repeats. So the result workload now asks after every legal move
of 2,048 roots (one a table if there are more tables), each move made and unmade on a board
that is in the cache, as a search does. The list workload is over the same roots. The
driver's `rate` does the same, and all sums must agree. The rules of read 4 are unchanged,
and:

- **The rates of results are net.** A pass that makes and unmakes the same moves and asks
  nothing is timed among the arms, and its time is left out: read 4's rules are read on
  the net rates. Stockfish's make is not Rarog's, and with it in the rate the third arm
  would be charged for its board. The rate of lists stays whole, since each prober plays
  the moves itself there.
- **The repeated set is run once as a diagnostic, without a verdict**
  (`--roots 40`), so that a reader sees both regimes on the measuring host.
- **What had been seen before the choice.** Two trials on the MacBook, which does not
  measure and whose numbers are guidance only: on the 580 repeated positions the new
  prober was 11% below Fathom, on the new workload with tens of thousands of positions 3%
  to 4% above it.
- **The driver's `rate` is a process of its own** and cannot take turns with the other
  arms. It is run before and after the bench and both are recorded; their gap is its
  noise.

### The last commit with both probers, and the engine on the new one (2026-12-27)

**`88ec22ec`** is the last commit that links both probers. Read 2 for six and seven men and
read 4 are taken there. The equality reads above were taken at `1d8d18f2` and stand for it:
after that commit the prober's sources changed in a header comment only.

The new root ranking can answer where the old list failed, the difference the rules accept
by construction, for three reasons and not the one they name: it does not read the root's
own distance; it does not probe a move that is drawn by repetition or the fifty-move rule;
and it probes only the moves it ranks, which matters under `go searchmoves`. With a
complete, sound set none of the three changes an answer.

A diagnostic that was not registered: the whole engine on Fathom (`55b8efe8`) against the
engine on the new prober, one thread, the 5-man set. 1,170 searches of tablebase roots at
depth 10, among them rule-50 counters from 1 to 98, MultiPV 4 and `Syzygy50MoveRule` off,
and 24 of positions of 6 to 9 men at depth 15: 29,630 output lines, none different, times
and speeds aside; the same again with Fathom removed. The reviewing session repeated it
with positions of its own, 1,115 searches and 12,845 lines, none different.

With Fathom gone the positions and answers for the second answer key are written by
`tests/syzygy_golden.rs`: 18,391,168 positions, byte for byte the files of read 3, and
again no difference from Stockfish's prober.

### A set with tables missing, and one fix to the prober (2026-12-27)

A choice of 7-man tables lacks some of what its pawns promote to. Trying that with four
5-man tables beside the full 3- and 4-man set showed 97 distances that Fathom gave and the
new prober did not: it gave up at the first pawn move without an answer, where another one
wins. It now gives up only when no pawn move is known to win. Nothing changes with a
complete set: the 18,391,168 answers of read 3 are the same bytes, and Stockfish's prober
agrees with them.

So the equality reads at six and seven men, and read 4, are taken at `88ec22ec` with
[`rar_p85_selected_tables.patch`](../../analysis/arm_patches/rar_p85_selected_tables.patch),
(SHA-256 `10436edc933ea94bcb7f92f74da53a6c4c386f4bcdd3cc1e89a89ea0cab73c5e`),
which holds that fix and lets the differential choose tables by their men. With it, on those
four tables, 20,000 positions each: no difference from Fathom in 66,182 lists of 848,610
moves, 13,730 positions where Fathom has no list; and every answer the new prober gives
there is Stockfish's with the full set. Read 2 repeated on the full 5-man set with the patch
gives its counts again and no difference.

The size of read 2 at six and seven men, 100,000 positions a table, was set without knowing
its cost. The x64 host times a run of 1,000 a table first; if the full size would take more
than a few hours the maintainer chooses another, which is written here before the run.

### The size of reads 2 and 3 on the x64 host (2026-12-27)

Timed first, as asked above, on the 3- to 6-man set (510 tables of each kind, 161 GB, on an
NVMe disk that gave about 740 MB/s): 312 s at 1,000 positions a table, 240 s at 2,000 with
the first half cached, 806 s at 10,000. The disk sets the pace until a table is in memory.
From the last two points 100,000 a table would take about 1.9 hours a pass, and reads 2 and
3 need about three passes.

**The maintainer chose 10,000 positions a table for three to six men**, in place of 100,000,
and that the timed run at 10,000 counts as read 2: the sampler is fixed, so a second run
would ask the same questions. The size was therefore chosen after that run had been seen,
without a difference; no table and no position was left out for what it showed. Read 3 takes
the same positions. The 3-man tables are still read on every legal position, and the 3- to
5-man tables were read at 100,000 on the MacBook. The 7-man table takes minutes and keeps
100,000.

### The head on the x64 host, before the long reads (2026-12-27)

Windows 11, `master` already merged (`b5eb0a53`). The file mapping compiles and opens all
511 WDL and 511 DTZ files of the two folders. The suites, `fmt`, `clippy` and the six
document checks pass. The universal binary links without the C object, holds its instruction
contract and gives `bench 13` 1,951,663 in each tier; so does the copy taken out of the
package, and so do the four single-tier builds. Two of those, `base` and `sse42`, fail
`verify-isa` on Windows for AVX code; `master`'s own `base` build, without a profile, fails
it alike (460 AVX instructions, 456 here). So it is not this branch's. The code looked at is
a mathematical function's, by its shape one of the C runtime's that is linked in statically.
No download is a single-tier x64 build.

### Read 2 on the x64 host: six men, seven men, and a second fix (2026-12-27)

**Three to six men**, `D:\chess\tablebases\syzygy3456`, 510 tables of each kind, 10,000
positions a table and every 3-man position: **no difference** from Fathom in 8,991,168
positions and 116,154,937 distances of root moves; every position answered.

**Seven men**, `D:\chess\tablebases\syzygy7`, one table, **KRPPvKRP**, 100,000 positions:
the first run showed **14 differences** in 1,009,132 distances. All were promotions that
mate at once, to a queen or a rook, seven positions with two each: Fathom gave them the
distance 1 and the new prober no answer, because the table of the promoted piece is not
there and it asked for that table before it looked for mate. A defect of the new code, of
an incomplete set only, and never a wrong answer. It now looks for mate where the table is
missing, and a test on the committed tables holds it
([`rar_p85_mating_promotion.patch`](../../analysis/arm_patches/rar_p85_mating_promotion.patch),
SHA-256 `790acdf19272aa78e6df29cbfec503f96d3c4daa15eb528274fe8a3cd9363169`, applied in the
worktree after the first patch). Run again: **no difference**. Fathom has no list for
29,890 of the 100,000 positions, where a promotion's table is missing, so their moves were
not compared. The rest of the 7-man set is untested.

The 6-man read was taken before that fix, which acts only where an answer is missing, and
none was. The sums below were taken after it.

### Read 3 on the x64 host (2026-12-27)

The driver, built with GCC 16.2 (MSYS2), at `feb944e2`; its source is the file named above,
whose hash in a checkout with CRLF is
`ee0f0e4db3d4e2f73d865b202a0bbac960f0b110f434cd189f48ff966565dd72`.

- Three to six men, the positions of read 2: 8,991,168, **no difference**.
- Seven men, KRPPvKRP: 91,264 positions of the 100,000, **no difference**; the new prober
  has no distance for the other 8,736. In 14,764 of the 91,264 Stockfish has none either,
  so there only the result is compared.

**The golden sums** for the 365 six-man tables cover the first 10,000 positions of the
sampler's first stream, of which the reads above hold only 1,000 a table. So those
3,650,000 positions were read against both keys as well (57,839,227 distances): no
difference, and the 365 sums recomputed from the checked files. KRPPvKRP gets no line.

### How read 4's arms are built here (2026-12-27, before the read)

The bench is built with the flags of the `pext` tier (`--cfg rarog_pext`,
`target-cpu=x86-64-v3`, `+bmi2`), without a profile. A plain `cargo bench` on x64 would
build Rust for the oldest processors, without POPCNT, and the driver is built for AVX2 and
BMI2. Fathom is compiled as Rarog's Windows builds had it: MSVC, with POPCNT. The worktree
is that of read 2, both patches applied.

### Read 4: the probe rate (2026-12-27)

AMD Ryzen 9 5950X 16-Core Processor, idle (under 1% load before and after), one thread, the 3- to 6-man set warm in memory,
2,048 roots with 31,562 moves, all sums equal. Results a second are net of the moves.

| | First run | Repeat |
|---|---|---|
| Results, Fathom / again | 1,994,436 / 2,088,275 (+4.7%) | 2,161,828 / 2,111,138 (−2.3%) |
| Results, new / again | 2,153,072 / 2,133,756 (−0.9%) | 2,211,071 / 2,206,943 (−0.2%) |
| Results, new against Fathom, means | +5.0% | +3.4% |
| Results, Stockfish before / after | 1,256,262 / 1,269,433 | 1,275,267 / 1,284,578 |
| Root lists, Fathom / again | 10,924 / 10,920 | 10,965 / 10,945 |
| Root lists, new / again | 15,854 / 15,860 | 15,907 / 15,881 |
| Root lists, Stockfish before / after | 10,784 / 10,766 | 10,803 / 10,787 |

- **Results against Fathom: not judged.** The instrument asks for each prober within ±1.5% of
  itself; Fathom missed it in the first run and in the one repeat. By the rule the read is
  **unable to resolve the question**. The new prober's mean was the higher one both times;
  that is an observation, not a pass.
- **Root lists:** +45% over Fathom and +47% over Stockfish, reported without a verdict.
- **Results against Stockfish:** its rate is 41% to 42% below the new prober's (the new one
  +70% and +73%). That is past the 10% of the rule added after the freeze, so the follow-up it
  names, the window patched into Stockfish alone, is proposed to the maintainer. The arms differ
  in compiler (GCC against LLVM) and in the board's make, so this read does not say why.
- **The repeated set, 40 roots, a diagnostic:** results +11%, root lists +59% to +60% against Fathom.

### Reads 5 and 6: the engine's speed (2026-12-27)

Pools of four `pext` PGO builds, one image each, `b5eb0a53` (with Fathom) against
`fc0ce7e9` (the head's engine), `python tools/nps.py read --no-regression`, two cycles, no
disturbed cycle.

| Read | Head over `master` | Verdict |
|---|---|---|
| 5, without tables | **+0.12%** [−0.14, +0.38] | **PASS** |
| 6, `SyzygyPath` at the 3- to 6-man set | **−0.10%** [−0.43, +0.23] | **PASS**, at the line of −0.1% |

In both the two arms searched the same trees on all 200 positions, with the tables too.

### Read 7: not run (2026-12-27)

The diagnostic against the oracle accepts nothing and feeds no decision here. The maintainer
asked that day for only the measurements the verification needs, so it was left out. That
Rarog uses the tables as Stockfish does remains code reading.

### Where the rules stand (2026-12-27)

| Rule | Result |
|---|---|
| The fingerprint | pass: 1,951,663 after the one engine commit made here |
| Equality with Fathom and Stockfish, 3 to 6 men | pass, at 10,000 positions a table for six men |
| Equality, seven men | pass after a fix, KRPPvKRP only |
| Probe rate, results against Fathom | not judged: the instrument failed twice |
| Reads 5 and 6 | pass |

Not covered: every 7-man table but KRPPvKRP; pawnless 7-man tables and five men of one kind
are among them. Large tables were read on Windows x64 only, and 3 to 5 men on macOS ARM64; Linux
and Windows on ARM have the committed tables in CI.

### What the missing promotion tables cost (2026-12-27)

A count made after the reads, at the maintainer's question, on the 100,000 KRPPvKRP positions
of read 2. The new prober gives every legal move a distance in 71,994 of them, Fathom in
70,059. In 27,955 at least one move has none; 51 have no legal move. The position's own result
is known in all of them. In 16,093 of the 17,990 won ones, a move with a known distance already
keeps the win. The root is then not ranked and is searched with the probes inside the search.

A ranking from the known moves alone was considered and left: it would change what the engine
does at the root, needs a gate of its own, and acts only beside an incomplete set, while CCRL's
sets of up to six men are complete. The user's remedy is the promoted pieces' WDL tables.

## Calibration

Written 2026-12-27, after the reads.

| Quantity | Predicted | Read | |
|---|---|---|---|
| `bench 13` after every engine commit | unchanged, 0.98 | unchanged | as predicted |
| A difference at 6 or 7 men after a clean 5-man set | 0.20 | yes, at 7 men, with tables missing | the less likely outcome |
| A real defect in Fathom | 0.03 | none seen | as predicted |
| Stockfish and Fathom disagree somewhere | 0.03 | nowhere seen: each agrees with the new prober | as predicted |
| Results a second against Fathom | +10% [−15%, +40%] | +5.0% and +3.4%, not resolved | not scored; the figures lie inside |
| Root lists a second against Fathom | +20% [−20%, +80%] | +45% | inside |
| Results a second against Stockfish's | +15% [−15%, +60%] | +70% and +73% | **outside**, too low |
| Read 5 | 0.0% [−0.6%, +0.6%], `PASS` 0.90 | +0.12%, `PASS` | inside |
| Read 6 | +0.1% [−0.8%, +1.0%], `PASS` 0.85 | −0.10%, `PASS` | inside |

- The most likely failure named was a path only 6- or 7-man tables hold. The one that came was
  another: not the format, which was right at six and seven men at once, but what the prober
  does beside a table that is missing. Both defects found after the 5-man read were of that kind.
- The Stockfish arm was the poor guess. The note added after the freeze, that its window had
  shown equal speed in 2016, argued for a smaller gap and was wrong in direction.
- The instrument was trusted too much: on this host Fathom's rate moved by 2% to 5% between
  its two turns in one run. A later read of results a second needs longer or more samples.
