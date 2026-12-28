//! Rarog's network tool, on the Bullet library. README.md describes the
//! subcommands; `network` holds the network's shape and file.

mod evaluate;
mod holdout;
mod network;
mod pack;
mod random;
mod row_file;
mod rows;
mod scale;
mod sha256;
mod stream;
mod train;

use std::{
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    str::FromStr,
};

use bullet::game::formats::bulletformat::ChessBoard;

use evaluate::EngineNetwork;
use holdout::Checkpoint;
use network::{Architecture, Network, check_parts_differ};
use rows::{ActiveInputs, fields_of, read_positions, sample};
use scale::ScaleFit;
use stream::{Corpus, Recipe, TrainingFile, write_corpus, write_training_file};
use train::{RunFiles, TrainingRecipe};

const USAGE: &str = "usage:
  rarog-trainer export     --width W --scale K --seed N [--perturb] --out-dir DIR [--floats FILE]
  rarog-trainer float-eval --width W --scale K --floats FILE --positions FILE
  rarog-trainer int-eval   --network FILE (--positions FILE | --rows FILE --count N)
  rarog-trainer check-rows (--positions FILE | --rows FILE --count N)
  rarog-trainer stream corpus --pack FILE [--pack FILE ...] --out-dir DIR [--allow-inexact-labels]
  rarog-trainer stream train  --corpus DIR --out FILE --seed N [--games N] [--first-ply N]
                              [--max-cp N] [--max-clock N] [--drop-repeats]
  rarog-trainer fit-scale  --rows FILE
                              K: least squared error of sigmoid(target / K) against the result,
                              the measure training lowers; greatest likelihood is printed beside it
  rarog-trainer train      --rows FILE --out-dir DIR --width W --scale K --result-weight R
                              --rows-seen N --seed N [--batch-size N] [--rate R] [--rate-end R]
                              [--save-every N] [--threads N]
  rarog-trainer holdout    --corpus DIR (--validation | --test) --checkpoint DIR [--checkpoint DIR ...]";

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let mut args = args.into_iter();
    let command = args.next().ok_or(USAGE)?;
    let step = if command == "stream" {
        args.next().unwrap_or_default()
    } else {
        String::new()
    };
    let mut options = Options(args.collect());
    match (command.as_str(), step.as_str()) {
        ("export", _) => export(&mut options),
        ("float-eval", _) => float_eval(&mut options),
        ("int-eval", _) => int_eval(&mut options),
        ("check-rows", _) => check_rows(&mut options),
        ("stream", "corpus") => stream_corpus(&mut options),
        ("stream", "train") => stream_train(&mut options),
        ("fit-scale", _) => fit_scale(&mut options),
        ("train", _) => train_network(&mut options),
        ("holdout", _) => holdout_losses(&mut options),
        _ => Err(USAGE.to_string()),
    }
}

/// Writes an untrained network, named by the start of its SHA-256.
fn export(options: &mut Options) -> Result<(), String> {
    let architecture = options.architecture()?;
    let seed: u64 = options.required("--seed")?;
    let perturb = options.flag("--perturb");
    let out_dir: String = options.required("--out-dir")?;
    let floats: Option<String> = options.optional("--floats")?;
    options.finish()?;

    let mut network = Network::untrained(architecture, seed);
    if perturb {
        network.perturb(seed)?;
    }
    let file = network.engine_file()?;
    if perturb {
        check_parts_differ(architecture, &file)?;
    }

    let digest = sha256::hex_digest(&file);
    let path = Path::new(&out_dir).join(format!("{}.net", &digest[..12]));
    write_file(&path, &file)?;
    if let Some(floats) = floats {
        write_file(Path::new(&floats), &network.float_file()?)?;
    }
    println!("{}\t{} bytes\tsha256 {digest}", path.display(), file.len());
    Ok(())
}

/// Prints Bullet's own evaluation of the float weights, position by position.
fn float_eval(options: &mut Options) -> Result<(), String> {
    let architecture = options.architecture()?;
    let floats: PathBuf = options.required("--floats")?;
    let positions = read_positions(&options.required::<String>("--positions")?)?;
    options.finish()?;

    let mut network = Network::untrained(architecture, 0);
    network.load_floats(&floats)?;
    print_lines(positions.iter().map(|position| {
        // Refuses what Bullet's lenient parser would misread.
        position.row()?;
        Ok(format!(
            "{}\t{:.6}",
            position.fields(),
            network.evaluate(&position.fen())?
        ))
    }))
}

/// Prints the value of the engine's own arithmetic, position by position.
fn int_eval(options: &mut Options) -> Result<(), String> {
    let network = EngineNetwork::read(&options.required::<PathBuf>("--network")?)?;
    let rows = options.rows()?;
    options.finish()?;
    print_lines(
        rows.iter()
            .map(|(fields, row)| Ok(format!("{fields}\t{}", network.value(row)))),
    )
}

