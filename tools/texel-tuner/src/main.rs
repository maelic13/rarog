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
//!   [--null SEED [--walk-threshold N]] [--optimiser newton|lbfgs]
//!   [--cell-floor NAME,...]`: fits the link with the seeds and holds it, then
//!   the arm's free coordinates, by damped Newton (the default) or, for more
//!   coordinates than its Hessian can hold, by limited-memory BFGS. With one
//!   file, `--split-field N` sends rows whose
//!   field N is even to the fit and odd to validation. `--null` replaces the
//!   results by draws from the seeds' probabilities: the null refit, whose
//!   `walked.txt` a later `--freeze` reads. `--l2 L` adds the prior
//!   `L x sum((w - seed)^2)` to the mean loss over the linear weights, and
//!   `--l2-king L` over king danger's (`--l2`'s when not given). Any check
//!   failing exits 2.
//!   `--cell-floor` holds at zero each weight of the fields named that fewer
//!   than 2,000 fit rows or 1,000 games reach, counted before `--start-share`
//!   thins the rows.
//! - `--grid <rows...> --out <dir> [--lambdas L,...] [--grid-prior linear|king]`
//!   and the fit's options: one fit for each lambda of the linear prior (or
//!   of king danger's), then a table of each integer vector's validation
//!   loss against the best one's, paired by row and clustered by start;
//!   `best.txt` names the best lambda.
//! - `--neutral <out>`: the whole arm's start. The whole arm is fitted from it
//!   with `--seeds`, under a link held from elsewhere (`--link-from`); a later
//!   round starts at the last vector, so that the trace takes the branches its
//!   weights choose, with `--prior-centre` the neutral start.
//! - `--coordinates <fit rows> <validation rows> --weights V --link-from L
//!   --out <dir> [--sweeps N]`: the weights the whole arm holds, each tried
//!   over a ladder of steps on the real evaluator's fit loss, the best kept.
//! - `--link-from V` (a fit, a grid, `--coordinates`): the link fitted with
//!   `V` on all the fit rows and held; `--start-share N` then keeps the fit
//!   rows whose start's number `N` divides.
//! - `--blend <seed vector> <fitted vector> <t> <rows...> --vector-out F`: the
//!   integer vector `seed + t x (fit - seed)` and its validation loss.
//! - `--dump-scores <rows> <out> [--full] [--weights V] [--cells C]`:
//!   `fen;label;score`, the score White's raw evaluation in search units;
//!   with `--cells`, a relational table (`family cell half value`) added at
//!   its values, the score the model's played value in search units, not
//!   truncated (the evaluator's own when every cell is zero).
//! - `--screen-cluster <rows...> --out <dir> [--seeds V]`: the families that
//!   passed `--screen` in `<dir>` fitted together over the union of their
//!   controls, once: the joint net at z 1.96, and the cluster's weights and
//!   cells (`cluster/vector.txt`, `cluster/cells.tsv`) for `--dump-scores`.
//!   With `--held` there is no control: every present weight stays at the
//!   surface, each family's prior is chosen again by its read alone, and
//!   the cells go to `cluster-held/cells.tsv` (report `cluster-held.txt`);
//!   `--families` then names the families without a `screen.tsv`, and
//!   `--prior-scale S` multiplies each chosen prior by `S`.
//! - `--vector <out> [--arm A] [--weights V]`: the arm's seeds as a vector,
//!   the compiled-in weights unless `--weights` names others.
//! - `--screen-gates <rows...> --out <dir> [--seeds V] [--gate N,...]`: the
//!   relational screen's method gates (RAR-E85) on the surface `V`; all five
//!   passing writes `gates.txt` with the inputs' fingerprint.
//! - `--screen <rows...> --out <dir> [--seeds V] [--family A,B,...]`: the
//!   screen itself, once, over gates passed on the same inputs in `<dir>`
//!   (`--unregistered` reads without them, and says so in the report).
//!
//! `A` is `linear` (king danger frozen, the default), `joint` (king danger
//! fitted with the linear weights), `king` (king danger alone) or `whole`
//! (the joint arm and the imbalance, from the neutral start); `V` a
//! complete `name index value` vector; `W` a `name index` list.

