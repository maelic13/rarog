//! Search diagnostics: counters compiled in only with `--features diag`.
//!
//! Without the feature `diag_count!` expands to nothing. With it the counters
//! are process-wide atomics, reset at each search and printed as `info string
//! diag <name> <value>` lines when it ends: the endgame families the evaluation
//! meets, the board's work and the network's. They only observe; none may
//! steer the search.

#[cfg(feature = "diag")]
// Counter statics are deliberately lower_snake_case: the name is emitted
// verbatim as the `info string diag <name>` label.
#[expect(non_upper_case_globals, reason = "each counter's name is its label")]
pub mod counters {
    use std::sync::atomic::{AtomicU64, Ordering};

    macro_rules! declare {
        ($($name:ident),+ $(,)?) => {
            $( pub static $name: AtomicU64 = AtomicU64::new(0); )+

            /// Zero every counter (called at the start of each search).
            pub fn reset() { $( $name.store(0, Ordering::Relaxed); )+ }

            /// Emit one `info string diag <name> <value>` line per counter.
            pub fn dump() {
                $(
                    crate::info_string!(
                        "diag {} {}",
                        stringify!($name),
                        $name.load(Ordering::Relaxed)
                    );
                )+
            }
        };
    }

    declare!(
        // How often each endgame family is evaluated inside the search, which
        // is not how often it is reached in games. Counted per evaluation, not
        // per node.
        eg_krpkr,
        eg_krpkb,
        eg_kpsk,
        eg_kpk,
        eg_krkp,
        eg_kbpsk,
        eg_kpkp,
        eg_kqkp,
        eg_kbpkb,
        eg_kbppkb,
        eg_krkn,
        eg_krkb,
        eg_kbpkn,
        eg_knnkp,
        eg_knnk,
        eg_kqkr,
        eg_kqkrps,
        eg_krppkrp,
        eg_kxk,
        eg_kbnk,
        // Denominator: evaluations of positions with at most 7 men, the set
        // the classifier looks at. Without it an occurrence count cannot be
        // read as a rate.
        eg_classified,
        // Board cost census. These are exact call/work counters from
        // real search paths. They observe only and compile away completely
        // without `--features diag`.
        board_makes,
        board_null_makes,
        board_generations,
        board_exchange_tests,
        board_exchanges_played,
        board_blocker_searches,
        board_check_square_sets,
        board_attack_maps,
        // The classical evaluation by the path it took: a specialised
        // ending, the lazy exit, or the whole evaluation. Their sum is every
        // classical evaluation, so a share is one over the sum.
        eval_endgame,
        eval_lazy,
        eval_full,
        // The network, in positions evaluated with it. Each has two
        // perspectives, and what follows counts perspectives: an evaluation
        // applies a perspective's pending moves, or rebuilds it.
        network_evaluations,
        network_moves_applied_white,
        network_moves_applied_black,
        // Rebuilds by reason: the king crossed the centre; no position below
        // had its sums, which the rebuild at each search's root prevents;
        // that rebuild. Their sum is every rebuild.
        network_rebuilds_crossed,
        network_rebuilds_nothing_below,
        network_rebuilds_root,
        // Over those rebuilds, the men by which the refresh and the board
        // differed, the men on the board, and the rebuilds that found the
        // first no fewer than the second and started from the biases.
        network_rebuild_men_differed,
        network_rebuild_men_on_board,
        network_rebuilds_from_biases,
    );
}

