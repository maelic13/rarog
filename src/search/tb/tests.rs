//! The ranking's arithmetic without tables. The tables' own answers are
//! tested by `tests/syzygy_fixture.rs` and `tests/multipv_syzygy.rs`, which
//! load the fixture in their own processes: the loaded tables are global.

use super::*;
use crate::board::Board;

fn root(fen: &str) -> (Position, Vec<RootMove>) {
    let pos = Position::new(Board::from_fen(fen).unwrap());
    let mut list = MoveList::new();
    pos.generate_all(&mut list);
    let moves = list.iter().map(|&m| RootMove::new(m)).collect();
    (pos, moves)
}

#[test]
fn without_tables_the_root_is_not_ranked_and_nothing_is_probed() {
    if syzygy::largest() != 0 {
        return;
    }
    let (mut pos, mut moves) = root("8/8/8/4k3/8/8/8/4KQ2 w - - 0 1");
    let options = TbOptions {
        use_rule50: true,
        probe_depth: 1,
        probe_limit: 7,
    };
    let config = rank_root_moves(&options, &mut pos, &mut moves, false, &|| false);
    assert!(!config.root_in_tb);
    assert_eq!(
        config.cardinality, 0,
        "SyzygyProbeLimit is held to the tables loaded"
    );
    assert_eq!(config.probe_depth, 0);
    assert!(config.use_rule50);
    assert!(moves.iter().all(|m| m.tb_rank == 0));
}

#[test]
fn no_root_moves_give_the_default_config() {
    let (mut pos, _) = root("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    let options = TbOptions {
        use_rule50: true,
        probe_depth: 1,
        probe_limit: 7,
    };
    let config = rank_root_moves(&options, &mut pos, &mut [], false, &|| false);
    assert_eq!(config.cardinality, 0);
    assert!(!config.root_in_tb);
    assert!(
        !config.use_rule50,
        "a root the tables do not hold leaves the rule at its default, off"
    );
}

#[test]
fn the_wdl_results_have_their_values() {
    assert_eq!(WDL_TO_VALUE[4], VALUE_TB);
    assert_eq!(WDL_TO_VALUE[0], -VALUE_TB);
    assert_eq!(WDL_TO_VALUE[1..4], [-2, 0, 2]);
    assert_eq!(wdl_score(Wdl::Loss), -2);
    assert_eq!(wdl_score(Wdl::BlessedLoss), -1);
    assert_eq!(wdl_score(Wdl::CursedWin), 1);
    assert_eq!(wdl_score(Wdl::Win), 2);
}

#[test]
fn options_carry_the_engines_syzygy_settings() {
    let options = TbOptions::of(&SyzygyOptions {
        path: String::new(),
        probe_depth: 5,
        probe_limit: 6,
        fifty_move_rule: false,
    });
    assert_eq!(
        options,
        TbOptions {
            use_rule50: false,
            probe_depth: 5,
            probe_limit: 6,
        }
    );
}
