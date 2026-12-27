# Rarog's own Syzygy prober — research and plan (2026-12-27)

A between-units change on the branch `syzygy-native`, at the maintainer's
direction of 2026-12-27: replace the vendored Fathom C library with a
prober written in Rust inside Rarog, then remove Fathom and everything
that exists only for it. The registration, its predictions and its rules
are RAR-P85 (`docs/experiments/RAR-P85.md`). No engine code was written
and nothing was measured for this packet. The evidence is code reading:
Rarog at `e79a0aca`, Stockfish's development tree at `feb944e2`
(2026-12-08, the tree the search is ported from), the vendored Fathom,
and `shakmaty-syzygy` at its tag `v0.26.0` (`6633069d`) for ideas.

## Decision needed

How to build the prober, how to prove it, what else in the engine may
change with it, and what leaves the tree.

D.9 recommended against a port on 2026-11-25
(`analysis/d9_tablebase_policy_2026-11-25.md`, *`shakmaty-syzygy`: the
two questions answered*). That recommendation was about taking a crate,
which brings a second move generator, a board conversion at every probe
and Rarog's first runtime dependency. None of the three applies to a
prober written on Rarog's own board. One of its named triggers is a
maintainer decision, and that is what fired. Its "cheapest test then"
(probe cost, and parity with Fathom for WDL, DTZ and the root ranking,
the 6-man positions included) is kept below as the acceptance evidence.

## Known evidence

### What the engine asks of Fathom

- Two probes and a loader, all in `src/syzygy.rs` (329 lines): `tb_init`,
  the WDL probe, and the root probe that returns every legal move's
  distance to zeroing. The ranking, the in-search probe and the walk that
  extends a variation are already Rust (`src/search/tb.rs`).
- Every probe copies the board into eight bitboards, crosses the FFI,
  and Fathom rebuilds its own position, generates moves with its own
  generator (`tbchess.c`, 1,050 lines) and counts men again to hash the
  material.
