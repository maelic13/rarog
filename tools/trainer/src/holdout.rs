//! A checkpoint's loss on held-out rows: against the games' results and
//! against the search's scores, from the engine's file and from the float
//! weights, and the checkpoint of a run that validation chooses.

use std::path::Path;

use bullet::game::formats::bulletformat::ChessBoard;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    checkpoint::{Checkpoint, Progress},
    evaluate::output_of,
    network::OUTPUTS,
    row_file::{read_json, write_json},
    scale::{ScaleFits, sigmoid},
    stream::{Corpus, in_parallel},
    train::{RUN_MANIFEST, checkpoint_folder},
};

/// Lower edges of the label bands, in the size of a row's target.
const BANDS: [u16; 6] = [0, 50, 100, 200, 400, 800];
const GROUPS: usize = 1 + OUTPUTS + BANDS.len();

/// The scales that turn a value into a chance of winning. They are the
/// corpus's, not a network's, so any two networks are measured alike.
pub struct Measure {
    /// The corpus's `K`, for every output.
    common: f64,
    /// Each output at its own scale; at the common one where it has none.
    own: [f64; OUTPUTS],
}

impl Measure {
    pub fn of(scales: &ScaleFits) -> Result<Self, String> {
        let common = f64::from(scales.unit()?);
        Ok(Self {
            common,
            own: scales
                .by_output
                .each_ref()
                .map(|fit| fit.scale.unwrap_or(common)),
        })
    }
}

/// Mean squared errors of the chance of winning.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Loss {
    /// Against the game's result: lambda 0.
    pub results: f64,
    /// Against the search's score: lambda 1.
    pub scores: f64,
}

/// A loss under each way to turn values into chances.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Losses {
    /// Every output at the corpus's `K`.
    pub at_k: Loss,
    /// Every output at its own scale.
    pub at_own_scales: Loss,
}

/// Sums over the rows of a group, and then their means.
#[derive(Clone, Copy, Default)]
struct Sums {
    rows: usize,
    engine: Losses,
    float: Losses,
    /// The distance between the engine's value and the float weights'.
    gap: f64,
}

pub struct GroupLoss {
    pub name: String,
    pub rows: usize,
    pub engine: Losses,
    pub float: Losses,
    pub mean_gap: f64,
}

pub struct Report {
    pub groups: Vec<GroupLoss>,
    pub largest_gap: f64,
}

impl Report {
    /// The losses over all rows.
    pub fn overall(&self) -> &GroupLoss {
        &self.groups[0]
    }
}

pub fn losses(
    checkpoint: &Checkpoint,
    rows: &[ChessBoard],
    measure: &Measure,
) -> Result<Report, String> {
    let parts = in_parallel(rows, |rows| {
        let mut sums = [Sums::default(); GROUPS];
        let mut largest_gap = 0.0f64;
        for row in rows {
            let output = output_of(row);
            let (target, result) = (f64::from(row.score), f64::from(row.result) / 2.0);
            let error = |value: f64, scale: f64| {
                let chance = sigmoid(value / scale);
                Loss {
                    results: (chance - result).powi(2),
                    scores: (chance - sigmoid(target / scale)).powi(2),
                }
            };
            let errors = |value: f64| Losses {
                at_k: error(value, measure.common),
                at_own_scales: error(value, measure.own[output]),
            };
            let (engine, float) = (
                checkpoint.engine.value(row) as f64,
                checkpoint.float.value(row),
            );
            let gap = (engine - float).abs();
            largest_gap = largest_gap.max(gap);
            let one = Sums {
                rows: 1,
                engine: errors(engine),
                float: errors(float),
                gap,
            };
            for group in [0, 1 + output, 1 + OUTPUTS + band_of(row)] {
                sums[group].add(&one);
            }
        }
        Ok((sums, largest_gap))
    })?;

    let mut sums = [Sums::default(); GROUPS];
    let mut largest_gap = 0.0f64;
    for (part, part_largest) in parts {
        for (sum, part) in sums.iter_mut().zip(&part) {
            sum.add(part);
        }
        largest_gap = largest_gap.max(part_largest);
    }

    let outputs = (0..OUTPUTS).map(|output| format!("output {output}"));
    let bands = BANDS.iter().map(|edge| format!("target {edge}+"));
    let names = std::iter::once("all".to_string())
        .chain(outputs)
        .chain(bands);
    let groups = names.zip(sums).map(|(name, sums)| {
        let rows = sums.rows as f64;
        GroupLoss {
            name,
            rows: sums.rows,
            engine: sums.engine.over(rows),
            float: sums.float.over(rows),
            mean_gap: sums.gap / rows,
        }
    });
    Ok(Report {
        groups: groups.collect(),
        largest_gap,
    })
}

