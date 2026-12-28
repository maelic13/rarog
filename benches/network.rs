//! The time of each loop the network runs at an evaluated node, over 1,024
//! neurons: the number behind a change in the engine's speed, never a verdict
//! by itself.
//!
//! The weights come from as many rows as a network has, taken at random, so
//! that they are read from the caches they would be read from in a search.
//! Build it with the code generation of the tier in question.

use std::hint::black_box;
use std::time::Instant;

use rarog::eval::network::layer::Layer;

const WIDTH: usize = 1024;
/// A network's inputs.
const ROWS: usize = 768;
const SAMPLES: usize = 11;
const CALLS: u32 = 50_000;

/// Repeatable random numbers.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    /// A layer of values from `least` to `most`.
    fn layer(&mut self, least: i16, most: i16) -> Layer<WIDTH> {
        let span = u64::from(most.abs_diff(least)) + 1;
        Layer(std::array::from_fn(|_| {
            let above = i16::try_from(self.next() % span).expect("a small span");
            least + above
        }))
    }
}

/// Rows of weights, handed out in a random order.
struct Rows {
    weights: Vec<Layer<WIDTH>>,
    order: Vec<usize>,
    at: usize,
}

impl Rows {
    fn next(&mut self) -> &Layer<WIDTH> {
        let row = self.step();
        &self.weights[row]
    }

    fn step(&mut self) -> usize {
        self.at = (self.at + 1) % self.order.len();
        self.order[self.at]
    }

    fn pair(&mut self) -> [&Layer<WIDTH>; 2] {
        let (first, second) = (self.step(), self.step());
        [&self.weights[first], &self.weights[second]]
    }
}

/// Prints the median time of a call over the samples, and the best.
fn time(name: &str, mut call: impl FnMut()) {
    let mut samples: Vec<f64> = (0..SAMPLES)
        .map(|_| {
            let begun = Instant::now();
            for _ in 0..CALLS {
                call();
            }
            begun.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS)
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    println!(
        "{name:16} {:7.1} ns   (best {:.1})",
        samples[SAMPLES / 2],
        samples[0]
    );
}

fn main() {
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    let mut rows = Rows {
        weights: (0..ROWS).map(|_| random.layer(-60, 60)).collect(),
        order: Vec::new(),
        at: 0,
    };
    let rows_in_a_network = u64::try_from(ROWS).expect("a small number");
    rows.order = (0..4096)
        .map(|_| usize::try_from(random.next() % rows_in_a_network).expect("a row"))
        .collect();
    let before = random.layer(-100, 400);
    let output_weights = random.layer(-127, 127);
    let mut sums = Layer::<WIDTH>::default();

    println!("one perspective, {WIDTH} neurons, median of {SAMPLES} samples");
    time("after_move", || {
        let [appeared, left] = rows.pair();
        black_box(&mut sums).after_move(black_box(&before), appeared, left);
    });
    time("after_capture", || {
        let (appeared, first, second) = (rows.step(), rows.step(), rows.step());
        let weights = &rows.weights;
        let left = [&weights[first], &weights[second]];
        black_box(&mut sums).after_capture(black_box(&before), &weights[appeared], left);
    });
    time("after_castling", || {
        let [first, second, third, fourth] = std::array::from_fn(|_| rows.step());
        let weights = &rows.weights;
        let appeared = [&weights[first], &weights[second]];
        let left = [&weights[third], &weights[fourth]];
        black_box(&mut sums).after_castling(black_box(&before), appeared, left);
    });
    time("add_man", || black_box(&mut sums).add_man(rows.next()));
    time("take_man", || black_box(&mut sums).take_man(rows.next()));
    time("sum_in_blocks", || {
        black_box(black_box(&before).sum_in_blocks(black_box(&output_weights)));
    });
}
