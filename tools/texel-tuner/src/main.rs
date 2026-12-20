//! Rarog's Texel tuner for the classical evaluation: its trace checked
//! against the evaluation, the fitting manifest, the static fit with its
//! checks, and each row's value under any vector.
//!
//! Rows are `fen;result[;field...]`, the result White's (`1-0`, `0-1`,
//! `1/2-1/2`, or a number in `[0, 1]`).
//!
//!   cargo run --release --manifest-path tools/texel-tuner/Cargo.toml -- <command>
//!
//! Commands:
//!
//! - `--verify <rows> [--arm A] [--weights V]`: rebuilds every row's value
//!   from its trace, each within its truncations, and names the free
//!   coordinates no row reaches. Fails on any row past its bound.
//! - `--manifest <out.tsv> [--arm A] [--freeze W]`: every weight free, frozen
//!   or excluded, with the reason.
//! - `--fit <fit rows> [<validation rows>] --out <dir> [--arm A]
//!   [--split-field N] [--with-endgame] [--seeds V] [--freeze W]
//!   [--null SEED [--walk-threshold N]] [--optimiser newton|adam] [--epochs N]
//!   [--rate R] [--decay D] [--patience N]`: fits the link with the seeds and
//!   holds it, then the arm's free coordinates, by damped Newton (the
//!   default) or Adam with a decaying rate (the last four options are
//!   Adam's). With one file, `--split-field N` sends rows whose
//!   field N is even to the fit and odd to validation. `--null` replaces the
//!   results by draws from the seeds' probabilities: the null refit, whose
//!   `walked.txt` a later `--freeze` reads. Any check failing exits 2.
//! - `--dump-scores <rows> <out> [--full] [--weights V]`: `fen;label;score`,
//!   the score White's raw evaluation in search units.
//! - `--vector <out> [--arm A] [--weights V]`: the arm's seeds as a vector,
//!   the compiled-in weights unless `--weights` names others.
//!
//! `A` is `linear` (king danger frozen, the default) or `joint`; `V` a
//! complete `name index value` vector; `W` a `name index` list.

mod fit;
mod manifest;
mod model;
mod rows;

use std::collections::BTreeSet;
use std::fs;
use std::process::exit;

use rarog::board::{Board, Color};
use rarog::eval::classical::{ClassicalEvaluator, ClassicalParams};

use manifest::{Arm, Manifest, arm_seeds};
use rows::{RawRow, read_rows};

fn die(message: &str) -> ! {
    eprintln!("{message}");
    exit(1)
}

/// The command line: positional arguments and `--flag [value]` options.
struct Args {
    positional: Vec<String>,
    options: Vec<(String, Option<String>)>,
}

/// Options that take no value.
const SWITCHES: &[&str] = &["--full", "--with-endgame"];

impl Args {
    fn parse(args: &[String]) -> Self {
        let mut positional = Vec::new();
        let mut options = Vec::new();
        let mut i = 0;
        while i < args.len() {
            let arg = &args[i];
            if arg.starts_with("--") {
                if SWITCHES.contains(&arg.as_str()) {
                    options.push((arg.clone(), None));
                } else {
                    let value = args
                        .get(i + 1)
                        .unwrap_or_else(|| die(&format!("{arg} needs a value")));
                    options.push((arg.clone(), Some(value.clone())));
                    i += 1;
                }
            } else {
                positional.push(arg.clone());
            }
            i += 1;
        }
        Self {
            positional,
            options,
        }
    }

    fn value(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .find(|(option, _)| option == name)
            .and_then(|(_, value)| value.as_deref())
    }

    fn switch(&self, name: &str) -> bool {
        self.options.iter().any(|(option, _)| option == name)
    }

    fn number<T: std::str::FromStr>(&self, name: &str, default: T) -> T {
        self.value(name).map_or(default, |text| {
            text.parse()
                .unwrap_or_else(|_| die(&format!("{name}: not a number: {text}")))
        })
    }

    /// Refuses an option the command does not read.
    fn only(&self, allowed: &[&str]) {
        for (option, _) in &self.options {
            if !allowed.contains(&option.as_str()) {
                die(&format!("unknown option {option}"));
            }
        }
    }

    fn arm(&self) -> Arm {
        self.value("--arm").map_or(Arm::Linear, |text| {
            Arm::parse(text).unwrap_or_else(|| die(&format!("--arm: linear or joint, not {text}")))
        })
    }

