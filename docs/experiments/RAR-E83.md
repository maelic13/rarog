# RAR-E83 — Which objective may fit the port's evaluation: one K, K by phase or K by material class, and whether king danger joins the fit — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.9.1), before any
  loss on real results was computed. Zero games, no engine code, minutes;
  nothing is timed.
- **Kind:** static reads. Evidence layer: held-out loss against game results.
  It is not Elo, accepts nothing and lands nothing.
- Disposition: observation — read 2026-12-20: no link is admissible (under 10
  pawns of piece material 2.8.0's evaluation leads the port on the field under
  every link), so by the tie rule cycle 1 fits under **K linear in the phase**
  and the direction runs it; RAR-E81's refitted king danger gains
  **+0.404% ± 0.038** on the field and joins the cycle as a candidate arm.
- **Research question:** E.9.3's first static cycle fits the port's linear
  weights on the port's own games. Under which link from score to expected
  result may it fit: one K, K linear in the phase, or K by material class? And
  may king danger be fitted with the linear weights (the survey's joint fit)?
- **What it is for:** E.9.2 builds the tuner for the link chosen and carries
  king danger's derivative or leaves it out; E.9.3 fits under that link. Both
  cost sessions, and a cycle costs a night and a gate.
- **Hypothesis:** the port's score means less with heavy material than with
  light (RAR-E75: its slope 0.6 to 0.9 times its overall K with heavy material,
  1.3 to 1.4 with light), and the search grows the played score with the
  material on top of that (`scale_evaluation`: up to +27% on a full board, its
  constant fitted by games at E.17). Under one K a fit reads that tilt as error
  and closes it by rescaling the two halves, and only the weights it may move,
  so king danger and the other frozen parts lose their proportion to the rest.
  A link that varies with the material absorbs the tilt and the weights stay.
  The tilt is play's to set: the endgame half's scale is E.9.5's coordinate and
  `EvalMaterialDiv` the margin block's.
  *Competing:* (1) the corpus and not the link: results on one engine's games
  favour its own evaluation whatever the link (RAR-E74); (2) the tilt is small
  on today's games and one K is enough; (3) what a richer link absorbs is
  information, and weights fitted under it predict other engines' games worse.

## Inputs

- **The field,** games no single evaluation shaped: RAR-M91's 52,800, RAR-M95's
  12,000 and RAR-M100's 20,369 (`393115D4…C579CA`, `467F32BF…CE3E98`,
  `16E34B70…88B37E`), twenty engines at `3+0.03`. Every game ended by the rules
  and replays to its result; 85,156 give rows by RAR-E74's filter (from ply 16,
  the side to move not in check, the move played neither a capture nor a
  promotion), at most 16 a game drawn by a seed: 1,359,827 rows
  (`AC539008…4E7D45`).
  - *Halves* by the opening's hash, so they share no opening: 675,384 rows fit
    a link, 684,443 report.
  - *Clusters* for every standard error: one opening between two engines,
    42,585.
  - *Outside the comparison:* games in which neither engine plays a compared
    evaluation or the port's parent (no Rarog, no Stockfish, no Basilisk on its
    rebuilt evaluation): 508,379 rows, 15,921 clusters.
- **The port's own games:** RAR-E81's rows of RAR-S149's 60,000 games
  (`8711B58C…5D59BE`), 957,743 rows, 30,000 pairs; even pairs fit, odd report,
  as there. They stand in for the cycle's corpus, which is not generated.
- **RAR-M99's and RAR-S151's games are not read:** the port plays one side of
  every one, and such games favour the evaluation that played them (RAR-E74).
