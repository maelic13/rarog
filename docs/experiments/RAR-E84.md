# RAR-E84 — Static cycle 1: the port's weights fitted on its own games, read as a dose against the seeds, then gated — REGISTERED 2026-12-21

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
- Disposition: open — registered 2026-12-21; the corpus is playing.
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
