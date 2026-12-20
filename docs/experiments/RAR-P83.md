# RAR-P83 — Behaviour-neutral speed-ups across the engine, one night, each read alone by PROCESS's pooled read — REGISTERED 2026-12-19, READ 2026-12-20

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-19 by the agent, on the maintainer's word of
  that evening: a night of the idle host for E.6, "even things which might have
  smaller chance of success", and past E.6's own items "general speed ups of the
  engine in any place where there is potential". Zero games.
- **Kind:** performance qualification of behaviour-neutral changes. Evidence layer:
  nodes a second on `bench 13`. None is Elo.
- Disposition: accepted — the whole, with RAR-P82's two items, **+5.01%** [+4.66, +5.36] nodes a second on `bench 13` and +5.11% on `avx2`, the tree unchanged; three of 61 candidates are kept.
- **Research question:** which neutral changes outside E.6.1's three items make the
  fitted engine faster, and by how much together?
- **Use:** a candidate that is accepted lands on `e6-evaluation-speed`; any other is
  left out. The whole is then read once more.
- **The base:** RAR-P82's registered commit, engine source as on `master` at
  `0ba0402`, `bench 13` 1,951,663.
- **What a candidate must show before its read:** `bench 13` exact, `cargo test`
  green, no build warning. Evaluation changes also pass
  `tests/classical_parity.rs`, which is among the tests.
- **The rule,** PROCESS's *NPS work* unchanged: four `pext` PGO builds an arm, step 1
  (two cycles) accepts at +0.9% and closes at +0.1%, between them step 2 (six cycles)
  accepts at +0.5% with the lower bound above zero. A disturbed step is repeated once.
  Each candidate is read alone against the base. A change accepted under +1% may be
  code layout (PROCESS) and is marked so.
- **The closing read:** everything accepted, in one tree with fresh builds, against
  the base: step 1 and step 2 both, whatever step 1 says, on `bench 13`; then
  PROCESS's game-position read, and `avx2`'s no-regression read, since a release
  ships that tier too. The closing figure is the one quoted: choosing the best of many
  reads leans each chosen one high. If the whole reads under half the sum of its
  parts, the parts are read again on top of each other and the ones that add nothing
  leave.
- **The candidates known now,** from RAR-P82's samples split by function over the
  whole engine (the search's side 51.2%, of it the picker 26.6% of all samples with
  what it calls; the board 21.3%; the table 4.7%) and from the source:
  1. *pages:* the main history (256 KB) and the material table get large pages, by
     lowering the page allocator's threshold from 512 KB to 256 KB.
  2. *frame:* a ply's frame in one cache line, its history places as 16-bit indices,
     and the frames indexed by a byte, so that no read of one is bounds-checked.
  3. *pawnline:* a pawn-table entry on two cache lines, the first holding what every
     evaluation reads.
  4. *sort32:* the picker's counting sort on 32-bit scores, eight at a time, not
     64-bit words four at a time.
  5. *tables:* the picker takes the worker, not a fresh bundle of four references a
     move.
  6. *Build flags:* LLVM's ext-TSP block placement, 64-byte function alignment and
     the branch and inlining thresholds, through `xtask`'s tier flags.

  Others may be added during the night, each named here with its result. Not tried
  again, because they were read: history prefetches and the mailbox table (E.15.7),
  vector sliders, compressed slider tables, large pages for the slider tables
  (`analysis/e158_board_2026-12-13.md`).
- **Named 2026-12-20, before its read,** a memory change read on game positions and
  not on `bench 13` (PROCESS, *The game-position read*): *earlykey*, the child's table
  entry asked for as soon as the picker hands a move out, not when it is made, in the
  main search and in quiescence (`earlyboth`) and in quiescence alone (`earlyq`). The
  table of `bench 13` is small and stays in the cache, so the bench shows its cost and
  not its use: it must also pass the bench's no-regression check. Predicted +0.4%
  [−0.6, +1.4] on game positions, accepted 0.3.
- **Stop rule:** the night. The closing reads keep two hours of it.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-19, before any read):** accepted alone:
  *pages* 0.35, *frame* 0.45, *pawnline* 0.2, *sort32* 0.35, *tables* 0.15, any
  build flag 0.25. The whole, with what RAR-P82 accepts, over the base **+2.5%**
  [+0.5%, +5.5%]. Most likely failure: the items read under +0.5% each, since RAR-P80's
  night took the larger ones.
- **Files:** `local/analysis/artifacts/e61-2026-12-19/` (ignored): `items/` holds each
  candidate's edit script, patch and proofs, `pools/` the binaries, `reads/` the reads.

## RESULT — read 2026-12-20

Sixty-one candidates, each with `bench 13` 1,951,663 in every build, and all but the
build settings with `cargo test` green before the read. Four bases: *base* (`b5e44ef`); *s1*, RAR-P82's two items; *s2* (`2b2ce52`),
with *near1*; *s3* (`3bd339c`), with *shelter* and *nextinline*, which is the engine
kept.

**Kept,** nodes a second on `bench 13`:

| Candidate | What it does | Read | On |
|---|---|---:|---|
| near1 | The picker generates, scores and sorts out of line, one copy a list; both kings' blockers in one call; the material entry read in place | **+1.89%** [+1.60, +2.18] | s1 |
| shelter | The king's shelter without branches | **+0.78%** [+0.59, +0.97] | s2 |
| nextinline | The picker's hand-out, small now, inlined in the search | **+0.66%** [+0.18, +1.15] | s2 |

