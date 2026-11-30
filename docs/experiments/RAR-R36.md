# RAR-R36 — D.11.3.4: the clock's three inert constants at values of Rarog's own choosing (`TmEvalFloor` 8,500, `TmHardScale` 7,000, `TmCyclicHardScale` 40,000), read for harm at `3+0.03` and, for the first time, at a `movestogo` control (`40/10`, and `40/1` for time losses), on one tune build of `6ec971d` — REGISTERED 2026-11-30, before any game

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, before any game.
  The maintainer runs the three reads from their own terminal.
- **Kind:** PLAN D.11.3.4's remainder, after RAR-R35 fitted and baked the
  clock's other 19. Three harm reads and a time-loss check, not a fit: the
  maintainer decided on 2026-11-30 that the three constants a game tune
  cannot see take values of Rarog's own choosing, each verified to cause no
  harm, and that `TmCyclicHardScale`, which only `movestogo` reaches, is
  read at such a control because CCRL's 40/15 sends it.
- Disposition: retained — A +1.0 [−6.5, +8.6] Elo at `3+0.03`, B +0.5 ± 8.2 at `40/10`, C −3.5 ± 20.9 at `40/1`; B's twelve time losses were traced to the host (below), so D.20 closed `NO_CHANGE`; all three values baked (`TmEvalFloor` and `TmHardScale` in `1ea53c3`, `TmCyclicHardScale` 4.0 in `fec8f22`).
- **Inherits:** RAR-R35 (the activation read at `10000+100`: `TmEvalFloor`
  binds on 0.1% of iterations even two steps up, `TmHardScale` never ends a
  search, `TmCyclicHardScale` acts only under `movestogo`); D.9.3's record
  (`analysis/d9_tablebase_policy_2026-11-25.md`, *The cost in games so
  far*: hard-limit stops on about 0.1% of the kernel's moves at `3+0.03`);
  Stockfish `4d65257b` (2026-09, cyclic-control time losses: 557 at `40/1`
  and 116 at `40/10` before its fix).

## The values (chosen, not fitted)

| Constant | Present | Chosen | Why this value |
|---|---:|---:|---|
| `TmEvalFloor` | 8,642 (0.8642) | **8,500** (0.85) | The score-stability factor reaches its floor only after the score has held for about eleven iterations (1.2990 − 0.0408·k), which no search at `10+0.1` did; it acts at long controls. A round value, 1.6% lower, inert where it is read. |
| `TmHardScale` | 7,281 (0.7281) | **7,000** (0.70) | The sudden-death hard bound's share of the clock. No ordinary search comes near it (the mean `10+0.1` search spent 335 ms against about 7 s); it ends the rare search that stalls (D.9.3's class), where a lower cap costs that move less of the clock. |
| `TmCyclicHardScale` | 50,000 (5.0) | **40,000** (4.0) | Under `movestogo` the hard bound is this multiple of the move's base, capped by the clock; at 4.0 it reaches the whole remaining clock only in the last four moves of a period, not five. |

## Binary

