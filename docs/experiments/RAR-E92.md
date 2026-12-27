# RAR-E92 — What independent weights cost: the port's own evaluation form with its weights fitted from a neutral start on its own games' results, its agreement with Stockfish, and one 3,000-game read against 2.9.0 — REGISTERED 2026-12-25, before any fit; PLAYED 2026-12-25: −24.9 ± 7.9 Elo

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.1), before
  the tuner is changed for it and before any fit from this start. The fit, the
  build and the zero-game reads are the agent's; the match is the
  maintainer's run.
- **Baseline / candidate:** the baseline is the release 2.9.0. The candidate
  is this branch's engine (the release's search and evaluation form,
  `bench 13` 1,951,663) with one fitted vector baked into
  `src/eval/classical/params.rs` and nothing else changed.
- **Binaries:** the candidate a PGO `pext` build by `tools/build_test.py` from
  a commit of the baked vector, `rustc 1.100.1`, hash and bench recorded
  before the match. The baseline
  `D:\chess\engines\rarog\rarog-2.9.0-windows-x64-pext.exe`, SHA-256
  `EDD4076D8C8AA0A44B4EA50D0378AA561443E1216481CCDBDEA5FDD40A4AAEFA`, the
  release's own PGO `pext` build.
- Disposition: observation — played 2026-12-25: independent weights in the port's form read **−24.9 ± 7.9 Elo** against 2.9.0 over 3,000 games, no fault; by the frozen use the finishing tune is sized to the difference before forms are built. Move agreement is inside the unrelated range at depth 1 and just outside it at 200,000 nodes.
- **Kind:** an observation that prices a method. It accepts no engine change:
  the vector lands nowhere whatever it reads.
- **Research question:** what do weights that never were the donor's cost, when
  the form is the port's own and the method is a static fit on the results of
  Rarog's games?
- **Use, PLAN E2.2.1's, frozen.** By the match's point estimate in Elo, its
  interval stated beside it:
  - above −10: a static fit can carry a form, and the evaluation's card
    (E2.2.2) proceeds as written;
  - from −10 to −30, both ends included: the finishing tune is sized to
    recover the difference before forms are built;
  - below −30: the maintainer chooses between a larger budget, a larger
    game-tuning effort, and keeping the present evaluation, with no
    hand-crafted release, until Phase F's network replaces it.

  Separately, below −15 PROCESS's margin block is prepared as a registration
  of its own, not started, and any second read waits for it.
- **RAR-E84's retry trigger.** It closes a static fit of these weights on
  these rows as a way to gain strength. This is not that: the start, the free
  set and the question differ, a loss is expected, and its size is the
  answer.

## The four questions

- **Mechanism.** No strength is claimed. RAR-M104 shows that the evaluation's
  function carries the agreement with Stockfish, and that 2.8.0's evaluation,
  weights of Rarog's own fits, does not show it. Every form Phase E2 may
  build is to be fitted this way first, so the method's own cost is read on
  the one form whose game-tuned weights are known.
- **Interactions.** The search's 65 evaluation-coupled margins, the correction
  histories and the aspiration windows are fitted to the port's values. The
  link below keeps the fitted values on the port's scale; what misfit is left
  is part of what the match reads, and the margin block is what separates it.
- **Invariants.** The form: every condition, count, table shape, unit,
  threshold and specialised ending is unchanged. The trace rebuilds every row
  within its truncations at the fitted vector. The evaluation reads no clock.
- **Falsifier.** The match. Before it, a fit that does not converge, does not
  rebuild its rows or predicts the held-out rows worse than the port shows a
  fault in the method, and no game is played on it until the cause is found.

## The start: 990 numbers in four groups

**1. Fitted by the tuner's Newton step, 764.** The start is **zero** for all
but king danger:

| Weights | Count | Start |
|---|---|---|
| Piece-square tables, mobility, pawns, shelter and storm, pieces, threats, passed pawns, tempo: the linear arm's free set | 705 | 0 |
| The imbalance's two forms | 42 | 0 |
| King danger's 17: attackers by kind, safe checks, weak ring, unsafe checks, blockers, king attacks, flank attacks, no queen, knight defender, flank defence, constant | 17 | the constant 100, the flank attacks' multiplier 8/64, the other fifteen 16 |

King danger enters through a square past the threshold 100, a number of the
form. At zero it has no gradient; at these values almost every king stands
just past the threshold, where the penalty is 2 units and each weight has a
slope.