    fn vector(&self, name: &str) -> ClassicalParams {
        self.value(name).map_or(ClassicalParams::DEFAULT, |path| {
            fit::load_vector(path).unwrap_or_else(|e| die(&e))
        })
    }

    fn walk(&self) -> BTreeSet<usize> {
        self.value("--freeze").map_or_else(BTreeSet::new, |path| {
            fit::load_walk(path).unwrap_or_else(|e| die(&e))
        })
    }
}

/// `fen;label;score` for every row, the score White's raw evaluation in
/// search units under `params`: the played evaluation, or with `full` the
/// lazy exit out of reach.
fn dump_scores(text: &str, params: &ClassicalParams, full: bool) -> Vec<String> {
    let mut evaluator = ClassicalEvaluator::with_params(params.clone());
    if full {
        evaluator.set_lazy_threshold(i32::MAX);
    }
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(separator) = line.rfind(';') else {
            continue;
        };
        let (fen, label) = (&line[..separator], &line[separator + 1..]);
        if rows::parse_result(label).is_none() {
            continue;
        }
        let Ok(board) = Board::from_fen(fen) else {
            continue;
        };
        let score = evaluator.evaluate(&board);
        let white = if board.side_to_move() == Color::White {
            score
        } else {
            -score
        };
        out.push(format!("{fen};{label};{white}"));
    }
    out
}

fn split(rows: Vec<RawRow>) -> (Vec<RawRow>, Vec<RawRow>) {
    rows.into_iter()
        .partition(|row| row.group.expect("a split field") % 2 == 0)
}

