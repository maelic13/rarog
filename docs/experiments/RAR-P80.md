# RAR-P80 — E.15.8: the board rebuilt from nothing, beside Basilisk's on one recorded search and against the board it replaces by the pooled PGO read — REGISTERED 2026-12-13, before any engine code and any build

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-13 by the agent, before a line of the new
  board was written and before any build or run it names. The reads are the
  agent's, on the host the maintainer leaves idle for one night. Zero games.
- **Kind:** performance qualification of a behaviour-neutral board change.
  Evidence layer: nodes a second, nanoseconds a recorded node and shares of CPU
  samples. None is Elo.
- Disposition: open
- **Use:** two decisions. Whether the new board replaces the old one, and
  whether the night's work goes on in further cycles.
- **Research question:** how much faster does the engine search the same tree
  on the new board, and is that board as fast as Basilisk's?
- **Arms:**
  - *Base:* `search-rebuild` at the commit that adds this record; its `src/` is
    `c310628`'s. `bench 13` **2,817,446 / EBF 2.264**.
  - *Candidate:* the new board's final tree (`analysis/e158_board_2026-12-13.md`
    has its design), built from a committed, clean worktree; the commit that
    lands has the same tree hash. Same fingerprint.
  - *Basilisk:* its board at `15e6351`, in its own replay program.
- **Why no game:** the candidate searches the same tree, case 1 of
  `docs/rules/gating.md`.

## The reads, in order

1. **The opening profile:** a PGO PEXT build of the base at `bench 13`, sampled
   by E.15.7's instrument, at least 6,000 samples. It gives the board's share
   and the most a rebuild can win. *Stop rule:* under 2%, the work ends there.
2. **The opening replay:** the trace of Basilisk's old engine on its `bench 13`
   (20,997,444 of its 37,895,116 operations, those every board has), through the
   functions each engine's search runs. Classes none, generation, exchange test,
   check test, table-move test and all; three rounds, the best of three passes
   each, one pinned CPU, the arms' order reversed every other round, no PGO,
   as Basilisk read it. Our old functions, which its packet timed, run beside
   them so that the old figure is explained.
3. **The screens,** as many as the night holds: alternating pinned `bench 13`
   runs of the candidate before and after one change, on a plain and a PGO
   build. They choose between forms and accept nothing.
4. **The read that accepts:** PROCESS's pooled PGO read, candidate over base,
   four builds an arm: `pext` for a gain, `avx2` as a no-regression check.
5. **The closing replay:** read 2 again with the final board.

## PRE-REGISTERED PREDICTION — frozen 2026-12-13

- *Opening profile:* the board's inclusive share of the PGO build 20% [16%,
  25%].
- *Opening replay, all classes:* the base through the search's own functions
  **90 ns** a node [83, 97], where Basilisk's packet has 103.2 through the
  others; Basilisk within 2 ns of its recorded 80.4.
- *The accepting read, `pext`:* **+4%** [+1.5%, +7%]; P(accepted) 0.9, P(a
  loss) 0.04. Basis: the items in the card's §3, about 8% of a plain build's
  samples, of which about half is expected to arrive. `avx2`: +3.5% [+1%,
  +6.5%].
- *Closing replay, all classes:* the new board over Basilisk's, as a ratio of
  times, **1.00** [0.94, 1.07]; P(at or under 1.00) 0.5.
- *Most likely failure:* the board's own operations gain and the PGO engine
  does not follow, as with RAR-P78's boards: about a third faster, 2% in the
  engine.

## The decision rule, frozen

- **The board lands** when the accepting read accepts it by PROCESS's speed
  rule, `avx2` passes the no-regression check, and every check of the card's §7,
  items 1 and 2, passes. An accept under +1% is recorded as possibly code
  layout.
- **Basilisk's speed does not gate it** (maintainer decision 2026-12-13): the
  ratio is reported, *level* meaning 1.01 or less in the median of the rounds.
- **The cycles end** after three ideas in a row that screen under +0.5% on the
  PGO build, or when two and a half hours of the night are left for the checks
  and the final reads.
- *Selection:* a form is chosen by screens on single builds, so a screen's
  figure is never the result. The accepting read runs on new processes of the
  final tree. PGO builds of one source are one image (RAR-P74), so it cannot
  tell a gain from a lucky placement of the code; the plain builds are read
  beside it and reported.
- *Conditions:* rustc 1.100.1, `cargo xtask build` per tier, the AMD Ryzen 9
  5950X host, one thread, the reads' own host guard. A disturbed read is
  repeated.

## RESULT — appended after the reads

## PREDICTION CALIBRATION — appended after the reads
