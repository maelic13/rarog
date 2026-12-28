# RAR-P88 — The network's cost ledger on x64: what its presence costs the classical build, and nodes a second as its evaluation is made fast — REGISTERED 2026-12-28 in F.3.1's packet, before any pool of that code was built; this entry filed with reads A and B already taken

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
- Disposition: open — registered in the packet at 01:35 on 2026-12-28; no figure is entered here yet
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

**Retry trigger:** set with the result.
