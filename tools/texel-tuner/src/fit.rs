//! A fit: the link at the seeds, then the free coordinates by Adam with a
//! decaying rate, and the checks any of which fails the run.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path as FsPath;

use rarog::board::{Board, Color};
use rarog::eval::classical::{ClassicalEvaluator, ClassicalParams};

use crate::manifest::{Arm, Manifest, arm_seeds, flat_names, flat_values, from_flat};
use crate::model::{Link, Map, Model, cross_entropy, fit_link, mean_loss};
use crate::rows::{Path, RawRow, TraceSet, par_chunks, trace_rows, verify};

/// The link's slope must end inside these at both ends of the phase, by more
/// than 1% of the range; RAR-S149's games put the endgame end at 2.50.
pub const SLOPE_BOUNDS: [f64; 2] = [0.25, 5.0];

/// Each end of the link's slope within 1% of the range from a bound, or
/// past it.
pub fn link_at_bound(link: Link) -> Vec<String> {
    let margin = (SLOPE_BOUNDS[1] - SLOPE_BOUNDS[0]) / 100.0;
    ["middlegame", "endgame"]
        .into_iter()
        .zip(link.ends())
        .filter(|&(_, slope)| {
            !(SLOPE_BOUNDS[0] + margin..=SLOPE_BOUNDS[1] - margin).contains(&slope)
        })
        .map(|(end, slope)| format!("the link's {end} end is at a bound: {slope:.4}"))
        .collect()
}

/// Sign priors and clamps applied after each step: none. The run still
/// checks that the set leaves the seeds unchanged, so one added later
/// cannot move a seed unseen.
pub const CLAMPS: &[(&str, i32, i32)] = &[];

/// How the free coordinates are fitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Optimiser {
    Newton,
    Adam,
}

#[derive(Clone)]
pub struct Options {
    pub arm: Arm,
    pub optimiser: Optimiser,
    /// The prior toward the seeds: `l2 × Σ (w − seed)²` added to the mean
    /// loss, in the weights' own units, over every free coordinate.
    pub l2: f64,
    /// The prior on king danger's coordinates, in the danger index's units;
    /// `l2` when not given.
    pub l2_king: Option<f64>,
    pub seeds: ClassicalParams,
    pub walked: BTreeSet<usize>,
    pub with_endgame: bool,
    /// A link held from elsewhere, in place of the one the seeds fit.
    pub link: Option<Link>,
    /// What the prior pulls toward, when not the seeds.
    pub centre: Option<ClassicalParams>,
    pub epochs: usize,
    pub rate: f64,
    /// The rate at epoch `t` is `rate / (1 + t / decay)`.
    pub decay: f64,
    /// Epochs without a better validation loss before the run stops.
    pub patience: usize,
    /// Results drawn from the seeds' own probabilities, with this seed: the
    /// null refit.
    pub null: Option<u64>,
    /// In the null refit, a coordinate that moves this far walks.
    pub walk: i32,
    pub out: String,
}

/// A coordinate's prior: `strength x (move - centre)^2`, the centre as a move
/// from the seeds.
#[derive(Clone, Copy, Debug)]
pub struct Prior {
    pub strength: f64,
    pub centre: f64,
}

impl Prior {
    fn cost(priors: &[Self], delta: &[f64]) -> f64 {
        delta
            .iter()
            .zip(priors)
            .map(|(d, p)| p.strength * (d - p.centre).powi(2))
            .sum()
    }
}

/// Coordinates whose weighted sum stays at the seeds': `(index, weight)`.
pub type Group = Vec<(usize, f64)>;

/// Groups of weight one: the plain sums.
pub fn plain_groups(groups: Vec<Vec<usize>>) -> Vec<Group> {
    groups
        .into_iter()
        .map(|group| group.into_iter().map(|j| (j, 1.0)).collect())
        .collect()
}

/// `x` projected onto the coordinates that keep every group's weighted sum:
/// each group's part along its weights taken out.
pub fn project(groups: &[Group], x: &mut [f64]) {
    for group in groups {
        let norm: f64 = group.iter().map(|&(_, w)| w * w).sum();
        let along = group.iter().map(|&(j, w)| w * x[j]).sum::<f64>() / norm;
        for &(j, w) in group {
            x[j] -= w * along;
        }
    }
}

/// The Hessian `h` (`n` by `n`) projected as `P h P + c (I - P)`: the same
/// curvature inside the groups' subspace, and `c` across it, so the system
/// stays solvable and a step never leaves the subspace.
fn project_hessian(groups: &[Group], h: &mut [f64], n: usize, c: f64) {
    for group in groups {
        let norm: f64 = group.iter().map(|&(_, w)| w * w).sum();
        for column in 0..n {
            let along = group
                .iter()
                .map(|&(r, w)| w * h[r * n + column])
                .sum::<f64>()
                / norm;
            for &(r, w) in group {
                h[r * n + column] -= w * along;
            }
        }
        for row in 0..n {
            let line = &mut h[row * n..(row + 1) * n];
            let along = group.iter().map(|&(k, w)| w * line[k]).sum::<f64>() / norm;
            for &(k, w) in group {
                line[k] -= w * along;
            }
        }
        for &(a, wa) in group {
            for &(b, wb) in group {
                h[a * n + b] += c * wa * wb / norm;
            }
        }
    }
}

