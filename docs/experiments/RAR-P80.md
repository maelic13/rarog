# RAR-P80 — E.15.8: the board rebuilt from nothing, beside Basilisk's on one recorded search and against the board it replaces by the pooled PGO read — REGISTERED 2026-12-13, READ 2026-12-14

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-13 by the agent, before a line of the new
  board was written and before any build or run it names. The reads are the
  agent's, on the host the maintainer leaves idle for one night. Zero games.
- **Kind:** performance qualification of a behaviour-neutral board change.
  Evidence layer: nodes a second, nanoseconds a recorded node and shares of CPU
  samples. None is Elo.
- Disposition: accepted — **+17.19%** [+16.69, +17.69] on `pext`, **+18.74%** [+18.37, +19.11] on `avx2`, the tree identical; the board replaced the old one as `7882f9c`. On the recorded search it takes 1.04 times Basilisk's time, not level.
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

## RESULT — read 2026-12-13 and 2026-12-14

**Landed** as `7882f9c`, one commit, whose `src/`, `tests/` and `benches/` are
the measured tree's. `bench 13` 2,817,446 on the plain and PGO builds of all
four tiers.

**1. The opening profile** (7,180 samples, PGO `pext`): the board was **31.95%
± 1.08** of the node: recoding men and moves between the board's form and the
search's 5.28, generation 4.79, the exchange test 4.50, make 4.11, the attack
map 1.84, counting non-pawn material 1.78, the node's pins 1.77, the key before
make 1.64, undo 1.60, check squares 1.39, draws 1.38, pins in generation 1.00,
the table move 0.47, the check test 0.39. The stop rule did not apply.

**2 and 5. The replays,** ns a recorded node, median of three rounds. *Live* is
Basilisk's board in a second program of ours, explained below.

| Classes | Old, opening | Basilisk, opening | Old, closing | New, closing | Basilisk, closing | Basilisk, live |
|---|---:|---:|---:|---:|---:|---:|
| none (make, undo, null) | 35.96 | 21.40 | 35.81 | 23.46 | 21.29 | 22.09 |
| generation | 65.71 | 46.67 | 65.38 | 50.68 | 46.60 | 47.71 |
| exchange test | 60.45 | 43.87 | 59.84 | 46.69 | 43.72 | 44.09 |
| check test | 46.43 | 29.22 | 46.17 | 31.39 | 29.11 | 30.21 |
| table-move test | 38.94 | 23.91 | 38.66 | 26.19 | 23.73 | 24.43 |
| all | 102.91 | 80.35 | 102.28 | **83.08** | **79.78** | 81.26 |

- The registered ratio is **1.041**: not level, which is 1.01 or less. The old
  board's was 1.28.
- Basilisk's program leaves out work its engine does: its table of
  piece-square values is never filled, so the linker removes the sum make
  keeps, and nobody takes the key make hands out, where our program does. A
  second program built from the same source, with both in, gives 81.26 and the
  ratio **1.022**.
- **Code placement moves this read by more than the gap.** Two of the night's
  versions with the same board source, which differed only in the move picker
  the replay never runs, read 84.8 and 90.1. One build's ratio of 1.02 to 1.04
  does not say which board is faster.
- The exchange tests answer 87,718 of 5,240,326 questions differently, by rule
  and values, as at the opening; every other answer is equal.

**3. The screens,** alternating pinned `bench 13` runs on one build a side, the
median against the version before (c2's by the difference of two screens against
n1). They chose and accept nothing.

