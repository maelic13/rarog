# RAR-P81 — E.16.7: the port's node beside Stockfish 16 HCE's, and its search side beside the oracle's on the same trees — REGISTERED 2026-12-14, before any timed pass or profile

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14 by the agent. Timed reads on the idle
  host, about a quarter of an hour. Zero games: E.16.7's fixed match, which reads
  RAR-M92's price again, is not part of this and stays open.
- **Kind:** performance qualification. Evidence layer: nodes a second,
  nanoseconds a node and shares of CPU samples. None is Elo.
- Disposition: open
- **Research question:** with the rebuilt board in, what does the port's node cost
  beside Stockfish 16 HCE's, block by block, and is the port's side of the node,
  everything but the evaluation, slower than the reference search's own code on
  the same trees?
- **Use,** as E.16.7 froze it:
  1. A search side slower than the oracle's beyond the read's noise is a defect of
     the port, repaired under E.15.7's rule; otherwise that question closes.
  2. The evaluation's excess over Stockfish 16's, in ns a node, sizes E.6.
  3. The ratio of the two nodes restates the speed term, whose price in Elo waits
     for the match.
- **Arms:** *port* and *port plain*, `search-rebuild` at the commit that adds this
  record, `pext`, with PGO and without; *Stockfish 16 HCE* and *Stockfish 11*,
  RAR-P77's files by hash; *the oracle*, `local/oracle/sf-oracle.exe`, Stockfish
  `feb944e2` on Rarog's evaluation through a DLL, GCC `-O3` with LTO and no PGO.
- **The reads.**
  1. *Rates:* RAR-P77's workload and driver: 281 game positions, one process, one
     thread, Hash 128, `go nodes 150000`, the table carried, one logical CPU, two
     passes an arm, interleaved, the host checked before each. Arms: port, port
     plain, Stockfish 16 HCE, Stockfish 11.
  2. *The same trees:* the 200 game positions at `go depth 13`, Hash 16, one
     `ucinewgame`, in order, by port plain and the oracle, three passes each,
     interleaved, one logical CPU. The node totals must be equal, or the read does
     not count.
  3. *Profiles,* on the workload of the read they divide: the port's blocks on
     read 1's; on read 2's, the share of samples outside the evaluation, for port
     plain and for the oracle, whose evaluation is its DLL. What the oracle spends
     in its own code to hand the board over counts against it.
     Blocks: *evaluation*, anything under it; *table*, the table's functions;
     *board*, the board's functions but for the enemy's attack map, which RAR-P77
     counted with the search; *search side*, the rest.
     Stockfish 16's shares are RAR-P77's: evaluation 24.29%, search side 35.38%,
     table 11.86%, board 28.29%.
  4. *Evaluations a node,* from a `diag` build on `bench 13`.
- **Interacting quantities:** Stockfish 16 and the port search different trees, and
  the port's search is about three and a half years of development younger, with
  more histories to read a move. The oracle's board also keeps what its network would need and the
  port does not, so a faster port is expected and shows no merit of its own; only
  a slower one decides anything. Two compilers, MSVC-linked LLVM and GCC.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-14):**
  - *Rates:* port **3.00M** nodes a second [2.80M, 3.20M], 333 ns; Stockfish 16
    HCE **3.10M** [3.03M, 3.17M]; the port's node over Stockfish 16's **1.03**
    [0.96, 1.12]. RAR-P77 had 1.26.
  - *Blocks of the port:* evaluation 25.5% [23, 28], 85 ns [75, 97], over Stockfish
    16's by **+7 ns** [−3, +19]; table 5% [4, 7]; board 19% [16, 22]; search side
    50% [46, 54], over Stockfish 16's by +55 ns [+35, +75].
  - *The same trees:* the port's node outside the evaluation over the oracle's
    **0.80** [0.65, 0.97]; P(slower than the oracle's) 0.05.
  - *Evaluations a node:* 0.60 [0.50, 0.72].
  - *Basis:* RAR-P80's rates on `bench 13`, the profiles of that night on
    `bench 13`, RAR-P77's table. *Exposure:* both on another workload; the oracle's
    own rate on the 200 positions, 1.73M nodes a second, seen once while this was
    written. *Most likely failure:* the rate on game positions at 150,000 nodes,
    where the tables are colder than on `bench 13`.
- **Stop rule:** one run of each read. Passes of an arm more than 1.5% apart in
  read 1 or 2 mark it disturbed, and it is run once more.

## RESULT — appended after the reads

## PREDICTION CALIBRATION — appended after the reads