mod coordinate;
mod fit;
mod floor;
mod grid;
mod lbfgs;
mod manifest;
mod model;
mod rows;
mod screen;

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
const SWITCHES: &[&str] = &["--full", "--with-endgame", "--unregistered", "--held"];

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
            Arm::parse(text)
                .unwrap_or_else(|| die(&format!("--arm: linear, joint, king or whole, not {text}")))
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

fn family_named(name: &str) -> rarog::eval::classical::trace::family::Family {
    rarog::eval::classical::trace::family::ALL
        .into_iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| die(&format!("no family {name}")))
}

fn split(rows: Vec<RawRow>) -> (Vec<RawRow>, Vec<RawRow>) {
    rows.into_iter()
        .partition(|row| row.group.expect("a split field") % 2 == 0)
}

/// The options a fit reads.
const FIT_OPTIONS: &[&str] = &[
    "--out",
    "--arm",
    "--split-field",
    "--with-endgame",
    "--seeds",
    "--freeze",
    "--null",
    "--walk-threshold",
    "--optimiser",
    "--cell-floor",
    "--l2",
    "--l2-king",
    "--link-from",
    "--start-share",
    "--prior-centre",
];

/// The fit rows and the validation rows: one file split by `--split-field`
/// into even (fit) and odd (validation), or two files.
fn rows_of(positional: &[String], args: &Args) -> (Vec<RawRow>, Vec<RawRow>) {
    let field: Option<usize> = args
        .value("--split-field")
        .map(|_| args.number("--split-field", 0));
    let read = |path: &str, field| {
        let (rows, clusters) = read_rows(path, field).unwrap_or_else(|e| die(&e));
        println!("{path}: {} rows, clustered by {clusters:?}", rows.len());
        rows
    };
    match (positional, field) {
        ([one], Some(field)) => split(read(one, Some(field))),
        ([fit, valid], None) => (read(fit, None), read(valid, None)),
        _ => die("rows: one file with --split-field N, or a fit file and a validation file"),
    }
}

/// The weights of `--cell-floor`'s fields that too few of `train` reach.
fn thin_cells(train: &[RawRow], args: &Args) -> BTreeSet<usize> {
    let Some(fields) = args.value("--cell-floor") else {
        return BTreeSet::new();
    };
    let cells: Vec<usize> = fields
        .split(',')
        .flat_map(|name| {
            manifest::field_slots(name)
                .unwrap_or_else(|| die(&format!("--cell-floor: not a field: {name}")))
        })
        .collect();
    let seeds = arm_seeds(args.arm(), &args.vector("--seeds"));
    let thin = floor::thin(train, &seeds, &cells);
    println!(
        "cell floor: {} of {} weights reached by fewer than {} fit rows or {} games",
        thin.len(),
        cells.len(),
        floor::MIN_ROWS,
        floor::MIN_STARTS
    );
    thin
}

/// A fit's rows, and what is read from all the fit rows before
/// `--start-share` thins them.
struct FitRows {
    train: Vec<RawRow>,
    validation: Vec<RawRow>,
    /// The link fitted with the vector `--link-from` names.
    link: Option<model::Link>,
    /// The weights `--cell-floor` holds.
    thin: BTreeSet<usize>,
}

fn linked_rows(positional: &[String], args: &Args) -> FitRows {
    let (mut train, validation) = rows_of(positional, args);
    let link = args.value("--link-from").map(|_| {
        grid::link_at_seeds(
            &train,
            &args.vector("--link-from"),
            args.switch("--with-endgame"),
        )
    });
    let thin = thin_cells(&train, args);
    let share: u64 = args.number("--start-share", 1);
    if share == 0 {
        die("--start-share: 1 or more");
    }
    train.retain(|row| row.cluster % share == 0);
    println!("fit rows used: {}", train.len());
    FitRows {
        train,
        validation,
        link,
        thin,
    }
}

fn fit_rows(args: &Args) -> (Vec<RawRow>, Vec<RawRow>) {
    rows_of(&args.positional, args)
}

fn fit_options(args: &Args, out: &str) -> fit::Options {
    let optimiser = match args.value("--optimiser").unwrap_or("newton") {
        "newton" => fit::Optimiser::Newton,
        "lbfgs" => fit::Optimiser::Lbfgs,
        other => die(&format!("--optimiser: newton or lbfgs, not {other}")),
    };
    fit::Options {
        arm: args.arm(),
        optimiser,
        l2: args.number("--l2", 0.0),
        l2_king: args
            .value("--l2-king")
            .map(|_| args.number("--l2-king", 0.0)),
        seeds: args.vector("--seeds"),
        walked: args.walk(),
        with_endgame: args.switch("--with-endgame"),
        link: None,
        centre: args
            .value("--prior-centre")
            .map(|_| args.vector("--prior-centre")),
        thin: BTreeSet::new(),
        null: args.value("--null").map(|_| args.number("--null", 0)),
        walk: args.number("--walk-threshold", 8),
        out: out.to_string(),
    }
}

