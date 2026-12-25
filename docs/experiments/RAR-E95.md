# RAR-E95 — Is the static fit's loss the search's fit to the port's values? RAR-E92's candidate against the port, both on a search whose 159 fitted constants are back at their seeds, 3,000 games — REGISTERED 2026-12-25, before either build; PLAYED 2026-12-25: −22.6 ± 8.1 Elo, the same as with the search fitted

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-25 by the agent (PLAN E2.2.3, before
  tier 1), before the builds and before any game. The match is the agent's
  run on the maintainer's word of that day.
- **Why:** every static fit of the evaluation on `hce-v7-tb` has lowered
  its loss and lost games (RAR-E84, RAR-E92: −24.9 ± 7.9 at 1.37% less
  loss). The start and the target are excluded (RAR-E84 against RAR-E92;
  PLAN E2.2.2). Two causes are not: the rows the fit sees (RAR-E96) and
  the search, 159 of whose constants RAR-S149 fitted by games on the
  port's values, where only the 65 margins have ever been refitted to a
  changed evaluation (RAR-E89, about +1.7). An adversarial review of the
  evaluation's card asked for both reads before any tier is fitted
  (`local/analysis/artifacts/e2-adversarial-2026-12-25/review-1.md`).
- **Baseline / candidate:** the port's weights and RAR-E92's candidate's
  (`analysis/arm_patches/rar-e92-neutral-fit.patch`), each a `tune` build
  of the same engine source (as at `a56803f`, the release's search and
  evaluation form), with every one of RAR-S149's 159 coordinates set by
  option to its seed, the value before that fit
  (`tools/spsa_configs/config_e17fit.json`).
- **Binaries:** `python tools/build_test.py <suffix> --tune --source <a
  throwaway worktree>`, pext without PGO. At their defaults the port's must
  read `bench 13` **1,951,663** and the candidate's **2,565,706**; with the
  seeds set both must read one count each, recorded with the hashes before
  the match. A wire read first: the 159 options are accepted and the count
  moves.
- Disposition: observation — played 2026-12-25: RAR-E92's candidate reads **−22.6 ± 8.1 Elo** against the port with the search's 159 fitted constants at their seeds, where it read −24.9 ± 7.9 with the search fitted; by the frozen use the search's fit to the port's values is not the cause of what a static fit loses.
- **Kind:** an observation that splits a loss. It accepts nothing.
- **Conditions:** 3,000 games at `3+0.03`, one thread, Hash 64, the paired
  book, no adjudication, no tables, the pinned Colosseum CLI's automatic
  placement, seed 2026122521, `local/tools/results/rar-e95-seeds`, on an
  idle host.

## Use, frozen

`R` is the candidate's Elo against the port with the search at its seeds.
The same pair with the search fitted read −24.9 ± 7.9 on PGO builds; the
difference of two such reads has a 95% interval of about ±11.

- **`R` at or above −12:** half or more of the static fit's loss is the
  search fitted to the port's values. The evaluation's tiers are then read
  under a search refitted to them, not only its margins, and PLAN's prior 7
  is corrected.
- **`R` at or below −20:** the search's fit is not the cause.
- **Between:** not settled by this read.

## The four questions

- **Mechanism.** A search fitted by games to one evaluation's values may
  punish another's. Evidence that it is active: none direct. RAR-S150's
  fit gained 29.3 ± 4.9 on the port, and 94 of its 159 constants are
  reductions, histories and ordering, which no evaluation change has been
  followed by a refit of.
- **Interactions.** With its constants at the seeds the search is weaker
  for both sides by about what the fit gained; a `tune` build has no
  profile and is slower than the gate builds. Both fall on both sides.
- **Invariants.** One engine source, two weight vectors, one set of
  options for both.
- **Falsifier.** The read itself.

## PRE-REGISTERED PREDICTION (frozen 2026-12-25)

80% bands.

| Reading | Prediction |
|---|---|
| `R` | −20 Elo [−32, −8] |
| `R` at or above −12 | 0.2 |
| `R` at or below −20 | 0.5 |

