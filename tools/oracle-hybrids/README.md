# Oracle hybrids: a donor's search on Rarog's evaluation

Diagnostic instruments, never Rarog code and never a release. Each one runs a
donor engine's search unchanged and swaps only the raw evaluation it reads for
Rarog's hand-crafted evaluation, scaled into the donor's units. Played against
Rarog's own search on the same evaluation, they measure how much a search shape
is worth on this HCE (RAR-O08).

| Hybrid | Donor | Recipe | Bridge |
|---|---|---|---|
| Stockfish classical | `9587eeeb` | the oracle bundle's `oracle/hybrid` tree | `rarog_hce.dll`, the tree's `hybrid/rarog-hce-ffi` |
| Stockfish dev | `def601cc` (2026-11-10) | `stockfish-def601cc-rarog-hce.patch` | `rarog_hce.dll`, `oracle-hce-ffi` |

## Where the recipes are

A donor's tree or a patch against it is the donor's code, and the tree
holds no other engine's code (maintainer decision 2026-12-03). The recipes
and the built hybrids are under `local/`, which Git ignores and the
maintainer backs up:

| What | Under `local/` | SHA-256 |
|---|---|---|
| The three oracle tags (`oracle/hybrid` 75d0d43, `oracle/hybrid-ablate` 984f478, `oracle/hybrid-diag` 2682f64), which leave the repository by maintainer decision of 2026-12-03 | `refs/oracle-tags-2026-12-03.bundle` | 2c89ec51b627d283fc2e6b8698373ace410a3d1d446472dc9403bbb03e985bd0 |
| The patch against Stockfish dev | `tools/oracle-hybrids/stockfish-def601cc-rarog-hce.patch` | 14f055ac95ff99c9cdb57f465caa1121c687a16fd1f68e68ffa006d5330f649c |
| The dev hybrid's bridge crate | `tools/oracle-hce-ffi/` | in Git on `master` at `60b37dd` |
| The built classical hybrid and its Stockfish tree | `hybrid/dist/`, `hybrid/stockfish/` | RAR-O03 records the binaries' hashes |

The bundle holds the tags' commits on top of `v2.3.2` (`f931722`):
`git fetch local/refs/oracle-tags-2026-12-03.bundle "refs/tags/oracle/*:refs/tags/oracle/*"`
brings them back into a clone that has that release, and
`hybrid/README.md` and `hybrid/build.ps1` in the tag's tree build it. Each
tag's tree is Rarog 2.3.2 plus `hybrid/`: a snapshot of Stockfish
`9587eeeb`, the last pure hand-crafted-evaluation commit of its master,
whose `Eval::evaluate` calls the bridge; `oracle/hybrid-ablate` adds the
ablation bitmask of PROCESS, *Matched ablation*, and `oracle/hybrid-diag`
the shared counter set.

Without `local/` a hybrid is rebuilt from this description: take the
donor at the commit named, make its evaluation call a DLL that receives
the twelve piece bitboards, the side to move, the castling rights and the
rule-50 clock, rebuilds Rarog's board with `Board::from_placement` and
returns `Evaluator::evaluate` in centipawns from the side to move, and
scale it as *Scale* says. The patch and the bridge crate are also in
Git's history (`git show 60b37dd:tools/oracle-hybrids/stockfish-def601cc-rarog-hce.patch`,
`git show 60b37dd:tools/oracle-hce-ffi/src/lib.rs`); the classical
hybrid's tree is in no ref once the tags are gone.

The bridge rebuilds Rarog's board from the donor's bitboards with
`Board::from_placement` and call `Evaluator::evaluate`. The network is still
loaded, so the `hcescale` command can compare it with the HCE, but the search
never evaluates it and makes none of its incremental updates.

## Scale

`hcescale <file>` prints the mean |raw network| and mean |Rarog HCE| over a
file of FENs. The constant (`Scale1024` in Stockfish's `evaluate.cpp`) is
their ratio in 1/1024, measured on
`local/tools/results/b0-20260913/scale_corpus.txt`, the corpus that gave B.0's
0.406. Stockfish's own wrapper, `scale_evaluation`, then applies as it
does to the network.

## Bridge price and time odds

A bridge costs time a native evaluation would not. Every bridge reads
`RAROG_HCE_BRIDGE_REPEAT` (default 1) and rebuilds the board that many times
per call without changing a score. `bridge_price.py` benches one fixed-depth
tree at repeat 1 and 3, refuses the read if the node counts differ, and
reports the bridge's share of the time per node and the time odds that hand
it back:

    python -I tools/oracle-hybrids/bridge_price.py <engine.exe> <out.json> 3 -- <bench command>

With `--argv` before `--` the bench is the engine's arguments rather than
stdin, for Rarog's driver, whose `quit` aborts a bench read from stdin
(`tools/donor-eval`'s bridge).

## Building

Stockfish dev: clone `def601cc`, `git apply` the patch from
`local/tools/oracle-hybrids/`, then in MSYS2's
MinGW64 shell `make -j profile-build ARCH=x86-64-bmi2 COMP=mingw` in `src/`
(the Makefile fetches the default network). `rarog_hce.dll` must sit beside
the executable, also while the profile bench runs.

## Tree statistics

`tree_stats.py` reads the rule rates a `probes` build of the compact kernel
printed. The kernel and its `probes` feature left the tree at E.15.4; the
tool stays for the records that cite it (RAR-O13, RAR-P75, RAR-E76), and an
archived kernel binary still runs under it:

    python tools/oracle-hybrids/tree_stats.py positions <match.pgn> <positions.jsonl> [count] [seed]
    python tools/oracle-hybrids/tree_stats.py run <engine.exe> <positions.jsonl> <out.jsonl> [KEY=VALUE ...]
    python tools/oracle-hybrids/tree_stats.py compare <base.jsonl> <candidate.jsonl> --floor <salted.jsonl> ...

`run` stops a search past `TREE_STATS_LIMIT_S` seconds (120) and marks it.
The calibration is `analysis/d73_parity_instrument_2026-11-16.md`.

## Reading the limits from a match

`pgn_limits.py` read a fastchess PGN for RAR-O09's matches: games and
terminations, each engine's time a move, and in a node-budget match the
moves above a budget. Those matches ran through the backup harness
(`tools/sprt.ps1`); a fixed-node read now runs through Colosseum
(`tools/colosseum.py match --nodes`), and the script left the tree in Phase D's
second sweep: it is `local/tools/oracle-hybrids/pgn_limits.py`, and in
Git at `3a21f74`.

Licence: Stockfish is GPL-3.0. The patches are diagnostic diffs against
it, are not tracked and ship nowhere.
