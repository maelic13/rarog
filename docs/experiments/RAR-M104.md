# RAR-M104 — What carries the agreement with Stockfish: the release, the pre-rebuild head and 2.8.0 on RAR-M102's panel, with the fixed-node arm — REGISTERED 2026-12-24, before any search; OBSERVED 2026-12-24: the evaluation carries it in every arm, the search none of it

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-24 (PLAN E2.0), by the agent, before any
  position was searched by the two builds this read adds.
- Disposition: observation — read 2026-12-24, no fault: the old search on the ported evaluation agrees with Stockfish 10, 11 and 16 hand-crafted as the release does at 200,000 nodes (65.78% against 65.94%, 2.8.0 59.46%) and at 100 ms (65.85% against 65.47%), and on **80.81%** with Stockfish 11 at depth 1, where the release reads 60.17%; the evaluation carries the agreement in every arm and the search none of it.
- **Kind:** an observation on RAR-M102's instrument. It accepts and rejects no
  engine change. Evidence layer: move agreement, which is not Elo.
- **Use.** Three things E2.0's card needs and does not have:
  1. which part must change for a move test to stop reading the engine as a
     classical Stockfish: the evaluation, the search, or both, so that the
     order of E2.2 and E2.3 and what each is asked to deliver rest on a read
     and not on RAR-M102's inference;
  2. the release's figures in the fixed-node arm, which RAR-M102 did not
     run: the repeatable baseline E2.5 reads the final head against;
  3. how much the timed arm repeats (its second pass), so that E2.5 knows
     what difference between two timed reads means anything.
- **The instrument:** `tools/similarity.py` at `616c73b`, the card
  `analysis/similarity_test_2026-12-22.md`, the positions
  `tools/similarity_positions_v1.jsonl` (SHA-256 `8FD59CFA…68FDA1C4`) and
  RAR-M102's amended panel of twelve, unchanged in files, hashes and options
  but for the two builds below. Colosseum CLI 0.7.0 as pinned gives the
  cores.

## The builds

| Key | What it is | File | SHA-256 |
|---|---|---|---|
| `rarog-290` | The release, 2.9.0: the ported search on the ported evaluation. `bench 13` 1,951,663, checked 2026-12-24 | `D:\chess\engines\rarog\rarog-2.9.0-windows-x64-pext.exe`, the release's own `pext` PGO build of 2026-12-24, copied there from `target/dist` | `15D30BAB58ABEC4DE8FAF13940DED1A500394A3FC7E2FD10F901E91C7C4F7CAD` |
| `rarog-e15base` | The pre-rebuild head, RAR-M96's base: the old search (2.8.0's kernel) on the ported evaluation, engine source `3e7e777`. `bench 13` 4,391,755, checked 2026-12-24 | `tools/test_engines/rarog-e15base-pext-pgo.exe`, RAR-M96's own binary with its sidecar | `A8F618A084B6BA9C63877C279645FA37F34E23465AB04FC01B8F45DBC17D1653` |
| `rarog-280` | 2.8.0: the old search on the evaluation before the port | as in RAR-M102 | as in RAR-M102 |
| `rarog-head` | RAR-M102's head, `fb617dee`, kept as a check of the instrument | as in RAR-M102 | as in RAR-M102 |

No build is made for this read: each binary existed, and its hash is the one
its own record gives. Between 2.8.0 and the pre-rebuild head the search's
source differs by the evaluation's units and lazy margin and by how the quiet
histories' rows are fetched, and the board is RAR-P78's; between the
pre-rebuild head and the release the search, picker, histories, table, clock
and threads are the port, fitted (RAR-S149, RAR-R51), and the evaluation is
the same port but for its scale into the search and the bishop-and-knight
repair. The release differs from RAR-M102's head only by the tune
coordinates that left the evaluation (all at their identity) and by how `go`
reads a limit.

## What is read

