# RAR-R52 — Where the clock's tune starts: two candidate starts against the seeds on Colosseum CLI 0.6.0, 4,000 games each at `3+0.03` on one tune build — REGISTERED 2026-12-17, before any game of either match; PLAYED 2026-12-17: A +9.7 ± 5.9 Elo, B +2.8 ± 6.1, the tune starts at A

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-17, before any game of either
  match. The matches are the maintainer's, one command, about 90 minutes
  on an idle host, alone or as the head of RAR-R51's chain.
- Disposition: observation — played 2026-12-17 without a fault or a time loss, both wires holding: A, RAR-R50's spending profile carried to 0.6.0, reads +9.7 ± 5.9 Elo over the seeds and is eligible; B, RAR-R50's numbers as they were, +2.8 ± 6.1 and is not. By the frozen rule RAR-R51's tune starts at A; it started the same evening. The figure is carried nowhere: theta's gate is played against the seeds.
- **Kind:** a pair of diagnostic fixed matches with one use, the start of
  RAR-R51's tune. It accepts nothing and bakes nothing: whatever starts
  the tune, theta is gated against the engine's seeds.
- **Why** (maintainer direction 2026-12-17): a tune starts from the best
  state known, not from one already measured worse. A coordinate moves a
  step or two in 2,000 iterations (RAR-S149: seven full-step movers of
  159), and RAR-R50's point lies about eight steps from the seeds on
  `TmOptScaleBase` and four on `TmOptScalePlyExp`. That state was
  measured on Colosseum CLI 0.5.0 (+17.6 ± 6.1 Elo), where every game
  started at ply 0; under 0.6.0 the same three numbers are another clock
  (RAR-R51, read 3), so it is measured again before it is a start.
- **Research question:** on 0.6.0, is either candidate better than the
  seeds at `3+0.03`, and which is the better?
- **Arms:** `tools/test_engines/rarog-e174clock-tune.exe` on both sides
  (RAR-R51's binary, `0c1ba01`, SHA-256 `1D5CDAEF…0E9631A5`, `bench 13`
  1,951,663), so they differ only by UCI options.
  - **A, `e174profile`:** `TmOptScaleBase=11000`, `TmOptConstBase=27000`,
    `TmOptScalePlyExp=62500`. RAR-R50's spending profile carried to
    0.6.0: what was measured at +17.6 was a profile (129, 108, 78, 53,
    40, 34 ms a move by band of ten own moves), and these are the three
    numbers that give it where the book's move number reaches the clock.
  - **B, `e174r50`:** `TmOptScaleBase=21000`, `TmOptConstBase=33000`,
    `TmOptScalePlyExp=62500`. RAR-R50's three numbers as they were. On
    0.6.0 they spend past that profile.
  - **`e174seed`:** every seed (12112, 29869, 46866).
- **Where A comes from**
  (`local/analysis/artifacts/e174-2026-12-17/r51_response.py`, RAR-R50's
  model calibrated again on 0.6.0): a smoke of B against the seeds
  replayed through `timeman.rs`'s formula gives each move's optimum; a
  move is taken to use the seeds' ratio of time to optimum in its band,
  times the optimum's ratio to the seeds' to the power −0.283 (0.26 on
  0.5.0). In sample the model gives the seeds 115, 97, 77, 57, 49, 36
  against 114, 97, 75, 56, 49, 35 played, and B 160, 114, 66, 42, 38, 31
  against 158, 107, 69, 48, 35, 31. A is the grid point nearest RAR-R50's
  profile: the model gives 130, 109, 79, 51, 43, 33.
