//! What is left of Rarog's Texel tuner: each row's evaluation written beside
//! its position and label, for the static screens (PROCESS, *Static fits*).
//!
//! The fitting commands read a linear trace of the evaluation they fitted,
//! and left with it; a fit of the present evaluation needs that evaluation's
//! own trace first.
//!
//! Dataset format: one `FEN;target` per line, `target` a White-POV expected
//! score (`1-0`, `0-1`, `1/2-1/2`, or a float in `[0,1]`).
//!
//!   cargo run --release --manifest-path tools/texel-tuner/Cargo.toml -- \
//!       --dump-scores <dataset.csv> <out.csv> [--full]

use std::fs;
use std::process::exit;

use rarog::board::{Board, Color};
use rarog::eval::Evaluator;

/// A row's label as an expected score, or `None` for a row that is not one.
fn parse_target(text: &str) -> Option<f32> {
    match text {
        "1-0" => return Some(1.0),
        "0-1" => return Some(0.0),
        "1/2-1/2" => return Some(0.5),
        _ => {}
    }
    let value: f32 = text.trim().parse().ok()?;
    (0.0..=1.0).contains(&value).then_some(value)
}

/// The evaluation from White's point of view.
fn eval_white(evaluator: &mut Evaluator, board: &Board) -> i32 {
    let score = evaluator.evaluate(board);
    if board.side_to_move() == Color::White {
        score
    } else {
        -score
    }
}

/// `fen;label;score` for every row with a position and a label, the score
/// White's: the played evaluation, or with `full` the lazy exit out of
/// reach. Comment lines and rows without a valid label are skipped.
fn dump_scores(text: &str, full: bool) -> Vec<String> {
    let mut evaluator = Evaluator::default();
    if full {
        evaluator.set_lazy_margin(i32::MAX);
    }
    let mut rows = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(separator) = line.rfind(';') else {
            continue;
        };
        let (fen, label) = (&line[..separator], &line[separator + 1..]);
        if parse_target(label).is_none() {
            continue;
        }
        let Ok(board) = Board::from_fen(fen) else {
            continue;
        };
        rows.push(format!(
            "{fen};{label};{}",
            eval_white(&mut evaluator, &board)
        ));
    }
    rows
}

fn usage(exe: &str) -> ! {
    eprintln!("Usage:");
    eprintln!(
        "  {exe} --dump-scores <dataset.csv> <out.csv> [--full]   (fen;label;White-POV score; --full: the lazy exit out of reach)"
    );
    exit(1)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let exe = args.first().map_or("rarog-texel", String::as_str);
    let full = match args.get(4).map(String::as_str) {
        None => false,
        Some("--full") if args.len() == 5 => true,
        Some(_) => usage(exe),
    };
    if args.len() < 4 || args[1] != "--dump-scores" {
        usage(exe);
    }
    let (path, out) = (&args[2], &args[3]);
    let text = fs::read_to_string(path).unwrap_or_else(|error| {
        eprintln!("Cannot read {path}: {error}");
        exit(1);
    });
    let rows = dump_scores(&text, full);
    fs::write(out, rows.join("\n") + "\n").unwrap_or_else(|error| {
        eprintln!("Cannot write {out}: {error}");
        exit(1);
    });
    println!("{} rows written to {out}", rows.len());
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
        let rows = dump_scores(text, false);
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
        let played = dump_scores(text, false);
        let full = dump_scores(text, true);
        assert_eq!(played.len(), 1);
        assert_ne!(played, full, "the full dump evaluates past the lazy exit");
    }
}
