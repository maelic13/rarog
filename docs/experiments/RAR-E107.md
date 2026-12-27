# RAR-E107 — The combiner in whole numbers, cheaper a node: twelve inputs an evaluation, the material's share added up once a material; a speed read, then an SPRT against the base — stopped unresolved at 7,850 games, +0.0 ± 4.3 Elo (2026-12-27)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-27 by the agent (PLAN E2.2.3), on
  the maintainer's word of the same day: a cheaper form of RAR-E106's
  combiner is designed and reviewed, then built and gated, and accepted
  only on a gain. The runs are the agent's on that word; the maintainer
  may stop and resume them.
- **Why:** RAR-E106's combiner lost at the clock, −9.1 ± 4.6 Elo at 7.7%
  fewer nodes a second, and read +5.9 ± 2.9 over 20,000 games at equal
  nodes. Its cost read: the whole of it 8.70% on the release's tree, its
  inputs gathered alone 2.53%, the same values in shorter chains 7.83%.
  At 2 Elo a percent it breaks even near 3%.
- **Candidate.** The same kind of term, a correction to the whole
  evaluation from one hidden layer of 8 units over the evaluation's own
  terms, fitted on the results of the engine's games beside the searched
  score, in another form:
  - *Whole numbers.* Sums in 32 bits at 2^20 a unit of a hidden unit's
    argument, constant weights, the output rounded to an evaluation unit.
    The same value on every platform.
  - *The two colours' passes folded into one.* An input either turns,
    White's less Black's, or stays. With `A` the turning inputs' weighted
    sum and `B` the staying ones' and the bias, a unit is `g(B + A) − g(B − A)`:
    exchanging the colours negates `A` alone, so the value is the exact
    opposite, and both colours share every product.
  - *The curve* `g(z) = t − t|t|/4`, `t` being `z` held to ±2: a
    parabola's arc each side of zero and flat beyond, within 0.04 of the
    hyperbolic tangent played, without its division.
  - *The material's share once a material.* Each side's counts of the
    five kinds, the imbalance and the phase are 13 of the played form's
    39 inputs and hold the largest shares of its gain. Their part of both
    sums is added up when a material's entry is computed and kept in it.
  - *Twelve inputs an evaluation,* each a value the evaluation has in
    hand. Turning: material and placement, both halves; the endgame
    halves of the pawns, of mobility and of the pieces; the passed pawns,
    both halves; the middlegame half of the kings' penalties; what the
    scale factor takes from the side ahead; the side to move. Staying:
    both kings' danger together and the initiative's complexity. The
    played form's two further scale-factor calls go.
  - Added to White's value of the whole evaluation after its halves are
    mixed and scaled; nothing at the lazy exit or in a specialised ending.
- **The fit:** RAR-E105's procedure unchanged, on the 620,000 self-play
  games at 8,000 nodes beside the searched score and the table of
  material pairs, a tenth of the games held to compare forms; tools and
  logs in `local/analysis/artifacts/e2-combiner-cheap-2026-12-27/`
  (`cheap.py`, `fits/`, `DESIGN.md`).
  - *On that tenth,* in percent of the table's loss: **+0.166**, the
    played combiner +0.166. The played form's inputs with this curve read
    +0.186 with both scale factors and +0.192 with the one in use; 16
    inputs an evaluation +0.176, 8 +0.147, each group's halves added
    +0.130.
  - *At `3+0.03`, without the table:* a multiple of **0.463 ± 0.020**,
    taken as **0.46**, and there +0.085 ± 0.009% over the score on the
    third of the games held from the multiple's fit. The played form:
    0.481 ± 0.020 and +0.076 ± 0.009%.
  - *In whole numbers* at 0.46 it is the fit to within 0.9 of a unit on
    every row, 10.3 units in mean size on the `3+0.03` rows and over 22 on
    a tenth of them. With every input at its bound the largest sum is
    8.2% of what 32 bits hold.
- **What the choices rest on, and what they do not.** The curve, the
  inputs and the absence of a fade were chosen on the held tenth and on
  the `3+0.03` rows, so neither is a held-out read of this form.
  - Twelve inputs is a choice of cost. Sixteen read +0.010 ± 0.009 more
    on the tenth, inside the spread of four fits of one form.
  - A fade of the value to nothing from 640 to 768 units from level was
    fitted and dropped: it skips a fifth of the bench's whole evaluations
    and reads 0.030 ± 0.007 worse on the tenth, and the form played had
    none.
  - RAR-E105's 356,173 games held out have not been read for this fit.
    They were read once for a provisional fit with the fade, +0.126 ±
    0.006, by a tool that has since lost that read. One read of them is
    registered below.
  - No rate between loss after the search and Elo is established
    (RAR-E104, RAR-E106). The read at equal nodes belongs to the played
    form; for this fit it is a prior.