- The root probe is one call for all moves. `root_probe` in `tb.rs`
  takes a `time_abort`, but the reading from disk is over before the
  first check (D.9's PROTO-10).
- The tables are process-global state inside the C library: one path a
  process, and every test that loads tables shares them.

### What exists only for Fathom

| Where | What |
|---|---|
| `vendor/fathom/` | the C sources, the licence, the README, the Windows UTF-8 patch |
| `build.rs` | the `cc` build, its ISA flags by tier, `TB_NO_HW_POP_COUNT`, the PGO exception, the `pthread` link line, `vendor` among the watched inputs |
| `Cargo.toml`, `Cargo.lock` | the `cc` build-dependency and its comment |
| `.gitattributes` | the patch's byte-exact line |
| `xtask/src/package.rs` | `LICENSE-Fathom` in every package, and its tests |
| `xtask/src/universal.rs`, `xtask/src/main.rs` | the Fathom object in the universal link and the ISA notes about it |
| `.github/workflows/release.yml` | the musl C compiler step, `LICENSE-Fathom` in the expected file list, three comments |
| `README.md`, `docs/PROCESS.md` | the feature line, the download's contents, the acknowledgement and licence paragraphs; the release asset list and the musl note |
| `src/syzygy/tests.rs` | the tests of the FFI's constants and decoding |

### How Stockfish reads the tables (`src/syzygy/tbprobe.cpp`, 1,963 lines)

- **Files.** At start-up it only checks which files exist. A table is
  mapped into memory and its header parsed at the first probe that needs
  it, under a mutex behind an atomic flag. `MADV_RANDOM` on Unix,
  `FILE_FLAG_RANDOM_ACCESS` on Windows.
- **Lookup.** A 4,096-slot hash keyed by the position's material key,
  each table entered under both colourings.
- **Index.** The position is flipped so that the table's stronger side
  is White, the pieces are put in the file's order, and the index is
  built from constant tables (king pairs, the leading triple, leading
  pawns, binomials). All of this is the file format.
- **Decoding.** A sparse index finds the block, a canonical Huffman code
  with a 64-bit window finds the symbol, and the symbol is expanded
  through a pair tree. Also the file format.
- **Capture resolution.** A table's stored value is only right together
  with the captures: the probe searches every capture, takes the best,
  and reads the table unless every legal move was a capture. It has no
  window: it stops early only on a win.
- **DTZ.** WDL first. A draw is 0. A zeroing best move gives ±1 or ±101.
  Otherwise the DTZ table, and when that table holds the other side to
  move, a one-ply search.
- **Hardening.** The development tree checks every section of a file
  against its length and rejects a cyclic symbol tree. It still ends the
  process on a damaged file or a failed mapping.

### Fathom against Stockfish's prober

Both descend from Ronald de Man's probing code and read the same files.
They differ in three places that matter here.

| | Fathom | Stockfish |
|---|---|---|
| Capture resolution | alpha-beta over the captures; en passant tracked apart, with an explicit test for stalemate without it | plain maximum over the captures; the table is skipped when every legal move is a capture |
| Root | one call: the root's own DTZ first, then every move | move by move in the caller's loop, with the abort between moves; the root's own DTZ is never read |
| Material key | recomputed from ten popcounts at every table probe | kept by the position |

The two capture searches give the same value. The alpha-beta form
should read fewer tables where captures are many; how many fewer is
unmeasured. Stockfish had the window too until its rewrite of 2016-11-05
(`c0bb0415`), which dropped it for simpler code and reported equal speed
on a tablebase bench and in a 5,000-game match with 3- to 5-man tables.
So the gain is expected to be small in a whole engine. The window is
built here all the same: it costs a few lines, and RAR-P85's probe-rate
read shows what it is worth at the prober.

### How Stockfish uses the tables, against Rarog

Read side by side at `feb944e2`. This is code reading, not a node-parity
proof with tables; RAR-P85 asks the x64 stage for that proof where the
oracle can run it.

| Use | Stockfish | Rarog today |
|---|---|---|
| Root ranking, `rank_root_moves` | DTZ, then WDL when DTZ is missing; ranks, scores, the stable sort and the rule that switches the in-search probes off | the same, line for line |
| A root move's distance | probed after the move is made, in the ranking's loop | read from Fathom's list, made in one call before the loop |
| The search set at a tablebase root | the moves of the best rank | the same |
| In-search probe | not at the root, no excluded move, men within the limit, the depth rule at the largest size, counter 0, no castling; bounds and table entry as `search.cpp` step 7 | the same, line for line |
| MultiPV at a tablebase root | ordered by rank, mates lifted | the same |
| `tbhits` | the probes that answered, plus the root moves at a tablebase root | the same |
| The variation's walk | `syzygy_extend_pv`, half of `Move Overhead` | the same, plus Rarog's own start rule (ten overheads on the clock, RAR-S97) |
| A position's WDL and DTZ on request | printed by `d` | not offered |

So Stockfish does nothing cleverer with the tables than Rarog does: the
use was ported with the search. What Rarog lacks is in the prober, and
it is what Fathom's interface forces: the root distances cannot be
interrupted, a probe converts the board, and a damaged table ends the
process.

### Ideas from `shakmaty-syzygy` (ideas only, nothing copied)

- Worth taking: the constant tables built at compile time; a damaged
  file reported as an error and never a crash; the WDL result carrying
  whether a zeroing move is best, so DTZ does not repeat the work; en
  passant tracked apart from the other captures; a file size check
  (`size % 64 == 16`) when the folder is listed.
- Not for an engine: reads through a trait object that copies even under
  a mapping; the material rebuilt and hashed at every probe; a failed
  open tried again at every probe; a binomial computed at run time; no
  check of a section's offset against the file's length.
- Its tests download their tables in CI and replay 216 positions.
  Rarog's CI cannot download a gigabyte, so its tests are built
  otherwise (below).

### Where this matters

CCRL's Blitz and 40/15 conditions list 4-, 5- or 6-man tables, and
Rarog's own pools set no `SyzygyPath` (D.9's packet). So the prober is
active where the rating is taken and invisible to every gate Rarog
plays. `bench 13` loads no tables and cannot reach it either.

## Unknowns

- Whether make and unmake on Rarog's board cost more in the capture
  search than Fathom's small copied position. Unmeasured; RAR-P85's
  probe-rate read answers it.
- Whether safe slice indexing costs measurable time in the decoder.
  Unmeasured.
- Seven men: only the tables the maintainer selects on the x64 host can
  be read. The rest of the 7-man set stays untested, as it is today.
- Whether the release workflow's musl jobs link without `musl-tools`
  once no C is compiled. The pull request's own Release run shows it.

## Hypotheses

- **H1.** A prober on Rarog's board gives Fathom's answers everywhere
  and is not slower, because the decoding is the same work and the rest
  is less: no conversion, no second move generator, no recount of men.
- **H2, the rival.** It is slower, because the board's make and unmake
  cost more than Fathom's copy, or because bounds checks sit in the
  decoder's loops. Then the profile says which, and the fix is local.
- **H3, the risk.** It is wrong in a corner the 5-man set does not hold:
  wide DTZ values, three or more leading pawns, five men of one kind,
  an index past 32 bits. The 6-man set and the selected 7-man tables
  are the test.

## Interaction map

- **Producers.** The table files; the board's bitboards, mailbox, side
  to move, en-passant square, castling rights and `Material`.
- **State.** The table registry and each table's mapping and parsed
  header. Nothing per position, nothing per thread.
