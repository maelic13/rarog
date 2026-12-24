# RAR-M103 — Phase E's gate: the head against Stockfish 16 HCE on four threads (2,000 games) and at `40+0.4` (1,000), against the last classical Stockfish master (2,000) and Basilisk 1.13.0 (up to 20,000) at `3+0.03` (E.11.2) — REGISTERED 2026-12-23, before any game; READ 2026-12-24

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-23 by the agent, before any game but
  the wire's; the games are the maintainer's, one command overnight.
- Disposition: observation — all six reads are met: Rarog is above Stockfish 16
  HCE and, by this gate's rule, the strongest hand-crafted engine; it accepts no
  change to the engine.
- **Kind:** Phase E's gate (PLAN E.11.2), fixed matches head to head on the
  clock. Evidence layer: Elo of whole engines on this machine, no tables.
  It accepts no change to the engine.
- **Decided by the maintainer 2026-12-23:** E.11.1's meter and this gate are
  one run; the longer control is `40+0.4`; the match against the last
  classical Stockfish master is played; Basilisk's comes last and may be
  stopped when the PC is needed, the result then standing being the read.

## What the gate holds

| Read | Opponent | Control, threads | Games | State |
|---|---|---|---:|---|
| 1 | Stockfish 16 HCE | `3+0.03`, one | 4,000 | **met,** +28.6 ± 6.4 (RAR-M99) |
| 2 | Stockfish 16 HCE | `10+0.1`, one | 1,000 | **met,** +37.3 ± 11.2 (RAR-M99) |
| 3 | Stockfish 16 HCE | `3+0.03`, four each | 2,000 | played here, seed 2026122302 |
| 4 | Stockfish 16 HCE | `40+0.4`, one | 1,000 | played here, seed 2026122303 |
| 5 | `SF_classical` | `3+0.03`, one | 2,000 | played here, seed 2026122304 |
| 6 | Basilisk 1.13.0 | `3+0.03`, one | up to 20,000 | played here, seed 2026122305 |

*Reads 1 and 2 are not played again.* They were registered as the meter
and not as the gate, on `7f8d772`. The head since then has the same tree and
the same evaluation and is about 5% faster (RAR-P83), and both intervals
are far from zero, so a second run could only repeat them.

## Arms

- **`e11head`:** `tools/test_engines/rarog-e11head-pext-pgo.exe`, `master`'s
  engine at `b312a05` built at `8d2b679` (SHA-256 `1D05DCA5…FC6DCF8B`,
  `bench 13` 1,951,663, rustc 1.100.1).
- **`sf16hce`:** `D:/chess/engines/stockfish-16-x64-bmi2-classical-pgo.exe`
  (`041396A4…774D25442`), `Use NNUE=false`, RAR-M89's and RAR-M99's file.
- **`sfclassical`:** Stockfish's master at the `SF_classical` tag
  (`9587eeeb`, 2020-07-30, the last before its network), built for this
  read: `D:/chess/engines/stockfish/stockfish-classical-9587eeeb-x64-bmi2-pgo.exe`
  (`3A3995C5…914402EC50`). Its `bench`, 4,746,616, is the figure in its own
  commit. Recipe: `git archive 9587eeeb`, then `make profile-build
  ARCH=x86-64-bmi2 COMP=clang` with MSYS2's clang 23.1.8 and
  `LDFLAGS=-static`, an empty `libatomic.a` standing for the library that
  toolchain lacks. A g++ 16.2.0 build of the same source was 2.1% slower
  (`sfclassical-nps.txt`), so this one plays. Its options at their defaults.
- **`basilisk1130`:** `D:/chess/engines/basilisk/basilisk-1.13.0-windows-x64-pext.exe`
  (`540021C6…70FC4753F7`), the maintainer's build of the release. *Checked:*
  its instructions are those of Basilisk's own recorded PGO build of
  1.13.0 (`50D24DB1…`) but for the text of the build's date
  (`code_compare.py`), so it is as fast as that one.

**Conditions,** RAR-M99's: Hash 128, a 2,000 ms margin, `Move Overhead`
10, the UHO book in random order, paired openings, no adjudication, no
tables, Colosseum CLI 0.7.0. One thread: 15 games at once. Four threads:
three games at once, four physical cores each, one logical CPU a core.

## Rules (frozen)

1. **Reads 3 to 6 are each met when the 95% interval of the runner's Elo
   lies wholly above zero.**
2. **Above Stockfish 16 HCE:** reads 1 to 4 all met. This is the phase's
   goal, and a miss is the maintainer's to answer: E.11.1's levers for
   four threads or the clock, or the line closed with the shortfall named.
3. **The strongest hand-crafted engine:** rule 2 with reads 5 and 6 met. A
   miss of either changes what may be said and not whether E.11 closes:
   without read 6, Rarog is above Stockfish 16 HCE, and Basilisk's
   standing is what the interval says.
4. **Read 6 is read once,** at 20,000 games or where the maintainer stops
   it. *The stop is for the PC and not for the score,* so the interval at
   the stop is the read's. A result seen while it plays decides nothing.