- **Reviewed before this registration** by a reviewer set to attack the
  design. Taken from it: no fade; the speed read's build
  must make the evaluation's value wait for the combiner; the stop at
  2.0% and not 2.5%; this registration before any measured build. It
  found the arithmetic, the colours' symmetry and the fit's tools sound.
- **What exists before this registration:** the fits and their reads
  above; a timing of the layer alone outside the engine (6.5 ns a call
  against the played layer's 35.7, calls not waiting on one another; by
  the reviewer's timing 12.1 against 52.6 where they wait); trial builds
  of the recipe in a throwaway worktree, to see it compile, count the
  vector instructions of its code and run its unit tests, among them one
  bench of the provisional fit with the fade, 2,399,424 nodes, and one
  of a build that adds nothing, the release's 1,951,663. No
  profile-guided build, no timing of the engine and no game.
- **Baseline:** `rarog-e2base-pext-pgo.exe`, RAR-E106's, a PGO gate build
  of the branch's engine, `bench 13` 1,951,663, SHA-256
  `F3633158…0360519A`.
- **Binary:** a PGO `pext` build by `tools/build_test.py` from a commit of
  the candidate, its hash and bench recorded before the first game.
- Disposition: inconclusive — stopped by the maintainer before a bound (2026-12-27): Elo +0.0 ± 4.3 over 7,850 games at `3+0.03`, at 2.0% fewer nodes a second; the combiner stays out.
- **Kind:** a playing-strength gate. It claims strength, so it takes the
  default bracket.

## Before the first game, zero games

1. **The speed read.** A build that computes the combiner at every whole
   evaluation and masks its value to nothing before adding it, so the
   evaluation's value waits for it: `bench 13` must be the release's
   1,951,663. Four PGO builds of it by `tools/nps_pool.py` against
   RAR-E106's pool of the release's revision, by `tools/nps.py read
   --no-regression`; a read that asks for a repeat is repeated once and
   the repeat decides.
   **If its estimate is 2.0% slower or more, no game is played.** The
   form may then go back to design once, by an amendment written before
   any new build, or it is closed.
2. **The games held out, once:** this fit over the table on RAR-E105's
   356,173 games. It decides nothing; it says whether the choices above
   were fitted to their rows.
3. **The engine plays the fit's whole numbers.** On RAR-E105's 1,419,131
   positions held out, the candidate's played value less the release's is
   the fit's arithmetic to within a unit (the trace the fit reads does
   not truncate where the evaluation does), nothing where the engine
   takes the lazy exit or plays a specialised ending, and the opposite
   value with the colours exchanged on every one.
4. `bench 13` of the candidate, PLAN's explosion read, and the tests: the
   module's own, the suite, the `texel` and `tune` builds, format, lints
   and the comment check. The tests pinned to the release's values that
   the combiner makes fail are named and left unedited; they change only
   with an accepted combiner, in a commit of their own.
5. **RAR-E103's veto,** as for RAR-E106: the build searches the
   release's 100,000 kept roots to 200,000 nodes; if its own searched
   score reads the results two of its errors or more worse than the
   release's, no game is played and the form is rejected.

## The gate (frozen)

SPRT `[0,3]` nElo, the pinned Colosseum CLI, `3+0.03`, one thread, Hash
64, the paired book, no adjudication, no tables, capped at **40,000
pairs**, `local/tools/results/rar-e107-combiner`, on an idle host. **H1
accepts the combiner. H0 rejects it. At the cap it is unresolved** and
stays out.

- **No read at equal nodes is registered.** Four hours would give ± 2.9
  Elo, which accepts nothing and feeds no decision the gate does not.
- **The budget.** By RAR-M10 a true +4 nElo is accepted in about 47,000
  games, eight hours; the cap's 80,000 are about 14.
- **Should H1 come,** the candidate enters the tree by its own commits,
  the pinned tests and the fingerprint with it, and the maintainer
  considers a tune of the constants it touches and of those still at
  the donor's values. That is no part of this experiment.

## What is known against it

- **Its cost is forecast, not measured.** The last forecasts of this
  cost missed by up to a factor of two (RAR-E106). Unmeasured: the
  pieces' pass returning its parts apart, the material entry grown by 64
  bytes, the gather of twelve values, and what a profile-guided build
  makes of the layer.
- The worth read at equal nodes is the played form's. This is another
  fit, with another curve and fewer inputs an evaluation.
- RAR-E104's table read level in 39,322 games with a larger gain in loss
  on these `3+0.03` rows than any combiner's. RAR-E102's term was chosen
  by a read of this kind and lost.
- The multiple falls with the depth of the search, so a gain at the
  gate's control need not hold at a longer one.
- It was fitted beside the table, which the engine does not have; only
  its multiple is read without it.
