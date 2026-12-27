use super::*;
use std::collections::BTreeSet;

/// Two kings that do not touch have 462 placements up to symmetry, and each
/// has its own number.
#[test]
fn every_pair_of_kings_has_its_own_number() {
    let mut numbers = Vec::new();
    for (place, &first) in TRIANGLE_SQUARES.iter().enumerate() {
        let first = usize::from(first);
        for (second, &number) in KING_PAIRS[place].iter().enumerate() {
            let apart =
                (first >> 3).abs_diff(second >> 3) > 1 || (first & 7).abs_diff(second & 7) > 1;
            let above = second >> 3 > second & 7;
            if apart && (off_diagonal(first) || !above) {
                numbers.push(u64::from(number));
            }
        }
    }
    numbers.sort_unstable();
    assert_eq!(numbers, (0..KING_PAIRS_COUNT).collect::<Vec<_>>());
}

/// Three men on different squares, in every placement the symmetry leaves.
#[test]
fn every_leading_triple_has_its_own_number() {
    let mut numbers = Vec::new();
    for a in TRIANGLE_SQUARES.map(usize::from) {
        for b in (0..64).filter(|&b| b != a) {
            for c in (0..64).filter(|&c| c != a && c != b) {
                let first_off = [a, b, c].into_iter().find(|&sq| off_diagonal(sq));
                if first_off.is_none_or(|sq| sq >> 3 < sq & 7) {
                    numbers.push(number_of_three([a, b, c]));
                }
            }
        }
    }
    numbers.sort_unstable();
    assert_eq!(numbers, (0..TRIPLES).collect::<Vec<_>>());
}

/// Every set of leading pawns whose first one stands on the left half has its
/// own number within the first one's file.
#[test]
fn every_set_of_leading_pawns_has_its_own_number() {
    let squares: BTreeSet<u8> = PAWN_ORDER[8..56].iter().copied().collect();
    assert_eq!(squares, (0..48).collect());
    for (pawns, totals) in LEADING_PAWNS.total.iter().enumerate().skip(1) {
        let mut seen = totals.map(|total| vec![false; total as usize]);
        // The sets of `pawns` bits below 48, in ascending order.
        let mut order = (1u64 << pawns) - 1;
        while order < 1 << 48 {
            let first = first_of(order);
            if first & 1 == 1 {
                let number = usize::try_from(number_of_pawns(order, pawns)).expect("a number");
                assert!(!std::mem::replace(
                    &mut seen[(47 - first) / 12][number],
                    true
                ));
            }
            let low = order.isolate_lowest_one();
            let carried = order + low;
            order = carried | ((order ^ carried) / low) >> 2;
        }
        assert!(seen.iter().flatten().all(|&seen| seen), "{pawns} pawns");
    }
}

#[test]
fn a_name_is_read_only_in_its_standard_form() {
    let men = Men::parse("KRPvKR").expect("a table's name");
    assert_eq!((men.count(), men.symmetric()), (5, false));
    let lead = |name| Men::parse(name).expect("a table's name").lead;
    let pawns = |color, count, others| Lead::Pawns {
        code: Piece::Pawn.code(color),
        count,
        others,
    };
    assert_eq!(lead("KRPvKR"), pawns(Color::White, 1, 0));
    assert_eq!(
        lead("KQvKP"),
        pawns(Color::Black, 1, 0),
        "only Black has any"
    );
    assert_eq!(lead("KPPvKP"), pawns(Color::Black, 1, 2), "the fewer lead");
    assert_eq!(lead("KPvKP"), pawns(Color::White, 1, 1));
    assert_eq!(lead("KRvKR"), Lead::Three);
    assert_eq!(lead("KNNvK"), Lead::Kings);
    assert_eq!(lead("KNNvKQ"), Lead::Three);
    for name in [
        "",
        "K",
        "KvK",
        "KRK",
        "KvKR",
        "KPvKQ",
        "KNBvK",
        "RKvK",
        "KRvR",
        "KKvK",
        "KXvK",
        "KQQQQQvKQ",
        "KRvKvK",
    ] {
        assert_eq!(Men::parse(name), None, "{name}");
    }
}
