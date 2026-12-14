//! The main thread's management of a search: the clock and the poll of the engine's commands every few hundred
//! nodes (`check_time`), the decision after each iteration whether another
//! one fits (`check_iteration_time`), and the main thread's whole search,
//! from starting the helpers to choosing the thread whose move it plays
//! (`start_searching`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::board::Move;
use crate::search::{InfoReport, SearchEvent};

use super::driver::helper_search;
use super::params::P;
use super::position::Position;
use super::search::Search;
use super::tb::TbOptions;
use super::threads::{Candidate, PoolCounters, SharedState, ThreadPool, get_best_thread};
use super::timeman::{TimeManagement, TimeOptions};
use super::types::{
    Depth, VALUE_DRAW, VALUE_INFINITE, VALUE_MATE, VALUE_ZERO, Value, mate_in, mated_in,
};

/// The main thread's state: the clock and what one search tells the next.
pub struct SearchManager {
    pub tm: TimeManagement,
    pub time_options: TimeOptions,
    pub original_time_adjust: f64,
    pub calls_cnt: i32,
    /// Pondering: the clock does not stop the search until `ponderhit`
    /// clears it. Only the main thread reads or writes it.
    pub ponder: AtomicBool,
    pub iter_value: [Value; 4],
    pub previous_time_reduction: f64,
    pub best_previous_score: Value,
    pub best_previous_average_score: Value,
    pub stop_on_ponderhit: bool,
    /// The time the last completed iteration allowed this move, when there
    /// is one.
    pub target: Option<f64>,
    /// The best move has failed high in this iteration and its score is not
    /// bracketed yet. One line only: an analysis of several wants them all.
    pub failing_high: bool,
    /// Every thread's counters, this one's first.
    pub threads: PoolCounters,
    /// The options output and the tablebase walk of the variation read.
    pub output: OutputOptions,
}

/// The engine options the main thread's output reads.
#[derive(Clone, Copy, Debug, Default)]
pub struct OutputOptions {
    /// `UCI_ShowWDL`.
    pub show_wdl: bool,
    /// The tablebase options, for the variation's walk through the tables.
    pub tb: TbOptions,
}

impl Default for SearchManager {
    fn default() -> Self {
        Self {
            tm: TimeManagement::default(),
            time_options: TimeOptions::default(),
            original_time_adjust: -1.0,
            calls_cnt: 0,
            ponder: AtomicBool::new(false),
            iter_value: [0; 4],
            previous_time_reduction: 0.85,
            best_previous_score: VALUE_INFINITE,
            best_previous_average_score: VALUE_INFINITE,
            stop_on_ponderhit: false,
            target: None,
            failing_high: false,
            threads: PoolCounters::default(),
            output: OutputOptions::default(),
        }
    }
}

impl SearchManager {
    /// The state a new game starts from (`ThreadPool::clear`).
    pub fn clear(&mut self) {
        self.best_previous_average_score = VALUE_INFINITE;
        self.previous_time_reduction = 0.85;
        self.calls_cnt = 0;
        self.best_previous_score = VALUE_INFINITE;
        self.original_time_adjust = -1.0;
        self.tm.clear();
    }
}

/// `interpolate(x, x0, x1, y0, y1)`: the line through `(x0, y0)` and
/// `(x1, y1)` at `x`. The order of the operations fixes the rounding.
fn interpolate(x: f64, x0: f64, x1: f64, y0: f64, y1: f64) -> f64 {
    y0 + (y1 - y0) * (x - x0) / (x1 - x0)
}

/// What one search found, for the engine to answer with.
pub struct SearchOutcome {
    pub best_move: Move,
    pub ponder_move: Move,
    pub score: Value,
    pub depth: Depth,
    pub sel_depth: i32,
    pub pv: Vec<Move>,
}

