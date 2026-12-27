//! The first-order path: limited-memory BFGS, for more free coordinates than
//! a dense Hessian can hold.
//!
//! A step costs one or two passes over the rows and the memory grows with the
//! coordinates, not with their square. The coordinates differ in how much
//! loss a unit of each moves by orders of magnitude, so the recursion starts
//! from the diagonal of the link's curvature and not from the identity.

use std::collections::VecDeque;
use std::fmt::Write as _;

use crate::fit::{Group, Prior, project};
use crate::model::{Link, Model};

/// Pairs of a step and its gradient's change that the recursion keeps.
const PAIRS: usize = 30;
/// Iterations between two readings of the curvature's diagonal.
const REFRESH: usize = 100;
/// The run converges when this many iterations together lower the objective by
/// less than the tolerance: single steps can be short on the way.
const WINDOW: usize = 50;
const TOLERANCE: f64 = 1e-8;
const ITERATIONS: usize = 5000;
/// Halvings of a step before the search along a direction gives up.
const HALVINGS: usize = 30;
/// A step is measured against the highest of this many last values: the loss
/// jumps where a row takes or leaves the lazy exit, and a step that had to
/// fall below the last value would stop at the first jump.
const MEMORY: usize = 10;

/// Where a run ended.
pub struct Found {
    pub delta: Vec<f64>,
    pub converged: bool,
    pub iterations: usize,
    /// Passes over the rows for a loss and its gradient.
    pub passes: usize,
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// One step taken, its gradient's change, and the inverse of their product.
struct Pair {
    step: Vec<f64>,
    change: Vec<f64>,
    rho: f64,
}

/// The mean loss of `train` plus the prior, as a function of the free
/// coordinates inside the zero-sum groups.
struct Objective<'a> {
    train: &'a Model<'a>,
    link: Link,
    groups: &'a [Group],
    priors: &'a [Prior],
}

impl Objective<'_> {
    /// The objective, the mean fit loss in it, and the projected gradient.
    fn at(&self, delta: &[f64]) -> (f64, f64, Vec<f64>) {
        let mut gradient = vec![0.0; delta.len()];
        let loss = self.train.loss(self.link, delta, Some(&mut gradient));
        for ((g, d), p) in gradient.iter_mut().zip(delta).zip(self.priors) {
            *g = *g / loss.rows as f64 + 2.0 * p.strength * (d - p.centre);
        }
        project(self.groups, &mut gradient);
        (
            loss.mean() + Prior::cost(self.priors, delta),
            loss.mean(),
            gradient,
        )
    }

    /// The inverse of the curvature's diagonal. A coordinate no row moves
    /// takes the mean curvature; its gradient is the prior's alone.
    fn scales(&self, delta: &[f64]) -> Vec<f64> {
        let (rows, mut diagonal) = self.train.diagonal(self.link, delta);
        for (d, p) in diagonal.iter_mut().zip(self.priors) {
            *d = *d / rows as f64 + 2.0 * p.strength;
        }
        let mean = diagonal.iter().sum::<f64>() / diagonal.len() as f64;
        diagonal
            .iter()
            .map(|&d| 1.0 / if d == 0.0 { mean } else { d.max(mean * 1e-9) })
            .collect()
    }

    /// The direction the kept pairs give for `gradient`, inside the groups.
    fn direction(&self, gradient: &[f64], pairs: &VecDeque<Pair>, scales: &[f64]) -> Vec<f64> {
        let mut q: Vec<f64> = gradient.iter().map(|g| -g).collect();
        let mut along = Vec::with_capacity(pairs.len());
        for pair in pairs.iter().rev() {
            let a = pair.rho * dot(&pair.step, &q);
            for (q, y) in q.iter_mut().zip(&pair.change) {
                *q -= a * y;
            }
            along.push(a);
        }
        let scaled = |x: &[f64]| {
            let mut x: Vec<f64> = x.iter().zip(scales).map(|(x, s)| x * s).collect();
            project(self.groups, &mut x);
            x
        };
        let gamma = pairs.back().map_or(1.0, |last| {
            1.0 / (last.rho * dot(&last.change, &scaled(&last.change)))
        });
        q = scaled(&q);
        for q in &mut q {
            *q *= gamma;
        }
        for (pair, a) in pairs.iter().zip(along.into_iter().rev()) {
            let b = pair.rho * dot(&pair.change, &q);
            for (q, s) in q.iter_mut().zip(&pair.step) {
                *q += (a - b) * s;
            }
        }
        q
    }
}

