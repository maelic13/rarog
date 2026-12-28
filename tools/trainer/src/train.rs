//! Training runs: a reader that orders every pass from a seed, a schedule in
//! rows seen, and the files a run leaves.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};

use bullet::{
    game::formats::bulletformat::ChessBoard,
    nn::optimiser::AdamWParams,
    trainer::{
        schedule::{TrainingSchedule, TrainingSteps, lr::LrScheduler, wdl::ConstantWDL},
        settings::LocalSettings,
    },
};
use bullet_trainer::reader::DataReader;
use serde::Serialize;

use crate::{
    checkpoint::{CheckpointManifest, FLOAT_WEIGHTS, Progress},
    network::{Architecture, Network, OUTPUTS},
    random::{Random, mix},
    row_file::write_json,
    scale::ScaleFits,
    stream::{TrainingFile, tool_sha256},
};

const SCHEMA: &str = "rarog-training-run-v2";
pub const RUN_MANIFEST: &str = "run.manifest.json";
const NET_ID: &str = "net";

/// Rows held in memory, given pass after pass, each pass in its own order.
#[derive(Clone)]
pub struct SeededReader {
    rows: Arc<Vec<ChessBoard>>,
    seed: u64,
}

impl SeededReader {
    pub fn new(rows: Vec<ChessBoard>, seed: u64) -> Result<Self, String> {
        if rows.is_empty() || u32::try_from(rows.len()).is_err() {
            return Err(format!("{} rows cannot be ordered", rows.len()));
        }
        Ok(Self {
            rows: Arc::new(rows),
            seed,
        })
    }

    /// The rows' numbers in the order of a pass, from the seed and the pass.
    fn order(&self, pass: usize) -> Vec<u32> {
        let mut order: Vec<u32> = (0..self.rows.len() as u32).collect();
        Random::new(mix(self.seed ^ mix(pass as u64 + 1))).shuffle(&mut order);
        order
    }
}

impl DataReader<ChessBoard> for SeededReader {
    fn read_chunks<F: FnMut(&[ChessBoard]) -> bool>(&self, skip_count: usize, mut f: F) {
        const CHUNK: usize = 1 << 16;
        let mut skip = skip_count % self.rows.len();
        for pass in skip_count / self.rows.len().. {
            for numbers in self.order(pass)[skip..].chunks(CHUNK) {
                let chunk: Vec<ChessBoard> =
                    numbers.iter().map(|&n| self.rows[n as usize]).collect();
                if f(&chunk) {
                    return;
                }
            }
            skip = 0;
        }
    }
}

/// A cosine from the first batch's rate to the last one's, by the batch and
/// not by the superbatch, so that a short run falls as smoothly as a long one.
#[derive(Clone, Debug)]
struct CosineByBatch {
    start: f32,
    end: f32,
    steps: TrainingSteps,
}

impl LrScheduler for CosineByBatch {
    fn lr(&self, batch: usize, superbatch: usize) -> f32 {
        let last = self.steps.end_superbatch * self.steps.batches_per_superbatch - 1;
        let done = (superbatch - 1) * self.steps.batches_per_superbatch + batch;
        let progress = done as f64 / last.max(1) as f64;
        let fallen = (1.0 - (std::f64::consts::PI * progress).cos()) / 2.0;
        (f64::from(self.start) + fallen * (f64::from(self.end) - f64::from(self.start))) as f32
    }

    fn colourful(&self) -> String {
        format!("cosine by batch, {} to {}", self.start, self.end)
    }
}

/// Everything a run is made from, besides its rows.
#[derive(Clone, Debug, Serialize)]
pub struct TrainingRecipe {
    #[serde(flatten)]
    pub architecture: Architecture,
    /// Rows seen between two checkpoints, to the nearest that fits the length.
    pub checkpoint_rows: usize,
    /// The weight of the game's result in a target. Lambda, the score's
    /// weight, is one less this.
    pub result_weight: f32,
    pub learning_rate_start: f32,
    pub learning_rate_end: f32,
    pub batch_size: usize,
    /// The length asked for; the schedule rounds it to whole superbatches.
    pub rows_seen: usize,
    pub seed: u64,
}