fn clamp(flat: &mut [f64]) {
    for &(name, lo, hi) in CLAMPS {
        let base = ClassicalParams::offset(name);
        let len = ClassicalParams::NAMES
            .iter()
            .find(|(field, _)| *field == name)
            .map_or(0, |&(_, len)| len);
        for value in &mut flat[base..base + len] {
            *value = value.clamp(f64::from(lo), f64::from(hi));
        }
    }
}

/// A run's record, written as it goes.
struct Report {
    text: String,
    failures: Vec<String>,
}

impl Report {
    fn line(&mut self, line: String) {
        println!("{line}");
        self.text.push_str(&line);
        self.text.push('\n');
    }

    fn fail(&mut self, failure: String) {
        self.line(format!("FAIL: {failure}"));
        self.failures.push(failure);
    }
}

/// Labels drawn from each row's probability under `link` at the seeds.
fn null_labels(set: &TraceSet, link: Link, seed: u64) -> Vec<f32> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..set.len())
        .map(|i| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let uniform = (state >> 11) as f64 / (1u64 << 53) as f64;
            let t =
                link.slope(f64::from(set.phase[i])) * set.value[i] * crate::model::UNITS / 400.0;
            let p = 1.0 / (1.0 + (-t).exp());
            f32::from(u8::from(uniform < p))
        })
        .collect()
}

/// One row as the real evaluator scores it.
#[derive(Clone, Copy, Debug)]
pub struct RealRow {
    pub loss: f64,
    /// Whether the loss counts: rows in a specialised ending only
    /// `with_endgame`.
    pub counted: bool,
    pub path: Path,
}

/// Each row of `rows` scored by the real evaluator at `params` under `link`;
/// `None` for a row in check, which no fit reads.
pub fn real_rows(
    rows: &[RawRow],
    params: &ClassicalParams,
    link: Link,
    with_endgame: bool,
) -> Vec<Option<RealRow>> {
    let parts = par_chunks(rows, |part| {
        let mut evaluator = ClassicalEvaluator::with_params(params.clone());
        part.iter()
            .map(|row| {
                let board = Board::from_fen(&row.fen).expect("a position");
                if board.is_in_check() {
                    return None;
                }
                let value = evaluator.value(&board);
                let white = if board.side_to_move() == Color::White {
                    value.value
                } else {
                    -value.value
                };
                let phase = f64::from(evaluator.trace(&board).phase);
                let path = Path::from(value.path);
                Some(RealRow {
                    loss: cross_entropy(link, f64::from(white), phase, row.result),
                    counted: with_endgame || path != Path::Endgame,
                    path,
                })
            })
            .collect::<Vec<_>>()
    });
    parts.into_iter().flatten().collect()
}

/// The mean loss of the rows counted, and how many.
pub fn mean_of(rows: &[Option<RealRow>]) -> (f64, usize) {
    let (sum, count) = rows
        .iter()
        .flatten()
        .filter(|row| row.counted)
        .fold((0.0, 0usize), |(s, c), row| (s + row.loss, c + 1));
    (sum / count as f64, count)
}

/// The mean of `a`'s loss less `b`'s over the rows both count, and its
/// standard error with each cluster's rows taken together (the ratio
/// estimator's, as RAR-E83 read its gains).
pub fn paired(a: &[Option<RealRow>], b: &[Option<RealRow>], rows: &[RawRow]) -> (f64, f64) {
    let mut clusters: std::collections::HashMap<u64, (f64, f64)> = std::collections::HashMap::new();
    let (mut sum, mut count) = (0.0, 0.0);
    for ((a, b), row) in a.iter().zip(b).zip(rows) {
        if let (Some(a), Some(b)) = (a, b)
            && a.counted
            && b.counted
        {
            let d = a.loss - b.loss;
            sum += d;
            count += 1.0;
            let cell = clusters.entry(row.cluster).or_insert((0.0, 0.0));
            cell.0 += d;
            cell.1 += 1.0;
        }
    }
    let mean = sum / count;
    let c = clusters.len() as f64;
    let spread: f64 = clusters
        .values()
        .map(|&(s, n)| (s - n * mean).powi(2))
        .sum();
    (mean, (c / (c - 1.0) * spread).sqrt() / count)
}

