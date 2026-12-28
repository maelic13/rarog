# RAR-P88 — The network's cost ledger on x64: what its presence costs the classical build, and nodes a second as its evaluation is made fast — REGISTERED 2026-12-28 in F.3.1's packet, before any pool of that code was built; this entry filed with reads A and B already taken; READ 2026-12-28

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** 2026-12-28, for PLAN F.2 and F.3.1, by the agent acting
  for the maintainer overnight.
- **The registration** is the packet
  `analysis/f31_fast_inference_packet_2026-12-28.md`, committed as `8948ab59`
  at 01:35:14, before any pool of F.2's or F.3.1's code was built. The reads,
  the predictions and the stop rules below are its sections 5, 6 and 7,
  quoted; where this entry and the packet differ, the packet holds, but for
  the two additions named below, reads A2 and H.
- **Kind:** performance qualification. Zero games. Evidence layer: nodes a
  second on game positions, and counts. None is Elo.
- Disposition: observation — read 2026-12-28, every registered read taken: the network engine runs about 11% fewer nodes a second than the classical one, and the classical build with the network's code passes at −0.41% [−0.83, +0.02]
- **What the ledger says,** in nodes a second on game positions:
  - *Without a network,* the build with all of this code reads −0.41%
    [−0.83, +0.02] against the engine before it: a pass by the rule, and no
    proof of no cost.
  - *With one,* evaluated from nothing it runs at −59.40% against the classical
    engine; the update by the move gives +76.53% over that, the fast output
    +24.10% over that. The network engine ends about 11% below the classical
    one: −11.1% by product on the timing network's tree, −11.37%
    [−11.56, −11.18] by a read on a trained but weak network's.
  - *Beside the classical evaluation* the network's work costs 30.80%.
  - *The tiers:* `avx2` −0.64% and `sse42` −23.34% against `pext`. *One
    `unsafe` block,* on a branch not merged, is worth +5.19%.
- **Question:** what does a network the build does not use cost the classical
  engine, and at what speed does the engine run with one, stage by stage,
  from an evaluation made from nothing to the fast form?
- **Binary:** pools of four `pext` PGO builds of clean trees by
  `rustc 1.101.0`. `bench 13` is **1,951,663** without a network and
  **2,355,669** with the timing network.
- **The timing network:** `797374faf2c7.net`, 1,024 wide, hand-set weights
  that compute the material and a small piece-square term, embedded in the
  build; SHA-256
  `797374faf2c71de718ab0c2a1a07dfc01faf4d3a4cc74a8b899a1b55bd7266c6`, under
  `local/analysis/artifacts/f2-network-2026-12-28/`.
- **Instrument:** PROCESS's ordinary pooled read (`tools/nps.py`) on game
  positions; counts from `diag` builds.
- **Evidence:** `local/analysis/artifacts/f1-board-events-2026-12-28/`, the
  pools and the reads by the names below, beside those of RAR-P87.

## What had happened when this entry was filed

The packet was tracked before the builds, and this entry was not: it should
have been added, open, with the packet. In order, all on 2026-12-28:

| Time | What |
|---|---|
| 01:35 | the packet committed |
| 02:40 to 02:43 | the pools of reads A and B built |
| 03:14 to 03:24 | read A taken |
| 03:26 to 03:40 | read B taken |
| 03:54 to 04:02 | the pools of reads A2, D and E built |
| 04:02 | the timed window for reads A2, D and E opened |
| 04:04:27 | read A2 started |
| after that | this entry filed, with read A2 running and D and E not begun |

The figures of every read go into this record in a later commit. Read A
failed its no-regression test. By the packet's rule a loss there is a defect
of the step, whose cause is found before the step closes; it was looked for
and found in the code, and the result's commit says what it was.

| Pool | What it is | Source |
|---|---|---|
| `v2` | F.1's kept form (RAR-P87), the base of A, A2 and B | 6a113a3b, a throwaway branch; RAR-P87 says how its tree is made |
| `x-default`, `x-net` | F.2, without a network and with it (stage 2) | `ecd1ffa7` |
| `s3-net` | stage 3 with the network | `ef8e7cee` |
| `f31-default`, `s4-net` | F.3.1 whole, without a network and with it (stage 4) | `53311322` |

