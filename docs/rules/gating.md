# Gating strength

A module of `AGENTS.md`, as binding as the core. Read it in full when any
line below applies; when unsure, read it.

- Scope: registering a strength experiment and deciding what accepts a change.
- Kind: playing-strength gate; a leaf at or entering `GAME_GATE`; any change to how the engine plays, a repair included, to settle what gates it.
- Paths: `src/`, `docs/experiments/`, `docs/EXPERIMENTS.md`.
- Before: choosing a bracket, cap, harm rule or tune; preparing a gate, fixed-read or SPSA command; writing that a change is accepted, kept, rejected or stronger.

## Gating

- The strength unit is one dependency-complete, locally fitted cluster;
  internal sub-steps get no gates of their own. Register it before any games
  as a ledger entry, `docs/experiments/<ID>.md` with its index row in
  `docs/EXPERIMENTS.md` (hypothesis, baseline SHA, gate, cap, stop rule), and
  never change bounds, cap, book or adjudication after seeing games.
- `[0,3]` nElo is the default bracket. Widen only for a genuinely large prior
  and say why; a wide bracket resolves a large effect fast (RAR-S57, `[3,10]`,
  2,838 games). Compute the games at the expected value from RAR-M10 first.
- A removal or simplification uses `[-5,0]` (`removal`). It accepts a true −2.5
  nElo half the time; the `[-1.75,0.25]` of before costs seven times as many games.
- A repair is a correction kept because it is correct, unless it costs strength. A
  change that claims strength is not one and takes `[0,3]`. (One rule with Basilisk
  since 2026-12-22; it replaces the 2,000-game fixed read and the long `[-5,5]`,
  which threw out a neutral repair one time in three.)
  1. It cannot change a move in the rated configuration, shown by the same bench
     and a check of what the bench does not reach, such as a static differential
     that confines it to its domain: no games.
  2. Its measured exposure, the share of recent gate games that reach it, is under
     2%: SPRT `[-5,5]` (`repair`) capped at 1,500 pairs. It rejects a true −10 nElo
     about half the time and a true −20 in 0.93 of cases.
  3. Anything else: SPRT `[-10,0]` (`notworse`) capped at 6,000 pairs. It rejects a
     true −10 nElo in 0.84 of cases, but lets a true −5 through two times in three.

  In 2 and 3, H1 and the cap keep the repair and H0 rejects it. The registration
  states the exposure.
- A correct repair that its gate rejects leaves `master`,
  but the revert never closes its defect: the defect stays open in its
  owner leaf, and a rework is registered as a new experiment, the repair
  with the named constants that were tuned around the defect refitted.
  That is a new registration, not a rescue inside the failed one
  (maintainer decision 2026-11-02).
- A null pair is owed only after a new host or a change of its scheduler or CPU
  topology, and the maintainer is asked first. A new version of the runner owes none.
- No compiler step, not even a patch release, falls between the arms of a
  measurement, except in a read that compares compilers.
- The runner plays the pentanomial GSPRT (`model=normalized`); the gap to
  fishtest is bounds and budget, not the test. A registered experiment names
  its runner and never changes it mid-way.
- High bounds reject small gains: a true +4 nElo reaches H0 under `[0,10]` in
  about 35k games and is accepted by `[0,3]` in about 47k (RAR-M10). That is
  overnight compute: budget the games, do not widen the bounds or poll.
- Bench and counter screens choose and explain candidates and never accept
  strength: only a registered SPRT accepts one (RAR-S64). Do not invent an acceptance rule after seeing a result; register a
  narrower bracket prospectively if small gains must be bankable.
- Node counts
  are not Elo: a +7.36% tree change measured −1.49 ± 2.87 Elo.
- An unresolved stop is not "probably fine": a high LOS on a point estimate is
  not evidence the mechanism works (RAR-S61, RAR-S64).
- SPSA is conditional (PLAN rule 4): first show activation, interaction and
  curvature with a zero-game sweep; a flat or monotone surface is evidence
  against the tune. A tune is one registered run read at checkpoints by
  its gradient test and stopped when quiet (PLAN rule 7c), never on a
  horizon chosen to fit the answer.
