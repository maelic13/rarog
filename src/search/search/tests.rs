use super::*;
use crate::board::Board;
use crate::search::iterate::weighted_average;
use crate::search::worker::reductions_table;

/// The same scaling in unsigned 64-bit arithmetic: the product wraps, the
/// division is unsigned, and 32 bits are kept.
#[expect(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "the unsigned arithmetic under test"
)]
fn unsigned_count_scaled(bonus: i32, n: u64) -> i32 {
    let product = (i64::from(bonus) as u64).wrapping_mul(n);
    (product / 256) as u32 as i32
}

#[test]
fn count_scaled_bonus_floors_as_the_unsigned_arithmetic_does() {
    for bonus in [-3000, -1379, -257, -256, -255, -1, 0, 1, 255, 1379, 3000] {
        for n in 0..=64 {
            assert_eq!(
                count_scaled_bonus(bonus, i64::try_from(n).unwrap()),
                unsigned_count_scaled(bonus, n),
                "bonus {bonus} n {n}"
            );
        }
    }
    // Truncation toward zero would give -1 here.
    assert_eq!(count_scaled_bonus(-300, 1), -2);
}

/// `(value * w + avg * (scale - w)) / scale` in unsigned 64-bit arithmetic.
#[expect(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "the unsigned arithmetic under test"
)]
fn unsigned_weighted(new: i64, old: i64, w: u64, scale: u64) -> i32 {
    let sum = (new as u64)
        .wrapping_mul(w)
        .wrapping_add((old as u64).wrapping_mul(scale - w));
    (sum / scale) as u32 as i32
}

#[test]
fn root_averages_floor_as_the_unsigned_arithmetic_does() {
    for new in [
        -32001_i64,
        -5000,
        -31,
        -1,
        0,
        1,
        77,
        32000,
        -1_024_064_001,
        1_000_000_000,
    ] {
        for old in [
            -32001_i64,
            -40,
            -1,
            0,
            3,
            600,
            -1_024_064_001,
            1_024_000_000,
        ] {
            for w in 12..=24 {
                assert_eq!(
                    weighted_average(new, old, i64::try_from(w).unwrap(), 32),
                    unsigned_weighted(new, old, w, 32),
                    "new {new} old {old} w {w}"
                );
            }
        }
    }
}

#[test]
fn the_reduction_table_is_its_formula() {
    // `3010 / 128.0 * ln(i)` truncated, for the first entries and the last,
    // computed independently.
    let table = reductions_table();
    assert_eq!(
        &table[..12],
        &[0, 0, 16, 25, 32, 37, 42, 45, 48, 51, 54, 56]
    );
    assert_eq!(table[255], 130);
    assert_eq!(table[100], 108);
}

#[test]
fn draw_values_lie_a_unit_either_side_of_zero_by_the_node_count() {
    use crate::search::worker::value_draw;
    assert_eq!(value_draw(0), -1);
    assert_eq!(value_draw(1), -1);
    assert_eq!(value_draw(2), 1);
    assert_eq!(value_draw(3), 1);
    assert_eq!(value_draw(4), -1);
}

#[test]
fn scaled_evaluation_truncates_and_clamps() {
    // Kings and one white pawn on its home rank: material 521, clock 0.
    let board = crate::board::Board::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap();
    let pos = Position::new(board);
    // 100 + 521 * 100 / 90649 = 100 (truncated); -100 likewise.
    assert_eq!(scale_evaluation(100, &pos), 100);
    assert_eq!(scale_evaluation(-100, &pos), -100);
    assert_eq!(scale_evaluation(31506, &pos), 31506);
    let board = crate::board::Board::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 95 80").unwrap();
    let pos = Position::new(board);
    // v -= v * 95 / 189: 1000 -> 1000 + 5 = 1005 -> 1005 - 505 = 500.
    assert_eq!(scale_evaluation(1000, &pos), 500);
}

