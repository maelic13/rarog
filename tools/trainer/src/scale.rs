//! The output's scale: the `K` for which `1 / (1 + exp(-target / K))` fits the
//! games' results best, over a training file and for each output.

use bullet::game::formats::bulletformat::ChessBoard;
use serde::{Deserialize, Serialize};

use crate::{evaluate::output_of, network::OUTPUTS};

/// Outputs whose own scale is further than this from the overall one are named.
pub const TOLERANCE: f64 = 0.15;
/// What `K` is, in words, for the manifests.
const MEASURE: &str = "scale: the K with the least squared error of sigmoid(target / K) against the game's \
     result; likelihood_scale: the K of greatest likelihood, for comparison only";

/// Scales are `None` where the results do not rise with the targets, or are told apart by
/// them without error.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ScaleFit {
    pub rows: u64,
    /// The least squared error of the chance of winning, which is what training
    /// lowers. One row weighs at most one, however far off its target is.
    pub scale: Option<f64>,
    /// The greatest likelihood, for comparison. Drawn endings with a large
    /// score weigh without limit in it.
    pub likelihood_scale: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ScaleFits {
    measure: String,
    pub overall: ScaleFit,
    pub by_output: [ScaleFit; OUTPUTS],
}

impl ScaleFits {
    /// The overall scale as a network's file can hold it.
    pub fn unit(&self) -> Result<u16, String> {
        let scale = self
            .overall
            .scale
            .ok_or("the results do not rise with the targets")?;
        if !(0.5..4096.5).contains(&scale) {
            return Err(format!(
                "an output scale of {scale:.1} does not fit a network's file"
            ));
        }
        Ok(scale.round() as u16)
    }

    /// Every output's own scale; an error when one of them has none.
    pub fn of_outputs(&self) -> Result<[f64; OUTPUTS], String> {
        let mut scales = [0.0; OUTPUTS];
        for (output, fit) in self.by_output.iter().enumerate() {
            scales[output] = fit
                .scale
                .ok_or_else(|| format!("output {output} has no scale of its own"))?;
        }
        Ok(scales)
    }

    /// How far an output's own scale lies from the overall one, as a share.
    pub fn away(&self, fit: &ScaleFit) -> Option<f64> {
        Some(fit.scale? / self.overall.scale? - 1.0)
    }

    /// The outputs further from the overall scale than the tolerance.
    pub fn outputs_apart(&self) -> Vec<usize> {
        let is_apart = |fit: &ScaleFit| self.away(fit).is_some_and(|away| away.abs() > TOLERANCE);
        (0..OUTPUTS)
            .filter(|&output| is_apart(&self.by_output[output]))
            .collect()
    }
}

/// For every target, its rows and their results in half points.
struct Histogram(Vec<[u64; 2]>);

const TARGETS: usize = 1 << 16;

pub fn fit(rows: &[ChessBoard]) -> ScaleFits {
    let mut by_output: [Histogram; OUTPUTS] =
        std::array::from_fn(|_| Histogram(vec![[0; 2]; TARGETS]));
    for row in rows {
        let cell = &mut by_output[output_of(row)].0[(i32::from(row.score) + 32_768) as usize];
        cell[0] += 1;
        cell[1] += u64::from(row.result);
    }
    let mut all = Histogram(vec![[0; 2]; TARGETS]);
    for histogram in &by_output {
        for (total, cell) in all.0.iter_mut().zip(&histogram.0) {
            total[0] += cell[0];
            total[1] += cell[1];
        }
    }
    ScaleFits {
        measure: MEASURE.to_string(),
        overall: all.fit(),
        by_output: by_output.map(|histogram| histogram.fit()),
    }
}

impl Histogram {
    fn fit(&self) -> ScaleFit {
        let cells: Vec<Cell> = (-32_768..)
            .zip(&self.0)
            .filter(|(_, cell)| cell[0] > 0)
            .map(|(target, cell)| Cell {
                target: f64::from(target),
                rows: cell[0] as f64,
                points: cell[1] as f64 / 2.0,
            })
            .collect();
        ScaleFit {
            rows: self.0.iter().map(|cell| cell[0]).sum(),
            scale: least_squares(&cells),
            likelihood_scale: greatest_likelihood(&cells),
        }
    }
}

