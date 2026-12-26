# RAR-E103 — Do reads made without games order the candidates whose strength is known? The static loss, the loss after the search and a build's own searched score, on a second sample of roots — REGISTERED 2026-12-26, before the second sample is searched

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-26 by the agent (PLAN E2.2.3 and
  E2.3.3, both held on this question), after a first sample was read and
  before any root of the second is searched or read. The searches are the
  agent's run on the maintainer's word of 2026-12-25.
- **Why:** three candidates chosen by reads made without games lost at
  their gates the same night (RAR-E98, RAR-E100, RAR-E102). Both held
  leaves wait on "a zero-game read shown to order candidates whose
  strength is already known". Nine such candidates can still be read,
  seven as a weight vector and four as a build, two of them as both.
  Three reads were tried on a first sample; this registration fixes them
  and predicts what they read on a second.
- **The candidates,** each played against the release's engine at
  `3+0.03`.

  | Weight vector of the release's evaluation form | Elo | From |
  |---|---|---|
  | K | −1.3 ± 7.1 | RAR-E84 |
  | L7t | −8.7 ± 7.1 | RAR-E88 |
  | L7 | −10.8 ± 7.2 | RAR-E84 |
  | L8 | −13.3 ± 7.4 | RAR-E84 |
  | Lb | −21.7 ± 7.8 | RAR-E84 |
  | The independent fit | −24.9 ± 7.9 | RAR-E92 |
  | The mirrored step, `2 × port − L7` | −34.2 ± 5.2 | RAR-E98 |

  | Build | Elo | SHA-256 |
  |---|---|---|
  | `rarog-thin4-pext-pgo.exe` (RAR-E102) | −4.0 ± 3.1 | `94048890…74FB92F3` |
  | `rarog-e92neutral-pext-pgo.exe` (RAR-E92) | −24.9 ± 7.9 | `3B4C6F91…6C833EB9` |
  | `rarog-e98mirror-pext-pgo.exe` (RAR-E98) | −34.2 ± 5.2 | `851F13BD…C00E49A3` |
  | `rarog-qrule-pext-pgo.exe` (RAR-E100) | −148.1 ± 15.6 | `C7A81E9E…AC66FE6A` |

- **The roots:** positions of the seven matches RAR-E84 (four), RAR-E88
  (L7t and CQ) and RAR-E92 played, where the release's engine was to
  move: not in check, a score from its search under 1,000 either way, one
  of its moves in four. 315,526 roots of 21,000 games.
  - *First sample:* 6,270 games, 93,831 roots, searched the night of
    2026-12-25 before this registration; the four builds on 46,490 of them.
  - *Second sample:* the other 14,730 games, 221,695 roots. The first
    100,000 roots in an order shuffled by a fixed seed are searched.
- **The searches:** each root by the release's engine (the gate build
  `rarog-e2base-pext-pgo.exe`, `bench 13` 1,951,663, SHA-256
  `F3633158…0360519A`) and by each of the four builds, from a fresh state:
  one thread, Hash 16, `ucinewgame`, the game's moves since the last
  capture or pawn move, `go nodes 200000`. The last exact score, its main
  line and the move are kept.
- **The reads,** each the cross-entropy against the game's result,
  candidate less release, so below zero says "better than the release".
  Links are fitted on two games in three and read on the third; errors
  resample games.
  - **S, the static loss:** a vector's static value at the root under a
    link of its own. This is the measure the fits minimise.
  - **R, the loss after the search:** the release's searched score moved
    by the vector's static difference at the end of the release's main
    line (the searched score to first order, the tree held), under the
    release's link. Beside it the step along the vector's direction at
    which that loss is least.
  - **O, a build's own searched score:** the build's score at the root on
    its own tree, under a link of its own.
- **Tools and evidence:**
  `local/analysis/artifacts/e2-screens-2026-12-26/`: `search_roots.py`,
  `screens.py`, `first-games.txt`, the rows in `searched/`, the first
  sample's reading in `first.log`.
- Disposition: open — registered 2026-12-26, the second sample not searched.
- **Kind:** an observation, zero games. It accepts nothing. Loss is not
  Elo.

## The first sample, read before this registration

Nothing in this section is a prediction.

