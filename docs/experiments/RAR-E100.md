# RAR-E100 — One measured rule for quiet moves in place of the count limit, history pruning, quiet futility and the quiet exchange test: an SPRT against the base — H0 after 756 games, −148.1 ± 15.6 Elo (2026-12-26)

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.3.3), while
  the candidate was being written and before it was compiled, run or read.
  The match is the agent's run on the maintainer's word of that day.
- **Why:** the search drops a quiet move at a shallow node by one of four
  rules taken with the port. The repaired record (the search's card,
  section 10.2) fitted one model of "this quiet's first search would beat
  alpha" on priced nodes. Seeded where it saves the work the four rules
  save together, it has about a third of their misses in every depth band
  (0.51% to 0.18% pooled, held out). By the card's Amendment 2, item 1,
  the record screens and games decide: the form alone, 10,000 games
  against the release.
- **Candidate.** For a quiet move (no capture, no check, no promotion)
  where the port's block for quiet moves runs today, with that block's
  outer conditions unchanged:
  - a score in sixty-fourths, `−237 + 65 · gap + 46 · standing + 17 ·
    exchange − 23 · rank + 67 · [class H]`, where the gap is the static
    evaluation less alpha in units of 64 clipped to −185 and 105 units,
    the standing is the picker's score of the move less the mean of the
    node's quiets in their deviations (floor 7,504), the exchange is the
    move's exchange value in units of 64, and the rank is the move count
    in fours, capped at 64;
  - the move is dropped where the score, floored, is at or under `−258 −
    38 · d`, `d` the reduced depth the port's rules use for the move,
    from 0 to 12;
  - the exchange test is asked once at most, at the value the rest of the
    score leaves open;
  - **the list's end:** where a quiet is dropped whatever its exchange
    value, and a quiet of its rank and depth with the best score still to
    come would be too, the quiets after it are not handed out, as the
    count limit does today.

  The four port rules no longer act on these moves. Quiet futility's
  raising of the best value goes with it. The level is the record's seed
  by work saved and is not fitted by games.
- **Where this leaves Amendment 2's item 4.** That item kept the count
  limit as the list's end and put a model behind it only if it cost under
  1% of speed. This candidate takes the limit's place too, since the model
  was fitted against the four rules together; the item's condition is read
  below as the speed read.
- **Baseline:** the release 2.9.0,
  `D:\chess\engines\rarog\rarog-2.9.0-windows-x64-pext.exe`, SHA-256
  `EDD4076D…0A4AAEFA`.
- **Binary:** a PGO `pext` build by `tools/build_test.py` from a commit of
  the candidate, its hash and bench recorded before the match.
- Disposition: rejected — played 2026-12-26: SPRT `[0,3]` ended at H0 after 756 games, −148.1 ± 15.6 Elo, no fault, although the rule read a seventh of the four rules' misses at the same tree size; it is left out and the four are kept and named.
- **Kind:** a strength question read at a fixed length. It accepts
  nothing.
- **Conditions:** 10,000 games at `3+0.03`, one thread, Hash 64, the
  paired book, no adjudication, no tables, the pinned Colosseum CLI's
  automatic placement, seed 2026122561,
  `local/tools/results/rar-e100-quiet-rule`, on an idle host. A 95%
  interval of about ±4.3 Elo.

## Before the match, zero games

- **The rule is the fit:** over the priced quiet lines of a record made as
  the card's, the engine's decision equals the model's as
  `tools/search_risk.py` computes it from the line, but where the list's
  end drops the move.
- **What the end costs:** of the quiets the end drops, those the model
  alone would keep, by depth band, and the same with one and two plies of
  margin on the end's depth.
- **Speed, coarse:** nodes a second on `bench`, five alternating runs,
  against the release; and the same with no list's end at all.
- PLAN's explosion read.

## Use, frozen

- **Before the match.** Nodes a second 5% or more under the release's
  stop the match until the cost is found. A disagreement with the fit that
  has no cause is repaired first. The other reads are reported.
