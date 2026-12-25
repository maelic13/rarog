# RAR-E96 — Do the fit's rows hide what a static fit loses? The port's and RAR-E92's candidate's loss on positions the search visits, each labelled by one play-out — REGISTERED 2026-12-25, before any position is recorded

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
- Disposition: open — registered 2026-12-25, not started.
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