/// Count one evaluation by its endgame family.
///
/// Called from `evaluate()` and compiled out entirely without `--features
/// diag`, so the production fingerprint is untouched -- which is this feature's
/// own acceptance gate.
///
/// The table is 20 endgame families, in the order they are tried. `counts` is (pawns, knights, bishops, rooks,
/// queens) per side; each family is tried in both orientations, so a Black
/// strong side counts the same as a White one.
#[cfg(feature = "diag")]
pub(crate) fn record_endgame_family(w: [u32; 5], b: [u32; 5]) {
    // At most 7 men total (2 kings + 5 pieces) can match any listed family.
    let men: u32 = w.iter().sum::<u32>() + b.iter().sum::<u32>();
    if men > 5 {
        return;
    }
    crate::diag_count!(eg_classified);

    // Each arm is (strong, weak) as (P, N, B, R, Q). `None` in a slot means
    // "one or more".
    let hit = |s: [u32; 5], k: [Option<u32>; 5]| -> bool {
        (0..5).all(|i| match k[i] {
            Some(n) => s[i] == n,
            None => s[i] >= 1,
        })
    };
    let e = |n: u32| Some(n);
    let bare = [e(0), e(0), e(0), e(0), e(0)];

    for (i, (strong, weak)) in [(w, b), (b, w)].into_iter().enumerate() {
        // A SYMMETRIC family matches in both orientations and would be counted
        // twice. KPKP is the only one in this table.
        if i == 1 && w == b {
            break;
        }
        // Order matters only for readability; the arms are disjoint.
        if hit(strong, [e(1), e(0), e(0), e(1), e(0)]) && hit(weak, [e(0), e(0), e(0), e(1), e(0)])
        {
            crate::diag_count!(eg_krpkr);
        } else if hit(strong, [e(1), e(0), e(0), e(1), e(0)])
            && hit(weak, [e(0), e(0), e(1), e(0), e(0)])
        {
            crate::diag_count!(eg_krpkb);
        } else if hit(strong, [e(2), e(0), e(0), e(1), e(0)])
            && hit(weak, [e(1), e(0), e(0), e(1), e(0)])
        {
            crate::diag_count!(eg_krppkrp);
        } else if hit(strong, [e(1), e(0), e(0), e(0), e(0)]) && hit(weak, bare) {
            crate::diag_count!(eg_kpk);
            crate::diag_count!(eg_kpsk);
        } else if hit(strong, [None, e(0), e(0), e(0), e(0)]) && hit(weak, bare) {
            crate::diag_count!(eg_kpsk);
        } else if hit(strong, [e(0), e(0), e(0), e(1), e(0)])
            && hit(weak, [e(1), e(0), e(0), e(0), e(0)])
        {
            crate::diag_count!(eg_krkp);
        } else if hit(strong, [e(1), e(0), e(0), e(0), e(0)])
            && hit(weak, [e(1), e(0), e(0), e(0), e(0)])
        {
            crate::diag_count!(eg_kpkp);
        } else if hit(strong, [None, e(0), e(1), e(0), e(0)]) && hit(weak, bare) {
            crate::diag_count!(eg_kbpsk);
        } else if hit(strong, [e(0), e(0), e(0), e(0), e(1)])
            && hit(weak, [e(1), e(0), e(0), e(0), e(0)])
        {
            crate::diag_count!(eg_kqkp);
        } else if hit(strong, [e(2), e(0), e(1), e(0), e(0)])
            && hit(weak, [e(0), e(0), e(1), e(0), e(0)])
        {
            crate::diag_count!(eg_kbppkb);
        } else if hit(strong, [e(1), e(0), e(1), e(0), e(0)])
            && hit(weak, [e(0), e(0), e(1), e(0), e(0)])
        {
            crate::diag_count!(eg_kbpkb);
        } else if hit(strong, [e(1), e(0), e(1), e(0), e(0)])
            && hit(weak, [e(0), e(1), e(0), e(0), e(0)])
        {
            crate::diag_count!(eg_kbpkn);
        } else if hit(strong, [e(0), e(0), e(0), e(1), e(0)])
            && hit(weak, [e(0), e(1), e(0), e(0), e(0)])
        {
            crate::diag_count!(eg_krkn);
        } else if hit(strong, [e(0), e(0), e(0), e(1), e(0)])
            && hit(weak, [e(0), e(0), e(1), e(0), e(0)])
        {
            crate::diag_count!(eg_krkb);
        } else if hit(strong, [e(0), e(2), e(0), e(0), e(0)])
            && hit(weak, [e(1), e(0), e(0), e(0), e(0)])
        {
            crate::diag_count!(eg_knnkp);
        } else if hit(strong, [e(0), e(2), e(0), e(0), e(0)]) && hit(weak, bare) {
            crate::diag_count!(eg_knnk);
        } else if hit(strong, [e(0), e(0), e(0), e(0), e(1)])
            && hit(weak, [e(0), e(0), e(0), e(1), e(0)])
        {
            crate::diag_count!(eg_kqkr);
        } else if hit(strong, [e(0), e(0), e(0), e(0), e(1)])
            && hit(weak, [None, e(0), e(0), e(1), e(0)])
        {
            crate::diag_count!(eg_kqkrps);
        } else if hit(strong, [e(0), e(1), e(1), e(0), e(0)]) && hit(weak, bare) {
            crate::diag_count!(eg_kbnk);
            crate::diag_count!(eg_kxk);
        } else if hit(weak, bare) && strong.iter().sum::<u32>() == 1 && strong[0] == 0 {
            // KXK: one non-pawn piece against a bare king.
            crate::diag_count!(eg_kxk);
        }
    }
}

/// Increment a diagnostic counter by name. Expands to nothing without the
/// `diag` feature, so instrumentation sites cost zero in production builds.
#[cfg(feature = "diag")]
#[macro_export]
macro_rules! diag_count {
    ($name:ident) => {{
        $crate::diag::counters::$name.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }};
}

/// Add an unsigned value to a diagnostic counter. Like `diag_count!`, both the
/// expression and atomic disappear entirely from non-diagnostic builds.
#[cfg(feature = "diag")]
#[macro_export]
macro_rules! diag_add {
    ($name:ident, $value:expr) => {{
        $crate::diag::counters::$name.fetch_add($value, std::sync::atomic::Ordering::Relaxed);
    }};
}

