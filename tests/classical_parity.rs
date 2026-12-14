//! The classical evaluation equals its reference, Stockfish 11 at contempt 0
//! and halfmove clock 0, in its own units, and the raw evaluation is that
//! value times 684 over 1024, truncated toward zero.
//!
//! `tests/data/eval-parity-sf11-v1.tsv` holds positions that run every line
//! and take every branch of the reference that a pool of 356,719 does, each
//! value agreed by the reference built two ways
//! (`tools/donor-eval/README.md`, *The port's parity table*). The pool's own
//! table is checked by the ignored test, with `RAROG_EVAL_PARITY_POOL`
//! naming it.

use std::fmt::Write as _;

use rarog::board::Board;
use rarog::eval::classical::{ClassicalEvaluator, EvalPath};

const FIXTURE: &str = include_str!("data/eval-parity-sf11-v1.tsv");

/// The frozen scale from evaluation units to search units, in 1/1024.
const SCALE_1024: i32 = 684;

/// Failures printed in full; the rest are counted.
const SHOWN: usize = 20;

struct Row<'a> {
    line: usize,
    fen: &'a str,
    value: i32,
    path: Option<&'a str>,
    source: Option<&'a str>,
}

fn rows(text: &str) -> impl Iterator<Item = Row<'_>> {
    text.lines().enumerate().filter_map(|(index, line)| {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let mut fields = line.split('\t');
        let fen = fields.next().expect("a FEN");
        let value = fields
            .next()
            .unwrap_or_else(|| panic!("line {}: no value", index + 1))
            .parse()
            .unwrap_or_else(|error| panic!("line {}: bad value: {error}", index + 1));
        Some(Row {
            line: index + 1,
            fen,
            value,
            path: fields.next(),
            source: fields.next(),
        })
    })
}

fn path_name(path: EvalPath) -> &'static str {
    match path {
        EvalPath::Full => "full",
        EvalPath::Lazy => "lazy",
        EvalPath::Endgame => "endgame",
    }
}

/// Every row's value, path and raw evaluation; the failures as text.
fn check(text: &str) -> (usize, Vec<String>) {
    let mut evaluator = ClassicalEvaluator::default();
    let mut checked = 0;
    let mut failures = Vec::new();
    for row in rows(text) {
        let board = Board::from_fen(row.fen)
            .unwrap_or_else(|error| panic!("line {}: bad FEN {}: {error}", row.line, row.fen));
        let got = evaluator.value(&board);
        let raw = evaluator.evaluate(&board);
        let expected_raw = row.value * SCALE_1024 / 1024;
        let path_ok = row.path.is_none_or(|path| path == path_name(got.path));
        if got.value != row.value || raw != expected_raw || !path_ok {
            let mut text = String::new();
            let _ = write!(
                text,
                "line {} [{} {}] {}: value {} expected {}, raw {raw} expected {expected_raw}, path {}",
                row.line,
                row.path.unwrap_or("-"),
                row.source.unwrap_or("-"),
                row.fen,
                got.value,
                row.value,
                path_name(got.path),
            );
            failures.push(text);
        }
        checked += 1;
    }
    (checked, failures)
}

fn report(name: &str, checked: usize, failures: &[String]) {
    assert!(checked > 0, "{name}: no rows read");
    assert!(
        failures.is_empty(),
        "{name}: {} of {checked} rows differ:\n{}{}",
        failures.len(),
        failures
            .iter()
            .take(SHOWN)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n"),
        if failures.len() > SHOWN { "\n..." } else { "" },
    );
}

#[test]
fn every_fixture_row_equals_the_reference_in_evaluation_and_search_units() {
    let (checked, failures) = check(FIXTURE);
    assert_eq!(checked, 6_151, "the fixture's row count");
    report("eval-parity-sf11-v1", checked, &failures);
}

#[test]
#[ignore = "reads the pool's table named by RAROG_EVAL_PARITY_POOL (356,719 rows, untracked)"]
fn every_pool_row_equals_the_reference() {
    let path = std::env::var("RAROG_EVAL_PARITY_POOL")
        .expect("RAROG_EVAL_PARITY_POOL names the pool's table");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
    let (checked, failures) = check(&text);
    report(&path, checked, &failures);
}
