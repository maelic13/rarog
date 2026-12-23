# RAR-E88 — Three fixed reads before the evaluation tune: the shortest fitted arm with its tempo put back, and the pawn-pair and piece-term cells played regardless of the time line — REGISTERED 2026-12-21; PLAYED 2026-12-21: no read above its line, the pawn-pair match stopped by the maintainer

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-21 by the agent on the maintainer's
  word of that day (PLAN E.9.3 and E.9.4.3), before the one new candidate is
  built and before any game. The agent prepares the reads; they are played
  when the maintainer starts them or tells the agent to.
- **Baseline / candidates:** the base is the head with the `relational`
  switch off, `bench 13` 1,951,663. Three candidates, each built from its own
  commit: **L7t**, RAR-E84's L7 vector with the tempo put back from 35 to the
  seeds' 28 and nothing else changed (SHA-256 `DB49C6F8…4D576A`; 459 of its
  lines differ from the seeds); **CP** and **CQ**, RAR-E86's pawn-pair and
  piece-term cells as rebuilt after the rework.
- **Binaries:** PGO `pext` builds by `tools/build_test.ps1`, `rustc 1.100.1`.
  The base is `rarog-e94base-pext-pgo.exe` (`DB439C84…536FF9`, built at
  `11f8bca`); CP is `rarog-e94cpr-pext-pgo.exe` (`2FD4A074…57AFE6`, `bench 13`
  1,817,918) and CQ `rarog-e94cqr-pext-pgo.exe` (`C1CC7DCB…C725D9`, 2,104,007),
  both built over `fc5ebec`. L7t is built over the registration's commit,
  whose engine inputs are `fc5ebec`'s, as `rarog-e93l7t-pext-pgo.exe`. With
  the switch off `11f8bca` and `fc5ebec` compile to the same instructions
  (RAR-E86, result 2).
- Disposition: no-change — played 2026-12-21: L7t −8.7 ± 7.1 Elo over 3,000 games, below its line of −5.4; CQ −5.9 ± 7.0 over 3,000, below zero; CP stopped by the maintainer at 2,077 games reported (−14.9 ± 8.9), a deviation from the registered 3,000; no cell is kept, the linear arms stay closed and nothing lands.
- **Research question:** (1) how much of L7's loss of 10.8 ± 7.2 Elo does its
  tempo carry? (2) played on the clock with their measured time cost, do the
  pawn-pair cells or the piece-term cells read above the base?
- **Hypothesis:** (1) the tempo is the one constant every margin of the
  search meets, the search was fitted to the seeds' 28, and a tempo moved by
  5 alone changes `bench 13` by 16% to 61% (RAR-E87); a part of L7's loss is
  the search's misfit to it and returns when it is put back. (2) A family
  that reads above the base while paying its time holds strength a scale on
  the tune's surface could size.
  *Competing:* (1) the tempo is a small part of what L7 moves (below) and the
  loss is the fitted direction itself, as RAR-E84 concluded; (2) the cells
  are fitted on game results as L7 was and lose as it did, before their time
  cost.

## What was read before this registration

Zero games; static scores are not Elo. On the 1,359,827 field rows the static
cycle dumped (`eval_shift.py`, from the side to move's view, the evaluation's
own units, a pawn 128 in the middlegame):

| Arm | Mean shift | Root-mean-square shift | The same with the mean out | Rows moved by over 20; over 50 | Dose read (RAR-E84) |
|---|---|---|---|---|---|
| L7 | +5.5 | 29.7 | 29.2 | 36.4%; 7.7% | −10.8 ± 7.2 |
| L8 | +5.0 | 45.9 | 45.6 | 53.5%; 20.9% | −13.3 ± 7.4 |
| Lb | +5.0 | 68.4 | 68.3 | 65.2%; 35.3% | −21.7 ± 7.8 |
| K | +1.2 | 47.2 | 47.2 | 18.1%; 7.2% | −1.3 ± 7.1 |

- **L7 is not a small change to what the search sees.** Its weights move by
  2.5 units root-mean-square, and the evaluation of a position by 30.
- The tempo's part is the mean shift: with it out, the root-mean-square
  falls from 29.7 to 29.2. It is the one part that moves every position the
  same way.