## The reads (the packet's section 5)

Each is the ordinary pooled read on game positions, `pext` PGO pools of four
unless a tier is named:

| Read | Base | Candidate | Tree | Feeds |
|---|---|---|---|---|
| A | F.1's kept form | F.2 without a network | same | F.2's close: the network's presence costs the classical build nothing (no regression) |
| B, stage 2 | F.1's kept form | F.2 with the timing network | differs | the ledger |
| C | F.2 without a network | F.3.1 without a network | same | F.3.1's close (no regression) |
| D, stage 3 | stage 2 | the update by the move and the cache, F.2's output | same | the ledger: what the update alone gives |
| E, stage 4 | stage 3 | F.3.1 whole | same | the ledger; with B and D, the network's speed against the classical engine's, which is F.6's first unknown |
| F | stage 4, `pext` | the same source as `avx2`, and as `sse42` | same | what the release's other x64 files run at |
| G | F.3.1 without a network | the classical tree with the network's work beside it | same | the network's cost a node in a strong evaluation's tree; the counts that price the paths 2.6 leaves out |
| I | stage 4 | the two kernels with intrinsics, side branch | same | the maintainer's decision on one `unsafe` |

Reads D, E, F, G and I compare one tree, so a search that differs voids the
read. Read B compares two trees and is a figure with its interval, no
verdict. The speed of stage 4 against the classical engine is the product of
B, D and E. `sse42` carries that tier's whole difference, not the kernels'
alone.

**The counts,** from `diag` builds on the game positions, in the timing
network's tree and in the classical tree: evaluations a node; plies applied
an evaluation; rebuilds by reason; for each rebuild the men that differed
beside the men on the board, and how often it started from the biases; bytes
a thread.

## Two reads added to the packet's

**A2, an amendment.** The final default build, `f31-default`, against F.1's
kept form, `v2`, with `--no-regression`. It replaces read A as the test of
F.2's close and stands for read C as well: its candidate holds both F.2 and
F.3.1, and its base is the engine before either. Its prediction was stated
before the read in the night's untracked messages and is tracked here for the
first time. Read A stays in the record with its verdict.

**H, registered here before its run.** The fast evaluation timed on a trained
network's tree.

- *Base:* `f31-default`, the classical engine at `53311322`.
- *Candidate:* the same commit with the shake-down's one-pass network
  embedded, trained on this night on 640,000 old self-play games with their
  labels as printed. It exists to shake the pipeline down and is no network
  of record.
- *The network:* `b9965177441c.net`, 1,024 wide, 1,607,872 bytes, SHA-256
  `b9965177441c4026a58ec512ad11364cba5822e097e61e3b68ed3c4812ffa7ae`, under
  `local/analysis/artifacts/f4-shakedown-2026-12-28/sanity/`. `K` 166, result
  weight 0.75 (λ 0.25), seed 1, one pass, 35,307,520 rows. By
  `tools/netref.py check` its arithmetic stays in 32 bits. Its largest
  output weight is 57 in size, so it takes the fast path.
- *Tree:* differs, so it is a figure with its interval, no verdict.
- *Feeds:* F.6's first unknown, the network engine's speed against the
  classical engine's, in a tree a trained network makes and not the hand-set
  material network's.

## Amendment to read I, 2026-12-28, written before it is taken

**As registered,** read I was the output block and the one-in-one-out update
with 256-bit intrinsics, against stage 4. That form was built, as 341b8549 on
the throwaway branch `night-f31-intrinsics`, and its pool `i-net` exists. **It
is not read.** The implementer's kernel bench, taken beside the pilot so that
only its ratios count, had the hand-written output block faster than the
compiler's, about 48 to 52 ns a perspective against 61 to 66, and the
hand-written update slower, 97 to 101 against 78 to 93: the compiler unrolls
the plain loop and not the named one.

**As amended,** the read asks the maintainer's question, what one `unsafe`
buys at best.

- *Candidate:* 3eef9165, on top of 341b8549. Only the output's sum is written
  in named 256-bit instructions, for the `avx2` and `pext` tiers. It has
  exactly one new `unsafe` block, `src/eval/network/avx2.rs:18`: the call from
  ordinary code into a function compiled for AVX2, which the compiler asks for
  even when the whole build enables it. The kernel bench gives about 49 ns
  against 64 for the output.