Fourteen engines: RAR-M102's twelve with the release in the head's place,
and beside them the pre-rebuild head and RAR-M102's head. Both of those are
read against the panel and give its unrelated pairs none of their own
(`report --beside`), so the baseline is the 51 pairs of the twelve, as in
RAR-M102.

| Arm | Positions | Passes | At once |
|---|---|---|---|
| D1, `go depth 1` | 8,000 | 1 | 14 |
| N, `go nodes 200000` | 8,000 | 1 | 14 |
| T100, `go depth 50`, `stop` at 100 ms | the first 2,000, RAR-M102's | 2 | 8 |

A pair is good to about ±1.1 points at 8,000 positions and ±2.2 at 2,000.
About 45 minutes of an idle host: D1 5, N about 26 by the engines' rates in
RAR-M102, T100 about 12. Order: D1, N, then T100.

```powershell
D:\code\rarog\.venv\Scripts\python.exe tools\similarity.py run d1 nodes --engines rarog-290,rarog-e15base,rarog-head,rarog-280,sf10,sf11,sf16-hce,sf19,basilisk-1130,ethereal,berserk,weiss,sirius,reckless --out rar-m104
D:\code\rarog\.venv\Scripts\python.exe tools\similarity.py run t100 --engines rarog-290,rarog-e15base,rarog-head,rarog-280,sf10,sf11,sf16-hce,sf19,basilisk-1130,ethereal,berserk,weiss,sirius,reckless --limit 2000 --out rar-m104
```

Then, an arm at a time, `tools/similarity.py report
local/tools/results/rar-m104-<arm> --engine rarog-290 --beside
rarog-e15base,rarog-head` with the pairs below as `--pair`.

## Hypotheses

RAR-M102 showed that the port moved the engine into the classical Stockfish
family at 100 ms and toward Stockfish 11 at depth 1, and could not say
which part did it. PLAN's prior 2 has the evaluation carrying most of it.
What is known that bears on it:

- 2.8.0's evaluation was already built largely in Stockfish 11's design,
  with weights of Rarog's own fits (Phase C's goal; the originality review
  of 2.6.0, whose evaluation 2.8.0 kept), and 2.8.0 reads inside the
  unrelated range in both arms. So a shared design did not show; the port
  added the donor's weights and the terms 2.8.0 lacked.
- At depth 1 the release agrees less than 2.8.0 with every hand-crafted
  engine of another family (Berserk 46.0% against 48.3%, Weiss 42.2%
  against 51.4%, Sirius 46.9% against 54.8%), so the ported search lowers
  depth-1 agreement with older searches while the evaluation raises it with
  Stockfish 11.
- At 100 ms Basilisk 1.13.0, whose evaluation reads 68.08% with Stockfish 16
  hand-crafted at depth 1 and whose search is its own, averages 61.1% with
  the three classical Stockfish versions: what Berserk, of another family,
  averages (61.1%). The release averages 65.9%.

**H1, depth 1:** the weights carry it. The pre-rebuild head agrees with
Stockfish 11 at least as much as the release does, and the ported search
takes some of it away.

**H2, 100 ms and fixed nodes:** the excess over unrelated engines needs the
ported search on the ported evaluation. The pre-rebuild head reads near
where strong hand-crafted engines of other families read, a little above
2.8.0, and most of the release's excess appears with the search.

**Competing:** (a) the evaluation carries the timed agreement too (PLAN's
prior 2): the pre-rebuild head then reads within about two points of the
release against the classical versions at fixed nodes; (b) strength alone:
agreement rises along the path as playing strength does, and the
pre-rebuild head's place follows its strength, about two thirds of the way
from 2.8.0 to the release.

## The reading rule, frozen

- `A(a, b)` is the tool's agreement of a pair in an arm, with its 95%
  interval. `C` is Stockfish 10, Stockfish 11 and Stockfish 16 hand-crafted;
  `U` is the panel's hand-crafted engines of other families: Ethereal 14.40,
  Berserk 4.7.0, Weiss 2.1-dev and Sirius dev.
