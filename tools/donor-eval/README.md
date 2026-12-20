# Donor evaluation bridge: Rarog's search on Stockfish's classical evaluation

A diagnostic instrument for E.4.0.1, never Rarog code and never a release,
and since E.4.4.1 the reference its evaluation port is held to (*The
port's parity table* below). It is RAR-O07's mirror: there Rarog's evaluation ran inside Stockfish's
search, here one Stockfish tag's classical evaluation runs inside Rarog's
compact kernel, in place of Rarog's evaluation and under the kernel's own
evaluation wrapper (correction, material weighting, halfmove damping,
optimism). Played against the kernel on Rarog's own evaluation, both arms
run Rarog's driver and count nodes alike, so an equal-node read needs no
correction.

| Donor | Tag | Patch | DLL | Bridge build |
|---|---|---|---|---|
| Stockfish 11 | `sf_11` (`c3483fa9`) | `sf11-bridge.patch` | `sf11_eval.dll` | `--features sf11` |
| Stockfish, the last master before its network was merged (2020-07-30) | commit `9587eeeb` | `sf9587-bridge.patch` | `sf9587_eval.dll` | `--features sf9587,clock0` |
| Stockfish 16 | `sf_16` (`68e1e9b3`) | `sf16-bridge.patch` | `sf16_eval.dll` | `--features sf16` |

## The patches

A patch against Stockfish is Stockfish's code, and the tree holds no other
engine's code (maintainer decision 2026-12-03). The three patches are under
`local/tools/donor-eval/`, which Git ignores, and `build_dll.sh` reads
them there and refuses any other bytes:

| Patch | Applies to | SHA-256 |
|---|---|---|
| `sf11-bridge.patch` | Stockfish `sf_11`, `src/` | c7cff4eb6a51e7666c0a5bec5e35296b11e774016c59d4255f308ad1482dd0eb |
| `sf9587-bridge.patch` | Stockfish `9587eeeb`, `src/` | 91cc7fc6b116a7308637fcefdb23e6e1a8339e87e3393310aee3c0fee8bb7ce2 |
| `sf16-bridge.patch` | Stockfish `sf_16`, `src/` | 292f5c7e1b61b587d57211ebbcad1a3800c81ca0e215a3fc1c8db5173c6d3c8d |

Without `local/`, the first and the last are in Git's history, last on
`master` at `60b37dd` (`git show 60b37dd:tools/donor-eval/sf11-bridge.patch`);
`sf9587-bridge.patch` never was: it is `sf_16`'s `set_placement` (with the
piece lists `sf_11` clears) and `sf_11`'s `rarog_bridge.cpp`, its contempt
zero too. *What crosses* below says everything a patch adds, for writing one
again.

## What crosses

- **Stockfish's side** (`<tag>-bridge.patch`): `Position::set_placement`,
  the FEN setter's steps in its order from a piece array; for `sf_16`,
  `Eval::classical_value`, the classical evaluation without `evaluate()`'s
  network choice, halfmove damping and clamp, which the kernel's wrapper
  does instead; and `rarog_bridge.cpp`, the C ABI. Each calling thread gets
  one Stockfish `Thread` for its pawn and material tables, made on its
  first call and never freed. `sf_11`'s contempt is zero, as its `eval`
  command sets it. `sf_16`'s lazy cut reads the root's last score, which
  the kernel hands over after each root window, and minus `VALUE_INFINITE`
  before the first, as `sf_16`'s own search starts.
- **Rarog's side**: the `foreign-eval` feature (`src/eval/mod.rs`): an
  installed `fn(&Board, Option<i32>) -> i32` replaces `Evaluator::evaluate`,
  read into the evaluator when it is made, and the search sets the root
  score (`src/search/node.rs`, `src/search/mod.rs`). Without an installed
  evaluation nothing changes, and without the feature it compiles out.
- **The bridge binary** (`bridge/`): `src/main.rs`'s `main` with the
  donor installed, the FFI in its own crate so the engine's `unsafe` floor
  is unchanged. The DLL is linked by name (`raw-dylib`) and sits beside
  the executable.

## Scale

`SCALE_1024` maps the donor's units onto Rarog's by the rule frozen in
RAR-O13: each evaluation's K on `hce-v4-tb`'s validation rows, positions
not in check, fitted as the tuner fits its K; the scale is K_donor over
K_rarog, so a score predicts the same result in both. `donor-k <rows>`
measures it. `donor-dump <rows> <out>` writes, for each row, Rarog's
evaluation and the donor's raw value from white (or `check`), the input of
RAR-E74's static read. `donor-scale <fens>` prints the size ratios the rule was
chosen over (mean |·|, RAR-O08's rule, is dominated by Stockfish's
known-win scores; RAR-O13 records them).

