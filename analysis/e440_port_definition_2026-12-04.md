# E.4.4.0 — The parity port's definition: which function the port equals, what proves it, and the order it is built in

Research only, 2026-12-04, on `e4-rebuild`. It decides whether E.4.4.1 was
ready for implementation as PLAN stated it on 2026-12-03, and makes it so.
The measurements are RAR-E76; the instruments are in `tools/donor-eval`
(README, *The port's parity table*).

## Decision needed

PLAN marked E.4.4.1, the parity port of `sf_11`'s evaluation,
`READY_FOR_IMPLEMENTATION` on E.4.0's handoff: every value equal to the
bridge's `donor-parity` table on B.0's 10,039 positions. Is that a
sufficient instrument, is the function it names one Rarog's evaluator may
compute, and is every central choice of the port made? If not: the
definition, the instrument and the order that make it ready.

## Known evidence

Fact unless marked as inference. Numbers are RAR-E76's.

1. **B.0's corpus does not prove a port.** Under gcov it runs every
   reachable line of the tag's `evaluate.cpp`, `pawns.cpp` and
   `bitbase.cpp`, and leaves 44 lines of `endgame.cpp` unrun and 139 of its
   371 branches untaken: the drawing rules of KRPKR, KRPKB, KBPKB, KBPPKB,
   KNPK and KBPsK. A port wrong in any of them passes the table PLAN named.
   The table was also only in `local/`, so no test in Git could hold a
   port to it.
2. **`sf_11`'s evaluation reads the halfmove clock.** Its `scale_factor`
   ends `sf = max(0, sf - (rule50_count - 12) / 4)` whenever no specialised
   scaling applied. On B.0's corpus 4,350 of 10,039 values differ between
   the FEN's clock and clock 0. E.4.0's packet said `sf_11` has no
   duplicated damping; that is wrong, and it is corrected there.
3. **Rarog's evaluator may not read the clock.** The search stores a raw
   evaluation in the transposition table, which is keyed without the
   clock, and its wrapper damps by the clock itself. Two tests hold the
   contract (`evaluator_raw_eval_does_not_depend_on_the_halfmove_clock`,
   `a_stored_raw_eval_serves_any_halfmove_clock`), and HISTORY records a
   damping stored with the evaluation as a B.2 defect.
4. **The clock read made the larger part of RAR-O13's tail, not all of
   it.** One variable changed, the clock handed to the donor (the bridge's
   `clock0` feature):

   | Kernel on | `bench 11` | `bench 13` | EBF at 13 | Position 15 | Position 39 |
   |---|---|---|---|---|---|
   | Rarog's evaluation (the head) | | 3,694,298 | 2.324 | 205,051 | 634,883 |
   | `sf_11`'s, the board's clock (RAR-O13's arm) | 3,391,781 | 36,676,948 | 2.381 | 18,751,821 | 14,644,419 |
   | `sf_11`'s at clock 0 | 1,303,042 | 5,009,058 | 2.353 | 783,166 | 644,176 |

   On RAR-O13's 200 game positions at depth 14, against the head:

   | Kernel on | Geometric mean | Above 4x | Above 10x | Largest | Positions visited, summed |
   |---|---|---|---|---|---|
   | `sf_11`'s, the board's clock | 1.217 | 3.0% | 1.5% | 126.9x | 53,427,048 |
   | `sf_11`'s at clock 0 | 1.164 | 2.5% | 1.5% | 27.8x | 36,304,344 |

   The head's sum is 25,735,029, on the 198 positions every arm finished.
   Three decided endings stay above ten times the head's at clock 0: king
   and rook against king at 12.5 times, the same with the clock, and two
   others at 27.8 and 13.6. Bench position 15 stays 3.8 times the head's.

   *Inference:* a value stored at one clock and served at another makes
   the static evaluation of one position disagree with itself along a
   shuffling line, which is where the largest growth was. The intervention
   shows the clock read is a cause; it does not separate that mechanism
   from the donor's damping acting on the tree by itself, and it leaves a
   second cause in decided endings unnamed. That one belongs to the port
   as it does to the bridge, and E.4.4.3 reads it.
5. **The donor is symmetric under colour flip** at clock 0 on all 356,719
   pool positions, so Rarog's symmetry contract holds for the port as it
   stands.
6. **What the search reads from `src/eval`:** `Evaluator::evaluate`, at one
   call site (`raw_eval`) and never in check; `clear_pawn_table` and
   `reallocate_pawn_table`; `set_lazy_margin`, pushed in at every search
   start, a change clearing the table; and
   `eval::endgame::is_draw_verdict`, asked only when the raw evaluation is
   exactly 0. The search's exchange values are its own. Nothing else
   crosses.
7. **The bridge at clock 0 is the port inside the kernel.** Its `bench` is
   therefore the fingerprint a correctly wired port must reproduce,
   provided what item 6 lists beside `evaluate` is unchanged.

## Unknowns

- What the clock-0 function is worth in play. RAR-O13's +74.4 ± 10.6 at
  equal nodes was the clock-reading donor, tail included. The trees say
  the clock-0 function searches deeper for the same nodes (32% fewer
  positions visited at depth 14, summed over the game positions); no
  game says what it scores.
- What grows the kernel's tree in decided endings at clock 0 (item 4).
  E.4.4.3 reads it on the port.
- The port's node cost (E.4.0's unknown, unchanged).
- How many of the donor's constants the fixture pins. Line and branch
  coverage do not count table entries: sixteen KBNK positions cannot touch
  all 64 entries of a corner table. The port's own sensitivity test
  answers it (handoff, E.4.4.1).
- Whether 684/1024, K-matched on values that read the FEN's clock, is the
  right scale at clock 0. It is a seed either way; the sweep reads it.

## Hypotheses

- **H1, the port equals the donor at clock 0.** One damping, the
  kernel's; the contract and its tests stand; the trees are the
  `clock0` bridge's.
- **H2, the port reads the clock as RAR-O13's arm did.** It keeps the one
  function that was played. It breaks a tested contract, needs the
  transposition table to stop serving stored evaluations across clocks
  or to key them by clock, and reproduces a tree ten times the head's on
  `bench 13`. Rejected.
- **H3, the port at clock 0 and the donor's term moved into the kernel's
  wrapper.** Not expressible: the donor applies it to the endgame half
  before the taper, and the wrapper sees one number. A second damping in
  the wrapper would be a new mechanism with its own read, outside a
  parity port.

## Interaction map

- *Producers:* the board; per thread, a pawn table and a material table
  with exact keys, so a value never depends on what was evaluated before.
- *Stored state:* the raw evaluation in the transposition table's 16-bit
  slot, keyed without the clock. The port's largest magnitude is
  `(VALUE_MATE_IN_MAX_PLY - 1) * 684 / 1024` = 21,045 by the tag's cap; the
  pool's largest is 12,539.
- *Consumers:* the wrapper (material weighting, optimism, the clock's
  damping, the correction, the clamp below the tablebase band); the
  kernel's static-evaluation margins and the correction history's update,
  fitted on Rarog's scale (D.7.11); the draw verdict.
- *Duplicated signals after the port:*
  - the clock: the kernel's wrapper only, by H1;
  - the lazy exit: the donor's own (1400 and a sixty-fourth of the
    non-pawn material, in its units) in place of `LazyMargin`'s 475, the
    option keeping its name and becoming the donor's threshold;
  - draws: the donor returns an exact 0 only from a specialised value
    function (drawn KPK, KNNK, the stalemate in KXK). A dead draw that
    its material table scales to nothing, bishop or knight alone,
    evaluates to the tempo, 18 in Rarog's units, so the kernel's verdict
    does not fire there. That is how RAR-O13's arms played; whether to
    restore exact zeros is E.8's question, not the port's;
  - the donor's `Initiative` against the kernel's optimism (E.4.0's
    entry, unchanged).

