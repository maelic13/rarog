//! The classical evaluation allocates nothing once its evaluator is made
//! (`docs/rules/engine.md`, *Per-node code*): its pawn and material tables
//! are made with it.
//!
//! This file holds a single test on purpose: the counter is process-wide.

use rarog::board::Board;
use rarog::eval::classical::ClassicalEvaluator;

#[path = "common/counting.rs"]
mod counting;

use counting::{CountingAllocator, allocations};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

const FIXTURE: &str = include_str!("data/eval-parity-sf11-v1.tsv");

#[test]
fn an_evaluation_allocates_nothing() {
    let boards: Vec<Board> = FIXTURE
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fen = line.split('\t').next().expect("a FEN");
            Board::from_fen(fen).unwrap_or_else(|error| panic!("bad FEN {fen}: {error}"))
        })
        .collect();
    let mut evaluator = ClassicalEvaluator::default();

    let before = allocations();
    let mut sum = 0i64;
    for board in &boards {
        sum += i64::from(evaluator.value(board).value);
        sum += i64::from(evaluator.evaluate(board));
    }
    let allocated = allocations() - before;

    assert!(sum != 0, "the evaluations ran");
    assert_eq!(boards.len(), 6_151);
    assert_eq!(
        allocated,
        0,
        "{allocated} allocations in {} evaluations",
        2 * boards.len()
    );

    // The counter sees an allocation in this process.
    let before = allocations();
    let witness = std::hint::black_box(vec![0u8; 64]);
    assert!(
        allocations() > before && witness.len() == 64,
        "the counter counts"
    );
}
