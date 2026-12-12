use super::*;

fn ext(values: &[i32]) -> Vec<ExtMove> {
    values
        .iter()
        .enumerate()
        .map(|(i, &value)| ExtMove {
            mv: Move(u16::try_from(i + 1).unwrap()),
            value,
        })
        .collect()
}

fn order(moves: &[ExtMove]) -> Vec<(u16, i32)> {
    moves.iter().map(|e| (e.mv.0, e.value)).collect()
}

#[test]
fn full_sort_is_stable_and_descending() {
    let mut moves = ext(&[3, 7, 3, 9, 7, -1]);
    partial_insertion_sort(&mut moves, i32::MIN);
    assert_eq!(
        order(&moves),
        vec![(4, 9), (2, 7), (5, 7), (1, 3), (3, 3), (6, -1)]
    );
}

#[test]
fn partial_sort_permutes_the_tail_as_the_donor_does() {
    // Hand-traced from Stockfish's scalar loop: a sorted element's slot
    // receives the element at `sortedEnd`.
    let mut moves = ext(&[1, 10, 2, 20, 3]);
    partial_insertion_sort(&mut moves, 10);
    assert_eq!(
        order(&moves),
        vec![(4, 20), (2, 10), (3, 2), (1, 1), (5, 3)]
    );
}

#[test]
fn short_lists_are_left_alone() {
    let mut moves = ext(&[5]);
    partial_insertion_sort(&mut moves, 100);
    assert_eq!(order(&moves), vec![(1, 5)]);
}
