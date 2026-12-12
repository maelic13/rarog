//! Iterative deepening at the root: the aspiration windows, the MultiPV
//! lines, the root moves' running scores and the `info` lines; and one
//! thread's whole search, `start_searching`.

use std::sync::atomic::Ordering;

use crate::board::Move;
use crate::search::{InfoRecord, InfoReport, ScoreBound};

use super::params::P;
use super::position::{NO_PIECE, Position};
use super::search::to_int;
use super::search::{NODES_LIMIT_OUTPUT, ROOT, Search};
use super::types::{
    MAX_PLY, VALUE_INFINITE, VALUE_MATE, VALUE_NONE, VALUE_ZERO, Value, is_loss, is_mate,
    is_mate_or_mated, is_mated,
};
use super::worker::{MEAN_SQUARED_NONE, STACK_OFFSET, stable_sort_root_moves};

/// What one search found, for the engine to answer with.
pub struct SearchOutcome {
    pub best_move: Move,
    pub ponder_move: Move,
    pub score: Value,
    pub depth: i32,
    pub sel_depth: i32,
    pub pv: Vec<Move>,
}

impl Search<'_> {
    /// The main thread's search of the root moves already in the worker:
    /// iterates, then reports the result. With no root move, the root's
    /// mate or stalemate.
    pub fn start_searching(&mut self, pos: &mut Position) -> SearchOutcome {
        self.tt.new_search();

        if self.w.root_moves.is_empty() {
            if let Some(sink) = self.sink {
                sink.report(&InfoReport::NoLegalMove {
                    in_check: pos.checkers().any(),
                });
            }
            return SearchOutcome {
                best_move: Move::NULL,
                ponder_move: Move::NULL,
                score: if pos.checkers().any() { -VALUE_MATE } else { 0 },
                depth: 0,
                sel_depth: 0,
                pv: Vec::new(),
            };
        }

        let mut uci_pv_sent = self.iterative_deepening(pos);
        #[cfg(feature = "search-trace")]
        if let Some(out) = self.w.trace.as_mut() {
            use std::io::Write;
            let _ = out.flush();
        }

        self.signals.stop.store(true, Ordering::Relaxed);

        if let Some(manager) = self.w.manager.as_mut() {
            manager.best_previous_score = self.w.root_moves[0].score;
            manager.best_previous_average_score = self.w.root_moves[0].average_score;
        }

        if self.w.root_moves[0].pv.len() == 1 && self.extract_ponder_from_tt(pos) {
            uci_pv_sent = false;
        }

        if !uci_pv_sent {
            self.output_pv(pos, self.w.root_depth);
        }

        let rm = &self.w.root_moves[0];
        SearchOutcome {
            best_move: rm.pv[0],
            ponder_move: rm.pv.get(1).copied().unwrap_or(Move::NULL),
            score: rm.score,
            depth: self.w.root_depth,
            sel_depth: rm.sel_depth,
            pv: rm.pv.clone(),
        }
    }

    /// Iterates the root search a ply deeper at a time until the depth
    /// limit or a stop; returns whether the last iteration's lines were
    /// printed.
    #[expect(
        clippy::too_many_lines,
        reason = "the donor's iterative deepening is one function, kept step for step"
    )]
    pub fn iterative_deepening(&mut self, pos: &mut Position) -> bool {
        let main = self.w.is_mainthread();

        let mut last_best_move_pv: Vec<Move> = Vec::with_capacity(MAX_PLY as usize + 2);
        let mut last_best_move_depth = 0;
        let mut last_best_move_score = -VALUE_INFINITE;

        let mut iter_idx = 0;

        // The stack below the root holds sentinels; every frame knows its ply.
        let sentinel = &self.shared.continuation_history(0, 0)[NO_PIECE][0];
        for i in 1..=STACK_OFFSET {
            let frame = &mut self.st[STACK_OFFSET - i];
            frame.continuation_history = sentinel;
            frame.continuation_correction_history = (NO_PIECE, 0);
            frame.static_eval = VALUE_NONE;
        }
        for i in 0..=(MAX_PLY as usize + 2) {
            self.st[STACK_OFFSET + i].ply = crate::infra::to_i32(i);
        }
        self.st[STACK_OFFSET].pv_set = true;

        if let Some(manager) = self.w.manager.as_mut() {
            let fill = if manager.best_previous_score == VALUE_INFINITE {
                VALUE_ZERO
            } else {
                manager.best_previous_score
            };
            manager.iter_value = [fill; 4];
        }

        let multi_pv = self.w.multi_pv.min(self.w.root_moves.len());

        let mut search_again_counter = 0;
        let mut total_effort: u64 = 0;
        let mut uci_pv_sent = false;

        self.w.age_histories();

        // Iterative deepening loop until requested to stop or the target depth is reached
        while self.w.root_depth + 1 < MAX_PLY
            && !self.signals.stop.load(Ordering::Relaxed)
            && !(self.w.limits.depth != 0 && main && self.w.root_depth >= self.w.limits.depth)
        {
            self.w.root_depth += 1;
            let root_depth = self.w.root_depth;

            // Not intended for playing strength.
            let seek_mate_threshold = 750 + 220_000 / (root_depth * root_depth);

            if main {
                uci_pv_sent = false;
            }

            // Save the last iteration's scores before the first PV line is searched.
            for (i, rm) in self.w.root_moves.iter_mut().enumerate() {
                rm.previous_score = rm.score;
                rm.previous_pv.clone_from(&rm.pv);
                rm.previous_score_exact = i < multi_pv;
            }

            let mut pv_first = 0;
            self.w.pv_last = 0;

            if !self.signals.increase_depth.load(Ordering::Relaxed) {
                search_again_counter += 1;
            }

            // MultiPV loop: we perform a full root search for each PV line
            self.w.pv_idx = 0;
            while self.w.pv_idx < multi_pv {
                let pv_idx = self.w.pv_idx;
                if pv_idx == self.w.pv_last {
                    pv_first = self.w.pv_last;
                    self.w.pv_last += 1;
                    while self.w.pv_last < self.w.root_moves.len() {
                        if self.w.root_moves[self.w.pv_last].tb_rank
                            != self.w.root_moves[pv_first].tb_rank
                        {
                            break;
                        }
                        self.w.pv_last += 1;
                    }
                }

                let previous_pv = &self.w.root_moves[pv_idx].previous_pv;
                self.w.last_iteration_idx_pv.assign(previous_pv);

                // Reset UCI info selDepth for each depth and each PV line
                self.w.sel_depth = 0;

                // Reset aspiration window starting size
                let mut delta = P.asp_delta()
                    + crate::infra::to_i32(self.w.thread_idx % 8)
                    + self.w.root_moves[pv_idx].mean_squared_score.abs() / P.asp_delta_mss_div();
                let avg = self.w.root_moves[pv_idx].average_score;
                let mut alpha = (avg - delta).max(-VALUE_INFINITE);
                let mut beta = (avg + delta).min(VALUE_INFINITE);

                let previous_score = self.w.root_moves[pv_idx].previous_score;
                self.w.seek_mate = previous_score != -VALUE_INFINITE
                    && previous_score.abs() >= seek_mate_threshold;

                // Start with a small aspiration window and, in the case of a fail
                // high/low, enlarge the window progressively.
                let mut failed_high_cnt = 0;
                loop {
                    // Ensure at least one effective increment for every four
                    // searchAgain steps.
                    let adjusted_depth =
                        (root_depth - failed_high_cnt - 3 * (search_again_counter + 1) / 4).max(1);
                    let best_value =
                        self.search::<ROOT>(pos, STACK_OFFSET, alpha, beta, adjusted_depth, false);

                    // Bring the best move to the front, stably.
                    let pv_last = self.w.pv_last;
                    stable_sort_root_moves(&mut self.w.root_moves[pv_idx..pv_last]);

                    if self.signals.stop.load(Ordering::Relaxed) {
                        break;
                    }

                    // When failing high/low give some update before a re-search.
                    if main
                        && multi_pv == 1
                        && (best_value <= alpha || best_value >= beta)
                        && self.w.nodes() > NODES_LIMIT_OUTPUT
                    {
                        self.output_pv(pos, root_depth);
                    }

                    if best_value <= alpha {
                        beta = alpha;
                        alpha = (best_value - delta).max(-VALUE_INFINITE);

                        failed_high_cnt = 0;
                        if let Some(manager) = self.w.manager.as_mut() {
                            manager.stop_on_ponderhit = false;
                        }
                    } else if best_value >= beta {
                        alpha = (beta - delta).max(alpha);
                        beta = (best_value + delta).min(VALUE_INFINITE);
                        failed_high_cnt += 1;
                    } else {
                        break;
                    }

                    delta += P.asp_growth() * delta / 128;

                    debug_assert!(alpha >= -VALUE_INFINITE && beta <= VALUE_INFINITE);
                }

                if self.signals.stop.load(Ordering::Relaxed) && pv_idx != 0 {
                    self.repair_aborted_line(pv_idx, multi_pv);
                }

                if multi_pv > 1 {
                    // Without tablebases at the root the lines sort by score.
                    stable_sort_root_moves(&mut self.w.root_moves[pv_first..=pv_idx]);
                }

                // Having sorted the PV lines searched so far, we update the GUI
                if main
                    && !self.signals.stop.load(Ordering::Relaxed)
                    && (pv_idx + 1 == multi_pv || self.w.nodes() > NODES_LIMIT_OUTPUT)
                {
                    self.output_pv(pos, root_depth);
                    uci_pv_sent = pv_idx + 1 == multi_pv;
                }

                if main && pv_idx == 0 {
                    total_effort = self.w.nodes();
                }

                if self.signals.stop.load(Ordering::Relaxed) {
                    break;
                }
                self.w.pv_idx += 1;
            }

            let stopped = self.signals.stop.load(Ordering::Relaxed);
            let rm0 = &self.w.root_moves[0];
            let forgotten_mate = last_best_move_score != -VALUE_INFINITE
                && is_mate_or_mated(last_best_move_score)
                && (rm0.score.abs() < last_best_move_score.abs() || rm0.is_inexact());

            if !stopped {
                if last_best_move_pv.is_empty() || last_best_move_pv[0] != rm0.pv[0] {
                    last_best_move_depth = root_depth;
                }

                // Do not replace (shorter) mate scores from a previous iteration
                if !forgotten_mate {
                    last_best_move_pv.clone_from(&rm0.pv);
                    last_best_move_score = rm0.score;
                }
            }

            let aborted_loss_search = stopped && self.w.pv_idx == 0 && rm0.is_exact_loss();

            // An exact mated-in or tablebase-loss score from an aborted search,
            // or a mate a completed iteration lost, rolls back to the last one.
            if aborted_loss_search || (rm0.score != -VALUE_INFINITE && forgotten_mate) {
                if !last_best_move_pv.is_empty() {
                    let first = last_best_move_pv[0];
                    if let Some(index) = self.w.root_moves.iter().position(|rm| rm.pv[0] == first) {
                        self.w.root_moves[..=index].rotate_right(1);
                    }
                    let rm = &mut self.w.root_moves[0];
                    rm.score = last_best_move_score;
                    rm.uci_score = last_best_move_score;
                    rm.pv.clone_from(&last_best_move_pv);
                    rm.unset_inexact();

                    if main {
                        uci_pv_sent = false;
                    }
                } else if aborted_loss_search {
                    self.w.root_moves[0].inexact_lower = true;
                }
            }

            // Have we found a "mate in x" after a completed iteration?
            let score0 = self.w.root_moves[0].score;
            if self.w.limits.mate != 0
                && !self.signals.stop.load(Ordering::Relaxed)
                && is_mate_or_mated(score0)
                && VALUE_MATE - score0.abs() <= 2 * self.w.limits.mate
            {
                self.signals.stop.store(true, Ordering::Relaxed);
            }

            if !main {
                continue;
            }

            // The clock's decision whether to start another iteration hooks
            // in here; it reads the effort, the last best move's depth and
            // the averages kept above.
            let _ = (total_effort, last_best_move_depth);

            if let Some(manager) = self.w.manager.as_mut() {
                manager.iter_value[iter_idx] = self.w.root_moves[0].score;
            }
            iter_idx = (iter_idx + 1) & 3;
        }

        if !main {
            return false;
        }

        if let Some(manager) = self.w.manager.as_mut() {
            manager.previous_time_reduction = 1.0;
        }

        uci_pv_sent
    }

    /// An aborted MultiPV line must not spoil a proven loss of an earlier
    /// line, nor keep an exact loss score it did not finish proving.
    fn repair_aborted_line(&mut self, pv_idx: usize, multi_pv: usize) {
        let prev_score = self.w.root_moves[pv_idx - 1].score;
        let overtakes = {
            let (head, tail) = self.w.root_moves.split_at(pv_idx);
            tail[0].sorts_before(&head[pv_idx - 1])
        };
        let rm = &mut self.w.root_moves[pv_idx];
        if (is_loss(prev_score) && overtakes) || rm.is_exact_loss() {
            if rm.previous_score != -VALUE_INFINITE
                && rm.previous_score_exact
                && rm.previous_score <= prev_score
            {
                rm.score = rm.previous_score;
                rm.uci_score = rm.previous_score;
                rm.previous_score = -VALUE_INFINITE;
                rm.pv.clone_from(&rm.previous_pv);
                rm.unset_inexact();
            } else {
                if is_loss(prev_score) {
                    rm.score = prev_score;
                    rm.uci_score = prev_score;
                    rm.previous_score = -VALUE_INFINITE;
                    rm.pv.truncate(1);
                    rm.inexact_upper = true;
                } else {
                    rm.inexact_upper = false;
                }
                rm.inexact_lower = !rm.inexact_upper;
            }
        }

        // Finally, we mark all loss scores from partially searched moves as inexact.
        for rm in &mut self.w.root_moves[pv_idx + 1..multi_pv] {
            if rm.is_exact_loss() {
                rm.inexact_lower = true;
            }
        }
    }

    /// The root's bookkeeping after a move's search: its effort, its
    /// running averages, and its score and variation when it is the PV
    /// move or a new best.
    pub(super) fn update_root_move(
        &mut self,
        m: Move,
        value: Value,
        alpha: Value,
        beta: Value,
        move_count: i32,
        node_count: u64,
        ss: usize,
    ) {
        let nodes = self.w.nodes();
        let sel_depth = self.w.sel_depth;
        let pv_idx = self.w.pv_idx;
        let child_pv_set = self.st[ss + 1].pv_set;
        let Some(index) = self.w.root_moves.iter().position(|rm| rm.pv[0] == m) else {
            debug_assert!(false, "a searched root move is in the list");
            return;
        };
        let (root_moves, pvs) = (&mut self.w.root_moves, &self.w.pvs);
        let rm = &mut root_moves[index];

        rm.effort += nodes - node_count;

        let n = nodes - node_count;
        let e_prev = (rm.effort - n).max(1);

        // Exponential moving average parameters for root move
        const SCALE: u64 = 32;
        const CHI_NUMERATOR: u64 = 3;
        const CHI_DENOMINATOR: u64 = 2;
        let min_weight = u64::try_from(P.avg_min_weight()).unwrap_or(0);
        let max_weight = u64::try_from(P.avg_max_weight()).unwrap_or(0);

        let w = ((SCALE * n * CHI_DENOMINATOR) / (n * CHI_DENOMINATOR + CHI_NUMERATOR * e_prev))
            .clamp(min_weight, max_weight);
        let w_mss = w.min(u64::try_from(P.avg_mss_max_weight()).unwrap_or(0));
        let v2 = i64::from(value) * i64::from(value.abs());
        let (w, w_mss, scale) = (
            i64::try_from(w).unwrap_or(0),
            i64::try_from(w_mss).unwrap_or(0),
            i64::try_from(SCALE).unwrap_or(0),
        );

        rm.average_score = if rm.average_score == -VALUE_INFINITE {
            value
        } else {
            weighted_average(i64::from(value), i64::from(rm.average_score), w, scale)
        };

        rm.mean_squared_score = if rm.mean_squared_score == MEAN_SQUARED_NONE {
            value * value.abs()
        } else {
            weighted_average(v2, i64::from(rm.mean_squared_score), w_mss, scale)
        };

        // PV move or new best move?
        if move_count == 1 || value > alpha {
            rm.score = value;
            rm.uci_score = value;
            rm.sel_depth = sel_depth;
            rm.unset_inexact();

            if value >= beta {
                rm.inexact_lower = true;
                rm.uci_score = beta;
            } else if value <= alpha {
                rm.inexact_upper = true;
                rm.uci_score = alpha;
            }

            rm.pv.truncate(1);
            debug_assert!(child_pv_set);
            if child_pv_set {
                rm.pv.extend_from_slice(pvs[1].as_slice());
            }

            // How often the best move changed, for the clock; the first line only.
            if move_count > 1 && pv_idx == 0 {
                let changes = self.w.best_move_changes.load(Ordering::Relaxed);
                self.w
                    .best_move_changes
                    .store(changes + 1, Ordering::Relaxed);
            }
        } else {
            // All other moves but the PV are set to the lowest value; the
            // stable sort keeps their order.
            rm.score = -VALUE_INFINITE;
        }
    }

    /// A ponder move for a one-move variation, from the table.
    fn extract_ponder_from_tt(&mut self, pos: &mut Position) -> bool {
        let first = self.w.root_moves[0].pv[0];
        let gives_check = pos.gives_check(first);
        pos.do_move(first, gives_check);

        if !pos.is_draw(1) {
            let (tt_hit, tt_data, _) = self.tt.probe(pos.key());
            if tt_hit
                && !tt_data.mv.is_null()
                && let Some(m) = pos.tt_move(tt_data.mv)
            {
                self.w.root_moves[0].pv.push(m);
            }
        }

        pos.undo_move(first);
        self.w.root_moves[0].pv.len() > 1
    }

    /// The `info` lines of the MultiPV lines at `depth`.
    pub fn output_pv(&mut self, pos: &Position, depth: i32) {
        let Some(sink) = self.sink else {
            return;
        };
        let nodes = self.w.nodes();
        let multi_pv = self.w.multi_pv.min(self.w.root_moves.len());
        let tb_hits = self.w.tb_hits.load(Ordering::Relaxed);
        let elapsed = self
            .w
            .manager
            .as_ref()
            .map_or(1, |manager| manager.tm.elapsed_time().max(1));
        let hashfull = self.tt.hashfull(0);
        let material = crate::search::score_material(pos.board());

        for (i, rm) in self.w.root_moves.iter().take(multi_pv).enumerate() {
            let use_previous_score = rm.score == -VALUE_INFINITE;

            if depth == 1 && use_previous_score && i > 0 {
                continue;
            }

            let d = if use_previous_score {
                (depth - 1).max(1)
            } else {
                depth
            };
            let mut v = if use_previous_score {
                rm.previous_score
            } else {
                rm.uci_score
            };
            if v == -VALUE_INFINITE {
                v = VALUE_ZERO;
            }

            let bound = if use_previous_score {
                ScoreBound::Exact
            } else if rm.inexact_lower {
                ScoreBound::Lower
            } else if rm.inexact_upper {
                ScoreBound::Upper
            } else {
                ScoreBound::Exact
            };
            let pv = if use_previous_score {
                &rm.previous_pv
            } else {
                &rm.pv
            };

            sink.report(&InfoReport::Iteration(InfoRecord {
                depth: crate::infra::to_usize(d),
                seldepth: crate::infra::to_usize(rm.sel_depth),
                multipv: i + 1,
                score: display_score(v),
                bound,
                nodes,
                hashfull: crate::infra::to_usize(hashfull),
                tb_hits,
                elapsed_ms: u128::try_from(elapsed).unwrap_or(1),
                pv,
                material,
                show_wdl: false,
            }));
        }
    }
}

/// `(new * w + old * (scale - w)) / scale` as the donor computes it, with
/// an unsigned weight: a negative sum wraps, and the unsigned division
/// floors it.
pub(super) fn weighted_average(new: i64, old: i64, w: i64, scale: i64) -> i32 {
    to_int((new * w + old * (scale - w)).div_euclid(scale))
}

/// A score as Rarog's `info` line prints it: mates in Rarog's mate band,
/// everything else as it stands.
fn display_score(v: Value) -> i32 {
    if is_mate(v) || is_mated(v) {
        v
    } else {
        v.clamp(-(VALUE_MATE - MAX_PLY) + 1, VALUE_MATE - MAX_PLY - 1)
    }
}