#[derive(Serialize)]
struct RunManifest {
    schema: &'static str,
    recipe: TrainingRecipe,
    lambda: f32,
    optimiser: String,
    rows_file: PathBuf,
    rows_sha256: String,
    corpus_manifest_sha256: String,
    rows_in_file: usize,
    labels_exact: bool,
    /// The scales the rows ask for; the recipe holds the one trained with.
    scales_of_the_rows: ScaleFits,
    /// What each output's 1.0 is worth in the evaluator's unit: the recipe's
    /// `K`, or each output's own scale when its targets were put at that. The
    /// engine's files have it in their weights.
    output_scales: [f64; OUTPUTS],
    /// What each output's targets were multiplied by: `K` over the scale above.
    target_ratios: [f64; OUTPUTS],
    superbatches: usize,
    batches_per_superbatch: usize,
    rows_seen: usize,
    passes: f64,
    checkpoints: Vec<CheckpointManifest>,
    seconds: f64,
    bullet_revision: String,
    tool_sha256: String,
}

/// A superbatch is what lies between two checkpoints. The two whole numbers are
/// chosen so that the rows seen are the ones asked for, to within half a batch
/// a superbatch.
fn steps(
    rows_seen: usize,
    batch_size: usize,
    checkpoint_rows: usize,
) -> Result<TrainingSteps, String> {
    let nearest = |count: usize, unit: usize| (count + unit / 2) / unit;
    let batches = if batch_size == 0 {
        0
    } else {
        nearest(rows_seen, batch_size)
    };
    if batches == 0 {
        return Err(format!(
            "{rows_seen} rows do not fill a batch of {batch_size}"
        ));
    }
    let interval = nearest(checkpoint_rows, batch_size).max(1);
    let end_superbatch = nearest(batches, interval).max(1);
    let batches_per_superbatch = nearest(batches, end_superbatch);
    Ok(TrainingSteps {
        batch_size,
        batches_per_superbatch,
        start_superbatch: 1,
        end_superbatch,
    })
}

/// Where a run reads and writes, and what does not change its result.
pub struct RunFiles<'a> {
    pub rows: &'a Path,
    pub folder: &'a Path,
    pub threads: u8,
}

/// What the command line leaves to the rows' manifest: `None` takes the
/// corpus's `K`, and a checkpoint a pass.
pub struct Settings {
    pub width: u16,
    pub output_scale: Option<u16>,
    pub result_weight: f32,
    pub learning_rate_start: f32,
    pub learning_rate_end: f32,
    pub batch_size: usize,
    pub rows_seen: usize,
    pub checkpoint_rows: Option<usize>,
    pub seed: u64,
}

impl Settings {
    fn recipe(&self, training: &TrainingFile) -> Result<TrainingRecipe, String> {
        let output_scale = match (self.output_scale, training.unit_scale) {
            (Some(given), Some(unit)) if given != unit && training.target_scales.is_some() => {
                return Err(format!(
                    "the rows' targets were put at K {unit}, not {given}"
                ));
            }
            (Some(given), _) => given,
            (None, Some(unit)) => unit,
            (None, None) => {
                return Err("the rows give no output scale; --scale is needed".to_string());
            }
        };
        Ok(TrainingRecipe {
            architecture: Architecture::new(self.width, output_scale)?,
            checkpoint_rows: self.checkpoint_rows.unwrap_or(training.rows.rows),
            result_weight: self.result_weight,
            learning_rate_start: self.learning_rate_start,
            learning_rate_end: self.learning_rate_end,
            batch_size: self.batch_size,
            rows_seen: self.rows_seen,
            seed: self.seed,
        })
    }
}

