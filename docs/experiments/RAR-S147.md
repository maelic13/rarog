# RAR-S147 — E.4.4.4's repair: the extensions' reach at twice the iteration's depth (`c1a7fc9`) against no reach, both under RAR-S145's theta, the `[-5,5]` nElo SPRT on one tune build

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-05, after the engine commit and
  before the tune build and any game of these arms; the gate is the
  maintainer's run.
- Disposition: rejected — H0 2026-12-06 at 4,349 pairs (8,698 games), Elo −2.3 ± 4.1, nElo −4.1 ± 7.3, no fault or time loss; `c1a7fc9` reverted (`61618da`), the stall open in E.4.4.4.
- **Kind:** a repair's gate, case 3 of `docs/rules/gating.md`: the repair
  changes shared search signals in the rated configuration (RAR-R42: 26 of
  200 game trees at depth 14, middlegames among them), so the symmetric
  `[-5,5]` with its cap. Chosen by the maintainer on 2026-12-05 from
  RAR-R42's recommendation. Evidence layer: Elo in games on the clock.
- **Research question:** does capping the two extensions that carry the
  decided-ending lines, past twice the iteration's depth, cost strength?
- **What the reading is for, frozen now:** whether `c1a7fc9` stays before
  theta is baked (E.4.4.4), or is reverted and the stall stays open.
- **The repair (`c1a7fc9`):** one seed, `extension_reach` 2. At a node
  whose ply is at least that many times the iteration's depth, the
  singular result extends by at most zero (its search, multi-cut and
  negative extension stay) and a reduced move is searched at most at its
  unreduced depth. At 8, the line bound's multiple, it binds nothing:
  `bench 13` reads 4,391,755 there, the tree before the repair, and
  15,405,915 at 2 (EBF 2.374); under theta 21,378,096 at 2 and 900,908,018
  at 8. Both equal RAR-R42's experiment build (`sext2,lmr2` and unset).
- **Arms:** one binary on both sides, `rarog-e444reach-tune.exe`, built
  after this registration by `tools/build_test.ps1 -Tune -Suffix e444reach`
  from a tree whose engine source is `c1a7fc9` (pext, `tune`, no PGO;
  `bench 13` 15,405,915 at its defaults). Arm A, `e444reach`: RAR-S145's
  theta, the 69 options of
  `local/tools/results/rar-s145-block/theta-2000.txt` (SHA-256
  `32B23B30…9AFF1CF0`), the reach at its default 2. Arm B,
  `e444noreach`: the same 69 options and `KExtensionReach=8`. One tune
  build for RAR-S146's reason: a PGO profile trained on theta's bench
  without the repair is 99% one runaway pawn ending.
- **Hypothesis:** the caps are strength-neutral; they repair the
  fingerprint, the PGO profile's input and the fixed-depth search on more
  than one thread (RAR-R42), whose cost in games was not shown.
- **Competing hypotheses:** (1) *harm:* a deep singular extension or a
  late move searched deeper finds a resource past twice the depth in an
  ordinary tree (seven of the 26 changed game trees have at least 45 of
  non-pawn material); (2) *gain:* decided endings searched without the
  runaway spend less of the clock and convert sooner; (3) *no effect.*
- **Interacting mechanisms / consumers:** the singular search's result,
  LMR's depth, the line bound (eight times the depth), the TT entries the
  deep lines store, the correction tables whose reach collapses LMR in the
  same endings (D.9.3; untested in RAR-R42), the clock, and theta's
  margins, fitted with the uncapped search.
- **Measured exposure:** 26 of 200 game positions (13%) change their tree
  at depth 14 (RAR-R42, `tools/nps_positions_v1.jsonl`); RAR-S146's moves
  at `3+0.03` reached a median depth of 14 and a mean near 17, so the share
  at play is of that order. Decided endings: 8 of 788 stall at depth 14
  without the caps, none with them.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-05, before the build and any
  game):** nElo **0, 80% band [−4, +4]**. Stop at a true zero, from
  RAR-M86's table for this gate: H0 0.34, H1 0.34, the cap 0.32. Expected
  diagnostics: no time losses beyond the runner's allowance, the score
  near 50% throughout.
- **Falsification criteria:** the prediction misses if the gate's estimate
  lies outside the band.
- **Cheapest prior falsifier:** RAR-R42's tree reads, which bound where the
  repair can act and cannot price it.
