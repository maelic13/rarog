//! The prober against the C library on the same positions: the result, and
//! every legal move's distance from the root. The C library's tables are
//! global to the process, so the tests share one path at a time.
//!
//! With `RAROG_SYZYGY_DUMP` the positions and the prober's answers are also
//! written, one file a table, for `tools/syzygy_oracle/oracle.py`.

#[path = "common/tablebase_positions.rs"]
mod tablebase_positions;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use rarog::board::Board;
use rarog::syzygy::{self, Tablebases, Wdl};
use tablebase_positions::{Sampler, every_position, fixture_path, men_of, table_names};

/// The C library's path is global.
static LIBRARY: Mutex<()> = Mutex::new(());

const fn number(wdl: Wdl) -> i32 {
    match wdl {
        Wdl::Loss => -2,
        Wdl::BlessedLoss => -1,
        Wdl::Draw => 0,
        Wdl::CursedWin => 1,
        Wdl::Win => 2,
    }
}

/// A part of the work, small enough to share out evenly.
#[derive(Clone, Copy)]
enum Task {
    /// That many positions of the sampler's stream.
    Sample(u8, usize),
    /// Every position with White's king there.
    King(u8),
}

/// What a comparison found.
#[derive(Default)]
struct Outcome {
    positions: usize,
    in_passing: usize,
    lists: usize,
    moves: usize,
    /// Positions, and lists of moves, that neither prober answers.
    unanswered: usize,
    differences: Vec<String>,
    dump: Option<String>,
}

impl Outcome {
    fn add(&mut self, other: Self) {
        self.positions += other.positions;
        self.in_passing += other.in_passing;
        self.lists += other.lists;
        self.moves += other.moves;
        self.unanswered += other.unanswered;
        self.differences.extend(other.differences);
    }

    /// Asks both probers about one position. An answer that the library alone
    /// has is a difference; one that the prober alone has can come from a set
    /// with tables missing, and is one in a `complete` set.
    fn compare(&mut self, tables: &Tablebases, board: &mut Board, complete: bool) {
        self.positions += 1;
        self.in_passing += usize::from(board.ep_square().is_some());
        let theirs = syzygy::probe_wdl(board, false);
        let ours = tables.probe_wdl(board);
        self.unanswered += usize::from(theirs.is_none());
        if ours != theirs {
            let fen = board.to_fen();
            self.differences
                .push(format!("{fen}: {ours:?}, the library {theirs:?}"));
        }
        if let Some(dump) = &mut self.dump {
            let wdl = ours.map_or(9, number);
            let dtz = tables.probe_dtz(board).unwrap_or(99_999);
            writeln!(dump, "{};{wdl};{dtz}", board.to_fen()).expect("write to a string");
        }
        // The library has no list for a position without a legal move.
        if !board.has_legal_move() {
            return;
        }
        let Some(list) = syzygy::root_move_dtz(board) else {
            self.unanswered += 1;
            if complete {
                let fen = board.to_fen();
                self.differences
                    .push(format!("{fen}: the library lists no moves"));
            }
            return;
        };
        assert_eq!(list.len(), board.count_legal());
        self.lists += 1;
        for (mv, theirs) in list {
            self.moves += 1;
            board.make_move(mv);
            let ours = tables.probe_last_move(board);
            board.unmake_move(mv);
            if ours != Some(theirs) {
                let fen = board.to_fen();
                self.differences
                    .push(format!("{fen} {mv}: {ours:?}, the library {theirs}"));
            }
        }
    }
}

