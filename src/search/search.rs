//! The search proper: the alpha-beta search of the main tree, quiescence,
//! and the statistics both update. The order of the steps, and of the
//! conditions inside one, is part of the search: every rounding and every
//! short-circuit can change the tree.

use std::sync::atomic::Ordering;

use crate::board::{AttackedBy, Color, FixedList, Move};
use crate::search::{InfoSink, SearchEvent};
use crate::syzygy::Tablebases;

use super::history::{
    CORRECTION_HISTORY_LIMIT, LOW_PLY_HISTORY_SIZE, PieceToHistory, SharedHistories,
};
use super::movepick::{MovePicker, PickerTables, capture_index};
use super::params::P;
use super::position::{KNIGHT, MOVE_NONE, MOVE_NULL, NO_MAN, PAWN, Position, is_ok, type_of};
#[cfg(feature = "search-record")]
use super::record::{self, NULL_MOVE, PROBCUT, RAZOR, REVERSE_FUTILITY, TABLE_PROBCUT};
use super::tt::TranspositionTable;
use super::types::{
    Bound, DEPTH_QS, DEPTH_UNSEARCHED, Depth, MAX_PLY, PIECE_VALUE, VALUE_DRAW, VALUE_INFINITE,
    VALUE_NONE, VALUE_TB_LOSS_IN_MAX_PLY, VALUE_TB_WIN_IN_MAX_PLY, VALUE_ZERO, Value, is_decisive,
    is_loss, is_valid, is_win, mate_in, mated_in, value_from_tt, value_to_tt,
};
use super::worker::{STACK_OFFSET, STACK_SIZE, Signals, Stack, Worker, value_draw};

/// The node types, a constant parameter of the search.
pub const NON_PV: u8 = 0;
pub const PV: u8 = 1;
pub const ROOT: u8 = 2;

/// The deepest node the recorder prices.
#[cfg(feature = "search-record")]
const PRICE_DEPTH: Depth = 12;

/// The counters a search leaves on the frames around a node, which the node's
/// parent, its later moves and its later siblings read.
#[cfg(feature = "search-record")]
#[derive(Copy, Clone)]
struct Counts {
    own_cutoffs: i32,
    child_cutoffs: i32,
    grandchild_cutoffs: i32,
    child_null_fail_highs: i32,
}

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
/// the shared histories, the tablebases and the signals, with the stack of
/// plies.
pub struct Search<'a> {
    pub w: &'a mut Worker,
    pub tt: &'a TranspositionTable,
    pub shared: &'a SharedHistories,
    pub tablebases: &'a Tablebases,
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

/// Hands the recorder to `$body` when this search is recorded; nothing
/// otherwise. The body reads the search's state and writes none of it.
macro_rules! record {
    ($s:expr, $rec:ident => $body:expr) => {
        #[cfg(feature = "search-record")]
        if let Some($rec) = $s.w.record.as_deref_mut() {
            $body;
        }
    };
}

/// The thread's tables as the picker reads them, borrowed field by field so
/// that the recorder can be borrowed beside them.
#[cfg(feature = "search-record")]
macro_rules! record_tables {
    ($s:expr) => {
        PickerTables {
            main_history: &$s.w.main_history,
            low_ply_history: &$s.w.low_ply_history,
            capture_history: &$s.w.capture_history,
            shared: $s.shared,
        }
    };
}

