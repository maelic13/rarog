# RAR-P87 — What the record of the men a move changes costs: its first form, a compact one, and the one the make hands back — prior REGISTERED 2026-12-27 in F.0's card, before any of its code; READ 2026-12-28

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** 2026-12-28, by agents in one night, on the maintainer's word.
  The prior and the use were tracked before the code (`analysis/f0_network_card_2026-12-27.md`,
  sections 7 and 9, and PLAN's F.1). This file was written after the reads; the
  predictions for the second to the fourth were given before each, in the
  night's untracked working notes and messages.
- **Kind:** performance qualification of a behaviour-neutral change. Zero games.
  Evidence layer: nodes a second on game positions. None is Elo.
- Disposition: accepted — the record handed back by the make, **−0.18%** [−0.52, +0.15] nodes a second against the engine before F.1, PASS; the first form lost 0.83% and a compact one 0.69%.
- **Question:** what does the bookkeeping for the network's accumulators, a push
  at every searched make and a pop at every unmake, cost the classical engine?
- **Use:** the first stage of the network's cost ledger, and a decision: if the
  read sees a cost, the record built inside the make is tried in the same step
  and the faster form kept (maintainer direction 2026-12-27).

## The arms

Every build is a `pext` PGO build of a clean tree by `rustc 1.101.0`, four an
arm, one image a pool, `bench 13` **1,951,663**.

| Arm | What it is | Source |
|---|---|---|
| Before | the engine before F.1, engine source as on `master` at `1828175` | `c3bb02f0` |
| First form | the men are read from the board after the make and pushed as a full record | `8eb3b691` |
| Compact (V1) | the push stores the move, the moved man and the taken man; the change is worked out when an evaluation needs it | the first form with the change `997c0c91` |
| From the make (V2), kept | the same entry, handed back by the make, which already holds both men | V1 with the change `ecd1ffa7` |

V1 and V2 were built on throwaway branches, as 32d19e7f and 6a113a3b. The two
changes named are the same ones over F.2's code, on the branch that lands. Applied
as the table says, without `src/eval/network/tests.rs`, which F.1 did not have,
they give those two trees exactly (checked with `git merge-tree`).

## The reads

PROCESS's ordinary read (`tools/nps.py`), the runner's figures, Welch 95%.
All but the third are `--no-regression`; the third has the ordinary verdict,
since it asks for a gain.

| Read | Candidate over base | Two cycles | Six cycles | Verdict |
|---|---|---|---|---|
| 1, `read-rebuilt` | first form over before | −0.62% [−1.11, −0.13] | **−0.83%** [−1.29, −0.38] | FAIL |
| 2, `read-v1` | V1 over before | −0.80% [−1.72, +0.12] | **−0.69%** [−1.05, −0.33] | FAIL |
| 3, `read-v2-over-v1` | V2 over V1 | +0.65% [+0.42, +0.88] | **+0.50%** [+0.18, +0.82] | ACCEPT |
| 4, `read-v2` | V2 over before | −0.43% [−0.89, +0.02] | **−0.18%** [−0.52, +0.15] | PASS |

**Two reads before the first are void.** In `read`, another job ran for the first
21 seconds of the timed part, so its repeat was decided before a figure existed;
the tool then voided it as well, for one base file 2.46% slow (−0.23% [−2.32,
+1.85]). In `read-repeat` the same file was slow again, by 3.15% (−0.12% [−2.70,
+2.46]). By PROCESS's rule that file was rebuilt, and the pool with the new
one, `base4b`, is the base of reads 1, 2 and 4. The new file was the slowest of
the four in read 1, so the exchange did not make the loss.

**The rule for read 3, fixed before it:** V2 is kept only if the read accepts it;
otherwise V1 stays, because it leaves the make alone. It accepted, narrowly:
+0.504% against a threshold of +0.5%. Under +1%, on a change that moves code, it is
recorded as **possibly code layout** (PROCESS, *Speed reads*). Read 4 is the
cost of the kept form; reads 2 and 3 are not added up to give it.

## PREDICTION CALIBRATION

| Prediction, before the read | Read | |
|---|---|---|
| The card's prior for F.1: 0 to −1%, most likely under half a percent, confidence low | first form −0.83%; kept form −0.18% | inside the range both times; the likely size missed for the first form, met by the kept one |
| Read 2: about −0.3%, −0.6 to −0.1 | −0.69% | missed |
| Read 3: within ±0.15%, probably unresolved | +0.50%, resolved | missed |
| Read 4: −0.2%, −0.6 to +0.2 | −0.18% | hit |

**The assumption that failed** was that the cost was the push's instructions.
By the implementer's count the push fell from about 60 instructions to about 20
between the first form and V1, and the loss read nearly the same, with intervals
that overlap widely. V2 has no fewer than V1: the search's wrapper around the
make is 560 instructions in the first form, 479 in V1 and 483 in V2 (plain
builds), and V2 is the faster. What the remaining difference is, a read of the
board after the make, layout or something else, **is not established**.

## What it does not say

- The pass is not a proof of no cost: the interval reaches −0.52%.
- V1 is not shown to be faster than the first form; the two were never read
  against each other.

## Artifacts

`local/analysis/artifacts/f1-board-events-2026-12-28/`: the pools `base`,
`base-rebuilt`, `base4b`, `cand` (the first form), `v1` and `v2`, each file's
hash in its `pool.json`; the reads by the names above, with their logs, times and
two-cycle results. SHA-256 of each `run/result.json`:

| Read | SHA-256 |
|---|---|
| `read-rebuilt` | 79C931E46D424C932D237562A8EB6707744685D0F9BB85228D10793FAE809ED5 |
| `read-v1` | 9AFF5A9120AF9C05AB1A842F2BAA589B4807B43F651265A0915AC9E36E66C980 |
| `read-v2-over-v1` | C83C32D6B4CAAC51CBE439FA158E1672E58659D9FAA109B1CF0EE2505BAAD7E8 |
| `read-v2` | 4CCE0349C8A72547397A60B5FF5A871FF4C5FD9A4CA3FE03ED60CA99C4581AD2 |

**Retry trigger:** a profile or a counter that names what the push still costs, or
a change to the make or to the entry.
