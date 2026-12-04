# RAR-P75 — E.4.4.3's reads: the port's cost a node, its calls and its tree, against the head and the `clock0` bridge

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-04 by the agent, before any build
  or run below. The counts and the tree are the agent's; the timed reads
  and the profile need an idle host and run when the maintainer frees it.
- **Kind:** performance qualification and a zero-game census (PLAN
  E.4.4.3). Evidence layer: node counts, call counts, nodes a second and
  shares of CPU samples; none is Elo.
- Disposition: open
- **Arms.**
  - *The port*: `e4-rebuild` at `2a827c5` (engine source of its head),
    `bench 13` **4,391,755 / EBF 2.341**.
  - *The head*: `1ea50ec`, the last commit before the switch, whose
    engine source is the 2.8.0 release's (`23b60bc`) but for the version
    and a function's name, `bench 13` **3,694,298 / EBF 2.324**.
  - *The `clock0` bridge*: the bridge crate at the port's commit,
    `--features sf11,clock0`, beside `sf11_eval.dll` `DE5387D5…`, the DLL
    RAR-O14 played. It shares the kernel and, since E.4.4.2, the port's
    draw verdict, so its `bench 13` is the port's (4,391,755; PLAN E.4.4.2).
  - All `rustc 1.100.1`, pext. The bridge cannot be PGO-built, so the
    port is read against it as plain builds on both sides, and against
    the head as PGO builds on both sides.
- **What the reads are for.** Three decisions, frozen here:
  1. *The cost premise* (PLAN E.4.4.3): the port slower than the bridge
     arm falsifies E.4.0's premise that the port costs no more than the
     function RAR-O13 and RAR-O14 played through the bridge; the step
     records it and the unit is decided again.
  2. *Repairs before the tune*: a profile item of 1% of the samples or
     more in the port's own code (`src/eval/classical`) whose work a
     behaviour-neutral rewrite removes (work done twice, or done where no
     consumer reads it) is repaired before E.4.4.4, at the exact
     fingerprint with PROCESS's pooled read. A term's own inherent cost
     is not an item.
  3. *The tail*: the decided endings RAR-E76 left above ten times the
     head's tree at depth 14, and `bench 13`'s position 15, are read on
     the port; their cause is named, or they are carried to F.6 with
     D.19's stall.
  The port's node rate against the head decides nothing: it sizes the
  speed the paired run (E.4.4.4) plays with, at about 2 Elo a 1% of node
  rate at `3+0.03` (a prior from three earlier reads, not a rule).
- **Exposure before this prediction.** Single `bench 13` runs of plain
  base-tier builds during E.4.4.2's verification, on a host not idle:
  the head about 1.94 to 1.96 M nodes a second, the port 1.76 and 2.07 M
  for one binary at two moments. Their spread is larger than the effect
  asked about and their trees differ; they are not a read. RAR-O14's
  harness rates (14 games at a time, 1.12 M for the bridge arm against
  1.30 M for the base) are not a read either.

## The reads

1. **The tree.** `tools/oracle-hybrids/tree_stats.py run` on
   `tools/nps_positions_v1.jsonl` (200 positions, `go depth 14`, Hash 64,
   a fresh process a position), on plain pext builds of the port and the
   bridge; the head's run is RAR-E76's (`tree-native.jsonl`, the same
   engine source). `tree_ratio.py` gives the table RAR-E76 gave, port
   over head, and the bridge's run is compared position by position.
2. **Evaluations a node and their callers** (D.21's count, RAR-P69's
   table row): a throwaway `diag` patch counts each call of the
   evaluator by site (the node, quiescence, the depth limit) and each raw
   evaluation the table supplies, on `bench 13` and on D.16.3.1's 281 game
   positions (`drive_nodes.py`: one process, one thread, Hash 128,
   `go nodes 150000`, the table carried), on both the head and the port.
   The counting builds must give their arms' fingerprints. Never
   committed.
3. **Node rate, the port against the head**: four pext PGO builds an arm
   (`tools/nps_build_pool.ps1`), PROCESS's two-step pooled read on
   `bench 13` and the game-position read on `tools/nps_positions_v1.jsonl`
   (`tools/nps_read.py`). The trees differ, so the bench read carries
   `nps_read.py`'s warning and the bench's time is reported beside it.
4. **Node rate, the port against the bridge**: four plain pext builds of
   the port and four copies of one plain bridge build, the DLL beside
   them, read the same two ways. The trees are equal by fingerprint.
5. **The profile**: D.16.3.1's sampler (`sampler_games.py`) on a PGO pext
   build of the port over the 281 game positions (`drive_nodes.py`),
   charged by function with the PDB (`rg_funcs.py`'s rule), beside
   D.16.3.1's 42,055 samples of the head's kernel.

The host must be idle for reads 3 to 5 (`nps_read.py` checks it before each
step); builds run before them and nothing runs during them.

## PRE-REGISTERED PREDICTION (frozen 2026-12-04, before any build or run)

- **Tree.** The port's positions visited equal the bridge's at every
  depth on every position both finish (0.97). Port over head at depth
  14: **1.13** [1.03, 1.23] (RAR-E76's clock-0 arm read 1.164 with the
  head's draw verdict; the port's verdict cut `bench 13` by 12%, most of
  it a stalemated bare king, which the game positions reach less). The
  three decided endings above ten times the head's stay above ten times
  (0.75).
- **Calls.** Evaluations a node on the game positions **0.48**
  [0.43, 0.53] on the port, against the head's (RAR-P69 read 0.483 on this
  kernel): a call site is reached by the search's shape, which the
  evaluation moves little.
- **Port against the head, game positions: −5%** [−15%, +5%] in nodes a
  second; P(the port faster) 0.25. Basis: D.16.3.1 priced Rarog's
  evaluation at 25.9% of the kernel's samples, about 107 ns a node, and
  Stockfish 16's classical one in its own search at 75.6 ns; this port is
  a first write, with no incremental piece-square sum, the material key
  counted from the board at every call and two tables probed per call.
  The bench read: the same, ±5 more for its different tree.
- **Port against the bridge: +6%** [−2%, +14%]; P(the port slower,
  resolved) 0.10. Basis: RAR-O13's bridge price was 8.8% of a node for
  `sf_16`'s, the conversion and the call, which the port does not pay,
  against a native Rust port of a C++ evaluation the DLL compiles with
  MinGW `g++`.
- **Profile.** At least one item by decision 2's definition (0.6). The
  likeliest: the piece-square and material sum over every man at every
  call (an incremental sum is the board's change and E.4.4.3's item by
  the handoff), and the material key counted from ten popcounts.
- **Most likely failure:** a port slower than the head by more than 15%,
  where the attack maps and the king's danger cost more than Rarog's
  terms did; it would not decide anything by itself, but it would move
  the paired run's expected value by about −30 Elo.

## Falsification and the frozen rules

- Decision 1 fires when the port's read against the bridge resolves
  slower: its estimate below zero and its 95% interval's upper end below
  zero, after `nps_read.py --extend` where step 1 leaves it open. An
  unresolved negative estimate is reported as "not shown faster" and
  decides nothing.
- Decision 2's items are listed with their share and the rewrite that
  removes them; each repair is its own engine commit with the fingerprint
  4,391,755 exact and PROCESS's pooled read, at E.4.4.3's close or as a
  sub-step before E.4.4.4.
- Decision 3: a cause is named only if an intervention on the port moves
  the tail (an observation read from counts is a hypothesis); otherwise
  the positions are carried to F.6 with D.19's.
- The prediction misses where a figure lies outside its band.
