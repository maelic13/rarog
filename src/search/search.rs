//! The search proper: the alpha-beta search of the main tree, quiescence,
//! and the statistics both update. Stockfish's `search.cpp` step for step,
//! in its order: every condition, rounding and short-circuit of the donor
//! is kept, because each can change the tree.

use std::sync::atomic::Ordering;

use crate::board::{Color, FixedList, Move};
use crate::search::{InfoSink, SearchEvent};

use super::history::{
    CORRECTION_HISTORY_LIMIT, LOW_PLY_HISTORY_SIZE, PieceToHistory, SharedHistories,
};
use super::movepick::{MovePicker, PickerTables, capture_index};
use super::params::P;
use super::position::{
    ALL_PIECES, MOVE_NONE, MOVE_NULL, MoveType, NO_PIECE, PAWN, Position, is_ok, move_type, sf_raw,
    sf_to, type_of,
};
use super::tt::TranspositionTable;
use super::types::{
    Bound, DEPTH_QS, DEPTH_UNSEARCHED, Depth, MAX_PLY, PIECE_VALUE, VALUE_DRAW, VALUE_INFINITE,
    VALUE_NONE, VALUE_TB_LOSS_IN_MAX_PLY, VALUE_TB_WIN_IN_MAX_PLY, VALUE_ZERO, Value, is_decisive,
    is_loss, is_valid, is_win, mate_in, mated_in, value_from_tt, value_to_tt,
};
use super::worker::{STACK_OFFSET, STACK_SIZE, Signals, Stack, Worker, value_draw};

/// The node types, Stockfish's template parameter.
pub const NON_PV: u8 = 0;
pub const PV: u8 = 1;
pub const ROOT: u8 = 2;

/// The most moves of each kind a node remembers for its statistics.
const SEARCHEDLIST_CAPACITY: usize = 32;

/// A short list of moves on the stack, nothing written until pushed.
type SearchedList = FixedList<Move, SEARCHEDLIST_CAPACITY>;

/// The search's per-move node budget for output: beyond it the root
/// reports fail-high and fail-low lines and the move being searched.
pub const NODES_LIMIT_OUTPUT: u64 = 10_000_000;

/// The late-move-reduction divisor of a history score at `depth`.
#[inline(always)]
fn lmr_divisor(depth: Depth) -> i32 {
    let d = depth.min(P.lmr_hist_div_depth_cap());
    P.lmr_hist_div_base()
        + P.lmr_hist_div_mul() * (d - P.lmr_hist_div_a()) * (d - P.lmr_hist_div_b())
}

/// The correction history's adjustment of a static evaluation, kept out of
/// the tablebase range.
#[inline(always)]
fn to_corrected_static_eval(v: Value, cv: i32) -> Value {
    (v + cv / P.corr_eval_div()).clamp(VALUE_TB_LOSS_IN_MAX_PLY + 1, VALUE_TB_WIN_IN_MAX_PLY - 1)
}

/// One search over the tables it shares: a worker, the transposition table,
/// the shared histories and the signals, with the stack of plies.
pub struct Search<'a> {
    pub w: &'a mut Worker,
    pub tt: &'a TranspositionTable,
    pub shared: &'a SharedHistories,
    pub signals: &'a Signals,
    pub st: [Stack<'a>; STACK_SIZE],
    /// Asked every so many nodes on the main thread for the engine's
    /// commands: `stop`, `quit` or `ponderhit`.
    pub poll: &'a mut dyn FnMut() -> SearchEvent,
    /// Where the main thread reports; helpers report nowhere.
    pub sink: Option<&'a dyn InfoSink>,
}

/// Writes one trace line when the search is traced; nothing otherwise.
macro_rules! trace {
    ($s:expr, $($arg:tt)*) => {
        #[cfg(feature = "search-trace")]
        if let Some(out) = $s.w.trace.as_mut() {
            let _ = std::io::Write::write_fmt(out, format_args!("{}\n", format_args!($($arg)*)));
        }
    };
}

/// C++'s conversion of a 64-bit integer to `int`: modulo 2^32. Every value
/// the search converts fits.
#[inline(always)]
pub(super) fn to_int(v: i64) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "C++'s int64-to-int conversion, exact for every value converted"
    )]
    {
        v as i32
    }
}

impl<'a> Search<'a> {
    pub fn new(
        w: &'a mut Worker,
        tt: &'a TranspositionTable,
        shared: &'a SharedHistories,
        signals: &'a Signals,
        poll: &'a mut dyn FnMut() -> SearchEvent,
        sink: Option<&'a dyn InfoSink>,
    ) -> Self {
        let sentinel = Self::sentinel_row(shared);
        Self {
            w,
            tt,
            shared,
            signals,
            st: [Stack::zeroed(sentinel); STACK_SIZE],
            poll,
            sink,
        }
    }

    /// The continuation row below the root and after a null move: the
    /// table's own row of no piece on a1.
    #[inline(always)]
    fn sentinel_row(shared: &'a SharedHistories) -> &'a PieceToHistory {
        &shared.continuation_history(0, 0)[NO_PIECE][0]
    }

    #[inline(always)]
    fn nodes(&self) -> u64 {
        self.w.nodes()
    }

    #[inline(always)]
    fn stopped(&self) -> bool {
        self.signals.stop.load(Ordering::Relaxed)
    }

    #[inline(always)]
    fn picker_tables(&self) -> PickerTables<'_> {
        PickerTables {
            main_history: &self.w.main_history,
            low_ply_history: &self.w.low_ply_history,
            capture_history: &self.w.capture_history,
            shared: self.shared,
        }
    }

    /// The thread's continuation correction entry `[pc][to]` of the row
    /// the frame `ss` chose.
    #[inline(always)]
    fn cont_corr(&self, ss: usize, pc: usize, to: usize) -> i32 {
        let (a, b) = self.st[ss].continuation_correction_history;
        self.w.continuation_correction_history[a][b][pc][to].get()
    }

    #[inline(always)]
    fn cont_corr_update(&mut self, ss: usize, pc: usize, to: usize, bonus: i32) {
        let (a, b) = self.st[ss].continuation_correction_history;
        self.w.continuation_correction_history[a][b][pc][to].update(bonus);
    }

    fn correction_value(&self, pos: &Position, ss: usize) -> i32 {
        let m = self.st[ss - 1].current_move;
        let shared = self.shared;
        let pcv =
            shared.pawn_correction_entry(pos.pawn_key()).pawn[usize::from(pos.has_queen())].get();
        let micv = shared
            .minor_piece_correction_entry(pos.minor_piece_key())
            .minor
            .get();
        let wnpcv = shared
            .nonpawn_correction_entry(pos.non_pawn_key(Color::White))
            .non_pawn_white
            .get();
        let bnpcv = shared
            .nonpawn_correction_entry(pos.non_pawn_key(Color::Black))
            .non_pawn_black
            .get();
        let cntcv = if is_ok(m) {
            let to = sf_to(m);
            let pc = pos.piece_on(to);
            let to = to.index();
            P.corr_cont2_weight() * self.cont_corr(ss - 2, pc, to)
                + P.corr_cont4_weight() * self.cont_corr(ss - 4, pc, to)
                + P.corr_cont6_weight() * self.cont_corr(ss - 6, pc, to)
        } else {
            P.corr_cont_none()
        };
        P.corr_pawn_weight() * pcv
            + P.corr_minor_weight() * micv
            + P.corr_non_pawn_weight() * (wnpcv + bnpcv)
            + cntcv
    }

    fn update_correction_history(&mut self, pos: &Position, ss: usize, bonus: i32) {
        let m = self.st[ss - 1].current_move;
        let non_pawn_weight = P.corr_update_non_pawn();
        let shared = self.shared;
        shared.pawn_correction_entry(pos.pawn_key()).pawn[usize::from(pos.has_queen())]
            .update(bonus);
        shared
            .minor_piece_correction_entry(pos.minor_piece_key())
            .minor
            .update(bonus * P.corr_update_minor() / 128);
        shared
            .nonpawn_correction_entry(pos.non_pawn_key(Color::White))
            .non_pawn_white
            .update(bonus * non_pawn_weight / 128);
        shared
            .nonpawn_correction_entry(pos.non_pawn_key(Color::Black))
            .non_pawn_black
            .update(bonus * non_pawn_weight / 128);

        if is_ok(m) {
            let to = sf_to(m);
            let pc = pos.piece_on(to);
            let to = to.index();
            self.cont_corr_update(ss - 2, pc, to, bonus * P.corr_update_cont2() / 128);
            self.cont_corr_update(ss - 4, pc, to, bonus * P.corr_update_cont4() / 128);
            self.cont_corr_update(ss - 6, pc, to, bonus * P.corr_update_cont6() / 128);
        }
    }

