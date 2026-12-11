use super::*;

#[test]
fn the_bands_have_the_donors_values() {
    assert_eq!(VALUE_MATE_IN_MAX_PLY, 31754);
    assert_eq!(VALUE_MATED_IN_MAX_PLY, -31754);
    assert_eq!(VALUE_TB, 31753);
    assert_eq!(VALUE_TB_WIN_IN_MAX_PLY, 31507);
    assert_eq!(VALUE_TB_LOSS_IN_MAX_PLY, -31507);
    assert!(is_win(VALUE_TB_WIN_IN_MAX_PLY) && !is_win(VALUE_TB_WIN_IN_MAX_PLY - 1));
    assert!(is_loss(VALUE_TB_LOSS_IN_MAX_PLY) && !is_loss(VALUE_TB_LOSS_IN_MAX_PLY + 1));
    assert!(is_mate(VALUE_MATE_IN_MAX_PLY) && !is_mate(VALUE_TB));
    assert!(is_mated(VALUE_MATED_IN_MAX_PLY) && !is_mated(-VALUE_TB));
    assert!(is_decisive(VALUE_TB) && is_mate_or_mated(mated_in(7)));
    assert!(!is_decisive(VALUE_ZERO) && is_valid(VALUE_INFINITE) && !is_valid(VALUE_NONE));
    assert_eq!(mate_in(5), 31995);
    assert_eq!(mated_in(4), -31996);
}

#[test]
fn bounds_pack_as_two_bits() {
    assert_eq!(Bound::Exact as u8, Bound::Upper as u8 | Bound::Lower as u8);
    for bits in 0..4 {
        assert_eq!(Bound::from_bits(bits) as u8, bits);
    }
    assert!(Bound::Exact.includes(Bound::Lower) && Bound::Exact.includes(Bound::Upper));
    assert!(Bound::Lower.includes(Bound::Lower) && !Bound::Lower.includes(Bound::Upper));
    assert!(!Bound::None.includes(Bound::Exact));
}

#[test]
fn piece_values_follow_the_donors_index() {
    assert_eq!(PIECE_VALUE[1], PAWN_VALUE);
    assert_eq!(PIECE_VALUE[8 + 5], QUEEN_VALUE);
    assert_eq!(PIECE_VALUE[6], VALUE_ZERO);
    assert_eq!(piece_value(Piece::Pawn), 208);
    assert_eq!(piece_value(Piece::Knight), 781);
    assert_eq!(piece_value(Piece::Bishop), 825);
    assert_eq!(piece_value(Piece::Rook), 1276);
    assert_eq!(piece_value(Piece::Queen), 2538);
    assert_eq!(piece_value(Piece::King), 0);
}

#[test]
fn value_to_tt_moves_only_decisive_values() {
    assert_eq!(value_to_tt(mate_in(5), 3), 31998);
    assert_eq!(value_to_tt(mated_in(4), 3), -31999);
    assert_eq!(value_to_tt(VALUE_TB - 10, 7), 31750);
    assert_eq!(value_to_tt(VALUE_TB_WIN_IN_MAX_PLY, 2), 31509);
    assert_eq!(value_to_tt(VALUE_TB_WIN_IN_MAX_PLY - 1, 2), 31506);
    assert_eq!(value_to_tt(-VALUE_TB + 10, 7), -31750);
    assert_eq!(value_to_tt(100, 10), 100);
    assert_eq!(value_to_tt(-100, 10), -100);
}

/// The expected values below are worked from the C++ function by hand:
/// `VALUE_MATE - v` (or `VALUE_TB - v`) against `100 - r50c`.
#[test]
fn value_from_tt_downgrades_what_the_fifty_move_rule_may_refute() {
    assert_eq!(value_from_tt(VALUE_NONE, 5, 0), VALUE_NONE);
    assert_eq!(value_from_tt(55, 5, 99), 55);
    assert_eq!(value_from_tt(-55, 5, 99), -55);

    // A mate two plies from the node: kept while two plies fit.
    assert_eq!(value_from_tt(31998, 3, 0), 31995);
    assert_eq!(value_from_tt(31998, 3, 98), 31995);
    assert_eq!(value_from_tt(31998, 3, 99), VALUE_TB_WIN_IN_MAX_PLY - 1);
    assert_eq!(value_from_tt(-31998, 3, 0), -31995);
    assert_eq!(value_from_tt(-31998, 3, 98), -31995);
    assert_eq!(value_from_tt(-31998, 3, 99), VALUE_TB_LOSS_IN_MAX_PLY + 1);

    // A tablebase win ten plies from the node.
    assert_eq!(value_from_tt(VALUE_TB - 10, 7, 0), 31736);
    assert_eq!(value_from_tt(VALUE_TB - 10, 7, 90), 31736);
    assert_eq!(value_from_tt(VALUE_TB - 10, 7, 91), 31506);
    assert_eq!(value_from_tt(-VALUE_TB + 10, 7, 90), -31736);
    assert_eq!(value_from_tt(-VALUE_TB + 10, 7, 91), -31506);

    // A mate further than a hundred plies never survives.
    assert_eq!(value_from_tt(VALUE_MATE_IN_MAX_PLY, 0, 0), 31506);
    assert_eq!(value_from_tt(VALUE_MATE - 100, 4, 0), 31896);
    assert_eq!(value_from_tt(VALUE_MATE - 101, 4, 0), 31506);
    // The tablebase band's far end.
    assert_eq!(value_from_tt(VALUE_TB_WIN_IN_MAX_PLY, 0, 0), 31506);
    assert_eq!(value_from_tt(VALUE_TB_LOSS_IN_MAX_PLY, 0, 0), -31506);
}

#[test]
fn a_near_value_round_trips_at_every_ply() {
    for ply in 0..40 {
        for distance in 0..60 {
            for v in [mate_in(ply + distance), mated_in(ply + distance)] {
                let stored = value_to_tt(v, ply);
                assert_eq!(value_from_tt(stored, ply, 0), v, "v {v} ply {ply}");
                assert_eq!(value_from_tt(stored, ply, 100 - distance), v);
            }
            let tb = VALUE_TB - ply - distance;
            assert_eq!(value_from_tt(value_to_tt(tb, ply), ply, 40), tb);
        }
    }
}
