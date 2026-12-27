//! The prior's grid: one fit for each strength of the prior toward the
//! seeds, compared on the validation rows by the real evaluator; and a
//! vector part of the way from the seeds to a fit.

use std::fmt::Write as _;
use std::fs;
use std::path::Path as FsPath;

use rarog::eval::classical::ClassicalParams;

use crate::fit::{self, Options, RealRow, mean_of, paired, real_rows};
use crate::manifest::{flat_names, flat_values, from_flat};
use crate::model::{Link, Map, Model, fit_link};
use crate::rows::{RawRow, trace_rows};

/// One fit of the grid.
struct Cell {
    lambda: f64,
    valid: Vec<Option<RealRow>>,
    largest: i32,
    rms: f64,
    over_50: usize,
    path_changes: usize,
    failures: usize,
}

/// Fits each `lambdas` under `out/l2-<lambda>`, then writes and prints the
/// table: each vector's validation loss by the real evaluator, its gain on
/// the seeds, its difference to the best one's with the standard error
/// (paired by row, clustered by start), the largest and the root-mean-square
/// move, the coordinates moved more than 50, and the rows on another path.
/// With `king`, the lambdas are king danger's prior (`--l2-king`) and the
/// linear weights keep `base`'s. The best lambda is written to `best.txt`.
/// Whether any fit failed a check.
pub fn run(
    train: &[RawRow],
    validation: &[RawRow],
    base: &Options,
    lambdas: &[f64],
    king: bool,
    out: &str,
) -> bool {
    let name = if king { "l2-king" } else { "l2" };
    fs::create_dir_all(out).unwrap_or_else(|e| panic!("cannot create {out}: {e}"));
    let mut cells = Vec::new();
    let mut seeds_valid = Vec::new();
    for &lambda in lambdas {
        let mut options = Options {
            out: FsPath::new(out)
                .join(format!("{name}-{lambda:e}"))
                .to_string_lossy()
                .into_owned(),
            ..base.clone()
        };
        if king {
            options.l2_king = Some(lambda);
        } else {
            options.l2 = lambda;
        }
        println!("== {name} {lambda:e}");
        let outcome = fit::run(train, validation, &options);
        seeds_valid = outcome.seeds_valid;
        cells.push(Cell {
            lambda,
            valid: outcome.valid,
            largest: outcome.largest,
            rms: outcome.rms,
            over_50: outcome.over_50,
            path_changes: outcome.path_changes,
            failures: outcome.failures.len(),
        });
    }

    let (seeds_loss, rows) = mean_of(&seeds_valid);
    let best = cells
        .iter()
        .enumerate()
        .min_by(|a, b| mean_of(&a.1.valid).0.total_cmp(&mean_of(&b.1.valid).0))
        .map(|(index, _)| index)
        .expect("a grid of one fit or more");
    let mut table = String::from(
        "lambda\tvalidation_loss\tgain_on_seeds_pct\tgain_se_pct\tminus_best\tminus_best_se\twithin_one_se\tlargest_move\trms_move\tmoved_over_50\tpath_changes\tfailed_checks\n",
    );
    let mut text = format!(
        "validation rows {rows}; the seeds' loss {seeds_loss:.6}; best: {name} {:e}\n\
         {:>8} {:>10} {:>16} {:>22} {:>4} {:>7} {:>7} {:>6} {:>6} {:>6}\n",
        cells[best].lambda,
        name,
        "loss",
        "gain on seeds %",
        "minus the best",
        "1 SE",
        "largest",
        "rms",
        ">50",
        "paths",
        "fails"
    );
    for cell in &cells {
        let (loss, _) = mean_of(&cell.valid);
        let (on_seeds, on_seeds_se) = paired(&cell.valid, &seeds_valid, validation);
        let (minus_best, minus_best_se) = paired(&cell.valid, &cells[best].valid, validation);
        let within = minus_best <= minus_best_se;
        let gain = -100.0 * on_seeds / seeds_loss;
        let gain_se = 100.0 * on_seeds_se / seeds_loss;
        let _ = writeln!(
            table,
            "{:e}\t{loss:.8}\t{gain:.4}\t{gain_se:.4}\t{minus_best:.3e}\t{minus_best_se:.3e}\t{within}\t{}\t{:.3}\t{}\t{}\t{}",
            cell.lambda, cell.largest, cell.rms, cell.over_50, cell.path_changes, cell.failures
        );
        let _ = writeln!(
            text,
            "{:>8.0e} {loss:>10.6} {gain:>+8.3} ± {gain_se:.3} {minus_best:>+11.2e} ± {minus_best_se:.2e} {:>4} {:>7} {:>7.2} {:>6} {:>6} {:>6}",
            cell.lambda,
            if within { "yes" } else { "no" },
            cell.largest,
            cell.rms,
            cell.over_50,
            cell.path_changes,
            cell.failures
        );
    }
    let strongest = cells
        .iter()
        .filter(|cell| {
            let (d, se) = paired(&cell.valid, &cells[best].valid, validation);
            d <= se
        })
        .max_by(|a, b| a.lambda.total_cmp(&b.lambda))
        .map(|cell| cell.lambda);
    if let Some(lambda) = strongest {
        let _ = writeln!(
            text,
            "the strongest prior within one standard error of the best: {name} {lambda:e}"
        );
    }
    print!("{text}");
    fs::write(FsPath::new(out).join("grid.tsv"), table).expect("the grid's table");
    fs::write(FsPath::new(out).join("grid.txt"), text).expect("the grid's report");
    fs::write(
        FsPath::new(out).join("best.txt"),
        format!("{:e}\n", cells[best].lambda),
    )
    .expect("the best lambda");
    cells.iter().any(|cell| cell.failures > 0)
}

