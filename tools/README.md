# Tools

One line per tool: what it does, and where the method that uses it lives.
Run everything from the repository root. Measurement rules (rebuild with the
exact features, sum per-position counters, check exit status directly) are in
`AGENTS.md` and its modules under `docs/rules/`; procedures are in `docs/PROCESS.md`. Raw outputs go to ignored
`local/tools/results/`. Tool and fixture names are cited by ledger rows, so they do
not change.

## Python

The Python tools run from an environment of their own, never the system
Python, whose packages change under them (maintainer decision
2026-11-30). `pyproject.toml` states the interpreter (3.15) and the pinned
packages in one group, `tools`, for every tracked tool and its tests. The
environment is never committed.

```powershell
py -3.15 -m venv .venv
.venv\Scripts\python -m pip install --group tools
```

`uv sync --group tools` makes the same `.venv`; on Linux it is
`python3 -m venv .venv` and `.venv/bin/python`. Activate the environment, or call
its interpreter by path: `.venv\Scripts\python tools/<tool>.py`. The harness tools
below need the standard library alone, and start each other with the interpreter
they run on.

## Games, tunes and speed

Colosseum CLI plays and measures; these tools hold what it is asked for and refuse
what could not be believed afterwards (PROCESS, *Harness* and *Speed reads*). They
are Rarog's own, and one is changed for a stated reason. `python tools/<tool>.py --help` is each one's guide.

| Tool | Purpose |
|---|---|
| `colosseum.py` | A gate (`sprt`), a fixed match, a null pair, a gauntlet or a tune: host, runner, builds, options and resolved conditions checked before a game, a manifest beside the results, the runner's report after it |
| `spsa_surface.py` | A registered tune surface as the runner's tune file, with each seed's room; `colosseum.py spsa` uses it |
| `spsa_read.py` | Rule 7c's verdict on a tune at a checkpoint, from the runner's `spsa read`: live or quiet, rails, floor, forecast; theta at a stop; `--accept-faults` records the maintainer's acceptance |
| `nps.py` | A speed read of two pools: the ordinary one, the loaded one, and the rule for each verdict |
| `nps_pool.py` | A pool of builds of one revision, built or adopted |
| `datagen.py` | A self-play corpus, one game an opening; `--soft-nodes` ends each search with a finished iteration, whose score is exact |
| `setup_tools.py` | Stage the pinned runner and the UHO book, on Windows or Linux |
| `harness.py` | What the tools above share: the runner's pin, the idle host, a build's sidecar, the fault rule |
| `colosseum/colosseum.pin.json` | The runner's version and its SHA-256 for each platform |
| `nps_positions_v1.jsonl`, `game_cohort_v1.epd` | The positions of the ordinary and the loaded speed read, stored byte for byte; `nps_positions.py` drew the first, Basilisk the second |
| `diag/code_compare.py` | Whether two programs or pools run the same instructions, for a compiler update (Windows and Linux) |
| `spsa_theta_audit.py` | After a tune: the coordinates that moved a full step, ended at a rail or turned back, each owed a line in its analysis |
| `diag/test_harness.py`, `diag/test_nps.py`, `diag/test_spsa_read.py`, `diag/test_spsa_theta_audit.py` | Every refusal watched as it fires; dry runs of every mode where the runner and builds are staged |

Beside them:

| Tool | Purpose |
|---|---|
| `project.json` | What the tools above need to know of this project: names, directories, the book, the pool's build command |
| `build_test.py` | A gate, tune or feature-arm engine through `cargo xtask build`, with its sidecar; `RAROG_EVALFILE` names a network for it to carry |

## Search diagnostics (`--features diag` builds)

| Tool | Purpose | Used by |
|---|---|---|
| `diag/bench_counters.py` | Sum diagnostic counters over a whole `bench` run | `docs/rules/measurement.md`; neutrality checks |
| `diag/check_guide.py` | GUIDE's board against PLAN, PLAN's fingerprint against the rules, GUIDE holding the board only | `docs/rules/documents.md` |
| `diag/plan_leaf.py` | PLAN's register, the current leaf and the lines of any step: how an agent orients | AGENTS "Token-efficient execution" |
| `diag/check_rules.py` | The agent rules' budgets, module index, headers and imports; `--triggered` names the modules the changed paths require | AGENTS "Keeping these rules small"; CI |
| `diag/check_comments.py` | The source's comments: no engine names, roadmap numbers, numbered steps or dead file names; `--against <clone>@<revision>` finds sentences shared with another project | `docs/rules/engine.md`, *Comments*; CI |