- **Consumers.** `rank_root_moves` (once a search, and again in every
  step of the variation's walk), `probe_tb` (every node inside the
  tables), the loader's notice, `tbhits`.
- **Shared signals.** A probe result enters the transposition table as a
  bound; the root's rank decides the search set. A wrong answer is
  therefore not local, which is why the acceptance is equality and not a
  sample of games.
- **The clock.** A probe can block on the disk. The in-search probe
  already makes the main thread look at the clock next; the root ranking
  gains a real check between moves.

## Design

### Principles

1. **The format is copied, the program is ours.** The index arithmetic,
   its constant tables and the decoding are fixed by the files and must
   match bit for bit, so they follow Stockfish (GPL-3.0-or-later, Rarog's
   licence). Everything around them is Rarog's own design: the registry,
   the mapping, the types, the errors, the capture search, the interface
   to the search.
2. **Nothing is transcribed from Fathom.** It is the answer key while it
   is in the tree, not a source: its licence file can then leave with
   it. Where Fathom's algorithm is the better one (the alpha-beta
   capture search, en passant apart), the idea is written anew from the
   format's rules.
3. **Zero dependencies stay zero.** The memory mapping is our own few
   declarations of the system's calls.
4. **All `unsafe` blocks in one small file**, the mapping. The system
   calls it needs are declared where the crate declares all of them,
   `unix.rs` and `win32.rs` (amended at the first review, 2026-12-27).
   The parser, the index and the decoder are safe Rust on a byte slice.
5. **No engine is named** in `src/`, `tests/`, `benches/` or `xtask/`
   (the names rule), and comments follow the comments rule. "Syzygy" is
   the format's name and stays.

### Shape

```
src/syzygy.rs            the public face: Tablebases, Wdl, the probes
src/syzygy/map.rs        a read-only memory mapping (the only unsafe)
src/syzygy/table.rs      one file: header, validation, decoding
src/syzygy/index.rs      the constant tables and position -> index
src/syzygy/probe.rs      capture search, WDL, DTZ
src/syzygy/tests.rs      unit tests
```

The names are a suggestion; the boundaries are the design.

```rust
pub struct Tablebases { /* registry; nothing global */ }

impl Tablebases {
    /// No tables.
    pub fn empty() -> Self;
    /// Lists the folders of a `SyzygyPath`; maps nothing yet.
    pub fn open(paths: &str) -> Self;
    /// Men of the largest WDL table found; 0 for none.
    pub fn max_men(&self) -> usize;
    /// WDL and DTZ files found.
    pub fn file_counts(&self) -> (usize, usize);
    /// The position's result with the rule-50 counter at zero.
    pub fn probe_wdl(&self, board: &mut Board) -> Option<Wdl>;
    /// Plies to the next zeroing move, signed for the side to move.
    pub fn probe_dtz(&self, board: &mut Board) -> Option<i32>;
    /// The distance of the move that led to `board`, counted from before it.
    pub fn probe_last_move(&self, board: &mut Board) -> Option<i32>;
}
```

- **Owned, not global.** The driver owns one `Tablebases` and the
  workers borrow it for a search, as they borrow the transposition
  table. A new `SyzygyPath` builds a new value between searches. Tests
  open their own.
- **`&mut Board` is for make and unmake only.** Every make is unmade
  before the probe returns; a probe that fails leaves the board as it
  found it too.
- **`None`** means no answer: castling rights, more men than the largest
  table, a missing table, a table that failed to open. Two bare kings
  are a draw without a table.
- **`probe_dtz`'s number** keeps the meaning the tables have: 0 a draw;
  1 to 100 a win in that many plies with the counter at zero; above 100
  a win the fifty-move rule takes; negative the same for a loss; −1 the
  side to move is mated. It can be one ply short, as the tables round.
  The distance of a move counted from the position before it is the
  prober's too (`probe_last_move`), because the one-ply step needs the
  same arithmetic; the override for repetitions and the fifty-move rule
  stays in `tb.rs` (amended at the third review).

### The registry

- **Finding tables.** Each folder is listed once and every file name of
  the form `K…vK….rtbw` or `.rtbz` is parsed into its men. No name is
  guessed and tried. The first folder that holds a file wins, as now.
  A file whose length is not 16 past a multiple of 64 is not a table.
- **The key** is `Board::material().key()`, the packed counts the board
  already keeps: exact, free at probe time, no hashing of counts. A
  table is entered under both colourings, built by the same `Material`
  arithmetic and never by a second formula. Lookup is one small open
  table.
- **Opening is lazy and happens once**, through a `OnceLock` a table and
  kind. The first probe maps and parses; later probes pay one atomic
  load. This is the one place a probe can wait on another thread, on a
  table's first use only; no probe takes a lock after it.