impl Search<'_> {
    /// The time elapsed since the search started, or in nodes-as-time mode
    /// the nodes searched by every thread.
    pub(super) fn elapsed(&self) -> i64 {
        self.w.manager.as_ref().map_or(0, |manager| {
            manager.tm.elapsed(|| manager.threads.nodes_searched())
        })
    }

    /// Reads the engine's commands: `stop` and `quit` raise the stop,
    /// `ponderhit` ends pondering.
    pub(super) fn poll_commands(&mut self) {
        match (self.poll)() {
            SearchEvent::None => {}
            SearchEvent::Stop | SearchEvent::Quit => {
                self.signals.stop.store(true, Ordering::Relaxed);
            }
            SearchEvent::PonderHit => {
                if let Some(manager) = self.w.manager.as_ref() {
                    manager.ponder.store(false, Ordering::Relaxed);
                }
            }
        }
    }

    /// Every so many calls, the engine's commands are read and the search
    /// stopped once its time, its movetime or its nodes are spent; never while
    /// pondering.
    ///
    /// A move that keeps failing high is stopped earlier, at a multiple of its
    /// target: it is already the move to play and better than was thought, and
    /// in won endings the searches that would say how much better have run to
    /// the maximum.
    pub(super) fn check_time_manager(&mut self) {
        let limits_nodes = self.w.limits.nodes;
        let Some(manager) = self.w.manager.as_mut() else {
            return;
        };
        manager.calls_cnt -= 1;
        if manager.calls_cnt > 0 {
            return;
        }

        // When using nodes, ensure checking rate is not lower than 0.1% of nodes
        manager.calls_cnt = if limits_nodes != 0 {
            512.min(i32::try_from(limits_nodes / 1024).unwrap_or(i32::MAX))
        } else {
            512
        };

        self.poll_commands();

        let Some(manager) = self.w.manager.as_ref() else {
            return;
        };
        let nodes_searched = manager.threads.nodes_searched();
        let elapsed = manager.tm.elapsed(|| nodes_searched);

        // We should not stop pondering until told so by the GUI
        if manager.ponder.load(Ordering::Relaxed) {
            return;
        }

        let limits = &self.w.limits;
        let failing_high_too_long = manager.failing_high
            && manager
                .target
                .is_some_and(|target| elapsed as f64 > target * P.tm_fail_high_target());
        if (limits.use_time_management()
            && (elapsed > manager.tm.maximum()
                || manager.stop_on_ponderhit
                || failing_high_too_long))
            || (limits.movetime != 0 && elapsed >= limits.movetime)
            || (limits.nodes != 0 && nodes_searched >= limits.nodes)
        {
            self.signals.stop.store(true, Ordering::Relaxed);
        }
    }

    /// After a completed iteration on the main thread: whether the clock
    /// allows another one. `time_reduction` and `tot_best_move_changes` live
    /// across the iterations of one search.
    #[expect(
        clippy::cast_precision_loss,
        reason = "node counts and depths far below where `f64` stops being exact"
    )]
    pub(super) fn check_iteration_time(
        &mut self,
        total_effort: u64,
        last_best_move_depth: Depth,
        iter_idx: usize,
        multi_pv: usize,
        time_reduction: &mut f64,
        tot_best_move_changes: &mut f64,
    ) {
        let stopped = self.signals.stop.load(Ordering::Relaxed);
        let elapsed_time = self.elapsed();
        let root_depth = self.w.root_depth;
        let use_time_management = self.w.limits.use_time_management();
        let npmsec = self.w.limits.npmsec;
        let root_moves = &self.w.root_moves;
        let Some(manager) = self.w.manager.as_mut() else {
            return;
        };
        if !use_time_management || stopped || manager.stop_on_ponderhit {
            return;
        }

        let score0 = root_moves[0].score;
        let nodes_effort = root_moves[0].effort * 100_000 / total_effort.max(1);

        let falling_eval = ((11.48
            + 2.30 * f64::from(manager.best_previous_average_score - score0)
            + 1.1 * f64::from(manager.iter_value[iter_idx] - score0))
            / 100.0)
            .clamp(0.576, 1.728);

        // If the bestMove is stable over several iterations, reduce time accordingly
        *time_reduction = interpolate(
            f64::from(root_depth - last_best_move_depth),
            4.96,
            18.79,
            0.639,
            1.712,
        )
        .clamp(0.629, 1.544);

        let reduction = (1.468 + manager.previous_time_reduction) / (2.284 * *time_reduction);

        // Age out and update PV variability metric
        *tot_best_move_changes /= 2.0;
        *tot_best_move_changes += manager.threads.take_best_move_changes() as f64;

        let best_move_instability =
            1.077 + 2.229 * *tot_best_move_changes / manager.threads.size() as f64;

        let high_best_move_effort = interpolate(
            i64::try_from(nodes_effort).unwrap_or(i64::MAX) as f64,
            75800.0,
            104_510.0,
            0.969,
            0.714,
        )
        .clamp(0.693, 0.838);

        let mut total_time = manager.tm.optimum() as f64
            * falling_eval
            * reduction
            * best_move_instability
            * high_best_move_effort;

        if root_moves.len() == 1 {
            // Cap used time to 0.5s for a better viewer experience
            total_time = (500.0 * npmsec.max(1) as f64).min(total_time);
        }
        manager.target = Some(total_time);

        let elapsed = elapsed_time as f64;
        let ponder = manager.ponder.load(Ordering::Relaxed);

        // Stop the search if we have exceeded totalTime or maximum time,
        // or if we know that there are no better moves in the analysed line(s).
        if elapsed > total_time.min(manager.tm.maximum() as f64)
            || root_moves[multi_pv - 1].score >= mate_in(3)
            || root_moves[0].score == mated_in(2)
        {
            // If we are allowed to ponder do not stop the search now but
            // keep pondering until the GUI sends "ponderhit" or "stop".
            if ponder {
                manager.stop_on_ponderhit = true;
            } else {
                self.signals.stop.store(true, Ordering::Relaxed);
            }
        } else {
            self.signals
                .increase_depth
                .store(ponder || elapsed <= total_time * 0.50, Ordering::Relaxed);
        }
    }

    /// The wait at the end of a ponder or infinite search: no `bestmove` until the GUI sends `stop` or `ponderhit`. The helpers
    /// keep searching meanwhile.
    fn wait_for_stop_or_ponderhit(&mut self) {
        let infinite = self.w.limits.infinite != 0;
        loop {
            let pondering = self
                .w
                .manager
                .as_ref()
                .is_some_and(|manager| manager.ponder.load(Ordering::Relaxed));
            if self.signals.stop.load(Ordering::Relaxed) || !(pondering || infinite) {
                return;
            }
            self.poll_commands();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// The main thread's search of the root moves already in every
    /// thread: starts the helpers, iterates, waits for them, and answers
    /// with the move of the thread the vote picks. With no root move, the
    /// root's mate or stalemate.
    pub fn start_searching(
        &mut self,
        pos: &mut Position,
        pool: &ThreadPool,
        shared: &Arc<SharedState>,
    ) -> SearchOutcome {
        if let Some(manager) = self.w.manager.as_mut() {
            let us = pos.side_to_move();
            let game_ply = game_ply(pos);
            let time_options = manager.time_options;
            manager.tm.init(
                &mut self.w.limits,
                us,
                game_ply,
                &time_options,
                &mut manager.original_time_adjust,
            );
        }
        self.tt.new_search();

        if self.w.root_moves.is_empty() {
            let in_check = pos.checkers().any();
            if let Some(sink) = self.sink {
                sink.report(&InfoReport::NoLegalMove { in_check });
            }
            self.wait_for_stop_or_ponderhit();
            return SearchOutcome {
                best_move: Move::NULL,
                ponder_move: Move::NULL,
                score: if in_check { -VALUE_MATE } else { VALUE_DRAW },
                depth: 0,
                sel_depth: 0,
                pv: Vec::new(),
            };
        }

        // Main thread starts non-main threads, and begins own search
        pool.run_on_helpers(|_| helper_search(Arc::clone(shared)));
        let mut uci_pv_sent = self.iterative_deepening(pos);
        #[cfg(feature = "search-trace")]
        if let Some(out) = self.w.trace.as_mut() {
            use std::io::Write;
            let _ = out.flush();
        }

        // When we reach the maximum depth, we can arrive here without a raise
        // of the stop; pondering or in an infinite search, wait for "stop" or
        // "ponderhit" first.
        self.wait_for_stop_or_ponderhit();

        // Stop the threads if not already stopped (also raise the stop if
        // "ponderhit" just reset the ponder flag).
        self.signals.stop.store(true, Ordering::Relaxed);

        // Wait until all threads have finished
        pool.wait_for_search_finished();

        // In 'nodes as time' mode, subtract the searched nodes from the
        // available ones before exiting.
        if self.w.limits.npmsec != 0
            && let Some(manager) = self.w.manager.as_mut()
        {
            let us = pos.side_to_move() as usize;
            let searched = i64::try_from(manager.threads.nodes_searched()).unwrap_or(i64::MAX);
            manager
                .tm
                .advance_nodes_time(searched - self.w.limits.inc[us]);
        }

        // The thread whose move is played; its root moves and depth come
        // to this thread for the answer and its line.
        let mut depth = self.w.root_depth;
        let mut best_is_helper = false;
        if self.w.limits.depth == 0 {
            let mut candidates = Vec::with_capacity(pool.len() + 1);
            candidates.push(Candidate::of(&self.w.root_moves[0]));
            pool.for_each_state(|state| {
                candidates.push(Candidate::of(&state.worker.root_moves[0]));
            });
            let best = get_best_thread(&candidates);
            if best != 0 {
                best_is_helper = true;
                let root_moves = &mut self.w.root_moves;
                let helper_depth = pool.with_state(best, |state| {
                    std::mem::swap(root_moves, &mut state.worker.root_moves);
                    state.worker.root_depth
                });
                depth = helper_depth.unwrap_or(depth);
            }
        }

        if let Some(manager) = self.w.manager.as_mut() {
            manager.best_previous_score = self.w.root_moves[0].score;
            manager.best_previous_average_score = self.w.root_moves[0].average_score;
        }

        if self.w.root_moves[0].pv.len() == 1 && self.extract_ponder_from_tt(pos) {
            uci_pv_sent = false;
        }

        // Send PV info if it has changed since last output in iterative_deepening()
        if !uci_pv_sent || best_is_helper {
            self.output_pv(pos, depth);
        }

        let rm = &self.w.root_moves[0];
        SearchOutcome {
            best_move: rm.pv[0],
            ponder_move: rm.pv.get(1).copied().unwrap_or(Move::NULL),
            // As the last line shows it: a move the stopped iteration did
            // not score keeps its last score, and a move never scored 0.
            score: if rm.score != -VALUE_INFINITE {
                rm.score
            } else if rm.previous_score != -VALUE_INFINITE {
                rm.previous_score
            } else {
                VALUE_ZERO
            },
            depth,
            sel_depth: rm.sel_depth,
            pv: rm.pv.clone(),
        }
    }
}

/// The game ply of the root, from the move number.
pub fn game_ply(pos: &Position) -> i32 {
    2 * crate::infra::to_i32(pos.board().fullmove().saturating_sub(1))
        + i32::from(pos.side_to_move() == crate::board::Color::Black)
}

#[cfg(test)]
mod tests;
