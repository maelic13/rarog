//! The search's trees, pinned: node counts, best moves and scores of this
//! search at its compiled-in constants, on this evaluation and these keys
//! (`nodes_at_depth 9` and a sequential run, Hash 16). A change that alters
//! any one-thread tree fails here.

use crate::board::Board;
use crate::search::options::{EngineOptions, HashRequest, SearchOptions};
use crate::search::{InfoReport, InfoSink, SearchEvent};

use super::driver::Searcher;

struct Silent;

impl InfoSink for Silent {
    fn line(&self, _line: &str) {}
    fn report(&self, _report: &InfoReport<'_>) {}
}

/// The position, the nodes, best move and score from cleared tables, then
/// the nodes and best move when the positions follow one another after a
/// single `ucinewgame`.
const PINNED: [(&str, u64, &str, i32, u64, &str); 9] = [
    (
        "rnbq1rk1/ppp2ppp/5n2/3p4/3Pp3/1Pb1P3/P1PN1PPP/1RBQKBNR w K - 0 1",
        4892,
        "g1e2",
        -275,
        4892,
        "g1e2",
    ),
    (
        "r1bq1rk1/pppn1pbp/3p1np1/8/3BP3/2N2N2/PPPQ1PPP/2KR1B1R w - - 1 2",
        12691,
        "c1b1",
        141,
        7937,
        "e4e5",
    ),
    (
        "r7/4kp1P/pR1Rb3/P5p1/2r1p1P1/1pP5/1P6/2KB4 b - - 2 26",
        3724,
        "e4e3",
        -273,
        11410,
        "e4e3",
    ),
    (
        "R7/3bkppp/8/p3PP2/8/5B2/3r2PP/6K1 w - - 11 33",
        5612,
        "a8a7",
        36,
        4949,
        "a8a7",
    ),
    (
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        7039,
        "d2d4",
        28,
        10808,
        "e2e4",
    ),
    (
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        15060,
        "d5e6",
        -86,
        21288,
        "e2a6",
    ),
    (
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        5519,
        "b4f4",
        89,
        5144,
        "b4f4",
    ),
    (
        "r1bq1r2/pp2n3/4N2k/3pPppP/1b1n2Q1/2N5/PP3PP1/R1B1K2R w KQ g6 0 20",
        366,
        "h5g6",
        31999,
        366,
        "h5g6",
    ),
    // Its exchanges reach dead material.
    (
        "8/8/3kP3/5Kp1/8/6P1/6rp/7R w - - 1 60",
        4919,
        "f5g5",
        -26,
        3140,
        "f5g5",
    ),
];

const DEPTH: u32 = 9;

fn searcher() -> (Searcher, EngineOptions) {
    let engine = EngineOptions {
        hash_mb: 16,
        ..EngineOptions::default()
    };
    let mut searcher = Searcher::with_sink(Box::new(Silent));
    searcher.configure(&engine, HashRequest::Sent);
    // The trees are the classical evaluation's, whatever the build embeds.
    searcher.use_network(None);
    (searcher, engine)
}

fn search(searcher: &mut Searcher, engine: &EngineOptions, fen: &str) -> (u64, String, i32) {
    let board = Board::from_fen(fen).unwrap();
    let mut options = SearchOptions {
        board: board.clone(),
        engine: engine.clone(),
        ..SearchOptions::default()
    };
    options.limits.depth = Some(DEPTH);
    let result = searcher.search(board, &options, false, || SearchEvent::None);
    (result.nodes, result.bestmove.to_string(), result.score)
}

/// Runs `body` on a thread with room for the search's recursion in a
/// debug build.
fn on_big_stack(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(body)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn trees_from_cleared_tables_are_pinned() {
    on_big_stack(|| {
        let (mut searcher, engine) = searcher();
        for (fen, nodes, best, score, _, _) in PINNED {
            searcher.new_game();
            assert_eq!(
                search(&mut searcher, &engine, fen),
                (nodes, best.to_string(), score),
                "{fen}"
            );
        }
    });
}

#[test]
fn trees_after_earlier_searches_are_pinned() {
    on_big_stack(|| {
        let (mut searcher, engine) = searcher();
        for (fen, _, _, _, nodes, best) in PINNED {
            let (n, b, _) = search(&mut searcher, &engine, fen);
            assert_eq!((n, b), (nodes, best.to_string()), "{fen}");
        }
    });
}

/// The clock starts when the `go` line is read, not when the search does: a
/// fixed time already spent on the way to the search is not spent again.
#[test]
fn the_clock_starts_at_the_go_stamp() {
    use std::time::{Duration, Instant};
    const MOVE_TIME: usize = 1_000;

    on_big_stack(|| {
        let (mut searcher, engine) = searcher();
        let mut spent = |before: Duration| {
            let board = Board::from_fen(PINNED[0].0).unwrap();
            let mut options = SearchOptions {
                board: board.clone(),
                engine: engine.clone(),
                ..SearchOptions::default()
            };
            options.limits.move_time = MOVE_TIME;
            let begun = Instant::now();
            options.limits.issued = begun.checked_sub(before);
            assert!(options.limits.issued.is_some());
            searcher.search(board, &options, false, || SearchEvent::None);
            begun.elapsed()
        };
        let whole = spent(Duration::ZERO);
        assert!(whole >= Duration::from_millis(950), "{whole:?}");
        let rest = spent(Duration::from_millis(750));
        assert!(rest < Duration::from_millis(700), "{rest:?}");
    });
}