- **A table that fails stays failed**, and is remembered by name. The
  driver reports each once, as an `info string`, at the next search.
  Nothing exits and nothing panics on a file's contents.

### The mapping

- Unix: `mmap`, `munmap` and `madvise(MADV_RANDOM)`, declared by hand in
  `unix.rs` and called in the mapping; the file is opened by `std`.
  Windows: `CreateFileMappingW`, `MapViewOfFile`, `UnmapViewOfFile` and
  `CloseHandle`, declared by hand in `win32.rs`; the file is opened by
  `std` with `FILE_FLAG_RANDOM_ACCESS`. `std`
  opens a path as the system encodes it, so a non-ASCII `SyzygyPath`
  works without the patch Fathom needed.
- The constants are checked against each system's headers, not typed
  from memory. A test that maps a committed table and reads its first
  bytes proves them on Linux, macOS and Windows in CI.
- The type gives out `&[u8]` and unmaps on drop. Its safety note says
  what it assumes: the mapping is read-only, and a file changed or cut
  short while mapped is outside the contract, as it is today.
- 64-bit targets only, little-endian only, each asserted at compile
  time.

### The table

- Parsing reads integers with `from_le_bytes` and `from_be_bytes` on
  slices; no pointer is cast.
- **Validation at open**, before any probe trusts an offset: the magic
  number; the header's flags against the file name's men; every section
  inside the file, with checked arithmetic; the block size and symbol
  lengths in range; the symbol tree without a cycle; each DTZ map inside
  the file, with its word alignment applied per file where a table mixes
  narrow and wide maps.
- The symbol tree and the symbol lengths are copied into fixed arrays of
  4,096 entries and indexed through a mask, so the decoder's loop needs
  no bounds check and no `unsafe`.
- A read past the end of the data yields zero bits, never a panic.

### The index

- The constant tables are computed at compile time by `const fn`. No
  start-up work and no check at probe time.
- The arithmetic is the format's. It works in `u64` throughout and goes
  to `usize` only at the slice.

### The probes

- **Capture search.** Alpha-beta over the legal captures, on the board
  by make and unmake, then the table. No move list on the heap.
- **En passant.** The tables store a position without the right. The
  best en-passant capture is kept apart from the best other capture; the
  result is the largest of table, capture and en passant, except where
  the position without the right is stalemate, where it is the
  en-passant result alone. A capture never creates the right, so only
  the first level can have it.
- **What DTZ needs from WDL** is returned with it (a winning zeroing
  move is best, or an en-passant capture is the only best move), so DTZ
  does not search the captures again.
- **DTZ** as the tables define it: a draw is 0; a zeroing best move is
  ±1 or ±101; a winning pawn move likewise; otherwise the table, and
  for a table that holds the other side, one ply of search over the
  moves that do not zero.
- **The board's depth.** The capture search adds at most five plies
  (seven men down to the kings) and DTZ one more. The implementer shows
  that the board's state stack holds `MAX_PLY` and these together, or
  states the bound.

### Per-node rules

A probe allocates nothing, clones no board, takes no lock after a
table's first use and touches no `Arc`. The one-sentence exception for
the first use is above; the probe-rate read is its measurement.

### What changes in the rest of the engine

1. **The driver owns the tables** and hands `&Tablebases` to the
   workers. `syzygy::initialize`, `current_path`, `largest` and the
   global statics go. The notices keep their texts; the counts come from
   the registry, so they count the tables it can use.
2. **The in-search probe uses the search's own position.** No board is
   converted. `probe_tb` takes the position mutably.
3. **The root ranking probes move by move**, after its own make, so the
   abort between moves is real. The list, its allocation and the search
   for the matching move go. This closes PROTO-10 in the walk; the
   ranking before the search still passes an abort that never fires,
   and giving it a deadline is a separate question (below).
4. **A damaged table is skipped and named** (PROTO-11).
5. **Probes are safe from any thread by construction** (PROTO-15).

### Opened by this, and not taken here

Each would be its own registered change. None is part of this one.

