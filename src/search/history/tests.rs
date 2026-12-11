use super::*;

/// Each table's entries stay inside `±max` under any sequence of
/// clamped bonuses, and the update is gravity: repeated identical bonuses
/// converge on the bound without crossing it, and a saturated entry moves
/// less than an empty one.
#[test]
fn every_table_is_bounded_and_updates_by_gravity() {
    // The pawn table's largest limit a tuning option reaches is twice
    // its seed, 16,802, inside an `i16`.
    for max in [QUIET_MAX, NOISY_MAX, PAWN_MAX, 2 * PAWN_MAX, CONT_MAX] {
        let mut entry = 0i16;
        let mut previous = 0;
        for _ in 0..200 {
            apply_bonus(&mut entry, 3 * max, max);
            let value = i32::from(entry);
            assert!(value <= max && value >= previous, "max {max}: {value}");
            previous = value;
        }
        assert!(i32::from(entry) >= max - max / 64, "max {max} converges");
        for _ in 0..200 {
            apply_bonus(&mut entry, -3 * max, max);
            assert!(i32::from(entry) >= -max, "max {max}: {entry}");
        }
        let mut empty = 0i16;
        let mut high = i16::try_from(max * 3 / 4).expect("fits");
        apply_bonus(&mut empty, 1_000, max);
        let before = high;
        apply_bonus(&mut high, 1_000, max);
        assert!(high - before < empty, "saturated entry moves less");
    }
}

#[test]
fn tables_index_by_threat_and_colour() {
    let mut tables = HistoryTables::default();
    let mv = Move::from_uci("g1f3").expect("valid move");
    let threatened_to = Bitboard::from(Square::F3);
    tables.update_quiet(threatened_to, Color::White, mv, 500);
    assert_eq!(tables.quiet(threatened_to, Color::White, mv), 500);
    assert_eq!(tables.quiet(Bitboard::EMPTY, Color::White, mv), 0);
    assert_eq!(tables.quiet(threatened_to, Color::Black, mv), 0);

    tables.update_noisy(
        Bitboard::EMPTY,
        Color::Black,
        Piece::Queen,
        Square::D4,
        None,
        700,
    );
    assert_eq!(
        tables.noisy(
            Bitboard::EMPTY,
            Color::Black,
            Piece::Queen,
            Square::D4,
            None
        ),
        700
    );
    assert_eq!(
        tables.noisy(
            Bitboard::EMPTY,
            Color::Black,
            Piece::Queen,
            Square::D4,
            Some(Piece::Pawn)
        ),
        0
    );
    assert_eq!(
        tables.noisy(
            Bitboard::from(Square::D4),
            Color::Black,
            Piece::Queen,
            Square::D4,
            None
        ),
        0
    );

    let row = HistoryTables::pawn_row(0xDEAD_BEEF);
    tables.update_pawn(row, Color::White, Piece::Knight, Square::F3, -300);
    assert_eq!(
        tables.pawn(row, Color::White, Piece::Knight, Square::F3),
        -300
    );
    assert_eq!(tables.pawn(row, Color::Black, Piece::Knight, Square::F3), 0);

    let context = cont_context(true, false, Color::Black, Piece::Pawn, Square::E5);
    tables.update_cont(context, Color::White, Piece::Knight, Square::F3, 900);
    assert_eq!(
        tables.cont(context, Color::White, Piece::Knight, Square::F3),
        900
    );
    let other = cont_context(false, false, Color::Black, Piece::Pawn, Square::E5);
    assert_eq!(
        tables.cont(other, Color::White, Piece::Knight, Square::F3),
        0
    );

    tables.clear();
    assert_eq!(tables.quiet(threatened_to, Color::White, mv), 0);
    assert_eq!(
        tables.cont(context, Color::White, Piece::Knight, Square::F3),
        0
    );
}

/// The largest context plus the largest piece-to slot is the last entry.
#[test]
fn continuation_indexes_cover_the_table_exactly() {
    let last = cont_context(true, true, Color::Black, Piece::King, Square::H8)
        + piece_to(Color::Black, Piece::King, Square::H8);
    assert_eq!(last, CONT_SIZE - 1);
    assert_eq!(
        HistoryTables::pawn_row(u64::MAX) + piece_to(Color::Black, Piece::King, Square::H8),
        PAWN_HISTORY_SIZE * PIECE_TO_SIZE - 1
    );
}

#[test]
fn prepared_quiet_history_rows_match_flat_accessors() {
    let mut tables = HistoryTables::default();
    let pawn_first = HistoryTables::pawn_row(0);
    let pawn_last = HistoryTables::pawn_row(u64::MAX);
    let first = cont_context(false, false, Color::White, Piece::Pawn, Square::A1);
    let last = cont_context(true, true, Color::Black, Piece::King, Square::H8);
    assert_eq!(first, 0);
    let cases = [
        (Color::White, Piece::Pawn, Square::A1, 21),
        (Color::White, Piece::King, Square::H8, -43),
        (Color::Black, Piece::Pawn, Square::A1, 65),
        (Color::Black, Piece::King, Square::H8, -87),
    ];
    for &(color, piece, to, value) in &cases {
        tables.update_pawn(pawn_first, color, piece, to, value + 1);
        tables.update_pawn(pawn_last, color, piece, to, value);
        tables.update_cont(first, color, piece, to, value + 100);
        tables.update_cont(last, color, piece, to, value - 100);
    }

    for contexts in [[None; 4], [Some(first), None, Some(last), Some(first)]] {
        for &(color, piece, to, value) in &cases {
            for (pawn_row, expected_pawn) in [(pawn_first, value + 1), (pawn_last, value)] {
                let rows = tables.quiet_history_rows(pawn_row, contexts, color);
                let (prepared_pawn, prepared_cont) = rows.values(piece, to);
                assert_eq!(prepared_pawn, expected_pawn);
                assert_eq!(prepared_pawn, tables.pawn(pawn_row, color, piece, to));
                assert_eq!(
                    prepared_cont,
                    contexts.map(|row| row.map_or(0, |row| tables.cont(row, color, piece, to))),
                );
                assert_eq!(prepared_cont[1], 0);
                if contexts[0].is_some() {
                    assert_eq!(prepared_cont, [value + 100, 0, value - 100, value + 100]);
                }
            }
        }
    }
}
