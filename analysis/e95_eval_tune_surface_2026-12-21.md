# E.9.5 — Which of the evaluation's constants does a tune by games take, and does its sweep open it?

Written 2026-12-21, after RAR-E84 and RAR-E85, zero games. PLAN owns the
leaf's state; this is its card.

## Decision needed

Whether E.9.5's tune is prepared, on which coordinates, and what must exist
in the engine before its zero-game sweep can be read.

## Known evidence

- **A static fit does not reach play.** RAR-E84: the port's weights fitted on
  640,000 of its own games lost at every length, the shortest step by
  10.8 ± 7.2 Elo, while held-out loss improved. The weights are Stockfish
  11's, set by games in Stockfish's search; a fit by games is the method
  that made them. Fact, at `3+0.03`.
- **The search was fitted to this evaluation, not the reverse.** E.17's tune
  of 159 search constants read +29.3 ± 4.9 (RAR-S150). No step has tuned an
  evaluation constant under the port's search. Fact.
- **The common scale is flat.** RAR-O15: the evaluation's size into the
  search reads level from 861 to 1448 of 1024. A tune must not spend itself
  on that direction. Fact, at 100,000 nodes a move on the oracle.
- **The lazy exit's threshold read curved**, best at 1.5 times its seed, on
  the compact kernel (RAR-S145's sweep). The port's search sets no threshold
  now, so the evaluation's own `lazy_threshold` is tuned by nobody.
  Fact on another search; a prior here.
- **The static scales of RAR-E83** (king and threats near 0.7, pawns 1.84,
  space 2.2) are a results fit. After RAR-E84 they are no prior for sign.
- **What no fit has read:** the fitting manifest
  (`tools/texel/port_fit_manifest_joint.tsv`) freezes or excludes 82 slots
  beside the endings: ten piece values, the imbalance, the initiative, the
  scale factors, the multipliers, thresholds, divisors, the phase bounds and
  the lazy gate.
- **The tune build cannot carry them yet.** Its evaluation loads weights
  once from `RAROG_EVAL_FILE`; no evaluation weight is a UCI option, and the
  runner perturbs UCI options. Read from `src/eval/classical/params.rs` and
  the tune listing of 2026-12-14.

## Unknowns

- Whether any evaluation constant is misfit under this search by enough to
  pass a `[0,3]` gate. Nothing local measures it.
- Whether the tune can find a gradient among about 58 coordinates in 60,000
  games; RAR-S149 did among 159, on a search far from its fit.

## Hypotheses

- **H1.** Some constants (the king danger's level, the tempo, the lazy gate,
  the halves' balance) sit off their optimum under the port's search, and one
  tune collects a few Elo.
- **H2.** Stockfish's values are near enough that the tune reads quiet at
  its first checkpoint and its gate reads H0.
- **H3.** The gain a tune finds is the search's margins seen from the other
  side, which E.10 would collect anyway.

## Interaction map

- A family's scale multiplies both halves where the family is added
  (`at_scale`, `src/eval/classical/mod.rs`). All thirteen together are the
  common scale, RAR-O15's flat direction. **The material scale is therefore
  held at 1024**, and the other families move against it.
- The initiative's scale repeats its nine terms moved together, and the
  space divisor is the space scale's reciprocal. One of each pair stays.
- The pawn and material tables cache values computed from the weights. An
  option that changes a weight must clear both, on every thread.
- The lazy gate chooses a path and its cost: a higher threshold evaluates
  more positions in full. The tune plays on the clock, which prices it.
- Every static evaluation meets the search's 65 margins. E.10 refits them
  after this leaf, so this tune holds them (PLAN rule 2).

## The surface proposed

Seeds under 8 are out, as in RAR-S149: two steps pass a quarter of them.
The count is settled at registration against the tune binary's listing.

| Group | Coordinates | Count |
|---|---|---:|
| King danger | the four attack weights, the four safe checks, `danger_weak_ring`, `danger_unsafe_checks`, `danger_blockers`, `danger_king_attacks`, `danger_no_queen`, `danger_knight_defender`, `danger_constant`, `danger_threshold`, the two map divisors | 18 |
| Initiative | the eight complexity terms, `initiative_mg_offset` | 9 |
| Scale factors | `opposite_bishops_scale`, `scale_base`, `pawnless_scale[1]` | 3 |
| Gates and bounds | `tempo`, `lazy_threshold`, `space_threshold`, `midgame_limit`, `endgame_limit` | 5 |
| Multipliers | `pawn_connected_support`, `passed_weight_offset`, `passed_their_king_mul` | 3 |
| Piece values | knight, bishop, rook and queen, both halves; the pawn is the unit | 8 |
| Family scales | imbalance, pawns, knights, bishops, rooks, queens, mobility, king, threats, passed pawns, space | 11 |
| The endgame half | one scale on the endgame half at the taper, new, identity at 1024 | 1 |

About 58. If E.9.4 lands a cell, a scale for each landed family joins.
Ranges are half to twice the seed and the step a sixteenth of the range, at
least 1, as in RAR-S149; a scale's range is 512 to 2048.

## Cheapest discriminating tests

1. **The wire read:** `bench 13` at each seed plus and minus its
   perturbation, a fresh process each. A coordinate that does not move the
   bench leaves the surface.
2. **Rule 8's sweep** on five coordinates, one a mechanism: the king's
   scale, the mobility scale, `tempo`, `lazy_threshold` and the endgame
   half's scale, at 0.5, 0.75, 1, 1.5 and 2 times the seed, `bench 13` and
   WAC at 100,000 nodes, the floor read first. Flat or monotone on all five
   closes the leaf `NO_CHANGE`.
3. **The explosion read** at each sweep point, as before any tune.

Both need the options below. They decide liveness and disasters and whether
the tune opens; they do not say it gains (E.17.1's lesson).

## Prospective prediction

Frozen with the sweep's registration. As of this card: at least one of the
five curved, 0.8; the tune, if run, reads +4 Elo over the seeds with an 80%
band of 0 to +10 and passes its gate with 0.45.

## Falsifiers and stop conditions

- The sweep flat or monotone on all five: `NO_CHANGE`, and the scales leave
  the code (maintainer direction 2026-12-04).
- The tune quiet at 2,000 iterations with its gate at H0: `NO_CHANGE`, no
  second tune on this surface.

## Decision

`MORE_RESEARCH` until the options exist and the sweep is read. **The agent's
recommendation:** prepare the tune. After RAR-E84 it is the only route left
in E.9 by which the evaluation's own values can gain, and its cost is one
night of the maintainer's host. I would not expect more than a few Elo.

## Implementation handoff

For the options only; the tune's registration follows the sweep.

- **Goal:** in the `tune` build, one UCI spin for each coordinate above, so
  that the runner can perturb it. Nothing in a production build changes:
  the instructions are identical and `bench 13` is 1,951,663.
- **Names:** `Ev` and the weight's name in capitals without underscores, the
  index appended where the weight has more than one entry: `EvTempo`,
  `EvLazyThreshold`, `EvFamilyScale8`, `EvComplexity0`. Default the seed,
  bounds half and twice it; a negative or zero seed is named and left out.
- **The endgame half's scale:** a tune coordinate beside `family_scale`,
  applied to the endgame half at the taper, identity at 1024 and folded away
  in production as `at_scale` is.
- **Invariants:** setting an option updates every thread's weights, rebuilds
  the square tables and clears the pawn and material tables; a test sets
  each option and requires the evaluation of a fixed set of positions to
  move, and to return when the option is set back.
- **Not in scope:** any weight's value, the search's options, the texel
  build, the specialised endings and the conversion to search units.