/// Minimises the objective Newton's method minimises, from a move of zero, and
/// returns the lowest point met; `valid` is only reported.
pub fn lbfgs(
    train: &Model,
    valid: Option<&Model>,
    link: Link,
    groups: &[Group],
    priors: &[Prior],
    log: &mut String,
) -> Found {
    let objective = Objective {
        train,
        link,
        groups,
        priors,
    };
    let valid_loss = |delta: &[f64]| valid.map_or(f64::NAN, |v| v.loss(link, delta, None).mean());
    let n = priors.len();
    let mut delta = vec![0.0; n];
    let (mut value, start_loss, mut gradient) = objective.at(&delta);
    let mut passes = 1;
    let mut scales = objective.scales(&delta);
    let mut pairs: VecDeque<Pair> = VecDeque::with_capacity(PAIRS + 1);
    let mut best = (value, delta.clone());
    let mut last = VecDeque::from([value]);
    let mut bests = VecDeque::from([value]);
    let _ = writeln!(
        log,
        "iteration\tpasses\tfit_loss\tvalidation_loss\tlargest_step"
    );
    let _ = writeln!(log, "0\t1\t{start_loss:.10}\t{:.10}\t0", valid_loss(&delta));
    let mut converged = false;
    let mut iterations = 0;
    while iterations < ITERATIONS {
        if iterations > 0 && iterations % REFRESH == 0 {
            scales = objective.scales(&delta);
        }
        let mut direction = objective.direction(&gradient, &pairs, &scales);
        let mut slope = dot(&gradient, &direction);
        if slope >= 0.0 && !pairs.is_empty() {
            pairs.clear();
            direction = objective.direction(&gradient, &pairs, &scales);
            slope = dot(&gradient, &direction);
        }
        // Half as far until the objective falls by a share of what the slope
        // promises.
        let ceiling = last.iter().fold(f64::NEG_INFINITY, |a, &v| a.max(v));
        let mut found = None;
        let mut length = 1.0;
        for _ in 0..HALVINGS {
            let candidate: Vec<f64> = delta
                .iter()
                .zip(&direction)
                .map(|(d, s)| d + length * s)
                .collect();
            let tried = objective.at(&candidate);
            passes += 1;
            if tried.0 < ceiling && tried.0 <= ceiling + 1e-4 * length * slope {
                found = Some((candidate, tried));
                break;
            }
            length /= 2.0;
        }
        let Some((candidate, (next, loss, next_gradient))) = found else {
            if pairs.is_empty() {
                // Straight down the scaled gradient nothing is lower: the
                // minimum within rounding.
                converged = true;
                break;
            }
            // The pairs describe another stretch of the function: start again
            // without them.
            pairs.clear();
            scales = objective.scales(&delta);
            continue;
        };
        iterations += 1;
        let step: Vec<f64> = candidate.iter().zip(&delta).map(|(a, b)| a - b).collect();
        let change: Vec<f64> = next_gradient
            .iter()
            .zip(&gradient)
            .map(|(a, b)| a - b)
            .collect();
        let product = dot(&step, &change);
        // Past the danger map's threshold the curvature can be negative; such
        // a pair would turn the next direction uphill.
        if product > 1e-10 * (dot(&step, &step) * dot(&change, &change)).sqrt() {
            pairs.push_back(Pair {
                step: step.clone(),
                change,
                rho: 1.0 / product,
            });
            if pairs.len() > PAIRS {
                pairs.pop_front();
            }
        }
        delta = candidate;
        gradient = next_gradient;
        value = next;
        if value < best.0 {
            best = (value, delta.clone());
        }
        last.push_back(value);
        if last.len() > MEMORY {
            last.pop_front();
        }
        let largest = step.iter().fold(0.0f64, |a, s| a.max(s.abs()));
        if iterations % 10 == 0 {
            let valid_loss = valid_loss(&delta);
            let _ = writeln!(
                log,
                "{iterations}\t{passes}\t{loss:.10}\t{valid_loss:.10}\t{largest:.3}"
            );
            if valid.is_some() && iterations % 50 == 0 {
                println!(
                    "  iteration {iterations}: fit {loss:.8} validation {valid_loss:.8}, largest step {largest:.2}, {passes} passes"
                );
            }
        }
        bests.push_back(best.0);
        if bests.len() > WINDOW {
            let before = bests.pop_front().expect("a window of values");
            if before - best.0 < TOLERANCE {
                converged = true;
                break;
            }
        }
    }
    Found {
        delta: best.1,
        converged,
        iterations,
        passes,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rarog::eval::classical::ClassicalParams;

    use super::*;
    use crate::fit::{newton, plain_groups};
    use crate::manifest::{Arm, Manifest, arm_seeds, field_slots, flat_names, neutral_start};
    use crate::model::{Map, UNITS};
    use crate::rows::{RawRow, trace_rows};

    /// Both optimisers minimise one function: from the neutral start on rows
    /// labelled with the present weights' own probabilities they end at the
    /// same loss, and each zero-sum table keeps its sum.
    #[test]
    fn it_ends_where_newtons_method_ends() {
        const FIXTURE: &str = include_str!("../../../tests/data/eval-parity-v1.tsv");
        let link = Link { k0: 1.0, k1: 1.4 };
        let mut raw: Vec<RawRow> = FIXTURE
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .step_by(6)
            .enumerate()
            .map(|(i, line)| RawRow {
                fen: line.split('\t').next().expect("a FEN").to_string(),
                result: 0.5,
                group: None,
                cluster: i as u64,
            })
            .collect();
        let truth = trace_rows(&raw, &ClassicalParams::DEFAULT, &[], false);
        for i in 0..truth.len() {
            let t = link.slope(f64::from(truth.phase[i])) * truth.played[i] * UNITS / 400.0;
            raw[truth.source[i]].result = 1.0 / (1.0 + (-t).exp());
        }
        // A table with a zero sum, king danger's weights, in which the loss is
        // not convex, and weights the lazy exit reads.
        let fitted: Vec<usize> = [
            "psq_king_mg",
            "psq_pawn_eg",
            "pawn_connected",
            "king_attack_weight",
            "danger_no_queen",
            "danger_constant",
        ]
        .into_iter()
        .flat_map(|name| field_slots(name).expect("a field"))
        .collect();
        let mut seeds = arm_seeds(Arm::Whole, &ClassicalParams::DEFAULT);
        let neutral = neutral_start();
        let names = flat_names();
        for &flat in &fitted {
            let (name, index) = names[flat];
            seeds.set(name, index, neutral.get(name, index));
        }
        let held: BTreeSet<usize> = (0..names.len()).filter(|f| !fitted.contains(f)).collect();
        let manifest = Manifest::new(Arm::Whole, &held);
        let free = manifest.free();
        assert_eq!(free, fitted);
        let set = trace_rows(&raw, &seeds, &free, false);
        let model = Model {
            set: &set,
            map: Map::of(&seeds),
            with_endgame: false,
            labels: None,
            mask: None,
            constant: None,
        };
        let groups = plain_groups(manifest.zero_sum_groups());
        let priors = vec![
            Prior {
                strength: 1e-7,
                centre: 0.0,
            };
            free.len()
        ];
        let (exact, done, _) = newton(
            &model,
            None,
            link,
            free.len(),
            &groups,
            &priors,
            &mut String::new(),
        );
        assert!(done);
        let found = lbfgs(&model, None, link, &groups, &priors, &mut String::new());
        assert!(found.converged);
        let cost =
            |delta: &[f64]| model.loss(link, delta, None).mean() + Prior::cost(&priors, delta);
        let (start, newton, first) = (
            cost(&vec![0.0; free.len()]),
            cost(&exact),
            cost(&found.delta),
        );
        assert!(start - newton > 0.001, "{start} {newton}");
        assert!((first - newton).abs() < 1e-6, "{first} against {newton}");
        for group in &groups {
            let sum: f64 = group.iter().map(|&(j, _)| found.delta[j]).sum();
            assert!(sum.abs() < 1e-6, "{sum}");
        }
    }
}