/// The rows that share a target.
struct Cell {
    target: f64,
    rows: f64,
    points: f64,
}

/// The error may have more than one low point, so a grid over the scales finds
/// the lowest, and a golden section search closes in between its neighbours.
fn least_squares(cells: &[Cell]) -> Option<f64> {
    // Only the part of the squared error that depends on the scale.
    let error = |log_scale: f64| -> f64 {
        let scale = log_scale.exp();
        cells
            .iter()
            .map(|cell| {
                let chance = sigmoid(cell.target / scale);
                chance * (chance * cell.rows - 2.0 * cell.points)
            })
            .sum()
    };
    const GRID: i32 = 60;
    let (least, most) = (1f64.ln(), 100_000f64.ln());
    let at = |step: i32| least + (most - least) * f64::from(step) / f64::from(GRID);
    let errors: Vec<f64> = (0..=GRID).map(|step| error(at(step))).collect();
    let best = (0..=GRID).zip(&errors).min_by(|a, b| a.1.total_cmp(b.1))?.0;
    if best == 0 || best == GRID {
        return None;
    }

    const SECTION: f64 = 0.618_033_988_749_894_9;
    let (mut low, mut high) = (at(best - 1), at(best + 1));
    for _ in 0..60 {
        let (left, right) = (high - SECTION * (high - low), low + SECTION * (high - low));
        if error(left) < error(right) {
            high = right;
        } else {
            low = left;
        }
    }
    Some(low.midpoint(high).exp())
}

/// The slope of the likelihood in `1 / K` only falls, so halving an interval
/// finds its one zero.
fn greatest_likelihood(cells: &[Cell]) -> Option<f64> {
    let slope = |steepness: f64| -> f64 {
        cells
            .iter()
            .map(|cell| cell.target * (cell.points - cell.rows * sigmoid(cell.target * steepness)))
            .sum()
    };
    let (mut low, mut high) = (0.0, 1.0);
    if slope(low) <= 0.0 || slope(high) >= 0.0 {
        return None;
    }
    for _ in 0..100 {
        let middle = f64::midpoint(low, high);
        if slope(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    Some(1.0 / high)
}

pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::Random;

    /// Two outputs with scales of their own, results drawn at those scales.
    #[test]
    fn a_known_scale_is_found_for_each_output() {
        let mut random = Random::new(3);
        let mut row = |men: u32, scale: f64| {
            let target = random.next_unit() * 600.0;
            let won =
                f64::from(random.next_unit()) < 2.0 * sigmoid(f64::from(target) / scale) - 1.0;
            ChessBoard {
                occ: (1 << men) - 1,
                score: target as i16,
                result: if won { 2 } else { 0 },
                ..ChessBoard::default()
            }
        };
        let mut rows: Vec<ChessBoard> = (0..200_000).map(|_| row(2, 130.0)).collect();
        rows.extend((0..200_000).map(|_| row(31, 200.0)));

        let fits = fit(&rows);
        let near = |fit: &ScaleFit, scale: f64| (fit.scale.unwrap() / scale - 1.0).abs() < 0.02;
        let likely = fits.by_output[0].likelihood_scale.unwrap();
        assert!((likely / 130.0 - 1.0).abs() < 0.02, "{likely}");
        assert!(
            near(&fits.by_output[0], 130.0),
            "{:?}",
            fits.by_output[0].scale
        );
        assert!(
            near(&fits.by_output[7], 200.0),
            "{:?}",
            fits.by_output[7].scale
        );
        let overall = fits.overall.scale.unwrap();
        assert_eq!(fits.outputs_apart(), [0, 7]);
        assert!((140.0..190.0).contains(&overall), "{overall}");
        assert_eq!((fits.overall.rows, fits.by_output[3].rows), (400_000, 0));
        assert!(fits.by_output[3].scale.is_none());

        // Drawn games with a won score: one row in a hundred.
        let drawn = |sign: i16| ChessBoard {
            occ: 3,
            score: sign * 20_000,
            result: 1,
            ..ChessBoard::default()
        };
        rows.extend([1, -1].into_iter().cycle().take(2_000).map(drawn));
        let output = &fit(&rows).by_output[0];
        assert!(near(output, 130.0), "{:?}", output.scale);
        assert!(output.likelihood_scale.unwrap() > 150.0);
    }
}
