//! The `foreign-eval` hook (E.4.0.1): an installed evaluation replaces the
//! engine's own in the search. The search hands it no root score.
#![cfg(feature = "foreign-eval")]

use std::sync::Mutex;

use rarog::Searcher;
use rarog::board::Board;
use rarog::eval::{Evaluator, install_foreign_eval};
use rarog::search::SearchEvent;
use rarog::search::options::SearchOptions;

/// Every root value the installed evaluation was handed, in call order.
static ROOTS: Mutex<Vec<Option<i32>>> = Mutex::new(Vec::new());

const FOREIGN_VALUE: i32 = 37;

fn recording_eval(_board: &Board, root: Option<i32>) -> i32 {
    ROOTS
        .lock()
        .expect("the recorder is not poisoned")
        .push(root);
    FOREIGN_VALUE
}

fn search_roots(board: &Board) -> Vec<Option<i32>> {
    ROOTS.lock().expect("the recorder is not poisoned").clear();
    let mut searcher = Searcher::default();
    let mut options = SearchOptions::default();
    options.limits.depth = Some(5);
    searcher.search(board.clone(), &options, false, || SearchEvent::None);
    ROOTS.lock().expect("the recorder is not poisoned").clone()
}

#[test]
fn an_installed_evaluation_replaces_the_engine_s_in_the_search() {
    let board =
        Board::from_fen("r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4")
            .expect("a legal FEN");
    let native = Evaluator::default().evaluate(&board);
    assert_ne!(native, FOREIGN_VALUE, "the fixture must tell the two apart");
    assert!(install_foreign_eval(recording_eval));
    assert!(!install_foreign_eval(recording_eval), "installed once");
    assert_eq!(Evaluator::default().evaluate(&board), FOREIGN_VALUE);

    for search in 0..2 {
        let roots = search_roots(&board);
        assert!(!roots.is_empty(), "search {search} evaluated nothing");
        assert!(
            roots.iter().all(Option::is_none),
            "search {search} handed over a root score"
        );
    }
}
