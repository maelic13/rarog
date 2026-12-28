//! The network's evaluation: one hidden layer, the same weights for both
//! perspectives, and an output chosen by the count of men.
//!
//! For each perspective every man on the board switches on one input, and
//! the hidden layer sums the weights of those inputs. The output reads both
//! sums, clamped and squared, the side to move's first.

#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
mod avx2;
pub mod check;
pub mod file;
pub mod layer;
pub mod thread;

use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use crate::board::{Board, Color, Man, Placed, Square};
use crate::infra;
use crate::search::types::VALUE_TB_WIN_IN_MAX_PLY;

use super::accumulator::View;
use file::{HIDDEN_ONE, Header, INPUTS, NetworkError, OUTPUT_ONE, OUTPUTS, ROWS};
use layer::{Layer, MAX_BLOCK_WEIGHT};

// `WIDTH`, the neurons of this build's networks, and if a network is inside
// this build, `EMBEDDED_FILE`, its file, and `EMBEDDED_LAYERS`, its layers.
include!(concat!(env!("OUT_DIR"), "/network_build.rs"));

/// A network in use: the engine holds it and each search thread reads it.
pub type SharedNetwork = Network<WIDTH>;

/// The network inside this build. The compiler makes it from the file, which
/// the build script has checked, so the engine reads its weights where they
/// lie in the program.
static EMBEDDED: Option<SharedNetwork> = match (EMBEDDED_FILE, EMBEDDED_LAYERS) {
    (Some(file), Some(layers)) => Some(Network::new(Layers::Embedded(layers), layers, file)),
    _ => None,
};

/// The network inside this build, if it has one.
pub fn embedded() -> Option<SharedNetwork> {
    EMBEDDED.clone()
}

/// Why a path gave no network.
#[derive(Debug)]
pub enum LoadError {
    Unreadable(std::io::Error),
    Refused(NetworkError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(err) => write!(f, "cannot read it: {err}"),
            Self::Refused(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for LoadError {}

/// The network in the file at `path`.
pub fn load(path: &str) -> Result<SharedNetwork, LoadError> {
    let file = std::fs::read(path).map_err(LoadError::Unreadable)?;
    Network::read(&file).map_err(LoadError::Refused)
}

impl<const W: usize> Layer<W> {
    /// A row of a file's values.
    const fn read(values: &[[u8; 2]], row: usize) -> Self {
        let mut layer = Self([0; W]);
        let mut neuron = 0;
        while neuron < W {
            layer.0[neuron] = i16::from_le_bytes(values[row * W + neuron]);
            neuron += 1;
        }
        layer
    }

    /// Adds a man's weights. No board takes a sum past 16 bits: a file that
    /// could is refused.
    #[inline]
    fn add(&mut self, weights: &Self) {
        for (sum, weight) in self.0.iter_mut().zip(&weights.0) {
            *sum += weight;
        }
    }

    /// The sum over the neurons of the clamped value, squared, times its
    /// weight.
    #[inline]
    fn weighted_squares(&self, weights: &Self) -> i64 {
        self.0
            .iter()
            .zip(&weights.0)
            .map(|(&value, &weight)| {
                let clamped = i64::from(value).clamp(0, i64::from(HIDDEN_ONE));
                clamped * clamped * i64::from(weight)
            })
            .sum()
    }
}

/// The least and the greatest that the arithmetic can reach over all outputs,
/// whatever the hidden layer holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// Of the weighted sum, and of any part of it.
    pub sum_min: i64,
    pub sum_max: i64,
    /// Of the product with the output's scale.
    pub product_min: i64,
    pub product_max: i64,
}

/// The narrowest integers that hold every sum and product of a network.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arithmetic {
    Bits32,
    Bits64,
}

impl Bounds {
    pub fn arithmetic(&self) -> Arithmetic {
        let cases = [
            self.sum_min,
            self.sum_max,
            self.product_min,
            self.product_max,
        ];
        if cases.iter().all(|&case| i32::try_from(case).is_ok()) {
            Arithmetic::Bits32
        } else {
            Arithmetic::Bits64
        }
    }
}

/// How an output's sum is taken from the kept hidden layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputSum {
    /// By [`Layer::sum_in_blocks`]: no output weight is too large for it.
    Blocks,
    /// In 64 bits, as from nothing.
    Bits64,
}

