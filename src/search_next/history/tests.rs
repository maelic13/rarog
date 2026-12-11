use std::mem::size_of;

use super::*;
use crate::search_next::params::P;

/// `(limit, value, bonus, expected)`, each expected value worked by hand from
/// the C++ `val + c - val * |c| / D` with `c = clamp(bonus, -D, D)` and
/// truncating division.
const GRAVITY_CASES: [(i32, i32, i32, i32); 14] = [
    (7183, 0, 1000, 1000),
    (7183, 1000, 1000, 1861),
    (7183, 1861, -500, 1232),
    // -616000 / 7183 truncates to -85; a floor would give -86 and -1646.
    (7183, -1232, -500, -1647),
    (7183, 7000, 100_000, 7183),
    (7183, 7183, 7183, 7183),
    (7183, -7183, -50_000, -7183),
    (7183, 7183, -7183, -7183),
    (7183, 3000, -20_000, -7183),
    (1024, -5, 300, 296),
    (1024, 7, -3, 4),
    // -21 / 1024 truncates to 0; a floor would give -1 and -9.
    (1024, -7, -3, -10),
    (30000, -553, 2000, 1483),
    (8192, -40, -9000, -8192),
];

#[test]
fn gravity_matches_the_cpp_formula() {
    for (limit, value, bonus, expected) in GRAVITY_CASES {
        let got = match limit {
            7183 => {
                let mut entry = StatsEntry::<7183>::new(value);
                entry.update(bonus);
                let shared = AtomicStatsEntry::<7183>::new(value);
                shared.update(bonus);
                assert_eq!(shared.get(), entry.get());
                entry.get()
            }
            1024 => {
                let mut entry = StatsEntry::<1024>::new(value);
                entry.update(bonus);
                entry.get()
            }
            30000 => {
                let shared = AtomicStatsEntry::<30000>::new(value);
                shared.update(bonus);
                shared.get()
            }
            _ => {
                let mut entry = StatsEntry::<8192>::new(value);
                entry.update(bonus);
                entry.get()
            }
        };
        assert_eq!(got, expected, "D {limit}, value {value}, bonus {bonus}");
    }
}

/// Repeated bonuses of either sign never leave `[-D, D]`.
#[test]
fn gravity_never_leaves_its_limit() {
    let mut entry = CaptureHistoryEntry::new(0);
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    for _ in 0..100_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let bonus = i32::from(seed.to_le_bytes()[0]) * 300 - 38_000;
        entry.update(bonus);
        assert!(entry.get().abs() <= CAPTURE_HISTORY_LIMIT);
    }
}

#[test]
fn tables_have_the_donors_dimensions() {
    assert_eq!(size_of::<ButterflyHistory>(), 2 * 65536 * 2);
    assert_eq!(size_of::<LowPlyHistory>(), 5 * 65536 * 2);
    assert_eq!(size_of::<CapturePieceToHistory>(), 16 * 64 * 2 * 8 * 2);
    assert_eq!(size_of::<PieceToHistory>(), 16 * 64 * 2);
    assert_eq!(size_of::<ContinuationHistory>(), 16 * 64 * 16 * 64 * 2);
    assert_eq!(size_of::<PawnHistoryEntry>(), 16 * 64 * 2);
    assert_eq!(
        size_of::<ContinuationCorrectionHistory>(),
        16 * 64 * 16 * 64 * 2
    );
    assert_eq!(size_of::<CorrectionBundle>(), 10);
    assert_eq!(size_of::<TTMoveHistory>(), 2);
    assert_eq!(CORRHIST_BASE_SIZE, 131_072);

    for threads in [1, 4] {
        let shared = SharedHistories::new(threads);
        assert_eq!(shared.get_size(), threads * 131_072);
        assert_eq!(shared.correction_history.get_size(), threads * 131_072);
        assert_eq!(shared.pawn_history.get_size(), threads * 8192);
    }
}

#[test]
fn the_pool_rounds_its_threads_as_the_donor_does() {
    assert_eq!(0_usize.next_power_of_two(), 1);
    assert_eq!(1_usize.next_power_of_two(), 1);
    assert_eq!(3_usize.next_power_of_two(), 4);
    assert_eq!(8_usize.next_power_of_two(), 8);
}

#[test]
#[should_panic(expected = "is_power_of_two")]
fn shared_histories_refuse_a_count_not_a_power_of_two() {
    let _ = SharedHistories::new(3);
}

