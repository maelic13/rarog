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

`uv sync --group tools` makes the same `.venv`. Every `.ps1` driver finds
the interpreter through `Get-RarogPython` (`harness_common.ps1`): an
activated environment of any name (venv, uv or conda) first, else the
repository's `.venv`, else a refusal that says how to make one. To run a
tool by hand, activate the environment (`.venv\Scripts\Activate.ps1`) or
call `.venv\Scripts\python tools/diag/<tool>.py`.

## Games and harness

Colosseum CLI is Rarog's one harness. fastchess, weather-factory and the
scripts that drove them were retired on 2026-12-16 (PLAN E.18.3), when
Colosseum CLI 0.6.0 did every job they did; PROCESS's *Harness* section
holds the procedures.

### Colosseum CLI

| Tool | Purpose | Used by |
|---|---|---|
| `colosseum.ps1` | Gate, fixed match, null pair, tune or gauntlet on Colosseum CLI from the committed run files, with every provenance, equality, revision, fingerprint, policy and idle-host guard, a per-run manifest, and a post-run verdict, fault check and recount; resumes an existing `-Dir` at its recorded seed | PROCESS "Harness", "Common commands"; every run from B.2.6 on |
| `colosseum/` | The run files that hold Rarog's conditions, and `colosseum.pin.json`, which pins the runner by revision and SHA-256 | `colosseum.ps1`, `setup_tools.ps1`; `colosseum/README.md` |
| `spsa_config_to_colosseum.py` | Convert a registered surface to Colosseum's tune and run files: `--rule7c --ceiling N` for a tune under PLAN rule 7c (two steps graded by room, `r_end` 0.00155), `--iterations N` only to check a historical block group; `--check` refuses a file that has drifted from its JSON | `colosseum.ps1 -Mode spsa`; PROCESS "SPSA go/no-go procedure" |
| `spsa_read.py` | Rule 7c's verdict on the runner's `spsa read --json` at a checkpoint: live or quiet, rails, the floor and a frozen forecast scored against the runner's gain reads; records the verdict and writes theta at a stop; `--accept-faults` records the maintainer's acceptance | `colosseum.ps1 -Mode spsa` at every checkpoint; PLAN rule 7c |
| `diag/colosseum_recount.py` | Recount W-D-L, pentanomial, Elo and nElo from a run's PGN and check them against its record | RAR-M60, RAR-M61; re-reading a finished run |
| `diag/test_colosseum_guards.ps1` | Break one input per case and require the refusal that names it | the guard contract; run after touching a guard |

### Shared

| Tool | Purpose | Used by |
|---|---|---|
| `build_test.ps1` | Build a PGO or tune test binary, of the default arm or a feature arm (`-Features <arm>`), with a bench-verified provenance sidecar into `tools/test_engines` | PROCESS "Common commands"; every gate and tune |
| `harness_common.ps1` | One implementation of every guard: idle host (its load read by the runner's `host-load`), runner pin, sidecar provenance, flavour and compiler equality, advertised options, tune surface, and the result formats the manifests quote | dot-sourced by `colosseum.ps1`, `datagen.ps1`, `build_test.ps1` and others |
| `setup_tools.ps1` | Stage the pinned Colosseum CLI and the UHO book | PROCESS "Toolchain and harness notes" |

## Speed

| Tool | Purpose | Used by |
|---|---|---|
| `nps_build_pool.ps1` | Build N PGO binaries of one tier (or of a feature arm with `-Features`) at a clean head, fingerprint-checked, with a hash manifest; the N have been one image since 2026-11-23 at the latest (RAR-P74) | PLAN performance qualification; RAR-P24 |
| `nps_read.py` | The two-step pooled-PGO `bench 13 3` read, its thresholds and the idle wait; `--report` recomputes any read from its `raw.json` | PROCESS "Harness notes"; RAR-P32 |
| `colosseum-cli nps` | Game-position reads (`--dir --positions-file --state cold --cold-init-depth 1`, a pool per arm) and thread scaling (`--scale-threads`), since 2026-12-16 | PROCESS "Harness notes" |
| `diag/code_compare.py` | Whether two builds, or two pools each of one image, run the same instructions: addresses normalised, functions compared as multisets | PROCESS "Toolchain and harness notes", toolchain updates; RAR-P74 |

## Search diagnostics (`--features diag` builds)

| Tool | Purpose | Used by |
|---|---|---|
| `diag/bench_counters.py` | Sum diagnostic counters over a whole `bench` run | `docs/rules/measurement.md`; neutrality checks |
| `diag/phase4_differential.py` | Counter-by-counter differential against the oracle build over `diag/phase4_suite_v1.epd` | `docs/rules/measurement.md`; PROCESS "Matched ablation" |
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

## Tuning and data

| Tool | Purpose | Used by |
|---|---|---|
| `spsa_convergence_model.py` | Compare SPSA horizons under the live schedule | SPSA registration |
| `datagen.ps1` | Deterministic self-play PGN segments for Texel data, on Colosseum CLI (`-CliPath`/`-PinPath` for a candidate runner) | PROCESS "Texel convergence procedure" |
| `texel-tuner/` | The Rust Texel tuner, its own Cargo workspace | `texel/README.md` |
| `texel/extract.py`, `texel/extract_parallel.py` | PGN to `FEN;target` datasets | `texel/README.md` |
| `texel/sample_fens.py`, `texel/build_book.py` | Datagen start books | `texel/README.md` |
| `texel/relabel_tb.py` | Replace <=6-man labels with Syzygy truth | RAR-E08 |
| `texel/bake_params.py` | Bake a weight vector into `src/eval/classical/params.rs` | `texel/README.md` |
| `texel/fit_port.py` | One static fit of the classical evaluation: verify, null walk, fit, vector | `texel/README.md` |
| `texel/fit_complete.ps1`, `texel/confirm_hce_fit.ps1` | Complete HCE fit and its confirmation corpus (pin the accepted fingerprint before use) | PROCESS "Texel convergence procedure" |
| `diag/donor_residual.py` | Held-out outcome loss of Rarog's evaluation with the classical Stockfish total or one of its term families added (a screen that ranks questions; never acceptance) | RAR-E17, PLAN C.0 |