#[cfg(not(feature = "diag"))]
#[macro_export]
macro_rules! diag_add {
    ($name:ident, $value:expr) => {};
}

#[cfg(not(feature = "diag"))]
#[macro_export]
macro_rules! diag_count {
    ($name:ident) => {};
}

/// Reset all counters (no-op without the `diag` feature).
///
/// ⚠ Must be called ONCE per search, by the engine's thread, BEFORE any
/// helper starts: a reset inside a thread's search would wipe whatever the
/// earlier-starting threads had counted.
#[inline(always)]
pub fn reset() {
    #[cfg(feature = "diag")]
    {
        counters::reset();
    }
}

#[cfg(all(test, feature = "diag"))]
mod tests {
    use std::sync::atomic::Ordering;

    use crate::board::{Board, MoveList};
    use crate::eval::Evaluator;
    use crate::eval::network::{Network, WIDTH, fixtures};

    use super::counters;

    /// Each of a position's shared facts is found once, whoever asks, and a
    /// move made or taken back leaves the parent's as they were.
    #[test]
    #[ignore = "the counters are the process's, so it runs alone: cargo test --release --features diag --lib board_counters -- --ignored"]
    fn board_counters_count_each_shared_fact_once() {
        counters::reset();
        let mut board = Board::starting_position();
        let mut moves = MoveList::new();
        board.generate_captures(&mut moves);
        assert!(moves.is_empty());
        board.generate_quiets(&mut moves);
        assert_eq!(moves.len(), 20);
        for &mv in &moves {
            assert!(!board.gives_check(mv));
            assert!(board.see_ge(mv, 0));
        }
        board.make_move(moves.as_slice()[0]);
        board.unmake_move(moves.as_slice()[0]);
        assert!(!board.gives_check(moves.as_slice()[1]));
        board.make_null_move();
        board.unmake_null_move();

        let read = |counter: &std::sync::atomic::AtomicU64| counter.load(Ordering::Relaxed);
        assert_eq!(read(&counters::board_generations), 2);
        assert_eq!(read(&counters::board_makes), 1);
        assert_eq!(read(&counters::board_null_makes), 1);
        assert_eq!(read(&counters::board_exchange_tests), 20);
        assert!(read(&counters::board_exchanges_played) <= 20);
        assert_eq!(read(&counters::board_blocker_searches), 2);
        assert_eq!(read(&counters::board_check_square_sets), 1);
        assert_eq!(read(&counters::board_attack_maps), 0);
    }

    /// Each perspective's work is counted once, by what it was.
    #[test]
    #[ignore = "the counters are the process's, so it runs alone: cargo test --release --features diag --lib network_counters -- --ignored"]
    fn network_counters_count_each_perspectives_work() {
        let file = fixtures::widened(&fixtures::fixtures()[0].file, WIDTH);
        let mut evaluator = Evaluator::default();
        evaluator.set_network(Some(Network::read(&file).expect("a network")));
        let mut board = Board::from_fen("4k3/pppp4/8/8/8/8/PPPP4/4K3 w - - 0 1").expect("a FEN");
        counters::reset();
        evaluator.start_line(&board);
        // Two pending moves, then White's king to files a to d, then again
        // there from e1 by way of the refresh it left.
        for (moves, evaluated) in [
            ("a2a3 a7a6", true),
            ("e1d1", true),
            ("b7b6 d1e1 c7c6", false),
            ("e1d1", true),
        ] {
            for text in moves.split(' ') {
                let mv = board.parse_move(text).expect("a legal move");
                let made = board.make_move_with(mv, |_| ());
                evaluator.push_move(&board, made);
            }
            if evaluated {
                evaluator.evaluate_line(&board);
            }
        }

        let read = |counter: &std::sync::atomic::AtomicU64| counter.load(Ordering::Relaxed);
        assert_eq!(read(&counters::network_evaluations), 3);
        assert_eq!(read(&counters::network_moves_applied_white), 2);
        assert_eq!(read(&counters::network_moves_applied_black), 7);
        assert_eq!(read(&counters::network_rebuilds_root), 2);
        assert_eq!(read(&counters::network_rebuilds_crossed), 2);
        assert_eq!(read(&counters::network_rebuilds_nothing_below), 0);
        // Three times ten men from an empty board, then two pawns' moves.
        assert_eq!(read(&counters::network_rebuild_men_differed), 34);
        assert_eq!(read(&counters::network_rebuild_men_on_board), 40);
        assert_eq!(read(&counters::network_rebuilds_from_biases), 3);
    }
}

/// Dump all counters as `info string` lines (no-op without the `diag` feature).
///
/// ⚠ Must be called ONCE per `go`, by the main thread, AFTER the helpers have
/// been joined — otherwise the helper tail contributions are missing and, worse,
/// each helper emits its own competing set of lines.
#[inline(always)]
pub(crate) fn dump() {
    #[cfg(feature = "diag")]
    {
        counters::dump();
    }
}