- **The evaluations,** each as its engine's `evaluate` returns it:
  - the port, at `f501178` (its engine inputs are `1b2b8bf`'s);
  - 2.8.0's, at `23b60bc`: Phase C's evaluation with Phase D's repairs;
  - 2.5.0's, at `855a092`: Phase C's start.
  Play orders them: the port over 2.8.0's by +79.0 ± 10.8 Elo at equal nodes
  (RAR-O14) and +79.4 ± 10.3 on the clock (RAR-E77); Phase C closed 82.5 ± 25.2
  of the evaluation deficit at equal nodes (RAR-O05, RAR-O07), and 2.6.0 over
  2.5.0 was +153.4 ± 10.7 with the search frozen (RAR-M76).
- **Instrument:** `local/analysis/artifacts/e91-objective-2026-12-20/` (ignored):
  `rows.py` `D0E3B526…32DAD5`; `instrument.py` `AC75AB6B…CBB7E5` on a throwaway
  worktree of `f501178`, whose evaluation writes out what each of its 13
  families adds to each half, and RAR-E81's king inputs; `dump_eval.rs`
  `B2B32510…F0F666` in throwaway worktrees of the two tags; `read.py`
  `DA5F98B9…593E1C`.

## The three reads

A link gives the expected result as `sigmoid(slope × score / 400)`: one K;
`k0 + k1 × (1 − phase / 128)`; or one K for each of four bands of non-pawn
material (45 pawns or more, 25 to 44, 10 to 24, under 10). The phase and the
band are the position's material, the same for every evaluation. A gain is one
loss under another in percent of the other; its standard error is the ratio
estimator's over clusters.

1. **The order.** Each evaluation gets the link's own parameters, fitted on the
   fit half; the losses are read on the report half: on the field, on the
   games outside the comparison, and on the port's own games.
2. **What the link makes a fit do.** The port's value is written as its 13
   families' two halves and the tempo. On the own games' fit half, the link
   held at what it fits with the seeds, two fits: (a) one scale a half; (b) 26
   scales, one a family and half. The fitted vectors are then read against the
   seeds on the field's report half, the link fitted again for each. Rows on
   the full path and the lazy exit; specialised endings hold no family.
3. **The joint fit's candidate.** RAR-E81's king danger refitted on the own
   games' fit half (its control: 18 weights, the constant and the endgame
   slope) against the port's own, on the field's full-path report rows, a slope
   and a side-to-move term linear in the phase fitted for each.

