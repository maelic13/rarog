# RAR-P82 — E.6.1's card: the evaluation's cost in the fitted engine's node, function by function, and what a neutral rewrite of it could take out — REGISTERED 2026-12-19

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-19 by the agent, before any build, timed
  pass or sample. Timed reads on the idle host, a few minutes. Zero games.
- **Kind:** performance qualification. Evidence layer: nodes a second, nanoseconds
  a node and shares of CPU samples. None is Elo.
- Disposition: open — registered 2026-12-19, before any build.
- **Research question:** RAR-P81 read the port's evaluation 4.6 ns a node over
  Stockfish 16 HCE's, under RAR-P77's line of 10. The fit (E.17.2) has since
  changed the tree, and no read has split the evaluation by function on this
  search. Is the excess still under 10 ns, and does any function of the
  evaluation hold 1% of the samples or more that a behaviour-neutral rewrite
  removes?
- **Use, frozen now** (RAR-P77's use 1, made exact):
  1. *The excess* is the evaluation's share of the port's samples times the
     port's ns a node, less Stockfish 16 HCE's 24.29% (RAR-P77's charge) times
     its own. It is under the line when both the pooled passes and each arm's
     fastest pass put it under 10 ns.
  2. *A removable item* is work inside the evaluation that the engine already has
     elsewhere (kept by the board or in a table's entry), that nothing reads, or
     that the compiler decides at run time though it is known when compiling;
     or the same arithmetic in fewer instructions. Its bound is the samples on
     the lines the rewrite would delete. An item bounded under 1% of the samples
     is not pursued.
  3. *An item bounded at 1% or more is tried,* not argued: a throwaway prototype
     in a worktree, `bench 13` and `tests/classical_parity.rs` exact, read by
     PROCESS's pooled read on `bench 13` (four `pext` PGO builds an arm, step 1,
     step 2 only in between). An accept opens E.6.2 with that item.
  4. *E.6 closes `NO_CHANGE`* when the excess is under the line and no prototype
     is accepted. An excess at or over the line keeps E.6 open whatever the items
     say, and then the count of evaluations a node in Stockfish 16 and E.17.3's
     price match are taken; under it neither feeds a decision and neither is run.
- **Arms:** *port*, `e6-evaluation-speed` at the commit that adds this record,
  engine source as on `master` at `0ba0402`, `pext` with PGO and line tables,
  `bench 13` 1,951,663; *Stockfish 16 HCE*, RAR-P77's file by hash
  (`041396A4…74D25442`), `Use NNUE=false`.
- **The reads.**
  1. *Rates:* RAR-P81's read 1 (281 game positions, one process, one thread, Hash
     128, `go nodes 150000`, the table carried, one logical CPU, the host checked
     before each pass), the two arms interleaved, **six passes** an arm, since two
     were too few in RAR-P77.
  2. *Profile:* the same workload on the port, sampled as RAR-P81 did (unpinned),
     **eight passes**, so a share of 1% is known to about ±0.06. Each sample is
     charged to its block by RAR-P81's rule, and inside the evaluation to the
     innermost function, with the score arithmetic, the geometry helpers and the
     counting helpers charged to the function that called them. The helpers are
     also totalled on their own, and samples are read by source line for uses 2
     and 3.
- **Items named before the read,** from the source:
  - *The score in one word:* a middlegame and an endgame value are two `i32`
    added one after the other (`Score`, 2.5% of the samples by innermost frame in
    RAR-P75). `PsqSum` already packs the board's sum.
  - *The kind and colour of piece:* `Maps::pieces` is one function matched on both
    at run time unless the compiler makes a copy of each.
  - *The material sum:* `pieces::evaluate` counts every piece again for the space
    term, though the material entry holds the same total (`non_pawn`).
  - *The shelter's cache:* one king square a side and pawn entry; a second slot
    (the cross-engine review of 2026-12-10) is bounded by the share of
    `compute_king_safety` and `shelter`.
- **Interacting quantities:** as RAR-P81: the two engines search different trees,
  and a node is not one unit of work across them. Stockfish 16's share is 24,714
  samples of a debug build 6% slower than the rated one, ±0.5 on 24.29%, about
  1.7 ns. A smaller `Score` also changes what the compiler keeps in registers, so
  a prototype may lose time outside the lines it deletes.
- **Exposure before this prediction:** RAR-P77's shares by function on the old
  kernel, RAR-P81's blocks (the evaluation 23.73%), the source. RAR-P81's samples
  were not split by function.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-19):**
  - *Rates:* the port **2.98M** nodes a second [2.80M, 3.15M]; Stockfish 16 HCE
    **3.20M** [3.05M, 3.30M]; the ratio of the nodes **1.08** [1.03, 1.14].
  - *The evaluation* **24.0%** [22, 26.5], 80 ns; over Stockfish 16's by **+5 ns**
    [−2, +12]; P(at or over 10) 0.08.
  - *Its functions at 1% or more,* callers' share: `Maps::pieces` 6.3%, `king`
    2.8%, `threats` 2.2%, `Maps::new` 1.8%, `ClassicalEvaluator::value` 1.2%,
    with `pieces::evaluate` and `passed` at about 1.0%. The score arithmetic by
    innermost frame 2.8% [2.0, 3.6].
  - *Items bounded at 1% or more:* the score in one word 0.75; the kind and
    colour of piece 0.2; the material sum and the shelter's cache 0.05 each.
  - *The score in one word, if tried:* +0.6% [−0.5, +1.8], accepted 0.3.
  - *E.6 closes at this card:* 0.65.
- **Stop rule:** one run of each read. Read 1 is disturbed when an arm's passes
  have a standard deviation over 1.5% of their mean, and is then run once more;
  a second disturbed run is reported as a range. A prototype is one build of the
  item as named, not tuned after its read.
- **Files:** `local/analysis/artifacts/e61-2026-12-19/` (ignored).
- **Read 1, two runs that do not count (2026-12-19).** The first ended disturbed
  by the stop rule: the port 362.9 ns pooled, standard deviation 1.96%; Stockfish 16
  HCE 320.9 ns, 2.16% (`rates_run1.json`). The repeat was stopped after four of its
  six passes (the port 390 to 434 ns, `rates_run2_stopped.log`) when the maintainer
  said the machine was in use. The host check before each pass let both through at
  up to 7.2% busy. The arms require an idle host and neither run had one, so neither
  is a read and the stop rule's repeat is not spent by them.
- **AMENDED 2026-12-19, before the next pass:** the maintainer gave the host idle
  for the night. Read 1 is run again whole under the same rules, then read 2.
  *Exposure by now:* the run above, which puts the port's node at 1.13 times
  Stockfish 16's, outside nothing but above the centre; RAR-P81's old samples split
  by function while the host was in use (the same evaluation on the older tree:
  `Maps::pieces` 6.07%, `king` 3.31%, `Maps::new` 3.11%, 1.53% of it the board's
  search for the kings' blockers, the score arithmetic about 2.5% by innermost
  frame); and the compiled code, in which `Maps::pieces` has one copy a side and
  compares the kind of piece at run time in its loop. The predictions stand as
  frozen. The two prototypes, *word* and *kind*, were written before the profile so
  that one idle night holds every read; use 3 still decides whether they are read.
