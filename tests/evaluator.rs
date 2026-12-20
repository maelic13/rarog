//! Evaluator behaviour visible through the public API: perspective, passers,
//! drawish endgames, terminal results and the lazy margin.

use rarog::board::{Board, Color, GameResult};
use rarog::eval::Evaluator;
use rarog::score::MATE_SCORE;

#[test]
fn evaluator_scores_material_from_side_to_move_perspective() {
    let mut evaluator = Evaluator::default();
    let white_to_move = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1").expect("valid FEN");
    let black_to_move = Board::from_fen("4k3/8/8/8/8/8/8/Q3K3 b - - 0 1").expect("valid FEN");

    let queen = 900;
    assert!(evaluator.evaluate(&white_to_move) > queen - 100);
    assert!(evaluator.evaluate(&black_to_move) < -queen + 100);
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

/// A value kept under one lazy margin is not given out under another.
#[test]
fn changing_lazy_margin_invalidates_eval_cache() {
    const LOW_MARGIN: i32 = 200;
    const HIGH_MARGIN: i32 = 2_000;
    const FEN: &str = "5k2/5p1p/p3B1p1/Pp6/1P6/5P1P/4K1P1/8 b - - 0 1";

    let board = Board::from_fen(FEN).expect("valid lazy-eval regression FEN");

    let mut reused = Evaluator::default();
    assert!(reused.set_lazy_margin(LOW_MARGIN));
    let low_margin_score = reused.evaluate(&board);

    let mut cold = Evaluator::default();
    assert!(cold.set_lazy_margin(HIGH_MARGIN));
    let high_margin_score = cold.evaluate(&board);

    assert_ne!(
        low_margin_score, high_margin_score,
        "regression FEN must exercise different lazy-eval paths"
    );
    assert!(reused.set_lazy_margin(HIGH_MARGIN));
    assert_eq!(
        reused.evaluate(&board),
        high_margin_score,
        "eval cache retained a score from LazyMargin={LOW_MARGIN} at {FEN}"
    );
}