/// The model against the real evaluator at `params` (the model at `delta`),
/// over `rows` as `set` traced them: by the path the model takes and the path
/// the evaluator takes, the rows, those whose values differ by more than one
/// unit, and the mean absolute difference.
fn model_against_real(
    rows: &[RawRow],
    model: &Model,
    delta: &[f64],
    params: &ClassicalParams,
) -> Vec<String> {
    let indices: Vec<usize> = (0..model.set.len()).collect();
    let parts = par_chunks(&indices, |part| {
        let mut evaluator = ClassicalEvaluator::with_params(params.clone());
        let mut cells = [[(0usize, 0usize, 0.0f64); 3]; 3];
        for &i in part {
            let board = Board::from_fen(&rows[model.set.source[i]].fen).expect("a position");
            let value = evaluator.value(&board);
            let white = if board.side_to_move() == Color::White {
                value.value
            } else {
                -value.value
            };
            let now = crate::rows::Path::from(value.path) as usize;
            let (modelled, _, _, modelled_path) = model.value(i, delta);
            let cell = &mut cells[modelled_path as usize][now];
            let diff = (modelled - f64::from(white)).abs();
            cell.0 += 1;
            cell.1 += usize::from(diff > 1.0);
            cell.2 += diff;
        }
        cells
    });
    let mut cells = [[(0usize, 0usize, 0.0f64); 3]; 3];
    for part in parts {
        for a in 0..3 {
            for b in 0..3 {
                cells[a][b].0 += part[a][b].0;
                cells[a][b].1 += part[a][b].1;
                cells[a][b].2 += part[a][b].2;
            }
        }
    }
    let names = ["full", "lazy", "ending"];
    let mut lines = Vec::new();
    for a in 0..3 {
        for b in 0..3 {
            let (count, off, sum) = cells[a][b];
            if count > 0 {
                lines.push(format!(
                    "  model {} evaluator {}: {count} rows, {off} off by more than 1, mean |difference| {:.2}",
                    names[a],
                    names[b],
                    sum / count as f64
                ));
            }
        }
    }
    lines
}

/// What a run found, for a grid to compare.
pub struct Outcome {
    pub failures: Vec<String>,
    /// The validation rows by the real evaluator, at the reloaded integer
    /// vector and at the seeds; empty in a null refit.
    pub valid: Vec<Option<RealRow>>,
    pub seeds_valid: Vec<Option<RealRow>>,
    /// The largest move and the root-mean-square move of the free
    /// coordinates after rounding, and how many moved more than 50.
    pub largest: i32,
    pub rms: f64,
    pub over_50: usize,
    /// Validation rows the evaluator now scores on another path than the
    /// seeds do.
    pub path_changes: usize,
}