- **The match's interval above zero:** a gate is registered for the rule
  alone as a strength change, and the maintainer is told.
- **Above −6 Elo and not above zero:** the rule stays a candidate; its
  eleven constants have never been fitted by games, and a tune of them is
  a registration of its own.
- **−6 or below:** the rule is left out, and the four are kept and named
  (PLAN's rule 8).

## The four questions

- **Mechanism.** The four rules ask one question, whether the move can
  still raise alpha, each with one input. One model asks it with five and
  was fitted on what the search then found. Evidence: the card's section
  10.2. Against: the record is `bench`'s positions at a stride, a miss is
  small (a median of 4 to 5 units), and the four rules' constants were
  fitted by games (RAR-S149) where the model's level is a seed.
- **Interactions.** The reduction reads the move count, which the list's
  end changes. The histories are updated from the quiets that were
  searched, a different set now. The best value is no longer raised by a
  futility value, which changes what a failing node returns and stores.
- **Invariants.** The contracts of the card's section 5: the block's outer
  conditions, one legal move searched at least, no rule on a decisive
  score.
- **Falsifier.** The match.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| The engine equals the fit on every priced line the end does not drop | 0.8 |
| Of the quiets the rule drops, the share the end drops and the model alone would keep | 3% [0.5, 10] |
| Nodes a second against the release | −1.5% [−5, +1] |
| The explosion read finds nothing | 0.7 |
| **The match** | **−4 Elo** [−13, +4] |
| Its interval above zero | 0.12 |
| −6 or below | 0.4 |

- *Basis:* fewer misses at equal work in every band on the record;
  against it, every form of this search that was seeded and not fitted has
  read below the fitted one, and RAR-S150's +29.3 is what a fit by games
  gave the port's rules.
- *Most likely failure:* the read lands between −6 and zero and settles
  only that the rule waits for a tune.

**Stop rule:** one match of 10,000 games. Nothing is added after a game is
seen.

## AMENDMENT 1 — 2026-12-25, the candidate as written, before it is compiled

Nothing of the candidate had been compiled, run or read. Where the code as
written differs from the description above:

- **Where the rule acts.** On the fit's own rows: quiet moves at a node
  that is not in check and not on the followed principal variation, with
  an alpha that is not decisive. Elsewhere, and for under-promotions and
  quiet moves that give check, the port's four rules act as they do today.
  So none of the port's constants is removed.
- **The list's end comes no earlier than the port's count limit.** The end
  is the model's (a quiet dropped whatever its exchange value, and one of
  its rank and depth with the best score still to come dropped too) once
  the count limit has also been reached. Every quiet the end drops is then
  one the release drops, and checking quiets and under-promotions leave
  the list where they do today. The depth in the model carries each move's
  own history adjustment, so the end is not exact; the read before the
  match counts what it drops that the model alone would keep.
- **The floor.** The score is floored to whole sixty-fourths as the fit's
  tool scores it, which puts 63 on the level's side of the comparison.
- **The record for "the rule is the fit"** is a priced one, sized to about
  five minutes of one thread.

The use and the predictions stand.

## AMENDMENT 2 — 2026-12-26, after a review of the code as written and before it is compiled

Nothing of the candidate had been compiled, run or read. A review read the
working tree
(`local/analysis/artifacts/e2-adversarial-2026-12-25/review-3.md`).

- **The best value's raise stays.** Where the rule drops a quiet and the
  port's quiet futility would have dropped it too (not in check, the
  reduced depth under its limit, its futility value at or under alpha),
  the best value is raised as the port raises it. Dropping the raise
  would have made a failing node return and store a value lower than
  anyone believes.
- **A read that can stop the match: the rule on its own tree.** The fit
  compared the four rules and the model a node at a time on the release's
  tree; with every node using the rule the tree is another. The priced
  record is made with the candidate, and the share of the rule's drops
  whose first search beats alpha is read beside the release's 0.51%.
  **Above 0.36% pooled, the match is not played.**
