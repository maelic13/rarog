# RAR-P81 — E.16.7: the port's node beside Stockfish 16 HCE's, and its search side beside the oracle's on the same trees — REGISTERED 2026-12-14, READ 2026-12-14

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-14 by the agent. Timed reads on the idle
  host, about a quarter of an hour. Zero games: E.16.7's fixed match, which reads
  RAR-M92's price again, is not part of this and stays open.
- **Kind:** performance qualification. Evidence layer: nodes a second,
  nanoseconds a node and shares of CPU samples. None is Elo.
- Disposition: observation — the port's node is **334.0 ns**, 1.087 times Stockfish 16 HCE's, from 1.26 in RAR-P77; its evaluation costs 4.6 ns a node more, from about 20. Outside the evaluation the port costs 0.73 of the oracle's time on the same 13,130,540 nodes, so its search side is no defect and that question closes. The price in Elo moved to E.4.4.5's meter, item 4, when E.16.7 closed.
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

## RESULT — read 2026-12-14

Arms at `c15e6b4`: port `3ED4CDF4…A9FC`, port plain `A300A5AE…6ABC`, the oracle
`7ED35B04…86DD` with its DLL `F07815AE…3046`.

**1. Rates,** both passes pooled, no pass over 0.6% from its other, the host at
0.8% or less before each:

| Arm | Nodes a second | ns a node |
|---|---:|---:|
| port | 2.994M | 334.0 |
| port plain | 2.773M | 360.6 |
| Stockfish 16 HCE | 3.254M | 307.3 |
| Stockfish 11 | 3.269M | 305.9 |

The ratio of the nodes is **1.087**. Stockfish 16's file read 3.10M in RAR-P77 and
3.21M before it, so a session's level moves by some percent and arms compare only
inside one.

**3. The port's blocks** (27,016 samples) beside Stockfish 16's (RAR-P77's shares
at this read's rate):

| Block | Port | ns a node | Stockfish 16 HCE, ns | Excess | RAR-P77's excess |
|---|---:|---:|---:|---:|---:|
| Evaluation | 23.73% ± 0.51 | 79.2 | 74.7 | **+4.6** | +20.2 |
| Search side | 50.33% ± 0.60 | 168.1 | 108.7 | +59.3 | +79.6 |
| Table | 4.94% ± 0.26 | 16.5 | 36.5 | −20.0 | −8.2 |
| Board | 21.01% ± 0.49 | 70.2 | 86.9 | −16.8 | −4.3 |

RAR-P77's figures are the old kernel's, another search on another tree, so the two
last columns do not show what one change did.

**2. The same trees.** Both searched 13,130,540 nodes. Port plain 388.0 ns a node
(5.10, 5.10 and 5.08 s), the oracle 569.9 (7.51, 7.47 and 7.47 s). Outside the
evaluation port plain spends 70.37% of its samples, **273.0 ns**, and the oracle
65.79%, **374.9 ns**: **0.73**. The oracle's board keeps what its network would
need and its build has no profile, so this says only that the port is not the
slower one.

**4. Evaluations a node** on `bench 13`: **0.451** (1,271,375 of 2,817,446), with
0.468 attack maps, 0.457 sets of check squares, 1.460 blocker searches and 1.254
exchange tests a node, 0.837 of them played out.

**What it decides.** The port's search side is not slower than the reference's
code on the same trees: no repair, and that half of E.16.7 closes. The
evaluation's excess is under the 10 ns below which RAR-P77 closes the neutral
speed work on it, if no function of it at 1% of the samples can be had for
nothing; that check is E.6.1's. The speed term is 8.7% of a node, from 26%.

**Not as registered:** the profiles were taken twice. Suspending a thread pinned
to one CPU took milliseconds, and the first pass caught 821 samples of the port
and 305 of port plain; all three were repeated unpinned, which moves no share by
intent. The first set is kept beside the second.

Files: `local/analysis/artifacts/e167-2026-12-14/` (ignored).

## PREDICTION CALIBRATION

| Prediction | Read | |
|---|---|---|
| Port 3.00M [2.80, 3.20] | 2.994M | hit |
| Stockfish 16 HCE 3.10M [3.03, 3.17] | 3.254M | miss, faster |
| Ratio 1.03 [0.96, 1.12] | 1.087 | inside |
| Evaluation 25.5% [23, 28], +7 ns [−3, +19] | 23.73%, +4.6 | inside |
| Table 5% [4, 7] | 4.94% | hit |
| Board 19% [16, 22] | 21.01% | inside |
| Search side 50% [46, 54], +55 ns [+35, +75] | 50.33%, +59.3 | hit |
| Outside the evaluation over the oracle's 0.80 [0.65, 0.97] | 0.73 | inside |
| Evaluations a node 0.60 [0.50, 0.72] | 0.451 | miss, low |

Both misses are of numbers I carried over without a reason: Stockfish 16's rate
from one earlier session, and the count of evaluations from a guess that the new
search evaluates more often than the compact kernel, whose 0.489 (RAR-P75) was
counted on another workload.