/// Fits one arm on `train`, reads `validation`, and writes the record under
/// `options.out`. Everything is written before the outcome, failures and all,
/// is returned.
pub fn run(train: &[RawRow], validation: &[RawRow], options: &Options) -> Outcome {
    let out = FsPath::new(&options.out);
    fs::create_dir_all(out).unwrap_or_else(|e| panic!("cannot create {}: {e}", options.out));
    let mut report = Report {
        text: String::new(),
        failures: Vec::new(),
    };
    let seeds = arm_seeds(options.arm, &options.seeds);
    let manifest = Manifest::new(options.arm, &options.walked);
    let free = manifest.free();
    let [n_free, n_frozen, n_excluded] = manifest.counts();
    fs::write(out.join("manifest.tsv"), manifest.table(&seeds)).expect("the manifest");
    report.line(format!(
        "arm {}: {n_free} free, {n_frozen} frozen ({} by the walk), {n_excluded} excluded, {} in all",
        options.arm.name(),
        options.walked.len(),
        ClassicalParams::FLAT_SIZE
    ));

    // The clamps leave the seeds.
    let seed_flat: Vec<f64> = flat_values(&seeds).into_iter().map(f64::from).collect();
    let mut clamped = seed_flat.clone();
    clamp(&mut clamped);
    let moved: Vec<String> = flat_names()
        .into_iter()
        .zip(seed_flat.iter().zip(&clamped))
        .filter(|(_, (a, b))| a != b)
        .map(|((name, index), _)| format!("{name}[{index}]"))
        .collect();
    report.line(format!("clamps and sign priors: {} listed", CLAMPS.len()));
    if !moved.is_empty() {
        report.fail(format!("the clamps move seeds: {}", moved.join(", ")));
    }

    // The trace rebuilds every fitted row.
    let check = verify(train, &seeds);
    report.line(format!(
        "verify on the fit rows: {} rows (full {}, lazy {}, specialised ending {}), {} in check dropped, {} past their bound; largest misses {:.3} {:.3} {:.3} against bounds up to {:.1} {:.1} {:.1}",
        check.rows,
        check.by_path[0],
        check.by_path[1],
        check.by_path[2],
        check.in_check,
        check.failures,
        check.largest[0],
        check.largest[1],
        check.largest[2],
        check.bound[0],
        check.bound[1],
        check.bound[2]
    ));
    if check.failures > 0 {
        report.fail(format!(
            "{} rows not rebuilt: {:?}",
            check.failures, check.examples
        ));
    }
    let unseen: Vec<String> = free
        .iter()
        .filter(|&&flat| !check.seen[flat])
        .map(|&flat| {
            let (name, index) = flat_names()[flat];
            format!("{name}[{index}]")
        })
        .collect();
    report.line(format!(
        "free coordinates no fit row reaches: {} {}",
        unseen.len(),
        unseen.join(" ")
    ));

    let train_set = trace_rows(train, &seeds, &free, false);
    let valid_set = trace_rows(validation, &seeds, &free, false);
    for (name, set) in [("fit", &train_set), ("validation", &valid_set)] {
        report.line(format!(
            "{name} rows: {} (full {}, lazy {}, specialised ending {}, {}), {} in check dropped; {} terms",
            set.len(),
            set.count(Path::Full),
            set.count(Path::Lazy),
            set.count(Path::Endgame),
            if options.with_endgame { "counted" } else { "out of the link and the loss" },
            set.in_check,
            set.coef.len()
        ));
    }

    // The link, fitted with the seeds on the fit rows and then held.
    let map = Map::of(&seeds);
    let seeds_model = Model {
        set: &train_set,
        map,
        with_endgame: options.with_endgame,
        labels: None,
        mask: None,
        constant: None,
    };
    let zero = vec![0.0; free.len()];
    let seed_rows = seeds_model.values(&zero);
    let link = options.link.unwrap_or_else(|| fit_link(&seed_rows));
    if options.link.is_none() && !link_is_a_minimum(&seed_rows, link) {
        report.fail(format!("the link's fit is not a minimum: {link:?}"));
    }
    let ends = link.ends();
    report.line(format!(
        "link{}: k0 {:.4} k1 {:+.4}; slope {:.4} at the middlegame end, {:.4} at the endgame end; bounds [{}, {}]",
        if options.link.is_some() { ", held from another vector" } else { "" },
        link.k0, link.k1, ends[0], ends[1], SLOPE_BOUNDS[0], SLOPE_BOUNDS[1]
    ));
    for failure in link_at_bound(link) {
        report.fail(failure);
    }

    let train_labels = options.null.map(|seed| null_labels(&train_set, link, seed));
    let valid_labels = options
        .null
        .map(|seed| null_labels(&valid_set, link, seed ^ 0x5555_5555_5555_5555));
    if let Some(seed) = options.null {
        report.line(format!(
            "null refit: results drawn from the seeds' probabilities, seed {seed}"
        ));
    }
    let train_model = Model {
        set: &train_set,
        map,
        with_endgame: options.with_endgame,
        labels: train_labels.as_deref(),
        mask: None,
        constant: None,
    };
    let valid_model = Model {
        set: &valid_set,
        map,
        with_endgame: options.with_endgame,
        labels: valid_labels.as_deref(),
        mask: None,
        constant: None,
    };
    let seeds_train = train_model.loss(link, &zero, None);
    let seeds_valid = valid_model.loss(link, &zero, None);
    report.line(format!(
        "seeds: fit loss {:.6} on {} rows, validation loss {:.6} on {} rows",
        seeds_train.mean(),
        seeds_train.rows,
        seeds_valid.mean(),
        seeds_valid.rows
    ));

    let n = free.len();
    let groups = plain_groups(manifest.zero_sum_groups());
    report.line(format!(
        "zero-sum tables: {} ({} coordinates); a fit starts at the seeds, inside them",
        groups.len(),
        groups.iter().map(Vec::len).sum::<usize>()
    ));
    let l2_king = options.l2_king.unwrap_or(options.l2);
    let centre = options.centre.as_ref().map_or_else(
        || seed_flat.clone(),
        |params| flat_values(params).into_iter().map(f64::from).collect(),
    );
    let priors: Vec<Prior> = free
        .iter()
        .map(|&flat| {
            let strength = if crate::manifest::is_king_danger(flat) {
                l2_king
            } else if crate::manifest::is_imbalance(flat) {
                // Its weights are sixteenths of the evaluation's units.
                options.l2 / 256.0
            } else {
                options.l2
            };
            Prior {
                strength,
                centre: centre[flat] - seed_flat[flat],
            }
        })
        .collect();
    report.line(format!(
        "prior toward {}: {} x sum of squared moves on the linear weights, {l2_king} on king danger's ({}), added to the mean loss",
        if options.centre.is_some() { "another vector" } else { "the seeds" },
        options.l2,
        priors.iter().zip(&free).filter(|&(_, &flat)| crate::manifest::is_king_danger(flat)).count()
    ));
    let mut epochs = String::new();
    let delta = match options.optimiser {
        Optimiser::Newton => {
            let (delta, converged, iterations) = newton(
                &train_model,
                Some(&valid_model),
                link,
                n,
                &groups,
                &priors,
                &mut epochs,
            );
            report.line(format!(
                "optimiser: Newton, damped, {iterations} iterations, {}",
                if converged {
                    "converged"
                } else {
                    "not converged"
                }
            ));
            if !converged {
                report.fail(format!(
                    "Newton did not converge in {iterations} iterations"
                ));
            }
            let largest = delta.iter().fold(0.0f64, |a, d| a.max(d.abs()));
            report.line(format!(
                "travel: largest {largest:.1}; no step size bounds it"
            ));
            delta
        }
        Optimiser::Adam => adam(
            &train_model,
            &valid_model,
            link,
            &free,
            &seed_flat,
            &groups,
            &priors,
            options,
            &mut report,
            &mut epochs,
        ),
    };
    fs::write(out.join("epochs.tsv"), epochs).expect("the epochs");

    // The vector: integers after rounding, and the float vector.
    let mut fitted_flat: Vec<i32> = flat_values(&seeds);
    let mut floats = String::from("name\tindex\tseed\tfitted\n");
    let names = flat_names();
    let mut rounded = vec![0.0; n];
    for (j, &flat) in free.iter().enumerate() {
        let value = seed_flat[flat] + delta[j];
        fitted_flat[flat] = value.round() as i32;
        rounded[j] = f64::from(fitted_flat[flat]) - seed_flat[flat];
        let (name, index) = names[flat];
        let _ = writeln!(floats, "{name}\t{index}\t{}\t{value:.4}", seed_flat[flat]);
    }
    let fitted = from_flat(&fitted_flat);
    fs::write(out.join("vector_float.tsv"), floats).expect("the float vector");
    fs::write(out.join("vector.txt"), vector_text(&fitted)).expect("the vector");

    // The losses: the model's at the float and the rounded vector, and the
    // real evaluator's on the reloaded integer vector.
    let model_float = [
        train_model.loss(link, &delta, None),
        valid_model.loss(link, &delta, None),
    ];
    let model_round = [
        train_model.loss(link, &rounded, None),
        valid_model.loss(link, &rounded, None),
    ];
    report.line(format!(
        "model: fit {:.6} validation {:.6} at the float vector; {:.6} and {:.6} rounded",
        model_float[0].mean(),
        model_float[1].mean(),
        model_round[0].mean(),
        model_round[1].mean()
    ));
    let mut valid = Vec::new();
    let mut seeds_valid = Vec::new();
    let mut path_changes = 0;
    if options.null.is_none() {
        let reloaded = load_vector(&out.join("vector.txt").to_string_lossy())
            .unwrap_or_else(|e| panic!("the written vector does not load: {e}"));
        assert_eq!(reloaded, fitted, "the vector reloads as written");
        valid = real_rows(validation, &reloaded, link, options.with_endgame);
        seeds_valid = real_rows(validation, &seeds, link, options.with_endgame);
        let real = [
            mean_of(&real_rows(train, &reloaded, link, options.with_endgame)),
            mean_of(&valid),
        ];
        let real_seeds = mean_of(&seeds_valid);
        let gain = 100.0 * (real_seeds.0 - real[1].0) / real_seeds.0;
        let (diff, se) = paired(&valid, &seeds_valid, validation);
        report.line(format!(
            "real evaluator, the integer vector reloaded: fit {:.6} on {} rows, validation {:.6} on {} rows; the seeds' validation {:.6}; held-out gain {gain:+.3}% ({:+.3} ± {:.3}%, clustered)",
            real[0].0,
            real[0].1,
            real[1].0,
            real[1].1,
            real_seeds.0,
            -100.0 * diff / real_seeds.0,
            100.0 * se / real_seeds.0
        ));
        path_changes = valid
            .iter()
            .zip(&seeds_valid)
            .filter(|(a, b)| matches!((a, b), (Some(a), Some(b)) if a.path != b.path))
            .count();
        report.line(format!(
            "validation rows the evaluator scores on another path than at the seeds: {path_changes}"
        ));
        let gap = (real[1].0 - model_round[1].mean()).abs();
        report.line(format!(
            "the model against the real evaluator, validation: {gap:.2e} of loss"
        ));
        for line in model_against_real(validation, &valid_model, &rounded, &reloaded) {
            report.line(line);
        }
    }

    // The coordinates that moved, largest first; in the null refit, those
    // that walk.
    let mut moves: Vec<(usize, i32)> = free
        .iter()
        .map(|&flat| (flat, fitted_flat[flat] - seed_flat[flat] as i32))
        .filter(|&(_, d)| d != 0)
        .collect();
    moves.sort_by_key(|&(flat, d)| (-d.abs(), flat));
    let mut moved = String::from("name\tindex\tseed\tfitted\tmove\n");
    for &(flat, d) in &moves {
        let (name, index) = names[flat];
        let _ = writeln!(
            moved,
            "{name}\t{index}\t{}\t{}\t{d:+}",
            seed_flat[flat], fitted_flat[flat]
        );
    }
    fs::write(out.join("moves.tsv"), moved).expect("the moves");
    let largest = moves.first().map_or(0, |&(_, d)| d.abs());
    let rms = (moves
        .iter()
        .map(|&(_, d)| f64::from(d).powi(2))
        .sum::<f64>()
        / n as f64)
        .sqrt();
    let over_50 = moves.iter().filter(|&&(_, d)| d.abs() > 50).count();
    report.line(format!(
        "coordinates moved after rounding: {} of {n}; largest {largest}, root-mean-square {rms:.2}, {over_50} by more than 50",
        moves.len()
    ));
    if options.null.is_some() {
        let walked: Vec<(usize, i32)> = moves
            .iter()
            .copied()
            .filter(|&(_, d)| d.abs() >= options.walk)
            .collect();
        let mut text = String::new();
        for &(flat, d) in &walked {
            let (name, index) = names[flat];
            let _ = writeln!(text, "{name} {index} # {d:+}");
        }
        fs::write(out.join("walked.txt"), text).expect("the walk");
        report.line(format!(
            "the null-refit walk: {} coordinates move {} or more for no loss (walked.txt)",
            walked.len(),
            options.walk
        ));
    }

    let status = if report.failures.is_empty() {
        "PASS".to_string()
    } else {
        format!("FAIL ({})", report.failures.len())
    };
    report.line(format!("checks: {status}"));
    fs::write(out.join("report.txt"), &report.text).expect("the report");
    Outcome {
        failures: report.failures,
        valid,
        seeds_valid,
        largest,
        rms,
        over_50,
        path_changes,
    }
}

