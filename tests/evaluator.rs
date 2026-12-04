//! Evaluator behaviour visible through the public API: perspective, rule-50 damping, passers, drawish endgames, terminal results.

use rarog::board::{Board, Color, GameResult, PRODUCTION_SEE_VALUES, Piece};
use rarog::eval::Evaluator;
use rarog::score::MATE_SCORE;

#[test]
fn evaluator_scores_material_from_side_to_move_perspective() {
    let mut evaluator = Evaluator::default();
    let white_to_move = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1").expect("valid FEN");
    let black_to_move = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 b - - 0 1").expect("valid FEN");

    let queen = PRODUCTION_SEE_VALUES.as_array()[Piece::Queen as usize];
    assert!(evaluator.evaluate(&white_to_move) > queen - 100);
    assert!(evaluator.evaluate(&black_to_move) < -queen + 100);
}

/// The search stores the raw eval in a table keyed without the halfmove
/// clock, so the evaluator must not read the clock; the search applies the
/// rule-50 damping itself (`search/compact/mod.rs`).
#[test]
fn evaluator_raw_eval_does_not_depend_on_the_halfmove_clock() {
    let mut evaluator = Evaluator::default();
    let fresh = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1").expect("valid FEN");
    let stale = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 w - - 90 46").expect("valid FEN");

    assert_eq!(evaluator.evaluate(&stale), evaluator.evaluate(&fresh));
}

/// A fresh evaluator must already hold the engine's default lazy margin. A
/// mismatch makes the first search after process start clear the transposition
/// table on its clock, and makes `texel` fits, which never set the margin,
/// describe a function the engine does not play.
#[test]
fn fresh_evaluator_holds_the_default_lazy_margin() {
    let mut evaluator = Evaluator::default();
    let default = rarog::search::params::SearchParams::default().lazy_margin;

    assert!(
        !evaluator.set_lazy_margin(default),
        "the evaluator's seed differs from the LazyMargin default {default}"
    );
}

#[test]
fn evaluator_rewards_advanced_protected_passers_over_back_rank_pawns() {
    let mut evaluator = Evaluator::default();
    // Enemy king parked on the a-file so it is far from *both* pawn pairs — the
    // comparison isolates pawn advancement. (With the king on e8 it sits right
    // next to the advanced e6 pawn, and the eval correctly discounts the
    // under-pressure advanced pawns, which is the more accurate read.)
    let advanced_connected =
        Board::from_fen("k7/8/4P3/3P4/8/8/8/4K3 w - - 0 1").expect("valid FEN");
    let undeveloped = Board::from_fen("k7/8/8/8/8/3P4/4P3/4K3 w - - 0 1").expect("valid FEN");

    let a = evaluator.evaluate(&advanced_connected);
    let u = evaluator.evaluate(&undeveloped);
    assert!(a > u, "advanced={a} undeveloped={u}");
}

#[test]
fn evaluator_scales_known_drawish_minor_endgames() {
    let mut evaluator = Evaluator::default();
    let two_knights_vs_bare_king =
        Board::from_fen("7k/8/8/8/8/8/8/NN2K3 w - - 0 1").expect("valid FEN");

    assert_eq!(evaluator.evaluate(&two_knights_vs_bare_king), 0);
}

#[test]
fn evaluator_reports_terminal_results_with_distance_to_mate() {
    let evaluator = Evaluator::default();

    assert_eq!(
        evaluator.evaluate_result(GameResult::WhiteCheckmates, Color::White, 3),
        MATE_SCORE - 3
    );
    assert_eq!(
        evaluator.evaluate_result(GameResult::WhiteCheckmates, Color::Black, 3),
        -MATE_SCORE + 3
    );
    assert_eq!(
        evaluator.evaluate_result(GameResult::BlackCheckmates, Color::Black, 11),
        MATE_SCORE - 11
    );
    assert_eq!(
        evaluator.evaluate_result(GameResult::Draw, Color::White, 99),
        0
    );
}
