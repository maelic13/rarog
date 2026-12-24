# RAR-M104 — What carries the agreement with Stockfish: the release, the pre-rebuild head and 2.8.0 on RAR-M102's panel, with the fixed-node arm — REGISTERED 2026-12-24, before any search

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-24 (PLAN E2.0), by the agent, before any
  position was searched by the two builds this read adds.
- Disposition: open — registered 2026-12-24; the read is the agent's, zero games.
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

Not read yet.