- **The smokes, before this registration** (120 games each, seeds 12 and
  13, `r50-smoke` and `profile-smoke` in the artifacts; read for time and
  faults only, their scores not read; no fault and no time loss in
  either):

  | | First ten moves | 11–20 | 21–30 | 31–40 | Through move 20 | Of the seeds' | A side's lowest clock, median |
  |---|---:|---:|---:|---:|---:|---:|---:|
  | A, `e174profile` | 126 | 105 | 80 | 55 | 2,306 | 1.106 | 243 ms |
  | B, `e174r50` | 158 | 107 | 69 | 48 | 2,645 | 1.261 | 192 ms |
  | The seeds, in the same games | 117, 114 | 91, 97 | 75, 75 | 58, 56 | 2,085, 2,097 | | 398 ms (beside B) |
  | RAR-R50's arm on 0.5.0, the profile | 129 | 108 | 78 | 53 | 2,373 | 1.285 | |

  B's lowest clock is under 109 ms on one side in twenty.
- **Run:** two Colosseum `match` runs of 4,000 games, `3+0.03`, Hash 64,
  one thread, the UHO book in random order, no adjudication, no tables.

  | Match | Seed | Directory |
  |---|---:|---|
  | A against the seeds | 2026121702 | `local/tools/results/rar-r52-profile` |
  | B against the seeds | 2026121703 | `local/tools/results/rar-r52-r50` |

  ```powershell
  pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e174-2026-12-17\run_r51.ps1 -Run check
  ```

  It plays the two matches (`./tools/colosseum.ps1 -Mode match
  -CategoricalTuneBuild`, `-ExpectBench 1951663,1951663`, `-Games 4000`),
  skips one already finished, and prints the verdict below.
- **Validity:** every game a rules result. *The wire, read from the games
  before a result is used:* A's mean time through move 20 is at least
  1.07 times the seeds', B's at least 1.18 (the smokes read 1.106 and
  1.261; the lines are set well under them, so that a near miss does not
  void a match, RAR-R49's lesson). Under its line a match says nothing of
  its candidate.
- **Use of the readings, frozen**
  (`check_verdict.py`, which reads Elo and its interval from the runner's
  own `results.txt` and never recounts):
  - A candidate is **eligible** when its match has no fault and no time
    loss, its wire holds, and the 95% interval of its Elo lies wholly
    above zero.
  - **The tune starts at the eligible candidate with the higher Elo; with
    none, at the seeds.** No third match is owed.
  - The start changes three starting values of RAR-R51's surface and
    nothing else (its amendment 1).
  - *Named weakness:* the higher of two noisy readings overstates its
    candidate. That figure is carried nowhere: theta's gate is played
    against the seeds.
- **The start arms.** The wrapper asks a tune's surface to start at its
  binary's own defaults, so each start has a tune build whose three
  defaults are that start, from a throwaway arm: `make_arm.py` (in the
  artifacts) sets the three declarations in `src/search/params.rs` over
  the tree of `f4782e8` (engine source `27bcd1b`), nothing else changed.

  | Start | Binary | SHA-256 | Surface |
  |---|---|---|---|
  | A | `rarog-e174startA-tune.exe` | `C45534636139C8AFFA3BEC709640478ED6E3D8486072A05859D1C566253CFB8D` | `e174clockA` |
  | B | `rarog-e174startB-tune.exe` | `AB35F8006E6252A68B0743ACA2E0D91974D32B740835754994563135F0B04EC6` | `e174clockB` |

  Each sidecar records `bench 13` 1,951,663 and a clean tree. On the
  clock probe (`tm_probe.py run`, 299 searches) each arm ends every
  search on the same node as RAR-R51's binary with the three options set,
  and A differs from the seeds on 293 of 298. The two surfaces are
  RAR-R51's 23 coordinates with the same ranges and steps and differ from
  `e174clock` only in the three values; each has two steps of room on
  every coordinate.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-17, before any game):**
  - **A: +7 Elo, 80% band [−3, +17]**; its interval wholly above zero,
    0.45.
  - **B: +5 Elo, 80% band [−9, +19]**; wholly above zero, 0.35; a time
    loss by B, 0.1.
  - Both wires hold, 0.9. At least one candidate eligible, 0.55. The
    start: A 0.35, B 0.2, the seeds 0.45.
  - *Basis:* RAR-R50's +17.6 for the profile on 0.5.0; on 0.6.0 the
    seeds have covered a third to a half of the distance to it, so about
    half is left for A. B spends past anything measured: more of a good
    thing, or too much, on a clock that stands under 200 ms at its
    lowest.
