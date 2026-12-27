//! Tablebase probe rate, one thread, on the tables `RAROG_SYZYGY_PATH` names.
//!
//! The same root positions for every arm, at least one for each table, from
//! the tests' generator. One workload asks for the result after each legal move
//! of a root, making and unmaking it as a search does; the other for the list
//! of a root's moves with their distances. There are tens of thousands of
//! positions because the decoder's branches follow the data: on a few hundred
//! the processor learns them, and the rates then say little about a search.
//!
//! The sum of the answers has to be the same in every pass and every arm. Each
//! prober runs twice, as two arms that take turns with the others: the two
//! halves of one prober differ by the noise, which says how small a difference
//! between probers can be believed.
//!
//! The estimator is the board benchmark's: a warm-up, then eleven samples of
//! 150 ms an arm, the median and the median absolute deviation. The warm-up
//! reads every table, so no sample waits for the disk.
//!
//! `--write <file>` writes the roots with their answers, one a line as
//! `<fen>;<wdl>;<dtz>`, then the workloads' sums as `sums;<results>;<lists>`,
//! and measures nothing.

#[path = "../tests/common/tablebase_positions.rs"]
#[expect(dead_code, reason = "the bench needs only the sampled positions")]
mod tablebase_positions;

use std::fmt::Write as _;
use std::hint::black_box;
use std::time::{Duration, Instant};

use rarog::board::{Board, Move};
use rarog::syzygy::{self, Tablebases, Wdl};
use tablebase_positions::{Sampler, table_names};

const WARMUP: Duration = Duration::from_millis(300);
const SAMPLES: usize = 11;
const SAMPLE_TIME: Duration = Duration::from_millis(150);
const ROOTS: usize = 2048;

/// A position and its legal moves.
type Root = (Board, Vec<Move>);
type Pass<'a> = Box<dyn FnMut(&mut [Root]) -> i64 + 'a>;

struct Arm<'a> {
    label: &'static str,
    pass: Pass<'a>,
    /// Answers a second, one entry a sample.
    rates: Vec<f64>,
}

impl<'a> Arm<'a> {
    fn new(label: &'static str, pass: impl FnMut(&mut [Root]) -> i64 + 'a) -> Self {
        Self {
            label,
            pass: Box::new(pass),
            rates: Vec::new(),
        }
    }

    fn median(&self) -> f64 {
        median(self.rates.clone())
    }