## Cheapest discriminating tests

Run (RAR-E76): the coverage of B.0's corpus and of a candidate pool; the
clock's effect on values; the clock's effect on the kernel's tree, on the
bench and on the 200 game positions; the donor's symmetry.

Not run, the maintainer's:

1. *The `clock0` bridge against the head at equal nodes,* 2,000 games, as
   RAR-O13 read the clock-reading arm: **RAR-O14, registered 2026-12-04
   with this packet's close.** It says before the port is written whether
   H1 keeps RAR-O13's gain. It changes the decision only if it reads
   under E.0's +25, which the trees make unlikely; but it costs half an
   hour against the sessions the port costs, it is the only game evidence
   for the function the port computes, and it cannot share the host with
   an implementation session. It is therefore read first, and E.4.4.1 is
   held for it unless the maintainer starts the port without it.
2. *Rule 8's unfitted paired run,* the port against the head on the
   clock, after the switch and the cost step. It clears the unit for its
   fit and re-bases the prior. It is E.4.4.4's first read.

## Prospective prediction

Stated before any game of the port or of the `clock0` bridge; each read's
own registration freezes its number.

- At the switch the port's `bench 13` is 5,009,058 and its `bench 11`
  1,303,042. This is an acceptance rule, not a forecast: any other number
  is a defect.
