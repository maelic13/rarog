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
    holdout::FLOAT_WEIGHTS,
    network::{Architecture, Network},
    random::{Random, mix},
    row_file::write_json,
    scale::ScaleFits,
    sha256::hex_digest,
    stream::{TrainingFile, tool_sha256},
};

const SCHEMA: &str = "rarog-training-run-v1";
const RUN_MANIFEST: &str = "run.manifest.json";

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
    rows_in_file: usize,
    labels_exact: bool,
    /// The scales the rows ask for; the recipe holds the one trained with.
    scales_of_the_rows: ScaleFits,
    superbatches: usize,
    batches_per_superbatch: usize,
    rows_seen: usize,
    passes: f64,
    checkpoints: Vec<SavedNetwork>,
    seconds: f64,
    bullet_revision: String,
    tool_sha256: String,
}

#[derive(Serialize)]
struct SavedNetwork {
    superbatch: usize,
    net: String,
    sha256: String,
}

/// A superbatch is close to one pass over the rows. The two whole numbers are
/// chosen so that the rows seen are the ones asked for, to within half a batch
/// a superbatch.
fn steps(
    rows_seen: usize,
    batch_size: usize,
    rows_in_file: usize,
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
    let pass = nearest(rows_in_file, batch_size).max(1);
    let end_superbatch = nearest(batches, pass).max(1);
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
    /// A checkpoint every so many superbatches; the last is always kept.
    pub save_every: Option<usize>,
    pub threads: u8,
}

/// Trains, then writes the engine's file into every checkpoint's folder.
pub fn train(recipe: TrainingRecipe, files: &RunFiles) -> Result<(), String> {
    if !cfg!(feature = "cuda") {
        return Err("training needs a build with --features cuda".to_string());
    }
    if !(0.0..=1.0).contains(&recipe.result_weight) {
        return Err(format!(
            "result weight {} is outside 0 to 1",
            recipe.result_weight
        ));
    }
    let (training, rows) = TrainingFile::open(files.rows)?;
    let steps = steps(recipe.rows_seen, recipe.batch_size, rows.len())?;
    std::fs::create_dir(files.folder).map_err(|e| format!("{}: {e}", files.folder.display()))?;
    let folder = files
        .folder
        .to_str()
        .ok_or("the run's folder is not a plain name")?;

    let rows_seen = steps.end_superbatch * steps.batches_per_superbatch * steps.batch_size;
    let passes = rows_seen as f64 / rows.len() as f64;
    let lambda = 1.0 - recipe.result_weight;
    println!(
        "result weight {} (lambda {lambda}), {rows_seen} rows seen, {passes:.2} passes",
        recipe.result_weight
    );

    let schedule = TrainingSchedule {
        net_id: "net".to_string(),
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
        save_rate: files.save_every.unwrap_or(steps.end_superbatch),
    };
    let settings = LocalSettings {
        threads: files.threads.into(),
        test_set: None,
        output_directory: folder,
        batch_queue_size: 64,
    };
    let rows_in_file = rows.len();
    let reader = SeededReader::new(rows, recipe.seed)?;
    let mut network = Network::untrained(recipe.architecture, recipe.seed);
    let started = Instant::now();
    network.trainer.run(&schedule, &settings, &reader);
    let seconds = started.elapsed().as_secs_f64();

    let saved = (1..=steps.end_superbatch).filter(|&superbatch| schedule.should_save(superbatch));
    let checkpoints = saved
        .map(|superbatch| {
            save_engine_file(
                &mut network,
                &files.folder.join(format!("net-{superbatch}")),
                superbatch,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;

    let manifest = RunManifest {
        schema: SCHEMA,
        lambda,
        recipe,
        optimiser: format!("{:?}", AdamWParams::default()),
        rows_file: files.rows.to_path_buf(),
        rows_sha256: training.rows.sha256,
        rows_in_file,
        labels_exact: training.labels_exact,
        scales_of_the_rows: training.scales,
        superbatches: steps.end_superbatch,
        batches_per_superbatch: steps.batches_per_superbatch,
        rows_seen,
        passes,
        checkpoints,
        seconds,
        bullet_revision: bullet_revision(),
        tool_sha256: tool_sha256()?,
    };
    write_json(&files.folder.join(RUN_MANIFEST), &manifest)
}

/// Makes the engine's file from a checkpoint's float weights, beside them.
fn save_engine_file(
    network: &mut Network,
    folder: &Path,
    superbatch: usize,
) -> Result<SavedNetwork, String> {
    network.load_floats(&folder.join(FLOAT_WEIGHTS))?;
    let file = network.engine_file()?;
    let sha256 = hex_digest(&file);
    let net = format!("{}.net", &sha256[..12]);
    std::fs::write(folder.join(&net), &file).map_err(|e| format!("{net}: {e}"))?;
    // Bullet's own saver was given nothing to save and leaves these empty.
    for empty in ["raw.bin", "quantised.bin"] {
        std::fs::remove_file(folder.join(empty)).map_err(|e| format!("{empty}: {e}"))?;
    }
    println!("superbatch {superbatch}: {net}");
    Ok(SavedNetwork {
        superbatch,
        net,
        sha256,
    })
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
    fn a_schedule_sees_the_rows_asked_for_at_any_size_of_file() {
        // 1,000 batches over files of 10.5 passes, one pass and a tenth of one.
        for (rows_in_file, superbatches, batches) in [
            (1_523_810, 11, 91),
            (16_000_000, 1, 1000),
            (160_000_000, 1, 1000),
        ] {
            let steps = steps(16_000_000, 16_000, rows_in_file).unwrap();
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
}