- **The tree's size:** nodes to depth 12 over the explosion read's 280
  positions, candidate over base. **Outside 0.92 to 1.08 the match is not
  played** until the level is seeded again under a dated amendment.
- **The match is an SPRT, in place of the fixed read and its three
  branches.** `[0,3]` nElo, the default bracket, capped at 10,000 pairs,
  against a PGO gate build of the base made the same night
  (`rarog-e2base-pext-pgo.exe`, `bench 13` 1,951,663), seed 2026122561, the
  same run directory. **H1 accepts the rule as a strength change. H0, or
  the cap, leaves it out, and the four rules are kept and named;** a tune
  of its constants is then a registration of its own with its own ground.
  By PLAN's rule 10 of 2026-12-25 a form that reads a little below zero is
  a loss, not a candidate. The speed read is against the same base.
- **A correction:** the record behind the fit is the 2,000 positions of
  `tools/similarity_positions_v1.jsonl`, not `bench`'s.

**The prediction, added to the registered lines** (frozen now): the rule's
miss share on its own tree is at or under 0.36%, 0.6; the node ratio is
inside 0.92 to 1.08, 0.6; the SPRT ends at H1, 0.1. The match's centre
stays −4 Elo [−13, +4].

## AMENDMENT 3 — 2026-12-26, after the first zero-game reads, before any game

The candidate at the registered level (−258), zero games:

- **The rule is the fit:** on a priced record of the candidate (1,000
  positions, stride 320) the engine's decision equals the model's on
  99.993% of the lines; all 136 differences come from the record's
  16-unit grid for the exchange value.
- **The rule on its own tree: it passes.** Its drops whose first search
  beats alpha are **0.159%** pooled against the limit of 0.36%, where the
  release's four rules on the release's tree read 0.506% at the same
  settings. By depth band 0.160, 0.044 and 0.000 against 0.507, 0.388 and
  0.372.
- **The tree's size: it fails.** Nodes to depth 12 over the 280 positions,
  candidate over release, ×0.827 in total and ×0.828 by geometric mean,
  outside 0.92 to 1.08; to depth 16 ×0.829 and ×0.768. No explosion
  finding. `bench 13` 1,875,296.
- **One behaviour test fails and is left as it is:**
  `kqks_shortest_mate_is_reported_at_depth_12`. The candidate first
  reports king and queen's mate in 4 at depth 14 where the release does
  at 12, and the mate in 3 at depth 12 where the release does at 7. It is
  a cost of the candidate that must be resolved before the rule could
  land; the tests pinned to the release's trees were pinned again in a
  commit of their own in the candidate's worktree.

So by Amendment 2 the match is not played at this level. The work did not
carry over: with every node using the rule the tree is a sixth smaller.

**The level is seeded again, by this rule (frozen before the scan):** only
the level's constant moves; the slope in depth, the coefficients, the
knots and the floor stay. It is the whole number at which nodes to depth
12 over the same 280 positions, candidate over the base's gate build, read
1.00 within 0.02, found by bisection on a `tune` build of the candidate.
Both stop rules are then read again on a build with that level, and the
SPRT plays only if both pass.

What this gives up is stated: at −258 the candidate had both a smaller
tree and fewer misses a drop, and the rule frozen in Amendment 2 does not
let that be played as it is. A match at the registered level would be a
new registration.

## AMENDMENT 4 — 2026-12-26, the level seeded again, before the first game

Evidence: `local/analysis/artifacts/e233-quiet-rule-2026-12-25/`.

**The level is −335.** The scan on a `tune` build, which at −258
reproduced the gate build's nodes on all 280 positions:

| Level | Nodes to depth 12, total | Geometric mean |
|---|---|---|
| −258 | 0.827 | 0.828 |
| −323 | 0.979 | 1.019 |
| −331 | 0.937 | 1.006 |
| **−335** | **1.011** | **1.038** |
| −339 | 1.045 | 1.070 |
| −355 | 1.076 | 1.107 |
| −387 | 1.214 | 1.211 |

