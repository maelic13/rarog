use super::*;
use crate::board::Board;
use crate::search::types::{mate_in, mated_in};

fn moves() -> Vec<Move> {
    Board::starting_position().generate_legal_moves()
}

fn candidate(score: Value, best_move: Move, pv_len: usize) -> Candidate {
    Candidate {
        score,
        best_move,
        pv_len,
        inexact: false,
    }
}

#[test]
fn the_next_power_of_two_is_never_below_one() {
    for (count, expected) in [
        (0, 1),
        (1, 1),
        (2, 2),
        (3, 4),
        (4, 4),
        (5, 8),
        (64, 64),
        (65, 128),
    ] {
        assert_eq!(next_power_of_two(count), expected, "{count}");
    }
}

#[test]
fn one_thread_answers_for_itself() {
    let m = moves();
    assert_eq!(get_best_thread(&[candidate(-500, m[0], 1)]), 0);
}

#[test]
fn the_move_with_the_most_score_weighted_votes_wins() {
    let m = moves();
    // Threads at 10 and 12 for one move vote (10 - 10 + 14) + (12 - 10 +
    // 14) = 30; one at 30 for another votes 30 - 10 + 14 = 34 and wins.
    let threads = [
        candidate(10, m[0], 5),
        candidate(12, m[0], 5),
        candidate(30, m[1], 5),
    ];
    assert_eq!(get_best_thread(&threads), 2);

    // At 20 the single thread's 24 loses to the pair's 14 + 16 = 30, and
    // the main thread, first of the pair, keeps the answer.
    let threads = [
        candidate(10, m[0], 5),
        candidate(12, m[0], 5),
        candidate(20, m[1], 5),
    ];
    assert_eq!(get_best_thread(&threads), 0);
}

#[test]
fn equal_votes_go_to_the_longer_variation() {
    let m = moves();
    let threads = [candidate(10, m[0], 3), candidate(10, m[1], 7)];
    assert_eq!(get_best_thread(&threads), 1);
    let threads = [candidate(10, m[0], 7), candidate(10, m[1], 3)];
    assert_eq!(get_best_thread(&threads), 0);
}

#[test]
fn a_losing_thread_never_wins_the_vote() {
    let m = moves();
    // Two helpers' losses for one move outvote the main thread's for
    // another (14 + 24 against 14), yet a loss never takes the answer.
    let loss = -31_600;
    assert!(super::super::types::is_loss(loss));
    let threads = [
        candidate(loss, m[0], 2),
        candidate(loss, m[1], 9),
        candidate(loss + 10, m[1], 9),
    ];
    assert_eq!(get_best_thread(&threads), 0);
}

#[test]
fn a_proven_result_beats_any_vote_and_the_shortest_mate_wins() {
    let m = moves();
    let threads = [
        candidate(100, m[0], 9),
        candidate(100, m[0], 9),
        candidate(mate_in(9), m[1], 9),
        candidate(mate_in(5), m[2], 5),
        candidate(300, m[0], 20),
    ];
    assert_eq!(get_best_thread(&threads), 3, "mate in 5 plies over 9");

    // An inexact mate from an aborted search is no proof: it does not
    // displace a proven longer mate.
    let mut aborted = candidate(mate_in(3), m[1], 3);
    aborted.inexact = true;
    let threads = [candidate(mate_in(9), m[0], 9), aborted];
    assert_eq!(get_best_thread(&threads), 0);

    // Among proven losses the same rule, the larger absolute score, holds:
    // the nearer mate against.
    let threads = [
        candidate(mated_in(10), m[0], 10),
        candidate(mated_in(4), m[1], 4),
    ];
    assert_eq!(get_best_thread(&threads), 1);
}

#[test]
fn counters_add_up_every_thread_and_best_move_changes_are_taken() {
    let workers = [
        Worker::new(0, 0, 2, true, None),
        Worker::new(1, 1, 2, false, None),
    ];
    let pool = PoolCounters::new(workers.iter().map(ThreadCounters::of).collect());
    workers[0].nodes.store(10, Ordering::Relaxed);
    workers[1].nodes.store(32, Ordering::Relaxed);
    workers[0].tb_hits.store(1, Ordering::Relaxed);
    workers[1].tb_hits.store(2, Ordering::Relaxed);
    workers[0].best_move_changes.store(3, Ordering::Relaxed);
    workers[1].best_move_changes.store(4, Ordering::Relaxed);
    assert_eq!(pool.size(), 2);
    assert_eq!(pool.nodes_searched(), 42);
    assert_eq!(pool.tb_hits(), 3);
    assert_eq!(pool.take_best_move_changes(), 7);
    assert_eq!(pool.take_best_move_changes(), 0);
}

#[test]
fn the_pool_builds_its_helpers_on_their_threads_and_runs_their_jobs() {
    let mut pool = ThreadPool::default();
    assert_eq!(pool.set(4, None), 3);
    assert_eq!(pool.len(), 3);
    let mut seen = Vec::new();
    pool.for_each_state(|state| {
        seen.push((state.worker.thread_idx, state.worker.numa_total));
        assert!(!state.worker.is_mainthread());
        assert!(state.worker.manager.is_none());
    });
    assert_eq!(seen, [(1, 4), (2, 4), (3, 4)]);

    pool.run_on_helpers(|idx| {
        Box::new(move |state: &mut ThreadState| {
            state.worker.root_depth = crate::infra::to_i32(idx * 10);
        })
    });
    pool.wait_for_search_finished();
    let depths: Vec<_> = (1..=3)
        .map(|idx| pool.with_state(idx, |state| state.worker.root_depth))
        .collect();
    assert_eq!(depths, [Some(10), Some(20), Some(30)]);
    assert!(
        pool.with_state(0, |_| ()).is_none(),
        "the main thread is no helper"
    );
    assert!(pool.with_state(4, |_| ()).is_none());

    assert_eq!(pool.set(1, None), 0, "one thread is the main thread alone");
    assert_eq!(pool.len(), 0);
}

#[test]
fn a_helpers_panic_reaches_the_thread_that_waits_for_it() {
    let mut pool = ThreadPool::default();
    assert_eq!(pool.set(2, None), 1);
    pool.run_on_helpers(|_| Box::new(|_: &mut ThreadState| panic!("a helper's fault")));
    let waited = std::panic::catch_unwind(AssertUnwindSafe(|| pool.wait_for_search_finished()));
    let panic = waited.expect_err("the wait fails with the helper's panic");
    assert_eq!(panic.downcast_ref::<&str>(), Some(&"a helper's fault"));

    // The helper lives on and runs the next job.
    pool.run_on_helpers(|_| Box::new(|state: &mut ThreadState| state.worker.root_depth = 7));
    pool.wait_for_search_finished();
    assert_eq!(pool.with_state(1, |state| state.worker.root_depth), Some(7));
}
