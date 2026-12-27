//! Search behaviour through the public API: root edge cases, `searchmoves`,
//! node limits, bound lines, quit and ponderhit, disabled tablebases.

mod common;

use common::args;
use rarog::Searcher;
use rarog::board::{Board, Move};
use rarog::search::DRAW_SPREAD;
use rarog::search::options::SearchOptions;
use rarog::search::{InfoReport, InfoSink, ScoreBound, SearchEvent, SearchExit};
use rarog::syzygy::Tablebases;
use rarog::tools::bench::BENCH_FENS;
use rarog::uci::go;
use std::sync::{Arc, Mutex};

#[test]
fn syzygy_disabled_path_leaves_tablebase_probes_unavailable() {
    let mut board = Board::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").expect("valid FEN");

    let searcher = Searcher::default();
    assert_eq!(searcher.tablebases().max_men(), 0);
    assert!(searcher.tablebases().probe_wdl(&mut board).is_none());
    assert_eq!(Tablebases::open("").max_men(), 0);
    assert!(Tablebases::open("").probe_wdl(&mut board).is_none());
}

#[test]
fn search_returns_null_move_for_stalemate() {
    let board = Board::from_fen("4k3/4P3/4K3/8/8/8/8/8 b - - 0 1").expect("valid FEN");
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(4);

    let result = searcher.search(board, &options, false, || SearchEvent::None);

    assert_eq!(result.bestmove, Move::NULL);
    assert_eq!(result.pondermove, Move::NULL);
    assert_eq!(result.depth, 0);
    assert_eq!(result.score, 0);
    assert_eq!(result.tb_hits, 0);
    assert_eq!(result.exit, SearchExit::Stop);
}

/// Material that cannot mate is a draw at every node below the root, so
/// neither the evaluation nor the correction moves the score.
#[test]
fn search_returns_legal_root_move_in_drawn_material_positions() {
    for fen in [
        "8/8/8/8/8/8/4K3/6k1 w - - 0 1",
        "7k/8/8/8/8/8/4KN2/8 w - - 0 1",
        "7k/8/8/8/8/8/4KB2/8 w - - 0 1",
        "8/4n3/4k3/8/8/4K3/4B3/8 w - - 0 1",
    ] {
        let board = Board::from_fen(fen).expect("valid draw FEN");
        let legal_moves = board.generate_legal_movelist();
        let mut searcher = Searcher::default();
        let mut options = SearchOptions::default();
        options.limits.depth = Some(6);

        let result = searcher.search(board, &options, false, || SearchEvent::None);

        assert!(result.score.abs() <= DRAW_SPREAD, "{fen}: {}", result.score);
        assert_ne!(result.bestmove, Move::NULL, "{fen}");
        assert!(
            legal_moves
                .iter()
                .any(|&legal_move| legal_move == result.bestmove),
            "{} must be legal for {fen}",
            result.bestmove
        );
    }
}

#[test]
fn search_returns_legal_move_in_root_fifty_move_claim_position() {
    let board =
        Board::from_fen("8/8/7k/8/1N6/1K6/4r3/8 w - - 100 1").expect("valid fifty-move claim FEN");
    let legal_moves = board.generate_legal_movelist();
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(1);

    let result = searcher.search(board, &options, false, || SearchEvent::None);

    assert_ne!(result.bestmove, Move::NULL);
    assert!(result.score.abs() <= DRAW_SPREAD, "{}", result.score);
    assert!(
        legal_moves
            .iter()
            .any(|&legal_move| legal_move == result.bestmove),
        "{} must be legal",
        result.bestmove
    );
}

#[test]
fn search_returns_legal_moves_from_little_blitzer_illegal_artifacts() {
    for fen in [
        "4k3/p5QR/1p2p3/6p1/8/PP1q4/8/2K5 b - - 4 0",
        "8/6R1/5P1k/8/2PB1KP1/r7/3r4/8 w - - 7 0",
    ] {
        let board = Board::from_fen(fen).expect("valid artifact FEN");
        let legal_moves = board.generate_legal_movelist();
        let mut searcher = Searcher::default();
        let mut options = SearchOptions::default();
        options.limits.depth = Some(4);

        let result = searcher.search(board, &options, false, || SearchEvent::None);

        assert_ne!(result.bestmove, Move::NULL, "{fen}");
        assert!(
            legal_moves
                .iter()
                .any(|&legal_move| legal_move == result.bestmove),
            "{} must be legal for {fen}",
            result.bestmove
        );
    }
}

#[test]
fn search_respects_searchmoves_root_filter() {
    let board = Board::default();
    let forced = board.parse_move("a2a3").expect("legal root move");
    let mut searcher = Searcher::default();
    let options = SearchOptions {
        limits: go::parse(&args(&["depth", "2", "searchmoves", "a2a3"])).limits,
        ..SearchOptions::default()
    };

    let result = searcher.search(board, &options, false, || SearchEvent::None);

    assert_eq!(result.bestmove, forced);
}

#[test]
fn search_uses_matching_searchmoves_when_some_requested_moves_are_illegal() {
    let board = Board::default();
    let forced = board.parse_move("a2a3").expect("legal root move");
    let mut searcher = Searcher::default();
    let options = SearchOptions {
        limits: go::parse(&args(&["depth", "2", "searchmoves", "a7a6", "a2a3"])).limits,
        ..SearchOptions::default()
    };

    let result = searcher.search(board, &options, false, || SearchEvent::None);

    assert_eq!(result.bestmove, forced);
}

#[test]
fn search_falls_back_when_searchmoves_match_no_root_move() {
    let board = Board::default();
    let mut searcher = Searcher::default();
    let options = SearchOptions {
        limits: go::parse(&args(&["depth", "1", "searchmoves", "a7a6"])).limits,
        ..SearchOptions::default()
    };

    let result = searcher.search(board, &options, false, || SearchEvent::None);

    assert_ne!(result.bestmove, Move::NULL);
    assert_eq!(result.depth, 1);
}

