# RAR-E87 — The evaluation tune's zero-game reads: the wire of every coordinate and rule 8's sweep of five — REGISTERED 2026-12-21

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent (PLAN E.9.5), before
  the tune build carries an evaluation option and before any reading. Zero
  games. The card is `analysis/e95_eval_tune_surface_2026-12-21.md`.
- **Kind:** a zero-game screen. Evidence layer: `bench 13` nodes at a fixed
  depth and WAC solved at 100,000 nodes. Neither is Elo. It decides whether
  E.9.5's tune is prepared and which coordinates it holds; it accepts
  nothing.
- Disposition: open — registered 2026-12-21; read once the tune build lists the evaluation's options.
- **Research question:** is each coordinate of the card's surface live in a
  search, and does any of five show curvature at a fixed budget?
- **Hypothesis and competitors:** the card's.

## Binary

`./tools/build_test.ps1 -Suffix e95sweep -Tune` from a clean tree at the
commit that adds the options: pext without PGO. Its `bench 13` at its
defaults must read **1,951,663**, and its listing must hold an `Ev` option
for each coordinate of the card's table with the seed as its default. Its
SHA-256 is recorded before any reading, and every read below uses that one
file. If E.9.4 has landed a cell by then, the head and its fingerprint are
that head's, and each landed family's scale joins the wire read.

## Read 1: the wire (frozen)

`bench 13` at each seed plus and minus its perturbation (two steps of a
sixteenth of the range, or the room it has), a fresh process each, 120
seconds at most.

- An option the binary does not list or refuses stops everything.
- A coordinate whose two readings both equal the fingerprint is dropped and
  named: a lever that moves no decision of two million nodes is not found by
  60,000 games.
- A reading past 120 seconds is a runaway tree. It is named, and RAR-R45's
  growth read is run at that setting before any smoke.

## Read 2: PLAN rule 8's curvature sweep (frozen)

Five coordinates at 0.5, 0.75, 1, 1.5 and 2 times the seed, rounded half to
even: `EvFamilyScale8` (the king's terms), `EvFamilyScale7` (mobility),
`EvTempo` (the one weight every margin meets), `EvLazyThreshold` (the gate
of the short path) and the endgame half's scale. At each, `bench 13` and WAC
solved at 100,000 nodes (`local/tools/diag/fixed_budget_probe.py`). The
floor is the range of WAC at the seed and one unit either side of each
coordinate, read first. *Flat:* the five points' range within the floor.
*Curved:* otherwise, and the maximum only at interior points. *Monotone:*
otherwise.

**Rule.** Any curved coordinate opens the tune's preparation. Flat or
monotone on all five: by PLAN's rule E.9.5 closes `NO_CHANGE`.

**Said before the reading.** WAC counts tactics found at a fixed budget, and
a larger king term finds more of them, so the king's scale can read monotone
upward with no gain in games; and "curved" fires by chance in three cases of
five once a line passes the floor. If the rule closes the leaf, the agent
brings the maintainer both reads before it is closed.

**Stop rule:** each read once on this binary. No coordinate, point or line
is added after a reading is seen.

## PRE-REGISTERED PREDICTION (frozen 2026-12-21)

| Reading | Prediction |
|---|---|
| Coordinates of the surface that move the bench | 52 of 58, 80% band 46 to 57 |
| No reading runs past 120 seconds | 0.6 |
| The floor, WAC's range | 6, 80% band 3 to 10 |
| At least one of the five curved | 0.8 |
| The king's scale reads monotone, best at 1.5 or 2 | 0.5 |
| `EvLazyThreshold` curved | 0.4 |

- *Basis:* RAR-S149's wire (159 of 160 live, no runaway) and floor (9);
  RAR-S145's sweep, where the lazy gate read curved on another search; the
  rare patterns behind some coordinates (opposite bishops, a pawnless side),
  which 40 positions may not reach.
- *Most likely failure:* a perturbed king danger sends a decided position's
  tree past the limit.
- *Expected Elo:* none; no game is played.