## Checks

    rarog-donor.exe donor-parity <fens> <out.tsv>   # placement against the tag's FEN setter
    python -I tools/donor-eval/release_check.py <sf11|sf9587|sf16> <release exe> <out.tsv>

`donor-parity` evaluates every position not in check through both
setters at four root scores and exits 1 on any difference; it also counts
the positions whose value moves with the root score (`sf_16` only). The
release check compares the table with the release binary's `eval` command
to its printed precision.

## Building

In Git Bash with MSYS2's MinGW64 `g++` installed:

    bash tools/donor-eval/build_dll.sh sf11 <stockfish clone> <out dir>
    RUSTFLAGS="--cfg rarog_pext -C target-cpu=x86-64-v3 -C target-feature=+bmi2" \
      cargo build --release --manifest-path tools/donor-eval/bridge/Cargo.toml --features sf11

then copy `<out dir>/sf11_eval.dll` beside
`tools/donor-eval/bridge/target/release/rarog-donor.exe`. The DLL is
statically linked and imports only `KERNEL32.dll` and `msvcrt.dll`.
The bridge's `bench 11` is its fingerprint (`bench 13` runs for minutes
on `sf_16`; RAR-O13 says why).

`--features sf11,clock0` hands the donor halfmove clock 0 whatever the
board's. `sf_11`'s scale factor reads the clock
(`sf - (rule50_count - 12) / 4`), and Rarog's evaluator may not: the
search stores a raw evaluation in the transposition table, which is keyed
without the clock, and damps by the clock itself in its wrapper. RAR-O13's
arms ran without the feature. With it the kernel's `bench 13` on `sf_11`'s
evaluation falls from 36,676,948 nodes to 5,009,058, and the tail RAR-O13
saw in decided endings shrinks without going (RAR-E76). Those counts are
the kernel with Rarog's own draw verdict; since the engine plays the port
(PLAN E.4.4.2, 2026-12-04) the bridge's kernel asks the port's verdict, a
stalemated bare king among its draws, and the `clock0` bridge's `bench 13`
is the engine's, 4,391,755 (`bench 11` 1,303,042 either way).

`9587eeeb` damps its own value by the clock and reads it nowhere else, so
at `clock0` it is a function of the position alone, and the search damps it
as it does the port's. Read on 2026-12-20 (PLAN E.8): the commit's own
engine gives its message's `bench`, 4746616; the bridge equals its FEN setter
on the 356,719 positions of RAR-E76's pool and its `eval` command on 60,000
of them. Its scale, 720, is its K over the port's. On the same day the
`sf11,port-check` bridge gave the engine's own `bench 13`, 1951663, with
no difference in 931,409 evaluations.

## The port's parity table

E.4.4.1 ports `sf_11`'s evaluation into Rarog. The function the port
equals is `Eval::evaluate` at contempt 0 and **halfmove clock 0**, on
positions not in check, from the side to move, in the donor's units; the
raw evaluation is that value times `SCALE_1024` over 1024, truncated
toward zero. The `clock0` bridge is that function inside the kernel, so
the port's `bench` equals the `clock0` bridge's.

`tests/data/eval-parity-v1.tsv` is the port's fixture: 6,151
positions with the donor's value, the path it took (`full`, the `lazy`
exit, or a specialised `endgame` function) and where the position came
from, the 6,081 selected for coverage below and 70 witnesses for the
port's weights appended after them (*Witnesses*). The 6,081 run every line and take every branch of the tag's
`evaluate.cpp`, `pawns.cpp`, `material.cpp`, `endgame.cpp` and
`bitbase.cpp` that a pool of 356,719 candidates does, which is all of
them but: the trace printer and its guard, Chess960's cornered bishop,
and `verify_material`, an assertion's helper. B.0's 10,039 positions, the
table RAR-O13 checked the bridge on, leave 44 lines of `endgame.cpp`
unrun and 139 of its 371 branches untaken (RAR-E76).

The coverage is read by a second program, the terms harness: the tag's
sources with `evaluate.cpp` included into one file that calls the tag's
own FEN setter and `Evaluation<TRACE>`, and writes each position's value,
path, phase, scale factor and every term's two halves. It holds no bridge
patch, so it and the DLL are the tag built by two routes. It is
Stockfish's code by inclusion and is not tracked:

| File | Builds against | SHA-256 |
|---|---|---|
| `local/tools/donor-eval/sf11_terms.cpp` | Stockfish `sf_11`, `src/`, unpatched | 3fdb0222b2ea819265aad855adf7abbd29d6a98b81f963a6c37be104101297a4 |

To write it again: `main(fens, out, clock)` runs the tag's `main`'s
initialisation, makes one `Thread` with contempt zero, and for each line
replaces the FEN's fifth field with `clock` (or keeps it, for `fen`),
sets the position, writes `check` for a position in check, and otherwise
the value of `Evaluation<TRACE>(pos).value()`, which must equal
`Eval::evaluate(pos)`, whether a specialised function or the lazy exit
returned it, the material entry's phase, the scale factor, and
`Trace::scores`; it returns from `main` so that gcov writes its counts.

