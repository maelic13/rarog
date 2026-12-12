# RAR-O15 — The evaluation's scale into Stockfish master's search, read on the oracle at equal nodes

Indexed under *3. Search and selectivity › Search-oracle observations* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-12 (PLAN E.15.5), before any game; run by the agent overnight on the maintainer's delegation of that day ("allowed to run long commands, including SPRT", no SPSA).
- **Kind:** observation that chooses one number. No change is accepted by it: the scale is a seed the margin fit after E.15 moves.
- Disposition: observation — registered and played 2026-12-12: no arm reads above 1024 and 861 to 1448 lie within their intervals of it, so **the scale is 1024** (the frozen use); 512 read −62.5 ± 14.1 and 2048 −53.6 ± 15.0.
- **Research question:** Stockfish master's margins were fitted on a network's output. Rarog's evaluation enters the ported search through one multiplier. Which value of it plays best with the constants as they are?
- **What the reading is for:** the conversion E.15.6's unfitted read is played at, and the start of the margin fit. Nothing else.
- **Why on the oracle:** E.15.3 makes the port's one-thread tree the oracle's, so at a fixed node budget the two play the same games and the read does not wait for the port. If E.15.3 ends with a recorded difference between them, this read is the oracle's and is said to be.
- **The instrument:** the oracle of E.15.0, `local/oracle/sf-oracle.exe` (SHA-256 `0DDD3C11…22A388F6`), Stockfish `feb944e2` with `local/oracle/stockfish-feb944e2-rarog-hce.patch` (SHA-256 `28CD06C0…3D94ABBB`), MinGW `ARCH=x86-64-bmi2`, beside `rarog_hce.dll` (SHA-256 `F07815AE…AE043046`) built from Rarog `3e7e777`. The network's raw output is replaced by `clamp(raw × HceScale / 1024, ±31506)`, truncating, where `raw` is Rarog's `Evaluator::evaluate` in its search units (evaluation units × 684/1024); Stockfish's own `scale_evaluation` (the material term over 90649, the halfmove term over 189, the clamp) then applies as it does to its network. `HceScale` is the arm.
  - *Checked by its builder (E.15.0), before this registration:* with the network and Stockfish's keys restored its `bench` is 2,429,098, unpatched `feb944e2`'s; the bridge's evaluation and five keys equal Rarog's on 54,655 positions; `nodes_at_depth` repeats exactly.
  - *The wire is live:* `HceScale` 724 against 1024 from the start position to 100,000 nodes gives different trees (read at the smoke below).
- **Arms and design:** fixed matches at **100,000 nodes a move**, each arm against `HceScale` **1024**.
  1. Coarse, 1,000 games each: **512, 724, 1448, 2048**.
  2. Fine, 2,000 games each: the two values a quarter of a doubling either side of the best coarse arm (1024 counted as an arm at 0), on the grid 431, 609, 861, 1218, 1722, 2435; each against 1024.
  3. Extension: if the best coarse arm is 512 or 2048, one more coarse arm a half doubling beyond it (362 or 2896) is played first, once.
  `tools/sprt.ps1 -Mode fixed -Nodes 100000 -NoAdjudication`, UHO_Lichess_4852_v1 in random order, Hash 64, one thread, **ten games at a time**, seed 20261212; the runner is fastchess because both arms are a foreign engine without sidecars, as in RAR-O08.
