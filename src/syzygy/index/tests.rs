use super::*;

use std::collections::{BTreeSet, HashMap};

use crate::board::CastlingRights;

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

// ---- The numbering against a plain one -----------------------------------

/// Xorshift: the same numbers on every system.
struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 >> 33).expect("31 bits") % bound
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, self.below(last + 1));
        }
    }
}

/// A header that the format allows for `men`: the codes in a file's order and
/// the places of the leading group and of the other side's pawns.
fn random_header(men: &Men, random: &mut Random) -> (Vec<u8>, [usize; 2]) {
    let mut kinds: Vec<Vec<u8>> = men
        .codes()
        .chunk_by(|a, b| a == b)
        .map(<[u8]>::to_vec)
        .collect();
    random.shuffle(&mut kinds);
    let mut others = 0;
    match men.lead {
        Lead::Pawns {
            code,
            others: count,
            ..
        } => {
            others = count;
            // The leading pawns, the other pawns, then the rest.
            kinds.sort_by_key(|kind| (kind[0] & 7 != 1, kind[0] != code));
        }
        Lead::Three => {
            kinds.sort_by_key(|kind| kind.len() != 1);
            random.shuffle(&mut kinds[3..]);
        }
        Lead::Kings => kinds.sort_by_key(|kind| kind[0] & 7 != 6),
    }
    let leading_kinds = match men.lead {
        Lead::Pawns { .. } => 1,
        Lead::Three => 3,
        Lead::Kings => 2,
    };
    let mut places: Vec<usize> = (0..=kinds.len() - leading_kinds).collect();
    random.shuffle(&mut places);
    let pawns_place = if others == 0 { 15 } else { places[1] };
    (kinds.concat(), [places[0], pawns_place])
}

fn choose(n: usize, k: usize) -> usize {
    (0..k).fold(1, |ways, i| ways * n.saturating_sub(i) / (i + 1))
}

/// The number of a set among all sets of its size, given its members' places.
fn number_of_set(places: impl IntoIterator<Item = usize>) -> usize {
    let mut places: Vec<usize> = places.into_iter().collect();
    places.sort_unstable();
    places
        .iter()
        .enumerate()
        .map(|(i, &place)| choose(place, i + 1))
        .sum()
}

/// The leading groups of tables without pawns, in the order they are numbered.
fn leading_placements(lead: Lead) -> Vec<Vec<usize>> {
    let below = |sq: usize| sq >> 3 < sq & 7;
    let on = |sq: usize| !off_diagonal(sq);
    let firsts = TRIANGLE_SQUARES.map(usize::from);
    let mut placements = Vec::new();
    if lead == Lead::Kings {
        for both_on in [false, true] {
            for a in firsts {
                for b in (0..64).filter(|&b| !on(a) || below(b) || on(b)) {
                    let apart = (a >> 3).abs_diff(b >> 3).max((a & 7).abs_diff(b & 7)) > 1;
                    if apart && (on(a) && on(b)) == both_on {
                        placements.push(vec![a, b]);
                    }
                }
            }
        }
        return placements;
    }
    // By how many of the first men stand on the diagonal; the next is below it.
    for on_diagonal in 0..=3 {
        for a in firsts.into_iter().filter(|&a| on(a) == (on_diagonal > 0)) {
            let fits = |sq, man: usize| match on_diagonal {
                n if man < n => on(sq),
                n if man == n => below(sq),
                _ => true,
            };
            for b in (0..64).filter(|&b| b != a && fits(b, 1)) {
                for c in (0..64).filter(|&c| c != a && c != b && fits(c, 2)) {
                    placements.push(vec![a, b, c]);
                }
            }
        }
    }
    placements
}

