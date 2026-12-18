# Rarog Texel tuning toolchain

Tools for Rarog's self-play-labelled HCE fits. The pipeline and Rust tuner are
fully implemented. Hydra contributed the useful five-reservoir sampling idea;
Rarog deliberately retains self-play game-result labels because its measured
Stockfish-distillation experiment lost 17.11 Elo (RAR-E03).

> **Three outputs feed the tuner, all in `FEN;target` text format** (one position
> per line; `target` is White-perspective expected score: `1` / `0.5` / `0`, or
> a float in `[0,1]`). The tuner selects on `train.csv` + `validation.csv` and
> reports `test.csv` once through `--test`.

---

## The dataset (decide the label source)

The tuner fits eval weights so that `sigmoid(eval)` predicts `target`. The
quality of the fit is bounded by the quality of the labels. Two label paths are
supported; **the game test (SPRT) decides which transfers** — you can build both
and compare.

### Path A — self-play labels (primary, fully functional now)

Label each position by the **result of a Rarog-vs-Rarog game** that passed
through it. This remains mandatory for Rarog: its Stockfish-distilled
fit improved offline loss but lost 17.11 Elo. We copy Hydra's reliable
five-reservoir sampling design, not its label source.

```
Beast FENs ──sample_fens.py──▶ beast_seed.epd ──datagen.ps1──▶ selfplay.pgn ──extract.py──▶ train.csv + validation.csv + test.csv
```

### Path B — Stockfish-WDL labels (archived diagnostic; rejected for Rarog)

Label each sampled position by a **strong engine's WDL/eval**, distilling its
static judgment into Rarog's weights (a common strong-HCE technique). Denser and
often higher-quality than self-play results, but can chase SF quirks that do not
transfer. Rarog measured exactly that failure in RAR-E03 (**−17.11 Elo**), so
do not use this path for a fit candidate. The `import_beast.py` converter was removed
on 2026-09-09; reproduce that result from git history if ever needed, with `FEN<TAB>target` files (e.g. from
running an SF `go nodes`/`go depth` pass over the sampled FENs and writing its
WDL as the side-to-move target). No SF binary was found in this repo; point the
labeller at your capped/full Stockfish when you choose this path.

**The Beast source is read-only.** `A:\Chess\Beast\data\txt\positions.txt`
(7.1 GB of bare, unique FENs — no labels) is **streamed, never modified or
copied**. Treat it as an immutable position pool.

---

## Scripts

| Script | What it does |
|---|---|
| `sample_fens.py` | Streams the Beast pool into five equal phase reservoirs and writes a validated, deduped EPD seed book. Default 750k starts; 7 GB-safe. |
| `datagen.ps1` (in `tools/`) | Runs one deterministic self-play game per independent book entry. EPD books are rejected if any four-field FEN repeats; a fixed shuffle seed plus non-overlapping `Start`/`Rounds` segments makes pilot and continuation reproducible; each completed archive gets a provenance manifest. |
| `extract.py` | Reads PGN archives into exact phase quotas for train/validation/frozen-test. Whole supplied starts are assigned by stable hash, replay leakage is rejected, rule-50 identity is retained, and outputs plus a hash-complete manifest publish atomically. `--preflight-games` sizes the run first. |
| `extract_parallel.py` | Parallel front end with the same deterministic dataset contract; validates datagen sidecars/ranges and reports result, termination, mate, label and material coverage. |
| `fit_complete.ps1` | One-command qualified corpus publication plus complete alternating nonlinear/linear fit, verification, bake/test/bench artifact capture and safe source/binary restoration. |
| `confirm_hce_fit.ps1` | One-command untouched confirmation of the fixed production fit: 150k unused independent openings, pure self-play WDL, exact source-to-rounded-candidate report. |

---

## Current audited production fit

The 2026-08-31 archive audit proved that the existing 600,000 games support
2,300,000 train rows and 127,778 rows in each held-out split. The old 3M target
cannot meet its opening quota. The complete fit has already run; its original
test report was invalid and that test is now consumed. From a clean worktree,
confirm the fixed candidate on untouched starts with:

```powershell
pwsh -NoProfile -File tools\texel\confirm_hce_fit.ps1
```

The confirmation runner refuses changed engine source or candidate weights,
uses book entries 600,001--750,000 exactly once, validates the richer datagen
sidecar and literal WDL targets, and extracts 127,778 equal-phase test
positions from starts assigned to a 50% held-out split. It does no optimization
and does not read Stockfish evaluations. `summary.json` in the new
`local/tools/results/hce-confirm-<timestamp>/` is the entry point for review. It does
not run an SPRT or claim Elo.

Use `-Smoke` only to validate the pipeline on bounded legacy data. Production
mode refuses tracked worktree changes.

---

## Full self-play workflow (Path A)