/// A network's layers, in the order of its file's rows, and where they lie.
#[derive(Clone)]
enum Layers<const W: usize> {
    /// In the program itself.
    Embedded(&'static [Layer<W>; ROWS]),
    /// Read from a file.
    Loaded(Arc<[Layer<W>; ROWS]>),
}

impl<const W: usize> Deref for Layers<W> {
    type Target = [Layer<W>; ROWS];

    #[inline]
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Embedded(layers) => layers,
            Self::Loaded(layers) => layers,
        }
    }
}

/// A network with `W` neurons for each perspective. A clone shares the layers.
#[derive(Clone)]
pub struct Network<const W: usize> {
    layers: Layers<W>,
    output_biases: [i16; OUTPUTS],
    scale: u32,
    output_sum: OutputSum,
}

impl<const W: usize> Network<W> {
    /// The network a file holds, or why this build cannot use it.
    pub fn read(file: &[u8]) -> Result<Self, NetworkError> {
        let Header { width, .. } = Header::read(file)?;
        if usize::try_from(width) != Ok(W) {
            return Err(NetworkError::Width {
                file: width,
                build: W,
            });
        }
        let values = file::weights(file, W)?;
        let layers: Arc<[Layer<W>]> = (0..ROWS).map(|row| Layer::read(values, row)).collect();
        let Ok(layers) = Arc::<[Layer<W>; ROWS]>::try_from(layers) else {
            unreachable!("a layer was read for each row")
        };
        Ok(Self::new(
            Layers::Loaded(Arc::clone(&layers)),
            &layers,
            file,
        ))
    }

    /// The network of `layers`, whose rows are given apart since a constant
    /// cannot look them up, with the rest of its checked `file`.
    const fn new(layers: Layers<W>, rows: &[Layer<W>; ROWS], file: &[u8]) -> Self {
        let values = file::values(file);
        let mut output_biases = [0; OUTPUTS];
        let mut output = 0;
        while output < OUTPUTS {
            output_biases[output] = i16::from_le_bytes(values[ROWS * W + output]);
            output += 1;
        }
        Self {
            layers,
            output_biases,
            scale: file::scale(file),
            output_sum: output_sum(rows),
        }
    }

    /// Whether the network came from a file and not from the build.
    pub fn is_loaded(&self) -> bool {
        matches!(self.layers, Layers::Loaded(_))
    }

    fn hidden_biases(&self) -> &Layer<W> {
        &self.layers[INPUTS]
    }

    /// An output's weights, the side to move's and the other side's.
    #[inline]
    fn output_weights(&self, output: usize) -> [&Layer<W>; 2] {
        let row = INPUTS + 1 + 2 * output;
        [&self.layers[row], &self.layers[row + 1]]
    }

    /// The extremes of the arithmetic. A clamped square lies between 0 and the
    /// square of the hidden layer's one, so an output's greatest sum has it at
    /// every weight above zero and its least at every weight below.
    pub fn bounds(&self) -> Bounds {
        let one = i64::from(HIDDEN_ONE);
        let mut bounds = Bounds {
            sum_min: i64::MAX,
            sum_max: i64::MIN,
            product_min: i64::MAX,
            product_max: i64::MIN,
        };
        for (output, &bias) in self.output_biases.iter().enumerate() {
            let (mut above, mut below) = (0, 0);
            for &weight in self.output_weights(output).iter().flat_map(|side| &side.0) {
                above += i64::from(weight.max(0));
                below += i64::from(weight.min(0));
            }
            let product = |sum: i64| (one * sum + i64::from(bias)) * i64::from(self.scale);
            bounds.sum_min = bounds.sum_min.min(one * one * below);
            bounds.sum_max = bounds.sum_max.max(one * one * above);
            bounds.product_min = bounds.product_min.min(product(below));
            bounds.product_max = bounds.product_max.max(product(above));
        }
        bounds
    }

    /// The integers that hold every sum and product of this network.
    pub fn arithmetic(&self) -> Arithmetic {
        self.bounds().arithmetic()
    }

    /// How [`Self::value_of_sums`] takes this network's output.
    pub fn output_sum(&self) -> OutputSum {
        self.output_sum
    }

    /// The value of `board` for the side to move, held outside the tablebase
    /// range as every evaluation is.
    pub fn evaluate(&self, board: &Board) -> i32 {
        hold(self.value(board))
    }

    /// The arithmetic's own value of `board`, which 32 bits may not hold. Its
    /// sums fill more than a page of stack, which each caller would have to
    /// probe if it were inlined.
    #[inline(never)]
    pub fn value(&self, board: &Board) -> i64 {
        let sums = self.sums(board);
        let [ours, theirs] = by_mover(&sums, board);
        let output = output_index(board);
        let [our_weights, their_weights] = self.output_weights(output);
        let sum = ours.weighted_squares(our_weights) + theirs.weighted_squares(their_weights);
        self.value_of_output(sum, output)
    }