- **The host is not idle, on purpose:** implementation agents build beside the games. A node budget makes the play independent of speed; the waiver covers nothing timed, and no speed figure is read from these games.
- **Interacting mechanisms / confounds:** one multiplier moves every evaluation-coupled margin together and cannot stand for their fit; the material term of Stockfish's wrapper is a scale that depends on material and stays as it is; the optimum at 100,000 nodes may differ from the optimum at a longer budget; self-play between two scales exaggerates a difference against what a field would show.
- **Exposure before this prediction:** none on this instrument beyond one 100,000-node search from the start position at 724.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-12, before any game):** the best coarse arm: 512 with probability 0.10, 724 with 0.30, 1024 with 0.35, 1448 with 0.20, 2048 with 0.05. Elo against 1024: 2048 **−25** [−60, +5]; 512 **−15** [−50, +15]. Basis: master's futility margin is at most 87 of its units a ply (`search.cpp:1053` at `feb944e2`), fitted on a network whose error is smaller than a hand-crafted evaluation's, so this evaluation wants its numbers small beside master's margins (a belief, not a measurement); RAR-O08 read master's search at a scale near 1870 on this grid and lost; Basilisk's `sf_19`-shaped search was fitted around 1024.
- **Falsification criteria:** the coarse prediction misses if the best arm is one given under 0.15; each Elo band is judged as stated.
- **Use of the reading, frozen:** the arm with the highest point estimate among the coarse and fine arms and 1024 itself (at 0) is the scale. If the best two lie within one standard error of each other, the one nearer 1024 is taken, since nothing separates them and 1024 leaves the evaluation's conversion as it is. The choice is a seed and is called one.
- **Registered design and stop rule:** fixed matches, no early stop, no extension beyond rule 3, no re-run on the same instrument.
- **Result (played 2026-12-12 00:45–02:29 local by the agent through `local/tmp/night/run_o15.ps1`, the six matches in the registered order, from the registration commit `cc2dd8f`):** every PGN holds its registered games in complete pairs, every `Termination` is `normal`, and no log has a forfeit, disconnect, illegal-move or crash line. An earlier start of the driver stopped on a parameter error before any game. fastchess's own reports, pentanomial, 95%, Elo of the arm against 1024:

  | `HceScale` | Games | Elo | Pentanomial (0–2) |
  |---|---|---|---|
  | 512 | 1,000 | **−62.51 ± 14.12** | [42, 182, 202, 60, 14] |
  | 724 | 1,000 | **−12.17 ± 14.54** | [26, 144, 193, 113, 24] |
  | 861 | 2,000 | **−4.00 ± 9.76** | [46, 243, 440, 230, 41] |
  | 1218 | 2,000 | **−0.00 ± 9.68** | [47, 235, 417, 273, 28] |
  | 1448 | 1,000 | **−4.17 ± 13.89** | [25, 122, 210, 126, 17] |
  | 2048 | 1,000 | **−53.58 ± 15.03** | [59, 144, 199, 87, 11] |

  Files: `local/tools/results/sprt_o15-s<arm>_vs_o15-s1024-vs<arm>_20261212_<time>.{pgn,log,manifest.txt}`, the times `004516`, `005801`, `011123`, `012340`, `013714` and `020457` for 512, 724, 1448, 2048, 861 and 1218. Rule 3's extension did not fire: the best coarse arm was 1024.
- **The frozen use, applied as written:** no arm reads above 1024. The two best, 1024 at 0 and 1218 at −0.00, lie within one standard error of each other, so the one nearer 1024 is taken: **the scale is 1024**, and the evaluation's conversion into search units stays 684/1024 with nothing beside it. It is a seed. The read is flat from 861 to 1448 (each within its interval of zero) and falls steeply outside: about 60 Elo at half and at twice the scale.
- **The zero-game read beside it** (E.15.5's other half; the oracle at depth 13 on the 200 game positions, eight arms: the network and the evaluation at the seven scales; scripts and tables in `local/analysis/artifacts/e15-scale-2026-12-12/`, the raw traces deleted). It is resemblance to the population the constants were fitted on, not strength, and one deterministic run an arm:
  - Nodes to depth 13: the network 8.41 M; the evaluation 15.64 M at 512, 13.56 M at 1024, 11.55 M at 2048.
  - Median |static evaluation|: the network 336; the evaluation 233 at 1024, equal to the network's near 1670.
  - Rule rates per 1,000 search nodes, the network against 1024: razoring 16.2 and 16.2, reverse futility 427 and 404, null-move searches 29.2 and 20.8, ProbCut cutoffs 26.8 and 26.8.
  - Furthest from the network's population at 1024: the null-move entry condition, which holds at 0.43 of the network's rate; then the LMR clamp on alpha less evaluation at 0.67; the quiescence stand-pat 0.89; reverse futility 0.93 to 0.95. Razoring and the futility rules lie within 0.95 to 1.07.
  - By a distance over rule rates and residual widths (the analyst's weighting, not a measurement) 1218, 1024 and 1448 tie as nearest, and 512 and 2048 are far: the same shape as the games. Size measures alone point to 1500–1800 and pruning rates to 1000–1100.
  - Not in the trace: pruned moves by rule, the table-adjusted evaluation the rules read, the extension margins, aspiration.
- **PREDICTION CALIBRATION (appended after exposure):** the best coarse arm was 1024, the outcome given 0.35, the largest: a hit. 2048 read −53.6 against **−25 [−60, +5]**: inside its band, near its edge. 512 read −62.5 against **−15 [−50, +15]**: a miss in magnitude, on the harm side. The assumption that failed is the stated belief that this evaluation wants its numbers small beside master's margins: the cost of halving is as large as the cost of doubling, and the zero-game read shows why in part, since smaller numbers grow the tree (15.6 M nodes against 13.6 M) while the rules that guard on size fire less. Confidence in the centre was about right; the low side's band was too kind.
- **Retry trigger:** none on this instrument. The margin fit (E.17) moves the constants this read held fixed; if E.15.3's parity were ever found broken, the read is the oracle's and is played again on the port.