**Inside the run:** the port without its threats and passed pawns must read
under the port by 4 standard errors, under every link on every cohort, or the
run is void. The played score (the search's growth and damping) is read beside
the raw one and decides nothing.

**Wires, read before this registration, no loss on real results shown:**
- the value is rebuilt exactly from the halves, the phase and the scale on
  every full-path row of both corpora, and the halves from the 26 family terms;
  the lazy value and the search units exactly;
- the phase computed from the position equals the engine's on every row;
- the families' model at the seeds is within 1.7 of the played value, the
  truncations;
- RAR-E81's control on its report rows reads RAR-E81's loss, 0.527652 on
  437,748 rows, so the king inputs are its inputs;
- on made-up results drawn from scales 0.8 and 1.3, read (a) returns 0.801 and
  1.294 and read (b) every scale within 1.8 of its standard errors.
  *A criterion corrected before the registration:* this wire first asked every
  one of the 26 scales within 0.03, which three cannot meet: the queens' and
  the space term's endgame halves and the initiative's middlegame half are
  almost or wholly empty. It now asks each within 4 of its own standard errors.

## The rules, frozen

1. **Order.** A link is *admissible* when, on the field's report rows, the port
   leads 2.8.0's and 2.8.0's leads 2.5.0's, each by 2 standard errors or more;
   in no material band the weaker of a pair leads by 2 or more; and on the
   games outside the comparison neither pair is inverted by 2 or more.
2. **Fit.** A link *passes* when its 26 fitted scales do not predict the
   field's report rows worse than the seeds by 2 standard errors or more, read
   under the same link.
3. **Choice.** Among links admissible and passing, in the order one K, K
   linear in the phase, K by material class: the first, unless the next lowers
   the *seeds'* loss on the own games' report rows by 0.10% at 4 standard
   errors or more; then the next, by the same test. *Why 0.10%:* RAR-E81's and
   RAR-E72's line, about the least static gain that has paid in games. A misfit
   of that size left in the objective is as large as what the fit is asked to
   find, and the weights would move to close it.
4. **None admissible and passing:** cycle 1 runs on the link that fails fewest
   conditions of rules 1 and 2, K linear in the phase on a tie, and its record
   says the direction ran it and not the test.
5. **King danger** joins cycle 1 as a candidate arm only if read 3 gains 0.10%
   at 4 standard errors or more on the field and is above zero on the games
   outside the comparison. Otherwise it stays frozen in the cycle, E.9.5's by
   games, and E.9.2's trace need not carry its derivative.
6. Read 2(a)'s scales, the bands of reads 2 and 3, the order on the port's own
   games and the played score are reported and decide nothing.

**Uses:** E.9.2 builds the chosen link; E.9.3 fits its parameters on its own
corpus with the seeds, holds them, and reads rule 2 again on its fitted vector
over these field rows before any game.

**Stop rule:** one run. No link, evaluation, cohort, filter or line is added
after a loss is seen. A defect of the script is fixed, recorded, and the whole
run repeated.

## PRE-REGISTERED PREDICTION (frozen 2026-12-20)

| Reading | Prediction, 80% band |
|---|---|
| Field, the port over 2.8.0's: one K | +1.5% [+0.5, +3.0] |
| Field, the port over 2.8.0's: K linear, K by class | +1.8% [+0.7, +3.2] |
| Field, 2.8.0's over 2.5.0's, each link | +0.8% [+0.2, +2.0] |
| Field, 45 pawns or more, the port over 2.8.0's: one K | −0.2% [−1.0, +0.8] |
| The same under K linear and K by class | +0.5% [−0.3, +1.5] |
| A link is admissible: one K; K linear; K by class | 0.45; 0.65; 0.65 |
| The port's K with 45 pawns or more over its one K, on the field | 0.70 [0.55, 0.85] |
| The port's K under 10 pawns over its one K | 1.30 [1.10, 1.60] |
| The seeds on own games, K linear over one K | +0.6% [+0.2, +1.5] |
| The seeds on own games, K by class over K linear | +0.03% [0.00, +0.12] |
| Read 2(a) under one K: the middlegame half; the endgame half | ×0.80 [0.65, 0.95]; ×1.20 [1.05, 1.45] |
| Read 2(a) under K linear and under K by class, both halves | within [0.93, 1.07] |
| Read 2(b) on the field: one K; K linear; K by class | +0.3% [0.0, +0.9]; +0.05% [−0.10, +0.25]; the same |
| A link passes rule 2: one K; K linear; K by class | 0.90; 0.75; 0.75 |
| Rule 3 chooses K linear; K by class; one K; rule 4 instead | 0.55; 0.20; 0.10; 0.15 |
| Read 3 on the field; king danger joins | +0.08% [−0.05, +0.25]; 0.30 |
| The control inside the run holds | 0.97 |

- *Basis:* RAR-E74 read the donors 1.8% ahead on the old kernel's games and
  level with heavy material; RAR-E75's slopes; the field holds several engines
  on Stockfish's classical evaluation, which favours the port there; a half's
  scale is nearly what a slope by phase is, so a link by phase leaves it alone.
- *Most likely failure:* the order holds overall and one heavy-material band
  stays inverted on the field under every link, as on Rarog's own games in
  RAR-E74, so that rule 4 and not rule 3 names the link.
- *Expected Elo:* none. Held-out loss is not Elo.

## RESULT — read 2026-12-20: no link is admissible, the tie rule names K linear in the phase, and king danger joins as a candidate arm

Run from the registration commit `60ac2f9` with `read.py` at its registered
hash, exit 0, one run (`result.json` `E643C792…528F54`, `result.log`
`A9269059…AF63C4`).

**The control inside the run holds:** the port leads its damaged self by 3.6%
to 4.3% under every link on every cohort, 36 standard errors or more.

### Read 1: the order

On the field's 684,443 report rows, the gain in percent of the weaker
evaluation's loss:

| Link | The port over 2.8.0's | 45 pawns or more | 25 to 44 | 10 to 24 | Under 10 | 2.8.0's over 2.5.0's |
|---|---:|---:|---:|---:|---:|---:|
| One K | +1.174 ± 0.265 | +3.846 ± 0.231 | +0.165 ± 0.176 | +2.222 ± 0.127 | **−5.260 ± 1.952** | +1.946 ± 0.058 |
| K linear in the phase | +1.387 ± 0.292 | +4.010 ± 0.198 | +0.330 ± 0.167 | +2.799 ± 0.130 | **−5.712 ± 2.202** | +1.709 ± 0.055 |
| K by material class | +1.498 ± 0.239 | +4.015 ± 0.204 | +0.340 ± 0.159 | +2.941 ± 0.142 | **−5.202 ± 1.746** | +1.698 ± 0.055 |

2.8.0's leads 2.5.0's in every band under every link (+0.36% to +3.86%). On
the games outside the comparison (255,751 report rows) the port against
2.8.0's reads −0.461 ± 0.460, −0.210 ± 0.505 and −0.037 ± 0.350, not inverted
and not ahead, and 2.8.0's leads 2.5.0's by +1.54% to +1.76%.

**Rule 1: no link is admissible.** Each orders the three evaluations on all
rows and is not inverted on the outside games, and each fails the same one
condition: under 10 pawns of piece material 2.8.0's evaluation leads the port
by 2.7, 2.6 and 3.0 standard errors.

*On the port's own games* (478,815 report rows, deciding nothing) the port
leads 2.8.0's by +2.02%, +2.59% and +2.50%, and by +8.9% to +9.4% under 10
pawns. From 25 to 44 pawns 2.8.0's leads under every link (−1.914 ± 0.175,
−1.441 ± 0.146, −1.335 ± 0.130), and with 45 or more under one K alone
(−0.591 ± 0.184, against +0.518 ± 0.124 and +0.540 ± 0.125).

