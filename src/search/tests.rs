//! The search's trees, pinned: node counts, best moves and scores
//! from Stockfish feb944e2 run as the oracle on Rarog's evaluation and keys,
//! with the draw by dead material that Rarog adds (`nodes_at_depth 9` and a
//! sequential run, Hash 16). A change that alters any one-thread tree fails
//! here.

use crate::board::Board;
use crate::search::options::{EngineOptions, HashRequest, SearchOptions};
use crate::search::{InfoReport, InfoSink, SearchEvent};

use super::driver::Searcher;

struct Silent;

impl InfoSink for Silent {
    fn line(&self, _line: &str) {}
    fn report(&self, _report: &InfoReport<'_>) {}
}

/// The position, the oracle's nodes, best move and score from cleared
/// tables, then its nodes and best move when the positions follow one
/// another after a single `ucinewgame`.
const PINNED: [(&str, u64, &str, i32, u64, &str); 9] = [
    (
        "rnbq1rk1/ppp2ppp/5n2/3p4/3Pp3/1Pb1P3/P1PN1PPP/1RBQKBNR w K - 0 1",
        10975,
        "h2h3",
        -245,
        10975,
        "h2h3",
    ),
    (
        "r1bq1rk1/pppn1pbp/3p1np1/8/3BP3/2N2N2/PPPQ1PPP/2KR1B1R w - - 1 2",
        12128,
        "e4e5",
        126,
        9329,
        "e4e5",
    ),
    (
        "r7/4kp1P/pR1Rb3/P5p1/2r1p1P1/1pP5/1P6/2KB4 b - - 2 26",
        9622,
        "c4a4",
        -190,
        3518,
        "c4c7",
    ),
    (
        "R7/3bkppp/8/p3PP2/8/5B2/3r2PP/6K1 w - - 11 33",
        18399,
        "a8a7",
        60,
        4370,
        "a8a7",
    ),
    (
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        18668,
        "d2d4",
        23,
        12695,
        "d2d4",
    ),
    (
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        15701,
        "e2a6",
        -106,
        17905,
        "e2a6",
    ),
    (
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        14239,
        "b4f4",
        67,
        10131,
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
    // Its exchanges reach dead material: 6,038 nodes without that draw.
    (
        "8/8/3kP3/5Kp1/8/6P1/6rp/7R w - - 1 60",
        5874,
        "f5g5",
        -29,
        5398,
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
    searcher.new_game();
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
fn trees_from_cleared_tables_are_the_oracles() {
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
fn trees_after_earlier_searches_are_the_oracles() {
    on_big_stack(|| {
        let (mut searcher, engine) = searcher();
        for (fen, _, _, _, nodes, best) in PINNED {
            let (n, b, _) = search(&mut searcher, &engine, fen);
            assert_eq!((n, b), (nodes, best.to_string()), "{fen}");
        }
    });
}