    /// Long shuffling: the side to move keeps moving one piece back and
    /// forth deep in the tree, with the fifty-move counter high.
    fn is_shuffling(&self, m: Move, ss: usize, pos: &Position) -> bool {
        if pos.capture_stage(m) || pos.rule50_count() < 10 {
            return false;
        }
        if pos.rep_window() < 6 || self.st[ss].ply < 20 {
            return false;
        }
        m.from_sq() == sf_to(self.st[ss - 2].current_move)
            && self.st[ss - 2].current_move.from_sq() == sf_to(self.st[ss - 4].current_move)
    }

    /// The static evaluation: Rarog's evaluation scaled by `HceScale`, then
    /// Stockfish's own scaling by material and the fifty-move counter.
    pub fn evaluate(&mut self, pos: &Position) -> Value {
        let raw = self.w.evaluator.evaluate(pos.board());
        let scaled = i64::from(raw) * i64::from(self.w.hce_scale) / 1024;
        let nnue = to_int(scaled.clamp(
            i64::from(VALUE_TB_LOSS_IN_MAX_PLY + 1),
            i64::from(VALUE_TB_WIN_IN_MAX_PLY - 1),
        ));
        scale_evaluation(nnue, pos)
    }

    pub fn do_move(
        &mut self,
        pos: &mut Position,
        m: Move,
        gives_check: bool,
        capture: bool,
        ss: usize,
    ) {
        // The child's table entry loads while the move is made.
        self.tt.prefetch(pos.prefetch_key(m));

        let pc = pos.moved_piece(m);
        let to = sf_to(m).index();

        if capture {
            self.st[ss].capture_entry = capture_index(pos, m, pos.threats_by(ALL_PIECES));
        }

        let nodes = self.w.nodes.load(Ordering::Relaxed);
        self.w.nodes.store(nodes + 1, Ordering::Relaxed);

        pos.do_move(m, gives_check);
        // The hint is a guess for castling, en passant and promotions.
        self.tt.prefetch(pos.key());

        let in_check = usize::from(self.st[ss].in_check);
        let shared = self.shared;
        self.st[ss].current_move = m;
        self.st[ss].continuation_history =
            &shared.continuation_history(in_check, usize::from(capture))[pc][to];
        self.st[ss].continuation_correction_history = (pc, to);
    }

    fn do_null_move(&mut self, pos: &mut Position, ss: usize) {
        pos.do_null_move();
        self.st[ss].current_move = MOVE_NULL;
        self.st[ss].continuation_history = Self::sentinel_row(self.shared);
        self.st[ss].continuation_correction_history = (NO_PIECE, 0);
    }

    #[inline(always)]
    fn undo_move(pos: &mut Position, m: Move) {
        pos.undo_move(m);
    }

    #[inline(always)]
    fn reduction(&self, improving: bool, d: Depth, mn: i32) -> i32 {
        let reduction_scale = self.w.reductions[crate::infra::to_usize(d)]
            * self.w.reductions[crate::infra::to_usize(mn)];
        reduction_scale
            + i32::from(!improving) * reduction_scale * P.lmr_not_improving() / 512
            + P.lmr_base()
    }

    /// The clock's and the engine's check, every few hundred calls on the
    /// main thread (`super::manager`).
    #[inline(always)]
    fn check_time(&mut self) {
        self.check_time_manager();
    }

