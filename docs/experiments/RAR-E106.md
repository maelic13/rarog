# RAR-E106 — A combiner over the evaluation's own term groups, 8 wide at 0.48: an SPRT against the base, then a read at equal nodes — H0 at game 6,664, −9.1 ± 4.6 Elo; +5.9 ± 2.9 over 20,000 games at equal nodes (2026-12-27)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-26 by the agent (PLAN E2.2.3), on
  the maintainer's word of the same day that a combiner which passes
  RAR-E105's read is built and gated, the leaf's last test. Nothing of the
  candidate is written into the engine, compiled or run before this
  registration. The runs are the agent's on that word; the maintainer may
  stop and resume them.
- **Why:** both of RAR-E105's rules hold. Read without games, the
  evaluation's term groups weighed by context in one hidden layer say more
  about the result than added, on top of the searched score: +0.232 ±
  0.009% of loss over the table of material pairs on 356,173 games held
  out, and at `3+0.03` +0.110 ± 0.012% at a multiple of 0.445.
- **Candidate.**
  - *Inputs,* RAR-E105's 39, taken where the evaluation computes them: the
    two halves, White less Black, of material and placement, the imbalance,
    the pawns, the king's shelter, mobility, the pieces, the threats, the
    passed pawns and space, and of the kings' penalties; each king's danger
    index; each side's counts of the five kinds; the scale factor with
    either side ahead; the phase; the initiative's complexity; the side to
    move.
  - *One hidden layer of 8 units* and one output. The value is the output
    for the position less the output for the position with the colours
    exchanged, times the multiple, rounded to a unit and added to White's
    value of the whole evaluation after its halves are mixed and scaled.
    Nothing where the engine plays a specialised ending or takes the lazy
    exit.
  - *Why 8 wide and not the 32 RAR-E105 read:* the cost. Timed alone, both
    colours' passes together take 36 ns at 8 units, 55 at 16 and 100 at
    32 (`cost/` in RAR-E105's folder, the gate build's instruction set).
    The whole evaluation runs at 44.0% of the bench's nodes (857,835 of
    1,951,663, counted by a `diag` build), and the engine spends about 401
    ns a node in games (2.494M nodes a second in RAR-E104's). That is
    about 4%, 6% and 11% of the engine's speed.
  - *The 8 wide combiner is RAR-E105's fit at that width,* its first
    start, the better of its two on the held tenth, fitted again alone by
    the same command (`model8/`, `fit8.log`, `dose8.log`). Read by that
    record's two rules before this registration: over the table on the
    games held out **+0.168 ± 0.007%**, 25.2 errors; at `3+0.03` beside
    the table a multiple of 0.495 ± 0.020 and +0.077 ± 0.009%, 8.5 errors.
    Both hold.
  - *The multiple:* the engine that stands has no table, so the multiple
    is read without one (`dose_alone.py`, `dose8-alone.log`): **0.481 ±
    0.020**, taken as **0.48**, where the combiner gains +0.076 ± 0.009%
    over the score on the third of the games held out. The whole of it
    reads worse than none there.
  - *What it does:* at 0.48 its value is about 11 units in mean size where
    it plays and over 24 on a tenth of the positions, a pawn being 128 in
    the middlegame and 213 in the endgame.
  - *In the engine:* constant weights in a module of its own, in single
    precision, the hidden unit a rational function within 4.2e-7 of the
    hyperbolic tangent, every sum in a fixed order. The pieces' pass
    returns its parts apart instead of their sum.
- **Baseline:** `rarog-e2base-pext-pgo.exe`, a PGO gate build of the
  branch's engine, `bench 13` 1,951,663, SHA-256 `F3633158…0360519A`.
- **Binary:** a PGO `pext` build by `tools/build_test.py` from a commit of
  the candidate, its hash and bench recorded before the first game.
- Disposition: rejected — played 2026-12-27: H0 after 6,664 games, −9.1 ± 4.6 Elo, no fault, at 7.7% fewer nodes a second; 20,000 games at equal nodes read +5.9 ± 2.9, so the form's own worth is above zero and its cost a node outweighs it; a cheaper form is the maintainer's decision.
- **Kind:** a playing-strength gate. It claims strength, so it takes the
  default bracket.
- **The gate (frozen):** SPRT `[0,3]` nElo, the pinned Colosseum CLI,
  `3+0.03`, one thread, Hash 64, the paired book, no adjudication, no
  tables, capped at **40,000 pairs**,
  `local/tools/results/rar-e106-combiner`, on an idle host. **H1 accepts
  the combiner. H0 rejects it. At the cap it is unresolved** and stays
  out.
- **A read at equal nodes, registered here.** 20,000 games of the same two
  binaries at 160,000 nodes a move, the mean of the base's moves in
  RAR-E104's games, the rest as the gate,
  `local/tools/results/rar-e106-combiner-nodes`. It is played after the
  SPRT has ended and not at all should the SPRT accept.
  - *What it is for:* the SPRT pays the combiner's cost a node. This read
    takes the cost away and says whether what the combiner knows is worth
    strength, which is what the maintainer needs to decide whether a
    cheaper form of it is worth building, or what of it Phase F is told.
  - *Use, frozen:* it accepts nothing. If the runner's interval lies wholly
    above zero, the maintainer is told, with the estimate beside the cost
    in speed the games measured. Otherwise the form is closed.
- **The budget.** By RAR-M10 a true +4 nElo is accepted in about 47,000
  games and the cap's 80,000 are about 14 hours; a loss of the size
  forecast below ends within about an hour. The read at equal nodes is
  about four hours.

## Before the first game, zero games

- **With the multiple at zero the build plays the release's moves:**
  `bench 13` 1,951,663, so gathering the inputs changes no value.
- **The engine plays the fit's combiner.** On RAR-E105's 1,419,131
  positions held out, the candidate's played value less the release's is
  the fit's own arithmetic at 0.48, to within a unit, and nothing where
  the fit says the engine plays a specialised ending or the lazy exit. A
  position with the colours exchanged gets the opposite value.
- `bench 13` of the candidate and PLAN's explosion read.
- **RAR-E103's veto:** the build searches the release's 100,000 kept
  roots to 200,000 nodes; if its own searched score reads the results two
  of its errors or more worse than the release's, no game is played and
  the combiner is rejected.
- The tests pinned to the release's values that the combiner makes fail
  are named and left unedited; they change only with an accepted
  combiner, in a commit of their own.

## What is known against it

- **Its cost.** About 4% of the engine's speed for the hidden layer, more
  for gathering its inputs, and a percent of speed has read about 2 Elo
  at this control three times. The SPRT pays that before anything the
  combiner knows can count.
- RAR-E104's table passed the same two reads, +0.108% of loss on these
  `3+0.03` rows against the combiner's +0.076%, passed the veto by 2.5
  errors, and read level in 39,322 games. RAR-E102's term was chosen the
  same way and lost. RAR-E103's loss after the search did not order the
  known candidates.
- The multiple falls with the depth of the search, so a gain at the
  gate's control need not hold at a longer one.
- The combiner was fitted beside the table, which the engine does not
  have; only its multiple is read without it.
- A hidden layer cannot be listed as a table can: what it says is read
  from its values on positions.

## The four questions

- **Mechanism.** After its search the engine still misjudges positions by
  an amount the results show and its own terms, taken together, predict.
  With the combiner it steers toward the positions that score. Evidence:
  RAR-E105's reads and the check of the link's shape there; against: the
  points above.
- **Interactions.** The lazy exit, the initiative and the scale factor
  read the halves before the combiner and are unchanged. The search's
  margins and the stored static value read the value with the combiner
  in it, at every whole evaluation.
- **Invariants.** A position with the colours exchanged gets the opposite
  value, exactly; the value is a function of the position alone and the
  same on every platform; nothing in a specialised ending or at the lazy
  exit; no allocation and no lock at a node.
- **Falsifier.** The SPRT, and before it the checks above and the veto.

## PRE-REGISTERED PREDICTION (frozen 2026-12-26)

80% bands.

| Reading | Prediction |
|---|---|
| The explosion read finds nothing | 0.85 |
| The veto does not fire | 0.8 |
| The candidate's nodes a second against the base's, in the games | −5% [−8, −3.5] |
| The combiner's true worth at the clock | −8 Elo [−14, −3] |
| The SPRT ends at H1 | 0.03 |
| At H0 | 0.93 |
| At the cap | 0.04 |
| The read at equal nodes | +1 Elo [−2.5, +4.5] |
| Its interval wholly above zero | 0.15 |

- *Basis:* the cost in speed at 2 Elo a percent, and RAR-E104's table,
  whose larger gain in loss at this control was worth nothing measurable
  in games. The agent's forecast is a loss by the cost; the candidate is
  built on the maintainer's word, and the read at equal nodes is where
  the form's own worth shows.
- *Most likely failure:* H0 within 10,000 games, the estimate near the
  cost of the speed.

**Stop rule:** a failed check before the first game, the veto, the SPRT's
bounds or its cap; then the read at equal nodes, once. Nothing is changed
after a game is seen.

## AMENDMENT 1 — 2026-12-26, the candidate as built, before its first game

`local/analysis/artifacts/e2-combiner-2026-12-26/`: the recipe is
`apply_combiner.py` with `model8/`, its result `rar-e106-combiner.patch`.

- **The build:** `rarog-comb-pext-pgo.exe`, `bench 13` 3,057,865, SHA-256
  `A902DB0B…16D21ACC`, a clean tree.
- **With the multiple at zero the bench is the release's,** 1,951,663:
  gathering the inputs changes no value.
- **The engine plays the fit's combiner** (`parity.log`). On RAR-E105's
  1,419,131 positions held out the candidate's played value less the
  release's is the fit's arithmetic at 0.48 on 96.6% and within a unit on
  every one; nothing is added on the 81,739 where the engine takes the
  lazy exit or plays a specialised ending. With the colours exchanged the
  value from the side to move is the same on every one of them. What is
  added is 11.3 units in mean size, over 24 on a tenth, 196 at most.
- **The explosion read: no finding** (`e106-explosion.log`). No position
  is unfinished and none costs over 10 million nodes against the base's
  one. Nodes to depth 12 ×1.007 in total and ×0.975 by geometric mean, to
  depth 16 ×1.021 and ×1.013. The bench's own 40 positions take 57% more
  nodes to depth 13.
- **RAR-E103's veto does not fire** (`e106-veto-read.log`): on that
  record's 100,000 kept roots of 6,662 games, each searched to 200,000
  nodes, the build's own searched score reads the results better than the
  release's, by 0.00140 ± 0.00045 nats a root (0.28% of the loss), 3.1 of
  its errors on the better side. Its move differs from the release's at
  31.6% of the roots; no search failed.
- **Tests that fail, left unedited:** three pinned to the release's values
  (`classical_parity`'s fixture rows and the two pinned-tree tests of the
  search). Every other test passes, in the `texel` and `tune` builds too;
  format, lints and the comment check pass.
- **The commands** (seeds 2026122606 and 2026122607):
  `python tools/colosseum.py sprt tools/test_engines/rarog-comb-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 3057865 --bench-b 1951663 --name-a comb --name-b e2base --max-pairs 40000 --seed 2026122606 --dir local/tools/results/rar-e106-combiner`,
  then
  `python tools/colosseum.py match tools/test_engines/rarog-comb-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 3057865 --bench-b 1951663 --name-a comb --name-b e2base --nodes 160000 --games 20000 --seed 2026122607 --dir local/tools/results/rar-e106-combiner-nodes`;
  the dry run of each passed every check.

The gate, the read at equal nodes and the predictions stand.

## RESULT — 2026-12-27: rejected at the clock; at equal nodes the combiner reads above zero

- **The gate:** the combiner 8 wide at 0.48 (`rarog-comb-pext-pgo.exe`,
  bench 3,057,865) against the release's engine
  (`rarog-e2base-pext-pgo.exe`, bench 1,951,663) at `3+0.03`: **H0 at game
  6,664, Elo −9.1 ± 4.6, nElo −16.4 ± 8.3**, LLR −2.95 in [−2.94, 2.94],
  W/D/L 1,603/3,284/1,777, pentanomial `[57, 896, 1590, 742, 47]`, no
  fault and no time loss. The combiner's side searched 2.297M nodes a
  second against 2.488M (the runner's B/A 1.0834, 7.7% fewer), 147,569
  nodes a move against 159,497, to depth 22.24 against 22.49.
- **The read at equal nodes:** the same two binaries, 20,000 games at
  160,000 nodes a move: **Elo +5.9 ± 2.9, nElo +9.7 ± 4.8**, W/D/L
  5,778/8,781/5,441, pentanomial `[282, 2279, 4616, 2466, 357]`, no fault.
  Each side searched 157,360 nodes a move, the largest report 160,694 and
  160,819, to depth 26.27 and 26.28. Over the engines' own time 2.457M
  nodes a second against 2.651M (B/A 1.0790, 7.3% fewer), the same in each
  fifth of the games.
- **Disposition:** rejected. The candidate lost its gate and stays out.
  The read at equal nodes accepts nothing. Its interval lies wholly above
  zero, so by its frozen use the maintainer is told and this record does
  not close the form. `local/tools/results/rar-e106-combiner`,
  `local/tools/results/rar-e106-combiner-nodes`.

## What the two reads say together

- **What the combiner knows is worth about 6 Elo at this depth, and this
  form of it costs about 15.** The two reads stand 15.0 Elo apart, their
  errors 4.6 and 2.9, for 7.3% to 7.7% of the nodes a second: about 2 Elo
  a percent, the rate read three times before.
- **By that rate a form of it breaks even near 3% of speed** and gains
  only below that.
- **The cost was underestimated.** The hidden layer timed alone, 36 ns at
  whole evaluations, came to about 4% of speed; the games measure nearly
  twice that. Where the rest goes, gathering the inputs, the pieces' pass
  returning its parts or the second scale factor, is not measured here.
- **What the read at equal nodes does not say.** It is one budget, about
  the depth of `3+0.03`. The multiple falls with the depth of the search,
  so the worth at a longer control is expected smaller and is unread.
  Equal nodes is not the clock, and no build of the combiner has gained
  at the clock.
- It is the phase's first candidate for the evaluation that games read
  above zero, and only with its cost taken away.

## Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The explosion read finds nothing | 0.85 | nothing |
| The veto does not fire | 0.8 | it did not; 3.1 errors on the better side |
| The candidate's nodes a second against the base's, in the games | −5% [−8, −3.5] | −7.7% at the gate, −7.3% at equal nodes |
| The combiner's true worth at the clock | −8 Elo [−14, −3] | −9.1 ± 4.6 |
| The SPRT ends at H1 / H0 / the cap | 0.03 / 0.93 / 0.04 | H0 at game 6,664 |
| The read at equal nodes | +1 Elo [−2.5, +4.5] | **+5.9 ± 2.9**, above the band |
| Its interval wholly above zero | 0.15 | it does |

- The forecasts at the clock held: H0 within 10,000 games, the estimate
  near the cost of the speed, and the speed near the band's far end.
- **The read at equal nodes is above its band,** the second forecast
  after RAR-E105's to put the combiner too low. The basis was RAR-E104's
  table, whose larger gain in loss read level in games. Those games were
  at the clock, where the table paid 0.6% to 0.8% of speed, and one
  form's rate between loss and games was taken for another's. No rate
  between loss after the search and Elo is established by either.

## AMENDMENT 2 — 2026-12-27, after the result: where the cost goes, zero games, registered before its builds

- **What it is for.** The maintainer decides whether a cheaper form of the
  combiner is built. That needs two figures the games do not give: how
  much of the 7.5% is the combiner's own arithmetic, and how much of that
  a form computing the same values can save. The rest of the 7.5% is the
  candidate's tree, whose nodes need not cost what the release's do, and
  no cheaper form recovers it.
- **Three builds, each adding zero,** so each searches the release's tree
  (`bench 13` 1,951,663, checked on every file) and differs from the
  release only in its work a node:
  - *whole:* the candidate as played with its multiple at zero;
  - *gather:* the same with the layer left out, the inputs gathered and
    kept;
  - *quick:* the same values to rounding, the sums in four chains instead
    of one and the curve's polynomials in halves, at zero.
- **The read:** `tools/nps.py read --no-regression` of each against the
  release's revision, pools of four PGO builds by `tools/nps_pool.py`, on
  an idle host. The runner's estimate and interval are quoted; its
  verdict decides nothing here.
- **Use, frozen:** it accepts nothing and builds no candidate. The
  maintainer is told the three figures beside the two reads in games. A
  cheaper form's forecast at the clock is the gate's −9.1 Elo plus 2 Elo
  for each percent *quick* saves against *whole*.

| Reading | Prediction, 80% band |
|---|---|
| *whole* against the release | −6.0% [−7.5, −4.0] |
| *gather* against the release | −2.0% [−3.5, −0.8] |
| *quick* against the release | −3.5% [−5.0, −2.0] |
| *quick* is under 3%, where the form breaks even by the two reads | 0.3 |

- *Basis:* the layer timed alone at 36 ns, most of it one chain of 39
  additions and the curve's seven steps, each waiting on the last; the
  games' 7.3% to 7.7%.
- Evidence: `local/analysis/artifacts/e2-combiner-2026-12-26/cost-read/`.

### The read — 2026-12-27

Pools of four PGO builds, each one image and each benching 1,951,663,
against a pool of the release's revision; two cycles of
`tools/nps.py read --no-regression`, the runner's Welch 95%.

| Build, adding zero | Against the release | Prediction |
|---|---|---|
| *whole*, the candidate as played | **−8.70% [−8.89, −8.51]** | −6.0% [−7.5, −4.0], outside |
| *gather*, the inputs alone | **−2.53% [−2.92, −2.15]** | −2.0% [−3.5, −0.8] |
| *quick*, the same values in shorter chains | **−7.83% [−7.89, −7.77]** | −3.5% [−5.0, −2.0], outside |
| *quick* is under 3% | no | 0.3 |

- *whole* is the repeat. Its first read, −8.79% [−9.12, −8.46], had a
  cycle over 1% off in both arms; the runner asked for one repeat, which
  decides.
- The recipes: `apply_combiner.py` at a multiple of 0, then
  `cost_variants.py gather` or `quick`; the quick form agrees with the one
  played to 4.2e-7 on the curve and 5.2e-6 on the sums
  (`build-logs/quick-test.log`).
- **All of the games' 7.5% is the combiner's own work a node.** On the
  release's tree it is 8.7%; nothing is left over for the candidate's
  tree.
- **The layer is 6.2 points of it and gathering the inputs 2.5.**
- **The same values in shorter chains save 0.9 of a point.** By the
  frozen forecast such a form reads −9.1 + 2 × 0.87, about **−7.4 Elo**
  at the clock.
- **The form breaks even near 3% and gathering alone takes 2.5%.** A form
  that gains has to gather for less and run its layer in under about a
  percent. That is another function: weights in integers, a cheaper curve
  or fewer inputs, fitted again, its worth read again at equal nodes.
- **Calibration.** Two of four forecasts missed, both by taking the layer
  timed alone, 36 ns of mostly waiting chains, for the layer in the
  engine. It costs more there, and shortening the chains recovers little.
- **The agent recommends against building a cheaper form now.** What the
  combiner knows read +5.9 ± 2.9 Elo at one depth; a form of the same
  values costs 7.8% and a new one would have to cost a third of that to
  break even, with its worth expected smaller at longer controls. The
  condition that would change this: a line of the hand-written evaluation
  kept beside Phase F's, where an integer form with its own fit is the
  one candidate of the phase with a measured worth.