/// The network's value enters where the classical one does: held to the
/// range, then scaled by `HceScale`, the material and the clock.
#[test]
fn the_search_scales_the_networks_value_as_any_other() {
    use crate::eval::network::{Network, WIDTH, fixtures};
    let mut tt = TranspositionTable::default();
    tt.resize(1, 1).expect("a small table");
    let shared = SharedHistories::new(1);
    let (tablebases, signals) = (Tablebases::empty(), Signals::default());
    let rows = fixtures::VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1);
    let rows: Vec<Vec<&str>> = rows.map(|row| row.split('\t').collect()).collect();
    for (column, fixture) in fixtures::fixtures().iter().enumerate() {
        let network = Network::read(&fixtures::widened(&fixture.file, WIDTH)).expect("a network");
        let mut worker = Worker::new(0, 0, 1, true, Some(network));
        let mut poll = || SearchEvent::None;
        let mut search = Search::new(
            &mut worker,
            &tt,
            &shared,
            &tablebases,
            &signals,
            &mut poll,
            None,
        );
        for row in &rows {
            let pos = Position::new(Board::from_fen(row[0]).expect("a valid FEN"));
            let value: i64 = row[4 + column].parse().expect("a value");
            let limit = i64::from(VALUE_TB_WIN_IN_MAX_PLY - 1);
            let value = value.clamp(-limit, limit);
            search.w.evaluator.start_line(pos.board());
            for hce_scale in [1024, 700] {
                search.w.hce_scale = hce_scale;
                let scaled = to_int(value * i64::from(hce_scale) / 1024);
                assert_eq!(
                    search.evaluate(&pos),
                    scale_evaluation(scaled, &pos),
                    "{} at {hce_scale}: {}",
                    fixture.name,
                    row[0]
                );
            }
        }
    }
}

/// Makes, null moves and unmakes at random through the search's own wrappers,
/// evaluating on the way, then `after` at some depth of that line, and back.
fn random_walk(after: impl FnOnce(&mut Search<'_>, &mut Position, usize)) {
    let mut worker = Worker::new(0, 0, 1, true, None);
    let mut tt = TranspositionTable::default();
    tt.resize(1, 1).expect("a small table");
    let shared = SharedHistories::new(1);
    let (tablebases, signals) = (Tablebases::empty(), Signals::default());
    let mut poll = || SearchEvent::None;
    let mut search = Search::new(
        &mut worker,
        &tt,
        &shared,
        &tablebases,
        &signals,
        &mut poll,
        None,
    );
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let mut pos = Position::new(Board::from_fen(fen).expect("a valid FEN"));
    search.w.evaluator.start_line(pos.board());

    let mut made: Vec<Move> = Vec::new();
    let back = |search: &mut Search<'_>, pos: &mut Position, m: Move| {
        if m == MOVE_NULL {
            pos.undo_null_move();
        } else {
            search.undo_move(pos, m);
        }
    };
    let mut state = 0x9E37_79B9_u32;
    let mut random = |bound: usize| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize % bound
    };
    let (mut nulls, mut evaluated) = (0, 0);
    for _ in 0..20_000 {
        let moves = pos.board().generate_legal_moves();
        let ss = STACK_OFFSET + made.len();
        search.st[ss].in_check = pos.checkers().any();
        if moves.is_empty() || made.len() == 200 || random(5) < 2 {
            if let Some(m) = made.pop() {
                back(&mut search, &mut pos, m);
            }
        } else if !search.st[ss].in_check && made.last() != Some(&MOVE_NULL) && random(6) == 0 {
            search.do_null_move(&mut pos, ss);
            made.push(MOVE_NULL);
            nulls += 1;
        } else {
            let m = moves[random(moves.len())];
            let capture = pos.capture_stage(m);
            search.do_move(&mut pos, m, capture, ss);
            made.push(m);
        }
        let pushed = made.iter().filter(|&&m| m != MOVE_NULL).count();
        assert_eq!(search.w.evaluator.line_depth(), pushed);
        if !pos.checkers().any() && random(4) == 0 {
            search.evaluate(&pos);
            evaluated += 1;
        }
    }
    assert!(nulls > 500 && evaluated > 1_000, "{nulls} {evaluated}");
    after(&mut search, &mut pos, STACK_OFFSET + made.len());
    while let Some(m) = made.pop() {
        back(&mut search, &mut pos, m);
    }
    assert_eq!(search.w.evaluator.line_depth(), 0);
    assert_eq!(pos.board().to_fen(), fen);
    search.evaluate(&pos);
}

#[test]
fn the_evaluators_line_follows_every_make_and_unmake_but_the_null_moves() {
    random_walk(|_, _, _| ());
}

/// The next make finds the entry of the move whose pop was left out.
#[test]
#[should_panic(expected = "was made from another position than the stack's top")]
fn a_pop_left_out_is_found_by_the_next_push() {
    random_walk(|search, pos, ss| {
        let m = pos.board().generate_legal_moves()[0];
        search.do_move(pos, m, pos.capture_stage(m), ss);
        pos.undo_move(m);
        search.do_move(pos, m, pos.capture_stage(m), ss);
    });
}

#[test]
#[should_panic(expected = "the stack's top is not the position")]
fn a_push_left_out_is_found_by_the_next_evaluation() {
    random_walk(|search, pos, _| {
        let m = pos.board().generate_legal_moves()[0];
        pos.do_move(m, |_| ());
        search.evaluate(pos);
    });
}