- A hidden layer cannot be listed as a table can.

## The four questions

- **Mechanism.** As RAR-E106's: after its search the engine still
  misjudges positions by an amount the results show and its own terms,
  taken together, predict. Evidence that it is active here: +5.9 ± 2.9
  Elo at equal nodes for the played form. This form asks whether the
  same knowledge fits under its cost.
- **Interactions.** The lazy exit, the initiative and the scale factor
  read the halves before the combiner and are unchanged. The search's
  margins and the stored static value read the value with the combiner
  in it, at every whole evaluation. The material table's entry grows.
- **Invariants.** The opposite value with the colours exchanged,
  exactly; a function of the position alone, the same on every platform;
  no sum can leave 32 bits with the inputs within stated bounds, proved
  when the engine is compiled and asserted in test builds; nothing at
  the lazy exit or in a specialised ending; no allocation and no lock at
  a node.
- **Falsifier.** The speed read's stop, the checks, the veto, then the
  SPRT.

## PRE-REGISTERED PREDICTION (frozen 2026-12-27)

80% bands.

| Reading | Prediction |
|---|---|
| The speed read: the build that adds nothing against the release | −1.6% [−2.4, −1.0] |
| Its estimate is under 2.0% | 0.7 |
| The fit over the table on the games held out | +0.165% [+0.148, +0.182] |
| The engine plays the fit's whole numbers, first try | 0.85 |
| The explosion read finds nothing | 0.9 |
| The veto does not fire | 0.85 |
| The candidate's nodes a second against the base's, in the games | −1.4% [−2.2, −0.8] |
| The combiner's true worth at the clock | +2.0 Elo [−1.5, +5.5] |
| The SPRT, if played, ends at H1 | 0.45 |
| At H0 | 0.30 |
| At the cap | 0.25 |

- *Basis:* the played form's worth at equal nodes taken as a prior and
  shrunk toward the forecast it beat, about +4.8 Elo; the cost at 2 Elo a
  percent; the layer's time alone scaled by the played layer's, 6.2
  points of speed at 52.6 ns.
- *Most likely failure:* a cost near 2% leaves a worth near +1 Elo, and
  the SPRT ends late at H0 or at its cap.

**Stop rule:** the speed read's stop; a failed check before the first
game; the veto; the SPRT's bounds or its cap. Nothing is changed after a
game is seen.

## AMENDMENT 1 — 2026-12-27, the candidate as built, before its first game

`local/analysis/artifacts/e2-combiner-cheap-2026-12-27/`: the recipe is
`apply_e107.py` with `fits/f-lean12.tables.json`, its result
`rar-e107-combiner.patch`.

- **The speed read: 1.82% slower, under the stop.** The build that
  computes the combiner and masks its value to nothing benches the
  release's 1,951,663. Four PGO builds of it against RAR-E106's four of
  the release's revision read **−1.82%**, Welch 95% [−2.17, −1.47], two
  cycles, neither disturbed, no search differing (`speed-read/`). The
  games are played.
- **The games held out, read once:** +0.153 ± 0.007% of the table's loss,
  22.8 errors, on 356,173 games (`read-f-lean12.log`). The played form
  read +0.168 ± 0.007 there, and this fit +0.166 on the tenth its
  choices were made on: a part of that was the choosing.
- **The build:** `rarog-e107-pext-pgo.exe`, `bench 13` 2,630,141, SHA-256
  `4F285B72…7A1727C8`, a clean tree.
- **The engine plays the fit's whole numbers** (`parity.log`). On
  RAR-E105's 1,419,131 positions held out the candidate's played value
  less the release's is the fit's arithmetic on 97.4% and within a unit
  on every one; nothing is added on the 81,739 where the engine takes the
  lazy exit or plays a specialised ending. With the colours exchanged the
  value from the side to move is the same on every one of them. What is
  added is 10.6 units in mean size, over 23 on a tenth, 192 at most. The
  checking script stopped once on a line left from the dropped fade and
  was run again on the same outputs.
- **The layer's code.** In an unprofiled build with the gate build's
  instruction set the sums are taken eight units at a time, inlined into
  the evaluation. The gate build itself was not disassembled; the speed
  read is of four builds made as it is.
- **The explosion read: no finding** (`e107-explosion.log`). No position
  is unfinished and none costs over 10 million nodes against the base's
  one. Nodes to depth 12 ×1.043 in total and ×0.991 by geometric mean, to
  depth 16 ×1.020 and ×1.024. The bench's own 40 positions take 35% more
  nodes to depth 13.
- **RAR-E103's veto does not fire** (`e107-veto-read.log`): on that
  record's 100,000 kept roots of 6,662 games, each searched to 200,000
  nodes, the build's own searched score reads the results better than the
  release's, by 0.00156 ± 0.00042 nats a root (0.31% of the loss), 3.7 of
  its errors on the better side. Its move differs from the release's at
  31.7% of the roots; no search failed.