- The shift orders the three linear arms as the games did and fails on K,
  which moves the evaluation as far as L8 and reads level. No static measure
  here ranks the four arms.

## Before any game

1. **L7t is built** from a commit of its baked vector in a throwaway
   worktree, its sidecar not dirty and its `bench 13` recorded. The baked
   weight list reproduces the vector, and the head's the seeds'
   (`bake_params.py --check`, each).
2. **The explosion read and the tree read** of L7t against the base, by
   RAR-E84's rules. A finding or a flag is recorded and reported and stops
   nothing (the maintainer's instruction of 2026-12-20).
3. *Not rerun:* the field filter for L7t. L7 passed it by 17 standard errors
   and the read is a diagnosis, not a candidate for landing. CP and CQ
   passed every read of RAR-E86 and their builds are its own.

## The games (frozen)

Each through `tools/colosseum.ps1` on the pinned Colosseum CLI 0.6.0, one
thread, Hash 64, `3+0.03`, a 20 ms margin, 14 games at a time, the UHO book
in random order, no adjudication, no tables, `-ExpectBench` on both arms, the
base's binary as the base arm. L7t, CP and CQ, in that order, each against
the base: a fixed match of **3,000 games** (seeds 2026122171 to 2026122173,
directories `local/tools/results/rar-e88-<arm>`). A 95% interval is about
±7 Elo and the standard error about 3.7.

**What each read decides.** Nothing lands by this record and no gate follows
inside it.

- **L7t, the line −5.4 Elo** (half of L7's loss). At or above it the tempo
  carried at least half: the tempo is held in any later static fit, a linear
  arm with the tempo held may be read by a new registration, and the
  recommendation against a margin block on a fitted arm is reopened. Below
  it the fitted direction loses by itself: the linear arms stay closed under
  RAR-E84's retry trigger and no block is recommended. *Power:* a true 0
  reads below the line with probability about 0.07, and a true −10.8 above
  it about 0.07.
- **CP and CQ, the line zero.** A cell above zero keeps its families in the
  tree for E.9.5's tune, with one scale a family on the surface. A cell at
  or below zero sends its families to Phase H's list with their tables.
  With neither above zero E.9.4 closes `NO_CHANGE` and the `relational`
  feature's code leaves the tree. RAR-E86's time line stands: a cell lands
  only through its own gate, a new registration. *Power:* a cell truly at −4
  reads above zero with probability about 0.14.

**Stop rule:** each match once, 3,000 games. No arm, size or line is added
after a game is seen. A fault of the harness is handled by PROCESS's
*Harness* policy, by reference.

## PRE-REGISTERED PREDICTION (frozen 2026-12-21)

| Reading | Prediction, 80% band |
|---|---|
| L7t's `bench 13` | between the seeds' 1,951,663 and L7's 2,261,020: 0.5 |
| The explosion read finds nothing in L7t | 0.9 |
| L7t, Elo over the base | −7 [−14, 0] |
| L7t reads at or above −5.4 | 0.35 |
| CP, Elo over the base | −5 [−12, +3] |
| CQ, Elo over the base | −4 [−11, +4] |
| CP above zero; CQ above zero; either | 0.15; 0.2; 0.3 |

- *Basis:* the tempo is 3% of L7's squared shift, which speaks against it,
  and the one systematic part, which speaks for it; RAR-E86's predictions of
  −3 and −1 for the cells before their time, and a measured 1.05% and 1.55%
  of nodes a second at about 2 Elo a percent.
- *Most likely failure:* L7t reads within 3 Elo of its line and says
  nothing either way; a cell reads above zero by chance.
- *Evidence layers:* the static shift explains and predicts nothing by
  itself; the three reads are Elo on the clock at `3+0.03` and decide only
  what the section above names.

## RESULT 1 — the build and the reads before any game (2026-12-21)

Zero games. Node counts are not Elo.

- **L7t** is `rarog-e93l7t-pext-pgo.exe` (`D1C7B800…67DC0A`), built from its
  own commit over `446ef6f` in a throwaway worktree, not dirty. The baked
  weight list reproduces the vector and the head's the seeds'
  (`bake_params.py --check`, each).
- **`bench 13` is 2,667,423**: 37% over the seeds' and 18% over L7's, so not
  between them.
- **Explosion read: no finding.** No position is unfinished at depth 20, and
  none costs over 10 million nodes (the base has one).
- **Tree read: flagged.** To depth 12 the total is ×0.914 and the geometric
  mean ×0.940 against the base (L7's were ×0.968 and ×0.964); at depth 16
  ×0.972 and ×0.976. A flag rejects nothing.
- **The matches are prepared:** the harness's dry run of each passes its
  preflight (both fingerprints, the pinned runner, the resolved
  configuration); no game is played.

**Calibration.** The bench between the seeds' and L7's (0.5): false, it is
above both. The explosion read finds nothing (0.9): true.

**Artifacts.** `local/analysis/artifacts/e88-reads-2026-12-21/` (the static
shift, the drivers, the build's and the reads' logs),
`local/tools/results/rar-e88/L7t/vector.txt`.

## RESULT 2 — the games, played 2026-12-21: no read above its line

Evidence layer: Elo in games on the clock at `3+0.03`, PGO `pext` builds, one
thread, against the base. Colosseum's figures. The maintainer ran the driver.

| Arm | Games | Elo | nElo | Pentanomial | Line | Predicted, 80% band |
|---|---|---|---|---|---|---|
| L7t | 3,000 | **−8.7 ± 7.1** | −15.1 ± 12.4 | 31, 411, 689, 340, 29 | −5.4: below | −7 [−14, 0]: inside |
| CP | 2,077 reported, stopped | −14.9 ± 8.9 | −25.0 ± 14.9 | 46, 263, 480, 232, 17 | zero: below, not a full read | −5 [−12, +3]: below the band so far |
| CQ | 3,000 | **−5.9 ± 7.0** | −10.4 ± 12.4 | 31, 380, 733, 321, 35 | zero: below | −4 [−11, +4]: inside |

No fault and no time loss in any match. Manifests:
`local/tools/results/colosseum_match_rar-e88-{l7t_20261221_135720,cp_20261221_143216,cq_20261221_145636}.manifest.txt`.

**Deviation: CP was stopped by the maintainer** after seeing the runner's
progress, against the registered 3,000 games. The row is the runner's last
report; its checkpoint holds 2,083 scored games (532 wins, 934 draws, 617
losses) and no final report exists. To end above zero the 917 games left
would have had to score about +32 Elo. The stop is recorded as the
maintainer's decision; it is not a registered read, and its interval is not
one either.

**By the frozen rules:**

- **L7t is below its line.** The linear arms stay closed under RAR-E84's
  retry trigger, the tempo gives no reason to reopen them, and no margin
  block is recommended by this record.
- **Neither cell is above zero.** Their families go to Phase H's list with
  their tables, E.9.4 closes `NO_CHANGE`, and the `relational` feature's
  code leaves the tree (its last commit `fc5ebec`).

What the reads support, under these conditions:

- With the tempo put back the arm recovers 2.1 Elo of L7's 10.8, with an
  interval of about ±10 on the difference: nothing told apart from zero.
  Two matches of nearly the same vector read −10.8 and −8.7, so RAR-E84's
  loss was not a draw of the noise.
- CQ's read is about its measured time: 1.55% of nodes a second is near 3
  Elo, and the games show 2.42 against 2.46 million nodes a second. Its
  values are not told apart from level.
- CP's partial read is well past its time (1.05%, near 2 Elo). As far as an
  unfinished match says anything, the pawn pairs' values lose by themselves,
  as RAR-E84's fitted weights did.
- **Not tested:** whether a search fitted to a moved evaluation returns its
  loss. The tempo was the one cheap part of that question, and it is closed.

**Calibration.** L7t and CQ are inside their bands. "L7t at or above its
line" (0.35) is false; "a cell above zero" (0.3) is false. CP reads 10 Elo
under its prediction on an unfinished match: a miss in magnitude if the rest
had played the same.

**Artifacts.** `local/tools/results/rar-e88-<arm>/` (the games; CP's
directory holds a run that was stopped),
`local/analysis/artifacts/e88-reads-2026-12-21/`.
