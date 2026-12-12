use super::*;
use crate::search_next::types::{VALUE_TB_WIN_IN_MAX_PLY, mate_in, mated_in};
use crate::uci::info::format_score;

/// The shell's display of a search value at the starting material.
fn shown(v: Value, hce_scale: i32) -> String {
    format_score(shell_score(v, hce_scale), 78)
}

#[test]
fn mates_keep_their_distance_in_moves() {
    assert_eq!(shown(mate_in(1), 1024), "mate 1");
    assert_eq!(shown(mate_in(5), 1024), "mate 3");
    assert_eq!(shown(mated_in(4), 1024), "mate -2");
    // The search's mate band reaches six plies past the shell's; those
    // longest mates show as the shell's longest.
    assert_eq!(shown(mate_in(246), 1024), shown(mate_in(240), 1024));
    assert_eq!(shell_score(mate_in(246), 1024), MATE_BOUND);
}

#[test]
fn tablebase_results_show_as_stockfish_shows_them() {
    // Stockfish prints `cp 20000 - plies` for a win `plies` from the root.
    assert_eq!(shown(VALUE_TB, 1024), "cp 20000");
    assert_eq!(shown(VALUE_TB - 7, 1024), "cp 19993");
    assert_eq!(shown(-(VALUE_TB - 7), 1024), "cp -19993");
    // The band's floor, past the shell's, stays a decided result.
    let floor = shell_score(VALUE_TB_WIN_IN_MAX_PLY, 1024);
    assert_eq!(floor, TB_WIN_SCORE);
}

#[test]
fn ordinary_values_are_scaled_back_to_the_evaluations_units() {
    assert_eq!(shell_score(0, 1024), 0);
    assert_eq!(shell_score(150, 1024), 150);
    assert_eq!(shell_score(-150, 1024), -150);
    assert_eq!(
        shell_score(300, 2048),
        150,
        "the search doubled the evaluation"
    );
    assert_eq!(shell_score(150, 512), 300);
    // Never into the shell's decided band.
    assert_eq!(
        shell_score(VALUE_TB_WIN_IN_MAX_PLY - 1, 256),
        TB_WIN_SCORE - 1
    );
    assert_eq!(
        shell_score(-(VALUE_TB_WIN_IN_MAX_PLY - 1), 256),
        -(TB_WIN_SCORE - 1)
    );
}
