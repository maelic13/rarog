use super::*;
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
    // `2872 / 128.0 * ln(i)` truncated, for the first entries and the last,
    // computed independently.
    let table = reductions_table();
    assert_eq!(
        &table[..12],
        &[0, 0, 15, 24, 31, 36, 40, 43, 46, 49, 51, 53]
    );
    assert_eq!(table[255], 124);
    assert_eq!(table[100], 103);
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