**2. Fitted one at a time on the real evaluator's loss, 32.** These multiply,
divide or cap other terms, so the Newton step cannot move them. Each starts
where it does nothing, or at one:

| Weights | Start |
|---|---|
| The initiative's eight terms and its middlegame offset | 0 |
| Scale factors: without pawns (2), opposite bishops, the general base | 64, which scales nothing |
| Scale per pawn (2), the clock's constant | 0 |
| Connected pawns: factor 1, rank offset 0, endgame divisor 8 | as given |
| Outpost factors for knight and bishop; bad bishop's base | 1 |
| Trapped rook's factors | 1, and 0 for no castling |
| Passed pawns: rank multiplier 1, offset 0; their king's multiplier 4 (over 4, so one); candidate divisor 1 | as given |
| The shelter's part of king danger | 1 (over 8) |
| Space: men's offset 0, divisor 256 | as given |
| King danger's endgame divisor | 64 |

**3. Set and not fitted, 12.** The piece values are 1, 3, 3¼, 5 and 9 pawns of
256 units (256, 768, 832, 1280, 2304) in both halves. Each is the common shift
of a piece-square table that is fitted, so its level is the tables' to find;
its middlegame half also counts material for the phase, the space gate and the
material rules, which tell a bishop from a knight by its value, hence 3¼. The
shelter's two base values are 0: the strengths carry the first, and the second
cancels between the kings.

**4. The form, 182, unchanged and not neutral.** The phase's two bounds; five
divisors that are only units (the imbalance's, their king's distance's, the
shelter's, the flank attacks', the danger square's); four thresholds or caps
(danger, trapped rook, king distance, space); the lazy exit's two; the 168
numbers of the specialised endings, which no row of the fit reads; and
`scale_1024`, the unit of the search. Most came with the port. The question is
what independent *weights* cost, and these say what the terms are or answer
positions outside the fit; but the candidate is not free of the donor's
numbers, and no claim of that kind is made for it.

Where a neutral number equals the port's present one (a zero in a table that
holds a zero, a factor of one), it is the neutral rule that put it there; the
count of such cases is recorded with the start.

**The one thing taken from the port is its scale.** The link from value to
expected result is RAR-E84's: K linear in the phase, fitted with the port's
weights on the train rows (k0 1.0334, k1 +1.3989 there) and held. A neutral
start has no scale of its own, and the search's margins read the port's. These
two numbers fix how much of a unit a winning chance is at each end of the
phase; they name no weight.

## The fit

- **Rows:** `tools/texel/data/hce-v7-tb` as RAR-E84 fitted it: 3,500,000 train
  and 194,444 validation rows (`train.csv` `E137CC23…CDB0FE2`,
  `validation.csv` `B8B1C166…A91F90D`), the results of the port's own 640,000
  games, tablebase-corrected. The target is the game's result alone. Rows in a
  specialised ending are out of the loss. The test split is not opened.
- **The tuner** is `tools/texel-tuner`. It starts every fit at the port's
  values and holds 99 weights there, so it gets an arm `whole` (group 1 free),
  the neutral start as a command, a link held from another vector, and the
  one-at-a-time step of group 2. The optimiser, the model, the checks and the
  three existing arms do not change. It is proved on synthetic and older rows
  and committed before the fit.
- **Rounds.** On the quarter of the train rows whose start's number divides by
  four: the Newton step from the neutral start with group 2 held, then group 2
  on the result, each number tried up and down over a ladder of steps on the
  real evaluator's train loss, sweeping until nothing moves or three sweeps.
  Group 2's values go into the next round's start; group 1 always starts
  neutral again. The rounds end when one lowers the train loss by less than
  0.00001, or after six.
