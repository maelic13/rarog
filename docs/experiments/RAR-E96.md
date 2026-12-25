# RAR-E96 — Do the fit's rows hide what a static fit loses? The port's and RAR-E92's candidate's loss on positions the search visits, each labelled by one play-out — not settled: the port is ahead under the held link and level under links of their own (2026-12-25)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.3, before
  tier 1), before the recording, the play-outs and any reading. The
  play-outs are the agent's run on the maintainer's word of that day.
- **Why:** RAR-E92's candidate predicts the results of the fit's rows 1.37%
  better than the port and plays 24.9 ± 7.9 Elo worse. Those rows are quiet
  positions that both players of a game chose. The search evaluates mostly
  positions nobody chose. The record has met this before: Phase C's
  evaluation predicted outcomes of its own games' rows better than
  Stockfish's classical one above six men (RAR-E70) and read 99.2 ± 16.6
  Elo worse inside one search at equal nodes (RAR-O07), and PLAN's F.4.1
  already plans a refit "on search-visited data". The evaluation's card
  did not carry it; an adversarial review did
  (`local/analysis/artifacts/e2-adversarial-2026-12-25/review-1.md`).
- **The rows:** positions of nodes the release's search visits, recorded by
  the `search-record` build with the position written on sampled lines:
  main-search nodes and quiescence nodes that stand pat, none in check,
  from searches of the recording set (the first 2,000 positions of
  `tools/similarity_positions_v1.jsonl`, 200,000 nodes each), sampled to
  about **300,000** positions, at most 200 from one root.
- **The label:** each position is played out once by 2.9.0 against itself
  at 8,000 nodes a move through `tools/datagen.py`, the conditions of the
  fit's own corpus, and takes its game's result. Only the game's first
  position is kept.
- Disposition: inconclusive — read 2026-12-25, not settled: on 163,876 visited positions the candidate's loss is +0.639 ± 0.093% above the port's under RAR-E92's held link and +0.082 ± 0.061% under a link fitted for each on those rows, so by the amended rule no fit follows.
- **Kind:** an observation, zero games of any match. It accepts nothing.
- **The read:** the cross-entropy against those results of the port's
  vector and of RAR-E92's candidate's, by the tuner's real evaluator under
  the link RAR-E92 held, rows in a specialised ending left out as there;
  their paired difference with its error by bootstrap over roots; and the
  same two losses by distance of the position's static value from its
  root's score (within half a pawn, to a pawn, to two, beyond).

## Use, frozen

- **The port's loss is lower than the candidate's on these rows by two
  standard errors or more:** the fit's rows are a cause. The next fit of
  the evaluation is made on rows of this kind (F.4.1's method, brought
  forward) and read by games before any tier is built.
- **The candidate's is lower by two standard errors or more:** the rows are
  not the cause, and a static fit on visited positions is not tried on
  this ground.
- **Neither:** not settled; the split by distance from the root's score is
  reported and no fit follows from it alone.

## The four questions

- **Mechanism.** A fit on positions that games reach learns what holds
  there (a side a queen down in a game has compensation) and is never
  shown what a search must refute. Evidence here: RAR-E70 with RAR-O07,
  RAR-E19 and RAR-E20, and the review's count that over a third of visited
  main-search nodes stand more than a pawn from their root's score.
- **Interactions.** The play-out's result is a noisy label of a position
  that may be far from balance; it is unbiased for both vectors alike. A
  result at 8,000 nodes a move is what the fit's corpus used.
- **Invariants.** The two vectors are read on the same rows by the same
  evaluator and link. No row of the fit's corpus is among them.
- **Falsifier.** The read itself.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| The candidate's loss less the port's, as a share of the port's | +0.3% [−0.9, +1.5] |
| The port is lower by two standard errors | 0.4 |
| The candidate is lower by two standard errors | 0.3 |
| The difference grows with the distance from the root's score | 0.6 |

- *Basis:* the candidate is closer to the results on the fit's rows by
  1.37%, and part of that should carry to any position; against it, the
  project's two earlier cases where a fitted evaluation flattered itself
  on its own distribution.
- *Most likely failure:* labels from one short play-out are too noisy to
  separate the two at 300,000 rows.

**Stop rule:** one recording, one set of play-outs, one read. A tool fault
found before the read is repaired under a dated amendment.

## AMENDMENT 1 — 2026-12-25, after the recording and before any play-out or reading

What had been seen: the recording was made and its positions counted. No
play-out was run, and no loss, label or result was read.

- **The rows are the distinct positions.** The recording gave 300,556
  sampled lines from 1,994 of the 2,000 roots (six gave none), but only
  **164,170 distinct positions** (placement, side to move, castling and
  en-passant square): a search visits one position many times, and the
  play-out tool refuses a book that repeats one. Each distinct position is
  played out once and is one row, carrying the root and the static value
  of its first line. The read is on those rows; the same read weighted by
  the number of visits is printed beside it and decides nothing. The
  registration's "about 300,000" is withdrawn.
- **Where the rows stand from their root's score** (counted on the lines,
  no label read): within half a pawn 42.0%, to a pawn 22.0%, to two 16.2%,
  beyond 19.9%.
