//! Allocation guard for the board's own operations.
//!
//! Inputs are built before the counter is armed.  If a hot board primitive
//! regresses to heap allocation, this test fails instead of letting a timing
//! benchmark mistake allocator throughput for board throughput.

use std::hint::black_box;

use rarog::board::{Board, MoveList};

#[path = "common/counting.rs"]
mod counting;

#[global_allocator]
static ALLOCATOR: counting::CountingAllocator = counting::CountingAllocator;

fn allocations_during(work: impl FnOnce()) -> u64 {
    let before = counting::allocations();
    work();
    counting::allocations() - before
}

fn corpus() -> Vec<Board> {
    include_str!("data/board-v2.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<_> = line.split('|').collect();
            Board::from_fen(fields[2]).expect("board-v2 profile must contain valid FENs")
        })
        .collect()
}

#[test]
fn the_boards_operations_do_not_allocate() {
    let mut boards = corpus();
    let mut work = || {
        for board in &mut boards {
            let moves = board.generate_legal_movelist();
            let mut stages = MoveList::new();
            if board.is_in_check() {
                board.generate_evasions(&mut stages);
            } else {
                board.generate_captures(&mut stages);
                board.generate_quiets(&mut stages);
            }
            black_box(&stages);
            for &mv in &moves {
                black_box(board.see_ge(mv, 0));
                black_box(board.gives_check(mv));
                black_box(board.is_legal(mv));
                board.make_move(mv);
                black_box(&board);
                board.unmake_move(mv);
            }
            black_box((board.is_draw(4), board.upcoming_repetition(4)));
        }
    };
    // Once before the counter is read, so a lazy initialisation is not
    // charged to the board.
    work();
    assert_eq!(
        allocations_during(&mut work),
        0,
        "a board operation allocated"
    );
}
