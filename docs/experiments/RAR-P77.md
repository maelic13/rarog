# RAR-P77 — The port's node beside Stockfish 16 HCE's, block by block: D.16.3.1's instrument pointed at the rebuilt evaluation

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-04 by the agent, before the charge
  below was run and before any timed pass. Read 1 is the agent's and takes
  no host time; read 2 is timed, about three minutes, and runs on the
  maintainer's idle host.
- **Kind:** performance qualification, zero games (PLAN Phase E's speed
  programme: E.0's levers 2, 5 and 9, the step the re-plan of 2026-12-04
  enters as E.6, and E.7). Evidence layer: shares of CPU samples, nodes a
  second and nanoseconds a node; none is Elo.
- Disposition: open
- **Research question:** D.16.3.1 set the old head's node beside Stockfish
  16 HCE's: 412.7 ns against 311.2, three quarters of the difference on
  the search side and a third in the evaluation (107.1 against 75.6 ns).
  The evaluation is now the port of `sf_11`'s. Where is the port's node
  dearer than Stockfish 16 HCE's, block by block?
- **What the reading is for, frozen now:**
  1. *The evaluation's cost (E.6).* The evaluation's excess over
     Stockfish 16 HCE's, in ns a node, sizes the neutral speed work on the
     port. Under 10 ns a node, with no function of the port at 1% of the
     samples or more that a behaviour-neutral rewrite removes, the step
     closes `NO_CHANGE` at its card.
  2. *The search side (E.7).* The search side's excess, restated on the
     port's tree, replaces D.16.3.1's +76.7 in E.7's arithmetic.
  3. *The price of the rate.* The ratio of the two nodes, at RAR-M92's
     1.67 Elo a 1% of node rate, is the speed term of the re-plan's sum
     (`analysis/e_replan_2026-12-04.md`), inferred and labelled so.

  It accepts no change and lands no code.
- **Arms and binaries** (every file exists and is checked by SHA-256
  before a pass; nothing is built for this read):
  - *The port:* `tools/test_engines/rarog-e444port-pext-pgo.exe`, RAR-E77's
    candidate: `e4-rebuild` at `57a56d8`, engine source `e4fa8c1`, pext PGO,
    `bench 13` 4,391,755, SHA-256 `3B96A5EA…CF02FCBF`.
  - *The profiled port:* RAR-P75's profile binary,
    `local/analysis/artifacts/e443-2026-12-04/profile/rarog-port-pgo.exe`
    with its PDB, pext PGO at `1ce965b`, before E.4.4.3's repair (the
    piece-square sum, `e4fa8c1`), `20C18DE3…A306F196`. The 43,786 samples
    are this binary's, so its own rate turns them into nanoseconds.
  - *2.8.0:* `tools/test_engines/rarog-e444base-pext-pgo.exe`, RAR-E77's
    base, `39E06ADA…02FDB832`, `bench 13` 3,694,298.
  - *Stockfish 16 HCE:* `D:\chess\engines\stockfish-16-x64-bmi2-classical-pgo.exe`
    with `Use NNUE=false`, RAR-M89's file, `041396A4…74D25442`.
  - *Stockfish 11:* `D:\chess\engines\stockfish\stockfish-11-x64-bmi2.exe`,
    `271B62DC…D1DA5B02`, the donor's own node, for reference.
- **The reads.**
  1. *The charge (the agent's, no host time).* RAR-P75's four sampler
     passes over D.16.3.1's 281 game positions at 150,000 nodes
     (`e443-2026-12-04/profile/s1.txt` to `s4.txt`) charged by D.16.3.1's
     rule: `attribution.py` unchanged, its items and blocks unchanged,
     `rg_funcs.py`'s tables re-pointed at the function names of `1ce965b`
     and at the port's files (`src/eval/classical`). The node body is
     reported as one item, S1 to S9 together: `rg_funcs.py` split it by
     line ranges cut at `4ea670f`. The script,
     `local/analysis/artifacts/e6-speed-2026-12-04/p77_charge.py`, is
     written after this registration; its mapping is listed with the
     result, and a function it cannot place is reported, not dropped.
  2. *The rates (timed, the maintainer's idle host).*
     `p77_rates.py` in the same folder: D.16.3.1's workload (E.0's 281
     positions, `0F630A34…01C0FFCE`; one process, one thread, Hash 128,
     `ucinewgame` once, `go nodes 150000` a position, the table carried,
     one logical CPU), nodes over time at each search's last report,
     summed; two passes an engine, the five engines interleaved, the host
     checked before each pass by `nps_read.py`'s rule (a busy check is
     tried again, ten times, twenty seconds apart; nothing runs while it
     reads busy). A six-position `--smoke` ended with exit 0 on
     2026-12-04.
  3. *The table.* The profiled port's shares times its own rate, beside
     Stockfish 16 HCE's shares (E.0's 24,714 samples of its debug build,
     D.16.3.1's `sf16_funcs.json`) times the rated binary's rate of this
     read, as D.16.3.1 set them. The port's rate after the repair stands
     beside it.