#[test]
fn search_respects_node_limit() {
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(99);
    options.limits.nodes = 512;

    let result = searcher.search(options.board.clone(), &options, false, || SearchEvent::None);

    assert_eq!(result.exit, SearchExit::Stop);
    assert!(result.nodes >= 512, "nodes: {}", result.nodes);
    assert!(result.nodes <= 2_048, "nodes: {}", result.nodes);
    assert!(result.depth < 99);
}

#[test]
fn threaded_search_uses_aggregate_node_limit() {
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(99);
    options.limits.nodes = 512;
    options.engine.threads = 8;

    let result = searcher.search(options.board.clone(), &options, false, || SearchEvent::None);

    assert_eq!(result.exit, SearchExit::Stop);
    assert!(result.nodes >= 512, "nodes: {}", result.nodes);
    assert!(
        result.nodes <= 2_048,
        "threaded node-limited search should not multiply the limit: {}",
        result.nodes
    );
    assert!(result.depth < 99);
}

#[test]
fn search_quit_event_exits_search() {
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(99);

    let mut polls = 0;
    let result = searcher.search(options.board.clone(), &options, false, || {
        polls += 1;
        SearchEvent::Quit
    });

    assert_eq!(result.exit, SearchExit::Quit);
    assert!(polls > 0);
    assert!(result.depth < 99);
}

#[test]
fn search_result_records_ponderhit_conversion() {
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(99);
    options.limits.nodes = 4_096;
    options.limits.ponder = true;

    let mut polls = 0;
    let result = searcher.search(options.board.clone(), &options, false, || {
        polls += 1;
        if polls == 1 {
            SearchEvent::PonderHit
        } else {
            SearchEvent::None
        }
    });

    assert_eq!(result.exit, SearchExit::Stop);
    assert!(result.ponderhit);
    assert!(polls > 0);
    assert!(result.nodes >= 4_096, "nodes: {}", result.nodes);
    assert!(result.depth < 99);
}

/// Each line's bound and first move, in the order printed.
struct LineRecorder(Arc<Mutex<Vec<(ScoreBound, Move)>>>);

impl InfoSink for LineRecorder {
    fn line(&self, _line: &str) {}
    fn report(&self, report: &InfoReport<'_>) {
        if let InfoReport::Iteration(record) = report {
            let first = *record.pv.first().expect("a line names a move");
            self.0
                .lock()
                .expect("the recorder's lock")
                .push((record.bound, first));
        }
    }
}

/// A window that fails prints no line before ten million nodes. A shorter
/// search shows a bound only as its last line, when the stop came inside an
/// iteration, and that line names the move played.
#[test]
fn a_short_search_shows_a_bound_only_on_the_line_of_the_move_played() {
    let mut stopped_on_a_bound = 0;
    for fen in BENCH_FENS.iter().step_by(2) {
        for (depth, nodes) in [(Some(9), 0), (None, 20_000), (None, 35_000)] {
            let lines = Arc::new(Mutex::new(Vec::new()));
            let mut searcher = Searcher::with_sink(Box::new(LineRecorder(Arc::clone(&lines))));
            let board = Board::from_fen(fen).expect("valid bench FEN");
            let mut options = SearchOptions::default();
            options.limits.depth = depth;
            options.limits.nodes = nodes;

            let result = searcher.search(board, &options, true, || SearchEvent::None);

            let lines = lines.lock().expect("the recorder's lock");
            let (last, earlier) = lines.split_last().expect("a search prints a line");
            assert!(
                earlier.iter().all(|&(bound, _)| bound == ScoreBound::Exact),
                "{fen}: a bound line before the last: {lines:?}"
            );
            assert_eq!(last.1, result.bestmove, "{fen}: {lines:?}");
            if last.0 != ScoreBound::Exact {
                assert!(depth.is_none(), "{fen}: a finished search ends on a bound");
                stopped_on_a_bound += 1;
            }
        }
    }
    assert!(stopped_on_a_bound > 0, "no search stopped on a bound");
}

/// The move a fresh searcher plays at `depth`.
fn played_at_depth(board: Board, depth: u32) -> String {
    let mut options = SearchOptions {
        board: board.clone(),
        ..SearchOptions::default()
    };
    options.limits.depth = Some(depth);
    Searcher::default()
        .search(board, &options, false, || SearchEvent::None)
        .bestmove
        .to_string()
}

#[test]
fn search_prefers_winning_hanging_queen() {
    let board = Board::from_fen("4k3/8/8/8/3q4/2N1B3/8/4K3 w - - 0 1").unwrap();

    assert_eq!(played_at_depth(board, 2), "e3d4");
}

#[test]
fn search_prefers_safer_interposition_from_sampled_loss_line() {
    let board =
        Board::from_fen("rnbqkbnr/ppp2ppp/8/1B1P4/4p3/5N2/PPPP1PPP/RNBQK2R b KQkq - 1 4").unwrap();

    assert_eq!(played_at_depth(board, 4), "c7c6");
}

#[test]
fn searcher_handles_thread_count_changes() {
    let board =
        Board::from_fen("rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2").unwrap();
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(4);

    options.board = board.clone();
    options.engine.threads = 4;
    let threaded = searcher.search(board.clone(), &options, false, || SearchEvent::None);

    options.board = board.clone();
    options.engine.threads = 1;
    let single = searcher.search(board, &options, false, || SearchEvent::None);

    assert_eq!(threaded.bestmove.to_string(), "d8h4");
    assert_eq!(single.bestmove.to_string(), "d8h4");
}