| Version | What changed | PGO | Plain | Kept |
|---|---|---:|---:|---|
| n1 | The new board, against the old | +11.47% | +17.82% | yes |
| c1 | States and keys in rings of their own sizes; make without branches on the move; the piece-square sum in one word | +0.32% | +0.70% | yes |
| c2 | Counters of four bytes; undo without a branch; make finds the checkers itself | about +0.1% | about −0.7% | yes, simpler |
| c3 | The picker's scored move in one word | +1.21% | +1.26% | yes |
| c4 | Scores written straight into the picker's buffer | +0.05% | +0.71% | yes, simpler |
| c5 | The child's correction entries prefetched after make | −1.30% | −0.35% | no |
| c9 | The count of men kept by the board; moves written by groups; the king's steps filtered at once | +1.28% | +1.97% | yes |
| c10 | The picker's sort by rank, its partition with a branch | +1.36% | +0.10% | yes |
| c11 | Make and the check test look the state up once | −0.17% | −0.31% | yes: the replay 2% faster |
| c12 | Our men's pawn-history rows prefetched while quiets are generated | +0.51% | −0.21% | yes: +0.44% at depth 17 |
| c13 | Two continuation rows as well | +0.06% | +0.62% | no |
| c14 | The generator handed the state | −0.73% | +0.41% | no |
| c15 | Check squares and blockers found in one call | +0.46% | +0.62% | yes |
| c16 | c14 again, on c15 | −0.62% | +0.31% | no |
| c17 | The key masks aligned to the vector that reads them | +0.17% | +0.16% | yes |

A state of 256 bytes, and blockers found without branches or with their loop out
of line, moved nothing on the replay and were not screened.

**4. The read that accepts** (four PGO builds an arm, step 1's two cycles, no
disturbed cycle, the host under 0.3% before each): `pext` **+17.19%** [+16.69,
+17.69], 2,752,773 to 3,225,966 nodes a second, accepted by step 1. `avx2`
**+18.74%** [+18.37, +19.11], 2,676,292 to 3,177,745, the no-regression check
passed by step 1. Plain `pext` builds read beside it: +23.36% (12 rounds, one
build a side).

**The same answers.** Old and new board on 600 random games with null moves and
repetitions: 139,683 positions, 3.03 million moves, 27.2 million exchange
questions, and every key, list in order, check, legality, draw, evaluation and
undo equal. The reference's 42,959 states with 9,250,214 legality answers: none
differs. 116,447 recorded lists in order: none differs. The evaluation's 356,719
parity rows: none differs. The oracle's trees of E.15.3: 480 of 480 searches
equal on the PGO and the plain build. Debug and release suites, the lints of
every feature set, and the tablebase tests with the 3-6-man set pass. The universal
binary builds, its instruction contract holds and each of its tiers searches
2,817,446 nodes; its list of hot functions still named the old board's and was
corrected (`7ce9f88`).

**What was not as registered:**

- c2's three parts, and c9 with the two generation changes, were each screened
  together and not alone.
- Read by the median, c13 to c15 were already three ideas in a row under
  +0.5%. c15's mean was +0.51% and two more screens ran; of those only c17's
  alignment was kept.
- Some of the cycles changed the board's readers rather than the board: the
  picker's scored moves and sort, and what the evaluation takes from the board.

Files: `local/analysis/artifacts/rar-p80/` (ignored): `profile/`, `replay/`,
`pools/`, `read-pext/`, `read-avx2/`, `walk/`, `work/`.

## PREDICTION CALIBRATION

| Prediction | Read | |
|---|---|---|
| The board's share 20% [16, 25] | 31.95% | miss, high |
| The base's opening replay 90 ns [83, 97] | 102.91 | miss, high |
| Basilisk within 2 ns of 80.4 | 80.35 | hit |
| `pext` +4% [+1.5, +7] | +17.19% | miss, far high |
| `avx2` +3.5% [+1, +6.5] | +18.74% | miss, far high |
| Closing ratio 1.00 [0.94, 1.07], half a chance of 1.00 or less | 1.041 | inside, over 1.00 |

The card sized the board from a list of items on a plain build's profile. It had
recoding men and the question about castling at 3.4% together, where the PGO
profile reads 5.28% for recoding men and moves, and it did not list the attack
map, the count of non-pawn material, the check squares or the draw tests, 6.4%
together. It also expected half of what could be removed to arrive; the first
version alone gave 11.5%. The expected failure, the board's operations faster
and the engine not, did not happen: the recorded search takes 19% less time and
the engine 15%. The cycles after the first version brought about a third of the
gain, most of it from work that nobody needed to repeat (the count of men) and
from branches no predictor learns (the sort), not from make or the generator.
**For the next speed card:** size a rebuild on a grouped PGO profile, not on a
list of items, and read a replay on more than one placement of the code before
calling two boards level.