- **The last fit** is on all train rows with group 2 held, under a prior
  toward the neutral start of 1e-10, 3e-10, 1e-9, 3e-9 or 1e-8 a squared unit
  (the imbalance's over 256, since its weights are sixteenths; none on king
  danger, RAR-E84's choice; 1e-9 in the rounds). The best on validation is
  **the candidate**. There is one candidate.
- **No null walk.** It would freeze a coordinate at a neutral value that means
  nothing; the prior does that work.

## The reads, in order

1. **Loss, a diagnostic.** The candidate's and the port's on the same
   validation rows by the real evaluator under the same link, paired, errors
   by start. It ranks nothing (RAR-E84).
2. **The build**, its recipe a patch in Git that reproduces the built tree,
   its `bench 13` recorded.
3. **PLAN's explosion read** on RAR-R45's 280 positions, with nodes to depth 12
   beside the port's, and the size of the values beside the port's. A finding
   is reported before the match and does not stop it.
4. **Agreement, zero games.** The candidate alone is searched on RAR-M104's
   8,000 positions at depth 1 and at 200,000 nodes; every other answer is that
   record's, in a copy of its two directories, and the candidate is read
   beside the panel (`report --beside`), so the baseline stays its 51 pairs.
   **Inside the unrelated range** against Stockfish 10, 11 or 16 hand-crafted
   is RAR-M104's rule: the lower end of the 95% interval at or below the
   highest agreement of Ethereal, Berserk, Weiss or Sirius with that
   Stockfish: 54.50%, 55.08%, 52.77% at depth 1 and 60.75%, 60.34%, 61.90% at
   fixed nodes. It decides nothing about the match; it says whether an
   independent fit of the donor's form takes the engine out of the family.
5. **The match**, 3,000 games against the baseline at `3+0.03`, one thread,
   Hash 64, the project's paired book, no adjudication, no tables, the pinned
   Colosseum CLI's automatic placement and concurrency, seed 2026122501,
   `local/tools/results/rar-e92-match`. A 95% interval is about ±7 Elo.

**Stop rule:** one fit, one candidate, one read in each arm, one match. No
prior, start, row or game is added after the match begins. A tool fault found
before the match is fixed under an amendment that says what had been seen. A
harness fault is handled by PROCESS's *Harness* policy.

## Hypotheses

- **H1.** The static optimum of this form on these rows is one function,
  whichever start it is reached from; it is weaker than the game-tuned
  weights by about what RAR-E84's furthest step lost or somewhat more
  (−21.7 ± 7.8 for the linear weights alone).
- **Competing:** (a) the directions the rows say little about, which RAR-E84
  left at the donor's values, matter in games, and the neutral fit is far
  weaker; (b) much of the loss is the margins' misfit and the form's fit is
  nearly as good, which only the margin block can show.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| Held-out loss against the port's | 1.3% lower [0.9, 1.7] |
| The prior chosen | 1e-10 to 1e-9, 0.75 |
| The explosion read finds nothing | 0.6 |
| Depth 1: Stockfish 10, 11, 16 hand-crafted | 52.5% [48.5, 56.5], 55% [50.5, 59.5], 51.5% [47.5, 55.5] |
| Fixed nodes: Stockfish 10, 11, 16 hand-crafted | 61% [58.8, 63.2], 61% [58.8, 63.2], 62.3% [60, 64.5] |
| Inside the unrelated range against all three: depth 1; fixed nodes | 0.55; 0.5 |
| The match | **−28 Elo** [−50, −12] |
| Above −10; −10 to −30; below −30 | 0.08; 0.47; 0.45 |

- *Basis:* RAR-E84's joint arm gained 1.18% with 722 weights free, and its
  linear arm at the same prior lost 21.7; more weights free and none at a
  game-tuned value should read lower in loss and weaker in games; 2.8.0's
  evaluation, own weights in a form lacking terms, was 79.4 below (RAR-E77).
  The agreement figures lie between 2.8.0's and the release's in RAR-M104.
- *Most likely failure:* rare terms (the shelter's far entries, king squares
  seldom stood on, threats by rare victims) come out at values games would
  punish, and the match reads far below −30.
- *Falsified:* H1 if the match reads below −45 with the interval clear of
  −30, or above −10.

## AMENDMENT 1 — 2026-12-25, before any fit on a game's result

*The fit* says that group 1 starts neutral again in every round. **Only the
first round does.** A later round starts its Newton step at the last round's
vector, with the prior still pulling toward the neutral start.

The cause was seen on a problem with a known answer: 700,000 rows of an older
corpus, each labelled with the port's own probability instead of a result. A
king's shelter is the best of up to three squares by the present weights, and
the trace records the one chosen where it was taken. Traced at the neutral
start, where every square is worth nothing, the choice is arbitrary and no
later round corrects it: the model was 3.7 units from the evaluator on
average, where RAR-E84's was 0.7. Traced at the last vector it follows the
weights. No value of the port enters by it, and nothing else changes.

## RESULT 1 — the fit, the build and the zero-game reads (2026-12-25)

Recorded before any game. Loss and move agreement are not Elo.

**The method on a known answer.** From the neutral start on 700,000 older rows
labelled with the port's own probabilities, the fit comes back to the port but
for 0.135% of the loss (0.513171 against the port's 0.512478; the start's Newton
step alone 0.516371). King danger's attackers read 79, 57, 44, 11 for 81, 52,
44, 10 and the tempo 27 for 28. What it does not find again is mostly in the
products: the passed pawns' rank multiplier stays at 1 and its offset at 0, for
5 and 13, since one number at a time cannot leave them. So a small part of any
loss below is the method's and not the weights' being independent.

**The fit** (`fit_port.py --plan neutral` at `05cd50b`, a clean tree, 53
minutes; the tuner `51C6727A…4CFD15`): every check passes, and the trace
rebuilds all 3,694,444 rows. The changed tuner gives RAR-E84's joint vector Jb
again, all 990 values.

- The link is RAR-E84's, k0 1.0334 and k1 +1.3989.
- The rounds' train loss: 0.486200, 0.484968, 0.484491, 0.484225, 0.484060,
  0.483941. **They ended at the cap of six,** the last still gaining 0.00012
  against the line of 0.00001.
- **The prior chosen is 1e-10, the weakest of the grid;** 3e-10 is 0.00010
  worse. A weaker one was not registered and not tried.
- The vector `3593B5ED…E30CE00`. Of 808 numbers set neutral, 23 of the starts
  equal the port's present value.
- Six imbalance weights (a kind against the same kind) cancel on every row and
  stay at zero: no row reaches them.

**Held-out loss on the same 182,772 rows:** the port 0.491298, the candidate
**0.484581, 1.367 ± 0.071% lower**. RAR-E84's furthest joint fit from the
port's own values, never played, was 1.178% lower.

**What moved.** Of 346 weights outside the square tables and the imbalance, 18
equal the port's, 76 are within a quarter of it, 215 are more than half away
and 52 have the other sign; part is one number standing in for another, such as
a mobility table's level in its square table. The scores correlate 0.995 with
the port's over 187,473 rows and their mean size is the port's (475.7 against
475.6), so the link kept the scale.

**The build:** `rarog-e92neutral-pext-pgo.exe`, SHA-256
`3B4C6F91154B9805A9D555732EB454A91E4C98493F6DD1BBC7D593F26C833EB9`, PGO `pext`,
rustc 1.100.1, not dirty, **`bench 13` 2,565,706**. *Recipe:*
`analysis/arm_patches/rar-e92-neutral-fit.patch` (`4CC94425…EA1CF79`) over this
branch's engine at `bench 13` 1,951,663; applied, it gives the built tree.
Another session's commit to PLAN alone came between the fit and the build. The
baseline's file is the registered hash and gives 1,951,663.

**Explosion read:** no finding. No position is unfinished at depth 20, one is
over 10 million nodes as for the port, and no iteration jumps. Nodes to depth
12 are ×0.940 in total and ×0.942 by geometric mean, past PROCESS's 5%: **the
tree read is flagged**.

**Agreement,** the two arms on an idle host (0.7% and 1.1% busy), every answer
there and no fault:

| Against | Depth 1 | The range's edge | | 200,000 nodes | The range's edge | |
|---|---|---|---|---|---|---|
| Stockfish 10 | 50.41% [49.25, 51.50] | 54.50% | inside | 62.14% [61.08, 63.25] | 60.75% | outside by 0.33 |
| Stockfish 11 | 51.12% [50.00, 52.21] | 55.08% | inside | 62.26% [61.25, 63.32] | 60.34% | outside by 0.91 |
| Stockfish 16 hand-crafted | 48.90% [47.82, 49.99] | 52.77% | inside | 63.62% [62.60, 64.65] | 61.90% | outside by 0.70 |
| Mean of the three | 50.14% | | | 62.67% | | |
| 2.9.0's mean; 2.8.0's | 56.70%; 52.70% | | | 65.94%; 59.46% | | |
| 2.9.0 | 71.46% | | | 65.16% | | |

**By RAR-M104's rule: inside the unrelated range against all three at depth 1,
and outside it against all three at 200,000 nodes,** each time by less than a
point. (The tool's own word, "inside", is its test of three deviations and not
this rule.) Independent weights in the donor's form take the engine about half
of the way from 2.9.0 to 2.8.0 at fixed nodes, not out of the family. The
phase's line needs all nine cells inside, so weights alone do not meet it.

| Prediction | Read | |
|---|---|---|
| Loss 1.3% lower [0.9, 1.7] | 1.37% | inside |
| The prior 1e-10 to 1e-9 (0.75) | 1e-10 | true, at the edge |
| No explosion (0.6) | none | true |
| Depth 1: 52.5, 55, 51.5 | 50.41, 51.12, 48.90 | inside the three bands, each below its centre |
| Fixed nodes: 61, 61, 62.3 | 62.14, 62.26, 63.62 | inside the three bands, each above its centre |
| Inside the range at depth 1 (0.55); at fixed nodes (0.5) | yes; no | |

**Handed to the maintainer:** the match, one command, dry-run with every check
passed.

**Artifacts:** `local/tools/results/rar-e92-fit`, `rar-e92-d1` and
`rar-e92-nodes`; `local/analysis/artifacts/e221-neutral-2026-12-25/` (the
known-answer rows and fit, the logs, the explosion read, the panel).

## RESULT 2 — the match, played 2026-12-25: −24.9 ± 7.9 Elo

Evidence layer: Elo in games on the clock at `3+0.03`, one thread, PGO `pext`
builds, Colosseum's figures. Played by the maintainer by the registered
command, 14:57 to 15:29 UTC, seed 2026122501, 15 games at once, complete.

| | |
|---|---|
| Elo | **−24.9 ± 7.9** (from −32.8 to −17.0) |
| nElo | −39.4 ± 12.4 |
| Games | 3,000: 763 won, 1,259 drawn, 978 lost |
| Pentanomial | 87, 418, 662, 289, 44 |
| Faults, time losses | none, none |
| Speed | 2.468 against 2.464 million nodes a second |
| Depth without mate scores | 19.48 against 19.48 |

The host's work outside the run was 8.1% of a slot on average in the worst slot
(13.4% at the 95th percentile, 50.2% once), above RAR-E84's 1 to 2%. The two
sides share a slot, their speeds agree to 0.1% overall and to 0.4% in every
fifth of the games, so it is noted and changes nothing.

**By the frozen use, the middle case** (from −10 to −30): *the finishing tune
is sized to recover the difference before forms are built.* The interval is
clear of −10 and reaches past −30, so the third case is not excluded: on these
games a true loss above 30 has about one chance in ten.

**What the read supports, under these conditions.**

- Weights that never were the donor's, in the donor's form, by a static fit on
  results, cost about 25 Elo. The loss is per decision and not of speed.
- It is not told apart from what RAR-E84's furthest step from the port's own
  values lost (−21.7 ± 7.8, 3,000 games of its own): the difference is 3.2 with
  about ±11. Starting at the port's values did not show as an advantage once
  the fit ran to the optimum, which is H1.
- Held-out loss again pointed the other way: 1.37% better, 24.9 Elo worse.

**What it does not separate:** the margins' misfit from the function's own
loss; the method's shortfall (the capped rounds, the products the
one-at-a-time step cannot free) from the static optimum's; and the results as
a target from another target. No form of Rarog's own was tried.