/// The leading pawn's file, the position's number and the table's size for men
/// on `squares`, in the header's order: the format's rules one square at a
/// time. `leading` numbers the leading groups of a table without pawns.
fn plain_number(
    men: &Men,
    codes: &[u8],
    order: [usize; 2],
    squares: &[usize],
    leading: &HashMap<Vec<usize>, usize>,
) -> (usize, u64, u64) {
    let turned = |symmetry: usize| -> Vec<usize> {
        let turn = |&sq: &usize| {
            let sq = sq ^ ((symmetry & 1) * 7) ^ ((symmetry >> 1 & 1) * 56);
            if symmetry & 4 == 0 {
                sq
            } else {
                sq >> 3 | (sq & 7) << 3
            }
        };
        squares.iter().map(turn).collect()
    };
    let mut file = 0;
    let mut other_pawns = false;
    let (lead_len, squares, lead, lead_size) = if let Lead::Pawns { count, others, .. } = men.lead {
        other_pawns = others != 0;
        let from_edge = |sq: usize| (sq & 7).min(7 - (sq & 7));
        let place =
            |sq: usize| 47 - 12 * from_edge(sq) - 2 * ((sq >> 3) - 1) - usize::from(sq & 7 > 3);
        let first = |squares: &[usize]| {
            *squares[..count]
                .iter()
                .max_by_key(|&&sq| place(sq))
                .expect("a pawn")
        };
        let squares = [0, 1]
            .map(turned)
            .into_iter()
            .find(|squares| first(squares) & 7 < 4);
        let squares = squares.expect("one side of the board");
        let first = first(&squares);
        file = first & 7;
        let sets_led_from = |rank: usize| choose(place(8 * rank + file), count - 1);
        let behind = squares[..count].iter().copied().filter(|&sq| sq != first);
        let lead =
            (1..first >> 3).map(sets_led_from).sum::<usize>() + number_of_set(behind.map(place));
        (count, squares, lead, (1..7).map(sets_led_from).sum())
    } else {
        let count = if men.lead == Lead::Three { 3 } else { 2 };
        let found = (0..8).find_map(|symmetry| {
            let squares = turned(symmetry);
            leading
                .get(&squares[..count])
                .map(|&number| (squares, number))
        });
        let (squares, number) = found.expect("a symmetry that brings the leaders in place");
        (count, squares, number, leading.len())
    };

    let kinds = codes[lead_len..].chunk_by(|a, b| a == b).count();
    let mut digits = vec![(order[0], lead, lead_size)];
    let mut places =
        (0..=kinds).filter(|&place| place != order[0] && !(other_pawns && place == order[1]));
    let mut start = lead_len;
    for (group, kind) in codes[lead_len..].chunk_by(|a, b| a == b).enumerate() {
        let pawns = other_pawns && group == 0;
        let board = if pawns { 8..56 } else { 0..64 };
        let free: Vec<usize> = board.filter(|sq| !squares[..start].contains(sq)).collect();
        let men = &squares[start..start + kind.len()];
        let digit = number_of_set(
            men.iter()
                .map(|sq| free.iter().position(|f| f == sq).expect("free")),
        );
        let place = if pawns {
            order[1]
        } else {
            places.next().expect("a place")
        };
        digits.push((place, digit, choose(free.len(), kind.len())));
        start += kind.len();
    }
    digits.sort_unstable();
    let (mut number, mut size) = (0, 1);
    for (_, digit, ways) in digits {
        number += digit as u64 * size;
        size *= ways as u64;
    }
    (file, number, size)
}

/// Tables of six and seven men number their positions as the format's rules
/// do, whatever order a header puts the men in: more leading pawns, pawns on
/// both sides and men of one kind than any committed table has.
#[test]
fn large_tables_are_numbered_by_the_rules() {
    let numbered = |lead| -> HashMap<Vec<usize>, usize> {
        let placements = leading_placements(lead).into_iter().enumerate();
        placements
            .map(|(number, squares)| (squares, number))
            .collect()
    };
    let (triples, kings) = (numbered(Lead::Three), numbered(Lead::Kings));
    assert_eq!(
        (triples.len() as u64, kings.len() as u64),
        (TRIPLES, KING_PAIRS_COUNT)
    );
    let mut random = Random(0x2545_F491_4F6C_DD1D);
    for name in [
        "KRPvKR", "KPPPvK", "KPPvKP", "KPPPvKP", "KPPPPvK", "KRPPvKPP", "KPPPvKPP", "KPPPPPvK",
        "KPPPPvKP", "KRPPvKRP", "KQQQQQvK", "KNNNvKNN", "KBBNNvK", "KNNNNvKQ", "KQRBNvK",
        "KRRvKRR", "KRBNvKQN",
    ] {
        let Some(men) = Men::parse(name) else {
            panic!("{name} names no table");
        };
        let leading = if men.lead == Lead::Kings {
            &kings
        } else {
            &triples
        };
        for _ in 0..8 {
            let (codes, order) = random_header(&men, &mut random);
            let parts = [0, 1, 2, 3].map(|file| Numbering::new(&men, &codes, order, file));
            let mut compared = 0;
            while compared < 40 {
                let mut squares: Vec<usize> = Vec::new();
                let mut placed = [Bitboard::EMPTY; 12];
                for &code in &codes {
                    let board = if code & 7 == 1 {
                        8 + random.below(48)
                    } else {
                        random.below(64)
                    };
                    squares.push(board);
                    placed[usize::from(code >> 3) * 6 + usize::from(code & 7) - 1].0 |= 1 << board;
                }
                if placed.iter().fold(0, |men, set| men + set.count() as usize) != codes.len() {
                    continue;
                }
                // The same position with the colours exchanged.
                let mut exchanged = placed.map(|set| Bitboard(set.0.swap_bytes()));
                exchanged.rotate_left(6);
                let none = CastlingRights::default();
                let boards = [
                    Board::from_placement(placed, Color::White, none, 0),
                    Board::from_placement(exchanged, Color::Black, none, 0),
                ];
                let [Ok(board), Ok(exchanged)] = boards else {
                    continue;
                };
                compared += 1;
                let (file, number, size) = plain_number(&men, &codes, order, &squares, leading);
                let part = parts[file].as_ref().expect("a valid header");
                assert_eq!(part.size, size, "{name} {codes:?} {order:?}");
                for (board, flipped) in [(&board, false), (&exchanged, true)] {
                    let view = View { board, flipped };
                    let pawns = match men.lead {
                        Lead::Pawns { code, .. } => Some(PawnLead::of(view, code)),
                        _ => None,
                    };
                    assert_eq!(pawns.map_or(0, |pawns| pawns.file), file);
                    let fen = board.to_fen();
                    assert_eq!(
                        part.number(view, pawns.as_ref()),
                        number,
                        "{fen} {codes:?} {order:?}"
                    );
                }
            }
        }
    }
}
