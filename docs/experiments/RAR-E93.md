# RAR-E93 — PROCESS's margin block on RAR-E92's candidate: how much of independent weights' 25 Elo is the search's margins — REGISTERED 2026-12-25, not started; WITHDRAWN 2026-12-25, never run

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.1), after
  RAR-E92's match and before any build or reading of its own. Whether it runs is the
  maintainer's decision; the tune and every match are the maintainer's.
- **Baseline / candidate:** RAR-E92's candidate, the port's form with its
  weights fitted from a neutral start, −24.9 ± 7.9 Elo against 2.9.0; the
  search's 65 evaluation-coupled margins are then refitted to it.
- **Binary, not built yet:** RAR-E92's recipe
  (`analysis/arm_patches/rar-e92-neutral-fit.patch`) committed in a throwaway
  worktree, then `python tools/build_test.py e93margins --tune --source <it>`:
  `tools/test_engines/rarog-e93margins-tune.exe`, `pext` without PGO. Its
  `bench 13` at its defaults must read **2,565,706**, RAR-E92's. Its hash is
  recorded before any reading, and every read below and the tune use it.
- Disposition: withdrawn — 2026-12-25, never started: no build, no reading and no game. The maintainer left the decision to the agent, which withdrew it on the case below; E2.4 refits the search on the final evaluation.
- **Research question:** of the 24.9 Elo that independent weights lost, how
  much is the search's margins, fitted to the port's evaluation, meeting
  another one?
- **Use.** It sizes the finishing tune of E2.2.2: what the margins return, that
  tune need not find in the evaluation's own constants. It accepts nothing and
  the vector lands nowhere, so PROCESS's gate 2 is not part of it.

## The case against running it

RAR-E89 ran this block, these 65 coordinates and seeds, on a static fit that
had lost 21.7 ± 7.8. After 60,000 games the pair still read −20.0 ± 9.7: 1.7
Elo returned, with about ±12 on the difference. Its retry trigger says the
block is not repeated on a fitted evaluation that lost its first read, but
follows an untuned read at or above the head or waits for the joint fit
(E2.4). RAR-E92's candidate lost as much, by the same kind of fit, and its
scores have the port's size and correlate 0.995 with them.

What differs is thin: no weight here started at the port's value, and the
tree read was flagged at ×0.940 (Lb's was too, at ×1.069). PROCESS calls for a
block after a failed first read; that is why it is prepared. **The agent
recommends leaving it unrun:** its first checkpoint costs about 11 to 13 hours,
its likeliest answer is the one RAR-E89 gave, and E2.4 refits the whole search
on the final evaluation in any case. *What would change that:* a form of
Rarog's own that reads near the port and is flagged, which gets this block on
its own numbers.

## The four questions

- **Mechanism:** the margins compare a static evaluation with a search value,
  alpha or beta; one whose errors differ makes a fitted margin prune too much
  or too little. Evidence that it is active here: the tree flag alone.
- **Interactions:** the margins, the correction histories and the aspiration
  window move together, so all 65 are in one tune; the evaluation's weights
  are fixed (PLAN rule 2).
- **Invariants:** no search structure changes; each option stays inside its
  declared range; the explosion read is repeated under theta.
- **Falsifier:** the return read below.

## Surface (frozen): PROCESS's block, 65 coordinates

`tools/spsa_configs/config_e92margins.json`, with `fixed_e92margins.json` (Hash
64, Threads 1, MultiPV 1): RAR-E89's 65 names, each seed and range read from
`src/search/params.rs` at this registration, the step a sixteenth of the range
and at least 1. They came out equal to RAR-E89's, all 65.

## The run (frozen)

1. **Before a game:** the wire, `bench 13` at each seed plus and minus its
   perturbation; an option refused stops everything, and a coordinate that
   moves nothing is named and stays. Then 4 iterations as a smoke, seed 7,
   read for faults only. PLAN rule 8's sweep is not repeated: it is
   RAR-E89's on the same seeds and stopped nothing.
2. **The tune:** rule 7c's shape unchanged, `3+0.03`, 30 games an iteration on
   15 slots, two-step perturbation graded by room, `r_end` 0.00155,
   checkpoints at 2,000 iterations and every 1,000, ceiling **6,000**
   (180,000 games), the pinned Colosseum CLI 0.7.0, seed 2026122511,
   `local/tools/results/rar-e93-block`. Quiet stops it, and theta is that
   checkpoint's rounded centres; a centre at a rail with its z outward past
   the line stops it for a new registration; faults stop for the maintainer,
   who may stop it at any checkpoint.
3. **After the stop:** the audit and the explosion read under theta.
4. **The return read:** theta against the defaults on the tune binary, 3,000
   games at `3+0.03`, seed 2026122512, `local/tools/results/rar-e93-return`,
   standard error about 3.7 Elo.
   - **+13 or more:** at least half of the loss is the margins'. The
     finishing tune is sized to what is left, and each form's dose read in
     E2.2.3 names the margins as part of its loss.
   - **Below +13:** the margins do not carry the loss, and the finishing tune
     is sized to all of it. A true 22 reads below the line about once in a
     hundred, a true 6 above it about three times in a hundred.
5. **The second read,** only after a return of +13 or more: the candidate with
   theta baked, a PGO build, against 2.9.0, 3,000 games, seed 2026122513,
   `local/tools/results/rar-e93-second`. It says where the pair stands and
   accepts nothing.

**Stop rule:** one tune, one return read, at most one second read. Nothing is
added after a game is seen.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands, for the run if it is made.

| Reading | Prediction |
|---|---|
| The tune build's bench is 2,565,706; the wire moves at least 63 of 65 | 0.9; 0.9 |
| Quiet at 2,000 iterations | 0.4 |
| The tune's own read of its gain at the stop | +9 Elo [+1, +17] |
| **The return read** | **+3 Elo** [−4, +11] |
| +13 or more | 0.05 |

- *Basis:* RAR-E89's return of about 1.7 on a like candidate, its own read of
  +10.9 not borne out; the blocks before it, +19.3 ± 9.3 (RAR-E24) and
  −0.9 ± 9.0 (RAR-E25).
- *Most likely failure:* the return lands between +5 and +12, and neither
  account is settled.
- *Evidence layers:* the tune's figures only stop it; the return read is Elo
  between two settings of one binary.

## WITHDRAWN 2026-12-25, never run

No build, reading or game was made, so no prediction above was exposed and
none is calibrated. The maintainer left the decision to the agent on
2026-12-25. It is withdrawn on the case above and on what the ledger's four
blocks after an evaluation change returned, tuned margins against untuned:

| Record | The evaluation change | Returned, Elo |
|---|---|---|
| RAR-E24 | the surface refitted (C.2) | +19.3 ± 9.3 over 2,000 games |
| RAR-E25 | the king-safety unit (C.3) | −0.9 ± 9.0 over 2,000 games |
| RAR-S146 | the whole evaluation replaced by the port (E.4.4.4) | +5.9 ± 3.4 at an SPRT's stop, 14,156 games |
| RAR-E89 | the port's weights refitted on results | about +1.7, with ±12 on the difference |

Pooled by their errors that is +6.3 ± 2.9 Elo, and the four do not agree
among themselves (chi-square 10.5 on 3 degrees of freedom). A refit of the
margins to this candidate would cost eleven hours or more for a figure of that
size, on weights that land nowhere.

**Retry trigger:** RAR-E89's stands unchanged: the block follows an untuned
read at or above the head, or is part of E2.4's fit on the final evaluation.
The surface `tools/spsa_configs/config_e92margins.json` stays as the record of
what was registered.
