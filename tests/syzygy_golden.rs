//! The prober's answers against recorded sums (`golden.tsv` in the committed
//! tables' folder): for each table a checksum over the results and distances
//! of its first sampled positions. The sums were made when every answer had
//! been compared with two other probers.

#[path = "common/tablebase_positions.rs"]
#[expect(dead_code, reason = "only the sampled positions are needed here")]
mod tablebase_positions;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rarog::syzygy::{Tablebases, Wdl};
use tablebase_positions::{Sampler, fixture_path, table_names};

const GOLDEN: &str = include_str!("fixtures/syzygy/golden.tsv");

/// FNV-1a over the answers to the table's first `count` positions; one without
/// an answer counts as such.
fn checksum(tables: &Tablebases, name: &str, count: usize) -> u64 {
    let mut sampler = Sampler::new(name, 0);
    let mut hash = 0xCBF2_9CE4_8422_2325_u64;
    for _ in 0..count {
        let mut board = sampler.position();
        let wdl = match tables.probe_wdl(&mut board) {
            None => 9,
            Some(Wdl::Loss) => -2,
            Some(Wdl::BlessedLoss) => -1,
            Some(Wdl::Draw) => 0,
            Some(Wdl::CursedWin) => 1,
            Some(Wdl::Win) => 2,
        };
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
    let next = AtomicUsize::new(0);
    let wrong = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let sum = checksum(&tables, name, count);
                    let line = format!("{set}\t{name}\t{count}\t{sum:016x}");
                    if !GOLDEN.lines().any(|golden| golden == line) {
                        wrong.lock().expect("the list").push(line);
                    }
                }
            });
        }
    });
    assert_eq!(tables.take_damaged(), Vec::<String>::new());
    let mut wrong = wrong.into_inner().expect("the list");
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