- *Its checks, by the implementer:* 446 tests pass with the default and with
  the `pext` flags; `bench 13` with the timing network is 2,355,669;
  `check_network 3` passes with the timing network and with the dense random
  one.
- *Base:* the pool `i-base`, the side branch's own parent `e5624c63` with the
  timing network, and not stage 4's pool, so that the read holds the
  intrinsics alone.
- *Tree:* the same; a search that differs voids the read.
- *Prediction, stated now:* **+3.5%, band +1.5% to +6%** (eight in ten). Its
  basis is about 15 ns less a perspective, twice an evaluation, at about 0.55
  evaluations a node, on a node of about 390 ns. The registered +2%, 0 to +5%,
  was for the form with two kernels and is not scored.
- The side branch is never merged. The `unsafe` floor is the maintainer's.

## PRE-REGISTERED PREDICTION (frozen 2026-12-28 in the packet's section 6)

Nodes a second against the base named, on game positions. The packet gives
what they are derived from and calls its confidence low.

| Read | Predicted | Band (eight in ten) |
|---|---|---|
| A | no change | -0.3% to +0.2% |
| B, stage 2 against F.1 | -65% | -78% to -50% |
| C | no change | -0.3% to +0.2% |
| D, stage 3 against stage 2 | +105% | +60% to +170% |
| E, stage 4 against stage 3 | +8% | +3% to +18% |
| Stage 4 against F.1 (B x D x E) | -26% | -40% to -12% |
| F, `avx2` against `pext` | -1% | -3% to +1% |
| F, `sse42` against `pext` | -12% | -25% to -4% |
| G, the network's work beside the classical evaluation | -30% | -42% to -17% |
| I, intrinsics against stage 4 | +2% | 0 to +5% |
| Evaluations a node, classical tree | 0.47 | 0.44 to 0.50 |
| Evaluations a node, timing network's tree | 0.50 | 0.40 to 0.62 |
| Plies applied an evaluation, each perspective | 1.3 | 1.0 to 1.8 |
| Rebuilds a thousand evaluations, classical tree | 12 | 3 to 40 |
| Men that differ a rebuild | 6 | 2 to 12 |

The two added reads:

| Read | Predicted | Band (eight in ten) |
|---|---|---|
| A2 | no change | -0.4% to +0.3% |
| H | -30% | -45% to -15% |

## Falsifiers and stop rules (the packet's section 7)

- A walk, a vector or the engine's own check that differs returns the
  step to its code; nothing is timed on code that is not exact.
- A different node count for the timing network between stages or tiers
  is a failed exactness check, treated the same.
- A default-build read (A or C) that resolves a loss is a defect of the
  step: its cause is found before the step closes.
- Stage 4 outside its band on either side: below it, the kernel bench,
  the standing check and the counts are read first (a kernel that lost
  its vectors, a rebuild rate far above the band, memory); above it, the
  derivation's inputs are corrected in the record. Either way the
  prediction is scored, not rewritten.
- In the classical tree, rebuilds above 40 a thousand evaluations, or a
  mean of men that differ above 12, price the king-move path and the
  backward update of 2.6 for a step of their own; neither is built here.

## RESULTS, 2026-12-28: reads A, B, A2, D and E

The tool's own figures: nodes a second of the candidate over the base, Welch
95%. No cycle of any read was marked disturbed, and no search of D, E, A or
A2 differed between its arms.

| Read | Base, candidate | Taken | Levels, nodes a second | Figure | The tool's verdict |
|---|---|---|---|---|---|
| A | `v2`, `x-default` | 03:14 to 03:24 | 2,868,477 and 2,835,915 | **−1.14%** [−1.51, −0.76] | FAIL, two cycles |
| B, stage 2 | `v2`, `x-net` | 03:26 to 03:40 | 2,869,906 and 1,165,141 | **−59.40%** [−59.85, −58.95] | none: the arms search different trees (its printed NO_CHANGE is not a verdict here) |
| A2 | `v2`, `f31-default` | 04:04 to 04:32 | 2,833,111 and 2,821,559 | −0.19% [−1.02, +0.64], then **−0.41%** [−0.83, +0.02] | EXTEND at two cycles, PASS at six |
| D, stage 3 | `x-net`, `s3-net` | 04:34 to 04:49 | 1,152,328 and 2,034,196 | **+76.53%** [+76.10, +76.96] | ACCEPT, two cycles |
| E, stage 4 | `s3-net`, `s4-net` | 04:50 to 05:02 | 2,035,480 and 2,525,984 | **+24.10%** [+23.51, +24.69] | ACCEPT, two cycles |