- **Most likely failure:** both intervals straddle zero at about ±6 Elo,
  and the tune starts at the seeds.
- **Evidence layer:** games at `3+0.03`, on a tune build without PGO,
  both sides alike. It says nothing of `10+0.1`: RAR-R51's read there is
  theta's.

## RESULT — read 2026-12-17: A +9.7 ± 5.9 Elo, B +2.8 ± 6.1; the tune starts at A

- **Run:** the registered command as the head of RAR-R51's chain, both
  matches on an idle host (no waiver in either manifest), exit 0 and
  4,000 games each: A from 15:38 to 16:23 UTC in
  `local/tools/results/rar-r52-profile`, seed 2026121702; B from 16:23
  in `local/tools/results/rar-r52-r50`, seed 2026121703. Both sides of
  both matches are `rarog-e174clock-tune.exe`, SHA-256 `1D5CDAEF…0E9631A5`
  as registered, and only the candidate carries the three options (each
  manifest). `faults: none`, `time losses: none` in each `results.txt`;
  the runner's recount of `games.pgn` agrees with its pentanomial.
- **The wire, read first** (`clock_read.py` on the games;
  `local/analysis/artifacts/e174-2026-12-17/r52_clock_read_A.txt` and
  `_B.txt`):

  | | First ten moves | 11–20 | 21–30 | 31–40 | Through move 20 | Of the seeds' | Line |
  |---|---:|---:|---:|---:|---:|---:|---:|
  | A, `e174profile` | 129 | 103 | 77 | 55 | 2,316 | **1.118** | 1.07 |
  | The seeds beside A | 113 | 94 | 76 | 57 | 2,071 | | |
  | B, `e174r50` | 160 | 109 | 67 | 44 | 2,684 | **1.278** | 1.18 |
  | The seeds beside B | 115 | 95 | 74 | 56 | 2,099 | | |

  Both wires hold. A's bands are RAR-R50's profile (129, 108, 78, 53)
  within 5 ms a band. Over a whole game A uses 4,703 ms against the
  seeds' 4,543, and B 4,773 against 4,537.
- **The score** (each `results.txt`):
  - A: pentanomial [30, 426, 984, 522, 38], **+9.7 ± 5.9 Elo**, nElo
    +17.7 ± 10.8; its interval lies wholly above zero.
  - B: pentanomial [41, 462, 970, 478, 49], **+2.8 ± 6.1 Elo**, nElo
    +4.9 ± 10.8; its interval straddles zero.
- **By the frozen use** (`check_verdict.py`,
  `local/tools/results/rar-r52-verdict.json`): A is eligible, B is not
  (its interval), so **the tune starts at A**. RAR-R51's chain started it
  at 17:08 UTC on `rarog-e174startA-tune.exe` (SHA-256 `C4553463…CCF8CF6C`
  in its manifest, as registered) with surface `e174clockA`.
- **What the matches do not say:**
  - A's +9.7 is the higher of two noisy readings and overstates A (the
    named weakness). It is carried nowhere: theta's gate is played
    against the seeds and reads the whole distance.
  - Not that spending earlier pays without limit: B spends 1.28 times
    the seeds' time through move 20 and reads less than A, but the two
    intervals overlap, and the matches rank nothing beyond the rule.
  - Nothing of `10+0.1`.
- **PREDICTION CALIBRATION:** A +7, band [−3, +17]: **hit**, +9.7. A's
  interval wholly above zero (0.45): happened. B +5, band [−9, +19]:
  **hit**, +2.8; wholly above zero (0.35): did not happen; a time loss by
  B (0.1): none. Both wires hold (0.9): held. At least one candidate
  eligible (0.55): happened. The start A (0.35): happened.