- A deadline for the ranking before the search (PROTO-10's other half):
  what the engine plays when the clock is nearly gone at a cold 7-man
  root.
- Asking the system to read ahead the tables of the root's material and
  of its captures at the start of a search, against the cold reads of
  up to 54 ms D.9 measured.
- A UCI or debug command that prints a position's WDL and DTZ.
- Probing at a counter above zero by DTZ, which no donor does.
- The fitting and labelling tools reading tables through Rarog instead
  of Python.

## Tests

The rule is engine.md's: a test earns its time, stays under about two
seconds, and the suite stays under a minute here.

### In CI, on committed tables

Fast, on every push, on Linux, macOS and Windows.

- **The fixture grows** by 305,744 bytes. Each new file is there for a
  path nothing else reaches:

  | File | Bytes | Why |
  |---|---|---|
  | `KPvK.rtbz` | 4,176 | DTZ with pawns: a table a file, the value map |
  | `KNNvK.rtbw`, `.rtbz` | 1,360, 80 | no unique piece (the king-pair index), two men of a kind, a DTZ table of one value |
  | `KPvKP.rtbw`, `.rtbz` | 245,328, 54,480 | pawns on both sides and en passant |
  | `KNvK.rtbw`, `.rtbz`, `KBvK.rtbw`, `.rtbz` | 80 each | with them KPvK and KNNvK have every answer (added in stage 1) |

  `KPvKP` is most of the weight. Without it en passant and the two-sided
  pawn header have no test in CI, so it is proposed; the maintainer may
  strike it, and those paths then live in the local tier only.
- **Golden sums.** `tests/fixtures/syzygy/golden.tsv` holds, a table, the
  count of sampled positions and one checksum of their WDL and DTZ
  answers. A test recomputes it for the committed tables. The sampler is
  a fixed integer generator, the same on every platform. The sums are
  made while Fathom is linked and equal its answers.
- **Truth that owes nothing to a prober.** Every legal KPK position's
  result against the engine's own KPK bitbase, built at compile time.
- **The constant tables' own invariants**: the king pairs take each code
  from 0 to 461 once, the leading triple's index has 31,332 values, the
  pawn tables' sizes agree with the binomials.
- **Bad files.** A truncated file, a wrong magic number, a symbol tree
  with a cycle and a section past the end are each refused, with no
  panic and no answer.
- **Threads.** Several threads probe a freshly opened set at once, so
  the first-use race runs on all three systems.
- **The engine's own tablebase tests** (`tests/syzygy_fixture.rs` and
  the rest) pass unchanged in what they assert.
- **Planted bugs.** For each of these the implementer plants the bug and
  names the test that failed; a bug no test catches gets a test:
  the colour flip for a stronger Black; the flip for symmetric material
  with Black to move; the leading pawn chosen wrongly; the diagonal
  mirror dropped; the remaining pawns' offset dropped; the DTZ
  move-to-ply doubling dropped; the DTZ map's order permuted; the
  stalemate-without-en-passant rule dropped; the captures ignored; the
  block walk off by one; the bit window's refill wrong; the one-ply DTZ
  search's sign or its one ply wrong; a truncated file accepted.

### Not in CI: the real sets

CI has no tables and will not download 939 MB. These are `#[ignore]`d
and read `RAROG_SYZYGY_PATH`.

- **The differential, while Fathom is linked.** For every table under
  the path: at least 100,000 sampled legal positions, both sides to
  move, and every legal position of the 3-man tables. For tables with
  pawns on both sides at least one sample in twenty carries an
  en-passant square the board keeps. Compared: the WDL of the position,
  and every legal move's distance from the root, the list Fathom's root
  probe returns. One line a difference, with the FEN.
- **A second answer key: Stockfish's prober.** A small driver of ours
  (`tools/syzygy_oracle/`) is linked against Stockfish at `feb944e2`,
  reads the same positions and writes its WDL and DTZ for each. This
  compares single-position DTZ, which Fathom does not export. It is also
  the third arm of the speed read. The driver is C++ because Stockfish's
  interface is; what builds and runs it is Python, on Windows and Linux
  as on this host. The Stockfish clone stays under `local/`.
- **The golden sums for the real sets**, in the same file: the 3-, 4-
  and 5-man lines made on this host, the 6-man lines and the selected
  7-man tables on the x64 host. After Fathom is gone, this is what a
  later change to the prober is held against. The sample a table is
  sized so that the 5-man run stays under a minute on this host: a
  target, not yet measured.
- **The existing local tests** (`tests/multipv_syzygy.rs`, the 6-man
  record positions) keep their conditions.

### The probe bench

`benches/syzygy.rs`, in the pattern of `benches/board.rs`: no test
harness, a warm-up, eleven samples, median and spread. It reads
`RAROG_SYZYGY_PATH`, samples positions with the tests' generator, can
write them as FENs for the Stockfish driver, and times the WDL probe and
the root's move list. While Fathom is linked it times both probers on
the same positions in one binary and requires their sums to agree. It
stays after Fathom leaves, as the prober's instrument.

## Cheapest discriminating tests

1. The differential on the committed tables: a wrong index or decoding
   shows on the smallest files.
2. The differential on the 5-man set, on this host.
3. The same on the 6-man set and the selected 7-man tables, on x64.
4. The probe bench in one binary: slower or not, before any pool is
   built.

## Prospective prediction

Frozen in RAR-P85 before any of the prober's code exists.

## Falsifiers and stop conditions

