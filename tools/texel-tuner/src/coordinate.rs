//! The weights no Newton step can move, because they multiply, divide or cap
//! other terms: each in turn over a ladder of steps, on the real evaluator's
//! loss.

use std::fmt::Write as _;
use std::fs;
use std::path::Path as FsPath;

use rarog::board::{Board, Color};
use rarog::eval::classical::{ClassicalEvaluator, ClassicalParams, EvalPath};

use crate::fit::vector_text;
use crate::manifest::{COORDINATES, Coordinate};
use crate::model::{Link, cross_entropy};
use crate::rows::{RawRow, par_chunks, threads};

/// A row ready to be scored again and again.
struct Ready {
    fen: String,
    phase: f64,
    result: f64,
}

/// The rows the loss counts, with the phase, which no weight of this step
/// moves.
fn ready(rows: &[RawRow], params: &ClassicalParams, with_endgame: bool) -> Vec<Ready> {
    par_chunks(rows, |part| {
        let mut evaluator = ClassicalEvaluator::with_params(params.clone());
        part.iter()
            .filter_map(|row| {
                let board = Board::from_fen(&row.fen).expect("a position");
                if board.is_in_check() {
                    return None;
                }
                let trace = evaluator.trace(&board);
                if trace.path == Some(EvalPath::Endgame) && !with_endgame {
                    return None;
                }
                Some(Ready {
                    phase: f64::from(trace.phase),
                    result: row.result,
                    fen: row.fen.clone(),
                })
            })
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect()
}

/// White's value under each evaluator, the position set up once.
fn white_values(fen: &str, evaluators: &mut [ClassicalEvaluator]) -> Vec<f64> {
    let board = Board::from_fen(fen).expect("a position");
    let sign = if board.side_to_move() == Color::White {
        1.0
    } else {
        -1.0
    };
    evaluators
        .iter_mut()
        .map(|evaluator| sign * f64::from(evaluator.value(&board).value))
        .collect()
}

/// The rows and each thread's evaluators, kept from one ladder to the next:
/// making their tables anew costs more than scoring the rows.
struct Scorer {
    rows: Vec<Ready>,
    link: Link,
    evaluators: Vec<Vec<ClassicalEvaluator>>,
}

impl Scorer {
    fn new(rows: Vec<Ready>, link: Link) -> Self {
        Self {
            rows,
            link,
            evaluators: (0..threads()).map(|_| Vec::new()).collect(),
        }
    }

    /// The mean loss under each of `candidates`.
    fn losses(&mut self, candidates: &[ClassicalParams]) -> Vec<f64> {
        let link = self.link;
        let chunk = self.rows.len().div_ceil(self.evaluators.len()).max(1);
        let parts: Vec<Vec<f64>> = std::thread::scope(|s| {
            let workers: Vec<_> = self
                .rows
                .chunks(chunk)
                .zip(&mut self.evaluators)
                .map(|(part, evaluators)| {
                    s.spawn(move || {
                        evaluators.resize_with(
                            candidates.len().max(evaluators.len()),
                            ClassicalEvaluator::default,
                        );
                        let used = &mut evaluators[..candidates.len()];
                        for (evaluator, params) in used.iter_mut().zip(candidates) {
                            evaluator.set_params(params.clone());
                        }
                        let mut sums = vec![0.0; candidates.len()];
                        for row in part {
                            let values = white_values(&row.fen, used);
                            for (sum, value) in sums.iter_mut().zip(values) {
                                *sum += cross_entropy(link, value, row.phase, row.result);
                            }
                        }
                        sums
                    })
                })
                .collect();
            workers
                .into_iter()
                .map(|worker| worker.join().expect("a worker"))
                .collect()
        });
        (0..candidates.len())
            .map(|i| parts.iter().map(|part| part[i]).sum::<f64>() / self.rows.len() as f64)
            .collect()
    }
}

/// The values tried around `value`: 1 to 64 up and down in doublings, its half
/// and its double, inside the range.
fn ladder(value: i32, [lo, hi]: [i32; 2]) -> Vec<i32> {
    let mut tried: Vec<i32> = (0..7)
        .flat_map(|k| [value - (1 << k), value + (1 << k)])
        .chain([value / 2, value * 2])
        .filter(|v| (lo..=hi).contains(v) && *v != value)
        .collect();
    tried.sort_unstable();
    tried.dedup();
    tried
}

/// Sweeps `coordinates` from `start` until a sweep moves nothing or `sweeps`
/// are done: the vector, and its loss at the start and at the end.
fn descend(
    scorer: &mut Scorer,
    coordinates: &[Coordinate],
    start: &ClassicalParams,
    sweeps: usize,
    log: &mut String,
) -> (ClassicalParams, [f64; 2]) {
    let mut params = start.clone();
    let first = scorer.losses(std::slice::from_ref(&params))[0];
    let mut best = first;
    for sweep in 1..=sweeps {
        let mut moved = 0;
        for &(name, starts, range) in coordinates {
            for index in 0..starts.len() {
                let value = params.get(name, index);
                let values = ladder(value, range);
                let candidates: Vec<ClassicalParams> = values
                    .iter()
                    .map(|&v| {
                        let mut candidate = params.clone();
                        candidate.set(name, index, v);
                        candidate
                    })
                    .collect();
                let found = scorer.losses(&candidates);
                let (at, &loss) = found
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1.total_cmp(b.1))
                    .expect("a ladder of one value or more");
                if loss < best - 1e-9 {
                    let _ = writeln!(
                        log,
                        "sweep {sweep}: {name}[{index}] {value} -> {}, fit loss {loss:.8}",
                        values[at]
                    );
                    params = candidates[at].clone();
                    best = loss;
                    moved += 1;
                }
            }
        }
        let _ = writeln!(log, "sweep {sweep}: {moved} moved, fit loss {best:.8}");
        if moved == 0 {
            break;
        }
    }
    (params, [first, best])
}

/// The step on `train`, its vector and report written under `out`.
pub fn run(
    train: &[RawRow],
    validation: &[RawRow],
    start: &ClassicalParams,
    link: Link,
    with_endgame: bool,
    sweeps: usize,
    out: &str,
) {
    let dir = FsPath::new(out);
    fs::create_dir_all(dir).unwrap_or_else(|e| panic!("cannot create {out}: {e}"));
    let mut scorer = Scorer::new(ready(train, start, with_endgame), link);
    let mut log = format!(
        "link k0 {:.4} k1 {:+.4}; {} fit rows counted\n",
        link.k0,
        link.k1,
        scorer.rows.len()
    );
    let (fitted, [before, after]) = descend(&mut scorer, COORDINATES, start, sweeps, &mut log);
    scorer.rows = ready(validation, start, with_endgame);
    let valid = scorer.losses(&[start.clone(), fitted.clone()]);
    let _ = writeln!(
        log,
        "fit loss {before:.8} -> {after:.8}; validation {:.8} -> {:.8}",
        valid[0], valid[1]
    );
    print!("{log}");
    fs::write(dir.join("vector.txt"), vector_text(&fitted)).expect("the vector");
    fs::write(dir.join("report.txt"), log).expect("the report");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Labels that are one vector's own probabilities have their least loss at
    /// that vector: the step finds the moved weights again.
    #[test]
    fn the_step_recovers_weights_that_made_the_labels() {
        const FIXTURE: &str = include_str!("../../../tests/data/eval-parity-v1.tsv");
        let link = Link { k0: 1.0, k1: 1.4 };
        let truth = ClassicalParams::DEFAULT;
        let raw: Vec<RawRow> = FIXTURE
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .step_by(12)
            .enumerate()
            .map(|(i, line)| RawRow {
                fen: line.split('\t').next().expect("a FEN").to_string(),
                result: 0.5,
                group: None,
                cluster: i as u64,
            })
            .collect();
        let mut rows = ready(&raw, &truth, false);
        let mut evaluator = [ClassicalEvaluator::with_params(truth.clone())];
        for row in &mut rows {
            let white = white_values(&row.fen, &mut evaluator)[0];
            let t = link.slope(row.phase) * white * crate::model::UNITS / 400.0;
            row.result = 1.0 / (1.0 + (-t).exp());
        }
        let mut scorer = Scorer::new(rows, link);
        let mut start = truth.clone();
        start.scale_base[0] = 64;
        start.complexity[7] = 60;
        start.passed_candidate_div[0] = 1;
        let mut log = String::new();
        let moved: Vec<Coordinate> = COORDINATES
            .iter()
            .copied()
            .filter(|(name, ..)| {
                ["scale_base", "complexity", "passed_candidate_div"].contains(name)
            })
            .collect();
        let (found, [before, after]) = descend(&mut scorer, &moved, &start, 4, &mut log);
        let floor = scorer.losses(std::slice::from_ref(&truth))[0];
        assert!(before - floor > 1e-5, "the moved weights cost loss");
        assert!(
            after - floor < (before - floor) / 50.0,
            "{before} {after} {floor}\n{log}"
        );
        assert_eq!(found.passed_candidate_div, truth.passed_candidate_div);
    }

    #[test]
    fn the_ladder_stays_inside_its_range() {
        assert_eq!(ladder(1, [1, 8]), vec![2, 3, 5]);
        assert!(ladder(0, [0, 64]).contains(&64));
        assert!(!ladder(64, [0, 64]).contains(&64));
    }
}