/// Full-batch Newton's method, damped by Levenberg and Marquardt: the
/// Hessian is the link's curvature and the danger penalty's square (see
/// [`Model::curvature`]); each step must lower the fit loss, or the damping
/// grows and the step is tried again. The run converges when a step lowers the
/// mean fit loss by less than 1e-10; one that has not by the last iteration
/// fails. No step size bounds a coordinate's travel.
pub fn newton(
    train: &Model,
    valid: Option<&Model>,
    link: Link,
    n: usize,
    groups: &[Group],
    priors: &[Prior],
    log: &mut String,
) -> (Vec<f64>, bool, usize) {
    const ITERATIONS: usize = 60;
    let valid_loss = |delta: &[f64]| valid.map_or(f64::NAN, |v| v.loss(link, delta, None).mean());
    const TOLERANCE: f64 = 1e-10;
    // The objective is the mean loss plus the prior.
    let prior = |delta: &[f64]| Prior::cost(priors, delta);
    let mut delta = vec![0.0; n];
    let mut damping = 1e-3;
    let _ = writeln!(
        log,
        "iteration\tdamping\tfit_loss\tvalidation_loss\tlargest_step"
    );
    let start = train.loss(link, &delta, None);
    let _ = writeln!(
        log,
        "0\t0\t{:.10}\t{:.10}\t0",
        start.mean(),
        valid_loss(&delta)
    );
    let mut converged = false;
    let mut iterations = 0;
    for iteration in 1..=ITERATIONS {
        iterations = iteration;
        let (loss, mut grad, mut hess, mut second) = train.curvature(link, &delta);
        // The model's sums run over rows, so the prior enters them times
        // the rows counted.
        let rows = loss.rows as f64;
        for j in 0..n {
            grad[j] += 2.0 * rows * priors[j].strength * (delta[j] - priors[j].centre);
            hess[j * n + j] += 2.0 * rows * priors[j].strength;
        }
        let objective = loss.mean() + prior(&delta);
        let raw_mean = (0..n).map(|i| hess[i * n + i]).sum::<f64>() / n as f64;
        project(groups, &mut grad);
        project_hessian(groups, &mut hess, n, raw_mean);
        project_hessian(groups, &mut second, n, 0.0);
        let diagonal: Vec<f64> = (0..n).map(|i| hess[i * n + i]).collect();
        let mean = diagonal.iter().sum::<f64>() / n as f64;
        let rhs: Vec<f64> = grad.iter().map(|g| -g).collect();
        let full: Vec<f64> = hess.iter().zip(&second).map(|(h, s)| h + s).collect();
        let curved = second.iter().any(|&s| s != 0.0);
        let mut accepted = None;
        'damping: while damping < 1e9 {
            // At each damping the step of the whole Hessian is tried first,
            // then the link's curvature alone: the square's curvature holds
            // only while no index crosses the threshold.
            for hessian in [&full, &hess].into_iter().take(if curved { 2 } else { 1 }) {
                let mut a = hessian.clone();
                for i in 0..n {
                    // A coordinate no row moves keeps a unit of curvature, so
                    // the system stays solvable and its step is zero.
                    a[i * n + i] += damping * diagonal[i].max(mean * 1e-6)
                        + if diagonal[i] == 0.0 { mean } else { 0.0 };
                }
                let Some(mut step) = crate::model::solve(&a, &rhs) else {
                    continue;
                };
                project(groups, &mut step);
                let candidate: Vec<f64> = delta.iter().zip(&step).map(|(d, s)| d + s).collect();
                let tried = train.loss(link, &candidate, None);
                let tried_objective = tried.mean() + prior(&candidate);
                if tried_objective < objective {
                    let largest = step.iter().fold(0.0f64, |a, s| a.max(s.abs()));
                    accepted = Some((candidate, tried, tried_objective, largest));
                    damping = (damping / 4.0).max(1e-9);
                    break 'damping;
                }
            }
            damping *= 8.0;
        }
        let Some((candidate, tried, tried_objective, largest)) = accepted else {
            // No damped step lowers the objective: the minimum within
            // rounding.
            converged = true;
            break;
        };
        let gain = objective - tried_objective;
        delta = candidate;
        let valid_loss = valid_loss(&delta);
        let _ = writeln!(
            log,
            "{iteration}\t{damping:.3e}\t{:.10}\t{valid_loss:.10}\t{largest:.3}",
            tried.mean()
        );
        if valid.is_some() {
            println!(
                "  iteration {iteration}: fit {:.8} validation {valid_loss:.8}, largest step {largest:.2}, damping {damping:.1e}",
                tried.mean()
            );
        }
        if gain < TOLERANCE {
            converged = true;
            break;
        }
    }
    (delta, converged, iterations)
}