*The port's slope.* By band over its one K: 0.72, 0.83, 1.13 and 1.24 on its
own games, from heavy material to light; 0.87, 0.90, 1.22 and 0.90 on the
field. As a line on its own games it is 1.268 at the middlegame end and 2.495
at the endgame end; on the field 1.489 and 2.066. 2.8.0's is flat on the
port's games (1.843 and 1.870).

*The seeds under a richer link,* rule 3's quantity, on the own games' report
rows: K linear in the phase over one K **+0.583% ± 0.032**; K by material
class over K linear +0.016% ± 0.013. On the field +0.248% ± 0.040 and
+0.152% ± 0.064.

### Read 2: what the link makes a fit do

Fitted on 455,166 rows of the port's own games; read on 455,932 of them and on
650,228 field rows.

| Link | (a) middlegame half | (a) endgame half | (a) on own games | (b) 26 scales on own games | (b) on the field, same link | (b) outside the comparison |
|---|---:|---:|---:|---:|---:|---:|
| One K | ×0.643 | ×1.159 | +0.680 ± 0.033 | +0.954 ± 0.039 | +0.866 ± 0.051 | +1.001 ± 0.085 |
| K linear in the phase | ×0.884 | ×1.033 | +0.053 ± 0.009 | +0.424 ± 0.024 | +0.384 ± 0.037 | +0.361 ± 0.061 |
| K by material class | ×0.876 | ×1.037 | +0.061 ± 0.009 | +0.394 ± 0.024 | +0.291 ± 0.035 | +0.287 ± 0.058 |

**Rule 2: every link passes.** No fitted vector predicts the field worse than
the seeds; each predicts it better.