/// Prints the inputs Bullet's mapping switches on for each position's row.
fn check_rows(options: &mut Options) -> Result<(), String> {
    let rows = options.rows()?;
    options.finish()?;

    let join = |inputs: Vec<usize>| {
        inputs
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    print_lines(rows.iter().map(|(fields, row)| {
        let active = ActiveInputs::of(row);
        Ok(format!(
            "{fields}\t{}\t{}",
            join(active.side_to_move),
            join(active.other_side)
        ))
    }))
}

/// A training file or a corpus's validation rows. The test rows open only for
/// `holdout`.
fn open_rows(path: &Path) -> Result<Vec<ChessBoard>, String> {
    if path.with_extension("manifest.json").exists() {
        return Ok(TrainingFile::open(path)?.1);
    }
    let folder = path.parent().unwrap_or(Path::new(""));
    let corpus = Corpus::open(folder)?;
    if path
        .file_name()
        .is_none_or(|name| name != corpus.validation.file.as_str())
    {
        return Err(format!(
            "{}: neither a training file nor validation rows",
            path.display()
        ));
    }
    corpus.validation_rows(folder)
}

fn stream_corpus(options: &mut Options) -> Result<(), String> {
    let packs = options.every("--pack")?;
    let folder: PathBuf = options.required("--out-dir")?;
    let allow_inexact_labels = options.flag("--allow-inexact-labels");
    options.finish()?;

    let corpus = write_corpus(&packs, &folder, allow_inexact_labels)?;
    if !corpus.labels_exact {
        println!("the labels are as printed, exact or not: for a trial of the tools only");
    }
    println!(
        "validation {} rows, test {} rows",
        corpus.validation.rows, corpus.test.rows
    );
    Ok(())
}

fn stream_train(options: &mut Options) -> Result<(), String> {
    let corpus: PathBuf = options.required("--corpus")?;
    let out: PathBuf = options.required("--out")?;
    let seed: u64 = options.required("--seed")?;
    let recipe = Recipe {
        games: options.optional("--games")?,
        first_ply: options.optional("--first-ply")?.unwrap_or(0),
        max_cp: options.optional("--max-cp")?,
        max_clock: options.optional("--max-clock")?,
        drop_repeats: options.flag("--drop-repeats"),
    };
    options.finish()?;

    let training = write_training_file(&corpus, recipe, seed, &out)?;
    let counts = &training.counts;
    println!(
        "{} rows, {} positions, from {} games",
        counts.rows, counts.unique_positions, counts.games
    );
    Ok(())
}

/// Prints the output scale a training file asks for, overall and by output.
fn fit_scale(options: &mut Options) -> Result<(), String> {
    let path: PathBuf = options.required("--rows")?;
    options.finish()?;

    let fits = scale::fit(&TrainingFile::open(&path)?.1);
    let number = |scale: Option<f64>| scale.map_or("-".to_string(), |scale| format!("{scale:.2}"));
    let line = |name: String, fit: &ScaleFit| {
        let away = fits
            .away(fit)
            .map_or("-".to_string(), |away| format!("{:+.1}%", 100.0 * away));
        let (scale, likelihood) = (number(fit.scale), number(fit.likelihood_scale));
        Ok(format!(
            "{name}\t{}\t{scale}\t{away}\t{likelihood}",
            fit.rows
        ))
    };
    let head = "group\trows\tK, least squared error\tfrom overall\tgreatest likelihood, not used";
    let outputs = fits.by_output.iter().enumerate();
    let outputs = outputs.map(|(output, fit)| line(format!("output {output}"), fit));
    let first = [Ok(head.to_string()), line("all".to_string(), &fits.overall)];
    print_lines(first.into_iter().chain(outputs))?;
    println!("outputs more than 15% from K: {:?}", fits.outputs_apart());
    Ok(())
}

fn train_network(options: &mut Options) -> Result<(), String> {
    const RATE: f32 = 0.001;
    let recipe = TrainingRecipe {
        architecture: options.architecture()?,
        result_weight: options.required("--result-weight")?,
        learning_rate_start: options.optional("--rate")?.unwrap_or(RATE),
        learning_rate_end: options
            .optional("--rate-end")?
            .unwrap_or(RATE * 0.3f32.powi(5)),
        batch_size: options.optional("--batch-size")?.unwrap_or(16_384),
        rows_seen: options.required("--rows-seen")?,
        seed: options.required("--seed")?,
    };
    let rows: PathBuf = options.required("--rows")?;
    let folder: PathBuf = options.required("--out-dir")?;
    let save_every = options.optional("--save-every")?;
    let threads = options.optional("--threads")?.unwrap_or(4);
    options.finish()?;
    if save_every == Some(0) {
        return Err("--save-every counts from 1".to_string());
    }
    train::train(
        recipe,
        &RunFiles {
            rows: &rows,
            folder: &folder,
            save_every,
            threads,
        },
    )
}

/// Prints each checkpoint's loss on the held-out rows, from the engine's file
/// and from the float weights.
fn holdout_losses(options: &mut Options) -> Result<(), String> {
    let folder: PathBuf = options.required("--corpus")?;
    let (validation, test) = (options.flag("--validation"), options.flag("--test"));
    let folders: Vec<PathBuf> = options.every("--checkpoint")?;
    options.finish()?;

    // Every checkpoint opens before the test rows are spent.
    let checkpoints = folders
        .iter()
        .map(|path| Checkpoint::open(path))
        .collect::<Result<Vec<_>, _>>()?;
    if checkpoints
        .windows(2)
        .any(|pair| pair[0].output_scale() != pair[1].output_scale())
    {
        return Err("losses against scores compare at one output scale only".to_string());
    }
    let corpus = Corpus::open(&folder)?;
    let rows = match (validation, test) {
        (true, false) => corpus.validation_rows(&folder)?,
        (false, true) => corpus.open_test_rows(&folder)?,
        _ => return Err("one of --validation and --test".to_string()),
    };

    for checkpoint in &checkpoints {
        let report = holdout::losses(checkpoint, &rows)?;
        println!(
            "{}\tK {}\tengine and float values differ by {:.3} on average, {:.3} at most",
            checkpoint.net.display(),
            checkpoint.output_scale(),
            report.mean_gap,
            report.largest_gap
        );
        println!("group\trows\tresults (lambda 0)\tfloat\tgap\tscores (lambda 1)\tfloat\tgap");
        print_lines(report.groups.iter().map(|group| {
            let (engine, float) = (group.engine, group.float);
            Ok(format!(
                "{}\t{}\t{:.7}\t{:.7}\t{:+.1e}\t{:.7}\t{:.7}\t{:+.1e}",
                group.name,
                group.rows,
                engine.results,
                float.results,
                engine.results - float.results,
                engine.scores,
                float.scores,
                engine.scores - float.scores
            ))
        }))?;
    }
    Ok(())
}

fn print_lines(lines: impl Iterator<Item = Result<String, String>>) -> Result<(), String> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in lines {
        writeln!(out, "{}", line?).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

/// The command line after the subcommand. Each option is taken once, and
/// `finish` refuses what no one asked for.
struct Options(Vec<String>);

impl Options {
    fn architecture(&mut self) -> Result<Architecture, String> {
        Architecture::new(self.required("--width")?, self.required("--scale")?)
    }

    /// Positions from a text file, or a sample of a file of rows.
    fn rows(&mut self) -> Result<Vec<(String, ChessBoard)>, String> {
        match (
            self.optional::<String>("--positions")?,
            self.optional::<PathBuf>("--rows")?,
        ) {
            (Some(positions), None) => {
                let with_row = |position: &rows::Position| {
                    Ok((position.fields().to_string(), position.row()?))
                };
                read_positions(&positions)?.iter().map(with_row).collect()
            }
            (None, Some(path)) => {
                let rows = sample(&open_rows(&path)?, self.required("--count")?);
                Ok(rows.into_iter().map(|row| (fields_of(&row), row)).collect())
            }
            _ => Err("one of --positions and --rows".to_string()),
        }
    }

    /// Every value of an option that may be repeated; at least one.
    fn every(&mut self, name: &str) -> Result<Vec<PathBuf>, String> {
        let mut values = vec![self.required(name)?];
        while let Some(value) = self.optional(name)? {
            values.push(value);
        }
        Ok(values)
    }

    fn flag(&mut self, name: &str) -> bool {
        let at = self.0.iter().position(|arg| arg == name);
        at.map(|at| self.0.remove(at)).is_some()
    }

    fn optional<T: FromStr>(&mut self, name: &str) -> Result<Option<T>, String> {
        let Some(at) = self.0.iter().position(|arg| arg == name) else {
            return Ok(None);
        };
        if at + 1 == self.0.len() {
            return Err(format!("{name} needs a value"));
        }
        let value = self.0.remove(at + 1);
        self.0.remove(at);
        value
            .parse()
            .map(Some)
            .map_err(|_| format!("{name}: cannot read {value}"))
    }

    fn required<T: FromStr>(&mut self, name: &str) -> Result<T, String> {
        self.optional(name)?
            .ok_or_else(|| format!("{name} is missing\n{USAGE}"))
    }

    fn finish(&self) -> Result<(), String> {
        match self.0.first() {
            None => Ok(()),
            Some(extra) => Err(format!("unexpected argument {extra}\n{USAGE}")),
        }
    }
}