/// Adam with a decaying rate, stopped when the validation loss has not
/// improved for `patience` epochs. It fails if it reaches its last epoch
/// still improving, or if a coordinate travels 0.9 of what the rates allow
/// (Adam moves a coordinate about one rate an epoch).
#[expect(clippy::too_many_arguments, reason = "one optimiser's whole state")]
fn adam(
    train_model: &Model,
    valid_model: &Model,
    link: Link,
    free: &[usize],
    seed_flat: &[f64],
    groups: &[Group],
    priors: &[Prior],
    options: &Options,
    report: &mut Report,
    epochs: &mut String,
) -> Vec<f64> {
    let (beta1, beta2, eps) = (0.9, 0.999, 1e-8);
    let n = free.len();
    let seeds_valid = valid_model.loss(link, &vec![0.0; n], None).mean();
    let (mut delta, mut m, mut v) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let mut best = (seeds_valid, 0usize, delta.clone());
    let mut travel_bound = 0.0;
    let mut bound_at_best = 0.0;
    epochs.push_str("epoch\trate\tfit_loss\tvalidation_loss\n");
    let mut last = 0;
    let mut stopped = false;
    for epoch in 1..=options.epochs {
        last = epoch;
        let mut gradient = vec![0.0; n];
        let fit = train_model.loss(link, &delta, Some(&mut gradient));
        for ((g, d), p) in gradient.iter_mut().zip(&delta).zip(priors) {
            *g += 2.0 * fit.rows as f64 * p.strength * (d - p.centre);
        }
        project(groups, &mut gradient);
        let rate = options.rate / (1.0 + (epoch - 1) as f64 / options.decay);
        travel_bound += rate;
        for j in 0..n {
            let g = gradient[j] / fit.rows as f64;
            m[j] = beta1 * m[j] + (1.0 - beta1) * g;
            v[j] = beta2 * v[j] + (1.0 - beta2) * g * g;
            let m_hat = m[j] / (1.0 - beta1.powi(epoch as i32));
            let v_hat = v[j] / (1.0 - beta2.powi(epoch as i32));
            delta[j] -= rate * m_hat / (v_hat.sqrt() + eps);
        }
        project(groups, &mut delta);
        if !CLAMPS.is_empty() {
            let mut flat = seed_flat.to_vec();
            for (j, &f) in free.iter().enumerate() {
                flat[f] += delta[j];
            }
            clamp(&mut flat);
            for (j, &f) in free.iter().enumerate() {
                delta[j] = flat[f] - seed_flat[f];
            }
        }
        let valid = valid_model.loss(link, &delta, None).mean();
        let _ = writeln!(epochs, "{epoch}\t{rate:.6}\t{:.8}\t{valid:.8}", fit.mean());
        if valid < best.0 {
            best = (valid, epoch, delta.clone());
            bound_at_best = travel_bound;
        }
        if epoch % 50 == 0 {
            println!(
                "  epoch {epoch}: rate {rate:.4} fit {:.6} validation {valid:.6} (best {:.6} at {})",
                fit.mean(),
                best.0,
                best.1
            );
        }
        if epoch - best.1 >= options.patience {
            stopped = true;
            break;
        }
    }
    let (_, best_epoch, delta) = best;
    report.line(format!(
        "optimiser: Adam, rate {} / (1 + t / {}), {last} epochs run, best validation at epoch {best_epoch}, patience {}",
        options.rate, options.decay, options.patience
    ));
    if !stopped {
        report.fail(format!(
            "the run reached its last epoch ({last}) still improving (best at {best_epoch}): not converged"
        ));
    }
    let limit = 0.9 * bound_at_best;
    let far: Vec<String> = free
        .iter()
        .zip(&delta)
        .filter(|&(_, d)| d.abs() >= limit && limit > 0.0)
        .map(|(&flat, d)| {
            let (name, index) = flat_names()[flat];
            format!("{name}[{index}] {d:+.1}")
        })
        .collect();
    let largest = delta.iter().fold(0.0f64, |a, d| a.max(d.abs()));
    report.line(format!(
        "travel: largest {largest:.1}, the step size allows {bound_at_best:.1} by the best epoch"
    ));
    if !far.is_empty() {
        report.fail(format!(
            "travel reaches 0.9 of the step size's bound: {}",
            far.join(", ")
        ));
    }
    delta
}