`tools/test_engines/rarog-d1134b-tune.exe`, built by `./tools/build_test.ps1
-Suffix d1134b -Tune` from the clean tree at `6ec971d` (engine source
`6d73423`, RAR-R35's baked clock), `cargo xtask build --tier pext --nopgo
--features tune`; `id name Rarog dev-20261130-6ec971dc`; SHA-256
`c5f0cf53562d87de01b1190901074593e6c60bb0250864b06fb168becfc2833b`; its sidecar
records `bench 13` **3,694,298**. Every arm of the three reads is this binary:
`d1134pick` plays the chosen values, `d1134baked` the defaults.

## The reads

| Part | Runner | Control | Games | Arm A options | Seed | Directory |
|---|---|---|---:|---|---:|---|
| A | Colosseum, `-CategoricalTuneBuild` | `3+0.03` | 2,000 | `TmEvalFloor=8500`, `TmHardScale=7000` | 2026113001 | `tools/results/rar-r36-a` |
| B | fastchess (`tools/sprt.ps1 -Mode fixed -CategoricalTuneBuild`) | `40/10` | 2,000 | the three | 2026113002 | `tools/results/sprt_d1134pick_vs_d1134baked_<stamp>.*` |
| C | fastchess, as B | `40/1` | 400 | the three | 2026113003 | as B |

- Hash 64, one thread, the UHO book, no adjudication, each runner's 20 ms
  margin. A is `3+0.03` because the hard bound binds most at short clocks;
  `TmCyclicHardScale` is not set in A, where it cannot act.
- **B and C are the first `movestogo` games Rarog has played.** Colosseum CLI
  0.5.0 has no moves-per-period clock (a feature request is the
  maintainer's); fastchess sends `movestogo` (a two-game `40/1` smoke on
  2026-11-30: `go wtime 1000 btime 1000 movestogo 40`, counting down).
- **Hours:** A about 25 minutes; B about 1.5 hours (the kernel's games run
  about 73 moves a side, so about 18 s a side at `40/10`, 14 games at a
  time); C a few minutes.

## Rules (frozen)

1. **Harm, A and B:** the chosen values are kept unless the 95% interval of
   either read lies wholly below zero. That is RAR-R35's keep rule; it
   catches a true −15 Elo about nine times in ten. "Kept" means no harm
   shown, not a gain; with constants this rarely active, both reads are
   expected near zero.
2. **Time losses, B and C:** any time loss is a defect and is analysed
   before anything is baked. A loss by `d1134baked` is a defect of Rarog's
   `movestogo` path as it stands; it opens a repair step before the release
   whatever the values do. C judges no value: it is Stockfish's failing
   control, read for time losses only.
3. **Hard-limit stops, A:** each arm's moves that spent 65% or more of a
   clock of at least 500 ms (`analysis/artifacts/d93v-2026-11-26/scripts/hard_stops.py`),
   reported beside the Elo; they decide nothing.
4. If rules 1 and 2 hold, the three values are baked into the defaults and
   D.11.3.4 closes.

## Prediction (frozen 2026-11-30, before any game)

- **A:** 0 Elo, 80% band [−6, +6]; kept (0.9). Hard-limit stops about 0.1%
  of moves in each arm, the difference not resolved.
- **B:** 0 Elo, 80% band [−8, +8]; kept (0.85). No time loss in either arm
  (0.75).
- **C:** at least one time loss in either arm (0.35).
- **Most likely failure:** a time loss at `40/1` or `40/10` from the
  `movestogo` path, which no Rarog game has exercised.

## Results (2026-11-30)

| Part | Games | Elo, 95% | Pentanomial | Time losses |
|---|---:|---|---|---|
| A, `3+0.03` (`rar-r36-a`, Colosseum, host 2.2%) | 2,000 | **+1.0** [−6.5, +8.6] (from the pentanomial) | 16, 183, 594, 193, 14 | none |
| B, `40/10` (fastchess, `sprt_d1134pick_vs_d1134baked_20261130_123920`) | 2,000 | **+0.5** ± 8.2 (fastchess) | 21, 208, 537, 215, 19 | **12**: 9 by `d1134baked`, 3 by `d1134pick` |
| C, `40/1` (fastchess, `..._123737`) | 400 | −3.5 ± 20.9 (fastchess) | 8, 45, 98, 41, 8 | none |

- **Rule 1 holds:** neither A's nor B's interval lies wholly below zero.
- **Rule 2 fires.** B's twelve time losses (0.6% of its games) are a
  defect of Rarog's `movestogo` path as it stands, not of the chosen
  values: the defaults lose nine of them. Read from the PGN
  (`period_use.py` in `analysis/artifacts/d1134-clock-2026-11-29/`):
  - each loser had spent the whole period, 10.02 to 10.19 s of its 10,
    eleven of the twelve with one to four moves to go and one with nine;
    its last moves took ordinary times (0.001 to 1.05 s): no stall, the
    clock ran dry. (Corrected 2026-11-30: the first reading,
    `period_use.py`, took each game's first comment as White's and 910 of
    the 2,000 games open with Black to move; `recheck_fen.py` reads the
    sides from `[FEN]`. It had read "ten of the twelve in the last one to
    five moves, 9.2 to 10.1 s".)
  - the likely mechanism, from the code: under `movestogo` the move's
    base is the whole average share (`main / movestogo` plus three
    quarters of the increment) and the five soft-limit factors, whose
    product averages above one, multiply it, so the engine overspends
    through the period. One loser averaged 0.32 s a move over 30 moves
    against a share of 0.25. Stockfish's cyclic budget gives a move 0.88
    of its share (`sf_19` `timeman.cpp`). Not yet tested by a change;
  - a host contribution is not excluded (the losses come in bursts,
    games 500 to 680, 982 to 989, 1,371 to 1,375), but none is needed to
    explain them. C's 25 ms a move showed none, which the engine's fixed
    reserves may explain (untested).
- **Hard-limit stops, A** (`hard_stops_plain.py`, D.9.3's 65% rule without
  python-chess, which the host's Python no longer has): `d1134pick` 100 in
  145,853 moves (0.069%), `d1134baked` 108 in 145,831 (0.074%), counts
  corrected 2026-11-30 with the sides from `[FEN]` (884 of A's games
  open with Black to move; the stops and rates were unchanged);
  RAR-R35's `3+0.03` read gives 0.084% and 0.085% by the same count.
- **Baked later the same day by the maintainer's decision:** `TmEvalFloor`
  8,500 and `TmHardScale` 7,000 (`1ea53c3`, `bench 13` unchanged), the two
  sudden-death values, which A cleared; `TmCyclicHardScale` 4.0 entered
  with D.20's repair (`c4fb29b`), read in RAR-R37.
- **Rule 4: nothing is baked.** The defect opens PLAN D.20, the clock under
  `movestogo`, before the release. `TmCyclicHardScale` is read again on
  the repaired budget; the two sudden-death values passed A and are the
  maintainer's to bake now or with D.20.
- **Calibration:** A's and B's Elo predictions held, and "kept" held by
  rule 1. "No time loss in either arm at `40/10`" (0.75) failed; "at
  least one at `40/1`" (0.35) did not happen. The miss is in mechanism:
  the losses came at the longer cyclic control, from the budget's shape,
  not from the short clock Stockfish's bug needed.


## The losses were the host's (2026-11-30)

- B's twelve forfeits fall in bursts of independent games losing on
  time within the same seconds (games' end times from the PGN): one at
  13:03:12, two at 13:06:59, three at 13:10:53 to 13:10:59, two at
  13:25:15 to 13:25:23, two at 13:43:08 to 13:43:24, one each at
  13:47:48 and 14:05:16 (UTC+1). Fourteen games on separate cores
  forfeiting together is a host-wide stall, not an engine's budget.
- Windows' logs show the host busy through the run: Windows Update
  (12:57 to 12:58), 1,422 Restart Manager events at 13:04, about 260
  Windows Installer actions from 13:14 to 13:19 (the maintainer
  uninstalling Python 3.11 and 3.12, which also removed `python-chess`),
  and System Restore points at 13:14, 13:16 and 13:18.
- Since then the old budget lost no game on time in 2,755 games (RAR-R37,
  RAR-R38), the host in ordinary use. What the budget does own is a thin
  margin: it ends a period with little clock, so a host stall then
  forfeits. It is not a defect on a quiet host. Rule 2's reading above
  is superseded; the hold on the bake is lifted, and the three values are
  Rarog's (Disposition).
- Lesson for unattended reads: no installs or updates on the host while
  a gate plays, and Windows Update and Defender checked idle first.