- The `clock0` bridge against the head at equal nodes: +78, 80% band
  [+62, +94], frozen in RAR-O14 with its basis.
- The unfitted port against the head at `3+0.03`: about +60, 80% band
  [+30, +90]. Basis: RAR-O13's +68.8 ± 10.4 on the clock for `sf_16`
  through the bridge and +74.4 at equal nodes for `sf_11`; the clock-0
  tree is smaller than the one that was played; the native cost is
  unknown and could go either way. Most likely failure: a port slower
  than the bridge arm.
- The packet's prior for the fitted and gated unit stays +55 [+30, +80]
  until the paired run re-bases it.

## Falsifiers and stop conditions

- RAR-O14 under +25 at equal nodes: the port is not written and the unit
  returns to the maintainer (the registration's rule).
- Parity not reached on the fixture, the pool or the tree check: the
  unit stops (PLAN, E.4.4).
- A contract test the port cannot pass as written (symmetry, clock
  independence, cache exactness, no allocation): the leaf returns to
  `RESEARCH` with the position that breaks it. The test is not changed.
- At the switch, a `bench` other than the `clock0` bridge's with all
  three parity instruments green: a wiring defect, found before anything
  else is done. It is not a tolerance.
- A constant neither the fixture nor the pool can pin, with no reason it
  is unreachable: a position is written for it through the harness.

## Decision

**E.4.4.1 was not ready on 2026-12-03, and is `READY_FOR_IMPLEMENTATION`
now, on the handoff below, with one read before its first commit**
(RAR-O14: under +25 at equal nodes the port is not written). Three things
changed:

1. *The function.* The port equals `sf_11`'s `Eval::evaluate` at contempt
   0 and halfmove clock 0. This is the one change to the semantics the
   maintainer accepted on 2026-11-24 ("at `eval`'s root"), forced by a
   standing contract; RAR-O13's numbers describe the clock-reading
   function and are a prior for this one.
2. *The instrument.* A tracked fixture of 6,081 positions that runs every
   line and branch a pool of 356,719 does, the pool's own table in
   `local/`, and a check of every evaluation in the bridge's bench tree.
3. *The order.* The port is built beside the present evaluation and held
   to the fixture first (E.4.4.1), then the kernel is switched to it and
   the old evaluation leaves (E.4.4.2, new). The cost step, the tune and
   the gate follow as E.4.4.3 to E.4.4.5, and rule 8's paired run is
   entered before the sweep.

## Implementation handoff

### The function, for both leaves

- `D(position)`: `sf_11`'s `Eval::evaluate` (tag `sf_11`,
  `c3483fa9`; `tools/donor-eval/build_terms.sh` holds the full hash) with contempt 0 and
  `rule50_count() == 0`, from the side to move, in the donor's units, for
  every position not in check. At clock 0 the general scale factor is
  the donor's plus 3: `(0 - 12) / 4` truncates to −3.
- The raw evaluation is `D * 684 / 1024` in 32-bit arithmetic, truncated
  toward zero, as the bridge computes it. 684 is one named constant.
