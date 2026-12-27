//! The ranking's arithmetic without tables. What the search makes of the
//! tables' answers is tested by `tests/syzygy_fixture.rs` and
//! `tests/multipv_syzygy.rs`.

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
    let (mut pos, mut moves) = root("8/8/8/4k3/8/8/8/4KQ2 w - - 0 1");
    let options = TbOptions {
        use_rule50: true,
        probe_depth: 1,
        probe_limit: 7,
    };
    let config = rank_root_moves(
        &options,
        &Tablebases::empty(),
        &mut pos,
        &mut moves,
        false,
        &|| false,
    );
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
    let config = rank_root_moves(
        &options,
        &Tablebases::empty(),
        &mut pos,
        &mut [],
        false,
        &|| false,
    );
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
fn a_walk_starts_only_with_ten_overheads_on_the_own_clock() {
    let limits = |white: i64, ponder: bool| LimitsType {
        time: [white, 5000],
        start_time: 1000,
        ponder_mode: ponder,
        ..LimitsType::default()
    };
    let allowed = |l: &LimitsType, us, now| clock_allows_walk(l, us, 10, now);
    // 100 ms left is enough, 99 is not, and time spent counts.
    assert!(allowed(&limits(100, false), Color::White, 1000));
    assert!(!allowed(&limits(99, false), Color::White, 1000));
    assert!(allowed(&limits(160, false), Color::White, 1060));
    assert!(!allowed(&limits(160, false), Color::White, 1061));
    // The other side's clock does not count, nor the time spent pondering.
    assert!(allowed(&limits(20, false), Color::Black, 1000));
    assert!(allowed(&limits(100, true), Color::White, 9000));
    // No clock, and nodes as time, set no bound.
    assert!(allowed(&LimitsType::default(), Color::White, 9000));
    let nodes = LimitsType {
        npmsec: 600,
        ..limits(20, false)
    };
    assert!(allowed(&nodes, Color::White, 9000));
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

/// The ranking asks after each move whether to go on, before it reads what the
/// next one needs: a read from disk is what takes the time. Here the second
/// move needs a table that is damaged, which shows whether it was opened.
#[test]
fn the_ranking_stops_between_two_moves() {
    let committed = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/syzygy");
    let folder = std::env::temp_dir().join(format!("rarog-ranking-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["KRvKR.rtbw", "KRvKR.rtbz"] {
        std::fs::copy(format!("{committed}/{name}"), folder.join(name)).unwrap();
    }
    std::fs::write(folder.join("KRvK.rtbw"), [0; 80]).unwrap();
    let tables = Tablebases::open(folder.to_str().unwrap());

    let options = TbOptions {
        use_rule50: true,
        probe_depth: 1,
        probe_limit: 7,
    };
    let (mut pos, moves) = root("r3k3/8/8/8/8/8/8/R3K3 w - - 0 1");
    let mut two = ["a1b1", "a1a8"].map(|name| {
        let m = moves.iter().find(|m| m.pv[0].to_string() == name);
        RootMove::new(m.unwrap().pv[0])
    });
    let asked = std::cell::Cell::new(0);
    let out_of_time = || {
        asked.set(asked.get() + 1);
        true
    };
    let config = rank_root_moves(&options, &tables, &mut pos, &mut two, false, &out_of_time);
    assert!(!config.root_in_tb);
    // Once after the first move, and once before a ranking by results.
    assert_eq!(asked.get(), 2);
    assert_eq!(tables.take_damaged(), Vec::<String>::new());

    let config = rank_root_moves(&options, &tables, &mut pos, &mut two, false, &|| false);
    assert!(!config.root_in_tb, "the second move has no answer");
    assert_eq!(tables.take_damaged().len(), 1);
    assert_eq!(pos.board().to_fen(), "r3k3/8/8/8/8/8/8/R3K3 w - - 0 1");
    let _ = std::fs::remove_dir_all(&folder);
}