The total is not monotonic in the level near the answer; −335 is the first
bisected level within 0.02.

**Both stop rules pass at −335.**

- **The rule on its own tree:** its drops whose first search beats alpha
  are **0.067%** pooled (0.068, 0 and 0 by depth band), against the limit
  of 0.36% and the release's 0.506% at the same settings.
- **The tree's size:** nodes to depth 12 against the base's gate build
  ×1.011 in total, ×1.038 by geometric mean; to depth 16 ×0.876 and
  ×0.908. No explosion finding.

**The build:** `rarog-qrule-pext-pgo.exe`, `bench 13` 2,424,024, SHA-256
`C7A81E9E…AC66FE6A`, a clean tree.

**The other reads.**

- The engine's decision equals the fit's on 99.984% of 1,507,347 priced
  lines; all 247 differences come from the record's grid for the exchange
  value.
- The list's end drops 0.094% of the rule's drops that the model alone
  would keep (4.5% at depth 4 to 6). A node hands out 11.45 quiets against
  the release's 6.57.
- Speed, coarse (five alternating `bench` runs, a quiet host): nodes a
  second 12.9% above the base's on a tree of other nodes; `bench 13` takes
  715 ms against 650. The stop at 5% under does not fire. Without the
  list's end: 17.3% above, 748 ms.
- The best value is raised wherever the port's futility test holds for a
  dropped quiet, which is more often than the port raises it: the port
  never reaches that test for a move past its count limit or one history
  pruning takes first. A fail-low node's value changes at 8.6% of priced
  fail-low nodes against 4.4% under the narrower reading, by a median of
  27 units.

**Two behaviour tests fail, and are left as they are.**

- `kqks_shortest_mate_is_reported_at_depth_12`: king and queen's mate in 4
  is first reported at depth 15 where the base does at 12, the mate in 3
  at 14 where it does at 7, king and rook's at 13 for 12. No single cause
  was found; the depth moves irregularly with the level.
- `no_mate_in_one_is_allowed`, new at −335: in one position at depth 3 the
  candidate plays a move that allows mate in one. The mating reply is a
  quiet check, which the model does not judge and the port's own count
  limit drops at the nodes of depth 1 and 2; the release drops it there
  too and does not choose the move.

**What that means for the use.** The SPRT measures the rule's strength as
registered. **Whatever it reads, the rule cannot land while a behaviour
test fails:** the repair is a change of its own with its own gate, and
neither test is edited to pass.

**The command** (its dry run passed every check):
`python tools/colosseum.py sprt tools/test_engines/rarog-qrule-pext-pgo.exe tools/test_engines/rarog-e2base-pext-pgo.exe --bench-a 2424024 --bench-b 1951663 --name-a qrule --name-b e2base --max-pairs 10000 --seed 2026122561 --dir local/tools/results/rar-e100-quiet-rule`.

## RESULT — 2026-12-26: H0 after 756 games, −148.1 ± 15.6 Elo

`local/tools/results/rar-e100-quiet-rule`, manifest
`colosseum_sprt_rar-e100-quiet-rule_20261226_012625.manifest.txt`; played
01:26 to 01:35.

- **The SPRT: H0** at game 756, LLR −2.95 against −2.94. **−148.1 ± 15.6
  Elo** (nElo −265.4 ± 24.8): 71 won, 310 drawn, 375 lost; pentanomial
  [58, 205, 98, 17, 0]. No fault, no time loss; the host was 0.5% busy
  before the first game.
- **It searched more and deeper and lost:** 183,000 nodes a move against
  161,000, 2.80M nodes a second against 2.49M, mean depth 23.2 against
  22.3.
- **By the frozen use:** the rule is left out; the count limit, history
  pruning, quiet futility and the quiet exchange test are kept and named.

### Beside the prediction