Levels are compared inside a read only: `v2` stood at 2.87 M in B's window
and at 2.83 M in A2's.

**Read A's loss, and its cause.** In the default `pext` PGO build of
`ecd1ffa7` the compiler had put the network's evaluation and the classical
one both inside `Search::evaluate`: about 7,400 instructions with a stack
frame of 4,792 bytes, past a page, so every classical evaluation called the
stack probe Windows needs. Before the network that function was 69
instructions with a frame of 40 bytes, and the classical evaluation, about
7,100 instructions, stood on its own. At `db974934`, after F.3.1's two
commits `ef8e7cee` and `6dca28d8`, it is 78 instructions with a frame of 40
bytes and no probe; `53311322` then keeps the evaluation from nothing out of
line as well and says why in the code. The listings show the frame and the
probe; that they were the whole of the 1.14% was not tested alone.

**Read A2 closes F.2 and stands for read C.** It passes by the registered
rule. That is not proof of no cost: the estimate is a loss of 0.41% and the
interval's upper end is +0.02%. The candidate holds F.2, F.3.1 and the soft
node limit together, so a cost, if there is one, cannot be given to one of
them. Load from other agents at the window's opening ended at 04:03:00,
before the read's start at 04:04:27; light documentation work went on beside
its first cycles.

**Read B** is the network evaluated from nothing at every evaluation. Its
candidate is built from the source of read A's, so it is taken to carry the
same frame and probe; its own listing was not made. **Read D** therefore
holds their removal as well as the update by the move. **Read E** holds the
fast output and what else lies between `ef8e7cee` and `53311322`: the soft
node limit, unset here, and the fallback kept out of line.

The timing network searched one tree throughout: `bench 13` is 2,355,669 at
`ecd1ffa7`, `ef8e7cee` and `53311322`.

**Derived, not read:** stage 4 against F.1's kept form, B × D × E, is
**−11.1%** nodes a second. It holds on the timing network's tree, which is a
material evaluation's and neither the classical engine's nor a trained
network's; reads G and H are for those.

## RESULTS, 2026-12-28: reads G and H, and the counts

No cycle of either read was marked disturbed. Load from other agents ended
before read G's start at 05:25:01.

| Read | Base, candidate | Taken | Levels, nodes a second | Figure |
|---|---|---|---|---|
| G | `g-default`, `g-beside` | 05:25 to 05:36, two cycles | 2,862,346 and 1,980,851 | **−30.80%** [−31.20, −30.40] |
| H | `f31-default`, `s4-shake` | 05:37 to 05:47, two cycles | 2,879,754 and 2,552,411 | **−11.37%** [−11.56, −11.18] |

Both are figures without a verdict; the tool prints NO_CHANGE under each,
which means nothing here.

**Read G** is the network's work laid beside the classical evaluation. The
candidate plays the classical evaluation and computes the timing network's
value as well, so no search differs between the arms and `bench 13` is
1,951,663 in both. **It is not the network engine's slowdown:** the candidate
pays for both evaluations. Both pools are builds of `32756aff`, the candidate
with the feature `network-beside`. Its default build stands in for
`f31-default` as the base, because `code_compare.py` found its instructions
differ from those of `53311322`'s.

**Read H** is the network engine against the classical one on a trained
network's tree. The candidate is `53311322` with the shake-down network
`b9965177441c.net` embedded, `bench 13` 2,529,206. That count was not known
when the pool was built, so the pool was made under a placeholder and adopted
once all four builds had printed the same number, twice each. The arms search
198 of the 200 positions differently. It stands beside the −11.1% derived
above for the timing network's tree. The network is one that shook the
pipeline down (RAR-M109), so its tree is not that of a strong network.

**The counts** are from `diag` builds of `e5624c63` on the read's 200 game
positions at 186,000 nodes each, a fresh process a position. In the classical
tree all 200 searches equal the default build's in nodes, last line and move.