The last two together read +0.99% [+0.48, +1.51] on s2. Each is under 1% alone, so
part of either may be code layout (PROCESS).

**Accepted alone and left out:** *domove*, a move made out of line, +0.68% [+0.40,
+0.96] on s2 and −0.25% [−1.06, +0.55] on s3.

**Not kept.** Read alone, percent:

| On | Candidates |
|---|---|
| base | pages +0.02; frame −0.06; pawnline −1.26; sort32 −0.39; tables −0.02; outline (the picker's filling out of line in one copy) −0.88; lazypick (the best move found when wanted, no sort) **−2.82**; threatcount (threats by population count) +0.04; ecache14 and ecache12, below, −0.46 and −0.31 |
| base, flags | exttsp −0.04; falign −0.07; hotinline (threshold 6000) −0.04; cmov converter off −0.43 |
| s1 | bothblk +0.50 (0.498, under the bar); fillgen +0.44; matref +0.11; ring (the king-ring test without a branch) +0.19; divs (two divisions by tables) +0.19; color +0.08; word2 +0.08; lazycheck −0.02; seeindex (the exchange's least attacker without branches) −0.31; evalsplit −1.17; locals −1.32 |
| s1, flags | alignblk +0.15; hot1000 0.00; tailmerge −0.08; hcs −0.19; alignloops −0.40; earlyif −0.50; noslp **−1.75**; `opt-level` 2 **−1.87** |
| s2 | near2 (shelter, ring and divs) +0.27; tables2 0.00; statsout +0.02; statsall −0.27; corrin −0.44; runs (quiets scored a piece at a time) −0.45; qsplit (quiescence's moves out of line) −1.31 |
| s3 | evalfree −0.04, of it placement −0.29, passedfree −0.47, dangerfree −0.04; with *domove*: sort16 −0.12, few9 −0.08, few4 −0.33, partfree −0.27, repout −0.04, legalout −0.16, outs −0.25, writeout −0.64, undoout −0.66; misses −0.50; rules +0.25 |
| s3, game positions | earlyq +0.41% [+0.19, +0.62] and earlyboth +0.32% [+0.14, +0.50] over six cycles, under the bar; the bench's no-regression check passed |

**The evaluation kept for the other side to move** (*ecache*). On 60 game positions at
150,000 nodes, 0.3% of the evaluations are of a position evaluated before and 5.0%
(16,384 entries) of one evaluated with the other side to move, mostly after a null
move. The value but for the tempo is the same, unless an endgame rule asks whose move
it is. A table of it changed nothing in the tree and made the engine no faster. *Retry
when* an evaluation costs much more than today's 175 ns or so (inferred, from
RAR-P82's 79.1 ns a node and RAR-P81's 0.451 evaluations a node).

**The closing reads,** the whole (`b7608fb`, fresh builds) against the base:

| Read | Nodes a second | |
|---|---:|---|
| `bench 13`, `pext`, six cycles | **+5.01%** [+4.66, +5.36], 2,907,512 to 3,053,073 | accepted |
| `bench 13`, `avx2`, two cycles | +5.11% [+4.56, +5.67] | no regression |
| 200 game positions, `pext`, two cycles | +4.15% [+1.91, +6.40] | accepted by step 1 |

No search differs in move or node count between the arms. The parts add to 5.6%
(2.34, 0.36, 1.89, 0.99), so the whole is not under half of them. The wide interval on
game positions is one file: `pext-2.exe` ran 3.5% under its three siblings in both
cycles, and `code_compare.py` finds the same instructions in all four; without it the
arm's level is 2.79M, +5.1%. On the bench the four read within 0.6%. Cause unknown.

The universal binary builds, and each of its four tiers searches 1,951,663 nodes. Its
list of hot functions named `next_move`, which is inlined now; the list names
`fill_list` and `find_both_blockers` since `b7608fb`.

**What was not as registered:**

- Candidates after the sixth were named in `items/` before their reads and here after
  them, not in this file one by one. *earlykey* was named here before its read.
- `night.py` started seven reads while builds still ran. The tool refused each before
  a pass, and they were run again.
- Sixty-one tries at a bar of +0.5% would let a false one in now and then, which is
  why the closing figure is the one to quote.

## PREDICTION CALIBRATION

| Prediction | Read | |
|---|---|---|
| The whole +2.5% [+0.5, +5.5] | +5.01% | inside, high |
| pages 0.35, frame 0.45, pawnline 0.2, sort32 0.35, tables 0.15, a flag 0.25 | none accepted | the named items missed |
| earlykey +0.4% [−0.6, +1.4], accepted 0.3 | +0.41 and +0.32, not accepted | hit |

What I named before the night gave nothing; what paid came from reading why the first
one paid. The gains are of three kinds: a choice the compiler can make for each copy,
branches no predictor learns, and rare bulk kept out of a function called for every
move. The same moves applied elsewhere gave nothing or cost: splitting
quiescence and the evaluation read −1.31% and −1.17%, and the evaluation's other
terms without branches −0.04%. **For the next speed card:** look for
run-time choices first, try each alone in the PGO build, and do not predict a sign for
moving code.
