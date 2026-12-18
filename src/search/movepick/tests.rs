use super::*;

fn ext(values: &[i32]) -> Vec<ScoredMove> {
    values
        .iter()
        .enumerate()
        .map(|(i, &score)| {
            let number = u16::try_from(i + 1).unwrap();
            ScoredMove::new(Move(number), score, number)
        })
        .collect()
}

fn order(moves: &[ScoredMove]) -> Vec<(u16, i32)> {
    moves.iter().map(|e| (e.mv().0, e.score())).collect()
}

#[test]
fn full_sort_is_stable_and_descending() {
    let mut moves = ext(&[3, 7, 3, 9, 7, -1]);
    partial_sort(&mut moves, i32::MIN);
    assert_eq!(
        order(&moves),
        vec![(4, 9), (2, 7), (5, 7), (1, 3), (3, 3), (6, -1)]
    );
}

#[test]
fn partial_sort_permutes_the_tail() {
    // Traced by hand: a sorted element's slot receives the element at `sortedEnd`.
    let mut moves = ext(&[1, 10, 2, 20, 3]);
    partial_sort(&mut moves, 10);
    assert_eq!(
        order(&moves),
        vec![(4, 20), (2, 10), (3, 2), (1, 1), (5, 3)]
    );
}

#[test]
fn short_lists_are_left_alone() {
    let mut moves = ext(&[5]);
    partial_sort(&mut moves, 100);
    assert_eq!(order(&moves), vec![(1, 5)]);
}

#[test]
fn a_scored_move_gives_back_both_halves() {
    for score in [i32::MIN, -1, 0, 1, i32::MAX] {
        for raw in [0, 1, 0x7FFF, 0x8000, u16::MAX] {
            let scored = ScoredMove::new(Move(raw), score, raw);
            assert_eq!((scored.mv().0, scored.score()), (raw, score));
        }
    }
}

/// The sort as the order is defined: an insertion sort of the moves of at
/// least the limit, each of whose slots takes the first move left behind.
fn reference(moves: &mut [(i32, u16)], limit: i32) {
    let mut sorted_end = 0;
    for p in 0..moves.len() {
        let mv = moves[p];
        if mv.0 >= limit {
            moves[p] = moves[sorted_end];
            let mut q = sorted_end;
            sorted_end += 1;
            while q != 0 && moves[q - 1].0 < mv.0 {
                moves[q] = moves[q - 1];
                q -= 1;
            }
            moves[q] = mv;
        }
    }
}

#[test]
fn every_length_sorts_as_the_insertion_sort_does() {
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for len in 0..=100 {
        for spread in [1, 3, 1_000, i32::MAX] {
            let scores: Vec<i32> = (0..len)
                .map(|_| {
                    i32::from_ne_bytes(random().to_ne_bytes()[..4].try_into().unwrap()) % spread
                })
                .collect();
            for limit in [i32::MIN, -spread / 2, 0, spread / 2, i32::MAX] {
                let mut moves = ext(&scores);
                partial_sort(&mut moves, limit);
                let mut expected: Vec<(i32, u16)> = scores.iter().copied().zip(1..).collect();
                reference(&mut expected, limit);
                let got: Vec<(i32, u16)> = moves.iter().map(|m| (m.score(), m.mv().0)).collect();
                assert_eq!(got, expected, "{len} moves, limit {limit}");
            }
        }
    }
}