impl Loss {
    fn add(&mut self, other: Self) {
        self.results += other.results;
        self.scores += other.scores;
    }

    fn over(self, rows: f64) -> Self {
        Self {
            results: self.results / rows,
            scores: self.scores / rows,
        }
    }
}

impl Losses {
    fn add(&mut self, other: Self) {
        self.at_k.add(other.at_k);
        self.at_own_scales.add(other.at_own_scales);
    }

    fn over(self, rows: f64) -> Self {
        Self {
            at_k: self.at_k.over(rows),
            at_own_scales: self.at_own_scales.over(rows),
        }
    }
}

impl Sums {
    fn add(&mut self, other: &Self) {
        self.rows += other.rows;
        self.engine.add(other.engine);
        self.float.add(other.float);
        self.gap += other.gap;
    }
}

/// How validation chooses, in words, for the manifest.
const CRITERION: &str = "the engine file's lowest loss against results (lambda 0) on the validation rows, in \
     the unit the run was trained in; the earlier checkpoint where two are equal";

/// The scales a run was trained at. Its values are chances at those, and a loss
/// at the others charges it for the difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TrainedAt {
    K,
    OwnScales,
}

impl TrainedAt {
    fn of(output_scales: &[f64; OUTPUTS]) -> Self {
        if output_scales.iter().all(|scale| scale == &output_scales[0]) {
            Self::K
        } else {
            Self::OwnScales
        }
    }

    fn loss(self, losses: &Losses) -> Loss {
        match self {
            Self::K => losses.at_k,
            Self::OwnScales => losses.at_own_scales,
        }
    }
}

/// One checkpoint's line in a run's table.
#[derive(Clone, Serialize)]
pub struct ValidationLine {
    #[serde(flatten)]
    pub progress: Progress,
    pub net: String,
    pub trained_at: TrainedAt,
    #[serde(flatten)]
    pub losses: Losses,
}

/// What a run's manifest gains when validation has read it.
#[derive(Serialize)]
pub struct Validation {
    criterion: &'static str,
    corpus_manifest_sha256: String,
    pub checkpoints: Vec<ValidationLine>,
    pub chosen: String,
}

#[derive(Deserialize)]
struct RunSummary {
    corpus_manifest_sha256: String,
    checkpoints: Vec<Progress>,
}

/// Reads every checkpoint of a run on the validation rows, and writes the table
/// and the choice into the run's manifest. The test rows are not touched.
pub fn validate_run(run: &Path, corpus_folder: &Path) -> Result<Validation, String> {
    let path = run.join(RUN_MANIFEST);
    let summary: RunSummary = read_json(&path)?;
    let corpus_manifest_sha256 = Corpus::manifest_sha256(corpus_folder)?;
    if summary.corpus_manifest_sha256 != corpus_manifest_sha256 {
        return Err(format!("{}: trained on another corpus", run.display()));
    }
    let corpus = Corpus::open(corpus_folder)?;
    let measure = Measure::of(&corpus.scales)?;
    let rows = corpus.validation_rows(corpus_folder)?;

    let read = |progress: &Progress| {
        let checkpoint = Checkpoint::open(&run.join(checkpoint_folder(progress.superbatch)))?;
        let losses = losses(&checkpoint, &rows, &measure)?.overall().engine;
        Ok(ValidationLine {
            progress: *progress,
            trained_at: TrainedAt::of(&checkpoint.manifest.output_scales),
            net: checkpoint.manifest.net,
            losses,
        })
    };
    let checkpoints = summary
        .checkpoints
        .iter()
        .map(read)
        .collect::<Result<Vec<_>, String>>()?;
    let chosen = chosen(&checkpoints)
        .ok_or("the run has no checkpoint")?
        .net
        .clone();
    let validation = Validation {
        criterion: CRITERION,
        corpus_manifest_sha256,
        checkpoints,
        chosen,
    };

    let mut manifest: Value = read_json(&path)?;
    manifest["validation"] = serde_json::to_value(&validation).map_err(|e| e.to_string())?;
    write_json(&path, &manifest)?;
    Ok(validation)
}

fn chosen(lines: &[ValidationLine]) -> Option<&ValidationLine> {
    let loss = |line: &ValidationLine| line.trained_at.loss(&line.losses).results;
    // `min_by` keeps the first of equals.
    lines.iter().min_by(|a, b| loss(a).total_cmp(&loss(b)))
}