**The size to recover.** The phase's budget is 5 to 10 Elo, so a finishing tune
has 15 to 20 Elo to give back at the point estimate and up to about 28 at the
interval's far end. The record does not show that one can: a tune of 159
search constants over 60,000 games gave 29.3 ± 4.9 back to an unfitted search
(RAR-S150), but the one tune of evaluation constants found nothing at values
already set by games (RAR-E90, −0.9 ± 4.6). Independent weights leave it more
to find, untested. The size itself is E2.2.2's to register.

**Margin block:** more than 15 Elo down, so it is prepared as a registration of
its own, RAR-E93, and not started.

## Calibration

| Prediction | Read | |
|---|---|---|
| −28 Elo [−50, −12] | −24.9 | inside, 3 above the centre |
| Above −10; −10 to −30; below −30: 0.08; 0.47; 0.45 | the middle | as the likeliest case |

- *Falsification:* H1 is not falsified (neither below −45 nor above −10).
  Competing account (a), that directions the rows say little about are worth
  much more in games, is not supported at this size; (b), the margins, is not
  tested.
- *Most likely failure,* a read far below −30 from rare terms, did not happen.
- *Sign, magnitude and mechanism* held; the band was wide.

**Conditional lesson.** For this form and these results the static optimum
costs about 25 Elo, whatever the start. A form of Rarog's own fitted this way
should be judged first against this candidate, which shares its method, and
then against the port.

**Retry trigger:** closed. The same fit with more rounds or a weaker prior is
not a retry: neither changes the direction. A new target or a new form is
E2.2.2's, under its own registration; this candidate, rebuilt from its recipe,
is the reference for it.

**Artifacts:** `local/tools/results/rar-e92-match` (`games.pgn`
`E924CB4B…C5F2BD`) and
`local/tools/results/colosseum_match_rar-e92-match_20261225_155701.manifest.txt`.