#[test]
fn keys_select_the_donors_entries() {
    let shared = SharedHistories::new(2);
    let key = 0xDEAD_BEEF_0123_4567_u64;
    let pawn_mask = 2 * 8192 - 1;
    let corr_mask = 2 * 131_072 - 1;
    let pawn_index = crate::infra::index(key >> 1) & pawn_mask;
    let corr_index = crate::infra::index(key) & corr_mask;
    assert_eq!(pawn_index, 0x22B3);
    assert_eq!(corr_index, 0x3_4567);
    let pawn = &shared.pawn_history[pawn_index];
    let correction = &shared.correction_history[corr_index];
    assert!(std::ptr::eq(shared.pawn_entry(key), pawn));
    assert!(std::ptr::eq(shared.pawn_correction_entry(key), correction));
    assert!(std::ptr::eq(
        shared.minor_piece_correction_entry(key),
        correction
    ));
    assert!(std::ptr::eq(
        shared.nonpawn_correction_entry(key),
        correction
    ));
    // The pawn history ignores the side-to-move bit; the correction history
    // does not.
    assert!(std::ptr::eq(
        shared.pawn_entry(key),
        shared.pawn_entry(key ^ 1)
    ));
    assert!(!std::ptr::eq(
        shared.pawn_correction_entry(key),
        shared.pawn_correction_entry(key ^ 1)
    ));
}

#[test]
fn the_continuation_tables_are_distinct_and_indexed_in_order() {
    let block = ContinuationHistoryBlock::new();
    block.table(1, 0)[3][17][9][40].set(123);
    assert_eq!(block.table(1, 0)[3][17][9][40].get(), 123);
    for (in_check, capture) in [(0, 0), (0, 1), (1, 1)] {
        assert_eq!(block.table(in_check, capture)[3][17][9][40].get(), 0);
    }
    block.fill(P.continuation_history_fill());
    for (in_check, capture) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let table = block.table(in_check, capture);
        assert_eq!(table[0][0][0][0].get(), -553);
        assert_eq!(table[15][63][15][63].get(), -553);
    }
    assert_eq!(StatsType::Captures as usize, 1);
}

#[test]
fn clear_range_splits_the_table_as_the_donor_does() {
    let shared = SharedHistories::new(1);
    let size = shared.correction_history.get_size();
    for thread in 0..3 {
        shared.correction_history.clear_range(
            -10 * (thread + 1),
            crate::infra::to_usize(thread),
            3,
        );
    }
    // Thread t fills [t * size / 3, (t + 1) * size / 3).
    let boundaries = [
        (0, -10),
        (43_689, -10),
        (43_690, -20),
        (87_380, -20),
        (87_381, -30),
    ];
    for (index, value) in boundaries {
        let bundle = &shared.correction_history[index];
        assert_eq!(bundle.pawn[0].get(), value, "index {index}");
        assert_eq!(bundle.pawn[1].get(), value);
        assert_eq!(bundle.minor.get(), value);
        assert_eq!(bundle.non_pawn_white.get(), value);
        assert_eq!(bundle.non_pawn_black.get(), value);
    }
    assert_eq!(shared.correction_history[size - 1].minor.get(), -30);

    shared.pawn_history.clear_range(P.pawn_history_fill(), 0, 1);
    assert_eq!(shared.pawn_history[0][1][2].get(), -1292);
    assert_eq!(shared.pawn_history[8191][15][63].get(), -1292);
}

#[test]
fn thread_owned_tables_fill_with_the_donors_values() {
    let mut main: Box<ButterflyHistory> = zeroed_table();
    main.fill(P.main_history_fill());
    assert_eq!(main[0][0].get(), -5);
    assert_eq!(main[1][65535].get(), -5);

    let mut low_ply: Box<LowPlyHistory> = zeroed_table();
    low_ply.fill(P.low_ply_history_fill());
    assert_eq!(low_ply[4][65535].get(), 105);

    let mut capture: Box<CapturePieceToHistory> = zeroed_table();
    capture.fill(P.capture_history_fill());
    assert_eq!(capture[15][63][1][7].get(), -731);

    let mut continuation_correction: Box<ContinuationCorrectionHistory> = zeroed_table();
    continuation_correction.fill(P.continuation_correction_history_fill());
    assert_eq!(continuation_correction[0][0][0][0].get(), 5);
    assert_eq!(continuation_correction[15][63][15][63].get(), 5);

    let mut tt_move = TTMoveHistory::new(0);
    tt_move.fill(P.tt_move_history_fill());
    assert_eq!(tt_move.get(), -40);

    let correction = SharedHistories::new(1);
    correction
        .correction_history
        .clear_range(P.correction_history_fill(), 0, 1);
    assert_eq!(correction.correction_history[77].non_pawn_black.get(), -5);
}
