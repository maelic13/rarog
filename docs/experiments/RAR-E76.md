# RAR-E76 — The evaluation port's parity instrument: what B.0's corpus leaves unrun in `sf_11`'s evaluation, a fixture that runs all of it, and the halfmove clock the donor reads

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** observed 2026-12-04, agent-run, zero games, a few hours of CPU. Not registered before its numbers: an observed record with no frozen prediction. It accepts nothing.
- **Kind:** research for PLAN E.4.4.0, the readiness of the parity port (E.4.4.1). The decisions drawn from it are in `analysis/e440_port_definition_2026-12-04.md`.
- Disposition: observation — B.0's corpus leaves six of `sf_11`'s drawing rules unrun; a tracked fixture of 6,081 positions runs every line and branch a pool of 356,719 does; `sf_11`'s evaluation reads the halfmove clock, and handing it clock 0 takes the kernel's `bench 13` on it from 9.9 times the head's to 1.36 times, while on the 200 game positions the tail RAR-O13 saw shrinks and does not go.
- **Research question:** PLAN held the port to the bridge's `donor-parity` table on B.0's 10,039 positions. Does that table exercise the donor's evaluation, and is the function it defines one Rarog's evaluator may compute?
- **Inputs:**
  - Stockfish at tag `sf_11` (`c3483fa9`; `tools/donor-eval/build_terms.sh` holds the full hash), read from `D:\code\stockfish`; its release binary `stockfish-11-x64-bmi2.exe` (`271B62DC…`).
  - B.0's corpus `local/tools/results/b0-20260913/scale_corpus.txt` (`783A2E5B…`, 10,040 positions, one in check); the kernel's game rows `local/analysis/artifacts/e40-2026-11-24/rows-s139.txt` (`901EF761…`, RAR-S139's games) and the donor arm's `rows-o13-sf11.txt` (`918F3B78…`, RAR-O13's).
  - The bridge DLL RAR-O13 recorded, `sf11_eval.dll` (`DE5387D5…`), and the bridge built at `ed73c361` with and without `clock0`; the head built at the same commit. All `pext`, not PGO, `rustc 1.100.1`.
- **Instruments** (`tools/donor-eval/README.md`, *The port's parity table*, has the recipe):
  - *The terms harness,* `local/tools/donor-eval/sf11_terms.cpp` (`3FDB0222…`), built by `build_terms.sh`: the tag's unpatched sources and its own FEN setter, writing each position's value, path, phase, scale factor and terms. Its gcov build gives the lines run and branches taken, a template's instantiations pooled and assertion lines left out.
  - *The pool,* 356,719 positions at clock 0, none in check (`pool.fens` `472299BB…`): B.0's 10,039; 162,928 of at most twelve men from the two sets of games, capped at 150 a material signature and stronger colour; 69,720 random placements of 109 signatures the tag's material table treats on its own; 114,024 with the men placed near the pawns, and one family written out; 8 built by hand from one rule's inequalities.
  - *The selection:* a base taken by rule (6,034), then one witness by bisection for each line or branch the base misses (47).
  - *The bridge's `clock0` feature* (`38192a5`): the donor is handed halfmove clock 0 whatever the board's.
- **Wires:**
  - The harness against the bridge's stored table on B.0's corpus (`sf11-final.tsv`, `423A1443…`): 0 of 10,039 values differ.
  - The bridge without `clock0` reproduces RAR-O13's `bench 11`, 3,391,781.
  - The scripts run again from `tools/donor-eval/parity/` reproduce the pool and the selected positions byte for byte.
  - `tree_ratio.py` (the table's arithmetic) on RAR-O13's stored runs returns its row: 1.004, 1.073, 1.217, 3.0%, 1.5%; the head and the bridge without `clock0`, run again, give RAR-O13's stored counts on all 200 positions.
  - `write_fixture.py` refuses a table with one value changed, and its check fails on one changed value and on a short table.
- **Limits:** line and branch coverage do not count table entries or value ranges: a wrong entry of a table passes unless some position reads it. The bench and the tree are node counts, not strength: nothing here says what the clock-0 function scores in games.

## Result

**Coverage of the tag's evaluation, branches never taken (lines never run):**

| Positions | `evaluate.cpp` | `pawns.cpp` | `material.cpp` | `endgame.cpp` | `bitbase.cpp` |
|---|---|---|---|---|---|
| B.0's corpus, 10,039 | 26 of 144 (41) | 0 of 56 | 2 of 74 | **139 of 371 (44)** | 0 of 64 |
| The pool, 356,719 | 26 of 144 (41) | 0 of 56 | 0 of 74 | 2 of 371 (0) | 0 of 64 |
| The fixture, 6,081 | 26 of 144 (41) | 0 of 56 | 0 of 74 | 2 of 371 (0) | 0 of 64 |

What the pool and the fixture leave is not reachable in Rarog: in `evaluate.cpp` the trace printer, its guard and Chess960's cornered bishop; in `endgame.cpp` two branches of `verify_material`, an assertion's helper. B.0's corpus leaves the drawing rules of KRPKR, KRPKB, KBPKB, KBPPKB, KNPK and KBPsK. Uniform random placement left 42 of those branches untaken, clustered placement and the family written out all but one, and the last needed the two hand-built positions.

**The fixture,** `tests/data/eval-parity-sf11-v1.tsv`: 6,081 positions; 4,897 on the full path, 301 by the lazy exit, 883 by a specialised value function. The bridge's DLL and the harness agree on every value; the release binary's `eval` command agrees to its printed precision on all 6,081, largest gap 0.0050 pawns. On the whole pool the DLL and the harness agree on all 356,719 (`pool-parity.tsv` `9A432925…`, `pool-terms.tsv` `E7641B9B…`).

**The donor is symmetric under colour flip** at clock 0: 0 of 356,719 pool positions differ from their flip.

**The clock.** `sf_11`'s `scale_factor` ends `sf = max(0, sf - (rule50_count - 12) / 4)` where no specialised scaling applied. On B.0's corpus, the FEN's clock against clock 0:

| Clock | Positions | Values that change | Mean change where it does | Largest |
|---|---|---|---|---|
| 0 | 2,979 | 0 | | |
| 1 to 8 | 6,030 | 3,809 (63.2%) | 6.9 | 94 |
| 9 to 15 | 457 | 314 (68.7%) | 20.4 | 90 |
| 16 to 27 | 221 | 126 (57.0%) | 30.5 | 163 |
| 28 to 59 | 225 | 72 (32.0%) | 72.2 | 339 |
| 60 and over | 127 | 29 (22.8%) | 122.5 | 409 |
| All | 10,039 | 4,350 (43.3%) | | |

In the donor's units. Rarog's evaluator may not read the clock: the transposition table stores the raw evaluation and is keyed without it (`evaluator_raw_eval_does_not_depend_on_the_halfmove_clock`, `a_stored_raw_eval_serves_any_halfmove_clock`).

**The kernel's tree with the clock taken from the donor** (one variable changed; `bench`, nodes):

| Kernel on | `bench 11` | `bench 13` | EBF at 13 | Position 15 | Position 39 |
|---|---|---|---|---|---|
| Rarog's evaluation, the head | | 3,694,298 | 2.324 | 205,051 | 634,883 |
| `sf_11`'s, the board's clock (RAR-O13's arm) | 3,391,781 | 36,676,948 | 2.381 | 18,751,821 | 14,644,419 |
| `sf_11`'s at clock 0 | 1,303,042 | 5,009,058 | 2.353 | 783,166 | 644,176 |

All forty bench positions differ between the two donor arms; the geometric mean of the per-position ratio at depth 13 is 0.856 for clock 0 over the board's clock, 1.369 for the board's clock over the head and 1.172 for clock 0 over the head.

**The same on RAR-O13's 200 game positions** (`tree_stats.py run`, `go depth 14`, Hash 64, a fresh process a position; geometric-mean ratio of positions visited):

| Arm | Depth 8 | Depth 11 | Depth 14 | Above 4x at 14 | Above 10x at 14 | Largest at 14 |
|---|---|---|---|---|---|---|
| `sf_11`'s, the board's clock, against the head | 1.004 | 1.073 | 1.217 | 3.0% | 1.5% | 126.9x |
| `sf_11`'s at clock 0, against the head | 1.026 | 1.054 | **1.164** | 2.5% | 1.5% | 27.8x |
| Clock 0 against the board's clock | 1.022 | 0.982 | 0.956 | 0 | 0 | 2.7x |

Depth 14 is read on 198 positions: position 34 timed out on every arm and position 91 on both donor arms. The head's run and the board's-clock run equal RAR-O13's stored runs at every depth on all 200. Summed over the 198, depth 14 costs the head 25,735,029 positions visited, the board's-clock arm 53,427,048 and the clock-0 arm 36,304,344.

Every position above four times the head's at depth 14 on either arm:

| Position | FEN's clock | Men | Board's clock | Clock 0 | |
|---|---|---|---|---|---|
| 170 | 7 | 8 | 126.9x | 0.5x | `8/2p1N3/7p/6k1/1r4P1/1P6/4K3/8 w` |
| 53 | 7 | 8 | 58.0x | 27.8x | `7R/6P1/5n2/6kP/8/8/1b2KP2/8 w` |
| 192 | 0 | 3 | 12.5x | 12.5x | `6K1/8/5k2/8/8/8/4R3/8 b` |
| 84 | 0 | 7 | 8.5x | 13.6x | `8/8/8/1k6/p5QP/8/1r1pK3/8 b` |
| 0 | 0 | 32 | 5.7x | 6.2x | `rnbq1rk1/ppp2ppp/5n2/3p4/3Pp3/1Pb1P3/P1PN1PPP/1RBQKBNR w K` |
| 65 | 0 | 29 | 4.7x | 2.1x | `r2qr1k1/1pp1bppp/p3bn2/3n4/2pP4/P1N2N2/1PB2PPP/R1BQR1K1 w` |
| 89 | 0 | 8 | 3.7x | 6.4x | `4Q3/2k5/2b3B1/1p2K3/1P6/2P5/8/8 b` |

## Reading

- The table PLAN named could not have caught a port wrong in six of the donor's drawing rules, and lived only in `local/`. The fixture is tracked and takes every branch the donor has for a position Rarog can reach.
- The clock read is one cause of the tail RAR-O13 recorded as "not isolated", and the larger one on the bench: with clock 0, position 15 falls from 18.8 million nodes to 0.78 million and position 39 from 14.6 million to within 2% of the head's count. The intervention does not separate a stored evaluation served at another clock from the donor's damping acting on the tree by itself.
- It is not the whole tail. On the game positions the largest ratio falls from 126.9 to 27.8 and the mean at depth 14 from 1.217 to 1.164, but three of 198 positions stay above ten times the head's on each arm, all decided endings. King and rook against king is 12.5 times the head's with or without the clock, positions 84 and 89 grow more at clock 0 than with it, and bench position 15 stays 3.8 times the head's at depth 13. What is left is another mechanism, not named here; E.4.4.3 reads it on the port.
- `sf_16`'s larger tail is not explained here: its classical evaluation does not read the clock (the tag damps in `evaluate()`, which the bridge leaves to the kernel).
- RAR-O13's `sf_11` arm played the clock-reading function. Its +74.4 ± 10.6 at equal nodes is a prior for the clock-0 function, not a measurement of it.

## Artifacts

`local/analysis/artifacts/e441-2026-12-04/`: the pool and its two tables, the selection's log, the coverage reports (`b0-*`, `pool-*`, `fixture-*`), the clock tables on B.0's corpus (`b0-terms-fenclock.tsv`, `b0-terms-clock0.tsv`, `clock-effect-b0.log`), the three builds with their bench logs, and the tree runs (`tree-native.jsonl`, `tree-clock.jsonl`, `tree-clock0.jsonl`, their table `tree-run.out` and the positions above four times `tree-tail.out`). The recipe and the scripts are in `tools/donor-eval/`.

- **Retry trigger:** the coverage is read again when the fixture is extended, and the tree when the port is switched in (E.4.4.3).