| Reading | Prediction | Read |
|---|---|---|
| The engine equals the fit on every priced line the end does not drop | 0.8 | yes, but for the record's grid of the exchange value |
| Of the rule's drops, the share the end drops and the model would keep | 3% [0.5, 10] | 0.094%: below the band |
| Nodes a second against the base | −1.5% [−5, +1] | +12.9% on `bench`, +12.6% in the games: above the band |
| The explosion read finds nothing | 0.7 | nothing found |
| The rule's miss share on its own tree at or under 0.36% | 0.6 | 0.159%, then 0.067% at the level seeded again |
| The node ratio inside 0.92 to 1.08 | 0.6 | no at the registered level (0.827); 1.011 after seeding again |
| The match | −4 Elo [−13, +4] | −148.1 ± 15.6 |
| The SPRT ends at H1 | 0.1 | H0 |

*Calibration.* The centre was put at −4, and a review put it at −7, on
reads that said the rule was wrong a seventh as often as the four it
replaced at the same tree size. Both were out by more than 140 Elo. No
one had evidence that fewer misses by that measure meant better play, and
the one sign before the match that pointed the other way was filed as a
cost to repair later: a candidate that lets itself be mated in one at
depth 3, and reports a king and queen's mate seven plies late, should not
have been played before that was understood. Two behaviour tests said in
a second what the record's two screens could not.

**What follows.**

- **The record's miss measure does not screen for strength.** A drop is
  counted wrong where the move's first, reduced search beats alpha. That
  search runs under the same rule, so a rule that removes the moves which
  would have shown it wrong reads well by its own count. The read on the
  candidate's own tree was meant to meet this and did not.
- **No further form is built from the record's models** (the capture
  rule, the null move's gate, ProbCut, the cutoff's guard) until the cause
  here is found: a defect of this candidate, or what the measure cannot
  see. The trigger is a zero-game read that orders candidates whose
  strength is already known.
- **A behaviour test that a candidate breaks stops its match** until the
  break is understood. That is the rule this registration should have
  frozen.

## THE CAUSE, AS FAR AS READ — 2026-12-26, from the games; not proved

`local/analysis/artifacts/e233-quiet-rule-2026-12-25/diagnosis.md`. Read
from the played games and 40 single searches while another SPRT was
playing; no build, so no arm that would separate the readings below.

- **No defect was found.** The engine equals the fit on 99.98% of priced
  lines. One is not excluded: the best value's raise on moves past the
  port's count limit could not be tested without a build.
- **The reading that fits: the rule does what the fit says, and the fit
  is wrong for play.**
  - The rule knows no node depth. Beside the gap and the node's class its
    inputs are all history: the rank, the standing, and a reduced depth
    that a poor history takes to 0 at any node. The release's count limit
    grows with the square of the depth and at depth 13 is past 100 moves.
    So the rule drops late quiets at deep nodes that the release
    searches, and at shallow nodes searches two to three times the
    release's share of quiets (22%, 23% and 28% of quiets at node depth 1
    to 3, 4 to 7 and 8 or more, against 9%, 14% and 32%, on one traced
    search).
  - A dropped move is never searched, so it never earns the history that
    would bring it back. In the traced case (game 707) the refuting quiet
    stands 41st with a history four times worse than in the release,
    where it is 17th, is searched at reduced depth 5 and fails high.
  - **Why the miss count could not see it:** a priced node searches every
    move the rule would drop, once, at its reduced depth. It never sees
    the node where the move is no longer searched at all, nor the history
    the move loses by it.
- **What argues against stopping there:** in the traced case the
  candidate still misses the refutation at depth 17 with the list's end
  off and with the level so low that the rule hardly drops; the base
  finds it at depth 11.
- **From the games:** of the candidate's 388 losses in the PGN, 55 turn on
  a move after which its own score falls by two pawns while the base
  already saw it, against 5 of the base's 71; 40 of the 55 are quiets. A
  tactical suite does not show the difference (138 of 300 against 142 at
  equal effort); the two behaviour tests did.

**A read that might screen such a rule,** untested as a gate: the share of
quiets searched by node depth, candidate beside base. It shows the
inversion in seconds.