- **Registered gate and stop rule:** Colosseum `sprt`,
  `tools/colosseum/sprt-repair.toml`: `[-5,5]` nElo, pentanomial
  `normalized`, α = β = 0.05, **cap 6,000 pairs (12,000 games)**, about 2.3
  hours at the tune build's rate; `3+0.03` with a 20 ms margin, Hash 64,
  one thread, 14 at a time, the UHO book, no adjudication, seed
  2026120521, `local/tools/results/rar-s147-reach`,
  `-CategoricalTuneBuild`. Never changed after the first game.
- **Use of the reading, frozen now:**
  1. **H1, or the cap without H0:** `c1a7fc9` is kept. Theta is baked
     into the kernel's seeds and `LazyMargin` (with the evaluation's
     `lazy_threshold`), the fingerprint read then, and the unit goes to
     E.4.4.5; the remainder of the class past the caps goes to the
     correction's fit (E.10).
  2. **H0:** `c1a7fc9` is reverted and the stall stays open in E.4.4.4 (a
     revert never closes a defect); the maintainer chooses between a
     rework, registered as a new experiment, and the bake without a repair.
  3. Faults beyond the runner's allowance or an abnormal game: the run
     goes to the maintainer with its record.
- **Full conditions** (appended after the build, before any game): the
  binary `tools/test_engines/rarog-e444reach-tune.exe`, built at
  `bc098a1` (this registration's commit; engine source `c1a7fc9`), SHA-256
  `633977A9…6028C3B89B`, `bench 13` 15,405,915 at its defaults, 4,391,755
  with `KExtensionReach=8` and 21,378,096 under theta. The driver
  `local/analysis/artifacts/e444-stall-2026-12-05/run_s147.ps1` (SHA-256
  `4eb10355…0128790d`) checks the binary's and theta's SHA-256, refuses a
  directory that holds games, and retries a start refused for a busy host
  once a minute. Its `-DryRun` passed on 2026-12-05: the runner pinned
  (colosseum-cli 0.5.0 at `8fa63cc`), both fingerprints 15,405,915, the
  categorical waiver recorded, the resolved configuration the policy's in
  every checked field, `elo0` −5, `elo1` 5, `max_pairs` 6,000, seed
  2026120521; arm A theta's 69 options with Hash and Threads (71), arm B
  the same with `KExtensionReach` 8 (72), read from the dry run's
  structure (`dry_options.py`). The maintainer's command:
  `pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e444-stall-2026-12-05\run_s147.ps1`.
- **Result, read 2026-12-06** (the runner's report and checkpoint,
  `local/tools/results/rar-s147-reach`): **H0** at 4,349 pairs (8,698
  games), LLR −2.95 against the bounds ±2.94; **Elo −2.3 ± 4.1, nElo
  −4.1 ± 7.3**; the reach's W/D/L 2,331 / 3,978 / 2,389, pentanomial
  [113, 977, 2,221, 931, 107]; faults none, time losses none; 28 games
  played past the stop (14 pairs) kept as evidence the sample
  excludes. 1.68 hours at 5,191 games an hour. Telemetry, the reach
  against none: depth 17.04 against 16.95 mean, 14 median both;
  98,558 against 98,242 nodes a move; 65.8 against 66.0 ms a move.
- **The use applied (rule 2):** `c1a7fc9` is reverted by `61618da`,
  whose engine inputs equal `2a4d71d`'s (`git diff --quiet` over every
  engine path, exit 0); a fresh release build reads `bench 13`
  4,391,755 / EBF 2.341, the declared fingerprint. The stall stays
  open in E.4.4.4, and the maintainer chooses between a rework,
  registered as a new experiment, and the bake without a repair.
- **Calibration:** the prediction, 0 nElo [−4, +4], misses: the
  estimate, −4.1, lies just outside the band on the harm side. The
  miss is in magnitude and confidence; the sign is not shown, since
  the interval, −11.4 to +3.2 nElo, holds zero. The failed assumption
  is that caps acting only past twice the iteration's depth would be
  inert in ordinary trees: RAR-R42 counted 26 of 200 game trees
  changed, seven with at least 45 of non-pawn material, and the band
  did not price that exposure. Of the competing hypotheses, harm (1)
  is favoured over gain (2): the clock and the nodes a move are level,
  so no time returned by the decided endings shows in the average.
  Untested: which of the changed trees carry the loss, and how much of
  it is theta's margins, fitted with the uncapped search. H0 under
  `[-5,5]` says the data favour −5 over +5, not that the caps cost 5.