/// Trains, then writes the engine's file into every checkpoint's folder.
pub fn train(settings: &Settings, files: &RunFiles) -> Result<(), String> {
    if !cfg!(feature = "cuda") {
        return Err("training needs a build with --features cuda".to_string());
    }
    if !(0.0..=1.0).contains(&settings.result_weight) {
        return Err(format!(
            "result weight {} is outside 0 to 1",
            settings.result_weight
        ));
    }
    let (training, rows) = TrainingFile::open(files.rows)?;
    let recipe = settings.recipe(&training)?;
    let unit = f64::from(recipe.architecture.output_scale());
    let output_scales = training.target_scales.unwrap_or([unit; OUTPUTS]);
    let steps = steps(recipe.rows_seen, recipe.batch_size, recipe.checkpoint_rows)?;
    if let Some(parent) = files.folder.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::create_dir(files.folder).map_err(|e| format!("{}: {e}", files.folder.display()))?;
    let folder = files
        .folder
        .to_str()
        .ok_or("the run's folder is not a plain name")?;

    let rows_seen = steps.end_superbatch * steps.batches_per_superbatch * steps.batch_size;
    let passes = rows_seen as f64 / rows.len() as f64;
    let lambda = 1.0 - recipe.result_weight;
    println!(
        "K {unit}, result weight {} (lambda {lambda}), {rows_seen} rows seen, {passes:.2} passes, {} checkpoints",
        recipe.result_weight, steps.end_superbatch
    );

    let schedule = TrainingSchedule {
        net_id: NET_ID.to_string(),
        eval_scale: f32::from(recipe.architecture.output_scale()),
        steps,
        wdl_scheduler: ConstantWDL {
            value: recipe.result_weight,
        },
        lr_scheduler: CosineByBatch {
            start: recipe.learning_rate_start,
            end: recipe.learning_rate_end,
            steps,
        },
        save_rate: 1,
    };
    let local = LocalSettings {
        threads: files.threads.into(),
        test_set: None,
        output_directory: folder,
        batch_queue_size: 64,
    };
    let rows_in_file = rows.len();
    let reader = SeededReader::new(rows, recipe.seed)?;
    let mut network =
        Network::untrained(recipe.architecture, recipe.seed).with_output_scales(output_scales);
    let started = Instant::now();
    network.trainer.run(&schedule, &local, &reader);
    let seconds = started.elapsed().as_secs_f64();

    let batches = steps.batches_per_superbatch;
    let checkpoints = (1..=steps.end_superbatch)
        .map(|superbatch| {
            let rows_seen = superbatch * batches * steps.batch_size;
            let passes = rows_seen as f64 / rows_in_file as f64;
            let progress = Progress {
                superbatch,
                rows_seen,
                passes,
            };
            let folder = files.folder.join(checkpoint_folder(superbatch));
            finish_checkpoint(
                &mut network,
                &folder,
                progress,
                superbatch == steps.end_superbatch,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    let manifest = RunManifest {
        schema: SCHEMA,
        lambda,
        optimiser: format!("{:?}", AdamWParams::default()),
        rows_file: files.rows.to_path_buf(),
        rows_sha256: training.rows.sha256,
        corpus_manifest_sha256: training.corpus_manifest_sha256,
        rows_in_file,
        labels_exact: training.labels_exact,
        scales_of_the_rows: training.scales,
        output_scales,
        target_ratios: output_scales
            .map(|scale| f64::from(recipe.architecture.output_scale()) / scale),
        recipe,
        superbatches: steps.end_superbatch,
        batches_per_superbatch: batches,
        rows_seen,
        passes,
        checkpoints,
        seconds,
        bullet_revision: bullet_revision(),
        tool_sha256: tool_sha256()?,
    };
    write_json(&files.folder.join(RUN_MANIFEST), &manifest)
}

/// The folder of a checkpoint in its run's.
pub fn checkpoint_folder(superbatch: usize) -> String {
    format!("{NET_ID}-{superbatch}")
}

/// Makes a checkpoint of what Bullet left: the engine's file from the float
/// weights, and no more of the optimiser than the last one needs.
fn finish_checkpoint(
    network: &mut Network,
    folder: &Path,
    progress: Progress,
    is_last: bool,
) -> Result<CheckpointManifest, String> {
    network.load_floats(&folder.join(FLOAT_WEIGHTS))?;
    let manifest = CheckpointManifest::write(network, folder, progress)?;
    // Bullet's own saver was given nothing to save and leaves these empty.
    let mut unused = vec!["raw.bin", "quantised.bin"];
    if !is_last {
        unused.extend([
            "optimiser_state/momentum.bin",
            "optimiser_state/velocity.bin",
        ]);
    }
    for name in unused {
        std::fs::remove_file(folder.join(name)).map_err(|e| format!("{name}: {e}"))?;
    }
    println!(
        "{}: {}, {:.2} passes",
        folder.display(),
        manifest.net,
        progress.passes
    );
    Ok(manifest)
}

/// The pinned revision, read from the crate's own manifest.
fn bullet_revision() -> String {
    let revision = include_str!("../Cargo.toml")
        .split("rev = \"")
        .nth(1)
        .unwrap_or_default();
    revision.chars().take_while(|&c| c != '"').collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered(count: usize) -> Vec<ChessBoard> {
        let row = |n| ChessBoard {
            score: n as i16,
            ..ChessBoard::default()
        };
        (0..count).map(row).collect()
    }

    fn read(reader: &SeededReader, skip: usize, count: usize) -> Vec<i16> {
        let mut scores = Vec::new();
        reader.read_chunks(skip, |chunk| {
            scores.extend(chunk.iter().map(|row| row.score));
            scores.len() >= count
        });
        scores.truncate(count);
        scores
    }

    #[test]
    fn every_pass_has_all_rows_in_an_order_of_the_seed_and_the_pass() {
        let reader = SeededReader::new(numbered(1000), 7).unwrap();
        let three = read(&reader, 0, 3000);
        let passes: Vec<&[i16]> = three.chunks(1000).collect();
        for pass in &passes {
            let mut sorted = pass.to_vec();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..1000).collect::<Vec<i16>>());
        }
        assert!(passes[0] != passes[1] && passes[1] != passes[2]);
        assert_eq!(read(&reader, 0, 3000), three);
        assert_eq!(read(&reader, 1300, 1700), three[1300..]);
        let other = SeededReader::new(numbered(1000), 8).unwrap();
        assert_ne!(read(&other, 0, 1000), passes[0]);
        assert!(SeededReader::new(Vec::new(), 7).is_err());
    }

    #[test]
    fn a_schedule_sees_the_rows_asked_for_at_any_interval() {
        // 1,000 batches with 10.5 intervals in them, one, and a tenth of one.
        for (interval, superbatches, batches) in [
            (1_523_810, 11, 91),
            (16_000_000, 1, 1000),
            (160_000_000, 1, 1000),
        ] {
            let steps = steps(16_000_000, 16_000, interval).unwrap();
            assert_eq!(
                (steps.end_superbatch, steps.batches_per_superbatch),
                (superbatches, batches)
            );
        }
        assert!(steps(100, 16_384, 1000).is_err());
    }

    #[test]
    fn the_rate_falls_from_the_first_batch_to_the_last() {
        let steps = TrainingSteps {
            batch_size: 1,
            batches_per_superbatch: 5,
            start_superbatch: 1,
            end_superbatch: 3,
        };
        let rate = CosineByBatch {
            start: 0.5,
            end: 0.1,
            steps,
        };
        assert_eq!((rate.lr(0, 1), rate.lr(4, 3)), (0.5, 0.1));
        // Batch 7 of 0 to 14 is the middle.
        assert!((rate.lr(2, 2) - 0.3).abs() < 1e-6);
    }

    #[test]
    fn a_run_takes_the_corpus_s_scale_and_cannot_contradict_scaled_targets() {
        let training = |scales: serde_json::Value| -> TrainingFile {
            let fit = serde_json::json!({"rows": 0, "scale": null, "likelihood_scale": null});
            serde_json::from_value(serde_json::json!({
                "schema": "", "rows": {"file": "", "rows": 500, "sha256": ""},
                "counts": {"games": 0, "plies": 0, "dropped": {}, "rows": 500,
                    "unique_positions": 0, "results": [0, 0, 0]},
                "recipe": {"games": null, "first_ply": 0, "max_cp": null, "max_clock": null,
                    "drop_repeats": false, "own_output_scales": false},
                "order_seed": 1, "corpus_manifest_sha256": "", "labels_exact": true,
                "unit_scale": 153, "target_scales": scales,
                "scales": {"measure": "", "overall": fit, "by_output": vec![fit.clone(); OUTPUTS]},
                "rules": [], "drop_order": [], "tool_sha256": ""
            }))
            .unwrap()
        };
        let settings = |output_scale| Settings {
            width: 8,
            output_scale,
            result_weight: 0.5,
            learning_rate_start: 0.1,
            learning_rate_end: 0.1,
            batch_size: 10,
            rows_seen: 1000,
            checkpoint_rows: None,
            seed: 1,
        };
        let scale =
            |recipe: Result<TrainingRecipe, String>| recipe.map(|r| r.architecture.output_scale());
        let (plain, scaled) = (
            training(serde_json::json!(null)),
            training(serde_json::json!(vec![150.0; OUTPUTS])),
        );
        assert_eq!(scale(settings(None).recipe(&plain)), Ok(153));
        assert_eq!(scale(settings(Some(400)).recipe(&plain)), Ok(400));
        assert_eq!(scale(settings(Some(153)).recipe(&scaled)), Ok(153));
        assert!(settings(Some(400)).recipe(&scaled).is_err());
        assert_eq!(settings(None).recipe(&plain).unwrap().checkpoint_rows, 500);
    }
}