fn args_base(args: &Args, out: &str) -> fit::Options {
    fit_options(args, out)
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
            let (rows, _) = read_rows(path, None).unwrap_or_else(|e| die(&e));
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
            args.only(FIT_OPTIONS);
            let rows = linked_rows(&args.positional, &args);
            let options = fit::Options {
                link: rows.link,
                thin: rows.thin,
                ..fit_options(
                    &args,
                    args.value("--out")
                        .unwrap_or_else(|| die("--fit needs --out <dir>")),
                )
            };
            let outcome = fit::run(&rows.train, &rows.validation, &options);
            if !outcome.failures.is_empty() {
                eprintln!("FAIL: {} checks failed", outcome.failures.len());
                exit(2);
            }
        }
        "--grid" => {
            let mut allowed = FIT_OPTIONS.to_vec();
            allowed.push("--lambdas");
            allowed.push("--grid-prior");
            args.only(&allowed);
            let rows = linked_rows(&args.positional, &args);
            let out = args
                .value("--out")
                .unwrap_or_else(|| die("--grid needs --out <dir>"));
            let lambdas: Vec<f64> = args
                .value("--lambdas")
                .unwrap_or("0,1e-9,1e-8,1e-7,1e-6,1e-5,1e-4")
                .split(',')
                .map(|text| {
                    text.trim()
                        .parse()
                        .unwrap_or_else(|_| die(&format!("--lambdas: {text}")))
                })
                .collect();
            if args.value("--null").is_some() {
                die("--grid reads real results; run the null refit with --fit");
            }
            let king = match args.value("--grid-prior").unwrap_or("linear") {
                "linear" => false,
                "king" => true,
                other => die(&format!("--grid-prior: linear or king, not {other}")),
            };
            let failed = grid::run(
                &rows.train,
                &rows.validation,
                &fit::Options {
                    link: rows.link,
                    thin: rows.thin,
                    ..args_base(&args, out)
                },
                &lambdas,
                king,
                out,
            );
            if failed {
                exit(2);
            }
        }
        "--neutral" => {
            args.only(&[]);
            let [out] = &args.positional[..] else {
                die("--neutral <out>")
            };
            let start = manifest::neutral_start();
            fs::write(out, fit::vector_text(&start))
                .unwrap_or_else(|e| die(&format!("{out}: {e}")));
            println!("the neutral start written to {out}");
        }
        "--coordinates" => {
            args.only(&[
                "--weights",
                "--link-from",
                "--out",
                "--sweeps",
                "--start-share",
                "--split-field",
                "--with-endgame",
            ]);
            let rows = linked_rows(&args.positional, &args);
            let link = rows
                .link
                .unwrap_or_else(|| die("--coordinates needs --link-from V"));
            let out = args
                .value("--out")
                .unwrap_or_else(|| die("--coordinates needs --out <dir>"));
            if args.value("--weights").is_none() {
                die("--coordinates needs --weights V");
            }
            coordinate::run(
                &rows.train,
                &rows.validation,
                &args.vector("--weights"),
                link,
                args.switch("--with-endgame"),
                args.number("--sweeps", 3),
                out,
            );
        }
        "--blend" => {
            let mut allowed = FIT_OPTIONS.to_vec();
            allowed.push("--vector-out");
            args.only(&allowed);
            let [seeds_path, fit_path, t, rows @ ..] = &args.positional[..] else {
                die("--blend <seed vector> <fitted vector> <t> <rows...> --vector-out FILE")
            };
            let t: f64 = t
                .parse()
                .unwrap_or_else(|_| die(&format!("--blend: t is not a number: {t}")));
            let rows: Vec<String> = rows.to_vec();
            let (train, validation) = rows_of(&rows, &args);
            let seeds = fit::load_vector(seeds_path).unwrap_or_else(|e| die(&e));
            let fitted = fit::load_vector(fit_path).unwrap_or_else(|e| die(&e));
            let out = args
                .value("--vector-out")
                .unwrap_or_else(|| die("--blend needs --vector-out FILE"));
            grid::blend(
                &train,
                &validation,
                &seeds,
                &fitted,
                t,
                args.switch("--with-endgame"),
                out,
            );
        }
        "--dump-scores" => {
            args.only(&["--full", "--weights", "--cells"]);
            if let Some(cells) = args.value("--cells") {
                if args.switch("--full") {
                    die("--cells reads the played value: no --full");
                }
                let [path, out] = &args.positional[..] else {
                    die("--dump-scores <rows> <out>")
                };
                let cells = screen::load_table(cells).unwrap_or_else(|e| die(&e));
                let (rows, _) = read_rows(path, None).unwrap_or_else(|e| die(&e));
                let values = screen::values_with_cells(&rows, &args.vector("--weights"), &cells);
                let text: String = rows
                    .iter()
                    .zip(&values)
                    .filter_map(|(row, value)| {
                        value.map(|v| format!("{};{};{v:.3}\n", row.fen, row.result))
                    })
                    .collect();
                fs::write(out, &text).unwrap_or_else(|e| die(&format!("{out}: {e}")));
                println!(
                    "{} rows written to {out}, {} cells set",
                    text.lines().count(),
                    cells.len()
                );
                return;
            }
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
        "--screen-gates" => {
            args.only(&[
                "--split-field",
                "--with-endgame",
                "--seeds",
                "--out",
                "--gate",
            ]);
            let (train, validation) = fit_rows(&args);
            let ground = screen::Ground::new(
                &train,
                &validation,
                args.vector("--seeds"),
                args.switch("--with-endgame"),
            );
            let out = args
                .value("--out")
                .unwrap_or_else(|| die("--screen-gates needs --out <dir>"));
            fs::create_dir_all(out).unwrap_or_else(|e| die(&format!("{out}: {e}")));
            let only = args.value("--gate");
            let wanted = |n: &str| only.is_none_or(|o| o.split(',').any(|g| g == n));
            let mut gates = Vec::new();
            if wanted("5") {
                gates.push(screen::gate_counts(&ground));
            }
            if wanted("1") {
                for name in ["A", "E"] {
                    let f = family_named(name);
                    gates.push(screen::gate_model(
                        &ground,
                        &screen::control_slots(screen::control(f)),
                    ));
                }
            }
            if wanted("2") {
                gates.push(screen::gate_recovery(&ground, "king_protector"));
                gates.push(screen::gate_recovery(&ground, "pawn_connected"));
            }
            if wanted("3") {
                gates.push(screen::gate_permuted(&ground));
            }
            if wanted("4") {
                gates.push(screen::gate_duplicate(&ground));
            }
            let all = only.is_none() && gates.iter().all(|g| g.passed);
            let mut text = format!(
                "inputs {}; link k0 {:.4} k1 {:+.4}\n",
                screen::fingerprint(&ground),
                ground.link.k0,
                ground.link.k1
            );
            for gate in &gates {
                text.push_str(&format!(
                    "gate {}: {}\n",
                    gate.name,
                    if gate.passed { "PASS" } else { "FAIL" }
                ));
                for line in &gate.lines {
                    text.push_str(&format!("  {line}\n"));
                }
            }
            text.push_str(&format!(
                "gates: {}\n",
                if all {
                    "PASS"
                } else if only.is_some() {
                    "PARTIAL"
                } else {
                    "FAIL"
                }
            ));
            print!("{text}");
            let file = std::path::Path::new(out).join("gates.txt");
            fs::write(&file, &text).unwrap_or_else(|e| die(&format!("{}: {e}", file.display())));
            if gates.iter().any(|g| !g.passed) {
                exit(1);
            }
        }
        "--screen" => {
            args.only(&[
                "--split-field",
                "--with-endgame",
                "--seeds",
                "--family",
                "--out",
                "--unregistered",
            ]);
            let (train, validation) = fit_rows(&args);
            let ground = screen::Ground::new(
                &train,
                &validation,
                args.vector("--seeds"),
                args.switch("--with-endgame"),
            );
            let out = args
                .value("--out")
                .unwrap_or_else(|| die("--screen needs --out <dir>"));
            let report = std::path::Path::new(out).join("screen.txt");
            if report.exists() {
                die(&format!(
                    "{} exists: the screen reads once",
                    report.display()
                ));
            }
            let gates =
                fs::read_to_string(std::path::Path::new(out).join("gates.txt")).unwrap_or_default();
            let passed = gates.starts_with(&format!("inputs {};", screen::fingerprint(&ground)))
                && gates.contains("\ngates: PASS");
            if !passed && !args.switch("--unregistered") {
                die("no passing gates on these inputs in --out: run --screen-gates first");
            }
            println!(
                "link at the surface on validation: k0 {:.4} k1 {:+.4}",
                ground.link.k0, ground.link.k1
            );
            let families = args.value("--family").unwrap_or("A,B,E,F,G,I");
            let fingerprint = screen::fingerprint(&ground);
            let mut log = format!(
                "inputs {fingerprint}{}\n",
                if passed {
                    ""
                } else {
                    "; UNREGISTERED: read without passing gates"
                }
            );
            let tables = std::path::Path::new(out).join("tables");
            fs::create_dir_all(&tables)
                .unwrap_or_else(|e| die(&format!("{}: {e}", tables.display())));
            let mut tsv = format!(
                "# inputs {fingerprint}\nfamily\tnet_pct\tsd\tbound\tpasses\tlambda\tedge\tvalidation_net_pct\tcells_free\tcells_held\tconverged\n"
            );
            for name in families.split(',') {
                let f = family_named(name);
                let control = screen::control_slots(screen::control(f));
                let started = std::time::Instant::now();
                let reading = screen::read(
                    &ground,
                    name,
                    &control,
                    &screen::family_slots(f),
                    name == "E",
                    &mut log,
                );
                let line = format!(
                    "{} ({} control slots, {:.0} s)",
                    reading.line(2.64),
                    control.len(),
                    started.elapsed().as_secs_f64()
                );
                println!("{line}");
                log.push_str(&line);
                log.push('\n');
                let bound = reading.net - 2.64 * reading.sd;
                let passes = reading.net >= 0.025 && bound > 0.0;
                tsv.push_str(&format!(
                    "{name}\t{:.6}\t{:.6}\t{bound:.6}\t{passes}\t{:e}\t{}\t{:.6}\t{}\t{}\t{}\n",
                    reading.net,
                    reading.sd,
                    reading.lambda,
                    reading.edge,
                    reading.valid_net,
                    reading.cells_free,
                    reading.cells_held,
                    reading.converged
                ));
                let table = tables.join(format!("{name}.tsv"));
                fs::write(&table, screen::table_text(&reading.fitted))
                    .unwrap_or_else(|e| die(&format!("{}: {e}", table.display())));
            }
            fs::write(std::path::Path::new(out).join("screen.tsv"), tsv)
                .unwrap_or_else(|e| die(&format!("{out}: {e}")));
            fs::write(&report, log).unwrap_or_else(|e| die(&format!("{}: {e}", report.display())));
        }
        "--screen-cluster" => {
            args.only(&[
                "--split-field",
                "--with-endgame",
                "--seeds",
                "--out",
                "--families",
                "--unregistered",
                "--held",
                "--prior-scale",
            ]);
            let held = args.switch("--held");
            let scale: f64 = args.number("--prior-scale", 1.0);
            if args.value("--prior-scale").is_some() && !held {
                die("--prior-scale goes with --held");
            }
            if !scale.is_finite() || scale <= 0.0 {
                die("--prior-scale must be above zero");
            }
            let (train, validation) = fit_rows(&args);
            let surface = args.vector("--seeds");
            let ground = screen::Ground::new(
                &train,
                &validation,
                surface.clone(),
                args.switch("--with-endgame"),
            );
            let out = args
                .value("--out")
                .unwrap_or_else(|| die("--screen-cluster needs --out <dir>"));
            let dir = std::path::Path::new(out);
            fs::create_dir_all(dir).unwrap_or_else(|e| die(&format!("{out}: {e}")));
            let report = dir.join(if held {
                "cluster-held.txt"
            } else {
                "cluster.txt"
            });
            if report.exists() {
                die(&format!(
                    "{} exists: the cluster is read once",
                    report.display()
                ));
            }
            let fingerprint = screen::fingerprint(&ground);
            let tsv = fs::read_to_string(dir.join("screen.tsv")).unwrap_or_default();
            let named = held && args.value("--families").is_some();
            if !named && !tsv.starts_with(&format!("# inputs {fingerprint}\n")) {
                die("no screen.tsv of these inputs in --out: run --screen first");
            }
            // Each family read, with the prior its read chose and whether it
            // passed.
            let reads: Vec<(rarog::eval::classical::trace::family::Family, f64, bool)> = if named {
                args.value("--families")
                    .into_iter()
                    .flat_map(|list| list.split(','))
                    .map(|name| (family_named(name), f64::NAN, true))
                    .collect()
            } else {
                tsv.lines()
                    .skip(2)
                    .map(|line| {
                        let fields: Vec<&str> = line.split('\t').collect();
                        (
                            family_named(fields[0]),
                            fields[5].parse().expect("a prior"),
                            fields[4] == "true",
                        )
                    })
                    .collect()
            };
            let chosen: Vec<(rarog::eval::classical::trace::family::Family, f64)> = match args
                .value("--families")
            {
                None => reads.iter().filter(|r| r.2).map(|r| (r.0, r.1)).collect(),
                Some(_) if named => reads.iter().map(|r| (r.0, r.1)).collect(),
                Some(list) => {
                    if !args.switch("--unregistered") {
                        die("--families overrides the passing families only with --unregistered");
                    }
                    list.split(',')
                        .map(|name| {
                            reads
                                .iter()
                                .find(|r| r.0.name == name)
                                .map(|r| (r.0, r.1))
                                .unwrap_or_else(|| {
                                    die(&format!("no read of family {name} in screen.tsv"))
                                })
                        })
                        .collect()
                }
            };
            if chosen.is_empty() {
                fs::write(
                    &report,
                    format!("inputs {fingerprint}\nno family passes: no cluster\n"),
                )
                .unwrap_or_else(|e| die(&format!("{}: {e}", report.display())));
                println!("no family passes: no cluster");
                return;
            }
            let mut log = format!(
                "inputs {fingerprint}{}{}\n",
                if held {
                    "; HELD: no control, every present weight at the surface, priors chosen again alone"
                } else {
                    ""
                },
                if args.value("--families").is_some() && !named {
                    "; UNREGISTERED: families chosen by hand"
                } else {
                    ""
                }
            );
            let started = std::time::Instant::now();
            let chosen = if held {
                let families: Vec<_> = chosen.iter().map(|c| c.0).collect();
                let chosen = screen::priors_alone(&ground, &families, &mut log);
                if scale != 1.0 {
                    log.push_str(&format!("each chosen prior times {scale}\n"));
                    println!("each chosen prior times {scale}");
                }
                chosen.into_iter().map(|(f, l)| (f, l * scale)).collect()
            } else {
                chosen
            };
            let reading = screen::read_cluster(&ground, &chosen, held, &mut log);
            let bound = reading.net - 1.96 * reading.sd;
            let line = format!(
                "{}: joint net {:+.4}% sd {:.4} bound {bound:+.4} (z 1.96); validation net {:+.4}%; {} cell slots free, {} held; priors {}{} ({:.0} s)",
                reading.family,
                reading.net,
                reading.sd,
                reading.valid_net,
                reading.cells_free,
                reading.cells_held,
                chosen
                    .iter()
                    .map(|(f, l)| format!("{} {l:e}", f.name))
                    .collect::<Vec<_>>()
                    .join(", "),
                if reading.converged {
                    ""
                } else {
                    "; a fit did not converge"
                },
                started.elapsed().as_secs_f64()
            );
            println!("{line}");
            log.push_str(&line);
            log.push('\n');
            let cluster = dir.join(if held { "cluster-held" } else { "cluster" });
            fs::create_dir_all(&cluster)
                .unwrap_or_else(|e| die(&format!("{}: {e}", cluster.display())));
            fs::write(
                cluster.join("cells.tsv"),
                screen::table_text(&reading.fitted),
            )
            .unwrap_or_else(|e| die(&format!("{e}")));
            if held {
                log.push_str("the cells: cluster-held/cells.tsv, over the surface's weights\n");
            } else {
                let weights = screen::moved_surface(&surface, &reading.fitted);
                fs::write(cluster.join("vector.txt"), fit::vector_text(&weights))
                    .unwrap_or_else(|e| die(&format!("{e}")));
                log.push_str(
                    "the cluster's weights: cluster/vector.txt; its cells: cluster/cells.tsv\n",
                );
            }
            fs::write(&report, log).unwrap_or_else(|e| die(&format!("{}: {e}", report.display())));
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