- **Tests.** Three fail and are left unedited, pinned to the release's
  values: `classical_parity`'s fixture rows and the two pinned-tree tests
  of the search. Every other test passes, in the `texel` and `tune`
  builds too; format, lints and the comment check pass. The module's two
  tests were held against four planted bugs (`plant.log`): the pinned
  values catch each, the colours' test three of the four.
- **The command** (seed 2026122701):
  `python tools/colosseum.py sprt tools/test_engines/rarog-e107-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 2630141 --bench-b 1951663 --name-a e107 --name-b e2base --max-pairs 40000 --seed 2026122701 --dir local/tools/results/rar-e107-combiner`;
  its dry run passed every check.

The gate and the predictions stand.

## RESULT — 2026-12-27: inconclusive, the combiner stays out

- **The gate:** the combiner in whole numbers at 0.46
  (`rarog-e107-pext-pgo.exe`, bench 2,630,141) against the release's
  engine (`rarog-e2base-pext-pgo.exe`, bench 1,951,663) at `3+0.03`,
  stopped by the maintainer before a bound, 1 hour 24 minutes in: **Elo
  +0.0 ± 4.3, nElo +0.0 ± 7.7 over 7,850 games**, W/D/L
  2,005/3,840/2,005, pentanomial `[70, 949, 1878, 967, 61]`, LLR −0.29 in
  [−2.94, 2.94], no fault and no time loss. The same command would resume
  the run; nothing schedules that.
- **Its speed in the games:** 2.442M nodes a second against the base's
  2.493M, the base 1.0208 times the candidate and between 1.0198 and
  1.0220 in every fifth of the games; depth 22.35 against 22.45.
- **Why it was stopped.** The maintainer judged that the form gains about
  +1 Elo at most, if anything, and that a cap of 40,000 pairs, some 15
  hours, was far too long to spend on that. They asked whether a gate at
  `10+0.1` or a tune with the combiner in might show a gain; the agent
  recommended against both and the maintainer closed the record. At
  `3+0.03` the form asks for 0.46 of the size its fit on games of 8,000
  nodes gives it, so a deeper search needs it less while the cost of its
  speed falls too; and a tune of the search gains with the combiner what
  it gains without, so gated together the tune's gain would be read as
  the combiner's.
- **Disposition:** inconclusive. The SPRT reached neither bound, so the
  combiner is neither accepted nor rejected. It stays out: the maintainer
  keeps a form with its constants only on a gain (2026-12-26). The
  candidate is not in the tree; its recipe is `apply_e107.py` with
  `fits/f-lean12.tables.json`, and `rar-e107-combiner.patch` is the tree
  it gave, in `local/analysis/artifacts/e2-combiner-cheap-2026-12-27/`.
  `local/tools/results/rar-e107-combiner`.

## Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The speed read | −1.6% [−2.4, −1.0] | −1.82% [−2.17, −1.47] |
| Its estimate is under 2.0% | 0.7 | it was |
| The fit over the table on the games held out | +0.165% [+0.148, +0.182] | +0.153 ± 0.007% |
| The engine plays the fit's whole numbers, first try | 0.85 | it did |
| The explosion read finds nothing | 0.9 | nothing |
| The veto does not fire | 0.85 | it did not |
| The candidate's nodes a second against the base's, in the games | −1.4% [−2.2, −0.8] | −2.0% |
| The combiner's true worth at the clock | +2.0 Elo [−1.5, +5.5] | +0.0 ± 4.3 over 7,850 games |
| The SPRT ends at H1 / H0 / the cap | 0.45 / 0.30 / 0.25 | none: stopped at LLR −0.29 |

- Every read lies inside its band, and each of the three that carry the
  form's worth on its weak side: the cost dearer, the fit smaller, the
  games slower. The registration's most likely failure, a cost near 2%
  and a worth near +1 Elo, is what the reads made without games already
  pointed at before the first game.
- **What the leaf has from it.** The colours' passes folded into one, the
  material's share summed once a material and a curve without a division
  bring the combiner's cost from 8.70% of speed to 1.82% and keep nine
  tenths of its fit, +0.153% against +0.168% held out. By 2 Elo a percent
  that cost is some 4 Elo, against a worth at equal nodes read at +5.9 ±
  2.9 for the wider form: what is left is less than a gate here resolves
  in hours worth spending.
- **The cap.** 40,000 pairs was the agent's choice, the length a `[0,3]`
  bracket needs near its middle, and the maintainer called it far too
  long. The agent's lesson: a gain gate is capped by the hours the
  smallest gain worth having justifies, and a candidate forecast under
  about +3 Elo is put to the maintainer before its first game.