- **The play-outs are by a build of 2.9.0's engine that carries a
  sidecar,** which the released file does not and the play-out tool
  requires: `tools/test_engines/rarog-e11head-pext-pgo.exe`, `bench 13`
  1,951,663, whose source differs from the release's only in how the
  arguments of `go` are read.
- **Rows of six men or fewer take the tables' result,** by the tool that
  relabelled the fit's corpus (`tools/texel/relabel_tb.py`), since
  `hce-v7-tb`'s rows did; if that tool cannot be applied to these rows as
  they are, such rows are left out of the read and their number is stated.

The use, the prediction and the stop rule stand.

## AMENDMENT 2 — 2026-12-25, after the play-outs and before their read

What had been seen by the registration's author: that the play-outs had
finished. No loss on them had been read.

**The link.** The read was registered "under the link RAR-E92 held". That
link was fitted on the results of games from quiet positions. One play-out
from a position a search visits is a far noisier answer, and its best link
is much flatter: on 2,000 stand-in positions the port's own link refits
from 1.03 and +1.40 to about 0.26 and +1.50. Under the held link the
vector with the larger values is then charged for its size and not for its
judgement, and RAR-E92's candidate's middlegame values are 6% to 10%
larger than the port's. A review caught this before the read
(`local/analysis/artifacts/e2-adversarial-2026-12-25/review-2.md`).

So the two losses are read twice: under the held link, as registered, and
under a link fitted for each vector on these rows (K linear in the phase,
the tuner's own fit). **The frozen use applies only where the two reads
agree in sign at two standard errors.** Where they do not, the read is
"not settled", and no fit follows from it. Everything else stands.

## AMENDMENT 3 — 2026-12-25, with the read

Three corrections of fact, none of which changes the rule.

- **Amendment 2 said the play-outs had finished. They had not:** they were
  still running when it was committed (23:30) and ended at about 23:40. No
  result or loss on these rows had been read by anyone; the helper that
  made the read had seen only the 2,000 stand-in positions under both
  links.
- **31 games are left out for a search past its budget.** `tools/datagen.py`
  refused the finished run and wrote no manifest: 31 of 11.2 million
  searches went past 8,100 nodes on a budget of 8,000, the largest 8,223,
  with no engine fault. Those 31 games were dropped by node count before
  any loss was read. The fit's own corpus has the same kind of overrun, 17
  in its first 20,000 games. The tool was not changed.
- **The distinct positions are 164,164,** not Amendment 1's 164,170: six
  have no legal move.

## RESULT — 2026-12-25: not settled

`local/analysis/artifacts/e2-method-reads-2026-12-25/e96-read.md`, made by
`e96.py` beside it. 164,133 play-outs scored; 257 rows in endings either
vector hands to a function of its own are out of the loss, leaving
163,876 rows from 1,994 roots. The tables decided 3,888 rows and changed
233. Cross-entropy against the play-outs' results; a positive difference
favours the port; errors by bootstrap over roots.

| Rows | Count | Held link: candidate less port | Own links: candidate less port |
|---|---|---|---|
| **All** | 163,876 | **+0.639 ± 0.093%** (+6.9 standard errors) | **+0.082 ± 0.061%** (+1.4) |
| within 104 units of the root's score | 62,198 | −0.213 ± 0.101% | −0.475 ± 0.067% |
| 105 to 208 | 36,839 | +0.461 ± 0.140% | +0.179 ± 0.093% |
| 209 to 416 | 28,696 | +1.274 ± 0.206% | +1.026 ± 0.141% |
| beyond 416 | 36,143 | +2.231 ± 0.274% | +0.427 ± 0.198% |

- **By the frozen use as Amendment 2 restates it: not settled.** Under the
  held link the port is lower by 6.9 standard errors; under a link fitted
  for each vector on these rows by 1.4. The two do not agree at two
  standard errors, so no fit follows.
- **Most of the held link's gap is scale,** as Amendment 2 feared. The own
  links are the port's 0.80 and +0.83 and the candidate's 0.75 and +0.84
  against the held 1.03 and +1.40; with each half of the roots read under
  the other half's link the difference is +0.081 ± 0.060%.
- **The split, reported as the use asks:** near the root's score the
  candidate predicts the play-outs better (7 standard errors under the own
  links); one to two pawns away from it the port does (7.3). The registered
  read is the pooled one; the split decides nothing.

### Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The candidate's loss less the port's | +0.3% [−0.9, +1.5] | +0.64% held, +0.08% own: inside |
| The port is lower by two standard errors | 0.4 | under the held link only |
| The candidate is lower by two standard errors | 0.3 | no |
| The difference grows with the distance from the root's score | 0.6 | yes under the held link; under the own links through three bands, then back |

*Calibration.* The failure the registration named, labels too noisy, did
not happen: 164,000 play-outs separate the two to 0.06%. What it missed is
that a link fitted on games from quiet positions is far too sharp for one
play-out from a visited one, and a review caught that before the read.

**What follows.** Nothing from this read alone. By PLAN's rule 10 of the
same day no vector is being fitted from zero, so the question it would
have steered is closed for now with its retry trigger.