- An engine's *level* in an arm is the mean of `A(engine, x)` over `C`.
- **Step E** is the pre-rebuild head's level less 2.8.0's: the ported
  evaluation under the old search. **Step S** is the release's level less
  the pre-rebuild head's: the ported search on the ported evaluation.
- A step is *resolved* when, against at least two of the three engines of
  `C`, the two pairs' intervals do not overlap, all in one direction.
- In an arm *the evaluation carries it* when step E is resolved upward and
  step S is not; *the search carries it* in the converse case; *both* when
  both are resolved upward; otherwise the arm does not say.
- The pre-rebuild head, or any engine, is *inside the unrelated range*
  against an engine `x` of `C` when the lower end of its interval is at or
  below the highest `A(u, x)` over `U`.
- The attribution is read on D1 and N. T100 is the community's own setting
  and is reported beside them; at 2,000 positions it resolves a step only of
  about 4.4 points or more.
- The baseline, its mean and its deviations are the tool's, on the 51
  pairs of the twelve.

**What this read cannot separate,** stated before it:

1. No build has the ported search on the older evaluation, so the two
   steps are one path and an interaction is not told from a sum: step S is
   the search's effect given the ported evaluation.
2. Step E is the donor's weights and the terms 2.8.0 lacked, under a design
   2.8.0 already shared. It is not a design of Rarog's own against the
   donor's.
3. Strength rises along the path: +79.4 ± 10.3 Elo for the evaluation in
   the old search (RAR-E77) and +28.2 ± 8.6 for the fitted port over the
   pre-rebuild head (RAR-S151), and stronger engines agree more. The
   fixed-node arm takes out the speed of a node, not the quality of a
   search.
4. Engines are searched once each from a cleared table; no arm has a
   clock.

## Prediction, frozen

80% bands. The release's own figures in D1 are expected to be RAR-M102's
exactly, and in T100 within the noise; they are a check and no prediction.

| Arm | Quantity | Predicted | Band |
|---|---|---|---|
| D1 | pre-rebuild head, Stockfish 11 | **66%** | [59, 73] |
| D1 | pre-rebuild head, Stockfish 10 | 62% | [56, 68] |
| D1 | pre-rebuild head, Stockfish 16 hand-crafted | 58% | [53, 63] |
| D1 | pre-rebuild head, the release | 59% | [52, 66] |
| D1 | pre-rebuild head, 2.8.0 | 55% | [49, 61] |
| D1 | step E | **+9.3** | [+5, +14] |
| D1 | step S | **−5.3** | [−10, −1] |
| N | the release's level | 67% | [64.5, 69.5] |
| N | 2.8.0's level | 59.5% | [57, 62] |
| N | the pre-rebuild head's level | **62%** | [59.5, 64.5] |
| N | step E | +2.5 | [0, +5] |
| N | step S | **+5** | [+2.5, +7.5] |
| T100 | the pre-rebuild head's level | 61% | [58.5, 63.5] |
| T100 | the release with itself on the second pass | 96% | [92, 99] |

Probabilities: step E resolved upward in D1, 0.9; step S below zero in D1,
0.75; step S larger than step E in N, 0.75; the reading in N is *the search
carries it* or *both*, 0.8; the pre-rebuild head inside the unrelated range
against at least two of `C` in N, 0.6.