## Board and SEE

| Tool | Purpose | Used by |
|---|---|---|
| `diag/board_v2_oracle.py` | Generate and verify the independent legal-move oracle | board correctness fixtures |

## Endgames and conversion

| Tool | Purpose | Used by |
|---|---|---|
| `diag/endgame_truth.py` | Syzygy-truth endgame corpus and conversion baseline | endgame rows; `diag/endgame_truth_baseline_v2.json` |
| `diag/endgame_conversion.py` | Deterministic bare-king conversion | endgame rows |
| `diag/endgame_drawn.py` | Drawn-subset census: overclaims in theoretically drawn endings | endgame rows |
| `diag/endgame_floors.py` | Aggregate conversion floors with cohort and schema guards | endgame acceptance |
| `diag/endgame_budget_bracket.py` | Repeat a family verdict across node budgets | endgame rows |
| `diag/conversion_audit.py` | Games thrown away after a persistent material advantage | PLAN conversion measurements |
| `diag/endgame_game_audit.py` | Stored games' endings against Syzygy: half points discarded, by engine and family | PLAN E.8 |
| `diag/export_tournament_pgn.py` | Export one Colosseum tournament to a PGN archive | conversion and pool rows |
| `syzygy_oracle/oracle.py`, `syzygy_oracle/driver.cpp` | Stockfish's tablebase prober, built from a clone under `local/`, on the positions a test of `tests/syzygy_golden.rs` writes: every WDL result and distance compared, and its probe rate | RAR-P85 |

## The network

| Tool | Purpose | Used by |
|---|---|---|
| `netref.py` | The network's inputs, integer arithmetic, file and bounds in plain Python, apart from the engine and the trainer: writes a network from a seed, one that counts material for speed reads, and the conformance vectors, prints values and input indices, checks a file | `tests/fixtures/network/`; F.0's card, 6.1 and 6.4 |
| `trainer/` | The Rust crate that turns packs of games into training rows, trains the networks, reads their loss on held-out rows, lets validation choose a checkpoint and writes their files, on the Bullet library pinned by revision; its own Cargo workspace, which CI does not build | `trainer/README.md` |
| `trainer/check_stream.py` | A corpus and its training files worked out again from the packs in Python: every count and every row | `trainer/README.md` |
| `diag/test_netref.py` | The reference against cases worked by hand, every refusal of a file, the tracked networks and vectors | CI |

## Tuning and data

| Tool | Purpose | Used by |
|---|---|---|
| `spsa_convergence_model.py` | Compare SPSA horizons under the live schedule | SPSA registration |
| `pack_games.py` | A game file of `datagen.py` packed into viriformat with its splits and manifest, and the pack proved against the game file | PLAN F.4, F.5 |
| `openings.py` | Books for `datagen.py`: random openings inside a band of the engine's score, and positions sampled from PGN files, one a game | PLAN F.4, F.5 |
| `diag/test_pack_games.py`, `diag/test_openings.py` | The pack byte for byte and every fault; the books' seed, range, band and shares, with a stand-in engine | the two above |
| `texel-tuner/` | The Rust Texel tuner, its own Cargo workspace | `texel/README.md` |
| `texel/extract.py`, `texel/extract_parallel.py` | PGN to `FEN;target` datasets | `texel/README.md` |
| `texel/sample_fens.py`, `texel/build_book.py` | Datagen start books | `texel/README.md` |
| `texel/relabel_tb.py` | Replace <=6-man labels with Syzygy truth | RAR-E08 |
| `texel/bake_params.py` | Bake a weight vector into `src/eval/classical/params.rs` | `texel/README.md` |
| `texel/fit_port.py` | One static fit of the classical evaluation: verify, null walk, fit, vector | `texel/README.md` |
| `texel/fit_complete.ps1`, `texel/confirm_hce_fit.ps1` | Recipes of the fits of Rarog's former evaluation; they no longer run (the evaluation left 2026-12-04, their helpers 2026-12-22) | RAR-E06 and the fits after it |
| `diag/donor_residual.py` | Held-out outcome loss of Rarog's evaluation with the classical Stockfish total or one of its term families added (a screen that ranks questions; never acceptance) | RAR-E17, PLAN C.0 |