/// A 64-bit intermediate back as a value. Every one the search converts
/// fits.
#[inline(always)]
pub(super) fn to_int(v: i64) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "exact for every value converted"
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
        tablebases: &'a Tablebases,
        signals: &'a Signals,
        poll: &'a mut dyn FnMut() -> SearchEvent,
        sink: Option<&'a dyn InfoSink>,
    ) -> Self {
        let sentinel = Self::sentinel_row(shared);
        Self {
            w,
            tt,
            shared,
            tablebases,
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
        &shared.continuation_history(0, 0)[NO_MAN][0]
    }

    #[inline(always)]
    fn nodes(&self) -> u64 {
        self.w.nodes()
    }

    /// Whether the recorder has this node's pruning rules off. Always false
    /// without the recorder.
    #[inline(always)]
    fn priced(&self) -> bool {
        #[cfg(feature = "search-record")]
        {
            self.w.record.as_ref().is_some_and(|rec| rec.priced())
        }
        #[cfg(not(feature = "search-record"))]
        {
            false
        }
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
            let to = m.to_sq();
            let pc = pos.man_on(to);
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
            let to = m.to_sq();
            let pc = pos.man_on(to);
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
        if pos.repetition_window() < 6 || self.st[ss].ply < 20 {
            return false;
        }
        m.from_sq() == self.st[ss - 2].current_move.to_sq()
            && self.st[ss - 2].current_move.from_sq() == self.st[ss - 4].current_move.to_sq()
    }

    /// The static evaluation: the evaluator's value scaled by `HceScale`, then
    /// by the material and the fifty-move counter ([`scale_evaluation`]).
    pub fn evaluate(&mut self, pos: &Position) -> Value {
        let raw = self.w.evaluator.evaluate_line(pos.board());
        let scaled = i64::from(raw) * i64::from(self.w.hce_scale) / 1024;
        let raw = to_int(scaled.clamp(
            i64::from(VALUE_TB_LOSS_IN_MAX_PLY + 1),
            i64::from(VALUE_TB_WIN_IN_MAX_PLY - 1),
        ));
        scale_evaluation(raw, pos)
    }

    pub fn do_move(&mut self, pos: &mut Position, m: Move, capture: bool, ss: usize) {
        let pc = pos.moved_man(m);
        let to = m.to_sq().index();

        if capture {
            self.st[ss].capture_entry = capture_index(pos, m, pos.attacked(AttackedBy::Anything));
        }

        let nodes = self.w.nodes.load(Ordering::Relaxed);
        self.w.nodes.store(nodes + 1, Ordering::Relaxed);

        // The child's table entry loads while the move is made.
        let tt = self.tt;
        pos.do_move(m, |key| tt.prefetch(key));
        let made = pos.board().made_move(m, pc);
        self.w.evaluator.push_move(pos.board(), made);

        let in_check = usize::from(self.st[ss].in_check);
        let shared = self.shared;
        self.st[ss].current_move = m;
        self.st[ss].continuation_history =
            &shared.continuation_history(in_check, usize::from(capture))[pc][to];
        self.st[ss].continuation_correction_history = (pc, to);
        #[cfg(feature = "search-record")]
        {
            let man = u8::try_from(pc).unwrap_or(0);
            self.st[ss].record_move = (man, capture, self.st[ss].in_check);
        }
    }

    fn do_null_move(&mut self, pos: &mut Position, ss: usize) {
        pos.do_null_move();
        self.st[ss].current_move = MOVE_NULL;
        self.st[ss].continuation_history = Self::sentinel_row(self.shared);
        self.st[ss].continuation_correction_history = (NO_MAN, 0);
    }

    #[inline(always)]
    fn undo_move(&mut self, pos: &mut Position, m: Move) {
        pos.undo_move(m);
        self.w.evaluator.pop_move();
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
                pos.board().hash(),
                kind,
                i32::from(pos.checkers().any()),
                trace_move(excluded)
            );
            let saved = self.st[ss].trace_best;
            self.st[ss].trace_best = MOVE_NONE;
            let v = self.enter_node::<NT>(pos, ss, alpha, beta, depth, cut_node);
            let best = self.st[ss].trace_best;
            trace!(self, "X {} {} {}", self.st[ss].ply, v, trace_move(best));
            self.st[ss].trace_best = saved;
            return v;
        }
        self.enter_node::<NT>(pos, ss, alpha, beta, depth, cut_node)
    }

    /// The node, recorded when the recorder is on. Without depth it is a
    /// quiescence node and is recorded there.
    #[inline(always)]
    fn enter_node<const NT: u8>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        alpha: Value,
        beta: Value,
        depth: Depth,
        cut_node: bool,
    ) -> Value {
        #[cfg(feature = "search-record")]
        if self.w.record.is_some() && depth > 0 {
            return self.record_node::<NT>(pos, ss, alpha, beta, depth, cut_node);
        }
        self.search_node::<NT>(pos, ss, alpha, beta, depth, cut_node)
    }

    #[cfg(feature = "search-record")]
    fn record_node<const NT: u8>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        alpha: Value,
        beta: Value,
        depth: Depth,
        cut_node: bool,
    ) -> Value {
        let nodes = self.nodes();
        let excluded = self.st[ss].excluded_move;
        let ply = self.st[ss].ply;
        let priceable = NT != ROOT && excluded.is_null() && depth.min(MAX_PLY - 1) <= PRICE_DEPTH;
        record!(self, rec => {
            rec.enter(pos.key(), nodes, false, priceable);
            let kind = match NT {
                ROOT => "root",
                PV => "pv",
                _ if cut_node => "H",
                _ => "L",
            };
            rec.field(format_args!(
                " ply={ply} kind={kind} d0={} alpha={alpha} beta={beta} check={} r50={}",
                depth.min(MAX_PLY - 1),
                u8::from(pos.checkers().any()),
                pos.rule50_count(),
            ));
            if !excluded.is_null() {
                rec.field(format_args!(" excl={excluded}"));
            }
        });
        let v = self.search_node::<NT>(pos, ss, alpha, beta, depth, cut_node);
        let nodes = self.nodes();
        record!(self, rec => rec.leave(v, nodes));
        v
    }

    /// What the null search's value would have done at a priced node, with the
    /// verification search where one is due. Nothing is cut or reduced; true
    /// where it would have cut.
    #[cfg(feature = "search-record")]
    fn price_null_move(
        &mut self,
        pos: &mut Position,
        ss: usize,
        beta: Value,
        depth: Depth,
        r: Depth,
        null_value: Value,
        unmade: bool,
    ) -> bool {
        let cut = if null_value >= beta && !is_win(null_value) {
            if self.w.nmp_min_ply != 0 || depth < P.nmp_verify_depth() {
                true
            } else {
                let before = self.counts(ss);
                self.w.nmp_min_ply = self.st[ss].ply + 3 * (depth - r) / 4;
                let v = self.search::<NON_PV>(pos, ss, beta - 1, beta, depth - r, false);
                self.w.nmp_min_ply = 0;
                if unmade {
                    self.restore_counts(ss, before);
                }
                record!(self, rec => rec.field(format_args!(" nmp_ver={v}")));
                v >= beta
            }
        } else {
            false
        };
        record!(self, rec => rec.field(format_args!(" nmp_cut={}", u8::from(cut))));
        cut
    }

    /// The null search at a priced node whose margin gate fails, `over` being
    /// the evaluation less beta. Nothing is cut and nothing it leaves on the
    /// frames stays.
    #[cfg(feature = "search-record")]
    fn price_free_null_move(
        &mut self,
        pos: &mut Position,
        ss: usize,
        beta: Value,
        depth: Depth,
        over: Value,
    ) {
        // The reduction by the node's own formula, repeated here because
        // sharing it moves the release build's instructions.
        let ply = self.st[ss].ply;
        let mut r = P.nmp_r_base()
            + depth / P.nmp_r_depth_div()
            + (over / P.nmp_r_eval_div()).clamp(0, ply / 2)
            - i32::from(self.w.thread_idx & 1 != 0);
        r -= i32::from(self.w.seek_mate) * r / 2;
        let before = self.counts(ss);
        let nodes_before = self.w.nodes.load(Ordering::Relaxed);
        record!(self, rec => rec.field(format_args!(" nmp_gate=0 nmp_r={r}")));
        self.do_null_move(pos, ss);
        let null_value = -self.search::<NON_PV>(pos, ss + 1, -beta, -beta + 1, depth - r, false);
        pos.undo_null_move();
        record!(self, rec => rec.field(format_args!(
            " nmp_v={null_value} nmp_n={}",
            self.w.nodes.load(Ordering::Relaxed) - nodes_before
        )));
        self.price_null_move(pos, ss, beta, depth, r, null_value, true);
        self.restore_counts(ss, before);
    }

    #[cfg(feature = "search-record")]
    fn counts(&self, ss: usize) -> Counts {
        Counts {
            own_cutoffs: self.st[ss].cutoff_cnt,
            child_cutoffs: self.st[ss + 1].cutoff_cnt,
            grandchild_cutoffs: self.st[ss + 2].cutoff_cnt,
            child_null_fail_highs: self.st[ss + 1].prior_nmp_fail_high,
        }
    }

    /// Takes back what a search the unpriced node would not have made left.
    #[cfg(feature = "search-record")]
    fn restore_counts(&mut self, ss: usize, counts: Counts) {
        self.st[ss].cutoff_cnt = counts.own_cutoffs;
        self.st[ss + 1].cutoff_cnt = counts.child_cutoffs;
        self.st[ss + 2].cutoff_cnt = counts.grandchild_cutoffs;
        self.st[ss + 1].prior_nmp_fail_high = counts.child_null_fail_highs;
    }

    /// The table cutoff's test of the entry after the stored move, as the node
    /// makes it, so that the recorder can ask it beside the depth margin.
    #[cfg(feature = "search-record")]
    fn next_agrees(
        &self,
        pos: &mut Position,
        m: Move,
        legal: bool,
        value: Value,
        depth: Depth,
        beta: Value,
    ) -> bool {
        if depth < P.tt_cutoff_verify_depth() || m.is_null() || !legal || is_decisive(value) {
            return true;
        }
        pos.do_move(m, |_| ());
        let (_, next, _) = self.tt.probe(pos.key());
        pos.undo_move(m);
        !is_valid(next.value) || (value >= beta) == (-next.value >= beta)
    }

    /// The quiescence node, recorded when the recorder is on.
    #[inline(always)]
    fn enter_qnode<const PV_NODE: bool>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        alpha: Value,
        beta: Value,
    ) -> Value {
        #[cfg(feature = "search-record")]
        if self.w.record.is_some() {
            return self.record_qnode::<PV_NODE>(pos, ss, alpha, beta);
        }
        self.qsearch_node::<PV_NODE>(pos, ss, alpha, beta)
    }

    #[cfg(feature = "search-record")]
    fn record_qnode<const PV_NODE: bool>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        alpha: Value,
        beta: Value,
    ) -> Value {
        let nodes = self.nodes();
        let ply = self.st[ss].ply;
        record!(self, rec => {
            rec.enter(pos.key(), nodes, true, true);
            rec.field(format_args!(
                " ply={ply} pv={} alpha={alpha} beta={beta} check={} r50={}",
                u8::from(PV_NODE),
                u8::from(pos.checkers().any()),
                pos.rule50_count(),
            ));
        });
        let v = self.qsearch_node::<PV_NODE>(pos, ss, alpha, beta);
        let nodes = self.nodes();
        record!(self, rec => rec.leave(v, nodes));
        v
    }

    /// Quiescence search of a node at ply `ss - STACK_OFFSET`. Inlined, so that
    /// the node function stays one of its own and the PGO build can check that
    /// its training reached it.
    #[inline(always)]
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
                pos.board().hash(),
                if PV_NODE { 'Q' } else { 'q' },
                i32::from(pos.checkers().any())
            );
            let saved = self.st[ss].trace_best;
            self.st[ss].trace_best = MOVE_NONE;
            let v = self.enter_qnode::<PV_NODE>(pos, ss, alpha, beta);
            let best = self.st[ss].trace_best;
            trace!(self, "X {} {} {}", self.st[ss].ply, v, trace_move(best));
            self.st[ss].trace_best = saved;
            return v;
        }
        self.enter_qnode::<PV_NODE>(pos, ss, alpha, beta)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one node's steps in their order, which share its state"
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
        let priced = self.priced();
        // Priced: the unpriced node would have returned by here, so what the
        // node searches from now on is a search it would not have made.
        #[cfg(feature = "search-record")]
        let mut unpriced_left = false;

        // No depth left: quiescence settles the captures.
        if depth <= 0 {
            return if pv_node {
                self.qsearch::<true>(pos, ss, alpha, beta)
            } else {
                self.qsearch::<false>(pos, ss, alpha, beta)
            };
        }

        // Extensions must not carry the depth past the stack and the tables.
        depth = depth.min(MAX_PLY - 1);

        let ply = self.st[ss].ply;

        // A move back into an earlier position is there to play, so the side to
        // move has at least a draw.
        #[cfg(feature = "search-record")]
        let entry_window = (alpha, beta);
        if !root_node && alpha < VALUE_DRAW && pos.upcoming_repetition(ply) {
            alpha = value_draw(self.nodes());
            if alpha >= beta {
                record!(self, rec => rec.exit("draw"));
                return alpha;
            }
        }

        debug_assert!(-VALUE_INFINITE <= alpha && alpha < beta && beta <= VALUE_INFINITE);
        debug_assert!(pv_node || alpha == beta - 1);
        debug_assert!(0 < depth && depth < MAX_PLY);
        debug_assert!(!(pv_node && cut_node));

        let mut captures_searched = SearchedList::new();
        let mut quiets_searched = SearchedList::new();

        self.st[ss].in_check = pos.checkers().any();
        let in_check = self.st[ss].in_check;
        let prior_capture = pos.captured_man() != NO_MAN;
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

        // The main thread checks the clock for every thread.
        if self.w.is_mainthread() {
            self.check_time();
        }

        // The deepest ply of a PV line, which the info line's `seldepth` shows.
        if pv_node && self.w.sel_depth < ply + 1 {
            self.w.sel_depth = ply + 1;
        }

        if !root_node {
            // Dead material is a draw here and in quiescence: the evaluation
            // would still add the tempo and the correction.
            if self.stopped() || pos.is_draw(ply) || pos.is_dead_material() || ply >= MAX_PLY {
                record!(self, rec => rec.exit(if self.signals.stop.load(Ordering::Relaxed) {
                    "stop"
                } else {
                    "draw"
                }));
                return if ply >= MAX_PLY && !in_check {
                    self.evaluate(pos)
                } else {
                    value_draw(self.nodes())
                };
            }

            // Mate distance pruning: a mate already found nearer the root is
            // better than any this node could find.
            alpha = mated_in(ply).max(alpha);
            beta = mate_in(ply + 1).min(beta);
            if alpha >= beta {
                record!(self, rec => rec.exit("mdp"));
                return alpha;
            }
        }
        #[cfg(feature = "search-record")]
        if entry_window != (alpha, beta) {
            record!(self, rec => rec.field(format_args!(" alpha_adj={alpha} beta_adj={beta}")));
        }

        let prev_move = self.st[ss - 1].current_move;
        let prev_sq = is_ok(prev_move).then(|| prev_move.to_sq());
        let mut best_move = MOVE_NONE;
        let prior_reduction = self.st[ss - 1].reduction;
        self.st[ss - 1].reduction = 0;
        self.st[ss].stat_score = 0;
        self.st[ss + 2].cutoff_cnt = 0;
        self.st[ss + 1].prior_nmp_fail_high = 0;

        let correction_value = self.correction_value(pos, ss);

        // The transposition table's entry for this position.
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
            (tt_data.mv, !tt_data.mv.is_null() && pos.legal(tt_data.mv))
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

        // The static evaluation. In check it is the one of two plies ago; in a
        // singular search, the one this frame already holds.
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

            // A searched value beats a static one when its bound points the
            // right way.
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

            // Stored without the correction, which will have changed by the
            // next visit.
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

        #[cfg(feature = "search-record")]
        if !in_check && excluded_move.is_null() {
            self.st[ss].record_raw = unadjusted_static_eval;
        }
        record!(self, rec => if rec.is_sampled() {
            if prev_move == MOVE_NULL {
                rec.field(format_args!(" afternull=1"));
            }
            let parent = &self.st[ss - 1];
            let age = if tt_hit { tt_writer.age(tt.generation()) } else { 0 };
            rec.table_entry(
                pos,
                tt_hit,
                tt_data.value,
                tt_data.bound,
                tt_data.depth,
                age,
                tt_data.mv,
            );
            rec.field(format_args!(
                " stored={} follow={} pred={prior_reduction} mate={} officer={} cv={correction_value}",
                u8::from(self.st[ss].tt_pv),
                u8::from(self.st[ss].follow_pv),
                u8::from(self.w.seek_mate),
                u8::from(pos.has_officer(us)),
            ));
            rec.field(format_args!(" pcap={}", u8::from(prior_capture)));
            if parent.static_eval != VALUE_NONE {
                rec.field(format_args!(
                    " ps={} pcheck={}",
                    parent.static_eval,
                    u8::from(parent.in_check)
                ));
            }
            if !in_check {
                rec.field(format_args!(
                    " s={static_eval} raw={} e={eval} imp0={} oppw={}",
                    self.st[ss].record_raw,
                    u8::from(improving),
                    u8::from(opponent_worsening),
                ));
                rec.position_field(pos);
            }
        });

        // The parent reduced this move before its evaluation was known. A move
        // that cost its side nothing gets a ply back; one that clearly did
        // loses another.
        if prior_reduction >= P.hindsight_extend_reduction() && !opponent_worsening {
            depth += 1;
        }
        if prior_reduction >= P.hindsight_cut_reduction()
            && depth >= 2
            && static_eval + self.st[ss - 1].static_eval > P.hindsight_eval_sum()
        {
            depth -= 1;
        }
        record!(self, rec => rec.field(format_args!(" d1={depth}")));

        // The table cutoff's depth margin, and every other test of it.
        #[cfg(feature = "search-record")]
        if self
            .w
            .record
            .as_deref_mut()
            .is_some_and(|rec| rec.is_sampled())
            && !pv_node
            && excluded_move.is_null()
            && is_valid(tt_data.value)
        {
            let high = tt_data.value >= beta;
            let bound = tt_data
                .bound
                .includes(if high { Bound::Lower } else { Bound::Upper });
            let node_test = cut_node == high || depth > P.tt_cutoff_any_node_depth();
            let agrees = self.next_agrees(pos, tt_data.mv, tt_legal, tt_data.value, depth, beta);
            let contracts =
                bound && node_test && agrees && pos.rule50_count() < P.tt_cutoff_max_rule50();
            record!(self, rec => {
                rec.gate(
                    "ttc_g",
                    contracts,
                    Some(tt_data.depth - depth),
                    1 - i32::from(tt_data.value <= beta),
                );
                rec.field(format_args!(" ttc_nt={}", u8::from(node_test)));
            });
        }

        // Transposition cutoff, off the PV only: a stored value of enough depth
        // answers for the node.
        if !pv_node
            && excluded_move.is_null()
            && is_valid(tt_data.value)
            && tt_data.depth > depth - i32::from(tt_data.value <= beta)
        {
            // The stored bound proves a fail high or a fail low.
            if tt_data.bound.includes(if tt_data.value >= beta {
                Bound::Lower
            } else {
                Bound::Upper
            }) && (cut_node == (tt_data.value >= beta) || depth > P.tt_cutoff_any_node_depth())
            {
                record!(self, rec => if priced
                    && !tt_data.mv.is_null()
                    && tt_data.value >= beta
                    && (!tt_capture
                        || (prev_sq.is_some()
                            && self.st[ss - 1].move_count < P.tt_cutoff_prev_move_count()
                            && !prior_capture))
                {
                    rec.field(format_args!(" ttrew=1"));
                });
                if !priced && !tt_data.mv.is_null() && tt_data.value >= beta {
                    // Reward the stored quiet move for cutting again.
                    if !tt_capture {
                        self.update_quiet_histories(
                            pos,
                            ss,
                            tt_data.mv,
                            P.tt_cutoff_quiet_bonus() * depth,
                        );
                    }

                    // Mark down the parent's quiet move that it refutes, if
                    // tried early.
                    if let Some(prev_sq) = prev_sq
                        && self.st[ss - 1].move_count < P.tt_cutoff_prev_move_count()
                        && !prior_capture
                    {
                        self.update_continuation_histories(
                            ss - 1,
                            pos.man_on(prev_sq),
                            prev_sq.index(),
                            P.tt_cutoff_prev_malus(),
                        );
                    }
                }

                // The entry knows nothing of the fifty-move counter, so it is
                // not used when the counter is high.
                if pos.rule50_count() < P.tt_cutoff_max_rule50() {
                    if depth >= P.tt_cutoff_verify_depth()
                        && !tt_data.mv.is_null()
                        && tt_legal
                        && !is_decisive(tt_data.value)
                    {
                        pos.do_move(tt_data.mv, |_| ());
                        let next_pos_key = pos.key();
                        let (_, tt_data_next, _) = tt.probe(next_pos_key);
                        pos.undo_move(tt_data.mv);

                        // At high depth the entry after the stored move must
                        // agree on the side of beta. The `cfg!` is a literal, so
                        // other builds compile these tests as without a flag.
                        if !is_valid(tt_data_next.value)
                            && (cfg!(not(feature = "search-record")) || !priced)
                        {
                            record!(self, rec => rec.exit("ttcut"));
                            return tt_data.value;
                        }
                        if (tt_data.value >= beta) == (-tt_data_next.value >= beta)
                            && (cfg!(not(feature = "search-record")) || !priced)
                        {
                            record!(self, rec => rec.exit("ttcut"));
                            return tt_data.value;
                        }
                        #[cfg(feature = "search-record")]
                        if priced
                            && (!is_valid(tt_data_next.value)
                                || (tt_data.value >= beta) == (-tt_data_next.value >= beta))
                        {
                            unpriced_left = true;
                            record!(self, rec => rec.would_table_cut(tt_data.value >= beta));
                        }
                    } else {
                        if !priced {
                            record!(self, rec => rec.exit("ttcut"));
                            return tt_data.value;
                        }
                        #[cfg(feature = "search-record")]
                        {
                            unpriced_left = true;
                        }
                        record!(self, rec => rec.would_table_cut(tt_data.value >= beta));
                    }
                }
            }
            // Deep enough, but its bound proves nothing here: lower the entry's
            // depth, so that it is replaced sooner.
            else if depth > P.tt_penalize_min_depth() {
                if !priced {
                    tt_writer.penalize(1);
                }
                record!(self, rec => if priced {
                    rec.field(format_args!(" ttpen=1"));
                });
            }
        }

        // A position in the tablebases.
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
            record!(self, rec => rec.exit("tb"));
            return value;
        }

        'moves_loop: {
            if in_check {
                break 'moves_loop;
            }

            // How far the last quiet move shifted the evaluation is a first
            // hint of its worth.
            if is_ok(prev_move) && !self.st[ss - 1].in_check && !prior_capture {
                let eval_diff = (-(self.st[ss - 1].static_eval + static_eval))
                    .clamp(P.eval_diff_min(), P.eval_diff_max())
                    + P.eval_diff_offset();
                self.w.main_history[(!us) as usize][prev_move.index()]
                    .update(eval_diff * P.eval_diff_main());
                if let Some(prev_sq) = prev_sq
                    && !tt_hit
                    && type_of(pos.man_on(prev_sq)) != PAWN
                    && !prev_move.is_promotion()
                {
                    self.shared.pawn_entry(pos.pawn_key())[pos.man_on(prev_sq)][prev_sq.index()]
                        .update(eval_diff * P.eval_diff_pawn());
                }
            }

            // Razoring: so far below alpha that only captures can help.
            record!(self, rec => {
                rec.rule(RAZOR, false);
                rec.gate(
                    "razor_g",
                    all_node && !self.w.seek_mate,
                    Some(alpha - eval),
                    P.razor_margin() * depth,
                );
            });
            if all_node && eval < alpha - P.razor_margin() * depth && !self.w.seek_mate {
                record!(self, rec => rec.rule(RAZOR, true));
                #[cfg(feature = "search-record")]
                {
                    unpriced_left |= priced;
                }
                if !priced {
                    record!(self, rec => rec.exit("razor"));
                    return self.qsearch::<false>(pos, ss, alpha, beta);
                }
            }

            // Reverse futility: so far above beta that the opponent is not
            // expected to make it up.
            record!(self, rec => rec.rule(REVERSE_FUTILITY, false));
            // The margin the test below compares with, taken whether or not its
            // other tests hold.
            #[cfg(feature = "search-record")]
            if self
                .w
                .record
                .as_deref_mut()
                .is_some_and(|rec| rec.is_sampled())
            {
                let mult = (P.fut_mult_base() + depth * P.fut_mult_depth()).min(P.fut_mult_max())
                    - P.fut_mult_no_tt_hit() * i32::from(!self.st[ss].tt_hit);
                let margin = mult * depth
                    - (P.fut_improving() * i32::from(improving)
                        + P.fut_opp_worsening() * i32::from(opponent_worsening))
                        * mult
                        / 1024
                    + correction_value.abs() / P.fut_corr_div();
                let contracts = !self.st[ss].tt_pv
                    && depth < (if self.w.seek_mate { 6 } else { 19 })
                    && (tt_data.mv.is_null() || tt_capture)
                    && !is_loss(beta)
                    && !is_win(eval);
                record!(self, rec => rec.gate("rfp_g", contracts, Some(eval - beta), margin));
            }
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
                    record!(self, rec => rec.rule(REVERSE_FUTILITY, true));
                    #[cfg(feature = "search-record")]
                    {
                        unpriced_left |= priced;
                    }
                    if !priced {
                        record!(self, rec => rec.exit("rfp"));
                        return (P.fut_return_beta() * beta + P.fut_return_eval() * eval) / 1024;
                    }
                }
            }

            // Null move: if passing still holds beta, a real move will too.
            // The gates of the test below that are not its margin, and the margin.
            #[cfg(feature = "search-record")]
            let (null_contracts, null_margin) = (
                cut_node
                    && excluded_move.is_null()
                    && pos.has_officer(us)
                    && ply >= self.w.nmp_min_ply
                    && beta >= P.nmp_min_beta(),
                P.nmp_base()
                    - P.nmp_depth_mul() * depth
                    - P.nmp_improving() * i32::from(improving)
                    - P.nmp_fail_high_bonus() * self.st[ss].prior_nmp_fail_high,
            );
            record!(self, rec => {
                rec.rule(NULL_MOVE, false);
                rec.gate("nmp_g", null_contracts, Some(static_eval - beta), null_margin);
                rec.field(format_args!(" nmp_prior={}", self.st[ss].prior_nmp_fail_high));
            });
            if cut_node
                && static_eval + P.nmp_fail_high_bonus() * self.st[ss].prior_nmp_fail_high
                    >= beta - P.nmp_depth_mul() * depth - P.nmp_improving() * i32::from(improving)
                        + P.nmp_base()
                && excluded_move.is_null()
                && pos.has_officer(us)
                && ply >= self.w.nmp_min_ply
                && beta >= P.nmp_min_beta()
            {
                debug_assert!(prev_move != MOVE_NULL);

                // Deeper nodes and wider margins reduce more. Every other
                // thread reduces a ply less, so that the threads' trees differ.
                let mut r = P.nmp_r_base()
                    + depth / P.nmp_r_depth_div()
                    + ((static_eval - beta) / P.nmp_r_eval_div()).clamp(0, ply / 2)
                    - i32::from(self.w.thread_idx & 1 != 0);
                r -= i32::from(self.w.seek_mate) * r / 2;
                record!(self, rec => {
                    rec.rule(NULL_MOVE, true);
                    rec.field(format_args!(" nmp_gate=1 nmp_r={r}"));
                });
                #[cfg(feature = "search-record")]
                let (before_null, nodes_before_null) =
                    (self.counts(ss), self.w.nodes.load(Ordering::Relaxed));
                self.do_null_move(pos, ss);

                let null_value =
                    -self.search::<NON_PV>(pos, ss + 1, -beta, -beta + 1, depth - r, false);

                pos.undo_null_move();
                record!(self, rec => rec.field(format_args!(
                    " nmp_v={null_value} nmp_n={}",
                    self.w.nodes.load(Ordering::Relaxed) - nodes_before_null
                )));
                #[cfg(feature = "search-record")]
                if priced {
                    if unpriced_left {
                        self.restore_counts(ss, before_null);
                    }
                    let cut =
                        self.price_null_move(pos, ss, beta, depth, r, null_value, unpriced_left);
                    unpriced_left |= cut;
                    if !cut
                        && null_value < beta
                        && null_value >= beta - P.nmp_near_miss()
                        && depth >= 2
                    {
                        record!(self, rec => rec.field(format_args!(" nmp_near=1")));
                    }
                }

                // A win found after passing the turn is not a proven win.
                if !priced && null_value >= beta && !is_win(null_value) {
                    if self.w.nmp_min_ply != 0 || depth < P.nmp_verify_depth() {
                        self.st[ss].prior_nmp_fail_high += 1;
                        record!(self, rec => rec.exit("nmp"));
                        return null_value;
                    }

                    debug_assert!(self.w.nmp_min_ply == 0);

                    // Verification: in zugzwang passing is better than any
                    // move, so at high depth a search with the null move off
                    // must confirm the cutoff.
                    self.w.nmp_min_ply = ply + 3 * (depth - r) / 4;

                    let v = self.search::<NON_PV>(pos, ss, beta - 1, beta, depth - r, false);

                    self.w.nmp_min_ply = 0;
                    record!(self, rec => rec.field(format_args!(" nmp_ver={v}")));

                    if v >= beta {
                        self.st[ss].prior_nmp_fail_high += 1;
                        record!(self, rec => rec.exit("nmp"));
                        return null_value;
                    }
                }
                // The null move only just failed: this node will probably fail
                // high, so search it a ply shallower.
                else if !priced
                    && null_value < beta
                    && null_value >= beta - P.nmp_near_miss()
                    && depth >= 2
                {
                    depth -= 1;
                    record!(self, rec => rec.field(format_args!(" nmp_near=1")));
                }
            }
            // Priced, the null search runs wherever its contracts hold, so that
            // the record has its outcome outside the margin gate too.
            #[cfg(feature = "search-record")]
            if priced && null_contracts && static_eval - beta < null_margin {
                self.price_free_null_move(pos, ss, beta, depth, static_eval - beta);
            }

            improving |= self.st[ss].static_eval >= beta;
            record!(self, rec => rec.field(format_args!(" imp1={}", u8::from(improving))));

            // Internal iterative reduction: with no stored move to try first,
            // search shallower and leave one for the next visit.
            if !self.st[ss].follow_pv
                && !all_node
                && depth >= P.iir_min_depth()
                && tt_data.mv.is_null()
            {
                depth -= 1;
            }

            // ProbCut: a capture that beats beta by a margin at a reduced depth
            // is taken to beat it at the full one.
            let prob_cut_beta =
                beta + P.probcut_margin() - P.probcut_improving() * i32::from(improving);
            record!(self, rec => {
                rec.rule(PROBCUT, false);
                rec.gate(
                    "pc_g",
                    depth >= P.probcut_min_depth() && !is_decisive(beta),
                    is_valid(tt_data.value).then(|| tt_data.value - beta),
                    prob_cut_beta - beta,
                );
            });
            // Whether the margin gate passes: the table's value does not already
            // rule the bar out.
            #[cfg(feature = "search-record")]
            let probcut_gate = !(is_valid(tt_data.value) && tt_data.value < prob_cut_beta);
            // Priced, the search runs wherever its contracts hold.
            if depth >= P.probcut_min_depth()
                && !is_decisive(beta)
                && (!(is_valid(tt_data.value) && tt_data.value < prob_cut_beta)
                    || (cfg!(feature = "search-record") && priced))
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
                record!(self, rec => {
                    rec.rule(PROBCUT, probcut_gate);
                    rec.field(format_args!(
                        " pc_gate={} pc_beta={prob_cut_beta} pc_depth={prob_cut_depth}",
                        u8::from(probcut_gate)
                    ));
                });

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

                    #[cfg(feature = "search-record")]
                    let before_capture = self.counts(ss);
                    self.do_move(pos, m, capture, ss);

                    // Quiescence first: it is cheap and rejects most captures.
                    let mut value =
                        -self.qsearch::<false>(pos, ss + 1, -prob_cut_beta, -prob_cut_beta + 1);
                    #[cfg(feature = "search-record")]
                    let first_value = value;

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

                    self.undo_move(pos, m);
                    #[cfg(feature = "search-record")]
                    if priced && (unpriced_left || !probcut_gate) {
                        self.restore_counts(ss, before_capture);
                    }
                    record!(self, rec => {
                        if first_value >= prob_cut_beta && prob_cut_depth > 0 {
                            rec.item(format_args!("{m},{first_value},{value}"));
                        } else {
                            rec.item(format_args!("{m},{first_value},-"));
                        }
                    });

                    // Priced, the cut is written and neither stored nor taken;
                    // the loop ends where the search would have returned.
                    #[cfg(feature = "search-record")]
                    if priced && value >= prob_cut_beta {
                        if is_decisive(value) {
                            record!(self, rec => rec.field_once(" pc_store=1"));
                            continue;
                        }
                        record!(self, rec => rec.field(format_args!(
                            " pc_cut={m} pc_value={value}"
                        )));
                        unpriced_left |= probcut_gate;
                        break;
                    }

                    if value >= prob_cut_beta {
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
                            record!(self, rec => rec.exit("probcut"));
                            return value - (prob_cut_beta - beta);
                        }
                    }
                }
            }
        }

        // A node in check skips all the pruning above.

        // ProbCut from the table alone: a stored lower bound well above beta
        // and nearly deep enough.
        let prob_cut_beta = beta + P.small_probcut_margin();
        record!(self, rec => {
            rec.rule(TABLE_PROBCUT, false);
            rec.gate(
                "smallpc_g",
                tt_data.bound.includes(Bound::Lower)
                    && tt_data.depth >= depth - P.small_probcut_depth()
                    && !is_decisive(beta)
                    && is_valid(tt_data.value)
                    && !is_decisive(tt_data.value)
                    && !self.w.seek_mate,
                is_valid(tt_data.value).then(|| tt_data.value - beta),
                P.small_probcut_margin(),
            );
        });
        if tt_data.bound.includes(Bound::Lower)
            && tt_data.depth >= depth - P.small_probcut_depth()
            && tt_data.value >= prob_cut_beta
            && !is_decisive(beta)
            && is_valid(tt_data.value)
            && !is_decisive(tt_data.value)
            && !self.w.seek_mate
        {
            record!(self, rec => rec.rule(TABLE_PROBCUT, true));
            #[cfg(feature = "search-record")]
            {
                unpriced_left |= priced;
            }
            if !priced {
                record!(self, rec => rec.exit("smallpc"));
                return prob_cut_beta;
            }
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
        record!(self, rec => {
            rec.field(format_args!(" dm={depth}"));
            if rec.is_kept() {
                mp.record_lists();
            }
        });

        let mut value = best_value;
        let mut move_count = 0;
        // Priced, the count limit drops nothing and is remembered instead, and
        // the moves it would not have dropped are counted on their own.
        #[cfg(feature = "search-record")]
        let mut past_count_limit = false;
        #[cfg(feature = "search-record")]
        let mut unpriced_count = 0;

        loop {
            let m = mp.next_move(pos, &self.picker_tables());
            if m.is_null() {
                break;
            }
            debug_assert!(is_ok(m));

            if m == excluded_move {
                continue;
            }

            // The root searches its own list: without the moves `searchmoves`
            // leaves out, the lines already searched and the moves the
            // tablebases rank lower.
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
            let moved_piece = pos.moved_man(m);
            let gives_check = pos.gives_check(m);
            let to = m.to_sq();
            let toi = to.index();

            let mut new_depth = depth - 1;

            // The count the reduction reads: the move count, less, priced, the
            // quiets the count limit would have dropped before this move.
            #[cfg(not(feature = "search-record"))]
            let rank = move_count;
            #[cfg(feature = "search-record")]
            let mut unpriced_skips = priced && past_count_limit && !capture && !in_check;
            #[cfg(feature = "search-record")]
            let rank = {
                unpriced_count += i32::from(!unpriced_skips);
                if unpriced_skips {
                    move_count
                } else {
                    unpriced_count
                }
            };
            #[cfg(feature = "search-record")]
            if priced {
                self.st[ss].move_count = rank;
            }

            let mut r = self.reduction(improving, depth, rank);

            if pv_node {
                r -= P.lmr_pv_node();
            }

            // A position that was once on the PV is reduced more here, for the
            // pruning, and less in the late move reduction below.
            if self.st[ss].tt_pv {
                r += P.lmr_tt_pv();
            }
            record!(self, rec => {
                rec.move_start(pos, &mp, m, move_count, depth, alpha, best_value);
                rec.move_field(format_args!(" r_pre={r}"));
            });
            #[cfg(feature = "search-record")]
            if priced {
                record!(self, rec => rec.move_field(format_args!(" prank={unpriced_count}")));
                if past_count_limit {
                    record!(self, rec => {
                        rec.at_limit();
                        if unpriced_skips {
                            rec.would("count");
                        }
                    });
                }
            }

            // Pruning of single moves, once one is known not to lose.
            if !root_node && pos.has_officer(us) && !is_loss(best_value) {
                record!(self, rec => rec.move_gate(
                    "count_g",
                    !capture && !in_check,
                    rank,
                    (P.mcp_base() + depth * depth) / (P.mcp_divisor() - i32::from(improving)),
                ));

                // Late move pruning: after enough moves for this depth, no more
                // quiets.
                if move_count
                    >= (P.mcp_base() + depth * depth) / (P.mcp_divisor() - i32::from(improving))
                {
                    if !priced {
                        record!(self, rec => if !in_check {
                            let tables = record_tables!(self);
                            rec.count_limit(
                                pos,
                                &mp,
                                &tables,
                                excluded_move,
                                depth,
                                alpha,
                                best_value,
                            );
                        });
                        mp.skip_quiet_moves();
                    }
                    #[cfg(feature = "search-record")]
                    if priced {
                        past_count_limit = true;
                        record!(self, rec => rec.at_limit());
                    }
                }

                // The depth this move would be searched to.
                let mut lmr_depth = new_depth - r / 1024;

                if capture || gives_check {
                    let captured_piece = pos.man_on(to);
                    let (a, b, c, d) = capture_index(pos, m, pos.attacked(AttackedBy::Anything));
                    let capt_hist = self.w.capture_history[a][b][c][d].get();

                    record!(self, rec => rec.move_gate(
                        "capfut_g",
                        !gives_check && lmr_depth < P.cap_fut_max_lmr_depth(),
                        alpha - self.st[ss].static_eval - PIECE_VALUE[captured_piece],
                        P.cap_fut_base()
                            + P.cap_fut_lmr_depth() * lmr_depth
                            + P.cap_fut_hist() * capt_hist / 1024,
                    ));

                    // Futility pruning: even with the captured piece the
                    // evaluation stays below alpha.
                    if !gives_check && lmr_depth < P.cap_fut_max_lmr_depth() {
                        let futility_value = self.st[ss].static_eval
                            + P.cap_fut_base()
                            + P.cap_fut_lmr_depth() * lmr_depth
                            + PIECE_VALUE[captured_piece]
                            + P.cap_fut_hist() * capt_hist / 1024;

                        if futility_value <= alpha {
                            if !priced {
                                record!(self, rec => rec.pruned("capfut", lmr_depth));
                                continue;
                            }
                            #[cfg(feature = "search-record")]
                            {
                                unpriced_skips = true;
                            }
                            record!(self, rec => rec.would("capfut"));
                        }
                    }

                    // SEE pruning: the exchange loses too much. Below a draw
                    // score the side's last piece may still be given up, since
                    // that can force stalemate.
                    let margin = P.cap_see_depth() * depth + capt_hist * P.cap_see_hist() / 1024;
                    record!(self, rec => if rec.is_sampled() {
                        rec.move_gate(
                            "capsee_g",
                            alpha >= VALUE_DRAW || !pos.is_only_officer(us, m.from_sq()),
                            -record::exact_exchange(pos, m),
                            margin,
                        );
                    });
                    if (alpha >= VALUE_DRAW || !pos.is_only_officer(us, m.from_sq()))
                        && !pos.see_ge(m, -margin)
                    {
                        if !priced {
                            record!(self, rec => rec.pruned("capsee", lmr_depth));
                            continue;
                        }
                        #[cfg(feature = "search-record")]
                        {
                            unpriced_skips = true;
                        }
                        record!(self, rec => rec.would("capsee"));
                    }
                } else if !self.st[ss].follow_pv || !pv_node {
                    let mut history = (P.quiet_hist_cont0() * cont_hist[0][moved_piece][toi].get()
                        + P.quiet_hist_cont1() * cont_hist[1][moved_piece][toi].get()
                        + P.quiet_hist_pawn()
                            * self.shared.pawn_entry(pos.pawn_key())[moved_piece][toi].get())
                        / 1024;

                    record!(self, rec => rec.move_gate(
                        "hist_g",
                        true,
                        -history,
                        -(P.quiet_cont_prune() * depth),
                    ));

                    // History pruning: the move has done badly after the moves
                    // before it.
                    if history < P.quiet_cont_prune() * depth {
                        if !priced {
                            record!(self, rec => rec.pruned("hist", lmr_depth));
                            continue;
                        }
                        #[cfg(feature = "search-record")]
                        {
                            unpriced_skips = true;
                        }
                        record!(self, rec => rec.would("hist"));
                    }

                    history += P.quiet_hist_main()
                        * self.w.main_history[us as usize][m.index()].get()
                        / 32;

                    lmr_depth += history / lmr_divisor(depth);

                    let futility_value = self.st[ss].static_eval
                        + P.quiet_fut_lmr_depth() * lmr_depth
                        + P.quiet_fut_above_alpha() * i32::from(self.st[ss].static_eval > alpha)
                        + P.quiet_fut_base();

                    record!(self, rec => rec.move_gate(
                        "quietfut_g",
                        !in_check && lmr_depth < P.quiet_fut_max_lmr_depth(),
                        alpha - self.st[ss].static_eval,
                        futility_value - self.st[ss].static_eval,
                    ));

                    // Futility pruning: the evaluation plus what a quiet move
                    // may gain stays below alpha.
                    if !in_check
                        && lmr_depth < P.quiet_fut_max_lmr_depth()
                        && futility_value <= alpha
                    {
                        if !priced {
                            if best_value <= futility_value && !is_win(futility_value) {
                                best_value = futility_value;
                            }
                            record!(self, rec => rec.pruned("quietfut", lmr_depth));
                            continue;
                        }
                        #[cfg(feature = "search-record")]
                        {
                            unpriced_skips = true;
                        }
                        record!(self, rec => {
                            rec.would("quietfut");
                            rec.move_field(format_args!(" fv={futility_value}"));
                        });
                    }

                    lmr_depth = lmr_depth.max(0);

                    record!(self, rec => if rec.is_sampled() {
                        rec.move_gate(
                            "quietsee_g",
                            true,
                            -record::exact_exchange(pos, m),
                            P.quiet_see() * lmr_depth * lmr_depth,
                        );
                    });

                    // SEE pruning: the move loses material.
                    if !pos.see_ge(m, -P.quiet_see() * lmr_depth * lmr_depth) {
                        if !priced {
                            record!(self, rec => rec.pruned("quietsee", lmr_depth));
                            continue;
                        }
                        #[cfg(feature = "search-record")]
                        {
                            unpriced_skips = true;
                        }
                        record!(self, rec => rec.would("quietsee"));
                    }
                }
                record!(self, rec => rec.move_field(format_args!(" pd={lmr_depth}")));
            }

            // Singular extension: if every other move falls well short of the
            // stored one, that one is searched deeper.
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
                #[cfg(feature = "search-record")]
                let attempt_depth = depth;
                #[cfg(feature = "search-record")]
                let before_attempt = self.counts(ss);
                #[cfg(feature = "search-record")]
                let mut multicut_withheld = false;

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
                #[cfg(feature = "search-record")]
                if priced && (unpriced_left || unpriced_skips) {
                    self.restore_counts(ss, before_attempt);
                }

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
                // Multi-cut: another move beats beta as well, so the node fails
                // high.
                else if value >= beta && !is_decisive(value) {
                    // The `cfg!` is a literal, so other builds compile the cut
                    // as without a flag.
                    if cfg!(not(feature = "search-record")) || !priced {
                        self.w.tt_move_history.update(
                            P.multicut_tt_move_hist() - P.multicut_tt_move_hist_depth() * depth,
                        );

                        if !in_check && value > self.st[ss].static_eval {
                            let bonus = ((value - self.st[ss].static_eval) * P.multicut_corr()
                                / 1024)
                                .clamp(-CORRECTION_HISTORY_LIMIT / 4, CORRECTION_HISTORY_LIMIT / 4);
                            self.update_correction_history(
                                pos,
                                ss,
                                P.multicut_corr_scale() * bonus / 1024,
                            );
                            record!(self, rec => rec.correction(
                                pos,
                                &self.st[..ss],
                                "multicut",
                                ply,
                                depth,
                                value,
                                self.st[ss].static_eval,
                                self.st[ss].record_raw,
                                correction_value,
                                P.multicut_corr_scale() * bonus / 1024,
                                excluded_move,
                            ));
                        }

                        record!(self, rec => {
                            rec.singular(format_args!(
                                "ply={ply} d={attempt_depth} move={m} ttv={} ttd={} ttb={} \
                                 bar={singular_beta} xd={singular_depth} xv={value} multicut=1",
                                tt_data.value,
                                tt_data.depth,
                                record::bound_letter(tt_data.bound),
                            ));
                            rec.move_done(format_args!("end=multicut"));
                            rec.exit("multicut");
                        });
                        return value;
                    }
                    // Priced, the multi-cut is written and not taken, and its
                    // history and correction writes are not made.
                    #[cfg(feature = "search-record")]
                    {
                        multicut_withheld = true;
                        unpriced_left = true;
                        record!(self, rec => rec.field(format_args!(
                            " mc_cut=1 mc_value={value}"
                        )));
                    }
                }
                // Negative extension: the move is not singular, so it is
                // searched shallower.
                else if tt_data.value >= beta || cut_node {
                    extension = P.se_negative_extension();
                }
                record!(self, rec => rec.singular(format_args!(
                    "ply={ply} d={attempt_depth} move={m} ttv={} ttd={} ttb={} \
                     bar={singular_beta} xd={singular_depth} xv={value} ext={extension}{}",
                    tt_data.value,
                    tt_data.depth,
                    record::bound_letter(tt_data.bound),
                    if multicut_withheld { " multicut=1" } else { "" },
                )));
            }

            let node_count = if root_node { self.nodes() } else { 0 };

            // For a move the unpriced node would not have searched, everything
            // its searches leave on the frames is taken back below.
            #[cfg(feature = "search-record")]
            let before_searches = self.counts(ss);
            #[cfg(feature = "search-record")]
            let mut own_value: Option<Value> = None;
            record!(self, rec => rec.make(m, self.w.nodes.load(Ordering::Relaxed)));
            self.do_move(pos, m, capture, ss);

            new_depth += extension;
            record!(self, rec => rec.move_field(format_args!(" ext={extension} nd={new_depth}")));

            // The late move reduction `r`, in 1024ths of a ply.
            if pv_node || depth > 1 {
                // Less for a position once on the PV, and less still when its
                // entry is good.
                if self.st[ss].tt_pv {
                    r -= P.lmr_tt_pv_base()
                        + i32::from(pv_node) * P.lmr_tt_pv_pv_node()
                        + i32::from(is_valid(tt_data.value) && tt_data.value > alpha)
                            * P.lmr_tt_pv_above_alpha()
                        + i32::from(tt_data.depth >= depth)
                            * (P.lmr_tt_pv_deep_tt()
                                + i32::from(cut_node) * P.lmr_tt_pv_deep_tt_cut());
                }

                // A constant offset for all the terms.
                r += P.lmr_offset();

                r -= rank * P.lmr_move_count();
                r -= correction_value.abs() / P.lmr_corr_div();

                // A cut node should cut on its first moves, so later ones are
                // reduced more.
                if cut_node {
                    r += P.lmr_cut_node()
                        + P.lmr_cut_node_no_tt_move() * i32::from(tt_data.mv.is_null());
                }

                // The stored move is a capture, so a quiet move is less likely
                // to be best.
                if tt_capture {
                    r += P.lmr_tt_capture();
                }

                // The moves before this one were mostly refuted, so this one
                // probably is too.
                if self.st[ss + 1].cutoff_cnt > 1 {
                    r += P.lmr_cutoff_cnt()
                        + P.lmr_cutoff_cnt_many() * i32::from(self.st[ss + 1].cutoff_cnt > 2)
                        + P.lmr_cutoff_cnt_all_node() * i32::from(all_node);
                }
                // The stored move is the most likely best, so it is reduced
                // less.
                else if m == tt_data.mv {
                    r -= P.lmr_tt_move();
                }

                if capture {
                    let (a, b, c, d) = self.st[ss].capture_entry;
                    self.st[ss].stat_score = (P.stat_score_capture_value()
                        * PIECE_VALUE[pos.captured_man()]
                        + P.stat_score_capture_hist() * self.w.capture_history[a][b][c][d].get())
                        / 128;
                } else {
                    self.st[ss].stat_score = (P.stat_score_main()
                        * self.w.main_history[us as usize][m.index()].get()
                        + P.stat_score_cont0() * cont_hist[0][moved_piece][toi].get()
                        + P.stat_score_cont1() * cont_hist[1][moved_piece][toi].get())
                        / 1024;
                }

                // A good history reduces less, a bad one more.
                r -= self.st[ss].stat_score * P.lmr_stat_score() / 4096;

                if !capture && !is_decisive(alpha) {
                    r += P.lmr_alpha_eval_mul()
                        * (alpha - eval).clamp(P.lmr_alpha_eval_min(), P.lmr_alpha_eval_max());
                }

                // At an all-node every move should fail low, so all reductions
                // grow.
                if all_node {
                    r += r * P.lmr_all_node_mul()
                        / (P.lmr_all_node_depth_mul() * depth + P.lmr_all_node_base());
                }

                // When looking for a mate, checks are reduced less and other
                // moves more.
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
            record!(self, rec => {
                rec.move_field(format_args!(" r={r}"));
                if pv_node || depth > 1 {
                    rec.move_field(format_args!(" stat={}", self.st[ss].stat_score));
                }
            });

            // The reduced search, with a null window.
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
                record!(self, rec => rec.move_field(format_args!(" red_d={d} red_v={value}")));
                #[cfg(feature = "search-record")]
                let (full_depth, reduced_value) = (new_depth, value);

                // It beat alpha, so search again unreduced: a ply deeper if it
                // did very well, a ply shallower if only just.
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
                        record!(self, rec => rec.move_field(format_args!(
                            " re_d={new_depth} re_v={value}"
                        )));
                    }

                    self.update_continuation_histories(ss, moved_piece, toi, P.lmr_cont_bonus());
                }

                // Priced, a reduced move is searched in full whatever it
                // returned, unless it just was.
                #[cfg(feature = "search-record")]
                if priced && d < full_depth && !(reduced_value > alpha && new_depth > d) {
                    own_value = Some(value);
                    let before_full = self.counts(ss);
                    value = -self.search::<NON_PV>(
                        pos,
                        ss + 1,
                        -(alpha + 1),
                        -alpha,
                        full_depth,
                        !cut_node,
                    );
                    self.restore_counts(ss, before_full);
                    record!(self, rec => rec.move_field(format_args!(
                        " re_d={full_depth} re_v={value}"
                    )));
                }
            }
            // Moves the reduction does not apply to, outside the PV's first: a
            // null window, a ply or two shallower when `r` is large.
            else if !pv_node || move_count > 1 {
                if tt_data.mv.is_null() {
                    r += P.full_no_tt_move();
                }
                record!(self, rec => rec.move_field(format_args!(
                    " zw_add={}",
                    if tt_data.mv.is_null() {
                        P.full_no_tt_move()
                    } else {
                        0
                    }
                )));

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
                record!(self, rec => rec.move_field(format_args!(
                    " zw_d={} zw_v={value}",
                    new_depth
                        - i32::from(r > P.full_reduce_one())
                        - i32::from(r > P.full_reduce_two() && new_depth > 2)
                )));
                // The same for the ply or two taken off here.
                #[cfg(feature = "search-record")]
                if priced && (r > P.full_reduce_one() || (r > P.full_reduce_two() && new_depth > 2))
                {
                    own_value = Some(value);
                    let before_full = self.counts(ss);
                    value = -self.search::<NON_PV>(
                        pos,
                        ss + 1,
                        -(alpha + 1),
                        -alpha,
                        new_depth,
                        !cut_node,
                    );
                    self.restore_counts(ss, before_full);
                    record!(self, rec => rec.move_field(format_args!(
                        " re_d={new_depth} re_v={value}"
                    )));
                }
            }

            #[cfg(feature = "search-record")]
            let before_window = self.counts(ss);

            // On the PV the first move, and any that beats alpha, gets the full
            // window.
            if pv_node && (move_count == 1 || value > alpha) {
                self.st[ss + 1].pv_set = true;
                self.w.pvs[crate::infra::to_usize(ply) + 1].clear();

                // At least a ply for a root move and for a stored move of some
                // depth, so the line does not end in quiescence.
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
                record!(self, rec => rec.move_field(format_args!(
                    " pv_d={new_depth} pv_v={value}"
                )));
            }

            self.undo_move(pos, m);
            // What the unpriced node's search did not beat alpha with, it would
            // not have searched in the full window either.
            #[cfg(feature = "search-record")]
            {
                if move_count > 1 && own_value.is_some_and(|v| v <= alpha) {
                    self.restore_counts(ss, before_window);
                }
                if priced && (unpriced_left || unpriced_skips) {
                    self.restore_counts(ss, before_searches);
                }
            }

            debug_assert!(value > -VALUE_INFINITE && value < VALUE_INFINITE);

            // A stopped search has no value to use.
            if self.stopped() {
                record!(self, rec => rec.exit("stop"));
                return VALUE_ZERO;
            }
            record!(self, rec => rec.searched(value, self.w.nodes.load(Ordering::Relaxed)));

            if root_node {
                self.update_root_move(m, value, alpha, beta, move_count, node_count, ss);
            }

            // Near the horizon a move that ties the best one sometimes replaces
            // it, chosen by the node count.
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
                        self.st[ss].trace_best = m;
                    }
                    record!(self, rec => rec.best(pos, m, move_count));

                    // Before the cutoff, so a line that fails high is kept too.
                    if pv_node && !root_node {
                        self.update_pv(ply, m);
                    }

                    if value >= beta {
                        self.st[ss].cutoff_cnt += i32::from(extension < 2 || pv_node);
                        // Not counted where the unpriced node would not have
                        // cut: it had left, skipped this move or not beaten
                        // alpha with it.
                        #[cfg(feature = "search-record")]
                        if priced
                            && (unpriced_left
                                || unpriced_skips
                                || own_value.is_some_and(|v| v <= alpha))
                        {
                            self.st[ss].cutoff_cnt -= i32::from(extension < 2 || pv_node);
                        }
                        break;
                    }

                    // One move has raised alpha; the rest are less likely to.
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

            // Tried and not best, for the statistics below.
            if m != best_move && crate::infra::to_usize(move_count) <= SEARCHEDLIST_CAPACITY {
                if capture {
                    captures_searched.push(m);
                } else {
                    quiets_searched.push(m);
                }
            }
        }

        record!(self, rec => rec.exit("loop"));

        // A value above beta is pulled toward beta, more at low depth.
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
            record!(self, rec => if rec.is_kept() {
                let tables = record_tables!(self);
                rec.history(pos, &mp, &tables, &self.st[..ss], ply, depth, best_move);
            });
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
        // Every move here failed low, so the quiet move that led here was good:
        // raise its histories, by more the less it was expected.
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

            let prev_piece = pos.man_on(prev_sq);
            self.update_continuation_histories(
                ss - 1,
                prev_piece,
                prev_sq.index(),
                scaled_bonus * P.fl_cont() / 16384,
            );

            self.w.main_history[(!us) as usize][prev_move.index()]
                .update(scaled_bonus * P.fl_main() / 32768);

            if type_of(prev_piece) != PAWN && !prev_move.is_promotion() {
                self.shared.pawn_entry(pos.pawn_key())[prev_piece][prev_sq.index()]
                    .update(scaled_bonus * P.fl_pawn() / 8192);
            }
        }
        // The same for a capture that led here.
        else if prev_sq.is_some() {
            debug_assert!(prior_capture);
            let (a, b, c, d) = self.st[ss - 1].capture_entry;
            self.w.capture_history[a][b][c][d].update(P.fl_capture_bonus());
        }

        if pv_node {
            best_value = best_value.min(max_value);
        }

        // A fail low below a position once on the PV means the move into this
        // one was good, so this one counts as PV too.
        if best_value <= alpha {
            self.st[ss].tt_pv = self.st[ss].tt_pv || self.st[ss - 1].tt_pv;
        }

        // Neither a singular search nor a later MultiPV line may overwrite the
        // entry.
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

        // The value corrects the static evaluation where it bounds it: above it
        // with a best move, below it without one, and never through a capture.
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
            record!(self, rec => rec.correction(
                pos,
                &self.st[..ss],
                "node",
                ply,
                depth,
                best_value,
                self.st[ss].static_eval,
                self.st[ss].record_raw,
                correction_value,
                P.corr_update_scale() * bonus / 1024,
                excluded_move,
            ));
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
        let priced = self.priced();

        // A move back into an earlier position is there to play, so the side to
        // move has at least a draw.
        if alpha < VALUE_DRAW && pos.upcoming_repetition(ply) {
            alpha = value_draw(self.nodes());
            if alpha >= beta {
                record!(self, rec => rec.exit("draw"));
                return alpha;
            }
        }

        if PV_NODE {
            self.st[ss + 1].pv_set = true;
            self.w.pvs[crate::infra::to_usize(ply)].clear();
        }

        let mut best_move = MOVE_NONE;
        self.st[ss].in_check = pos.checkers().any();
        let in_check = self.st[ss].in_check;
        let mut move_count = 0;

        // The deepest ply of a PV line, which the info line's `seldepth` shows.
        if PV_NODE && self.w.sel_depth < ply + 1 {
            self.w.sel_depth = ply + 1;
        }

        if pos.is_draw(ply) || pos.is_dead_material() || ply >= MAX_PLY {
            record!(self, rec => rec.exit("draw"));
            return if ply >= MAX_PLY && !in_check {
                self.evaluate(pos)
            } else {
                VALUE_DRAW
            };
        }

        let pos_key = pos.key();
        let tt = self.tt;
        let (tt_hit, mut tt_data, tt_writer) = tt.probe(pos_key);

        self.st[ss].tt_hit = tt_hit;
        let tt_legal;
        (tt_data.mv, tt_legal) = if tt_hit {
            (tt_data.mv, !tt_data.mv.is_null() && pos.legal(tt_data.mv))
        } else {
            (MOVE_NONE, false)
        };
        tt_data.value = if tt_hit {
            value_from_tt(tt_data.value, ply, pos.rule50_count())
        } else {
            VALUE_NONE
        };
        let pv_hit = tt_hit && tt_data.is_pv;
        record!(self, rec => {
            rec.field(format_args!(" tt={}", u8::from(tt_hit)));
            if tt_hit && is_valid(tt_data.value) {
                rec.field(format_args!(
                    " ttv={} ttb={} ttd={}",
                    tt_data.value,
                    record::bound_letter(tt_data.bound),
                    tt_data.depth
                ));
            }
        });

        // Transposition cutoff, off the PV only.
        if !PV_NODE
            && tt_data.depth >= DEPTH_QS
            && is_valid(tt_data.value)
            && tt_data.bound.includes(if tt_data.value >= beta {
                Bound::Lower
            } else {
                Bound::Upper
            })
        {
            record!(self, rec => rec.exit("ttcut"));
            return tt_data.value;
        }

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

                // A searched value beats a static one when its bound points the
                // right way.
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

            record!(self, rec => {
                rec.field(format_args!(
                    " s={} stand={best_value} refined={}",
                    self.st[ss].static_eval,
                    u8::from(best_value != self.st[ss].static_eval)
                ));
                rec.field(format_args!(
                    " cv={correction_value} stored={} pcap={}",
                    u8::from(pv_hit),
                    u8::from(pos.captured_man() != NO_MAN)
                ));
                rec.table_move(pos, tt_data.mv, tt_legal);
            });

            // Stand pat: nobody has to capture, so an evaluation at beta
            // already cuts.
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
                record!(self, rec => {
                    rec.exit("standpat");
                    if !in_check {
                        rec.position_field(pos);
                    }
                });
                return best_value;
            }

            if best_value > alpha {
                alpha = best_value;
            }

            futility_base = self.st[ss].static_eval + P.qs_futility_margin();
        }

        let cont = [self.st[ss - 1].continuation_history; 6];

        let prev_move = self.st[ss - 1].current_move;
        let prev_sq = is_ok(prev_move).then(|| prev_move.to_sq());

        let mut mp = MovePicker::new(pos, tt_data.mv, tt_legal, DEPTH_QS, cont, ply);

        loop {
            let m = mp.next_move(pos, &self.picker_tables());
            if m.is_null() {
                break;
            }
            debug_assert!(is_ok(m));

            let gives_check = pos.gives_check(m);
            let capture = pos.capture_stage(m);

            move_count += 1;
            record!(self, rec => rec.quiet_search_move(
                pos,
                m,
                alpha,
                gives_check,
                Some(m.to_sq()) == prev_sq
            ));
            // The four tests below as contracts, gap and margin: count, futility,
            // the exchange against alpha, and the exchange alone.
            record!(self, rec => if rec.is_sampled() {
                let prunable = !is_loss(best_value);
                let outside = prunable
                    && !gives_check
                    && Some(m.to_sq()) != prev_sq
                    && !is_loss(futility_base);
                let exchange = record::exact_exchange(pos, m);
                let short = alpha - self.st[ss].static_eval;
                rec.quiet_search_gates([
                    (outside, move_count, P.qs_move_count()),
                    (
                        outside,
                        short - PIECE_VALUE[pos.man_on(m.to_sq())],
                        P.qs_futility_margin(),
                    ),
                    (outside, short - exchange, P.qs_futility_margin()),
                    (prunable && capture, -exchange, -P.qs_see()),
                ]);
            });

            // Pruning of single moves, once one is known not to lose.
            if !is_loss(best_value) {
                // Neither a check nor a recapture: only the first few are
                // tried, and only if they can reach alpha.
                if !gives_check && Some(m.to_sq()) != prev_sq && !is_loss(futility_base) {
                    if move_count > P.qs_move_count() {
                        if !priced || !capture {
                            record!(self, rec => rec.quiet_search_end("count", None));
                            continue;
                        }
                        record!(self, rec => rec.would("count"));
                    }

                    let futility_value = futility_base + PIECE_VALUE[pos.man_on(m.to_sq())];

                    // Futility pruning: the captured piece does not bring the
                    // evaluation to alpha.
                    if futility_value <= alpha {
                        if !priced || !capture {
                            best_value = best_value.max(futility_value);
                            record!(self, rec => rec.quiet_search_end("fut", None));
                            continue;
                        }
                        record!(self, rec => rec.would("fut"));
                    }

                    // SEE pruning: nor does the exchange as a whole.
                    if !pos.see_ge(m, alpha - futility_base) {
                        if !priced || !capture {
                            best_value = best_value.max(alpha.min(futility_base));
                            record!(self, rec => rec.quiet_search_end("see_alpha", None));
                            continue;
                        }
                        record!(self, rec => rec.would("see_alpha"));
                    }
                }

                // A quiet evasion, when another already avoids the loss.
                if !capture {
                    record!(self, rec => rec.quiet_search_end("quiet", None));
                    continue;
                }

                // SEE pruning: the capture loses material.
                if !pos.see_ge(m, P.qs_see()) {
                    if !priced {
                        record!(self, rec => rec.quiet_search_end("see", None));
                        continue;
                    }
                    record!(self, rec => rec.would("see"));
                }
            }

            trace!(self, "Q {} {} {}", ply, trace_move(m), move_count);

            self.do_move(pos, m, capture, ss);
            let value = -self.qsearch::<PV_NODE>(pos, ss + 1, -beta, -alpha);
            self.undo_move(pos, m);
            record!(self, rec => rec.quiet_search_end("-", Some(value)));

            debug_assert!(value > -VALUE_INFINITE && value < VALUE_INFINITE);

            if value > best_value {
                best_value = value;

                if value > alpha {
                    best_move = m;
                    #[cfg(feature = "search-trace")]
                    {
                        self.st[ss].trace_best = m;
                    }

                    // Before the cutoff, so a line that fails high is kept too.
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

        record!(self, rec => rec.exit("loop"));

        if move_count == 0 {
            if in_check {
                return mated_in(ply);
            }

            // Proving stalemate needs the quiet moves, so it is tried only
            // where it is likely: a piece was just taken, and the side has
            // pawns alone with none free to push.
            let us = pos.side_to_move();
            let pawns = pos.pawns(us);
            let pushes = if us == Color::White {
                pawns.0 << 8
            } else {
                pawns.0 >> 8
            };
            if pushes & !pos.occupied().0 == 0
                && !pos.has_officer(us)
                && type_of(pos.captured_man()) >= KNIGHT
                && !pos.has_legal_move()
            {
                best_value = VALUE_DRAW;
            }
        }

        if !is_decisive(best_value) && best_value > beta {
            best_value =
                (P.qs_fail_high_value() * best_value + P.qs_fail_high_beta() * beta) / 1024;
        }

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
        let threats = pos.attacked(AttackedBy::Anything);

        let mut bonus = (P.stats_bonus_depth() * depth - P.stats_bonus_offset())
            .min(P.stats_bonus_max())
            + P.stats_bonus_tt_move() * i32::from(best_move == tt_move)
            + P.stats_bonus_prev_stat() * self.st[ss - 1].stat_score / 1024;
        let malus =
            (P.stats_malus_depth() * depth - P.stats_malus_offset()).min(P.stats_malus_max());

        // The more moves were tried, the more the best one earns.
        let searched = i64::try_from(quiets_searched.len() + captures_searched.len()).unwrap_or(0);
        bonus += count_scaled_bonus(bonus, searched);

        if !pos.capture_stage(best_move) {
            self.update_quiet_histories(pos, ss, best_move, bonus * P.stats_quiet_bonus() / 1024);

            // The other quiets tried are marked down, by an amount rescaled
            // from move to move.
            let mut actual_malus = malus * P.stats_quiet_malus() / 1024;
            for &m in quiets_searched.as_slice() {
                actual_malus = actual_malus * P.stats_quiet_malus_decay() / 1024;
                self.update_quiet_histories(pos, ss, m, -actual_malus);
            }
        } else {
            let (a, b, c, d) = capture_index(pos, best_move, threats);
            self.w.capture_history[a][b][c][d].update(bonus * P.stats_capture_bonus() / 1024);
        }

        // The move refuted was quiet and the parent's first after its stored
        // one: it was ordered too high.
        if self.st[ss - 1].move_count == 1 + i32::from(self.st[ss - 1].tt_hit)
            && pos.captured_man() == NO_MAN
        {
            // The previous ply made a real move: below the root and after a
            // null move its move count is zero.
            if let Some(sq) = prev_sq {
                self.update_continuation_histories(
                    ss - 1,
                    pos.man_on(sq),
                    sq.index(),
                    -malus * P.stats_prev_malus() / 1024,
                );
            }
        }

        // The other captures tried are marked down, whatever the best move was.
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
        // The weight by how many of the histories so far are positive.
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
            // In check only the two nearest moves count.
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
        let raw = m.index();
        self.w.main_history[us as usize][raw].update(bonus);

        let ply = self.st[ss].ply;
        if crate::infra::to_usize(ply) < LOW_PLY_HISTORY_SIZE {
            self.w.low_ply_history[crate::infra::to_usize(ply)][raw]
                .update(bonus * P.quiet_low_ply() / 1024);
        }

        let pc = pos.moved_man(m);
        let to = m.to_sq().index();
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

/// `bonus * n / 256`, rounded down for a negative bonus too.
#[inline(always)]
pub(super) fn count_scaled_bonus(bonus: i32, n: i64) -> i32 {
    to_int((i64::from(bonus) * n).div_euclid(i64::from(P.stats_bonus_count_div())))
}

/// The evaluation as the search uses it: grown with the material on the
/// board, damped as the fifty-move counter rises, kept out of the tablebase
/// range.
pub fn scale_evaluation(raw: Value, pos: &Position) -> Value {
    let mut v = raw;
    let material = P.eval_material_pawn() * pos.pawn_count() + pos.non_pawn_material();
    v += to_int(i64::from(material) * i64::from(v) / i64::from(P.eval_material_div()));
    v -= v * pos.rule50_count() / P.eval_rule50_div();
    v.clamp(VALUE_TB_LOSS_IN_MAX_PLY + 1, VALUE_TB_WIN_IN_MAX_PLY - 1)
}

#[cfg(test)]
mod tests;

/// A move as the trace writes it: UCI, `0000` for none.
#[cfg(feature = "search-trace")]
pub fn trace_move(m: Move) -> String {
    if is_ok(m) {
        m.to_string()
    } else {
        String::from("0000")
    }
}