The recipe, in Git Bash with MSYS2's MinGW64 `g++` and `gcov`:

    bash tools/donor-eval/build_terms.sh <stockfish clone> <dir>            # <dir>/sf11_terms.exe
    bash tools/donor-eval/build_terms.sh <stockfish clone> <dir> coverage   # <dir>/cov/src/sf11_terms_cov.exe
    python -I tools/donor-eval/parity/make_corpus.py <B.0 corpus> <rows s139> <rows o13> <pool>
    python -I tools/donor-eval/parity/make_clustered.py <pool>
    python -I tools/donor-eval/parity/add_crafted.py <pool>
    python -I tools/donor-eval/parity/select_fixture.py <dir>/cov/src <pool> <fixture>
    bash tools/donor-eval/terms_coverage.sh <dir>/cov/src <fixture>.fens <report>
    rarog-donor.exe donor-parity <fixture>.fens <parity.tsv>                # a clock0 build
    <dir>/sf11_terms.exe <fixture>.fens <terms.tsv> 0
    python -I tools/donor-eval/parity/write_fixture.py write <parity.tsv> <terms.tsv> <fixture>.src tests/data/eval-parity-v1.tsv
    python -I tools/donor-eval/release_check.py sf11 <release exe> <parity.tsv>

The pool is B.0's corpus, positions of at most twelve men from the
kernel's games and the donor arm's, random placements of each material
signature the tag's material table treats on its own, placements with the
men near the pawns, one family written out, and two positions built by
hand from a rule's inequalities; every FEN has clock 0 and no position is
in check. The selection takes a base by rule and then, for each line or
branch the base misses, one witness found by bisection. Under `clock0`,
`donor-parity` needs FENs with clock 0: it compares the bridge with the
tag's FEN setter, which reads the FEN's. `write_fixture.py` refuses to
write unless the bridge and the harness agree on every value, and
`write_fixture.py check <fixture> <parity.tsv>` holds a table made again
against the tracked one. One ending departs from the donor since RAR-E82: a
bishop and a knight against a bare king are worth 4,800 less, 69 rows of the
fixture and 913 of the pool. `write_fixture.py` and `port-check` apply it, so
a difference they print is another one; the pool's own table still holds the
donor's values. RAR-E76 has the inputs' and outputs' hashes; the
pool with its two tables is under
`local/analysis/artifacts/e441-2026-12-04/`.

### Witnesses

Lines and branches do not count weights: a table entry no fixture
position reads is not held. `src/eval/classical/sensitivity_tests.rs`
changes each of the port's weights by one either way under `texel` and
requires a fixture value to move; a change no legal position can see is
listed there with its reason. For the rest the fixture did not pin,
witnesses were appended, each valued by the donor and never by the port:

1. The finder, `cargo test --release --features texel --lib
   find_witnesses -- --ignored`, with `RAROG_WITNESS_FROM` naming the
   pool's `pool-parity.tsv` and `RAROG_WITNESS_OUT` a file, wrote the first
   pool row each change moves: 66 positions, which keep their pool
   source tags.
2. No pool position pins the phase's two limits or the space threshold:
   its 309 non-pawn materials hold no total a one-unit change of a limit
   moves the phase at, and none of 12,221. Four positions written by hand
   do, random legal placements of four materials from which the finder
   chose (`man:phase-limits`, `man:midgame-limit`, `man:endgame-limit`,
   `man:space-threshold`; the generator is `witnesses/craft.py` under
   the artifact folder above).
3. The fixture's list with the 70 appended, valued by `donor-parity` on
   the `clock0` bridge RAR-O14 played and by the terms harness, written by
   `write_fixture.py`; its first 6,081 rows are unchanged.

## The port inside the kernel

`--features sf11,port-check` (which takes `clock0`) evaluates every
position the DLL evaluates with the port as well, each thread with its
own tables. At the first value that differs, in the donor's units, it
prints the FEN and both values and exits 3; at the end it prints how many
evaluations it compared. Its `bench 13` and `bench 11` are the `clock0`
bridge's and the engine's, 4,391,755 and 1,303,042 nodes (5,009,058 for
`bench 13` before the port's draw verdict, PLAN E.4.4.2).

## Bridge price

`RAROG_HCE_BRIDGE_REPEAT=<n>` rebuilds each position `n` times and
evaluates it once, without changing a score, so
`tools/oracle-hybrids/bridge_price.py` reads the bridge's share of the
time a node as for RAR-O08's hybrids.

Licence: Stockfish is GPL-3.0. The patches are diagnostic diffs against
its tags, are not tracked and ship nowhere.