*Basis:* the three observations under *Hypotheses*. The depth-1 figures take
2.8.0's 52% to 53% with the three classical versions, which is what the old
search reads on another evaluation, and add what a shared set of weights is
seen to add (Basilisk's 68% with Stockfish 16, the two neighbouring Stockfish
versions' 80%). The fixed-node figures take the timed ones and add a point
for an arm without timing noise. *Most likely miss:* the old search's
depth-1 and quiescence differ from Stockfish 11's by more than the port's
do, which would put the depth-1 figures near the release's 60% or under it;
and the fixed-node arm could differ from the timed one by more than a
point, since each engine gets the same nodes whatever its speed.

## Falsification

- H1 is refuted if the pre-rebuild head's agreement with Stockfish 11 at
  depth 1 is resolved below the release's.
- H2 is refuted if, in N, step E is resolved upward and step S is not.
- Each band is judged as stated.

## Proving the instrument, before the read

1. The tool's tests, with `--beside` (27 pass at `616c73b`).
2. A smoke of 20 positions in each arm for the two added builds: they
   start, take the options and honour each limit. No agreement is counted
   on it.
3. After the read and before any other figure is looked at: the release's
   moves in D1 are RAR-M102's head's on all 8,000 positions (the pair
   `rarog-290`, `rarog-head` at 100%), and the D1 baseline is RAR-M102's 51
   pairs at mean 43.15% and standard deviation 10.76. If either fails, the
   cause is found first.

## Result

Read 2026-12-24 by the registered commands, from the registration's commit
`aed83b8`: D1 from 20:30 to 20:36 UTC and N from 20:36 to 21:07 on 15 pinned
cores, T100 from 21:07 to 21:21 on 8, an idle host by the tool's check
(0.6%, 0.4% and 0.4% busy), nothing waived and nothing stopped. Every answer
is there (112,000 in D1, 112,000 in N, 56,000 in T100) and no engine has a
fault. In T100 each engine's answer took 100 or 101 ms at the median and
101 or 102 at the 99th percentile. The smoke of 20 positions ran first and
was read for faults and limits only. The figures are the tool's `report`;
the levels and steps are means and differences of its figures.

**The instrument's check, first.** The release gave RAR-M102's head's move
on all 8,000 positions in D1 and in N (100.00%), and on 99.20% in T100. The
baselines are RAR-M102's: 51 pairs in D1 at mean 43.15% and standard
deviation 10.76, exactly; 51 in T100 at 58.89% and 2.48 (58.91% and 2.48
then). In N the 51 pairs average 58.68%, standard deviation 2.76.

**Levels and steps.** A level is the mean agreement with Stockfish 10, 11
and 16 hand-crafted.

| | D1, 8,000 | N, 8,000 | T100, 2,000 |
|---|---|---|---|
| 2.8.0's level | 52.70% | 59.46% | 58.70% |
| The pre-rebuild head's level | **74.81%** | **65.78%** | 65.85% |
| The release's level | 56.70% | 65.94% | 65.47% |
| Step E, the ported evaluation under the old search | **+22.11** | **+6.32** | +7.15 |
| Step S, the ported search on the ported evaluation | **−18.11** | +0.16 | −0.38 |
| Step E resolved upward, against how many of the three | 3 | 3 | 3 |
| Step S resolved, against how many | 3, downward | 0 | 0 |
| The highest level in `U` | 53.85% (Sirius) | 61.00% (Berserk) | 61.07% (Berserk) |

**The pairs.**

| Pair | D1 | N | T100 |
|---|---|---|---|
| Pre-rebuild head, Stockfish 11 | **80.81%** [79.93, 81.71] | 65.34% [64.29, 66.40] | 66.20% [64.25, 68.25] |
| Pre-rebuild head, Stockfish 10 | 72.20% [71.21, 73.23] | 64.78% [63.75, 65.85] | 64.95% [62.90, 66.95] |
| Pre-rebuild head, Stockfish 16 hand-crafted | 71.41% [70.45, 72.41] | 67.22% [66.17, 68.25] | 66.40% [64.40, 68.45] |
| Release, Stockfish 11 | 60.17% [59.10, 61.26] | 64.78% [63.74, 65.80] | 64.35% [62.25, 66.45] |
| Release, Stockfish 10 | 55.96% [54.85, 57.05] | 65.33% [64.31, 66.34] | 64.75% [62.70, 66.85] |
| Release, Stockfish 16 hand-crafted | 53.96% [52.89, 55.08] | 67.71% [66.70, 68.71] | 67.30% [65.25, 69.40] |
| 2.8.0, Stockfish 11 | 52.01% [50.90, 53.15] | 58.66% [57.59, 59.70] | 58.05% [56.00, 60.20] |
| 2.8.0, Stockfish 10 | 52.96% [51.84, 54.05] | 59.46% [58.34, 60.54] | 59.40% [57.30, 61.50] |
| 2.8.0, Stockfish 16 hand-crafted | 53.12% [52.01, 54.26] | 60.26% [59.16, 61.35] | 58.65% [56.40, 60.80] |
| Pre-rebuild head, release (one evaluation, two searches) | 58.00% | **69.50%** | 69.20% |
| Pre-rebuild head, 2.8.0 (one search, two evaluations) | 58.08% | **61.02%** | 61.20% |
| Release, 2.8.0 | 44.38% | 61.17% | 59.85% |
| Stockfish 10, Stockfish 11 | 80.38% | 65.80% | 66.25% |
| The highest of `U` with Stockfish 10, 11, 16 | 54.50%, 55.08%, 52.77% | 60.75%, 60.34%, 61.90% | 61.20%, 61.20%, 61.75% |

**By the frozen rule:** in every arm *the evaluation carries it*. Step E is
resolved upward against all three Stockfish versions in D1, N and T100;
step S is resolved downward in D1 and is not resolved in N or T100. Against
each of the three, in each arm, 2.8.0 is inside the unrelated range, and
the pre-rebuild head and the release are outside it; the release is
outside by 0.35 and 0.12 points against Stockfish 10 and 16 in D1 and by
1.05 to 4.80 points elsewhere.

**The second pass in T100:** an engine repeats its own move on 97.00% to
99.50% of the 2,000 positions (the release 99.05%, Stockfish 11 99.25%),
but for Weiss 2.1-dev, 66.35%. Weiss's pairs are therefore lower than its
play would give in the timed arm; it is the highest of `U` in no cell.

### What it shows

- **The evaluation carries the agreement and the search none of it.** The
  old search on the ported evaluation reads with the classical Stockfish
  versions as the release does at fixed nodes and at 100 ms (65.78% and
  65.85% against 65.94% and 65.47%), 6.3 to 7.2 points above 2.8.0.
- **A shared evaluation shows; a shared search does not.** Two searches on
  one evaluation agree on 69.50% at fixed nodes, above any pair with a
  Stockfish; one search on two evaluations agrees on 61.02%, the level of
  unrelated hand-crafted engines.
- **At depth 1 the ported search hides the evaluation.** The same
  evaluation agrees with Stockfish 11 on 80.81% under the old search, as
  Stockfish 10 does with 11, and on 60.17% under the ported one. The
  ported search agrees less at depth 1 with every hand-crafted engine of
  the panel but Ethereal.
- **2.8.0 is inside the range everywhere,** with an evaluation built
  largely in the donor's design on weights of Rarog's own fits.

### What it does not show

The registration's four limits stand. The corner with the ported search on
the older evaluation was not built, so that a search alone does not show
rests on one pair of Rarog's and on RAR-M102's pairs with Stockfish 19.
Why the ported search lowers depth-1 agreement was not traced. Nothing
here is strength.

### Falsification, as registered

- H1 is not refuted: at depth 1 the pre-rebuild head's agreement with
  Stockfish 11 is far above the release's.
- **H2 is refuted:** in N step E is resolved upward and step S is not.
  What was read is the competing account (a), PLAN's prior 2.

## Calibration of the predictions

| Arm | Quantity | Predicted | Read | |
|---|---|---|---|---|
| D1 | pre-rebuild head, Stockfish 11 | 66% [59, 73] | 80.81% | above |
| D1 | pre-rebuild head, Stockfish 10 | 62% [56, 68] | 72.20% | above |
| D1 | pre-rebuild head, Stockfish 16 hand-crafted | 58% [53, 63] | 71.41% | above |
| D1 | pre-rebuild head, the release | 59% [52, 66] | 58.00% | inside |
| D1 | pre-rebuild head, 2.8.0 | 55% [49, 61] | 58.08% | inside |
| D1 | step E | +9.3 [+5, +14] | +22.11 | above |
| D1 | step S | −5.3 [−10, −1] | −18.11 | below |
| N | the release's level | 67% [64.5, 69.5] | 65.94% | inside |
| N | 2.8.0's level | 59.5% [57, 62] | 59.46% | inside |
| N | the pre-rebuild head's level | 62% [59.5, 64.5] | 65.78% | above |
| N | step E | +2.5 [0, +5] | +6.32 | above |
| N | step S | +5 [+2.5, +7.5] | +0.16 | below |
| T100 | the pre-rebuild head's level | 61% [58.5, 63.5] | 65.85% | above |
| T100 | the release with itself on the second pass | 96% [92, 99] | 99.05% | above, by 0.05 |

Of the probabilities: step E resolved upward in D1 (0.9) and step S below
zero in D1 (0.75) came true; step S larger than step E in N (0.75), the
reading in N being the search's or both (0.8), and the pre-rebuild head
inside the range against two of three in N (0.6) did not.

- *Sign and magnitude:* the depth-1 direction was right and its size was
  under-read by more than half; the fixed-node direction was wrong.
- *Mechanism:* the prediction read Basilisk's 61% at 100 ms as what the
  donor's evaluation shows under a search of another origin. Basilisk's
  evaluation is a refit, and a refit is what lowers the timed agreement;
  the search's origin does nothing. The two were one observation and were
  taken for the wrong cause. That the release and the pre-rebuild head
  both agree most with Stockfish 16, whose weights neither holds, was in
  RAR-M102 and was not used.
- *Confidence:* over-stated on the fixed-node arm, 0.75 to 0.8 on a
  reading with one confounded observation behind it.
- *Instrument:* held. Fixed nodes and 100 ms read alike to within a point
  on the three levels, and the timed arm repeats.

**Conditional lesson:** in this instrument a pair's agreement follows the
two evaluations' weights; before ascribing a difference to a search, find
a pair that differs in the search alone.

**Artifacts:** `local/tools/results/rar-m104-d1`, `rar-m104-nodes` and
`rar-m104-t100` (answers by engine, `manifest.json`, `report.md`,
`matrix.tsv`, `report-stdout.md` with the named pairs), `rar-m104-run.log`,
and `rar-m104-smoke-*`.

**Retry trigger or `closed`:** closed as an observation. E2.5 reads the
final head on this panel and these arms beside the release's figures here;
a candidate evaluation or search is read against the stored answers in D1
and N, one engine at a time.

### Addendum, 2026-12-25: the release's file was replaced

The file this read used for `rarog-290`,
`15D30BAB58ABEC4DE8FAF13940DED1A500394A3FC7E2FD10F901E91C7C4F7CAD`, no longer
exists. At 23:05 local time on 2026-12-24, after this read, the maintainer
built the release again for RAR-M105, and that build,
`EDD4076D8C8AA0A44B4EA50D0378AA561443E1216481CCDBDEA5FDD40A4AAEFA`, took its
place under the same name in `target/dist` and in `D:\chess\engines\rarog\`.
It is the same source with the same `bench 13`, 1,951,663 (RAR-M105). The
answers above are the earlier build's, and `tools/similarity_panel.json`
now names the file that is there. That the two builds give the same moves
in D1 and N is expected of one source and one fingerprint, as it held
between the earlier build and RAR-M102's head, and is not checked for this
pair; a later read that runs `rarog-290` again shows it.