/// `name index value` for every weight, in declaration order: the format the
/// `tune` build loads.
pub fn vector_text(params: &ClassicalParams) -> String {
    let mut out = String::new();
    for (name, index) in flat_names() {
        let _ = writeln!(out, "{name} {index} {}", params.get(name, index));
    }
    out
}

/// A complete vector: every weight once, nothing else.
pub fn load_vector(path: &str) -> Result<ClassicalParams, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut params = ClassicalParams::DEFAULT;
    let mut seen = vec![false; ClassicalParams::FLAT_SIZE];
    for (number, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let bad = |what: &str| format!("{path}:{}: {what}", number + 1);
        let parts: Vec<&str> = line.split_whitespace().collect();
        let [name, index, value] = parts[..] else {
            return Err(bad("expected `name index value`"));
        };
        let Some(&(_, len)) = ClassicalParams::NAMES
            .iter()
            .find(|(field, _)| *field == name)
        else {
            return Err(bad("not a weight"));
        };
        let index: usize = index.parse().map_err(|_| bad("bad index"))?;
        let value: i32 = value.parse().map_err(|_| bad("bad value"))?;
        if index >= len {
            return Err(bad("index out of range"));
        }
        let flat = ClassicalParams::offset(name) + index;
        if std::mem::replace(&mut seen[flat], true) {
            return Err(bad("a weight given twice"));
        }
        params.set(name, index, value);
    }
    let missing = seen.iter().filter(|&&s| !s).count();
    if missing > 0 {
        return Err(format!("{path}: {missing} weights missing"));
    }
    Ok(params)
}