- **A difference from Fathom that is not a defect of the new code.** The
  work stops there and the position goes to this session, then to the
  maintainer: either Fathom is wrong (the second answer key decides) and
  the deviation gets its own commit and its own decision, or the format
  is read differently and the design is wrong.
- **A difference only at six or seven men** is fixed on the x64 host,
  where the tables are, and proved by cherry-picking the fix onto the
  last commit that links both probers.
- **Slower than Fathom past RAR-P85's limit.** Profile first. The levers
  in order: the capture search's window, the table reads inside it, the
  board's make. No `unsafe` read enters the decoder without a
  measurement that names the bounds check as the cost.
- **Three rounds of a fix that does not converge** on either: stop and
  report. Fathom stays, the branch is not merged, and the record says
  what was learned.

## Decision

`READY_FOR_IMPLEMENTATION`, as a replacement that must not change a
move: gating.md's first repair class, no games. Its two proofs are the
unchanged `bench 13` and the differential, which covers what the bench
cannot reach. Speed is read by PROCESS's ordinary read, without tables
and with them.

## Implementation handoff

**Goal.** The engine's tablebase answers come from Rust code inside
Rarog, equal to Fathom's on every table that can be read, not slower,
and Fathom is gone from the tree, the build and the downloads.

### Stages

Engine commits and tooling or documentation commits stay apart. Each
stage ends verified and committed. The fingerprint to reproduce after
every engine commit is `bench 13` 1,951,663.

| Stage | Where | What | Done when |
|---|---|---|---|
| 0 | MacBook | The version's bump, cherry-picked from the other development branch (maintainer decision 2026-12-27): the one commit *Start the next development version*, the first of `e2-own-forms`, which sets `Cargo.toml` and the three lock files to `2.10.0-dev`. Should `master` have the bump by then, `master` is merged instead. The other branch itself is never merged | bench unchanged; `uci` answers with a development name |
| 1 | MacBook | The prober as new modules beside the FFI, unused by the engine; its unit tests; the new fixture files | `cargo test`, `fmt`, `clippy --all-features --all-targets` clean; bench unchanged |
| 2 | MacBook | The differential, the sampler, the probe bench, the Stockfish driver | the differential runs on the committed tables; a planted index bug fails it |
| 3 | MacBook | The 5-man differential and the second answer key; the golden sums for 3 to 5 men | no difference unexplained; the planted-bug list done |
| 4 | MacBook | The engine on the new prober: the driver owns the tables, the search probes its own position. The ranking still reads one list, now made natively | every existing tablebase test passes; bench unchanged; the local tests pass on the 5-man set |
| 5 | MacBook | The ranking probes move by move with the abort between moves | the same checks; a test shows the abort stops the ranking between two moves |
| 6 | MacBook | Fathom and its infrastructure removed; README, changelog, PROCESS, the fixture's README | what this host can check is checked; what it cannot is listed for stage 7 |
| 7 | x64 | At the last commit with both probers: the differential and golden sums at 6 men and the selected 7-man tables; the probe-rate read, three arms. At the head: everything, and the speed reads | RAR-P85's rules, each answered |
| 8 | maintainer | Push, pull request, merge | CI and Release green |

Stage 0 comes first because a branch build would otherwise call itself
2.9.0, and a binary that is measured is a release or a development
build that names its commit (`docs/rules/measurement.md`). Stage 6 is
prepared before stage 7 so that one visit to the x64 host suffices
when all is well. Nothing is merged before stage 7 passes, and the
last commit with both probers is named in the record so that it can
always be measured.

### The other branch in flight

`e2-own-forms` is open beside this branch, and either may reach `master`
first. It adds a search record through `src/search/search.rs`,
`driver.rs`, `iterate.rs`, `worker.rs`, `options.rs` and
`src/uci/options.rs`, and it edits `docs/PLAN.md` and the end of
`tools/diag/citation_foreign.tsv`. Trial merges of the two branches, both
landing orders, on the real files (2026-12-27):

| Case | Conflicts |
|---|---|
| This branch as planned, before any engine work | none, once it leaves `docs/PLAN.md` alone and adds its citation lines away from the file's end |
| The bump lands on `master` alone and both branches merge it; then either lands first | none, the removal of `cc` included |
| No bump of its own on `master`; the other branch lands first and this one merges `master` before stage 6 | none |
| The same, but this one merges `master` after stage 6 | the three lock files |
| This branch lands first, stage 6 included; the other then merges `master` | the three lock files |

The lock files conflict because stage 6 removes the `cc` lines directly
under the `rarog` entry's version line, which the bump changes. Whether
this branch carries the bump, and how, does not change that.

So:

- This branch does not edit `docs/PLAN.md`. Its state is RAR-P85 and
  its row in the ledger.