| Vector | Elo | S | R | Step R asks for |
|---|---|---|---|---|
| K | −1.3 | −0.00123 ± 0.00022 | +0.00311 ± 0.00031 | −0.01 |
| L7t | −8.7 | −0.00111 ± 0.00032 | +0.00273 ± 0.00050 | +0.11 |
| L7 | −10.8 | −0.00093 ± 0.00031 | +0.00298 ± 0.00051 | +0.10 |
| L8 | −13.3 | −0.00135 ± 0.00052 | +0.00819 ± 0.00089 | +0.07 |
| Lb | −21.7 | −0.00215 ± 0.00069 | +0.01545 ± 0.00112 | +0.05 |
| The independent fit | −24.9 | −0.00379 ± 0.00088 | +0.02162 ± 0.00138 | +0.10 |
| The mirrored step | −34.2 | +0.00341 ± 0.00036 | +0.00370 ± 0.00046 | −0.11 |

- **S reads six of the seven losers as better than the release;** its
  rank correlation with Elo is +0.11.
- **R reads all seven as worse** and its rank correlation is −0.68. It
  follows the size of the change more than its direction: the mirrored
  step, which lost three times what L7 lost, reads beside L7 and under L8.

| Build | Elo | O | Errors from zero |
|---|---|---|---|
| RAR-E102's | −4.0 | +0.00104 ± 0.00111 | 0.9 |
| RAR-E92's | −24.9 | +0.00387 ± 0.00204 | 1.9 |
| RAR-E98's | −34.2 | +0.00255 ± 0.00073 | 3.5 |
| RAR-E100's | −148.1 | +0.00599 ± 0.00132 | 4.5 |

- **O reads all four as worse;** rank correlation −0.80, RAR-E92's and
  RAR-E98's builds exchanged, whose matches overlap.

## Use, frozen

A read **orders the candidates** on the second sample when both hold, by
its point estimates:

1. *Sign.* Every candidate whose match excludes zero (all but K) reads
   worse than the release.
2. *Order.* Of every two candidates whose matches' intervals do not
   overlap, the weaker reads the larger loss.

- **A read that orders them** is the read the held leaves name, as a veto
  only: a candidate it puts two errors or more behind the release is not
  played. It never accepts, and no candidate stronger than the release
  exists to show that it would pass a gain.
- **A read that does not** chooses and vetoes nothing.
- **Beside games, by one rule:** a read's errors from zero over the square
  root of the minutes it took (a build's rows and the release's, at the
  rate measured), against the same for the build's own match (its Elo over
  its error, at 93 games a minute). Where the match stands higher, the
  candidate's strength is read by games and the read adds nothing.

## What is known against it

- Every candidate lost. A read that calls every change worse passes rule
  1 and says nothing about a gain.
- The results are those of games the release's engine played. Its own
  score may predict them better than another engine's for that reason
  alone.
- R holds the tree still. A vector also changes which moves are searched.
- The seven vectors are not independent: L7t, L7, L8 and Lb are one fit
  at four priors, and the mirrored step is L7 reversed.

## PRE-REGISTERED PREDICTION (frozen 2026-12-26)

For the second sample; 80% bands.

| Reading | Prediction |
|---|---|
| S reads five or more of the seven vectors better than the release | 0.9 |
| S orders the candidates by the rule | 0.02 |
| R reads all seven worse than the release | 0.9 |
| R's loss for L7 | +0.0030 [+0.0022, +0.0038] |
| R's loss for the mirrored step | +0.0037 [+0.0030, +0.0044] |
| R reads the mirrored step under L8 | 0.9 |
| R orders the candidates by the rule | 0.08 |
| The step R asks for along L7 | +0.10 [+0.04, +0.16] |
| O reads all four builds worse than the release | 0.75 |
| O for RAR-E98's build | +0.0025 [+0.0015, +0.0036] |
| O for RAR-E100's build | +0.0060 [+0.0040, +0.0080] |
| O orders the candidates by the rule | 0.6 |
| Beside games, the match stands higher for RAR-E92's, RAR-E98's and RAR-E100's builds | 0.85 |

- *Basis:* the first sample, of the same size for the vectors and half the
  size for the builds.
- *Most likely failure:* O's sign for RAR-E102's build, which stood under
  one error from zero.

**Stop rule:** the 100,000 roots. Nothing is changed after a row is read.

**The commands** (seed 2026122603 in the tool):
`python local/analysis/artifacts/e2-screens-2026-12-26/search_roots.py --engine tools/test_engines/rarog-e2base-pext-pgo.exe --name release --limit 100000`,
the same with `--name thin4`, `e92neutral`, `e98mirror` and `qrule` for
the four builds, then
`python local/analysis/artifacts/e2-screens-2026-12-26/screens.py --sample second`.