/// The walked coordinates of a walk file: `name index` lines.
pub fn load_walk(path: &str) -> Result<BTreeSet<usize>, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut walked = BTreeSet::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let [name, index] = parts[..] else {
            return Err(format!("{path}: expected `name index`: {line}"));
        };
        let index: usize = index
            .parse()
            .map_err(|_| format!("{path}: bad index: {line}"))?;
        match ClassicalParams::NAMES
            .iter()
            .find(|(field, _)| *field == name)
        {
            Some(&(_, len)) if index < len => {
                walked.insert(ClassicalParams::offset(name) + index);
            }
            _ => return Err(format!("{path}: not a weight: {line}")),
        }
    }
    Ok(walked)
}

/// Mean losses of `(value, phase, result)` rows, for the check that the
/// link's fit is a minimum.
pub fn link_is_a_minimum(rows: &[(f64, f64, f64)], link: Link) -> bool {
    let at = mean_loss(link, rows);
    [(0.01, 0.0), (-0.01, 0.0), (0.0, 0.01), (0.0, -0.01)]
        .into_iter()
        .all(|(a, b)| {
            mean_loss(
                Link {
                    k0: link.k0 + a,
                    k1: link.k1 + b,
                },
                rows,
            ) >= at
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_at_either_end_of_the_range_fails() {
        // RAR-S149's games: 1.27 and 2.50, inside the widened range.
        assert!(link_at_bound(Link { k0: 1.27, k1: 1.23 }).is_empty());
        assert_eq!(link_at_bound(Link { k0: 1.27, k1: 3.72 }).len(), 1);
        assert_eq!(link_at_bound(Link { k0: 0.26, k1: 4.73 }).len(), 2);
        assert_eq!(link_at_bound(Link { k0: -1.0, k1: 2.0 }).len(), 1);
    }

    #[test]
    fn the_paired_error_takes_each_cluster_whole() {
        // Two clusters of two rows, differences 1, 1 and 3, 3: the mean is 2,
        // and with whole clusters the error is that of two observations, 1
        // and 3, not of four.
        let rows: Vec<RawRow> = [7, 7, 9, 9]
            .into_iter()
            .map(|cluster| RawRow {
                fen: String::new(),
                result: 0.5,
                group: None,
                cluster,
            })
            .collect();
        let real = |loss: f64| {
            Some(RealRow {
                loss,
                counted: true,
                path: Path::Full,
            })
        };
        let a = vec![real(2.0), real(2.0), real(5.0), real(5.0)];
        let b = vec![real(1.0), real(1.0), real(2.0), real(2.0)];
        let (mean, se) = paired(&a, &b, &rows);
        assert!((mean - 2.0).abs() < 1e-12);
        // Cluster totals less their share of the mean: -2 and +2; 2/1 x 8
        // over 4 rows squared, so the error is 1.
        assert!((se - 1.0).abs() < 1e-12, "{se}");
        // A row one side does not count leaves the pairing.
        let mut c = b.clone();
        c[3] = None;
        assert!((paired(&a, &c, &rows).0 - 5.0 / 3.0).abs() < 1e-12);
    }

    #[test]
    fn the_projection_keeps_each_tables_sum() {
        let groups = plain_groups(vec![vec![0, 1, 2], vec![4, 5]]);
        let mut x = vec![1.0, 2.0, 6.0, 7.0, -1.0, 3.0];
        project(&groups, &mut x);
        assert_eq!(x, vec![-2.0, -1.0, 3.0, 7.0, -2.0, 2.0]);
        // The projected Hessian solves within the subspace: a step from a
        // gradient there stays there.
        let n = 6;
        let mut h = vec![0.0; n * n];
        for i in 0..n {
            h[i * n + i] = 2.0 + i as f64;
        }
        project_hessian(&groups, &mut h, n, 1.0);
        let mut g = vec![0.5, -1.0, 2.0, 1.0, 3.0, -0.5];
        project(&groups, &mut g);
        let step = crate::model::solve(&h, &g).expect("solvable");
        let sum = |group: &Group| group.iter().map(|&(j, _)| step[j]).sum::<f64>();
        assert!(
            sum(&groups[0]).abs() < 1e-12 && sum(&groups[1]).abs() < 1e-12,
            "{step:?}"
        );
    }
}