- *Basis:* the four margin blocks after an evaluation change returned
  about 6 Elo pooled (PLAN's prior 7), and the two vectors' values
  correlate 0.98 on the fit's rows; against that, the review's point that
  the larger part of the fit was never tested this way.
- *Most likely failure:* the read lands between the lines and settles
  nothing.

**Stop rule:** one match. Nothing is added after a game is seen.

## AMENDMENT 1 — 2026-12-25, before any game

**The binaries are gate builds with the seeds written into the source,**
not `tune` builds with the seeds set by option. The harness refuses two
different `tune` builds against each other ("a tune build plays only
against itself, by its options"), which the registration did not know.

What had been seen: both `tune` builds were made and read at their
defaults and at the seeds, no game. The port's reads `bench 13` 1,951,663
and, with the 159 seeds set, **2,817,446**, the count RAR-S150 records for
the unfitted port; the candidate's reads 2,565,706 and, with the seeds
set, **2,292,693**. All 159 options were accepted.

So: each of the two worktrees gets RAR-S149's seeds as the defaults of
`src/search/params.rs` (the 159 values of
`tools/spsa_configs/config_e17fit.json`, nothing else), committed there,
and `python tools/build_test.py <suffix> --source <it>` makes a PGO `pext`
build. Each must read the count its `tune` build read with the seeds set,
2,817,446 and 2,292,693, before the match. The conditions, the use and the
prediction stand. The reference of −24.9 ± 7.9 was read on builds of the
same kind, which removes one of the two differences the registration
named.

## RESULT — played 2026-12-25: −22.6 ± 8.1 Elo

Evidence layer: Elo in games on the clock at `3+0.03`, one thread, PGO
`pext` builds, Colosseum's figures. Played by the agent, 21:13 to 21:45
UTC, seed 2026122521, 15 games at once, complete, the host 0.8% busy at
the start.

**The binaries,** by Amendment 1: `rarog-e95seedcand-pext-pgo.exe`
(SHA-256 `12445679…6ABA859B`, `bench 13` **2,292,693**) and
`rarog-e95seedport-pext-pgo.exe` (`30EF19C1…5B4101AF`, **2,817,446**),
each the count its `tune` build read with the 159 seeds set; the port's
is the count RAR-S150 records for the unfitted port. *Recipe:* the engine
source as at `a56803f`; for the candidate
`analysis/arm_patches/rar-e92-neutral-fit.patch` over it; then in both the
159 values of `tools/spsa_configs/config_e17fit.json` written as the
defaults of `src/search/params.rs` (142 of them differ from the fitted
ones).

| | |
|---|---|
| `R`, the candidate against the port, the search at its seeds | **−22.6 ± 8.1** (from −30.7 to −14.5) |
| nElo | −34.9 ± 12.4 |
| Games | 3,000: 798 won, 1,209 drawn, 993 lost |
| Pentanomial | 99, 397, 647, 314, 43 |
| Faults, time losses | none, none |
| Speed | 2.556 against 2.569 million nodes a second |
| The same pair with the search fitted (RAR-E92) | −24.9 ± 7.9 |

**By the frozen use: at or below −20, the search's fit is not the cause.**
The difference from the fitted read is +2.3 with about ±11. Whether its
159 constants are the port's fitted values or the seeds, the independent
weights stand the same distance below the port's. What a static fit of
the evaluation loses is in the evaluation.

**What it does not show.** Why. The rows the fit sees are RAR-E96's to
read. And it does not say the search needs no refit to a new evaluation:
both arms here are equally unfitted.

## Calibration

| Prediction | Read | |
|---|---|---|
| `R` −20 Elo [−32, −8] | −22.6 | inside |
| At or above −12 (0.2) | no | |
| At or below −20 (0.5) | yes | |

- *Sign, magnitude and mechanism* as predicted: PLAN's prior 7 (the
  search's fit depends little on the evaluation it was made on) held on
  the part of the fit no margin block had tested.
- *Most likely failure,* a read between the lines, did not happen, though
  the interval reaches −14.5.

**Retry trigger:** closed.

**Artifacts:** `local/tools/results/rar-e95-seeds` and
`local/analysis/artifacts/e2-method-reads-2026-12-25/` (the runner, the
seeds' baker, the logs).
