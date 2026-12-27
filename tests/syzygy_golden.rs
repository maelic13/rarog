//! The prober's answers against recorded sums (`golden.tsv` in the committed
//! tables' folder): for each table a checksum over the results and distances
//! of its first sampled positions. The sums were made when every answer had
//! been compared with two other probers.
//!
//! One of them can still be asked: a test writes the sampled positions with the
//! prober's answers, for `tools/syzygy_oracle/oracle.py` to compare.

#[path = "common/tablebase_positions.rs"]
mod tablebase_positions;

use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rarog::board::Board;
use rarog::syzygy::{Tablebases, Wdl};
use tablebase_positions::{Sampler, every_position, fixture_path, men_of, table_names};

const GOLDEN: &str = include_str!("fixtures/syzygy/golden.tsv");

const fn number(wdl: Wdl) -> i32 {
    match wdl {
        Wdl::Loss => -2,
        Wdl::BlessedLoss => -1,
        Wdl::Draw => 0,
        Wdl::CursedWin => 1,
        Wdl::Win => 2,
    }
}

/// Does `work` on every item, on all the machine's threads.
fn on_all_threads<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = work(item);
                    done.lock().expect("the results").push(result);
                }
            });
        }
    });
    done.into_inner().expect("the results")
}

/// FNV-1a over the answers to the table's first `count` positions; one without
/// an answer counts as such.
fn checksum(tables: &Tablebases, name: &str, count: usize) -> u64 {
    let mut sampler = Sampler::new(name, 0);
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for _ in 0..count {
        let mut board = sampler.position();
        let wdl = tables.probe_wdl(&mut board).map_or(9, number);
        let dtz = tables.probe_dtz(&mut board).unwrap_or(i32::MAX);
        for byte in [wdl, dtz].into_iter().flat_map(i32::to_le_bytes) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3);
        }
    }
    hash
}

/// Compares every table under `path` with its line of `set`. A table without
/// one fails with the line to add.
fn compare(set: &str, path: &str, count: usize) {
    let tables = Tablebases::open(path);
    let names = table_names(path);
    let lines = on_all_threads(&names, |name| {
        let sum = checksum(&tables, name, count);
        format!("{set}\t{name}\t{count}\t{sum:016x}")
    });
    assert_eq!(tables.take_damaged(), Vec::<String>::new());
    let recorded = |line: &String| GOLDEN.lines().any(|golden| golden == line);
    let mut wrong: Vec<String> = lines.into_iter().filter(|line| !recorded(line)).collect();
    wrong.sort();
    assert!(
        wrong.is_empty(),
        "{} of {} tables have no such line in golden.tsv:\n{}",
        wrong.len(),
        names.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_committed_tables_give_the_recorded_answers() {
    compare("committed", fixture_path(), 2_000);
}

#[test]
#[ignore = "needs RAROG_SYZYGY_PATH; every table there"]
fn a_real_set_gives_the_recorded_answers() {
    let path = std::env::var("RAROG_SYZYGY_PATH").expect("RAROG_SYZYGY_PATH");
    compare("real", &path, 10_000);
}

/// A part of a table's positions, small enough to share out evenly.
#[derive(Clone, Copy)]
enum Part {
    /// That many positions of a stream of the sampler.
    Sample(u8, usize),
    /// Every position of three men with White's king there.
    King(u8),
}

/// Writes the sampled positions of every table, and every position of three
/// men, with the prober's answers: files of `<fen>;<wdl>;<dtz>` lines.
/// `RAROG_SYZYGY_SAMPLES` changes the 100,000 positions a table.
#[test]
#[ignore = "needs RAROG_SYZYGY_PATH, and RAROG_SYZYGY_DUMP for the folder to write"]
fn a_real_sets_answers_are_written_for_another_prober() {
    const STREAMS: u8 = 10;
    let path = std::env::var("RAROG_SYZYGY_PATH").expect("RAROG_SYZYGY_PATH");
    let folder = PathBuf::from(std::env::var_os("RAROG_SYZYGY_DUMP").expect("RAROG_SYZYGY_DUMP"));
    std::fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{folder:?}: {e}"));
    let samples = std::env::var("RAROG_SYZYGY_SAMPLES").map_or(100_000, |samples| {
        samples.parse::<usize>().expect("a number of samples")
    });
    let tables = Tablebases::open(&path);
    let names = table_names(&path);
    let mut parts = Vec::new();
    for name in &names {
        let share = samples.div_ceil(STREAMS.into());
        parts.extend((0..STREAMS).map(|stream| (name, Part::Sample(stream, share))));
        if men_of(name).len() == 3 {
            parts.extend((0..64).map(|king| (name, Part::King(king))));
        }
    }
    let written = on_all_threads(&parts, |&(name, part)| {
        let (mut text, mut positions, mut in_passing) = (String::new(), 0, 0);
        let mut add = |mut board: Board| {
            let wdl = tables.probe_wdl(&mut board).map(number);
            let dtz = tables.probe_dtz(&mut board);
            let fen = board.to_fen();
            let (Some(wdl), Some(dtz)) = (wdl, dtz) else {
                panic!("{fen}: no answer");
            };
            writeln!(text, "{fen};{wdl};{dtz}").expect("write to a string");
            positions += 1;
            in_passing += usize::from(board.ep_square().is_some());
        };
        let file = match part {
            Part::Sample(stream, count) => {
                let mut sampler = Sampler::new(name, stream);
                (0..count).for_each(|_| add(sampler.position()));
                let pawns_on_both = name.split('v').all(|side| side.contains('P'));
                assert!(
                    !pawns_on_both || in_passing * 20 >= count,
                    "{name}: en passant"
                );
                format!("{name}-sample-{stream}.txt")
            }
            Part::King(king) => {
                every_position(name, king, add);
                format!("{name}-king-{king}.txt")
            }
        };
        let file = folder.join(file);
        std::fs::write(&file, text).unwrap_or_else(|e| panic!("{file:?}: {e}"));
        positions
    });
    assert_eq!(tables.take_damaged(), Vec::<String>::new());
    let positions: usize = written.iter().sum();
    println!("{} files, {positions} positions", written.len());
}