    /// The main search of a node at ply `ss - STACK_OFFSET` of `NT`.
    pub fn search<const NT: u8>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        alpha: Value,
        beta: Value,
        depth: Depth,
        cut_node: bool,
    ) -> Value {
        #[cfg(feature = "search-trace")]
        if self.w.trace.is_some() && self.w.thread_idx == 0 {
            if depth <= 0 {
                return if NT != NON_PV {
                    self.qsearch::<true>(pos, ss, alpha, beta)
                } else {
                    self.qsearch::<false>(pos, ss, alpha, beta)
                };
            }
            let kind = match NT {
                ROOT => 'R',
                PV => 'P',
                _ if cut_node => 'C',
                _ => 'A',
            };
            let excluded = self.st[ss].excluded_move;
            trace!(
                self,
                "N {} {} {} {} {:016x} {} {} {}",
                self.st[ss].ply,
                depth,
                alpha,
                beta,
                pos.raw_key(),
                kind,
                i32::from(pos.checkers().any()),
                trace_move(excluded)
            );
            let saved = self.st[ss].oracle_best;
            self.st[ss].oracle_best = MOVE_NONE;
            let v = self.search_node::<NT>(pos, ss, alpha, beta, depth, cut_node);
            let best = self.st[ss].oracle_best;
            trace!(self, "X {} {} {}", self.st[ss].ply, v, trace_move(best));
            self.st[ss].oracle_best = saved;
            return v;
        }
        self.search_node::<NT>(pos, ss, alpha, beta, depth, cut_node)
    }

    /// Quiescence search of a node at ply `ss - STACK_OFFSET`.
    pub fn qsearch<const PV_NODE: bool>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        alpha: Value,
        beta: Value,
    ) -> Value {
        #[cfg(feature = "search-trace")]
        if self.w.trace.is_some() && self.w.thread_idx == 0 {
            trace!(
                self,
                "N {} 0 {} {} {:016x} {} {} 0000",
                self.st[ss].ply,
                alpha,
                beta,
                pos.raw_key(),
                if PV_NODE { 'Q' } else { 'q' },
                i32::from(pos.checkers().any())
            );
            let saved = self.st[ss].oracle_best;
            self.st[ss].oracle_best = MOVE_NONE;
            let v = self.qsearch_node::<PV_NODE>(pos, ss, alpha, beta);
            let best = self.st[ss].oracle_best;
            trace!(self, "X {} {} {}", self.st[ss].ply, v, trace_move(best));
            self.st[ss].oracle_best = saved;
            return v;
        }
        self.qsearch_node::<PV_NODE>(pos, ss, alpha, beta)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the donor's search is one function, kept step for step"
    )]
    fn search_node<const NT: u8>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        mut alpha: Value,
        mut beta: Value,
        mut depth: Depth,
        cut_node: bool,
    ) -> Value {
        let pv_node = NT != NON_PV;
        let root_node = NT == ROOT;
        let all_node = !(pv_node || cut_node);

        // Dive into quiescence search when the depth reaches zero
        if depth <= 0 {
            return if pv_node {
                self.qsearch::<true>(pos, ss, alpha, beta)
            } else {
                self.qsearch::<false>(pos, ss, alpha, beta)
            };
        }

        // Limit the depth if extensions made it too large
        depth = depth.min(MAX_PLY - 1);

        let ply = self.st[ss].ply;

        // Check if we have an upcoming move that draws by repetition
        if !root_node && alpha < VALUE_DRAW && pos.upcoming_repetition(ply) {
            alpha = value_draw(self.nodes());
            if alpha >= beta {
                return alpha;
            }
        }

        debug_assert!(-VALUE_INFINITE <= alpha && alpha < beta && beta <= VALUE_INFINITE);
        debug_assert!(pv_node || alpha == beta - 1);
        debug_assert!(0 < depth && depth < MAX_PLY);
        debug_assert!(!(pv_node && cut_node));

        let mut captures_searched = SearchedList::new();
        let mut quiets_searched = SearchedList::new();

        // Step 1. Initialize node
        self.st[ss].in_check = pos.checkers().any();
        let in_check = self.st[ss].in_check;
        let prior_capture = pos.captured_piece() != NO_PIECE;
        let us = pos.side_to_move();
        self.st[ss].move_count = 0;
        let mut best_value = -VALUE_INFINITE;
        // Tablebase probes lower it at PV nodes.
        let mut max_value = VALUE_INFINITE;

        self.st[ss].follow_pv = root_node
            || (self.st[ss - 1].follow_pv
                && (crate::infra::to_usize(ply - 1) < self.w.last_iteration_idx_pv.len()
                    && self.st[ss - 1].current_move
                        == self.w.last_iteration_idx_pv.as_slice()
                            [crate::infra::to_usize(ply - 1)]));

        // Check for the available remaining time
        if self.w.is_mainthread() {
            self.check_time();
        }

        // Used to send selDepth info to GUI (selDepth counts from 1, ply from 0)
        if pv_node && self.w.sel_depth < ply + 1 {
            self.w.sel_depth = ply + 1;
        }

        if !root_node {
            // Step 2. Check for aborted search or immediate draw. Dead
            // material is Rarog's addition, here and in quiescence:
            // Stockfish leaves it to the evaluation, and Rarog's reads the
            // tempo there, with the correction on top.
            if self.stopped() || pos.is_draw(ply) || pos.is_dead_material() || ply >= MAX_PLY {
                return if ply >= MAX_PLY && !in_check {
                    self.evaluate(pos)
                } else {
                    value_draw(self.nodes())
                };
            }

            // Step 3. Mate distance pruning
            alpha = mated_in(ply).max(alpha);
            beta = mate_in(ply + 1).min(beta);
            if alpha >= beta {
                return alpha;
            }
        }

        let prev_move = self.st[ss - 1].current_move;
        let prev_sq = is_ok(prev_move).then(|| sf_to(prev_move));
        let mut best_move = MOVE_NONE;
        let prior_reduction = self.st[ss - 1].reduction;
        self.st[ss - 1].reduction = 0;
        self.st[ss].stat_score = 0;
        self.st[ss + 2].cutoff_cnt = 0;
        self.st[ss + 1].prior_nmp_fail_high = 0;

        let correction_value = self.correction_value(pos, ss);

        // Step 4. Transposition table lookup
        let excluded_move = self.st[ss].excluded_move;
        let pos_key = pos.key();
        let tt = self.tt;
        let (tt_hit, mut tt_data, tt_writer) = tt.probe(pos_key);

        self.st[ss].tt_hit = tt_hit;
        // Whether the transposition move is legal here, asked once a node.
        let tt_legal;
        (tt_data.mv, tt_legal) = if root_node {
            let m = self.w.root_moves[self.w.pv_idx].pv[0];
            (m, pos.legal(m))
        } else if tt_hit {
            canonical_tt_move(pos, tt_data.mv)
        } else {
            (MOVE_NONE, false)
        };
        tt_data.value = if tt_hit {
            value_from_tt(tt_data.value, ply, pos.rule50_count())
        } else {
            VALUE_NONE
        };
        self.st[ss].tt_pv = if excluded_move.is_null() {
            pv_node || (tt_hit && tt_data.is_pv)
        } else {
            self.st[ss].tt_pv
        };
        let tt_capture = !tt_data.mv.is_null() && pos.capture_stage(tt_data.mv);

        // Step 5. Static evaluation of the position
        let mut unadjusted_static_eval = VALUE_NONE;
        let mut eval;

        if in_check {
            eval = self.st[ss - 2].static_eval;
            self.st[ss].static_eval = eval;
        } else if !excluded_move.is_null() {
            eval = self.st[ss].static_eval;
            unadjusted_static_eval = eval;
        } else if self.st[ss].tt_hit {
            unadjusted_static_eval = tt_data.eval;
            if !is_valid(unadjusted_static_eval) {
                unadjusted_static_eval = self.evaluate(pos);
            }
            eval = to_corrected_static_eval(unadjusted_static_eval, correction_value);
            self.st[ss].static_eval = eval;

            // ttValue can be used as a better position evaluation
            if is_valid(tt_data.value)
                && tt_data.bound.includes(if tt_data.value > eval {
                    Bound::Lower
                } else {
                    Bound::Upper
                })
            {
                eval = tt_data.value;
            }
        } else {
            unadjusted_static_eval = self.evaluate(pos);
            eval = to_corrected_static_eval(unadjusted_static_eval, correction_value);
            self.st[ss].static_eval = eval;

            // Static evaluation is saved as it was before adjustment by correction history
            tt_writer.write(
                pos_key,
                VALUE_NONE,
                self.st[ss].tt_pv,
                Bound::None,
                DEPTH_UNSEARCHED,
                MOVE_NONE,
                unadjusted_static_eval,
                tt.generation(),
            );
        }

        trace!(
            self,
            "E {} {} {}", ply, self.st[ss].static_eval, unadjusted_static_eval
        );

        let static_eval = self.st[ss].static_eval;
        let mut improving = static_eval > self.st[ss - 2].static_eval;
        let opponent_worsening = static_eval > -self.st[ss - 1].static_eval;

        // Hindsight adjustment of reductions based on static evaluation difference
        if prior_reduction >= P.hindsight_extend_reduction() && !opponent_worsening {
            depth += 1;
        }
        if prior_reduction >= P.hindsight_cut_reduction()
            && depth >= 2
            && static_eval + self.st[ss - 1].static_eval > P.hindsight_eval_sum()
        {
            depth -= 1;
        }

        // Step 6. Early TT cutoff at non-PV nodes
        if !pv_node
            && excluded_move.is_null()
            && is_valid(tt_data.value)
            && tt_data.depth > depth - i32::from(tt_data.value <= beta)
        {
            // Case A: TT entry can produce a cutoff
            if tt_data.bound.includes(if tt_data.value >= beta {
                Bound::Lower
            } else {
                Bound::Upper
            }) && (cut_node == (tt_data.value >= beta) || depth > P.tt_cutoff_any_node_depth())
            {
                if !tt_data.mv.is_null() && tt_data.value >= beta {
                    // Bonus for a quiet ttMove that fails high
                    if !tt_capture {
                        self.update_quiet_histories(
                            pos,
                            ss,
                            tt_data.mv,
                            P.tt_cutoff_quiet_bonus() * depth,
                        );
                    }

                    // Extra penalty for early quiet moves of the previous ply
                    if let Some(prev_sq) = prev_sq
                        && self.st[ss - 1].move_count < P.tt_cutoff_prev_move_count()
                        && !prior_capture
                    {
                        self.update_continuation_histories(
                            ss - 1,
                            pos.piece_on(prev_sq),
                            prev_sq.index(),
                            P.tt_cutoff_prev_malus(),
                        );
                    }
                }

                // Partial workaround for the graph history interaction problem.
                if pos.rule50_count() < P.tt_cutoff_max_rule50() {
                    if depth >= P.tt_cutoff_verify_depth()
                        && !tt_data.mv.is_null()
                        && tt_legal
                        && !is_decisive(tt_data.value)
                    {
                        let gives_check = pos.gives_check(tt_data.mv);
                        pos.do_move(tt_data.mv, gives_check);
                        let next_pos_key = pos.key();
                        let (_, tt_data_next, _) = tt.probe(next_pos_key);
                        pos.undo_move(tt_data.mv);

                        // Check that the ttValue after the tt move would also trigger a cutoff
                        if !is_valid(tt_data_next.value) {
                            return tt_data.value;
                        }
                        if (tt_data.value >= beta) == (-tt_data_next.value >= beta) {
                            return tt_data.value;
                        }
                    } else {
                        return tt_data.value;
                    }
                }
            }
            // Case B: No cutoff, but depth was sufficient, so the bound points the wrong way.
            else if depth > P.tt_penalize_min_depth() {
                tt_writer.penalize(1);
            }
        }

        // Step 7. Tablebases probe
        if !root_node
            && excluded_move.is_null()
            && self.w.tb_config.cardinality != 0
            && let super::tb::TbProbe::Cutoff(value) = self.probe_tb::<NT>(
                pos,
                ss,
                depth,
                &mut alpha,
                beta,
                &mut best_value,
                &mut max_value,
                pos_key,
                &tt_writer,
            )
        {
            return value;
        }

        'moves_loop: {
            if in_check {
                break 'moves_loop;
            }

            // Use static evaluation difference to improve quiet move ordering
            if is_ok(prev_move) && !self.st[ss - 1].in_check && !prior_capture {
                let eval_diff = (-(self.st[ss - 1].static_eval + static_eval))
                    .clamp(P.eval_diff_min(), P.eval_diff_max())
                    + P.eval_diff_offset();
                self.w.main_history[(!us) as usize][sf_raw(prev_move)]
                    .update(eval_diff * P.eval_diff_main());
                if let Some(prev_sq) = prev_sq
                    && !tt_hit
                    && type_of(pos.piece_on(prev_sq)) != PAWN
                    && move_type(prev_move) != MoveType::Promotion
                {
                    self.shared.pawn_entry(pos.pawn_key())[pos.piece_on(prev_sq)][prev_sq.index()]
                        .update(eval_diff * P.eval_diff_pawn());
                }
            }

            // Step 8. Razoring
            if all_node && eval < alpha - P.razor_margin() * depth && !self.w.seek_mate {
                return self.qsearch::<false>(pos, ss, alpha, beta);
            }

            // Step 9. Futility pruning: child node
            if !self.st[ss].tt_pv
                && depth < (if self.w.seek_mate { 6 } else { 19 })
                && eval >= beta
                && (tt_data.mv.is_null() || tt_capture)
                && !is_loss(beta)
                && !is_win(eval)
            {
                let mut futility_mult =
                    (P.fut_mult_base() + depth * P.fut_mult_depth()).min(P.fut_mult_max());
                futility_mult -= P.fut_mult_no_tt_hit() * i32::from(!self.st[ss].tt_hit);

                let futility_margin = futility_mult * depth
                    - (P.fut_improving() * i32::from(improving)
                        + P.fut_opp_worsening() * i32::from(opponent_worsening))
                        * futility_mult
                        / 1024
                    + correction_value.abs() / P.fut_corr_div();

                if eval - futility_margin >= beta {
                    return (P.fut_return_beta() * beta + P.fut_return_eval() * eval) / 1024;
                }
            }

            // Step 10. Null move search with verification search
            if cut_node
                && static_eval + P.nmp_fail_high_bonus() * self.st[ss].prior_nmp_fail_high
                    >= beta - P.nmp_depth_mul() * depth - P.nmp_improving() * i32::from(improving)
                        + P.nmp_base()
                && excluded_move.is_null()
                && pos.non_pawn_material(us) != 0
                && ply >= self.w.nmp_min_ply
                && beta >= P.nmp_min_beta()
            {
                debug_assert!(prev_move != MOVE_NULL);

                // Null move dynamic reduction based on depth; odd threads reduce one ply less
                let mut r = P.nmp_r_base()
                    + depth / P.nmp_r_depth_div()
                    + ((static_eval - beta) / P.nmp_r_eval_div()).clamp(0, ply / 2)
                    - i32::from(self.w.thread_idx & 1 != 0);
                r -= i32::from(self.w.seek_mate) * r / 2;
                self.do_null_move(pos, ss);

                let null_value =
                    -self.search::<NON_PV>(pos, ss + 1, -beta, -beta + 1, depth - r, false);

                pos.undo_null_move();

                // Do not return unproven mate or TB scores
                if null_value >= beta && !is_win(null_value) {
                    if self.w.nmp_min_ply != 0 || depth < P.nmp_verify_depth() {
                        self.st[ss].prior_nmp_fail_high += 1;
                        return null_value;
                    }

                    debug_assert!(self.w.nmp_min_ply == 0);

                    // Do verification search at high depths, with null move pruning
                    // disabled until ply exceeds nmpMinPly.
                    self.w.nmp_min_ply = ply + 3 * (depth - r) / 4;

                    let v = self.search::<NON_PV>(pos, ss, beta - 1, beta, depth - r, false);

                    self.w.nmp_min_ply = 0;

                    if v >= beta {
                        self.st[ss].prior_nmp_fail_high += 1;
                        return null_value;
                    }
                }
                // If the null move search only just failed low, search the
                // rest of the node one ply shallower.
                else if null_value < beta && null_value >= beta - P.nmp_near_miss() && depth >= 2
                {
                    depth -= 1;
                }
            }

            improving |= self.st[ss].static_eval >= beta;

            // Step 11. Internal iterative reductions
            if !self.st[ss].follow_pv
                && !all_node
                && depth >= P.iir_min_depth()
                && tt_data.mv.is_null()
            {
                depth -= 1;
            }

            // Step 12. ProbCut
            let prob_cut_beta =
                beta + P.probcut_margin() - P.probcut_improving() * i32::from(improving);
            if depth >= P.probcut_min_depth()
                && !is_decisive(beta)
                && !(is_valid(tt_data.value) && tt_data.value < prob_cut_beta)
            {
                debug_assert!(prob_cut_beta < VALUE_INFINITE && prob_cut_beta > beta);

                let cont = [self.st[ss - 1].continuation_history; 6];
                let mut mp = MovePicker::new_probcut(
                    pos,
                    tt_data.mv,
                    tt_legal,
                    prob_cut_beta - self.st[ss].static_eval,
                    cont,
                );
                let prob_cut_depth = depth
                    - if improving {
                        P.probcut_depth_improving()
                    } else {
                        P.probcut_depth()
                    };

                loop {
                    let m = mp.next_move(pos, &self.picker_tables());
                    if m.is_null() {
                        break;
                    }
                    if m == excluded_move {
                        continue;
                    }

                    let capture = pos.capture_stage(m);
                    debug_assert!(capture);

                    trace!(self, "C {} {}", ply, trace_move(m));

                    let gives_check = pos.gives_check(m);
                    self.do_move(pos, m, gives_check, capture, ss);

                    // Perform a preliminary qsearch to verify that the move holds
                    let mut value =
                        -self.qsearch::<false>(pos, ss + 1, -prob_cut_beta, -prob_cut_beta + 1);

                    // If the qsearch held, perform the regular search
                    if value >= prob_cut_beta && prob_cut_depth > 0 {
                        value = -self.search::<NON_PV>(
                            pos,
                            ss + 1,
                            -prob_cut_beta,
                            -prob_cut_beta + 1,
                            prob_cut_depth,
                            !cut_node,
                        );
                    }

                    Self::undo_move(pos, m);

                    if value >= prob_cut_beta {
                        // Save ProbCut data into transposition table
                        tt_writer.write(
                            pos_key,
                            value_to_tt(value, ply),
                            self.st[ss].tt_pv,
                            Bound::Lower,
                            prob_cut_depth + 1,
                            m,
                            unadjusted_static_eval,
                            tt.generation(),
                        );

                        if !is_decisive(value) {
                            return value - (prob_cut_beta - beta);
                        }
                    }
                }
            }
        }

        // moves_loop: when in check, search starts here

        // Step 13. A small ProbCut idea
        let prob_cut_beta = beta + P.small_probcut_margin();
        if tt_data.bound.includes(Bound::Lower)
            && tt_data.depth >= depth - P.small_probcut_depth()
            && tt_data.value >= prob_cut_beta
            && !is_decisive(beta)
            && is_valid(tt_data.value)
            && !is_decisive(tt_data.value)
            && !self.w.seek_mate
        {
            return prob_cut_beta;
        }

        let cont_hist: [&'a PieceToHistory; 6] = [
            self.st[ss - 1].continuation_history,
            self.st[ss - 2].continuation_history,
            self.st[ss - 3].continuation_history,
            self.st[ss - 4].continuation_history,
            self.st[ss - 5].continuation_history,
            self.st[ss - 6].continuation_history,
        ];

        let mut mp = MovePicker::new(pos, tt_data.mv, tt_legal, depth, cont_hist, ply);

        let mut value = best_value;
        let mut move_count = 0;

        // Step 14. Loop through all legal moves until no moves remain or a beta cutoff occurs.
        loop {
            let m = mp.next_move(pos, &self.picker_tables());
            if m.is_null() {
                break;
            }
            debug_assert!(is_ok(m));

            if m == excluded_move {
                continue;
            }

            // At root obey the "searchmoves" option and skip moves not listed in Root
            // Move List. In MultiPV mode we also skip PV moves that have been already
            // searched and those of lower "TB rank" if we are in a TB root position.
            if root_node
                && !self.w.root_moves[self.w.pv_idx..self.w.pv_last]
                    .iter()
                    .any(|rm| rm.pv[0] == m)
            {
                continue;
            }

            move_count += 1;
            self.st[ss].move_count = move_count;

            if pv_node {
                self.st[ss + 1].pv_set = false;
            }

            let mut extension = 0;
            let capture = pos.capture_stage(m);
            let moved_piece = pos.moved_piece(m);
            let gives_check = pos.gives_check(m);
            let to = sf_to(m);
            let toi = to.index();

            // Calculate new depth for this move
            let mut new_depth = depth - 1;

            let mut r = self.reduction(improving, depth, move_count);

            // Decrease reduction for PvNodes
            if pv_node {
                r -= P.lmr_pv_node();
            }

            // Increase reduction for ttPv nodes
            if self.st[ss].tt_pv {
                r += P.lmr_tt_pv();
            }

            // Step 15. Pruning at shallow depths.
            if !root_node && pos.non_pawn_material(us) != 0 && !is_loss(best_value) {
                // Skip quiet moves if movecount exceeds our threshold
                if move_count
                    >= (P.mcp_base() + depth * depth) / (P.mcp_divisor() - i32::from(improving))
                {
                    mp.skip_quiet_moves();
                }

                // Reduced depth of the next LMR search
                let mut lmr_depth = new_depth - r / 1024;

                if capture || gives_check {
                    let captured_piece = pos.piece_on(to);
                    let (a, b, c, d) = capture_index(pos, m, pos.threats_by(ALL_PIECES));
                    let capt_hist = self.w.capture_history[a][b][c][d].get();

                    // Futility pruning for captures
                    if !gives_check && lmr_depth < P.cap_fut_max_lmr_depth() {
                        let futility_value = self.st[ss].static_eval
                            + P.cap_fut_base()
                            + P.cap_fut_lmr_depth() * lmr_depth
                            + PIECE_VALUE[captured_piece]
                            + P.cap_fut_hist() * capt_hist / 1024;

                        if futility_value <= alpha {
                            continue;
                        }
                    }

                    // SEE based pruning for captures and checks.
                    let margin = P.cap_see_depth() * depth + capt_hist * P.cap_see_hist() / 1024;
                    if (alpha >= VALUE_DRAW
                        || pos.non_pawn_material(us) != PIECE_VALUE[moved_piece])
                        && !pos.see_ge(m, -margin)
                    {
                        continue;
                    }
                } else if !self.st[ss].follow_pv || !pv_node {
                    let mut history = (P.quiet_hist_cont0() * cont_hist[0][moved_piece][toi].get()
                        + P.quiet_hist_cont1() * cont_hist[1][moved_piece][toi].get()
                        + P.quiet_hist_pawn()
                            * self.shared.pawn_entry(pos.pawn_key())[moved_piece][toi].get())
                        / 1024;

                    // Continuation history based pruning
                    if history < P.quiet_cont_prune() * depth {
                        continue;
                    }

                    history += P.quiet_hist_main()
                        * self.w.main_history[us as usize][sf_raw(m)].get()
                        / 32;

                    lmr_depth += history / lmr_divisor(depth);

                    let futility_value = self.st[ss].static_eval
                        + P.quiet_fut_lmr_depth() * lmr_depth
                        + P.quiet_fut_above_alpha() * i32::from(self.st[ss].static_eval > alpha)
                        + P.quiet_fut_base();

                    // Futility pruning: parent node
                    if !in_check
                        && lmr_depth < P.quiet_fut_max_lmr_depth()
                        && futility_value <= alpha
                    {
                        if best_value <= futility_value && !is_win(futility_value) {
                            best_value = futility_value;
                        }
                        continue;
                    }

                    lmr_depth = lmr_depth.max(0);

                    // Prune moves with negative SEE
                    if !pos.see_ge(m, -P.quiet_see() * lmr_depth * lmr_depth) {
                        continue;
                    }
                }
            }

            // Step 16. Singular Extensions
            if !root_node
                && m == tt_data.mv
                && excluded_move.is_null()
                && depth >= P.se_min_depth() + i32::from(self.st[ss].tt_pv)
                && is_valid(tt_data.value)
                && !is_decisive(tt_data.value)
                && tt_data.bound.includes(Bound::Lower)
                && tt_data.depth >= depth - P.se_tt_depth_margin()
                && !self.is_shuffling(m, ss, pos)
                && !self.w.seek_mate
            {
                let singular_beta = tt_data.value
                    - (P.se_beta_depth() * depth
                        + P.se_beta_tt_pv() * i32::from(self.st[ss].tt_pv && !pv_node) * depth)
                        / 1024;
                let singular_depth = new_depth / 2;

                self.st[ss].excluded_move = m;
                value = self.search::<NON_PV>(
                    pos,
                    ss,
                    singular_beta - 1,
                    singular_beta,
                    singular_depth,
                    cut_node,
                );
                self.st[ss].excluded_move = MOVE_NONE;

                if value < singular_beta {
                    let corr_val_adj = correction_value.abs() / P.se_corr_div();
                    let double_margin = P.se_double_base() + P.se_double_pv() * i32::from(pv_node)
                        - P.se_double_quiet_tt() * i32::from(!tt_capture)
                        - corr_val_adj
                        - P.se_double_tt_move_hist() * self.w.tt_move_history.get() / 32768
                        - i32::from(ply > self.w.root_depth) * P.se_double_deep();
                    let triple_margin = P.se_triple_base() + P.se_triple_pv() * i32::from(pv_node)
                        - P.se_triple_quiet_tt() * i32::from(!tt_capture)
                        + P.se_triple_tt_pv() * i32::from(self.st[ss].tt_pv)
                        - corr_val_adj
                        - i32::from(ply > self.w.root_depth) * P.se_triple_deep();

                    extension = 1
                        + i32::from(value < singular_beta - double_margin)
                        + i32::from(value < singular_beta - triple_margin);

                    depth += 1;
                }
                // Multi-cut pruning
                else if value >= beta && !is_decisive(value) {
                    self.w.tt_move_history.update(
                        P.multicut_tt_move_hist() - P.multicut_tt_move_hist_depth() * depth,
                    );

                    if !in_check && value > self.st[ss].static_eval {
                        let bonus = ((value - self.st[ss].static_eval) * P.multicut_corr() / 1024)
                            .clamp(-CORRECTION_HISTORY_LIMIT / 4, CORRECTION_HISTORY_LIMIT / 4);
                        self.update_correction_history(
                            pos,
                            ss,
                            P.multicut_corr_scale() * bonus / 1024,
                        );
                    }

                    return value;
                }
                // Negative extensions
                else if tt_data.value >= beta || cut_node {
                    extension = P.se_negative_extension();
                }
            }

            let node_count = if root_node { self.nodes() } else { 0 };

            // Step 17. Make the move
            self.do_move(pos, m, gives_check, capture, ss);

            // Add extension to new depth
            new_depth += extension;

            // Step 18. Late moves reduction / extension (LMR)
            if pv_node || depth > 1 {
                // Decrease reduction for PvNodes
                if self.st[ss].tt_pv {
                    r -= P.lmr_tt_pv_base()
                        + i32::from(pv_node) * P.lmr_tt_pv_pv_node()
                        + i32::from(is_valid(tt_data.value) && tt_data.value > alpha)
                            * P.lmr_tt_pv_above_alpha()
                        + i32::from(tt_data.depth >= depth)
                            * (P.lmr_tt_pv_deep_tt()
                                + i32::from(cut_node) * P.lmr_tt_pv_deep_tt_cut());
                }

                // Base reduction offset to compensate for other tweaks
                r += P.lmr_offset();

                r -= move_count * P.lmr_move_count();
                r -= correction_value.abs() / P.lmr_corr_div();

                // Increase reduction for cut nodes
                if cut_node {
                    r += P.lmr_cut_node()
                        + P.lmr_cut_node_no_tt_move() * i32::from(tt_data.mv.is_null());
                }

                // Increase reduction if ttMove is a capture
                if tt_capture {
                    r += P.lmr_tt_capture();
                }

                // Increase reduction if next ply has a lot of fail high
                if self.st[ss + 1].cutoff_cnt > 1 {
                    r += P.lmr_cutoff_cnt()
                        + P.lmr_cutoff_cnt_many() * i32::from(self.st[ss + 1].cutoff_cnt > 2)
                        + P.lmr_cutoff_cnt_all_node() * i32::from(all_node);
                }
                // For first picked move (ttMove) reduce reduction
                else if m == tt_data.mv {
                    r -= P.lmr_tt_move();
                }

                if capture {
                    let (a, b, c, d) = self.st[ss].capture_entry;
                    self.st[ss].stat_score = (P.stat_score_capture_value()
                        * PIECE_VALUE[pos.captured_piece()]
                        + P.stat_score_capture_hist() * self.w.capture_history[a][b][c][d].get())
                        / 128;
                } else {
                    self.st[ss].stat_score = (P.stat_score_main()
                        * self.w.main_history[us as usize][sf_raw(m)].get()
                        + P.stat_score_cont0() * cont_hist[0][moved_piece][toi].get()
                        + P.stat_score_cont1() * cont_hist[1][moved_piece][toi].get())
                        / 1024;
                }

                // Decrease/increase reduction for moves with a good/bad history
                r -= self.st[ss].stat_score * P.lmr_stat_score() / 4096;

                if !capture && !is_decisive(alpha) {
                    r += P.lmr_alpha_eval_mul()
                        * (alpha - eval).clamp(P.lmr_alpha_eval_min(), P.lmr_alpha_eval_max());
                }

                // Scale up reductions for expected ALL nodes
                if all_node {
                    r += r * P.lmr_all_node_mul()
                        / (P.lmr_all_node_depth_mul() * depth + P.lmr_all_node_base());
                }

                // When seeking a mate, reduce non-checking moves more and checking moves less
                if self.w.seek_mate && r > 0 {
                    r += (if gives_check { -r } else { r }) / 4;
                }
            }

            trace!(
                self,
                "M {} {} {} {} {} {}",
                ply,
                trace_move(m),
                move_count,
                r,
                extension,
                new_depth
            );

            // Apply the computed LMR
            if depth >= 2 && move_count > 1 {
                let d = (new_depth
                    + (-r / 1024).min(if ply < 2 * self.w.root_depth {
                        P.lmr_max_extension()
                    } else {
                        0
                    }))
                .max(1)
                    + i32::from(pv_node);

                self.st[ss].reduction = new_depth - d;
                value = -self.search::<NON_PV>(pos, ss + 1, -(alpha + 1), -alpha, d, true);
                self.st[ss].reduction = 0;

                // Do a full-depth search when reduced LMR search fails high
                if value > alpha {
                    let do_deeper_search =
                        d < new_depth && value > best_value + P.lmr_deeper_margin();
                    let do_shallower_search = value < best_value + P.lmr_shallower_margin();

                    new_depth += i32::from(do_deeper_search) - i32::from(do_shallower_search);

                    if new_depth > d {
                        value = -self.search::<NON_PV>(
                            pos,
                            ss + 1,
                            -(alpha + 1),
                            -alpha,
                            new_depth,
                            !cut_node,
                        );
                    }

                    // Post LMR continuation history updates
                    self.update_continuation_histories(ss, moved_piece, toi, P.lmr_cont_bonus());
                }
            }
            // Step 19. Full-depth search when LMR is skipped
            else if !pv_node || move_count > 1 {
                // Increase reduction if ttMove is not present
                if tt_data.mv.is_null() {
                    r += P.full_no_tt_move();
                }

                value = -self.search::<NON_PV>(
                    pos,
                    ss + 1,
                    -(alpha + 1),
                    -alpha,
                    new_depth
                        - i32::from(r > P.full_reduce_one())
                        - i32::from(r > P.full_reduce_two() && new_depth > 2),
                    !cut_node,
                );
            }

            // Step 20. For PV nodes only, do a full PV search on the first move or after
            // a fail high.
            if pv_node && (move_count == 1 || value > alpha) {
                self.st[ss + 1].pv_set = true;
                self.w.pvs[crate::infra::to_usize(ply) + 1].clear();

                // Extend 1-move PVs and moves from transposition table if we are
                // about to dive into qsearch.
                if root_node
                    || (m == tt_data.mv
                        && ((is_valid(tt_data.value)
                            && is_decisive(tt_data.value)
                            && tt_data.depth > 0)
                            || tt_data.depth > 1))
                {
                    new_depth = new_depth.max(1);
                }

                value = -self.search::<PV>(pos, ss + 1, -beta, -alpha, new_depth, false);
            }

            // Step 21. Undo move
            Self::undo_move(pos, m);

            debug_assert!(value > -VALUE_INFINITE && value < VALUE_INFINITE);

            // Step 22. Check for a new best move
            if self.stopped() {
                return VALUE_ZERO;
            }

            if root_node {
                self.update_root_move(m, value, alpha, beta, move_count, node_count, ss);
            }

            // If we have an alternative move equal in value to the current bestmove,
            // we sometimes promote it to bestmove.
            let inc = i32::from(
                value == best_value
                    && ply + 2 >= self.w.root_depth
                    && (self.nodes() & 14) == 0
                    && !is_win(value.abs() + 1),
            );

            if value + inc > best_value {
                best_value = value;

                if value + inc > alpha {
                    best_move = m;
                    #[cfg(feature = "search-trace")]
                    {
                        self.st[ss].oracle_best = m;
                    }

                    // Update PV even in fail-high case
                    if pv_node && !root_node {
                        self.update_pv(ply, m);
                    }

                    if value >= beta {
                        self.st[ss].cutoff_cnt += i32::from(extension < 2 || pv_node);
                        break;
                    }

                    // Reduce other moves if we have found at least one score improvement
                    if depth > P.alpha_raise_min_depth()
                        && depth < P.alpha_raise_max_depth()
                        && !is_decisive(value)
                    {
                        depth -= P.alpha_raise_reduction();
                    }

                    debug_assert!(depth > 0);
                    alpha = value;
                }
            }

            // If the move is worse than some previously searched move, remember it.
            if m != best_move && crate::infra::to_usize(move_count) <= SEARCHEDLIST_CAPACITY {
                if capture {
                    captures_searched.push(m);
                } else {
                    quiets_searched.push(m);
                }
            }
        }

        // Step 23. Check for mate and stalemate

        // Adjust best value for fail high cases
        if best_value >= beta && !is_decisive(best_value) && !is_decisive(alpha) {
            best_value = (best_value * depth + beta) / (depth + 1);
        }

        if move_count == 0 {
            best_value = if !excluded_move.is_null() {
                alpha
            } else if in_check {
                mated_in(ply)
            } else {
                VALUE_DRAW
            };
        } else if !best_move.is_null() {
            let stats_depth = depth + i32::from(!in_check && self.st[ss].static_eval <= best_value);
            self.update_all_stats(
                pos,
                ss,
                best_move,
                prev_sq,
                &quiets_searched,
                &captures_searched,
                stats_depth,
                tt_data.mv,
            );
            if !pv_node {
                self.w.tt_move_history.update(if best_move == tt_data.mv {
                    P.tt_move_hist_bonus()
                } else {
                    P.tt_move_hist_malus()
                });
            }
        }
        // Bonus for the prior quiet move that caused the fail low
        else if !prior_capture && let Some(prev_sq) = prev_sq {
            let mut bonus_scale = P.fl_base();
            bonus_scale -= self.st[ss - 1].stat_score / P.fl_stat_div();
            bonus_scale += (P.fl_depth() * depth).min(P.fl_depth_max());
            bonus_scale +=
                P.fl_late_move() * i32::from(self.st[ss - 1].move_count > P.fl_late_move_count());
            bonus_scale += P.fl_eval_below()
                * i32::from(
                    !in_check && best_value <= self.st[ss].static_eval - P.fl_eval_margin(),
                );
            bonus_scale += P.fl_parent_eval_below()
                * i32::from(
                    !self.st[ss - 1].in_check
                        && best_value <= -self.st[ss - 1].static_eval - P.fl_parent_eval_margin(),
                );

            bonus_scale = bonus_scale.max(0);

            let scaled_bonus = (P.fl_bonus_depth() * depth - P.fl_bonus_offset())
                .min(P.fl_bonus_max())
                * bonus_scale;

            let prev_piece = pos.piece_on(prev_sq);
            self.update_continuation_histories(
                ss - 1,
                prev_piece,
                prev_sq.index(),
                scaled_bonus * P.fl_cont() / 16384,
            );

            self.w.main_history[(!us) as usize][sf_raw(prev_move)]
                .update(scaled_bonus * P.fl_main() / 32768);

            if type_of(prev_piece) != PAWN && move_type(prev_move) != MoveType::Promotion {
                self.shared.pawn_entry(pos.pawn_key())[prev_piece][prev_sq.index()]
                    .update(scaled_bonus * P.fl_pawn() / 8192);
            }
        }
        // Bonus for the prior capture that caused the fail low
        else if prev_sq.is_some() {
            debug_assert!(prior_capture);
            let (a, b, c, d) = self.st[ss - 1].capture_entry;
            self.w.capture_history[a][b][c][d].update(P.fl_capture_bonus());
        }

        if pv_node {
            best_value = best_value.min(max_value);
        }

        // If no good move is found and the previous position was ttPv, then the previous
        // opponent move is probably good and the new position is added to the search tree.
        if best_value <= alpha {
            self.st[ss].tt_pv = self.st[ss].tt_pv || self.st[ss - 1].tt_pv;
        }

        // Step 24. Write gathered information in transposition table.
        if excluded_move.is_null() && !(root_node && self.w.pv_idx != 0) {
            let bound = if best_value >= beta {
                Bound::Lower
            } else if pv_node && !best_move.is_null() {
                Bound::Exact
            } else {
                Bound::Upper
            };
            tt_writer.write(
                pos_key,
                value_to_tt(best_value, ply),
                self.st[ss].tt_pv,
                bound,
                if move_count != 0 {
                    depth
                } else {
                    (MAX_PLY - 1).min(depth + P.no_move_depth_bonus())
                },
                best_move,
                unadjusted_static_eval,
                tt.generation(),
            );
        }

        // Adjust correction history if the best move is not a capture and
        // the error direction matches whether we are above/below bounds.
        if !in_check
            && !(!best_move.is_null() && pos.capture(best_move))
            && (best_value > self.st[ss].static_eval) == !best_move.is_null()
        {
            let bonus = ((best_value - self.st[ss].static_eval)
                * depth
                * (if best_move.is_null() {
                    P.corr_update_no_best_move()
                } else {
                    P.corr_update_best_move()
                })
                / 128)
                .clamp(-CORRECTION_HISTORY_LIMIT / 4, CORRECTION_HISTORY_LIMIT / 4);
            self.update_correction_history(pos, ss, P.corr_update_scale() * bonus / 1024);
        }

        debug_assert!(-VALUE_INFINITE < best_value && best_value < VALUE_INFINITE);
        best_value
    }

    /// The variation of the node at `ply`: `m`, then its child's when the
    /// child was given a buffer.
    #[inline(always)]
    fn update_pv(&mut self, ply: i32, m: Move) {
        let i = crate::infra::to_usize(ply);
        let child_set = self.st[STACK_OFFSET + i + 1].pv_set;
        let (head, tail) = self.w.pvs.split_at_mut(i + 1);
        head[i].update(m, child_set.then_some(&tail[0]));
    }

    fn qsearch_node<const PV_NODE: bool>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        mut alpha: Value,
        beta: Value,
    ) -> Value {
        debug_assert!(alpha >= -VALUE_INFINITE && alpha < beta && beta <= VALUE_INFINITE);
        debug_assert!(PV_NODE || alpha == beta - 1);

        let ply = self.st[ss].ply;

        // Check if we have an upcoming move that draws by repetition
        if alpha < VALUE_DRAW && pos.upcoming_repetition(ply) {
            alpha = value_draw(self.nodes());
            if alpha >= beta {
                return alpha;
            }
        }

        // Step 1. Initialize node
        if PV_NODE {
            self.st[ss + 1].pv_set = true;
            self.w.pvs[crate::infra::to_usize(ply)].clear();
        }

        let mut best_move = MOVE_NONE;
        self.st[ss].in_check = pos.checkers().any();
        let in_check = self.st[ss].in_check;
        let mut move_count = 0;

        // Used to send selDepth info to GUI (selDepth counts from 1, ply from 0)
        if PV_NODE && self.w.sel_depth < ply + 1 {
            self.w.sel_depth = ply + 1;
        }

        // Step 2. Check for an immediate draw or maximum ply reached
        if pos.is_draw(ply) || pos.is_dead_material() || ply >= MAX_PLY {
            return if ply >= MAX_PLY && !in_check {
                self.evaluate(pos)
            } else {
                VALUE_DRAW
            };
        }

        // Step 3. Transposition table lookup
        let pos_key = pos.key();
        let tt = self.tt;
        let (tt_hit, mut tt_data, tt_writer) = tt.probe(pos_key);

        self.st[ss].tt_hit = tt_hit;
        let tt_legal;
        (tt_data.mv, tt_legal) = if tt_hit {
            canonical_tt_move(pos, tt_data.mv)
        } else {
            (MOVE_NONE, false)
        };
        tt_data.value = if tt_hit {
            value_from_tt(tt_data.value, ply, pos.rule50_count())
        } else {
            VALUE_NONE
        };
        let pv_hit = tt_hit && tt_data.is_pv;

        // At non-PV nodes we check for an early TT cutoff
        if !PV_NODE
            && tt_data.depth >= DEPTH_QS
            && is_valid(tt_data.value)
            && tt_data.bound.includes(if tt_data.value >= beta {
                Bound::Lower
            } else {
                Bound::Upper
            })
        {
            return tt_data.value;
        }

        // Step 4. Static evaluation of the position
        let mut unadjusted_static_eval = VALUE_NONE;
        let mut best_value;
        let futility_base;
        if in_check {
            best_value = -VALUE_INFINITE;
            futility_base = -VALUE_INFINITE;
        } else {
            let correction_value = self.correction_value(pos, ss);

            if self.st[ss].tt_hit {
                unadjusted_static_eval = tt_data.eval;
                if !is_valid(unadjusted_static_eval) {
                    unadjusted_static_eval = self.evaluate(pos);
                }
                best_value = to_corrected_static_eval(unadjusted_static_eval, correction_value);
                self.st[ss].static_eval = best_value;

                // ttValue can be used as a better position evaluation
                if is_valid(tt_data.value)
                    && !is_decisive(tt_data.value)
                    && tt_data.bound.includes(if tt_data.value > best_value {
                        Bound::Lower
                    } else {
                        Bound::Upper
                    })
                {
                    best_value = tt_data.value;
                }
            } else {
                unadjusted_static_eval = self.evaluate(pos);
                best_value = to_corrected_static_eval(unadjusted_static_eval, correction_value);
                self.st[ss].static_eval = best_value;
            }

            trace!(
                self,
                "E {} {} {}", ply, self.st[ss].static_eval, unadjusted_static_eval
            );

            // Stand pat. Return immediately if static value is at least beta
            if best_value >= beta {
                debug_assert!(!is_decisive(best_value));
                best_value =
                    (P.qs_stand_pat_value() * best_value + P.qs_stand_pat_beta() * beta) / 1024;

                if !self.st[ss].tt_hit {
                    tt_writer.write(
                        pos_key,
                        VALUE_NONE,
                        false,
                        Bound::Lower,
                        DEPTH_UNSEARCHED,
                        MOVE_NONE,
                        unadjusted_static_eval,
                        tt.generation(),
                    );
                }
                return best_value;
            }

            if best_value > alpha {
                alpha = best_value;
            }

            futility_base = self.st[ss].static_eval + P.qs_futility_margin();
        }

        let cont = [self.st[ss - 1].continuation_history; 6];

        let prev_move = self.st[ss - 1].current_move;
        let prev_sq = is_ok(prev_move).then(|| sf_to(prev_move));

        let mut mp = MovePicker::new(pos, tt_data.mv, tt_legal, DEPTH_QS, cont, ply);

        // Step 5. Loop through all legal moves until no moves remain or a beta cutoff occurs.
        loop {
            let m = mp.next_move(pos, &self.picker_tables());
            if m.is_null() {
                break;
            }
            debug_assert!(is_ok(m));

            let gives_check = pos.gives_check(m);
            let capture = pos.capture_stage(m);

            move_count += 1;

            // Step 6. Pruning
            if !is_loss(best_value) {
                // Futility pruning and moveCount pruning
                if !gives_check && Some(sf_to(m)) != prev_sq && !is_loss(futility_base) {
                    if move_count > P.qs_move_count() {
                        continue;
                    }

                    let futility_value = futility_base + PIECE_VALUE[pos.piece_on(sf_to(m))];

                    // If static eval + value of piece we are going to capture is
                    // much lower than alpha, we can prune this move.
                    if futility_value <= alpha {
                        best_value = best_value.max(futility_value);
                        continue;
                    }

                    // If static exchange evaluation is low enough, we can prune
                    if !pos.see_ge(m, alpha - futility_base) {
                        best_value = best_value.max(alpha.min(futility_base));
                        continue;
                    }
                }

                // Skip non-captures
                if !capture {
                    continue;
                }

                // Do not search moves with bad enough SEE values
                if !pos.see_ge(m, P.qs_see()) {
                    continue;
                }
            }

            // Step 7. Make and search the move
            trace!(self, "Q {} {} {}", ply, trace_move(m), move_count);

            self.do_move(pos, m, gives_check, capture, ss);
            let value = -self.qsearch::<PV_NODE>(pos, ss + 1, -beta, -alpha);
            Self::undo_move(pos, m);

            debug_assert!(value > -VALUE_INFINITE && value < VALUE_INFINITE);

            // Step 8. Check for a new best move
            if value > best_value {
                best_value = value;

                if value > alpha {
                    best_move = m;
                    #[cfg(feature = "search-trace")]
                    {
                        self.st[ss].oracle_best = m;
                    }

                    // Update pv even in fail-high case
                    if PV_NODE {
                        self.update_pv(ply, m);
                    }

                    if value < beta {
                        alpha = value;
                    } else {
                        break;
                    }
                }
            }
        }

        // Step 9. Check for mate and stalemate
        if move_count == 0 {
            if in_check {
                return mated_in(ply);
            }

            // Only check for stalemate under specific conditions
            let us = pos.side_to_move();
            let pawns = pos.pieces(us, PAWN);
            let pushes = if us == Color::White {
                pawns.0 << 8
            } else {
                pawns.0 >> 8
            };
            if pushes & !pos.occupied().0 == 0
                && pos.non_pawn_material(us) == 0
                && type_of(pos.captured_piece()) >= super::position::KNIGHT
                && !pos.has_legal_move()
            {
                best_value = VALUE_DRAW;
            }
        }

        if !is_decisive(best_value) && best_value > beta {
            best_value =
                (P.qs_fail_high_value() * best_value + P.qs_fail_high_beta() * beta) / 1024;
        }

        // Step 10. Save gathered info in transposition table.
        tt_writer.write(
            pos_key,
            value_to_tt(best_value, ply),
            pv_hit,
            if best_value >= beta {
                Bound::Lower
            } else {
                Bound::Upper
            },
            DEPTH_QS,
            best_move,
            unadjusted_static_eval,
            tt.generation(),
        );

        debug_assert!(-VALUE_INFINITE < best_value && best_value < VALUE_INFINITE);
        best_value
    }

    /// Updates the statistics after a node found a best move.
    fn update_all_stats(
        &mut self,
        pos: &Position,
        ss: usize,
        best_move: Move,
        prev_sq: Option<crate::board::Square>,
        quiets_searched: &SearchedList,
        captures_searched: &SearchedList,
        depth: Depth,
        tt_move: Move,
    ) {
        let threats = pos.threats_by(ALL_PIECES);

        let mut bonus = (P.stats_bonus_depth() * depth - P.stats_bonus_offset())
            .min(P.stats_bonus_max())
            + P.stats_bonus_tt_move() * i32::from(best_move == tt_move)
            + P.stats_bonus_prev_stat() * self.st[ss - 1].stat_score / 1024;
        let malus =
            (P.stats_malus_depth() * depth - P.stats_malus_offset()).min(P.stats_malus_max());

        // C++ multiplies by an unsigned count: a negative bonus wraps, and the
        // unsigned division floors it.
        let searched = i64::try_from(quiets_searched.len() + captures_searched.len()).unwrap_or(0);
        bonus += count_scaled_bonus(bonus, searched);

        if !pos.capture_stage(best_move) {
            self.update_quiet_histories(pos, ss, best_move, bonus * P.stats_quiet_bonus() / 1024);

            // Decrease stats for all non-best quiet moves
            let mut actual_malus = malus * P.stats_quiet_malus() / 1024;
            for &m in quiets_searched.as_slice() {
                actual_malus = actual_malus * P.stats_quiet_malus_decay() / 1024;
                self.update_quiet_histories(pos, ss, m, -actual_malus);
            }
        } else {
            // Increase stats for the best move in case it was a capture move
            let (a, b, c, d) = capture_index(pos, best_move, threats);
            self.w.capture_history[a][b][c][d].update(bonus * P.stats_capture_bonus() / 1024);
        }

        // Extra penalty for a quiet early move that was not a TT move in
        // previous ply when it gets refuted.
        if self.st[ss - 1].move_count == 1 + i32::from(self.st[ss - 1].tt_hit)
            && pos.captured_piece() == NO_PIECE
        {
            // The previous ply made a real move: below the root and after a
            // null move its move count is zero.
            if let Some(sq) = prev_sq {
                self.update_continuation_histories(
                    ss - 1,
                    pos.piece_on(sq),
                    sq.index(),
                    -malus * P.stats_prev_malus() / 1024,
                );
            }
        }

        // Decrease stats for all non-best capture moves
        for &m in captures_searched.as_slice() {
            let (a, b, c, d) = capture_index(pos, m, threats);
            self.w.capture_history[a][b][c][d].update(-malus * P.stats_capture_malus() / 1024);
        }
    }

    /// The continuation histories of the move pairs the move `pc` to `to`
    /// forms with the moves of the plies before.
    fn update_continuation_histories(&mut self, ss: usize, pc: usize, to: usize, bonus: i32) {
        let conthist_bonuses: [(usize, i32); 5] = [
            (1, P.cont_weight1()),
            (2, P.cont_weight2()),
            (3, P.cont_weight3()),
            (4, P.cont_weight4()),
            (6, P.cont_weight6()),
        ];
        // Multipliers for positive history consistency
        let cmhc_multipliers: [i32; 6] = [
            P.cmhc0(),
            P.cmhc1(),
            P.cmhc2(),
            P.cmhc3(),
            P.cmhc4(),
            P.cmhc5(),
        ];
        let mut positive_count = 0;

        for (i, weight) in conthist_bonuses {
            // Only update the first 2 continuation histories if we are in check
            if self.st[ss].in_check && i > 2 {
                break;
            }

            if is_ok(self.st[ss - i].current_move) {
                let entry = &self.st[ss - i].continuation_history[pc][to];
                if entry.get() > 0 {
                    positive_count += 1;
                }
                let multiplier = cmhc_multipliers[positive_count];
                entry.update(
                    bonus * weight * multiplier / 65536 + P.cont_near_bonus() * i32::from(i < 2),
                );
            }
        }
    }

    fn update_quiet_histories(&mut self, pos: &Position, ss: usize, m: Move, bonus: i32) {
        let us = pos.side_to_move();
        let raw = sf_raw(m);
        self.w.main_history[us as usize][raw].update(bonus);

        let ply = self.st[ss].ply;
        if crate::infra::to_usize(ply) < LOW_PLY_HISTORY_SIZE {
            self.w.low_ply_history[crate::infra::to_usize(ply)][raw]
                .update(bonus * P.quiet_low_ply() / 1024);
        }

        let pc = pos.moved_piece(m);
        let to = sf_to(m).index();
        self.update_continuation_histories(ss, pc, to, bonus * P.quiet_cont() / 1024);

        self.shared.pawn_entry(pos.pawn_key())[pc][to].update(
            bonus
                * (if bonus > -5 {
                    P.quiet_pawn_bonus()
                } else {
                    P.quiet_pawn_malus()
                })
                / 1024,
        );
    }
}

