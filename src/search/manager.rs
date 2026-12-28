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
            previous_time_reduction: P.tm_stable_start(),
            best_previous_score: VALUE_INFINITE,
            best_previous_average_score: VALUE_INFINITE,
            stop_on_ponderhit: false,
            threads: PoolCounters::default(),
            output: OutputOptions::default(),
        }
    }
}

impl SearchManager {
    /// The state a new game starts from (`ThreadPool::clear`).
    pub fn clear(&mut self) {
        self.best_previous_average_score = VALUE_INFINITE;
        self.previous_time_reduction = P.tm_stable_start();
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
    /// How long the search has run; in nodes-as-time mode, every thread's
    /// nodes.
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
    /// Time does not stop the first iteration, which takes some hundreds of
    /// nodes: until it is done there is no move to play but the first one
    /// generated, and a nearly spent clock can allow less than its start.
    pub(super) fn check_time_manager(&mut self) {
        let limits_nodes = self.w.limits.nodes;
        let Some(manager) = self.w.manager.as_mut() else {
            return;
        };
        manager.calls_cnt -= 1;
        if manager.calls_cnt > 0 {
            return;
        }

        // A small node limit is checked more often, so that it is not overrun
        // by much.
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

        // Only the GUI ends pondering.
        if manager.ponder.load(Ordering::Relaxed) {
            return;
        }

        let limits = &self.w.limits;
        let out_of_time = (limits.use_time_management()
            && (elapsed > manager.tm.maximum() || manager.stop_on_ponderhit))
            || (limits.movetime != 0 && elapsed >= limits.movetime);
        if (out_of_time && self.w.root_depth > 1)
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

        let falling_eval = ((P.tm_falling_eval_base()
            + P.tm_falling_eval_prev() * f64::from(manager.best_previous_average_score - score0)
            + P.tm_falling_eval_iter() * f64::from(manager.iter_value[iter_idx] - score0))
            / 100.0)
            .clamp(P.tm_falling_eval_min(), P.tm_falling_eval_max());

        // A best move that has held for some iterations needs less time.
        *time_reduction = interpolate(
            f64::from(root_depth - last_best_move_depth),
            P.tm_stable_plies_low(),
            P.tm_stable_plies_high(),
            P.tm_stable_at_low(),
            P.tm_stable_at_high(),
        )
        .clamp(P.tm_stable_min(), P.tm_stable_max());

        let reduction = (P.tm_reduction_base() + manager.previous_time_reduction)
            / (P.tm_reduction_div() * *time_reduction);

        // How often the best move changed, old changes fading.
        *tot_best_move_changes *= P.tm_changes_keep();
        *tot_best_move_changes += manager.threads.take_best_move_changes() as f64;

        let best_move_instability = P.tm_instability_base()
            + P.tm_instability_per_change() * *tot_best_move_changes
                / manager.threads.size() as f64;

        let high_best_move_effort = interpolate(
            i64::try_from(nodes_effort).unwrap_or(i64::MAX) as f64,
            f64::from(P.tm_effort_low()),
            f64::from(P.tm_effort_high()),
            P.tm_effort_at_low(),
            P.tm_effort_at_high(),
        )
        .clamp(P.tm_effort_min(), P.tm_effort_max());

        let mut total_time = manager.tm.optimum() as f64
            * falling_eval
            * reduction
            * best_move_instability
            * high_best_move_effort;

        if root_moves.len() == 1 {
            // Nothing to choose: half a second, enough for a score to show.
            total_time = (500.0 * npmsec.max(1) as f64).min(total_time);
        }

        let elapsed = elapsed_time as f64;
        let ponder = manager.ponder.load(Ordering::Relaxed);

        // Out of time, or a mate so short that searching on changes nothing.
        if elapsed > total_time.min(manager.tm.maximum() as f64)
            || root_moves[multi_pv - 1].score >= mate_in(3)
            || root_moves[0].score == mated_in(2)
        {
            // While pondering the stop waits for `ponderhit`.
            if ponder {
                manager.stop_on_ponderhit = true;
            } else {
                self.signals.stop.store(true, Ordering::Relaxed);
            }
        } else {
            self.signals.increase_depth.store(
                ponder || elapsed <= total_time * P.tm_increase_depth_share(),
                Ordering::Relaxed,
            );
        }
    }

    /// Whether the nodes of every thread have reached the soft node limit.
    /// It is asked between iterations, and never ends a ponder or infinite
    /// search, which only the GUI does.
    pub(super) fn soft_nodes_spent(&self) -> bool {
        let Some(soft_nodes) = self.w.limits.soft_nodes else {
            return false;
        };
        self.w.limits.infinite == 0
            && self.w.manager.as_ref().is_some_and(|manager| {
                !manager.ponder.load(Ordering::Relaxed)
                    && manager.threads.nodes_searched() >= soft_nodes
            })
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

        pool.run_on_helpers(|_| helper_search(Arc::clone(shared)));
        let mut uci_pv_sent = self.iterative_deepening(pos);
        #[cfg(feature = "search-trace")]
        if let Some(out) = self.w.trace.as_mut() {
            use std::io::Write;
            let _ = out.flush();
        }
        #[cfg(feature = "search-record")]
        if let Some(record) = self.w.record.as_mut() {
            record.flush();
        }

        // The depth can run out before the GUI has ended a ponder or infinite
        // search.
        self.wait_for_stop_or_ponderhit();

        // The helpers search until told to stop.
        self.signals.stop.store(true, Ordering::Relaxed);

        pool.wait_for_search_finished();

        // In nodes-as-time mode the game's budget pays for the nodes searched.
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

        // The last line printed is not the one about to be played.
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
