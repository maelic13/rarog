# RAR-E83 — Which objective may fit the port's evaluation: one K, K by phase or K by material class, and whether king danger joins the fit — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.9.1), before any
  loss on real results was computed. Zero games, no engine code, minutes;
  nothing is timed.
- **Kind:** static reads. Evidence layer: held-out loss against game results.
  It is not Elo, accepts nothing and lands nothing.
- Disposition: open — registered 2026-12-20, not yet read.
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
