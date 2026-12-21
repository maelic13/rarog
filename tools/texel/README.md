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
#    audit; for the current two archives it is exactly 2.30M train rows. Only
#    a game the rules ended (Termination "normal") gives rows; the others are
#    counted by termination in the output and the manifest. Beside each
#    split, <split>.starts names each row's start, line for line.
python tools\texel\extract_parallel.py `
    tools\texel\data\selfplay-p1025a-zero-n8000-s1-g20000.pgn `
    tools\texel\data\selfplay-p1025a-zero-n8000-s20001-g*.pgn `
    --out-dir tools\texel\data\hce-v2 --target-train 2300000 --jobs 14

# 6. Prefer fit_complete.ps1 for the registered complete schedule. Manual
#    commands below are diagnostic and must preserve complete-vector chaining.

# 7. Bake, then check the format and the fingerprint. bake_params.py keeps
#    each literal's layout, so `cargo fmt --check` should pass as it stands.
python tools\texel\bake_params.py DIR\linear\vector.txt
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
rarog lib with `features = ["texel"]`. It reads the classical evaluation's
trace (`src/eval/classical/trace.rs`): every weight's coefficient in White's
two halves, in each king's danger index and in the tempo, the lazy exit's
own test, and a count of every truncating division. Rows are
`fen;result[;field...]`.

```powershell
# The trace rebuilds every row's value within its counted truncations.
rarog-texel --verify rows.csv [--arm linear|joint|king]
# Every weight free, frozen or excluded, with the reason; the counts sum to
# the weight list.
rarog-texel --manifest manifest.tsv [--arm linear|joint|king] [--freeze walked.txt]
# The fit: the link, slope k0 + k1 x (1 - phase/128) on the value in search
# units, fitted with the seeds and held; then the arm's free coordinates by
# damped Gauss-Newton; the checks; the integer and float vectors; the losses
# by iteration; the loss again from the reloaded vector with the real
# evaluator.
rarog-texel --fit fit.csv validation.csv --out DIR [--arm linear|joint|king] `
    [--with-endgame] [--freeze walked.txt] [--null SEED] [--l2 LAMBDA]
# The prior's grid: one fit for each lambda, then a table of each integer
# vector's validation loss with its difference to the best one's (paired by
# row, clustered by start), the moves and the rows on another path.
rarog-texel --grid fit.csv validation.csv --out DIR [--lambdas 0,1e-9,...]
# A vector part of the way from the seeds to a fit, and its validation loss.
rarog-texel --blend seeds.txt fitted.txt 0.5 fit.csv validation.csv --vector-out half.txt
# Any vector's values on any rows.
rarog-texel --dump-scores rows.csv out.csv [--full] [--weights vector.txt]
```

The run fails (exit 2) when a check does: the link's slope within 1% of
[0.25, 5] at either end; a row the trace does not rebuild; a clamp that moves
a seed (there are none; each mobility table and king square table keeps its
sum instead, listed in the manifest); an optimiser that has not converged.
Rows in a specialised ending carry no weight the fit moves: they stay out of
the link and the loss unless `--with-endgame`. `--null` draws the results
from the seeds' own probabilities; the coordinates its refit moves 8 or more
(`--walk-threshold`) are written to `walked.txt`, which `--freeze` then holds.

`--l2` adds `lambda x sum((w - seed)^2)` to the mean loss, in the weights'
own units, over the free linear weights, and `--l2-king` over king danger's
17 (`--l2`'s strength when not given); `--grid-prior king` grids the latter. Errors are clustered by the `.starts`
file beside a rows file (extract.py writes one per split), or by
`--split-field`, or else row by row.

The relational screen (RAR-E85) traces six families' counts (`trace::family`)
and reads each over its control. Five of them, A, B, E, G and I, are the
evaluation's own cell tables, zero in the tree, which only a build with the
`relational` feature adds; F stays slots past the weights. A tuner built with
`--features relational` reads a vector whose cells are not zero, and its
`--verify` names how many of each family's cell slots the rows reach; the
plain build refuses such a vector, and reads a vector without the cells (one
written before they were weights) as cells at zero. `--screen-gates` runs the method gates, `--screen` the read, out of
fold by start, with the families' prior chosen on the folds and a bootstrap
over starts, each family's fitted table under `tables/` and the summary in
`screen.tsv`. `--screen-cluster` fits the passing families together over the
union of their controls and writes the cluster as `cluster/vector.txt` and
`cluster/cells.tsv`; `--dump-scores ... --weights cluster/vector.txt --cells
cluster/cells.tsv` gives its played value on any rows.
With `--held` the cluster has no control: every present weight stays at the
surface, each family's prior is chosen again by its read alone, and the cells
go to `cluster-held/cells.tsv`; `--families` names them without a screen.

`fit_port.py` runs it all in one command (build, the seeds' vector against
`bake_params.py --check`, verify, the null walk, each arm's fit or grid) and
records hashes and exit statuses in `run.json`. `--corpus DIR` reads
`train.csv` and `validation.csv` and never opens `test.csv`. `--plan e84` runs
RAR-E84's cells (the walk at lambda 1e-8, then L7, L8, Lb, K, J7, J8, Jb), each
integer vector at `<cell>/vector.txt`, the summary in `cells.txt`. `bake_params.py <vector.txt>` writes a
vector into `src/eval/classical/params.rs` number by number; the seeds' vector
reproduces the file byte for byte. `bake_params.py --cells cells.tsv` writes a
cell table into the relational cells, rounded, with or without a vector.

The scripts above that drive the old evaluation's fit (`fit_complete.ps1`,
`confirm_hce_fit.ps1`) and its fitting manifests stay as the recipes of the
fits that were run; the tuner they drove is in Git's history,
`tools/texel-tuner/src/main.rs` at `259dd8e`.