- The tablebase probe's call site in `src/search/search.rs` stays as it
  is, to the letter: the other branch adds a line inside it. The probe's
  signature may change; the call's text does not have to.
- Edits to the files both branches touch stay small and away from the
  other branch's hunks.
- After each stage: `git fetch origin`, then
  `git merge-tree --write-tree --name-only --no-messages HEAD
  origin/e2-own-forms`. Exit 0 is no conflict. A file it lists is
  designed away, or named in the report with how it resolves.
- The maintainer chose the cherry-pick over a bump that lands on
  `master` alone (2026-12-27), and accepts that the lock files may
  conflict for whichever branch is second.
- Before stage 6, `git fetch origin`: if `master` has moved, it is
  merged then, because merging before the removal of `cc` is the order
  without a conflict.
- If the lock files do conflict, the side that has the removal is kept
  and `cargo metadata --locked` is run for each of the three manifests;
  exit 0 proves the lock files fit.
- If `master` moves before stage 7, the branch merges it first. The
  fingerprint to reproduce is then that `master`'s.

### Removal list (stage 6)

Everything in *What exists only for Fathom*, and:

- `src/syzygy.rs`'s FFI and `src/syzygy/tests.rs`'s FFI tests; the
  differential and the Fathom arm of the bench.
- `build.rs` keeps the KPK bitbase and the build's name, and nothing
  else of the C build. `vendor/` is then empty and leaves the watched
  inputs.
- `cc` leaves every lock file that lists `rarog`: the root's,
  `tools/texel-tuner/Cargo.lock` and `tools/donor-eval/bridge/Cargo.lock`.
- `README.md`: the feature line stays true; the download no longer holds
  a second licence; the acknowledgement and licence paragraphs are the
  maintainer's words, so the implementer drafts them and marks them for
  the maintainer in the pull request. Ronald de Man's tables and probing
  code, and Stockfish's reader, are what the draft credits.
- `CHANGELOG.md`, `[Unreleased]`, in users' words: tablebase probing is
  Rarog's own code; downloads no longer hold Fathom's licence; a damaged table is
  skipped and named instead of ending the engine; the load notice counts
  the tables that can be used.
- `docs/PROCESS.md`: the release's asset list and the musl note.
- `tests/fixtures/syzygy/README.md`: the new files with their sizes and
  SHA-256, and what the golden file is.
- `python tools/diag/check_comments.py --against
  local/donors/stockfish@feb944e2` passes.