/// `int(bonus * u64(n) / 256)`: the donor multiplies by an unsigned count,
/// so a negative bonus wraps and the unsigned division floors it.
#[inline(always)]
pub(super) fn count_scaled_bonus(bonus: i32, n: i64) -> i32 {
    to_int((i64::from(bonus) * n).div_euclid(i64::from(P.stats_bonus_count_div())))
}

/// The transposition move as this position's own move when it is legal
/// here, and whether it is; a move of another position that is not stays
/// as read.
#[inline(always)]
fn canonical_tt_move(pos: &Position, m: Move) -> (Move, bool) {
    if m.is_null() {
        (m, false)
    } else {
        pos.tt_move(m).map_or((m, false), |legal| (legal, true))
    }
}

/// Stockfish's scaling of the network's output, applied to Rarog's
/// evaluation: grown with the material on the board, damped as the
/// fifty-move counter rises, kept out of the tablebase range.
pub fn scale_evaluation(nnue: Value, pos: &Position) -> Value {
    let mut v = nnue;
    let material = P.eval_material_pawn() * pos.pawn_count()
        + pos.non_pawn_material(Color::White)
        + pos.non_pawn_material(Color::Black);
    v += to_int(i64::from(material) * i64::from(v) / i64::from(P.eval_material_div()));
    v -= v * pos.rule50_count() / P.eval_rule50_div();
    v.clamp(VALUE_TB_LOSS_IN_MAX_PLY + 1, VALUE_TB_WIN_IN_MAX_PLY - 1)
}

/// A move as the trace writes it: UCI, `0000` for none.
#[cfg(test)]
mod tests;

#[cfg(feature = "search-trace")]
pub fn trace_move(m: Move) -> String {
    if is_ok(m) {
        m.to_string()
    } else {
        String::from("0000")
    }
}