5. **Validity:** the runner's allowance of faults and time losses. A read
   over it goes to the maintainer and says nothing until explained. An
   interrupted read resumes at its seed by the same command.

*Why read 6 is a fixed match and not an SPRT* (the maintainer asked for
either): the shared tool plays an SPRT only between builds of one
compiler, a guard kept for tonight. The two answer the question alike.
On the prior of RAR-M101, +5.0 ± 9.5, the lead is shown with a chance of
0.65 by 20,000 games and of 0.70 by `[0,3]` within 40,000.

*The explosion read* PLAN asks for at E.11 is RAR-E90's of this day: the
head's tree, on RAR-R45's 280 positions, no finding.

**After the games, zero games more:** `read_games.py` of RAR-R56 on reads 2
and 4 for the long think at a longer control; the display's fit and the
conversion figures of E.12.1.

## RESULT — played 2026-12-23 and 24, read 2026-12-24: every read is met

| Read | Opponent, control | Games | W / D / L | Elo | Predicted, 80% | |
|---|---|---:|---|---:|---|---|
| 3 | Stockfish 16 HCE, `3+0.03`, four threads | 2,000 | 673 / 968 / 359 | **+55.0 ± 8.6** | +28 [+5, +50] | met; above the band |
| 4 | Stockfish 16 HCE, `40+0.4` | 1,000 | 319 / 519 / 162 | **+55.0 ± 10.8** | +38 [+15, +60] | met; inside |
| 5 | `SF_classical`, `3+0.03` | 2,000 | 791 / 842 / 367 | **+74.8 ± 9.5** | +20 [0, +40] | met; above the band |
| 6 | Basilisk 1.13.0, `3+0.03` | 20,000 | 6,015 / 8,546 / 5,439 | **+10.0 ± 3.0** | +5 [−1, +12] | met; inside |

- **Rule 2:** with RAR-M99's reads 1 and 2, **Rarog is above Stockfish 16
  HCE,** Phase E's goal (given 0.82).
- **Rule 3:** with reads 5 and 6, **the strongest hand-crafted engine** (given
  0.4), on this machine, at these controls, without tables. No rating list
  has said so.
- **Rule 4:** read 6 ran to its 20,000 games; it was not stopped.
- **Rule 5:** no fault and no time loss by any engine in 25,000 games, every
  one with a normal end.
- **Neither falsifier fired:** four threads are far above zero, and the lead at
  `40+0.4` is not below the one at `10+0.1` (+37.3 ± 11.2, on a head about 5%
  slower).

*Calibration.* Two of four reads came out above their bands, both on
the head's side. Read 5's basis, the rating lists' distance, was the worst: a
listed distance between two versions of another engine says little about a
match with this one. The lead reads larger on four threads and with
more time than RAR-M99's, where I expected it to hold; the head's 5% of speed
since, about 8 Elo, is part of that.

**Speed in the games,** the opponent's nodes a second over the head's: 1.157 on
four threads, 1.148 at `40+0.4`, 1.146 against `SF_classical`, 0.944 for
Basilisk.

**The hosts and files:** run by the maintainer from 18:17 on 2026-12-23 to
08:09, by the two commands of this entry, stopped and resumed at read 4.
`local/tools/results/`, `games.pgn`'s SHA-256 beginning: `rar-m103-sf16-4t`
cc32747491d9d6df, `rar-m103-sf16-40` e07f510f0834ec05,
`rar-m103-sfclassical` a65a966321d4c21a, `rar-m103-basilisk`
935a288e487327d6.

### After the games, zero more (E.12.1, item 3)