- **Not read here:** the evaluations a node in Stockfish 16, so whether
  the evaluation's excess is a cost a call or a count (D.16.3.1's unknown;
  the port's own is 0.489, RAR-P75). It needs a counting build of `sf_16`
  and is E.6's card's first item.
- **Interacting quantities / confounds:** the shares are from the port
  before the repair and the rated port is after it; the profiled binary's
  own rate is read so that the two are not mixed. Stockfish's shares come
  from a debug build 6% slower than the rated one (D.16.3.1). The two
  trees differ: quiescence nodes were 32.7% of the old head's tree and
  46.9% of Stockfish's, and the port's share is not read here, so a node
  is not one unit of work across the engines.
- **Exposure before this prediction:** RAR-P75's profile by function
  inside the evaluation (the evaluation 24.95% of the samples) and its
  largest functions outside it; RAR-P75's rates on other workloads (the
  port +2.38% over the head on the 200 game positions, +1.02% on
  `bench 13`); RAR-P76's +1.91%; RAR-E77's harness rates (1.99M against
  1.91M). The driver's six-position smoke printed rates, which the agent
  saw: the port 2.45M, the profiled port 2.41M, 2.8.0 2.51M, Stockfish 16
  HCE 3.20M, Stockfish 11 3.11M. Six positions are not a read; the bands
  below are wider for them.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-04, before the charge and
  before any timed pass):**
  - *Rates.* The port **2.50M** nodes a second [2.42M, 2.58M], 400 ns a
    node; Stockfish 16 HCE **3.21M** [3.15M, 3.27M], D.16.3.1's 3.214M
    again; the ratio **1.28** [1.24, 1.33]. The port over 2.8.0 **+3%**
    [−1%, +6%].
  - *The profiled port's blocks,* share of samples and ns a node at its
    own rate: the evaluation 24.95% (read), **101 ns** [97, 105]; the
    search side **44.5%** [42%, 47%], 180 ns; the table **7.3%**
    [6.3%, 8.3%], 30 ns; the board **22.5%** [20.5%, 24.5%], 91 ns.
  - *Excess over Stockfish 16 HCE,* ns a node: the evaluation **+25**
    [+20, +31]; the search side **+70** [+57, +83]; the table **−7**
    [−11, −3]; the board **+3** [−6, +11]; a node **+92** [+80, +105].
    P(the evaluation's excess under 10 ns) 0.03.

  Basis: D.16.3.1's table on the old head; the port's evaluation share
  (24.95% against 25.9%) and its equal calls a node (0.489 against 0.483);
  three accepted passes of about half a percent each since D.16.3.1; the
  port's tree 1.164 times the head's at depth 14, which moves the search
  side's share by an unknown amount. Most likely failure: the search
  side's share, if the port's tree holds a different share of quiescence
  nodes.
- **Falsification criteria:** the prediction misses where a figure lies
  outside its band.
- **Stop rule:** read 2 is one run of two passes. A pass refused for a
  busy host after its ten tries ends the run without a result, and the run
  is started again whole; an engine's two passes more than 1.5% apart mark
  the read disturbed, and it is run again once.
- **The maintainer's command,** from any directory, on an idle host
  (about three minutes):
  `D:\code\rarog\.venv\Scripts\python.exe D:\code\rarog\local\analysis\artifacts\e6-speed-2026-12-04\p77_rates.py`.
  It writes `rates.json` beside itself and prints one line a pass.
- **Retry trigger:** a fresh profile of the head of the day replaces this
  one at E.6's card; this read is not repeated on these binaries.
- **Read 1, the charge (2026-12-04, the agent's; no host time).**
  `p77_charge.py` (SHA-256 `10DFCF86…6CB1E556`) on the four passes, 43,786
  samples, 0.10% with no engine frame; its output is `charge.txt` and
  `charge.json` beside it. Shares of the profiled port's samples: the
  search side **46.89%**, the evaluation **23.85%**, the table **7.26%**,
  the board **21.04%**, other 0.96%.
  - *Search side:* quiet scoring 12.52% (`compact_quiet_score` 9.92%,
    `append_compact_quiets` 2.60%); the node body 15.23% (S1 to S9, of it
    `compact_negamax` 12.33%); the picker 7.21%; correction 3.99%; history
    updates 2.58%; threat maps 2.25%; the quiescence body 1.62%; capture
    scoring 1.04%; the driver 0.43%.
  - *Evaluation:* E1 (entry, attack-map set-up, combination, scale)
    **8.18%**: `Maps::new` 1.64%, `psq_score` 1.60%,
    `ClassicalEvaluator::value` 1.04%, `pieces::evaluate` 0.86%,
    `initiative` 0.51%, the two counting helpers 0.68%, `scale_factor`
    0.31%, the rest score arithmetic and small helpers. E2 pieces and
    mobility 5.84%; E3 king safety 3.73%; E4 threats 2.03%; E7 pawns
    1.66%; E8 material and endgames 1.28%; E5 passed pawns 0.90%; E6
    space 0.24%.
  - *Table and board:* the probe 4.83%, the key and prefetch 2.23%, the
    store 0.21%; generation 7.21%, make and unmake 5.95%, the exchange
    test 5.48%, check information 2.40%.
  - *The mapping where it departs from RAR-P75's count:* the port's
    `slider_blockers` (1.12%) is charged to the board's check information,
    as Stockfish's is inside `set_check_info`, and the draw verdict to the
    node's entry, so the evaluation reads 23.85% where RAR-P75's count of
    its own module read 24.95%. Score arithmetic and geometry helpers are
    charged to their caller. 0.87% of the samples are engine code the
    script could not place (`Board::attacked_by` 0.31% the largest),
    reported and in no block.
  - *What it says before read 2, in shares:* Stockfish 16 spends 4.05% of
    its own node on E1 and 20.2% on the terms (D.16.3.1: 12.6 and 63.0 of
    311.2 ns). At the predicted ratio of 1.28 the port's terms are 20.1%
    of Stockfish's node and its E1 10.5%, so the evaluation's excess is in
    E1 and not in a term. E.4.4.3's repair has since taken `psq_score` out
    of it. Inferred until read 2 gives the rates.
- **Calibration of read 1 (2026-12-04; shares only):** the search side
  46.89% against 44.5% [42%, 47%], inside, 2.4 points above the centre;
  the table 7.26% against 7.3% [6.3%, 8.3%], inside; the board 21.04%
  against 22.5% [20.5%, 24.5%], inside, 1.5 below the centre. The
  evaluation's share was read before the prediction and is restated by the
  mapping above, not predicted. The nanoseconds and the excesses are
  read 2's, and the disposition stays open until it.
- **Read 2, the first run (2026-12-04, the maintainer's host): disturbed
  by the stop rule, not a result.** Every search reported, the host check
  passed at each pass on its first try (busy 0.4% to 3.3%), and the file
  is kept as `rates_run1.json` beside the driver (SHA-256
  `134447CE…3298F3A1`). Nodes a second, the two passes pooled, and how far
  apart the passes were: the port 2,469,462 (0.84%); the profiled port
  2,433,321 (0.14%); 2.8.0 2,378,202 (0.23%); Stockfish 16 HCE 3,077,910
  (1.05%); Stockfish 11 3,095,608 (**3.59%**: 3,152,116 and 3,041,091).
  Stockfish 11's passes are more than 1.5% apart, so by the stop rule the
  read is disturbed and is run again once, whole. The two engines that
  ran last in a pass are the two whose second pass fell, which fits load
  arriving at the end of the run and is not shown. Nothing is read from
  this run: no table, no calibration, and the plan's speed figures stay
  the prediction's. If the second run is disturbed as well it is recorded
  with its spreads and the maintainer decides whether a third is worth
  the host; the rule gives one repeat.