/// Compares every table under `path` on `samples` positions. For a `complete`
/// set, the tables of three men are also compared on every position, and
/// everything has to have an answer.
fn compare_all(path: &str, samples: usize, complete: bool) -> Outcome {
    let _library = LIBRARY.lock().unwrap_or_else(PoisonError::into_inner);
    let largest = syzygy::initialize(path);
    let tables = Tablebases::open(path);
    assert_eq!(tables.max_men(), largest);
    let names = table_names(path);
    assert_eq!(tables.file_counts().0, names.len());
    let folder = std::env::var_os("RAROG_SYZYGY_DUMP").map(std::path::PathBuf::from);

    const STREAMS: u8 = 10;
    let mut tasks = Vec::new();
    for name in &names {
        let share = samples.div_ceil(STREAMS.into());
        tasks.extend((0..STREAMS).map(|stream| (name, Task::Sample(stream, share))));
        if complete && men_of(name).len() == 3 {
            tasks.extend((0..64).map(|king| (name, Task::King(king))));
        }
    }
    let run = |name: &str, task: Task| {
        let mut outcome = Outcome {
            dump: folder.is_some().then(String::new),
            ..Outcome::default()
        };
        let part = match task {
            Task::Sample(stream, count) => {
                let mut sampler = Sampler::new(name, stream);
                for _ in 0..count {
                    outcome.compare(&tables, &mut sampler.position(), complete);
                }
                format!("sample-{stream}")
            }
            Task::King(king) => {
                every_position(name, king, |mut board| {
                    outcome.compare(&tables, &mut board, complete);
                });
                format!("king-{king}")
            }
        };
        if let (Some(folder), Some(dump)) = (&folder, outcome.dump.take()) {
            let file = folder.join(format!("{name}-{part}.txt"));
            std::fs::write(&file, dump).unwrap_or_else(|e| panic!("{file:?}: {e}"));
        }
        outcome
    };

    let next = AtomicUsize::new(0);
    let found: Mutex<BTreeMap<&str, Outcome>> = Mutex::new(BTreeMap::new());
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(&(name, task)) = tasks.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let outcome = run(name, task);
                    let mut found = found.lock().expect("the outcomes");
                    found.entry(name.as_str()).or_default().add(outcome);
                }
            });
        }
    });
    syzygy::initialize("");

    let found = found.into_inner().expect("the outcomes");
    assert_eq!(found.len(), names.len());
    let mut total = Outcome::default();
    for (name, outcome) in found {
        let pawns_on_both = name.split('v').all(|side| side.contains('P'));
        assert!(
            !pawns_on_both || outcome.in_passing * 20 >= samples,
            "{name}: too few positions with en passant"
        );
        if !outcome.differences.is_empty() {
            println!("{name}: {} differences", outcome.differences.len());
        }
        total.add(outcome);
    }
    println!(
        "{} tables, {} positions ({} with en passant), {} lists of {} moves, {} without an \
         answer, {} differences",
        names.len(),
        total.positions,
        total.in_passing,
        total.lists,
        total.moves,
        total.unanswered,
        total.differences.len()
    );
    let damaged = tables.take_damaged();
    assert!(damaged.is_empty(), "files refused: {damaged:#?}");
    let shown = &total.differences[..total.differences.len().min(40)];
    assert!(shown.is_empty(), "{shown:#?}");
    if complete {
        assert_eq!(total.unanswered, 0);
    }
    total
}

/// The committed tables lack what a pawn of KPvKP promotes to, so some of its
/// positions have no answer.
#[test]
fn the_committed_tables_answer_as_the_library_does() {
    let total = compare_all(fixture_path(), 4_000, false);
    assert!(
        total.unanswered * 10 < total.positions,
        "{}",
        total.unanswered
    );
}

#[test]
#[ignore = "needs RAROG_SYZYGY_PATH; every table there, some minutes for 145"]
fn a_real_set_answers_as_the_library_does() {
    let path = std::env::var("RAROG_SYZYGY_PATH").expect("RAROG_SYZYGY_PATH");
    let samples = std::env::var("RAROG_SYZYGY_SAMPLES").map_or(100_000, |samples| {
        samples.parse().expect("a number of samples")
    });
    compare_all(&path, samples, true);
}