**The long think at a longer control** (RAR-R56's trigger, its own functions on
read 4's games): 134 of 1,000 games had a search that spent its whole maximum
in a won ending. All 134 were won, and no game was lost on time. Nothing is
owed.

**Conversion,** by chance and not by game (RAR-E80's count,
`conversion_audit.py`): endings with a persistent piece up that were not won.

| Games | Rarog | Its opponent |
|---|---:|---:|
| Stockfish 16 HCE, four threads | 32 of 652, 4.9% | 39 of 370, 10.5% |
| Stockfish 16 HCE, `40+0.4` | 23 of 322, 7.1% | 23 of 173, 13.3% |
| `SF_classical` | 48 of 792, 6.1% | 36 of 359, 10.0% |
| Basilisk 1.13.0 | 526 of 6,196, **8.5%** | 248 of 5,114, **4.8%** |

Against Stockfish Rarog converts better than its opponent. **Against Basilisk it
converts worse, by 3.6 ± 0.9 points of a hundred,** which RAR-E80 saw against
1.12.0 (6.4% and 5.2%) and could not tell from chance. *What it is not yet:* a
defect. The count says that a piece up was not won, not that the position was
winning; Rarog may reach more piece-up endings that are drawn. At Basilisk's
rate about 225 more games would have been won, at most about 4 Elo here,
inferred. It is E2.2's, which rewrites the endgame knowledge.

**What the phase gained,** from accepted gates and registered reads:

| Step | Against | Elo at `3+0.03` | Record |
|---|---|---:|---|
| The evaluation in `sf_11`'s form, unfitted, in the old search | 2.8.0 | +79.4 ± 10.3 | RAR-E77 |
| That evaluation's margins fitted | its seeds | +5.9 ± 3.4 | RAR-S146 |
| The search rebuilt, unfitted | the head before it | −50.7 ± 9.1 | RAR-M96 |
| The board rebuilt | the board before it | +17.19% speed, no match | RAR-P80 |
| The rebuilt search fitted | its seeds | +29.3 ± 4.9 | RAR-S150 |
| The clock fitted | its seeds | +10.6 ± 4.8 | RAR-R53 |
| **The rebuilt engine** | the head before the rebuild | **+28.2 ± 8.6** | RAR-S151 |
| **The rebuilt engine** | 2.8.0 | **+129.5 ± 17.4,** at an SPRT's stop, which leans high | RAR-S151 |
| Speed | the engine before it | +5.01% speed, no match | RAR-P83 |

Against Stockfish 16 HCE 2.8.0 stood at −107.1 [−125.6, −89.1] (RAR-M95) and
the rebuilt engine at +28.6 ± 6.4 (RAR-M99). The steps have different
baselines and are not summed.

**The code,** `arch_census.py` at this head beside the review of 2026-11-01
(`analysis/engine_review_2026-11-01.md`):

| | 2026-11-01 | This head |
|---|---:|---:|
| Lines in `src/`, of them code | 29,190; 16,950 | 26,848; 16,077 |
| Files | 51 | 92 |
| Functions over 150 lines | 11 | 6 |
| The largest function | `negamax`, 1,662 | `search_node`, 1,113 |
| References to retired numbering | 193 | 1 |

Files: `local/analysis/artifacts/e11-gate-2026-12-23/` (`long_think.json`,
`conversion_opponents.json`, `arch_census.json` and their scripts).

## PRE-REGISTERED PREDICTION (frozen 2026-12-23)

| Read | Elo, 80% band | Met |
|---|---|---:|
| 3, four threads | +28 [+5, +50] | 0.87 |
| 4, `40+0.4` | +38 [+15, +60] | 0.93 |
| 5, `SF_classical` | +20 [0, +40] | 0.75 |
| 6, Basilisk 1.13.0 | +5 [−1, +12] | 0.6 |
| Above Stockfish 16 HCE; the strongest | | 0.82; 0.4 |

- *Basis:* read 1's +28.6 and RAR-M100's +17.6 in the field, plus about 8
  for the speed since; both engines share the thread design of one family
  (RAR-M97: 1.40 doublings for four threads); the lead did not shrink from
  `3+0.03` to `10+0.1`; for read 5 the rating lists' distance (RAR-M100);
  for read 6 RAR-M101.
- *Falsifiers:* read 3 under zero says the threads scale worse than
  Stockfish's; read 4 under read 2 by more than their combined interval
  says the lead fades with time, which rating lists would show.
- *Most likely failure:* read 6, a lead too small for its games.

**Exposure before this commit:** the wire's games (30 a pairing at
`3+0.03`, 6 on four threads), played to test the command: +120 ± 109 on
four threads, +12 ± 69 against Stockfish 16 HCE, +47 ± 62 against
`SF_classical`, and three starts against Basilisk between −59 and +70.
They say nothing and moved nothing here.

## The command

`local/analysis/artifacts/e11-gate-2026-12-23/run_e11.py`
(`ac1fa532…`), in this order: RAR-S152 (3 minutes), read 3 (1.7 h), read 4
(about 2.7 h, not measured before), read 5 (0.4 h), read 6 (3.9 h). Its dry
run passes on all five; stopped by Ctrl+C a run ended the queue at finished
games and the same command resumed it.

```powershell
.\.venv\Scripts\python.exe local\analysis\artifacts\e11-gate-2026-12-23\run_e11.py
```

## AMENDMENT 1 — 2026-12-23, maintainer: Basilisk's own reads before read 6

Made with read 3 finished, read 4 at about 700 of 1,000 games and seen, and
no game of reads 5 and 6 played.

- **Added between reads 5 and 6:** the five matches Basilisk 1.13.0 did not
  play at its release, registered in Basilisk's ledger as BAS-M48. They take
  about 5 h 45 min. Read 6 stays last.
- **The command** is `run_night.py` (`f7341012…`) in the same folder. It plays
  reads 4 to 6 through `run_e11.py`, unchanged, and passes over what is
  finished. Read 4 was stopped for it at 720 games and
  resumes at its seed.
- **Nothing else moves:** arms, controls, games, seeds, rules and predictions.
- **What it costs:** read 6 starts near 05:15 and not 23:35. If the PC is
  needed in the morning it stops earlier, and by rule 4 is read there.

```powershell
.\.venv\Scripts\python.exe local\analysis\artifacts\e11-gate-2026-12-23\run_night.py
```