fn main() {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = all.first() else {
        die("usage: see the module comment: --verify, --manifest, --fit, --dump-scores")
    };
    let args = Args::parse(&all[1..]);
    match command.as_str() {
        "--verify" => {
            args.only(&["--arm", "--weights"]);
            let [path] = &args.positional[..] else {
                die("--verify <rows>")
            };
            let rows = read_rows(path, None).unwrap_or_else(|e| die(&e));
            let arm = args.arm();
            let params = arm_seeds(arm, &args.vector("--weights"));
            let check = rows::verify(&rows, &params);
            let manifest = Manifest::new(arm, &BTreeSet::new());
            let unseen: Vec<String> = manifest
                .free()
                .into_iter()
                .filter(|&flat| !check.seen[flat])
                .map(|flat| {
                    let (name, index) = manifest::flat_names()[flat];
                    format!("{name}[{index}]")
                })
                .collect();
            println!(
                "{} rows: full {}, lazy {}, specialised ending {}; {} in check skipped",
                check.rows, check.by_path[0], check.by_path[1], check.by_path[2], check.in_check
            );
            for (i, what) in ["danger indices", "halves", "value"]
                .into_iter()
                .enumerate()
            {
                println!(
                    "  {what}: largest miss {:.4}, bound up to {:.2}, worst past its bound {:+.4}",
                    check.largest[i], check.bound[i], check.worst[i]
                );
            }
            println!(
                "  free coordinates ({} arm) no row reaches: {} {}",
                arm.name(),
                unseen.len(),
                unseen.join(" ")
            );
            if check.failures > 0 {
                eprintln!("FAIL: {} rows past their bound", check.failures);
                for example in &check.examples {
                    eprintln!("  {example}");
                }
                exit(2);
            }
            println!("PASS: every row rebuilt within its bound");
        }
        "--manifest" => {
            args.only(&["--arm", "--freeze", "--seeds"]);
            let [out] = &args.positional[..] else {
                die("--manifest <out.tsv>")
            };
            let arm = args.arm();
            let manifest = Manifest::new(arm, &args.walk());
            let seeds = arm_seeds(arm, &args.vector("--seeds"));
            fs::write(out, manifest.table(&seeds)).unwrap_or_else(|e| die(&format!("{out}: {e}")));
            let [free, frozen, excluded] = manifest.counts();
            println!(
                "{}: free {free}, frozen {frozen}, excluded {excluded}, total {} of {}",
                arm.name(),
                free + frozen + excluded,
                ClassicalParams::FLAT_SIZE
            );
        }
        "--fit" => {
            args.only(&[
                "--out",
                "--arm",
                "--split-field",
                "--with-endgame",
                "--seeds",
                "--freeze",
                "--null",
                "--walk-threshold",
                "--epochs",
                "--rate",
                "--decay",
                "--patience",
                "--optimiser",
            ]);
            let field: Option<usize> = args
                .value("--split-field")
                .map(|_| args.number("--split-field", 0));
            let (train, validation) = match (&args.positional[..], field) {
                ([one], Some(field)) => {
                    split(read_rows(one, Some(field)).unwrap_or_else(|e| die(&e)))
                }
                ([fit, valid], None) => (
                    read_rows(fit, None).unwrap_or_else(|e| die(&e)),
                    read_rows(valid, None).unwrap_or_else(|e| die(&e)),
                ),
                _ => die("--fit <rows> --split-field N, or --fit <fit rows> <validation rows>"),
            };
            let out = args
                .value("--out")
                .unwrap_or_else(|| die("--fit needs --out <dir>"));
            let optimiser = match args.value("--optimiser").unwrap_or("newton") {
                "newton" => fit::Optimiser::Newton,
                "adam" => fit::Optimiser::Adam,
                other => die(&format!("--optimiser: newton or adam, not {other}")),
            };
            let options = fit::Options {
                arm: args.arm(),
                optimiser,
                seeds: args.vector("--seeds"),
                walked: args.walk(),
                with_endgame: args.switch("--with-endgame"),
                epochs: args.number("--epochs", 3000),
                rate: args.number("--rate", 2.0),
                decay: args.number("--decay", 400.0),
                patience: args.number("--patience", 100),
                null: args.value("--null").map(|_| args.number("--null", 0)),
                walk: args.number("--walk-threshold", 8),
                out: out.to_string(),
            };
            if let Err(failures) = fit::run(&train, &validation, &options) {
                eprintln!("FAIL: {} checks failed", failures.len());
                exit(2);
            }
        }
        "--dump-scores" => {
            args.only(&["--full", "--weights"]);
            let [path, out] = &args.positional[..] else {
                die("--dump-scores <rows> <out>")
            };
            let text = fs::read_to_string(path).unwrap_or_else(|e| die(&format!("{path}: {e}")));
            let rows = dump_scores(&text, &args.vector("--weights"), args.switch("--full"));
            fs::write(out, rows.join("\n") + "\n").unwrap_or_else(|e| die(&format!("{out}: {e}")));
            println!("{} rows written to {out}", rows.len());
        }
        "--vector" => {
            args.only(&["--arm", "--weights"]);
            let [out] = &args.positional[..] else {
                die("--vector <out>")
            };
            let params = arm_seeds(args.arm(), &args.vector("--weights"));
            fs::write(out, fit::vector_text(&params))
                .unwrap_or_else(|e| die(&format!("{out}: {e}")));
            println!("{} weights written to {out}", ClassicalParams::FLAT_SIZE);
        }
        other => die(&format!("unknown command {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dump_scores_writes_white_scores_and_skips_rows_without_a_label() {
        let text = "# a comment\n\
            4k3/8/8/8/8/8/8/R3K3 w - - 0 1;1-0\n\
            4k3/8/8/8/8/8/8/R3K3 b - - 0 1;0.75\n\
            4k3/8/8/8/8/8/8/R3K3 w - - 0 1;2.5\n\
            not a position;1-0\n";
        let rows = dump_scores(text, &ClassicalParams::DEFAULT, false);
        assert_eq!(rows.len(), 2, "{rows:?}");
        let score = |row: &str| {
            row.rsplit(';')
                .next()
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap()
        };
        // The same position from either side to move is good for White.
        assert!(score(&rows[0]) > 0 && score(&rows[1]) > 0, "{rows:?}");
        assert!(rows[1].starts_with("4k3/8/8/8/8/8/8/R3K3 b - - 0 1;0.75;"));
    }

    #[test]
    fn the_full_dump_holds_the_lazy_exit_out_of_reach() {
        // A queen up with pawns on both sides, past the lazy exit: the full
        // score adds the terms the exit skips.
        let text = "4k3/pppp4/8/8/8/8/PPPP4/3QK3 w - - 0 1;1-0\n";
        let played = dump_scores(text, &ClassicalParams::DEFAULT, false);
        let full = dump_scores(text, &ClassicalParams::DEFAULT, true);
        assert_eq!(played.len(), 1);
        assert_ne!(played, full, "the full dump evaluates past the lazy exit");
    }

    #[test]
    fn a_vector_changes_the_dumped_scores() {
        let text = "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3;0.5\n";
        let mut params = ClassicalParams::DEFAULT;
        params.tempo[0] += 100;
        let seeds = dump_scores(text, &ClassicalParams::DEFAULT, false);
        let moved = dump_scores(text, &params, false);
        assert_ne!(seeds, moved, "the tempo reaches the dumped score");
    }
}
