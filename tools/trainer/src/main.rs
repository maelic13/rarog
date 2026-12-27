//! Rarog's network tool, on the Bullet library. README.md describes the
//! subcommands; `network` holds the network's shape and file.

mod network;
mod rows;
mod sha256;

use std::{
    io::{BufWriter, Write},
    path::Path,
    process::ExitCode,
    str::FromStr,
};

use network::{Architecture, Network, check_parts_differ};
use rows::{ActiveInputs, read_positions};

const USAGE: &str = "usage:
  rarog-trainer export     --width W --scale K --seed N [--perturb] --out-dir DIR [--floats FILE]
  rarog-trainer float-eval --width W --scale K --floats FILE --positions FILE
  rarog-trainer check-rows --positions FILE";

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
    let mut options = Options(args.collect());
    match command.as_str() {
        "export" => export(&mut options),
        "float-eval" => float_eval(&mut options),
        "check-rows" => check_rows(&mut options),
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
    let floats: String = options.required("--floats")?;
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

/// Prints the inputs Bullet's mapping switches on for each position's row.
fn check_rows(options: &mut Options) -> Result<(), String> {
    let positions = read_positions(&options.required::<String>("--positions")?)?;
    options.finish()?;

    let join = |inputs: Vec<usize>| {
        inputs
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",")
    };
    print_lines(positions.iter().map(|position| {
        let active = ActiveInputs::of(&position.row()?);
        Ok(format!(
            "{}\t{}\t{}",
            position.fields(),
            join(active.side_to_move),
            join(active.other_side)
        ))
    }))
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