Run from the repo root. **Hardware note:** auto-concurrency leaves two physical
cores free (14 games on a Ryzen 9 5950X). Pass a higher value such as 24 only
when maximum throughput matters more than responsiveness. Fixed-node games are
deterministic either way.

```powershell
# 0. The accepted post-capstone label generator is already built and has a
#    clean manifest: rarog-p1025a-zero-pext-pgo.exe (source 74d4426).

# 1. Sample a phase-balanced seed book from the evaluated Beast pool. The SF
#    target is used ONLY to reject nearly-decided seeds; game results remain
#    Rarog self-play labels. The external source stays read-only.
python tools\texel\sample_fens.py "A:\Chess\Beast\data\evaluated" `
    --out tools\texel\data\beast_seed.epd --count 750000 --min-pieces 6 `
    --target-min 0.05 --target-max 0.95 --max-read 40000000

# 2. Validate, then run ONLY a 20k pilot. Seed 10403 defines one reproducible
#    shuffled order; later segments retain it and begin at opening 20001.
.\tools\datagen.ps1 -Suffix p1025a-zero -Nodes 8000 -Rounds 20000 `
    -Start 1 -Seed 10403 -SetupOnly
.\tools\datagen.ps1 -Suffix p1025a-zero -Nodes 8000 -Rounds 20000 `
    -Start 1 -Seed 10403

# 3. Size the corpus BEFORE generating the expensive continuation. It reports
#    the limiting phase and a conservative recommended TOTAL game count.
python tools\texel\extract.py `
    tools\texel\data\selfplay-p1025a-zero-n8000-s1-g20000.pgn `
    --preflight-games 20000

# 4. Substitute the reported total N. This continuation is exactly N-20,000
#    games and cannot overlap the pilot or wrap around the 750k book.
$recommendedTotal = <N_FROM_PREFLIGHT>
.\tools\datagen.ps1 -Suffix p1025a-zero -Nodes 8000 `
    -Rounds ($recommendedTotal - 20000) -Start 20001 -Seed 10403 -SetupOnly
.\tools\datagen.ps1 -Suffix p1025a-zero -Nodes 8000 `
    -Rounds ($recommendedTotal - 20000) -Start 20001 -Seed 10403

# 5. One extraction across pilot + continuation. Set the target from the full
#    audit; for the current two archives it is exactly 2.30M train rows.
python tools\texel\extract_parallel.py `
    tools\texel\data\selfplay-p1025a-zero-n8000-s1-g20000.pgn `
    tools\texel\data\selfplay-p1025a-zero-n8000-s20001-g*.pgn `
    --out-dir tools\texel\data\hce-v2 --target-train 2300000 --jobs 14

# 6. Prefer fit_complete.ps1 for the registered complete schedule. Manual
#    commands below are diagnostic and must preserve complete-vector chaining.

# 7. Bake, THEN FORMAT, then verify the fingerprint. cargo fmt is not optional:
#    bake_params.py writes one long line per PST, so `cargo fmt --check` fails
#    until it runs. Skipping it once already produced a gate binary built from a
#    tree that would have failed CI (2026-08-04). Formatting cannot change
#    behaviour, so the bench must be identical before and after.
python tools\texel\bake_params.py tools\texel\out\eval_params.txt
cargo fmt
cargo fmt --check          # must pass before building anything gated
```

The completion contract is the **largest prospectively audited exact
equal-five-phase target**, not a copied corpus size or rough global estimate.
For the current inputs that is 2,300,000 / 127,778 / 127,778. Short input exits
2 without touching an existing dataset and reports the exact missing quota.
Keep the same book hash and seed for every segment; `datagen.ps1` records both
plus engine SHA-256/source commit, fastchess version, range, node limit and the
named `datagen-v1` adjudication profile in `*.manifest.json`.

---

## The Rust tuner

`tools/texel-tuner` (binary `rarog-texel`), its own Cargo workspace on the
rarog lib with `features = ["texel"]`, now holds one command: each row's
evaluation beside its position and label, for the static screens.

```powershell
cargo run --release --manifest-path tools/texel-tuner/Cargo.toml -- `
    --dump-scores tools\texel\data\hce-v2\validation.csv out.csv [--full]
```

`--full` holds the lazy exit out of reach. The fitting commands (`--verify`,
`--tune`, `--tune-kingsafety`, the coverage audit, the dumps by feature and
group, `--weights`, `--scale`) read the linear trace of Rarog's own
evaluation, and left with it when the engine moved to Stockfish 11's
classical evaluation (PLAN E.4.4.2, 2026-12-04). A fit of that evaluation
needs its own trace first (PLAN E.9.2). The scripts above that drive the
fit (`fit_complete.ps1`, `confirm_hce_fit.ps1`, `bake_params.py`) and the
fitting manifests stay as the recipes of the fits that were run; the tuner
they drove is in Git's history, `tools/texel-tuner/src/main.rs` at `259dd8e`.