/// The link fitted with `seeds` on `train`, as a fit fits it.
pub fn link_at_seeds(train: &[RawRow], seeds: &ClassicalParams, with_endgame: bool) -> Link {
    let set = trace_rows(train, seeds, &[], false);
    let model = Model {
        set: &set,
        map: Map::of(seeds),
        with_endgame,
        labels: None,
        mask: None,
        constant: None,
    };
    fit_link(&model.values(&[]))
}

/// Writes to `out` the integer vector `seeds + t × (fitted − seeds)`, every
/// weight rounded, and prints its validation loss by the real evaluator
/// against the seeds' and the fit's, each difference with its clustered
/// standard error; the link is fitted with the seeds on `train`.
pub fn blend(
    train: &[RawRow],
    validation: &[RawRow],
    seeds: &ClassicalParams,
    fitted: &ClassicalParams,
    t: f64,
    with_endgame: bool,
    out: &str,
) {
    let (a, b) = (flat_values(seeds), flat_values(fitted));
    let blended: Vec<i32> = a
        .iter()
        .zip(&b)
        .map(|(&s, &f)| (f64::from(s) + t * f64::from(f - s)).round() as i32)
        .collect();
    let params = from_flat(&blended);
    fs::write(out, fit::vector_text(&params)).unwrap_or_else(|e| panic!("cannot write {out}: {e}"));
    let moved = flat_names()
        .iter()
        .zip(a.iter().zip(&blended))
        .filter(|(_, (s, v))| s != v)
        .count();
    let link = link_at_seeds(train, seeds, with_endgame);
    let rows = [seeds, fitted, &params].map(|p| real_rows(validation, p, link, with_endgame));
    let (seeds_loss, count) = mean_of(&rows[0]);
    println!(
        "blend t {t}: {moved} weights differ from the seeds; written to {out}\n\
         link k0 {:.4} k1 {:+.4}; validation rows {count}",
        link.k0, link.k1
    );
    for (name, row) in [
        ("seeds", &rows[0]),
        ("fitted", &rows[1]),
        ("blend", &rows[2]),
    ] {
        let (loss, _) = mean_of(row);
        let (d, se) = paired(row, &rows[0], validation);
        println!(
            "  {name:>6}: loss {loss:.6}, gain on the seeds {:+.3} ± {:.3}%",
            -100.0 * d / seeds_loss,
            100.0 * se / seeds_loss
        );
    }
    let (d, se) = paired(&rows[2], &rows[1], validation);
    println!(
        "  the blend less the fit: {:+.3} ± {:.3}% of the seeds' loss",
        100.0 * d / seeds_loss,
        100.0 * se / seeds_loss
    );
}
