//! A checkpoint's loss on held-out rows: against the games' results and
//! against the search's scores, from the engine's file and from the float
//! weights.

use std::path::{Path, PathBuf};

use bullet::game::formats::bulletformat::ChessBoard;

use crate::{
    evaluate::{EngineNetwork, FloatNetwork, output_of},
    network::OUTPUTS,
    scale::sigmoid,
    sha256::hex_digest,
    stream::in_parallel,
};

/// Lower edges of the label bands, in the size of a row's target.
const BANDS: [u16; 6] = [0, 50, 100, 200, 400, 800];
const GROUPS: usize = 1 + OUTPUTS + BANDS.len();

/// A checkpoint folder: float weights, and the engine's file made from them.
pub struct Checkpoint {
    pub net: PathBuf,
    engine: EngineNetwork,
    float: FloatNetwork,
}

impl Checkpoint {
    pub fn open(folder: &Path) -> Result<Self, String> {
        let entries =
            std::fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        let nets: Vec<PathBuf> = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|ending| ending == "net"))
            .collect();
        let [net] = &nets[..] else {
            return Err(format!(
                "{}: {} engine files, not one",
                folder.display(),
                nets.len()
            ));
        };
        let file = std::fs::read(net).map_err(|e| format!("{}: {e}", net.display()))?;
        if net.file_stem().and_then(|stem| stem.to_str()) != Some(&hex_digest(&file)[..12]) {
            return Err(format!("{}: not named by its content", net.display()));
        }
        let engine = EngineNetwork::parse(&file).map_err(|e| format!("{}: {e}", net.display()))?;
        let float = FloatNetwork::read(&folder.join(FLOAT_WEIGHTS), engine.architecture())?;
        Ok(Self {
            net: net.clone(),
            engine,
            float,
        })
    }

    pub fn output_scale(&self) -> u16 {
        self.engine.architecture().output_scale()
    }
}

/// Where Bullet leaves a checkpoint's float weights.
pub const FLOAT_WEIGHTS: &str = "optimiser_state/weights.bin";

/// Sums over the rows of a group.
#[derive(Clone, Copy, Default)]
struct Sums {
    rows: usize,
    /// Squared errors against the result and against the score, from the
    /// engine's file and then from the float weights.
    errors: [[f64; 2]; 2],
}

pub struct GroupLoss {
    pub name: String,
    pub rows: usize,
    pub engine: Loss,
    pub float: Loss,
}

/// Mean squared errors of the chance of winning.
#[derive(Clone, Copy)]
pub struct Loss {
    /// Against the game's result: lambda 0.
    pub results: f64,
    /// Against the search's score: lambda 1.
    pub scores: f64,
}

pub struct Report {
    pub groups: Vec<GroupLoss>,
    /// The mean and the largest distance between the two values.
    pub mean_gap: f64,
    pub largest_gap: f64,
}

pub fn losses(checkpoint: &Checkpoint, rows: &[ChessBoard]) -> Result<Report, String> {
    let scale = f64::from(checkpoint.output_scale());
    let parts = in_parallel(rows, |rows| {
        let mut sums = [Sums::default(); GROUPS];
        let (mut total_gap, mut largest_gap) = (0.0, 0.0f64);
        for row in rows {
            let values = [
                checkpoint.engine.value(row) as f64,
                checkpoint.float.value(row),
            ];
            let gap = (values[0] - values[1]).abs();
            total_gap += gap;
            largest_gap = largest_gap.max(gap);

            let targets = [
                f64::from(row.result) / 2.0,
                sigmoid(f64::from(row.score) / scale),
            ];
            let errors =
                values.map(|value| targets.map(|target| (sigmoid(value / scale) - target).powi(2)));
            for group in [0, 1 + output_of(row), 1 + OUTPUTS + band_of(row)] {
                sums[group].add(&Sums { rows: 1, errors });
            }
        }
        Ok((sums, total_gap, largest_gap))
    })?;

    let mut sums = [Sums::default(); GROUPS];
    let (mut total_gap, mut largest_gap) = (0.0, 0.0f64);
    for (part, part_gap, part_largest) in parts {
        for (sum, part) in sums.iter_mut().zip(&part) {
            sum.add(part);
        }
        total_gap += part_gap;
        largest_gap = largest_gap.max(part_largest);
    }

    let outputs = (0..OUTPUTS).map(|output| format!("output {output}"));
    let bands = BANDS.iter().map(|edge| format!("target {edge}+"));
    let names = std::iter::once("all".to_string())
        .chain(outputs)
        .chain(bands);
    let groups = names
        .zip(sums)
        .map(|(name, sums)| {
            let mean = |[results, scores]: [f64; 2]| {
                let rows = sums.rows as f64;
                Loss {
                    results: results / rows,
                    scores: scores / rows,
                }
            };
            GroupLoss {
                name,
                rows: sums.rows,
                engine: mean(sums.errors[0]),
                float: mean(sums.errors[1]),
            }
        })
        .collect();
    Ok(Report {
        groups,
        mean_gap: total_gap / rows.len() as f64,
        largest_gap,
    })
}

impl Sums {
    fn add(&mut self, other: &Self) {
        self.rows += other.rows;
        for (total, error) in self
            .errors
            .iter_mut()
            .flatten()
            .zip(other.errors.iter().flatten())
        {
            *total += error;
        }
    }
}

fn band_of(row: &ChessBoard) -> usize {
    let size = row.score.unsigned_abs();
    BANDS.iter().rposition(|&edge| size >= edge).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let file = network.engine_file().unwrap();
        std::fs::write(
            folder.join(format!("{}.net", &hex_digest(&file)[..12])),
            file,
        )
        .unwrap();
        std::fs::write(folder.join(FLOAT_WEIGHTS), network.float_file().unwrap()).unwrap();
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
        let report = losses(&checkpoint, &rows).unwrap();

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
        near(group("output 0").engine.results, 0.142537);
        near(group("output 0").engine.scores, 0.011794);
        near(group("output 7").float.results, 0.0);
        near(group("output 7").float.scores, 0.249877);
        near(group("all").float.scores, 0.130835);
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
}