fn band_of(row: &ChessBoard) -> usize {
    let size = row.score.unsigned_abs();
    BANDS.iter().rposition(|&edge| size >= edge).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checkpoint::CheckpointManifest;
    use crate::network::{Architecture, Network};
    use crate::rows::Position;

    /// A network whose value is known: every weight zero but one output's
    /// bias, so the losses can be worked out by hand.
    #[test]
    fn losses_are_the_squared_errors_of_the_chances() {
        let folder = std::env::temp_dir().join(format!("rarog-holdout-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("optimiser_state")).unwrap();
        let architecture = Architecture::new(4, 100).unwrap();
        // Output 0 answers 0.5, a value of 50 at this scale; output 7 answers 0.
        let network =
            Network::with_output_biases(architecture, [0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        std::fs::write(
            folder.join(crate::checkpoint::FLOAT_WEIGHTS),
            network.float_file().unwrap(),
        )
        .unwrap();
        let progress = Progress {
            superbatch: 1,
            rows_seen: 1,
            passes: 1.0,
        };
        CheckpointManifest::write(&network, &folder, progress).unwrap();
        let checkpoint = Checkpoint::open(&folder).unwrap();
        std::fs::remove_dir_all(&folder).unwrap();

        let row = |fen: &str, score: i16, result: u8| {
            let mut row = Position::parse(fen).unwrap().row().unwrap();
            (row.score, row.result) = (score, result);
            row
        };
        let start = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";
        let rows = [
            row("4k3/8/8/8/8/8/8/4K3 w - -", 100, 2),
            row(start, -900, 1),
        ];
        let report = {
            // Output 0 has a scale of its own, 200; the rest are at 100.
            let mut own = [100.0; OUTPUTS];
            own[0] = 200.0;
            losses(&checkpoint, &rows, &Measure { common: 100.0, own }).unwrap()
        };

        // 1/(1+e^-0.5) = 0.622459, 1/(1+e^-1) = 0.731059, 1/(1+e^9) = 0.000123.
        let near = |value: f64, expected: f64| {
            assert!((value - expected).abs() < 1e-5, "{value} {expected}");
        };
        let group = |name: &str| {
            report
                .groups
                .iter()
                .find(|group| group.name == name)
                .unwrap()
        };
        near(group("output 0").engine.at_k.results, 0.142537);
        near(group("output 0").engine.at_k.scores, 0.011794);
        near(group("output 7").float.at_k.results, 0.0);
        near(group("output 7").float.at_k.scores, 0.249877);
        near(group("all").float.at_k.scores, 0.130835);
        // 1/(1+e^-0.25) = 0.562177, 1/(1+e^-0.5) = 0.622459.
        near(group("output 0").engine.at_own_scales.results, 0.191689);
        near(group("output 0").engine.at_own_scales.scores, 0.003634);
        near(group("output 7").engine.at_own_scales.scores, 0.249877);
        assert_eq!(
            (
                group("target 100+").rows,
                group("target 800+").rows,
                group("target 50+").rows
            ),
            (1, 1, 0)
        );
        assert!(report.largest_gap < 1e-3);
    }

    #[test]
    fn validation_chooses_the_lowest_loss_against_results_in_the_run_s_unit() {
        let lines = |trained_at: TrainedAt| {
            let line = |superbatch: usize, at_k: f64, at_own: f64, scores: f64| ValidationLine {
                progress: Progress {
                    superbatch,
                    rows_seen: 0,
                    passes: 0.0,
                },
                net: superbatch.to_string(),
                trained_at,
                losses: Losses {
                    at_k: Loss {
                        results: at_k,
                        scores,
                    },
                    at_own_scales: Loss {
                        results: at_own,
                        scores,
                    },
                },
            };
            [
                line(1, 0.1, 0.5, 0.4),
                line(2, 0.4, 0.2, 0.3),
                line(3, 0.1, 0.2, 0.1),
                line(4, 0.2, 0.3, 0.0),
            ]
        };
        assert_eq!(chosen(&lines(TrainedAt::K)).unwrap().net, "1");
        assert_eq!(chosen(&lines(TrainedAt::OwnScales)).unwrap().net, "2");
        assert!(chosen(&[]).is_none());
        assert_eq!(TrainedAt::of(&[153.0; OUTPUTS]), TrainedAt::K);
        let mut scales = [153.0; OUTPUTS];
        scales[7] = 183.0;
        assert_eq!(TrainedAt::of(&scales), TrainedAt::OwnScales);
    }
}