- The clock is never read. Contempt, Chess960's cornered bishop and the
  trace printer are not ported.
- In check the value is not defined by parity. The kernel never asks; a
  tool may, and gets a number without a panic.
- The donor's integer arithmetic is the definition: where it divides, the
  port divides in the same order with the same truncation. Its packed
  `Score` holds two 16-bit halves that no legal position overflows, so a
  pair of 32-bit halves computes the same values.
- Read the tag with `git -C <clone> show sf_11:src/<file>`, never a
  working tree. The code is Rarog's own, in Rarog's structure and names
  (PROCESS, *The independence boundary*); the arithmetic has one form.

### E.4.4.1 The parity port, beside the present evaluation — `I2`

**Goal.** A second evaluation in `src/eval/` that computes `D` and the raw
evaluation. The kernel does not call it and nothing of the present
evaluation changes: the engine plays as before.

**Scope.** The donor's material table (imbalance, phase, the specialised
value functions and the scaling functions with their rules of
selection), its pawn table (pawn scores, passed pawns, attack spans, the
king's shelter and storm cached by king square and castling rights), its
attack maps as they are (the bishop's through queens, the rook's through
queens and own rooks, a pinned piece's cut to the king's line), pieces
and mobility, the king's danger whole, threats, passed pawns, space,
initiative, the scale factor at clock 0, the taper and the tempo, the lazy
exit, and the KPK truth behind the pawn endings. Rarog's generated KPK
table is that truth: both are exact, and `tests/kpk_syzygy.rs` already
holds it to Syzygy.

**Shape, where a choice was open.**
- Units: the donor's inside, every constant a named constant in one
  place with the donor's value, the scale applied once at the end.
- Tables: per thread, inside the evaluator, exact keys, sized by the
  implementer. Value functions and scaling functions are selected by an
  enum, not by a stored function pointer.
- The board is not changed. The piece-square sum is computed from the
  board as today; if it shows in the profile that is E.4.4.3's item.
- The constants can be changed in a `texel` or `tune` build, as today's
  `EvalParams` can, and are folded in a production build.
- Final module paths from the first commit, so the switch deletes files
  and moves none.

**Acceptance, all of it.**
1. *The fixture.* A test in `tests/` reads
   `tests/data/eval-parity-sf11-v1.tsv` and holds every row: `D` equal to
   the row's value, and the raw evaluation equal to `value * 684 / 1024`.
   A failure names the row, its path and its source.
2. *The pool.* The same test, ignored by default, over the table named by
   `RAROG_EVAL_PARITY_POOL`
   (`local/analysis/artifacts/e441-2026-12-04/pool-parity.tsv`, 356,719
   rows): every row equal.
3. *The tree.* The bridge gets a `port-check` feature (a tooling commit):
   its installed evaluation computes both the DLL's value and the port's
   and stops with the FEN at the first difference. `bench 13` and
   `bench 11` of a `sf11,clock0,port-check` build finish with no
   difference and the `clock0` bridge's node counts, and the count of
   evaluations compared is reported.
4. *Every constant pinned.* A test under `texel` changes each named
   constant by +1 and by −1 and requires at least one fixture value to
   move each time. A constant the fixture does not pin gets witnesses
   from the pool: rows are only added, each value comes from the donor's
   table through `write_fixture.py`, never from the port, in a commit of
   its own. A constant no legal position reaches is listed in the test
   with the reason.
5. *The contracts,* on the port: equal to its colour flip on every
   fixture row and on `tests/data/eval-symmetry-v1.tsv`; the same value at
   halfmove clocks 0, 1, 37 and 99 on every fixture row; the same value
   from a fresh evaluator, a warmed one and the rows in reverse order; no
   allocation in an evaluation after the evaluator is made.
6. *Neutral for play:* `bench 13` 3,694,298 / EBF 2.324, and
   `docs/rules/engine.md`'s verification for an evaluation change.

**Local help.** `local/analysis/artifacts/e441-2026-12-04/` has the terms
harness (`terms/sf11_terms.exe <fens> <out.tsv> 0`), which writes for any
position the path, phase, scale factor and every term's two halves, and
its tables for the fixture and the pool (`fixture-terms.tsv`,
`pool-terms.tsv`). A term-by-term comparison while the port is written
is the fastest way to a green fixture; it is a working aid, not a
tracked test. An order that lets each stage be checked against its
columns: material and piece-square sum, imbalance and phase; the pawn
table; attack maps, pieces and mobility; king, threats, passed pawns,
space, initiative; scale factor, taper, tempo and the lazy exit; then
the specialised functions.

**Not in this leaf.** The switch and everything it touches: the old
evaluation, its tests, the tuner, `LazyMargin`, the draw verdict; family
scales; a trace for fitting (E.9.2); any speed work beyond the per-node
rules.

### E.4.4.2 The switch — `I2`

**Goal.** The kernel evaluates with the port. The old evaluation, the
tests of its knowledge and its trace leave. The kernel's search is not
changed.

**Order, each a commit of its kind.**
1. *Tests first.* Every test that asserts the old evaluation's knowledge
   or a budget fitted on it is listed with what it protects. A unit test
   of code that is deleted leaves with that code. A behaviour test (the
   anchors, the endgame suite) is run on the port before the switch
   lands: one that fails is examined against its stated purpose, and its
   budget is widened to hold both evaluations in its own commit with both
   measured numbers, or the failure is recorded as a finding for E.8.
   None is edited in the commit that switches. C.3's two king fixtures
   prove nothing about the port and leave with the code they tested.
2. *The tuner.* `tools/texel-tuner` keeps `--dump-scores` and `--full`,
   which PROCESS's static screens and E.4.4.4's screen use; the commands
   that read the old linear trace leave in a tooling commit before the
   engine commit, and E.9.2 builds the port's trace and what reads it.
   CI's tuner jobs stay green at every commit.
3. *The switch.* `Evaluator::evaluate` returns the port's raw evaluation.
   `LazyMargin` keeps its name and range and becomes the donor's lazy
   threshold in the donor's units, default 1400; the sixty-fourth of the
   non-pawn material stays a constant. `is_draw_verdict` and the code it
   needs stay exactly as they are. **`bench 13` is 5,009,058 / EBF 2.353
   and `bench 11` 1,303,042**, the `clock0` bridge's. The `donor-eval`
   hook stays, so the bridge remains the reference.
4. *The verdict and the deletion.* The draw verdict moves to the port: it
   is true exactly where a specialised value function returned an exact
   draw. The old evaluation and its recognisers are deleted. The bench is
   expected to be the same; if it moves, the positions that changed are
   named in the record before the new fingerprint is entered.
5. *The tune build's surface.* The scale, one scale for each family the
   donor's trace names (1024 is identity, applied to the family's two
   halves where the donor adds them), and `LazyMargin`, loadable under
   `tune` and folded in production: the fingerprint exact, the fixture
   green. E.4.4.4's sweep reads these.

**Acceptance.** Steps 3 and 4's fingerprints; every contract test
unchanged and green (`tests/eval_cache.rs`, `tests/eval_invariants.rs`,
the clock tests, the allocation guard, the search's and the protocol's
suites); E.4.4.1's three parity instruments green on the switched
engine; `docs/rules/engine.md`'s verification. The new fingerprint is
recorded in PLAN's checkpoint and the rule module that names it.

**Not in this leaf.** Any change of a value, any search change, any
speed work, exact zeros for dead draws, a release note: the unit lands
only through its gate.

### What follows, already in PLAN

E.4.4.3 reads the port's cost, profile and tree; the tree's target is
the `clock0` bridge's, 1.164 times the head's at depth 14 and not
RAR-O13's 1.217, and the decided endings that stay above ten times the
head's (item 4) are read there. E.4.4.4 opens with rule 8's
unfitted paired run, then the Syzygy screen, the sweep and the tune.
E.4.4.5 is the gate.

### Adjacent mechanisms not to change

The transposition table's evaluation slot and key, the wrapper and its
seeds, the correction history's update, the time manager, the search's
exchange values, and the board.