    fn spread_pct(&self) -> f64 {
        let middle = self.median();
        100.0
            * median(
                self.rates
                    .iter()
                    .map(|rate| (rate - middle).abs())
                    .collect(),
            )
            / middle
    }
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn main() {
    let mut arguments = std::env::args().skip(1).filter(|arg| arg != "--bench");
    let write_to = match arguments.next().as_deref() {
        None => None,
        Some("--write") => Some(arguments.next().expect("--write <file>")),
        Some(_) => panic!("usage: syzygy [--write <file>]"),
    };
    let Ok(path) = std::env::var("RAROG_SYZYGY_PATH") else {
        println!("nothing measured: RAROG_SYZYGY_PATH names no tables");
        return;
    };
    let tables = Tablebases::open(&path);
    let mut roots = roots(&path);
    let moves = roots.iter().map(|(_, moves)| moves.len()).sum();

    let native_results = |roots: &mut [Root]| {
        after_each_move(roots, |board| i64::from(number(tables.probe_wdl(board))))
    };
    let native_lists = |roots: &mut [Root]| {
        after_each_move(roots, |board| {
            i64::from(tables.probe_last_move(board).expect("a distance"))
        })
    };
    if let Some(file) = write_to {
        let mut text = String::new();
        for (board, _) in &mut roots {
            let wdl = number(tables.probe_wdl(board));
            let dtz = tables.probe_dtz(board).expect("a distance");
            writeln!(text, "{};{wdl};{dtz}", board.to_fen()).expect("write to a string");
        }
        let (results, lists) = (native_results(&mut roots), native_lists(&mut roots));
        writeln!(text, "sums;{results};{lists}").expect("write to a string");
        std::fs::write(&file, text).unwrap_or_else(|e| panic!("{file}: {e}"));
        println!("{} roots written to {file}", roots.len());
        return;
    }

    let largest = syzygy::initialize(&path);
    assert_eq!(
        largest,
        tables.max_men(),
        "both probers see the same tables"
    );
    println!("Rarog tablebase probe benchmark");
    println!(
        "tables: {:?} files, up to {largest} men",
        tables.file_counts()
    );
    println!("roots: {}, moves: {moves}", roots.len());

    let library_results = |roots: &mut [Root]| {
        after_each_move(roots, |board| {
            i64::from(number(syzygy::probe_wdl(board, false)))
        })
    };
    compare(
        "results a second, each with its make and unmake",
        moves,
        &mut roots,
        vec![
            Arm::new("library", library_results),
            Arm::new("native", native_results),
            Arm::new("library again", library_results),
            Arm::new("native again", native_results),
        ],
    );
    let library_lists = |roots: &mut [Root]| -> i64 {
        let lists = roots
            .iter()
            .map(|(board, _)| syzygy::root_move_dtz(board).expect("a list"));
        lists
            .flatten()
            .map(|(_, distance)| i64::from(distance))
            .sum()
    };
    let count = roots.len();
    compare(
        "lists of root moves a second",
        count,
        &mut roots,
        vec![
            Arm::new("library", library_lists),
            Arm::new("native", native_lists),
            Arm::new("library again", library_lists),
            Arm::new("native again", native_lists),
        ],
    );
}

/// The sum of `ask` over the positions one move after each root.
fn after_each_move(roots: &mut [Root], mut ask: impl FnMut(&mut Board) -> i64) -> i64 {
    let mut sum = 0;
    for (board, moves) in roots {
        for &mv in &*moves {
            board.make_move(mv);
            sum += ask(board);
            board.unmake_move(mv);
        }
    }
    sum
}

/// The arms' rates, the samples taken in turn, and each against the first arm.
fn compare(what: &str, answers: usize, roots: &mut [Root], mut arms: Vec<Arm<'_>>) {
    let expected = (arms[0].pass)(roots);
    for arm in &mut arms {
        let start = Instant::now();
        while start.elapsed() < WARMUP {
            assert_eq!((arm.pass)(roots), expected, "{} disagrees", arm.label);
        }
    }
    for _ in 0..SAMPLES {
        for arm in &mut arms {
            let start = Instant::now();
            let mut passes = 0u32;
            let mut sum = 0;
            while start.elapsed() < SAMPLE_TIME {
                sum += black_box((arm.pass)(black_box(roots)));
                passes += 1;
            }
            let elapsed = start.elapsed().as_secs_f64();
            assert_eq!(sum, expected * i64::from(passes), "{} drifted", arm.label);
            arm.rates.push(f64::from(passes) * answers as f64 / elapsed);
        }
    }
    println!();
    println!("{what}");
    let first = arms[0].median();
    for arm in &arms {
        let against = 100.0 * (arm.median() / first - 1.0);
        println!(
            "{:<16} {:>14.0}  MAD {:>5.2}%  {against:>+7.2}% against {}",
            arm.label,
            arm.median(),
            arm.spread_pct(),
            arms[0].label
        );
    }
}

/// Positions with a legal move, table by table until there are enough.
fn roots(path: &str) -> Vec<Root> {
    let mut samplers: Vec<Sampler> = table_names(path)
        .iter()
        .map(|name| Sampler::new(name, u8::MAX))
        .collect();
    assert!(!samplers.is_empty(), "no tables at {path}");
    let mut roots = Vec::new();
    while roots.len() < ROOTS {
        for sampler in &mut samplers {
            let board = std::iter::repeat_with(|| sampler.position())
                .find(Board::has_legal_move)
                .expect("a position with a move");
            let moves = board.generate_legal_moves();
            roots.push((board, moves));
        }
    }
    roots
}

fn number(wdl: Option<Wdl>) -> i32 {
    match wdl.expect("a result") {
        Wdl::Loss => -2,
        Wdl::BlessedLoss => -1,
        Wdl::Draw => 0,
        Wdl::CursedWin => 1,
        Wdl::Win => 2,
    }
}
