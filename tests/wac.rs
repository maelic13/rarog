//! A floor and a ceiling under the WAC suite's solved count.
//!
//! All 300 positions are searched on a fixed node budget. The band is wide, so
//! ordinary search changes stay inside it and a tactical bug does not. `wac
//! [depth]` lists the positions one by one.
//!
//! Not built with `texel`, whose evaluator bypasses the caches and the lazy
//! exit and so searches another tree.
#![cfg(not(feature = "texel"))]

use rarog::Searcher;
use rarog::board::Board;
use rarog::search::SearchEvent;
use rarog::search::options::SearchOptions;
use rarog::tools::wac::{move_matches_any, wac_positions};

/// Nodes a position: a budget, not a depth, so the count reads tactics per
/// unit of work, which a change of per-ply effort does not move by itself.
const TEST_NODES: u64 = 50_000;
/// The solved count and the band around it, about 8% below and 20% above. Below
/// the band a tactical bug is likely; above it the band is stale. A commit that
/// moves the count out of the band moves all three.
const CALIBRATED: usize = 196;
const FLOOR: usize = 180;
const CEILING: usize = 235;

#[test]
fn aspiration_terminates_on_sudden_mate_scores() {
    // WAC.005: depth 3 scores cp -78, depth 4 finds mate-in-3 — the shape
    // that would make a window widening loop fail high forever if the window
    // could never reach the mate score. The node cap exists only so a
    // regression fails the assert instead of hanging the test runner; the
    // aspiration window must terminate by construction on mate-magnitude
    // scores.
    let board = Board::from_fen("5k2/6pp/p1qN4/1p1p4/3P4/2PKP2Q/PP3r2/3R4 b - - 0 1").unwrap();
    let mut searcher = Searcher::default();
    let mut options = SearchOptions {
        board: board.clone(),
        ..SearchOptions::default()
    };
    options.limits.depth = Some(8);
    options.limits.nodes = 2_000_000;
    let result = searcher.search(board, &options, false, || SearchEvent::None);
    assert!(
        result.nodes < 500_000,
        "aspiration re-search explosion: {} nodes for a depth-8 mate-in-2 search",
        result.nodes
    );
    assert_eq!(
        result.bestmove.to_string(),
        "c6c4",
        "expected the WAC.005 mate Qc4+"
    );
}

#[test]
#[ignore = "long tier: 300-position tactics floor at fixed depth; run by name with --ignored in release"]
fn wac_solved_count_stays_in_its_band() {
    let positions = wac_positions();
    assert_eq!(positions.len(), 300);

    let mut searcher = Searcher::default();
    let mut solved = 0usize;
    for pos in &positions {
        let board = Board::from_fen(&pos.fen).expect("suite FENs are legal");
        searcher.new_game();
        let mut options = SearchOptions {
            board: board.clone(),
            ..SearchOptions::default()
        };
        options.limits.nodes = TEST_NODES;
        let result = searcher.search(board, &options, false, || SearchEvent::None);
        if move_matches_any(&options.board, result.bestmove, &pos.best_moves) {
            solved += 1;
        }
    }
    eprintln!("WAC solved {solved}/300 at {TEST_NODES} nodes");

    assert!(
        solved >= FLOOR,
        "WAC solved {solved}/300 at {TEST_NODES} nodes — below the floor {FLOOR}; \
         a tactical regression has likely landed"
    );
    assert!(
        solved <= CEILING,
        "WAC solved {solved}/300 at {TEST_NODES} nodes, above the band's ceiling {CEILING} \
         around {CALIBRATED}: recalibrate both bounds to the new count"
    );
}
