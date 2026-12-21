# RAR-E84 — Static cycle 1: the port's weights fitted on its own games, read as a dose against the seeds, then gated — REGISTERED 2026-12-21; PLAYED 2026-12-21: no arm of the dose read above zero, nothing gated

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent (PLAN E.9.3), while the
  corpus's games are still being played and before any fit on them. The runs
  are the agent's this night, by the maintainer's delegation of 2026-12-20.
- **Baseline / candidates:** the seeds are the engine's values at `1335856`
  (engine inputs `b4b6f82`'s, `bench 13` 1,951,663). Every candidate is that
  tree with a fitted vector baked into `src/eval/classical/params.rs`, built
  from its own commit.
- **Binaries:** PGO `pext` builds by `tools/build_test.ps1`, `rustc 1.100.1`.
  The base arm is `rarog-e93seed-pext-pgo.exe` (`9D46FE1C…9F1DB3`, built at
  `67e7dc2`, the same engine inputs).
- Disposition: rejected — played 2026-12-21: no arm of the dose read is above zero (L7 −10.8 ± 7.2 Elo, L8 −13.3 ± 7.4, Lb −21.7 ± 7.8, K −1.3 ± 7.1, 3,000 games each, no fault), so by the frozen rule nothing was gated and cycle 1 lands nothing; the engine is unchanged.
- **Research question:** does a static fit of the port's game-tuned weights on
  the port's own games make the engine stronger at `3+0.03`, and how far
  along the fit?
- **Hypothesis:** the direction a fit on results gives holds some strength,
  and a short step along it gains where the whole step does not. Rarog's own
  cycles gained +11.0 ± 4.9 and +6.7 ± 3.7 with a recipe that bounded each
  weight's travel near 60 units (RAR-E60, RAR-E61; E.9.2's check 4).
  *Competing:* (1) the seeds are Stockfish's, tuned by games, and any move
  toward the static optimum loses (Basilisk's first two fits of this port
  lost 25.8 and 9.6, a prior); (2) the gain is in the king danger alone,
  whose refit holds on other engines' games (RAR-E83); (3) the search's
  margins, fitted to the seeds at E.17, misfit any moved evaluation, so a
  better function loses through them (RAR-E19).

## What the tool showed before this registration

On RAR-S149's rows, not the cycle's corpus (the tuner of `1335856`, E.9.2):

- The fit converges, and its optimum is far: with no prior 220 of 705 free
  weights move by more than 50 units and the largest by 1,086.
- A prior toward the seeds shortens the travel and costs held-out loss
  smoothly. Held-out gain and root-mean-square move: +1.259% and 57 at
  lambda 1e-10 (the best), +1.016% and 11 at 1e-8, +0.698% and 3.3 at 1e-7.
- The paired error between neighbouring priors is so small that nothing
  stronger than the best is within one standard error of it. **No static rule
  shortens the travel; only games price it.** That is why this cycle reads a
  dose.

## The corpus

- **Games:** the port against itself, `rarog-e93c1-pext-pgo.exe`
  (`FB36A8E6…D45258`, `e990da2`, `bench 13` 1,951,663), 8,000 nodes a move,
  `phase_book_v1.epd` in seed 10403's order, `datagen-v2` (no adjudication),
  Colosseum CLI 0.6.0: openings 1 to 20,000 and 20,001 to 640,000, every
  game used. The first 20,000 sized the run: 612,619 games for 3,500,000
  train rows.