Not touched: the rule files (`docs/rules/engine.md` still lists
`vendor/` among its paths, which is the maintainer's to change), the
analyses that describe Fathom as history, and the Python tools, which
read tables through their own library.

Found while removing it: `xtask/src/universal.rs` took the engine's
archive from the base tier's link line and required it. rustc names that
archive only for the C object it carried, so without Fathom the
universal build would have stopped there. The archive is now refused if
it turns up, and nothing is linked in its place.

### Invariants

- The probing policy does not change: the gates, the depth rule, the
  limit, the scores, the bounds, the table entry, the ranking's
  formulae, the walk.
- With complete table sets the engine's answers are Fathom's. One
  difference is by construction and accepted: the root ranking no longer
  needs the root's own DTZ value, so with an incomplete set it can rank
  where Fathom fell back to WDL.
- The smaller tables are complete: a capture's table that is missing
  leaves the position without an answer. Only what a pawn promotes to
  may be missing, as beside a choice of 7-man tables.
- No dependency enters `Cargo.toml`. No `unsafe` outside the mapping.
- No allocation, lock, board clone or `Arc` in a probe.
- No test waits on the clock except where time is what it tests.

### Non-goals

DTM tables; other tablebase formats; new UCI options; probing one man
above the largest table; any of *Opened by this, and not taken here*;
tuning the prober past "not slower" before the comparison is read.

### Stage 7 on the x64 host

The session there reads `AGENTS.md`, this packet and RAR-P85, and
`docs/rules/measurement.md` before any number. It cannot reach the
MacBook's sessions; its questions go to the maintainer.

1. Fetch the branch. If `master` has moved, merge it into the branch
   (*The other branch in flight*: the lock files keep this branch's
   side, and `cargo metadata --locked` exits 0 for each of the three
   manifests). `bench 13` is then that `master`'s.
2. The head builds and works on this host, before any long read, so that
   a repair here comes first: the universal binary and its ISA check
   (its link changed with the removal and no arm64 host can run it),
   `cargo test`, `cargo test -p xtask`, `fmt`, `clippy`, `bench 13`, the
   tier builds and a package (PROCESS, *Release*, names the commands).
   With them the six document checks, `tools/diag/check_*.py` as CI runs
   them; the citation check needs the pull requests' refs
   (`docs/rules/evidence.md` has the refspec).
3. The tables open: `cargo test --lib every_table_of_a_real_set_opens --
   --ignored`, `RAROG_SYZYGY_PATH` naming the folders of the 3- to 6-man
   set and of the selected 7-man tables. Only real files show that no
   check at opening is too strict.
4. Equality with Fathom, in a throwaway worktree at `88ec22ec` with
   `analysis/arm_patches/rar_p85_selected_tables.patch` applied (`git
   apply`). The patch holds the prober's one fix since then and lets the
   differential choose tables by their men. `cargo test --test
   syzygy_differential a_real_set -- --ignored --nocapture`:
   - **first the cost**: each run below once with
     `RAROG_SYZYGY_SAMPLES=1000`, timed, and the time of 100,000 a table
     worked out from it. The 6-man set is some 150 GB and a sampled
     position lands anywhere in it, so the disk sets the pace and nobody
     has measured it. If the full size would take more than a few hours,
     stop and put a smaller one to the maintainer; the size chosen goes
     into RAR-P85 before the real run, and a run that has started is not
     cut short;
   - three to six men: the path of that set alone and no
     `RAROG_SYZYGY_MEN`, so the test itself demands every answer and
     every list. It repeats the 3- to 5-man tables, which nothing else
     puts through the Windows build;
   - seven men: the same path and the selected folder,
     `RAROG_SYZYGY_MEN=7`. Positions whose promotions lead to a table
     that is not there have no answer; their number is recorded.
5. The second answer key, at the head, with the two paths and settings
   of 4 and the size chosen there: `cargo test --test syzygy_golden
   written_for -- --ignored --nocapture` with `RAROG_SYZYGY_DUMP` naming
   an empty folder for each run (some gigabytes at six men), then
   `oracle.py build --clone <Stockfish clone> --cxx <g++>` and
   `oracle.py check <SyzygyPath> <folder>`, with `--selected` for seven
   men. The driver has been built with Apple clang only.
6. The golden sums: `cargo test --test syzygy_golden real_set_gives --
   --ignored` prints the missing lines: for six men without
   `RAROG_SYZYGY_MEN`, so that a missing answer fails, and for seven
   with it at 7. They are committed as test data once 4 and 5 agree. A
   7-man table that lacks what its pawns promote to gets no line.
7. The probe-rate read, three arms, by RAR-P85's rule, the host idle, in
   the worktree of 4, the path being the 3- to 6-man set alone: the
   driver's `rate` before and after the bench, on the file the bench
   writes with `--write`, and `--roots 40` once as a diagnostic.
8. Two pools, `master` and the head (`python tools/nps_pool.py build`),
   and the ordinary read twice with `--no-regression`: once as it is,
   once with `SyzygyPath` given to both arms by `--base-option` and
   `--cand-option`.
9. Where the oracle can be built there: node parity against it on
   tablebase roots with the same `SyzygyPath`, as a diagnostic.
10. The results appended to RAR-P85, its calibration written, its index
    row updated, in one documentation commit.

A failure at 3, 4 or 5 is diagnosed there. The fix is committed on the
head and proved in the worktree of 4 with the fix cherry-picked, the
differential run again. The worktree and its
branch are deleted afterwards.

### Review and questions

The implementing session asks this session ("Rarog Fable Syzygy") for
answers and for review at four points: after stage 1's index and decoder
are written and before the rest is built on them; with stage 3's
differential result; with stage 4 and 5's diff; with stage 6's diff. It
asks at once, without waiting for a checkpoint, for any difference from
an answer key that is not plainly its own bug, any place where the
format seems to allow two readings, and any wish to depart from this
packet.

## For the maintainer

- Settled (maintainer decision 2026-12-27): the downloads ship what
  projects like it usually ship, the engine's own licence with the README
  and the changelog, in an archive. They carry no notice for the code the
  toolchain links in: Rust's standard library, musl on Linux arm64 and
  glibc on Linux x64. The licence texts of the first ask for one (read in
  the toolchain's `share/doc/rust`); common practice leaves it out, as
  the release workflows of ripgrep, bat and zoxide show, which build for
  musl and pack their own licences only (their workflow files on GitHub,
  read on 2026-12-27).
- Settled: `KPvKP` stays in the committed fixture, 299,808 bytes for en
  passant in CI (maintainer decision 2026-12-27).
- The README's acknowledgement and licence paragraphs, drafted in the
  pull request.
- Settled: `vendor/` left the paths in `AGENTS.md` and
  `docs/rules/engine.md` (maintainer decision 2026-12-27).
- A tablebase activation run with the new prober (RAR-S93's kind: clean
  wins converted, no time loss) is not owed by the gating rule. It is
  the one check of the prober under a clock, and the x64 session can
  prepare its command if wanted.