    /// The hidden layer's sums of `board`, White's and Black's, from nothing.
    pub fn sums(&self, board: &Board) -> [Layer<W>; 2] {
        [Color::White, Color::Black].map(|perspective| {
            let view = View::of(board, perspective);
            let mut sums = self.hidden_biases().clone();
            for placed in men(board) {
                sums.add(self.weights(view, placed));
            }
            sums
        })
    }

    /// The weights of the input a man switches on.
    #[inline]
    fn weights(&self, view: View, placed: Placed) -> &Layer<W> {
        &self.layers[input_index(view, placed)]
    }

    /// [`Self::evaluate`] from the hidden layer's sums, White's and Black's.
    fn evaluate_sums(&self, sums: &[Layer<W>; 2], board: &Board) -> i32 {
        hold(self.value_of_sums(sums, board))
    }

    /// [`Self::value`] from the hidden layer's sums, White's and Black's.
    pub fn value_of_sums(&self, sums: &[Layer<W>; 2], board: &Board) -> i64 {
        let [ours, theirs] = by_mover(sums, board);
        let output = output_index(board);
        let [our_weights, their_weights] = self.output_weights(output);
        let sum = match self.output_sum {
            OutputSum::Blocks => {
                ours.sum_in_blocks(our_weights) + theirs.sum_in_blocks(their_weights)
            }
            OutputSum::Bits64 => {
                ours.weighted_squares(our_weights) + theirs.weighted_squares(their_weights)
            }
        };
        self.value_of_output(sum, output)
    }

    /// The value from an output's sum over both perspectives.
    fn value_of_output(&self, sum: i64, output: usize) -> i64 {
        let value = sum / i64::from(HIDDEN_ONE) + i64::from(self.output_biases[output]);
        value * i64::from(self.scale) / (i64::from(HIDDEN_ONE) * i64::from(OUTPUT_ONE))
    }
}

/// A value held outside the tablebase range.
fn hold(value: i64) -> i32 {
    let limit = i64::from(VALUE_TB_WIN_IN_MAX_PLY - 1);
    infra::to_i32(value.clamp(-limit, limit))
}

/// White's and Black's as the side to move's and the other side's.
fn by_mover<'a, T>([white, black]: &'a [T; 2], board: &Board) -> [&'a T; 2] {
    match board.side_to_move() {
        Color::White => [white, black],
        Color::Black => [black, white],
    }
}

/// Every man on the board.
pub fn men(board: &Board) -> impl Iterator<Item = Placed> {
    board.occupied().filter_map(|on| {
        let (color, piece) = board.piece_at(on)?;
        Some(Placed {
            man: Man::new(color, piece),
            on,
        })
    })
}

/// The input a man switches on for one perspective. The board is seen from
/// the perspective's own side, and mirrored to keep its king on files a to d.
#[inline]
pub fn input_index(view: View, placed: Placed) -> usize {
    let side = usize::from(placed.man.color() != view.perspective);
    let kind = placed.man.piece() as usize;
    let ranks = match view.perspective {
        Color::White => 0,
        Color::Black => 56,
    };
    let files = if on_files_e_to_h(view.king) { 7 } else { 0 };
    384 * side + 64 * kind + (placed.on.index() ^ ranks ^ files)
}

/// The half of the board on which a king has it mirrored.
#[inline]
fn on_files_e_to_h(king: Square) -> bool {
    king.index() % 8 >= 4
}

/// The output a position uses: one for each four men, kings included.
#[inline]
pub fn output_index(board: &Board) -> usize {
    infra::to_usize(infra::to_i32(board.occupied_count()) - 2) / 4
}

/// By the output weights in a network's rows.
const fn output_sum<const W: usize>(rows: &[Layer<W>; ROWS]) -> OutputSum {
    let mut row = INPUTS + 1;
    while row < ROWS {
        let mut neuron = 0;
        while neuron < W {
            if rows[row].0[neuron].unsigned_abs() > MAX_BLOCK_WEIGHT {
                return OutputSum::Bits64;
            }
            neuron += 1;
        }
        row += 1;
    }
    OutputSum::Blocks
}

#[cfg(test)]
#[path = "../../tests/common/network.rs"]
pub(crate) mod fixtures;
#[cfg(test)]
mod tests;