- **Rows:** `tools/texel/extract_parallel.py` at `6efa897` or later (games
  not ended by the rules rejected and counted; each row's start named),
  `--target-train 3500000`, the standing filters; then
  `tools/texel/relabel_tb.py` against Syzygy, cursed wins as draws. Published
  as `hce-v7` and `hce-v7-tb`. The test split is read by nothing in this
  record.

## The fit

`tools/texel/fit_port.py --corpus tools/texel/data/hce-v7-tb`, the tuner of
the branch's tip at the time, recorded with its hash. Common to every cell:

- the link is K linear in the phase, fitted with the seeds on validation and
  held (RAR-E83); rows in a specialised ending are out of the link and the
  loss, counted;
- the free set is the tracked manifest's
  (`tools/texel/port_fit_manifest_linear.tsv`, `…_joint.tsv`): the imbalance,
  the initiative, the scale factors and every non-linear slot frozen;
- every vector is rounded to integers, reloaded into the real evaluator, and
  its validation loss read from that;
- the null-refit walk runs once, on the linear arm at lambda 1e-8: a
  coordinate that walks 8 units or more is frozen in every cell.

**The cells.**

| Arm | What is free | Prior |
|---|---|---|
| L7 | the linear weights | lambda 1e-7 |
| L8 | the linear weights | lambda 1e-8 |
| Lb | the linear weights | the best on validation of 0, 1e-10, 3e-10, 1e-9, 3e-9 |
| K | the king danger's 17 weights, the linear weights at the seeds | the best on validation of 0, 1e-9, 1e-8, 1e-7 |
| J7, J8, Jb | both, the linear weights under L7's, L8's or Lb's prior and the king's under K's | |

## Before any game

1. **The field filter** (RAR-E83's rule 2): each vector against the seeds on
   RAR-E83's field rows, the link fitted for each. A vector that predicts
   them worse by 2 standard errors or more is not played.
2. **Every candidate is built** from a commit of its baked vector, and its
   `bench 13` recorded. No build runs once games have started.
3. **The explosion read** on RAR-R45's 280 positions, by the rule the
   maintainer accepted for this session on 2026-12-20: a finding is a
   position unfinished at depth 20 within 30 million nodes, or over three
   more positions than the seeds costing over 10 million nodes. A finding is
   recorded and reported to the maintainer and **does not stop the games**
   (the maintainer's instruction: the fit may be discarded afterwards).
4. **The tree read** from the same searches: nodes to depth 12 against the
   seeds'. A total past ±5% or a geometric mean outside 0.95 to 1.05 flags
   the candidate, as does a move of the lazy exit's share by 2 points. A
   flag rejects nothing: inside Phase E a flagged unit that passes its gate
   lands with the head's margins, which E.10 fits (PROCESS).

No timed read of nodes a second is taken: the arms share their code and
differ in constants, and the games are on the clock.

## The games (frozen)

Each through `tools/colosseum.ps1` on the pinned Colosseum CLI 0.6.0, one
thread, Hash 64, `3+0.03`, a 20 ms margin, 14 games at a time, the UHO book
in random order, no adjudication, no tables, `-ExpectBench` on both arms, the
seeds' binary as the base arm.

**A. The dose read.** L7, L8, Lb and K, each against the seeds: a fixed
match of **3,000 games** (seeds 2026122101 to 2026122104, directories
`local/tools/results/rar-e84-dose-<arm>`). At 3,000 games a 95% interval is
about ±7 Elo: enough to tell a step that loses 10 from one that gains 5, not
to rank two gains. It decides only what is gated.

**B. What is gated.**
- The *linear candidate* is the linear arm with the highest point estimate,
  if that estimate is above zero.
- The *king candidate* is K, if its estimate is above zero.
- With both, the joint arm at the linear candidate's prior is gated; with
  one, that arm; with neither, nothing is gated and cycle 1 does not land.

**C. The gate.** The chosen arm against the seeds: SPRT `[0,3]` nElo,
normalized pentanomial GSPRT, α = β = 0.05, cap **20,000 pairs** (seed
2026122110, `local/tools/results/rar-e84-gate`). *Cap check (RAR-M10,
prospectively):* a true +4 Elo reaches the upper bound in about 23,000 games,
inside the cap. Bounds, cap, book and adjudication never change after games.
- H1: the arm lands, as an engine commit on the branch.
- H0 or the cap, and the gated arm was a joint one: the better of its two
  parts by the dose read is gated once, the same way (seed 2026122111,
  `local/tools/results/rar-e84-gate2`). Otherwise the cycle does not land.

**D. The longer control.** A landed arm against the seeds, 1,000 games at
`10+0.1` (`match-fixed-ltc.toml`, seed 2026122120). A negative read reopens
the landing for the maintainer.

**Uses.** A landed arm is the head E.9.4 and E.9.5 start from, and a second
cycle needs a fresh corpus from it and its own registration. With nothing
landed the static cycles end here (PLAN, E.9.3), and E.9.4's screen runs
over the seeds.

**Stop rule:** each match and each gate once. No arm, prior, size or line is
added after a game is seen. A fault of the harness is handled by PROCESS's
*Harness* policy, by reference.

## PRE-REGISTERED PREDICTION (frozen 2026-12-21)

| Reading | Prediction, 80% band |
|---|---|
| Validation gain on `hce-v7-tb`: L7; L8; Lb; K | +0.6% [0.4, 0.9]; +0.9% [0.6, 1.3]; +1.1% [0.8, 1.6]; +0.35% [0.2, 0.6] |
| Each vector passes the field filter | 0.85 each |
| The walk at lambda 1e-8 freezes | 5 coordinates [0, 40] |
| The explosion read finds nothing: L7, L8, K; Lb | 0.85; 0.6 |
| Dose read, Elo over the seeds: L7 | +2 [−5, +9] |
| L8 | +1 [−8, +9] |
| Lb | −6 [−25, +6] |
| K | +2 [−6, +9] |
| A linear candidate exists; a king candidate; nothing is gated | 0.6; 0.6; 0.2 |
| The gate, if played, reads H1 | 0.3 |
| Cycle 1 lands | 0.25, about +5 Elo if it does |

- *Basis:* Rarog's own cycles gained with short moves; Basilisk's long moves
  from these seeds lost; RAR-E83 found the king's refit holding on other
  engines' games; the margins were fitted to the seeds five days ago.
- *Most likely failure:* every arm reads within its ±7 of zero, the best
  point estimate is noise, and the gate ends at H0 or its cap.
- *Evidence layers:* held-out loss chooses nothing here but Lb's and K's
  priors; the dose read chooses the gated arm; only the gate accepts.

## AMENDMENT 1 — 2026-12-21, before the corpus exists and before any fit

*The fit* says the link is fitted with the seeds "on validation". That was a
slip: the tuner fits the link with the seeds on the fit rows (`train.csv`),
as E.9.2 built it and as RAR-E83's handoff says ("fitted on the cycle's
corpus with the seeds and then held"). The link is fitted on the train rows.
Two numbers on 3.5 million rows leave nothing to choose between the two.
Nothing else changes.

## RESULT 1 — the corpus, the fit and the reads before any game (2026-12-21)

Recorded before the first game. Held-out loss is not Elo: nothing here says
which arm is stronger.

- **Corpus:** 640,000 games, no engine fault. The extraction used 639,990 and
  rejected 10 as adjudicated; 8,591,399 unique rows, 3,888,888 published
  (3,500,000 train, 194,444 validation, 194,444 test). The relabel corrected
  16,816 train rows (0.48%) and 985 validation rows, no probe failure.
- **Fit:** `fit_port.py --plan e84`, the tuner of `f4fc186`
  (`0A0FA0D7…BB34E7`), every cell's checks pass. The link is k0 1.0334,
  k1 +1.3989 (slope 1.03 at the middlegame end, 2.43 at the endgame end).
  182,772 validation rows are in the loss; the seeds' loss on them is
  0.491298. The walk froze nothing: its largest move is 5 units.
- **Lb's prior** is 1e-10: +1.013% with none, +1.025% at 1e-10, +1.009% at
  3e-10, +0.973% at 1e-9, +0.886% at 3e-9. **K's prior** is none: +0.211%,
  then +0.189%, +0.114%, +0.058% at 1e-9, 1e-8, 1e-7. K's largest move is the
  danger's constant, 37 to 492, with the four safe checks down by 82 to 395.

| Cell | Held-out gain | Largest move, root mean square | Field rows | `bench 13` | Binary | Tree to depth 12: total, geometric mean |
|---|---|---|---|---|---|---|
| L7 | +0.428 ± 0.027% | 17, 2.5 | +0.339 ± 0.020% | 2,261,020 | `BBBF4FAD…B35A3D` | ×0.968, ×0.964 |
| L8 | +0.725 ± 0.041% | 42, 9.3 | +0.563 ± 0.031% | 1,575,741 | `96188012…75C0FC` | ×0.944, ×0.946 — flag |
| Lb | +1.025 ± 0.056% | 175, 44.6 | +0.716 ± 0.045% | 2,121,607 | `B367D4C4…B234E3` | ×1.069, ×1.007 — flag |
| K | +0.211 ± 0.027% | 455, 171 | +0.389 ± 0.027% | 2,328,603 | `5CBA4CC0…CE10A5` | ×1.003, ×0.970 |
| J7 | +0.635 ± 0.039% | 528, 28.8 | +0.736 ± 0.034% | 2,425,039 | `EF138AC7…DDF00D` | ×0.955, ×0.935 — flag |
| J8 | +0.916 ± 0.048% | 635, 32.8 | +0.917 ± 0.041% | 2,309,423 | `EB002294…639A61` | ×0.925, ×0.924 — flag |
| Jb | +1.178 ± 0.060% | 953, 57.4 | +0.994 ± 0.052% | 2,054,655 | `1EB28F7F…268400` | ×0.963, ×0.935 — flag |

- **Field filter:** every cell passes on RAR-E83's 650,228 report rows (the
  column above is all of them). One band is below zero, inside the rule: L7
  at 45 pawns of piece material or more, −0.061 ± 0.037%.
- **Builds:** each cell's vector baked into its own commit over `f4fc186` in
  a throwaway worktree and built as a PGO `pext` binary, none dirty; the
  vectors are under `local/tools/results/rar-e84-fit`.
- **Explosion read: no finding in any cell.** No position is left unfinished
  at depth 20, and no cell has more positions over 10 million nodes than the
  seeds' one (L7 and L8 have none). The retired clause's jumps, reported
  only: the seeds 2, L8 1, J8 1, the rest 0.
- **Tree read:** L8, Lb and the three joint cells are flagged; L7 and K are
  not. A flag rejects nothing. At depth 16 every cell's geometric mean is
  within ×0.968 to ×1.017.
- **Not read:** the lazy exit's share in the searches; the test binaries do
  not count it. The static stand-in: at most 940 of 194,444 validation rows
  (Jb) are scored on another path than at the seeds, half a point.

**Calibration.** The four validation gains are inside their bands and all
below their point predictions, K at its band's low edge (+0.211% in
[0.2, 0.6]): the cycle's corpus gives less than RAR-S149's rows promised.
The filter passed all seven (0.85 each predicted). The walk froze 0 (5
predicted, band [0, 40]). The explosion read found nothing (0.85; 0.6).

## RESULT 2 — the dose read, played 2026-12-21: no arm above zero, nothing gated

Evidence layer: Elo in games on the clock at `3+0.03`, PGO `pext` builds, one
thread, 3,000 games an arm against the seeds. Colosseum's figures, each
manifest's recount of `games.pgn` agreeing.

| Arm | Elo | nElo | Pentanomial | Predicted, 80% band |
|---|---|---|---|---|
| L7 | **−10.8 ± 7.2** | −18.7 ± 12.4 | 48, 376, 723, 327, 26 | +2 [−5, +9]: a miss below |
| L8 | **−13.3 ± 7.4** | −22.4 ± 12.4 | 49, 416, 664, 343, 28 | +1 [−8, +9]: a miss below |
| Lb | **−21.7 ± 7.8** | −34.6 ± 12.4 | 93, 387, 662, 330, 28 | −6 [−25, +6]: inside |
| K | **−1.3 ± 7.1** | −2.2 ± 12.4 | 27, 388, 678, 383, 24 | +2 [−6, +9]: inside |

No fault and no time loss in 12,000 games; the host's share of a slot outside
the run's engines was 0.013 to 0.018 on the worst slot. Manifests:
`local/tools/results/colosseum_match_rar-e84-dose-<arm>_20261221_*.manifest.txt`.

**By the frozen rule (B):** no linear arm is above zero, so there is no
linear candidate; K is not above zero, so there is no king candidate.
**Nothing is gated and cycle 1 does not land.** The engine is unchanged. The
three joint cells were built and never played. No gate, second gate or
`10+0.1` read exists.

What the read supports, under these conditions:

- The three linear arms each read below zero with the interval clear of it,
  and the loss grows with the travel.
  A static fit of the port's linear weights on its own games' results makes
  it weaker at this control, at every step tried.
- **The shortest step already loses.** L7 moves 460 of the 705 free weights,
  2.5 units root-mean-square and the largest by 17, and reads −10.8 ± 7.2. The loss is
  not travel that went too far: the direction is wrong for play from its
  first step.
- K is not told apart from the seeds: its interval runs from −8.4 to +5.8.
  It moves the danger's constant from 37 to 492 for no measured change.
  The rule did not gate it and nothing here says it gains.
- **Both static measures pointed the other way.** Held-out loss on the port's
  own games (+0.43% to +1.03%) and on the field's rows (+0.34% to +0.72%)
  improve with the travel while the games worsen with it. Neither orders
  candidates by strength here, and the field filter passed every arm that
  lost. RAR-E85's screen is a loss screen of the same kind, and its record
  carries this.

**Calibration.** Both short linear arms were predicted near +1 to +2 and read
−11 and −13: wrong in sign. Lb and K are inside their bands. "A linear
candidate exists" (0.6) and "a king candidate exists" (0.6) are both false;
"nothing is gated" was given 0.2 and happened. The gate (H1 0.3) was not
played, and the cycle (0.25) does not land.

**Postmortem.** *What was believed:* that the fit's direction holds strength
and only its length is in question, because Rarog's own cycles gained with
bounded moves (RAR-E60, RAR-E61). *What was wrong:* those cycles moved
weights a static fit had set. These seeds were set by games, and a move
toward the results' optimum leaves the games' optimum at once. The competing
explanation (1) of the registration is what the read supports. The named
failure mode, every arm within ±7 of zero, was wrong as well: the read
resolved, against the arms. *Not separated:* whether the search's margins,
fitted to the seeds (explanation 3), carry part of the loss. A step of 2.5
units moves no margin's population far, which speaks against it; no read
here tests it. *Seen and not tested:* the tempo, the one free weight every
margin meets, moves from 28 to 34 or 35 in all three linear arms.

**Lesson, conditional.** For weights fitted by games, held-out loss on game
results does not rank candidates by strength, on the engine's own games or
on a field's, and a prior toward the seeds does not make the step safe. A
dose read of 3,000 games an arm settled in under three hours what a gate of
the best static cell would have spent a night on.

**Retry trigger** (ledger, section 9): a static fit of these weights on game
results again only as a new registration with a changed hypothesis about the
direction. A stronger prior, a smaller free set or a second pass on the same
rows is not one. The margin block of PROCESS's *Evaluation change under a
fitted search* was not run: no gate 1 was played, and whether a block is
worth its 60,000 games on an arm that lost its dose read is the maintainer's
decision, a new registration if taken.

**Artifacts.** `local/tools/results/rar-e84-fit/` (every cell's vector,
report and moves), `local/tools/results/rar-e84-dose-<arm>/` (the games),
`local/analysis/artifacts/e93-cycle1-2026-12-20/` (the drivers, the field
filter, the explosion read and their logs). The candidates' commits lived in
throwaway worktrees and are not kept; each vector's bytes are, and
`tools/texel/bake_params.py` rebuilds a candidate from one.