| Count | Classical tree | Timing network's tree |
|---|---:|---:|
| Nodes | 37,225,682 | 37,228,783 |
| Evaluations a node | 0.5003 | 0.5488 |
| Plies applied an evaluation, White and Black | 1.286, 1.285 | 1.230, 1.228 |
| Rebuilds a thousand evaluations | 74.4 | 65.7 |
| of them for a king that crossed the centre | 1,385,780 | 1,341,371 |
| for the root | 400 | 400 |
| for nothing computed below | 0 | 0 |
| Men that differ a rebuild, beside the men on the board | 4.97 of 11.97 | 4.94 of 12.51 |
| Rebuilds started from the biases | 18.3% | 17.6% |
| Crossings a thousand by position: median, quartiles, most | 23.1; 2.2 and 140.2; 1,132.0 | 31.7; 0.9 and 128.6; 1,075.1 |

A thread's accumulators and cache take 1,059,328 bytes.

**The stop rule on rebuilds fires.** The packet's section 7 says that above 40
a thousand in the classical tree the king-move path and the backward update
are priced for a step of their own. The rate is 74.4, all but the roots'
rebuilds from a king that crossed the centre, and it is uneven: half the
positions are at 23 or below. Nothing is built here. The implementer's
estimate, from timings of single rows and not a measurement, is that such a
path could win at most about 2% of a node.

## RESULTS, 2026-12-28: read I as amended, the kernel bench and the binaries' check

**Read I,** 06:12 to 06:23, after its amendment of 06:06 (`e7cdba65`).

| Read | Base, candidate | Levels, nodes a second | Figure | The tool's verdict |
|---|---|---|---|---|
| I | `i-base`, `i-out` | 2,545,661 and 2,677,770 | **+5.19%** [+4.77, +5.61] | ACCEPT, two cycles |

All eight builds have the timing network's `bench 13`, 2,355,669. No search
differs, within an arm or between them, and no cycle was marked disturbed.

- It is what **one `unsafe` block** buys the network engine, in the `pext`
  build, on this CPU and on the timing network's tree. A trained network's
  tree may give another share. The `avx2` build would use the same code by its
  compile condition and was not read; `sse42` would not use it.
- **It accepts nothing.** The side branch is not merged, and the floor of 17
  is the maintainer's to move.
- `i-out` holds two images, against PROCESS's "the four are one image": build 1
  differs from builds 2 to 4 in one function of about 85 instructions, by
  register choice and block order. It is not one of the network's loops, and
  build 1 read in line with its siblings. The cause was not looked for.

**The kernel bench** on a quiet host, at 06:12:07: the compiler's own loops,
built from `69109408` with the `pext` flags and no profile, one perspective of
1,024 neurons, the median of 11 samples.

| Loop | Median, ns | Best, ns | The packet's expectation, ns |
|---|---:|---:|---:|
| `after_move` | 75.9 | 57.0 | about 55 |
| `after_capture` | 70.0 | 69.6 | |
| `after_castling` | 87.3 | 87.0 | |
| `add_man` | 27.6 | 27.2 | about 33 |
| `take_man` | 27.7 | 27.2 | |
| `sum_in_blocks` | 40.9 | 40.7 | about 50 |

`after_move`'s median stands a third above its best, where every other line's
is within 2%, so that figure is not to be trusted without a repeat.

**The engine's own check** has passed on all four x64 tiers, each built
without a profile, and on a PGO `pext` build trained with the timing network.
Each ran `check_network 4` with the timing network and again with the dense
random `ce48eb6cb198.net`: ten runs, exit status 0, 9,286,905 positions each,
every one ending "Network check passed: every position evaluates as it does
from nothing."

- The `avx2` and both `pext` builds are of `e5624c63`. The `sse42` and `base`
  builds are of `e7cdba65`, from a clean worktree; its engine code, tests,
  benches, build tool and build script are those of `e5624c63`.
- The sums were made the same way in all ten: 15,459,492 after a move,
  2,648,193 after a capture, 231,935 after castling, 230,856 from a refresh
  and 3,334 from the biases, each with the fast output.