Under K linear in the phase the 26 scales are, in the middlegame half:
material 0.80, pawns 1.84, knights 1.37, bishops 0.63, rooks 1.51, mobility
1.53, king 0.70, threats 0.67, passed pawns 1.18, space 2.23; in the endgame
half: material 1.10, imbalance 1.09, pawns 0.95, knights 0.78, mobility 0.81,
threats 0.87, passed pawns 0.89, initiative 1.36. The rest are within 0.1 of
1, loosely held (the queens' middlegame half, 1.15 ± 0.19) or not pinned down
at all (the queens' and the space term's endgame halves, the initiative's
middlegame half). Read by K by material class on the field, one
K's vector gains +0.257% ± 0.038 and K linear's +0.310% ± 0.038.

### Rules 3 and 4: the link

No link is both admissible and passing, so rule 4 applies. Each fails one
condition of rule 1 and none of rule 2, a tie, so **cycle 1 fits under K linear
in the phase, and the direction runs it, not the test.** Rule 3's own test,
had it applied, names the same link: K linear lowers the seeds' loss on the
own games by 0.583% at 18 standard errors, and K by material class adds
0.016% to that.

### Read 3 and rule 5: king danger

RAR-E81's refitted king danger over the port's own, on the field's 602,727
full-path report rows: **+0.404% ± 0.038**, 10.6 standard errors; by band
+0.406 ± 0.088, +0.839 ± 0.088, +0.107 ± 0.021 and +0.055 ± 0.017 from heavy
material to light; on the games outside the comparison +0.373% ± 0.063.
**King danger joins cycle 1 as a candidate arm, and E.9.2's trace carries its
derivative.** The gain on games it was not fitted on equals the gain on its own
(0.380%, RAR-E81).

### Reported, deciding nothing

*The played score* over the raw one: +0.335% ± 0.090, +0.764% ± 0.079 and
+0.680% ± 0.046 on the field, nearly all of it under 25 pawns (+3.7% to +4.1%
under 10): the fifty-move damping, which the evaluation does not hold. With 45
pawns or more it reads −0.551% ± 0.037 under one K and within 0.03% of level
under the other two: the search's growth with the material is a tilt one K
reads as error.

### After the read, not registered, deciding nothing

Where the inversion under 10 pawns sits (`posthoc.py` `CE1B29DC…4FF9E4`,
`posthoc.log` `43C5BA0E…CD07D1`). Of that band's 113,267 report rows, 26,132
are in a specialised ending, where the port returns a known result's value.
On those 2.8.0's leads by 47% to 63% of the loss, and the port's worst 1% of
the band's rows hold 14% to 18% of its loss there. On the band's other 87,135
rows the port leads by +2.9% to +5.6%.

With the links fitted and read only on rows the fit can move (the full path
and the lazy exit), the port leads 2.8.0's on the field by +2.40%, +2.92% and
+3.00%, and in every band but 25 to 44 pawns, which is level (−0.093 ± 0.188,
+0.176 ± 0.176, +0.340 ± 0.159); 2.8.0's leads 2.5.0's in every band. On the
outside games the port then leads by +1.09% to +1.88%, with the band from 25 to
44 behind (−1.014 ± 0.281, −0.758 ± 0.262, −0.506 ± 0.239).

This is an explanation read after the fact, so a hypothesis: the rows the fit
cannot move decide the one failed condition. E.9.2's check 3 reads K and the
loss with and without them, registered, on the cycle's corpus.

### What the read says

- *The link changes what a fit is pushed to do, not the order.* All three
  order the evaluations alike. Under one K a fit shrinks the middlegame half
  to 0.64 and grows the endgame half to 1.16; under a link by phase to 0.88
  and 1.03, a pull worth 0.05% of the loss, under the line.
- *K by material class buys nothing over K linear* on the port's games.
- *Results put the port's weights far from where games put them,* under every
  link: king safety and threats near 0.7 in the middlegame, pawns near 1.8,
  rooks and mobility near 1.5, space past 2. The vector predicts other engines' games
  as well as the port's own, so the bias of own games does not explain it.
- *The king danger's refit holds on the field* as well as on its own corpus.

### What it does not show

- Nothing here is Elo. A function that predicted results better lost 104.5
  Elo in RAR-E19, and Basilisk's first two fits of this port lost (a prior).
  Whether the far vector plays better is the cycle's gate's.
- The own games are RAR-S149's at `3+0.03` with perturbed search constants,
  not the cycle's corpus at 8,000 nodes a move.
- The 26 scales stand in for the fit of the port's weights; E.9.3 reads rule
  2 again on its own vector.
- From 25 to 44 pawns results do not rank the port above 2.8.0's: level on
  the field, behind on the outside games and on the port's own.

### For E.9.2 and E.9.3, each item marked

- *Tested here:* the link is K linear in the phase, fitted on the cycle's
  corpus with the seeds and then held (rule 4; rule 3's test agrees).
- *Tested here:* the refitted king danger gains on the field, so the trace
  carries king danger's derivative and cycle 1 has a joint arm to register.
  The imbalance, the initiative and the scale factors were not read and stay
  frozen in cycle 1.
- *Read after the fact, untested:* specialised-ending rows out of the K fit
  and the loss.
- *Untested for play:* how far the fit may move the weights. The static
  optimum is far from the seeds, and only a gate prices the distance.

## PREDICTION CALIBRATION

| Reading | Predicted, 80% band | Read | |
|---|---|---:|---|
| Field, the port over 2.8.0's: one K | +1.5% [+0.5, +3.0] | +1.174% | inside |
| The same: K linear, K by class | +1.8% [+0.7, +3.2] | +1.387%, +1.498% | inside |
| Field, 2.8.0's over 2.5.0's | +0.8% [+0.2, +2.0] | +1.70% to +1.95% | inside, near the top |
| Field, 45 pawns or more: one K | −0.2% [−1.0, +0.8] | +3.846% | **outside, above** |
| The same under K linear and K by class | +0.5% [−0.3, +1.5] | +4.010%, +4.015% | **outside, above** |
| A link is admissible | 0.45; 0.65; 0.65 | none | |
| The port's K with 45 pawns or more over its one K, field | 0.70 [0.55, 0.85] | 0.87 | **outside, above** |
| The port's K under 10 pawns over its one K, field | 1.30 [1.10, 1.60] | 0.90 | **outside, below** |
| The seeds on own games, K linear over one K | +0.6% [+0.2, +1.5] | +0.583% | inside |
| The seeds on own games, K by class over K linear | +0.03% [0.00, +0.12] | +0.016% | inside |
| Read 2(a), one K: middlegame; endgame | ×0.80 [0.65, 0.95]; ×1.20 [1.05, 1.45] | ×0.643; ×1.159 | **the first just outside**; inside |
| Read 2(a), K linear and K by class | within [0.93, 1.07] | ×0.884, ×0.876; ×1.033, ×1.037 | **the middlegame half outside** |
| Read 2(b) on the field: one K | +0.3% [0.0, +0.9] | +0.866% | inside, at the top |
| Read 2(b) on the field: K linear; K by class | +0.05% [−0.10, +0.25] | +0.384%; +0.291% | **outside, above** |
| A link passes rule 2 | 0.90; 0.75; 0.75 | all three | |
| Rule 3 names K linear; K by class; one K; rule 4 instead | 0.55; 0.20; 0.10; 0.15 | rule 4, naming K linear | |
| Read 3 on the field; king danger joins | +0.08% [−0.05, +0.25]; 0.30 | +0.404%; yes | **outside, above** |
| The control holds | 0.97 | yes | |

Of fourteen banded readings six held whole, two in part and six missed. The
misses share one cause: the field was expected to look like Rarog's own games
in RAR-E74, where results favoured the evaluation that played them.

- *Mechanism:* the band named as the likeliest to fail was the heavy one, and
  the one that failed was the light one. With heavy material the field ranks
  the port +3.8% to +4.0% ahead; RAR-E74's inversion there was the bias of own
  games, which shows again here on the port's own games.
- *Instrument:* the port's K under 10 pawns reads low on the field because the
  link was fitted over specialised-ending rows too; read after the fact
  without them it is 1.36 times the one K.
- *Magnitude:* a slope by phase was taken for a half's scale; the middlegame
  half still moves to 0.88 under it.
- *Confidence:* the fitted scales and the refitted king danger were given
  little chance of holding on other engines' games, from RAR-E73's warning.
  Both hold in full. The static signal is real on the field; whether it is
  strength is unread.

**Retry trigger:** none for the link. The band from 25 to 44 pawns is read
again in E.9.3's static screens, on the cycle's corpus.

**Artifacts:** `local/analysis/artifacts/e91-objective-2026-12-20/`
(ignored): the scripts above, `worktree.patch` `F0C78916…101CC8` (the
instrument's diff), `wires.log`, the rows and the dumps. The three throwaway
worktrees were removed the same day.
