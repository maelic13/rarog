# RAR-E94 — The evaluation's card's two zero-game reads: where the present evaluation misjudges its own games' results, and how far families of table forms fitted from zero get — OBSERVED 2026-12-25: simple added terms explain little, and a ladder of table forms reaches the present evaluation's loss

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-25 by the agent for PLAN E2.2.2, which
  asks for them before the card freezes its forms. Zero games; no engine
  was run and no engine source changed.
- **Why:** to order which forms the rewritten evaluation is built from,
  before any is written in the engine.
- **Kind:** two observations. No prediction was frozen, so none is scored,
  and they accept nothing: a lower loss has not meant more games here
  (RAR-E84, RAR-E88, RAR-E92).
- Disposition: observation — read 2026-12-25, zero games: thirty-five plain features on top of the present evaluation win back 0.002 to 0.004 nats a row of its loss of 0.4667, and families of table forms fitted from zero on game results reach 0.46719 against the present evaluation's 0.46670 on the same held-out rows; the forms and their order are in `analysis/e222_evaluation_card_2026-12-25.md`.
- **Rows:** `tools/texel/data/hce-v7-tb`, positions of the port's own
  640,000 games: all 194,444 validation rows as the held-out set; the
  first 600,000 train rows as the first read's second sample and the first
  1,200,000 as the ladder's train set. The test split was not opened.
- **Evidence:** `local/analysis/artifacts/e222-eval-card-2026-12-25/`
  (`map-results.md`, `ladder-results.md`); the scripts and full tables are
  local and are named there.

## The first read: the evaluation's prediction against the result

The present evaluation's score goes through its link (RAR-E84's, K linear
in the phase) to a predicted result. Errors by bootstrap over games; each
item repeats on the second sample.

- At equal material the side the evaluation favours scores 1.6 points of
  percentage less than predicted; a side one or two pawn units up scores
  1.7 and 2.5 more.
- The side with a rook for a minor scores 3.0 points more than predicted.
- Its favourite scores 0.5 to 1.1 points less than predicted in minor,
  rook, queen and rook-and-minor endings, and 0.8 more in pawn endings.
  In the band of phase 9 to 16 the prediction is about 13% too sharp.
- Tempo reads about 16 to 20 search units too small above phase 8 (the
  present one is 19) and right in endings.
- Thirty-five plain features (counts of men, mobility, pawns by kind,
  files beside the kings, threats), fitted to the results on top of the
  evaluation, win back 0.002 to 0.004 nats a row.

## The second read: a ladder fitted from zero

Each rung adds one family to those below it and is fitted from zero as a
logistic regression on the result, every weight in two halves by the
phase. Held-out cross-entropy, nats a row.

| Rung | Weights | Held-out loss | Gain over the rung below |
|---|---|---|---|
| 1 material | 12 | 0.51220 | |
| 2 placement, one table a piece | 748 | 0.49256 | 0.01964 ± 0.00061 |
| 3 placement with offsets from both kings | 5,452 | 0.48445 | 0.00812 ± 0.00037 |
| 4 material pairs | 6,648 | 0.47946 | 0.00498 ± 0.00026 |
| 5 pawn neighbourhoods | 7,906 | 0.47563 | 0.00383 ± 0.00029 |
| 6 passed pawns | 8,740 | 0.47221 | 0.00342 ± 0.00020 |
| 7 mobility | 8,872 | 0.47085 | 0.00136 ± 0.00016 |
| 8 king pressure | 8,920 | 0.47033 | 0.00053 ± 0.00008 |
| 9 threats | 9,144 | 0.46805 | 0.00228 ± 0.00016 |
| 10 scale by kind of ending | 9,151 | 0.46719 | 0.00086 ± 0.00011 |

The present evaluation through its link reads 0.46670 ± 0.00172 on the
same rows; rung 10 is 0.00049 ± 0.00057 from it.

Placement, four variants in rung 2's place, gain over one table a piece:
by the own king's wing 0.00013 ± 0.00020; by whether the opponent has a
queen 0.00222 ± 0.00018; by both kings' zones 0.00472 ± 0.00034; offsets
from both kings 0.00812 ± 0.00037. On top of the present evaluation,
beyond what refitting one table a piece gains there, the offsets add
0.00103 ± 0.00019 and the queen split 0.00027 ± 0.00012; the other two
add nothing.

## What the reads support, and what they do not

- They order the families for building and say that table forms can carry
  what the present evaluation predicts.
- They do not say the forms play as well. The features are Python
  stand-ins with no search behind them, the rows are positions the present
  evaluation's games reached, and the variant carried up the ladder was
  chosen on the held-out rows. The ladder's ridge is not negligible from
  rung 3 up, and a stronger one was not tried.

**Retry trigger:** none; the forms' own reads are E2.2.3's.