- The logs are `check-*.txt` in
  `local/analysis/artifacts/f31-network-check-2026-12-28/` (moved there on
  2026-12-28 from the night's working folder).

## RESULTS, 2026-12-28: read F, the tiers

The base is `s4-net`, `pext`. The candidates are the same `53311322` with the
timing network, built for the other tiers, four PGO builds and one image each,
every one at `bench 13` 2,355,669. No search differs in any of the three runs.
Both are figures without a verdict; the tool prints NO_CHANGE under them,
which means nothing here.

| Read | Candidate | Taken | Levels, nodes a second | Figure |
|---|---|---|---|---|
| F, void | `avx2-net` | 06:46 to 06:58 | 2,522,947 and 2,501,973 | −0.83% [−1.27, −0.39] |
| F, `avx2` | `avx2-net` | 07:00 to 07:11 | 2,557,769 and 2,541,342 | **−0.64%** [−1.03, −0.26] |
| F, `sse42` | `sse42-net` | 07:12 to 07:24 | 2,561,990 and 1,963,988 | **−23.34%** [−23.74, −22.94] |

- **The first `avx2` read is void.** The tool asked for a repeat because its
  two cycles stood 1.7% and 2.2% apart in the two arms, the first the slower.
  The cause is not known. The reader's own sampling of the host overlapped its
  last searches, in the faster cycle. By PROCESS's rule it was repeated once,
  and the repeat decides. It had been settled before the read that a call for
  more cycles would not be followed.
- **The `sse42` figure is the whole tier's,** the board and the search
  included. No read of the tiers without a network exists, so the share of the
  network's loops is not measured.
- **The files are what they are named.** `cargo xtask verify-isa` passes the
  first `avx2` build. It cannot judge a finished `sse42` program on Windows,
  whose C runtime carries AVX code of its own. By disassembly that file holds
  456 AVX instructions in three short stretches, two of which stand with the
  same counts in the `avx2` file; they fit the runtime's code and were not
  named. It holds no `pext` or `pdep`.
- One CPU, which supports every tier.

## PREDICTION CALIBRATION

| Prediction | Read | |
|---|---|---|
| A: no change, −0.3% to +0.2% | −1.14% | missed: a defect of the step, as the stop rule has it |
| B: −65%, −78% to −50% | −59.40% | inside |
| A2: no change, −0.4% to +0.3% | −0.41% | just outside |
| D: +105%, +60% to +170% | +76.53% | inside, below the centre |
| E: +8%, +3% to +18% | +24.10% | missed, above |
| Stage 4 against F.1: −26%, −40% to −12% | −11.1%, derived | missed, just above |

Section 7 asks which of the derivation's inputs failed. Stages 2 and 3
together landed where the packet's centres put them, at 0.717 of the base's
speed against 0.718, so the miss of stage 4 is read E's: the fast output was
worth about three times its forecast. Either F.2's output cost more than the
170 ns assumed for it, or the fast one costs less than the kernel timings and
their memory allowance said, or both. **The cause is not established.** The
packet's −26% is an arithmetic slip of the agent who wrote it: the product of
its own three centres is −22.5%. The prediction is scored as it was frozen.

**Reads G and H and the counts, scored:**

| Prediction | Read | |
|---|---|---|
| G: −30%, −42% to −17% | −30.80% | hit |
| H: −30%, −45% to −15% | −11.37% | missed, faster than the band |
| Evaluations a node, classical tree: 0.47, 0.44 to 0.50 | 0.500 | at the band's upper edge |
| The same, timing network's tree: 0.50, 0.40 to 0.62 | 0.549 | inside |
| Plies applied an evaluation: 1.3, 1.0 to 1.8 | 1.29 and 1.23 | inside |
| Rebuilds a thousand, classical tree: 12, 3 to 40 | 74.4 | missed, about six times the centre |
| Men that differ a rebuild: 6, 2 to 12 | 4.97 | inside |

H misses on the same side as E and as stage 4 in all: the network engine is
faster against the classical one than was forecast. **Which input failed is
not established.** The forecasts may have priced the network's evaluation too
high, as E alone suggests. They may as well have priced the classical one too
low, at 79 ns, since the network's engine is spared it: G, which pays for
both and so does not depend on that price, came out as predicted.

**Read I, scored:** +3.5%, band +1.5% to +6%, predicted for the amended form;
+5.19% read; inside.

**Read F, scored:** `avx2` −1%, band −3% to +1%, predicted, −0.64% read;
`sse42` −12%, band −25% to −4%, predicted, −23.34% read. Both inside, the
second near its slow edge.

**The entry closes here.** A, B, D, E, F, G and H are taken as registered, I as
amended, and A2 stands for C. It accepts nothing but the two no-regression
reads' verdicts: A's failure, a defect since removed, and A2's pass.

## Artifacts

SHA-256 of each `run/result.json` in the evidence folder:

| Read | SHA-256 |
|---|---|
| `read-A` | 36E1EA01E1DEB8E293F8E7DDA41CC748DDFFCCB428E5E48CF53A92BC1F3DE319 |
| `read-B` | 19BCD69ED7F8263BA92ECB7CB1841827294A2792EC7B064A2CD70152B47D6FF4 |
| `read-A2` | CBD486E2957AA90BB6DF0F4F8196D8C427F66E2173FA11960EE358171A96D8B7 |
| `read-D` | A704FBDF576C49DC51AB1A4E61F4EE1E8A77F9BF53351398D902913170E3EADE |
| `read-E` | 134F77AA71AFA8443D13AE9070DCC154E21090DBD1779CCDB77EBD42F98998A4 |
| `read-G` | 3462631682D2CA1EF58728BE106A52B6093AAC64B0142940ACD1B6D9655951A0 |
| `read-H` | C62AEC446B75AA599C227253B57725ED688C953787ED894DFBC3ACE4C341700A |
| `read-F-avx2`, void | 8E5DB8B77AD3F437C6D8F84D0A9832D24B1A72904A71A04123E267FA3CF87C79 |
| `read-F-avx2-repeat` | 6B6284C19B0016286EAC14B456A418AE5CDC8220BCABD8B73885AAB0169AEA1F |
| `read-F-sse42` | 4EEAC0BCBFA4B08CEA9BD8625A23BCAA4A25FE9E911BB9FB7C6B76512C4089B2 |
| `read-I` | D885AAC59DFAC0093FB782B1DF231D7FD8EDC9CC984EC0DCF7DA444FBF07B049 |
| `kernel-bench`, its program | FC263B18B1605F3EA0EB53F89A57C6724D3AF439EF625C300EF6D4C216483544 |

The counts, their script, builds and `SHA256SUMS` are in
`local/analysis/artifacts/f31-counts-2026-12-28/`.

`read-A-cause/` there holds the disassembly, link map and program of three
default `pext` PGO builds: `f1cmp` (6a113a3b), `f2cmp` (`ecd1ffa7`) and
`head1` (`db974934`).

**Retry trigger:** a change to the network's shape or to its loops, or a new tier.
Read I is repeated on a strong network's tree if the `unsafe` floor is to move.

**Addendum, 2026-12-28, after the close.** The maintainer moved the floor from
17 to 18 on read I's figure, without that repeat. The candidate's one block
landed as `7e112b5a`, whose engine source, tests, benches and build files are
those of 3eef9165. Every other figure above was read without it.

**Second addendum, 2026-12-28: the network check on the kernel that landed.**
`7e112b5a` had been checked only in a `pext` build at depth 3. Two builds of
`ef215fb9`, whose output's sum is that commit's, ran `check_network 4`, each
with the timing network `797374faf2c7.net` and with the dense random
`ce48eb6cb198.net` (`tools/netref.py write-net --kind random --seed 7 --width
1024 --scale 400`): `avx2` without a profile, both files loaded by `EvalFile`,
and a PGO `pext` build with the timing network inside. Four runs, exit status
0, each ending:

```
Positions       : 9286905
Output summed   : Blocks
Network check passed: every position evaluates as it does from nothing.
```

- The sums were made the same way as in the ten runs above, count for count.
- `cargo xtask build` found the named 256-bit loops in both. The PGO build's
  `bench 13` is 2,355,669.
- `ef215fb9` also changed where an embedded network lies (PLAN, F.2). No speed
  was read, so every figure above stands for the code before it.
- Not run: the PGO builds of `base`, `sse42` and `avx2`.
- The logs, the `avx2` program and the dense network are in
  `local/analysis/artifacts/f31-network-check-2026-12-28/`, with `SHA256SUMS`.
