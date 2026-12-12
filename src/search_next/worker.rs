//! A search thread's state, Stockfish's `Search::Worker`: the histories it
//! owns, its root moves and counters, and the stack of plies; and the
//! structures the search shares with the engine and the other threads.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use crate::board::Move;
use crate::eval::Evaluator;

use super::history::{
    ButterflyHistory, CapturePieceToHistory, ContinuationCorrectionHistory, LowPlyHistory,
    PieceToHistory, SharedHistories, TTMoveHistory, UINT_16_HISTORY_SIZE, zeroed_table,
};
use super::params::P;
use super::position::NO_PIECE;
use super::timeman::{LimitsType, TimeManagement, TimeOptions};
use super::types::{Depth, MAX_MOVES, MAX_PLY, VALUE_INFINITE, VALUE_NONE, Value};

/// Plies below the root the stack keeps: the continuation updates of the
/// root's child read seven plies back.
pub const STACK_OFFSET: usize = 7;
/// The stack's frames: from seven below the root to two past `MAX_PLY`.
pub const STACK_SIZE: usize = MAX_PLY as usize + 10;

/// A principal variation of at most `MAX_PLY + 1` moves.
#[derive(Clone)]
pub struct PVMoves {
    moves: [Move; MAX_PLY as usize + 1],
    length: usize,
}

impl Default for PVMoves {
    fn default() -> Self {
        Self {
            moves: [Move::NULL; MAX_PLY as usize + 1],
            length: 0,
        }
    }
}

impl PVMoves {
    #[inline(always)]
    pub fn clear(&mut self) {
        self.length = 0;
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.length
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[Move] {
        &self.moves[..self.length]
    }

    /// The variation `m` followed by `child`'s, or `m` alone without one.
    #[inline(always)]
    pub fn update(&mut self, m: Move, child: Option<&Self>) {
        let length = child.map_or(0, |c| c.length);
        if let Some(child) = child {
            debug_assert!(child.length <= MAX_PLY as usize);
            self.moves[1..=length].copy_from_slice(&child.moves[..length]);
        }
        self.moves[0] = m;
        self.length = length + 1;
    }

    /// A root move's variation, cut to `MAX_PLY` moves.
    pub fn assign(&mut self, moves: &[Move]) {
        self.length = moves.len().min(MAX_PLY as usize);
        self.moves[..self.length].copy_from_slice(&moves[..self.length]);
    }
}

/// One ply's frame. The continuation tables are addressed as rows: the
/// shared continuation history by reference, the thread's own continuation
/// correction history and capture history by index.
#[derive(Copy, Clone)]
pub struct Stack<'a> {
    /// Whether this ply's parent gave it a buffer for its variation:
    /// Stockfish's `pv` pointer is not null.
    pub pv_set: bool,
    pub continuation_history: &'a PieceToHistory,
    /// The `[piece][to]` row of the continuation correction history.
    pub continuation_correction_history: (usize, usize),
    /// The capture history entry of the last capture made from this ply.
    pub capture_entry: (usize, usize, usize, usize),
    pub ply: i32,
    pub current_move: Move,
    pub excluded_move: Move,
    pub static_eval: Value,
    pub stat_score: i32,
    pub move_count: i32,
    pub in_check: bool,
    pub tt_pv: bool,
    pub tt_hit: bool,
    pub follow_pv: bool,
    pub cutoff_cnt: i32,
    pub reduction: i32,
    pub prior_nmp_fail_high: i32,
    /// The trace's record of the node's best move so far.
    #[cfg(feature = "search-trace")]
    pub oracle_best: Move,
}

impl<'a> Stack<'a> {
    /// A zeroed frame, as Stockfish value-initialises its stack; the
    /// continuation row points at the sentinel row until a move sets it.
    pub fn zeroed(sentinel: &'a PieceToHistory) -> Self {
        Self {
            pv_set: false,
            continuation_history: sentinel,
            continuation_correction_history: (NO_PIECE, 0),
            capture_entry: (0, 0, 0, 0),
            ply: 0,
            current_move: Move::NULL,
            excluded_move: Move::NULL,
            static_eval: 0,
            stat_score: 0,
            move_count: 0,
            in_check: false,
            tt_pv: false,
            tt_hit: false,
            follow_pv: false,
            cutoff_cnt: 0,
            reduction: 0,
            prior_nmp_fail_high: 0,
            #[cfg(feature = "search-trace")]
            oracle_best: Move::NULL,
        }
    }
}

/// A root move: its scores across iterations and its variation, which
/// for a move that failed low is a refutation.
#[derive(Clone, Debug)]
pub struct RootMove {
    pub effort: u64,
    pub score: Value,
    pub previous_score: Value,
    pub average_score: Value,
    pub mean_squared_score: Value,
    pub uci_score: Value,
    pub inexact_lower: bool,
    pub inexact_upper: bool,
    pub previous_score_exact: bool,
    pub sel_depth: i32,
    pub tb_rank: i32,
    pub tb_score: Value,
    pub pv: Vec<Move>,
    pub previous_pv: Vec<Move>,
}

/// `meanSquaredScore`'s start, `-VALUE_INFINITE * VALUE_INFINITE`.
pub const MEAN_SQUARED_NONE: Value = -VALUE_INFINITE * VALUE_INFINITE;

impl RootMove {
    pub fn new(m: Move) -> Self {
        // Room for the longest variation, so the root never reallocates.
        let mut pv = Vec::with_capacity(MAX_PLY as usize + 2);
        pv.push(m);
        let mut previous_pv = Vec::with_capacity(MAX_PLY as usize + 2);
        previous_pv.push(m);
        Self {
            effort: 0,
            score: -VALUE_INFINITE,
            previous_score: -VALUE_INFINITE,
            average_score: -VALUE_INFINITE,
            mean_squared_score: MEAN_SQUARED_NONE,
            uci_score: -VALUE_INFINITE,
            inexact_lower: false,
            inexact_upper: false,
            previous_score_exact: false,
            sel_depth: 0,
            tb_rank: 0,
            tb_score: VALUE_NONE,
            pv,
            previous_pv,
        }
    }

    pub fn is_inexact(&self) -> bool {
        self.inexact_lower || self.inexact_upper
    }

    pub fn is_exact_loss(&self) -> bool {
        self.score != -VALUE_INFINITE && super::types::is_loss(self.score) && !self.is_inexact()
    }

    pub fn unset_inexact(&mut self) {
        self.inexact_lower = false;
        self.inexact_upper = false;
    }

    /// Stockfish's `operator<`: the better move sorts first, by score, then
    /// by the previous iteration's score.
    pub fn sorts_before(&self, other: &Self) -> bool {
        if other.score != self.score {
            other.score < self.score
        } else {
            other.previous_score < self.previous_score
        }
    }
}

/// Stable sort of root moves, best first: equal moves keep their order.
pub fn stable_sort_root_moves(moves: &mut [RootMove]) {
    // `sort_by` is stable; an ordering derived from `sorts_before` both ways
    // is the strict weak order Stockfish's `std::stable_sort` uses.
    moves.sort_by(|a, b| {
        if a.sorts_before(b) {
            std::cmp::Ordering::Less
        } else if b.sorts_before(a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
}

/// The signals every thread of one search reads: whether to stop, and
/// whether the main thread wants the next iteration one ply deeper.
#[derive(Debug)]
pub struct Signals {
    pub stop: AtomicBool,
    pub increase_depth: AtomicBool,
}

impl Default for Signals {
    fn default() -> Self {
        Self {
            stop: AtomicBool::new(false),
            increase_depth: AtomicBool::new(true),
        }
    }
}

/// The main thread's state: the clock and what one search tells the next.
pub struct SearchManager {
    pub tm: TimeManagement,
    pub time_options: TimeOptions,
    pub original_time_adjust: f64,
    pub calls_cnt: i32,
    pub ponder: AtomicBool,
    pub iter_value: [Value; 4],
    pub previous_time_reduction: f64,
    pub best_previous_score: Value,
    pub best_previous_average_score: Value,
    pub stop_on_ponderhit: bool,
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
        }
    }
}

impl SearchManager {
    /// The state a new game starts from (`ThreadPool::clear`).
    pub fn clear(&mut self) {
        self.calls_cnt = 0;
        self.best_previous_score = VALUE_INFINITE;
        self.best_previous_average_score = VALUE_INFINITE;
        self.previous_time_reduction = 0.85;
        self.original_time_adjust = -1.0;
        self.tm.clear();
    }
}

/// Tablebase settings of one search. Without tables every field is zero
/// and the search never probes.
#[derive(Copy, Clone, Debug, Default)]
pub struct TbConfig {
    pub cardinality: i32,
    pub root_in_tb: bool,
    pub use_rule50: bool,
    pub probe_depth: Depth,
}

/// One search thread's own state. The tables the threads share, the
/// transposition table and the signals come in by reference for each
/// search (`super::search::Search`).
pub struct Worker {
    pub main_history: Box<ButterflyHistory>,
    pub low_ply_history: Box<LowPlyHistory>,
    pub capture_history: Box<CapturePieceToHistory>,
    pub continuation_correction_history: Box<ContinuationCorrectionHistory>,
    pub tt_move_history: TTMoveHistory,

    pub limits: LimitsType,
    pub pv_idx: usize,
    pub pv_last: usize,
    pub nodes: AtomicU64,
    pub tb_hits: AtomicU64,
    pub best_move_changes: AtomicU64,
    pub sel_depth: i32,
    pub nmp_min_ply: i32,
    pub root_moves: Vec<RootMove>,
    pub root_depth: Depth,
    pub seek_mate: bool,
    pub last_iteration_idx_pv: PVMoves,
    pub thread_idx: usize,
    pub numa_thread_idx: usize,
    pub numa_total: usize,
    /// The main thread's manager; helpers have none.
    pub manager: Option<Box<SearchManager>>,
    pub tb_config: TbConfig,

    /// `MultiPV`, the lines searched.
    pub multi_pv: usize,
    /// `HceScale`: the evaluation's multiplier, in 1024ths.
    pub hce_scale: i32,
    pub evaluator: Evaluator,
    /// The late-move reduction of a depth or move count, in 1/1024 plies
    /// before scaling: `2872 / 128 * ln(i)`, truncated.
    pub reductions: [i32; MAX_MOVES],
    /// The variation buffers, one per ply: a node at ply `i` writes its
    /// variation into `pvs[i]` and keeps its children's in `pvs[i + 1]`.
    pub pvs: Box<[PVMoves]>,
    /// The search trace's destination, on the main thread only.
    #[cfg(feature = "search-trace")]
    pub trace: Option<std::io::BufWriter<std::fs::File>>,
}

impl Worker {
    pub fn new(thread_idx: usize, numa_thread_idx: usize, numa_total: usize, main: bool) -> Self {
        let mut pvs = Vec::with_capacity(STACK_SIZE);
        pvs.resize_with(STACK_SIZE, PVMoves::default);
        Self {
            main_history: zeroed_table(),
            low_ply_history: zeroed_table(),
            capture_history: zeroed_table(),
            continuation_correction_history: zeroed_table(),
            tt_move_history: TTMoveHistory::new(0),
            limits: LimitsType::default(),
            pv_idx: 0,
            pv_last: 0,
            nodes: AtomicU64::new(0),
            tb_hits: AtomicU64::new(0),
            best_move_changes: AtomicU64::new(0),
            sel_depth: 0,
            nmp_min_ply: 0,
            root_moves: Vec::new(),
            root_depth: 0,
            seek_mate: false,
            last_iteration_idx_pv: PVMoves::default(),
            thread_idx,
            numa_thread_idx,
            numa_total,
            manager: main.then(|| Box::new(SearchManager::default())),
            tb_config: TbConfig::default(),
            multi_pv: 1,
            hce_scale: 1024,
            evaluator: Evaluator::default(),
            reductions: reductions_table(),
            pvs: pvs.into_boxed_slice(),
            #[cfg(feature = "search-trace")]
            trace: None,
        }
    }

    pub fn is_mainthread(&self) -> bool {
        self.thread_idx == 0
    }

    #[inline(always)]
    pub fn nodes(&self) -> u64 {
        self.nodes.load(Ordering::Relaxed)
    }

    /// Resets the histories, before a new game. Each thread fills its share
    /// of the shared tables; the first thread of the set fills the
    /// continuation history.
    pub fn clear(&mut self, shared: &SharedHistories) {
        for side in self.main_history.iter_mut() {
            for e in side.iter_mut() {
                e.set(P.main_history_fill());
            }
        }
        for a in self.capture_history.iter_mut() {
            for b in a.iter_mut() {
                for c in b.iter_mut() {
                    for e in c.iter_mut() {
                        e.set(P.capture_history_fill());
                    }
                }
            }
        }
        shared.correction_history.clear_range(
            P.correction_history_fill(),
            self.numa_thread_idx,
            self.numa_total,
        );
        shared.pawn_history.clear_range(
            P.pawn_history_fill(),
            self.numa_thread_idx,
            self.numa_total,
        );
        if self.numa_thread_idx == 0 {
            shared
                .continuation_history_block
                .fill(P.continuation_history_fill());
        }
        self.tt_move_history.set(P.tt_move_history_fill());
        for a in self.continuation_correction_history.iter_mut() {
            for b in a.iter_mut() {
                for c in b.iter_mut() {
                    for e in c.iter_mut() {
                        e.set(P.continuation_correction_history_fill());
                    }
                }
            }
        }
        self.evaluator.clear_pawn_table();
    }

    /// The decay of the main history and the near-root history's reset at
    /// the start of each search.
    pub fn age_histories(&mut self) {
        for row in self.low_ply_history.iter_mut() {
            for e in row.iter_mut() {
                e.set(P.low_ply_history_fill());
            }
        }
        for side in self.main_history.iter_mut() {
            for e in side.iter_mut().take(UINT_16_HISTORY_SIZE) {
                e.set(e.get() * P.main_history_decay() / 1024);
            }
        }
    }
}

/// The reduction table: `int(scale / 128.0 * ln(i))`. At the default scale
/// no entry lies within 1e-9 of an integer, so any correctly rounded
/// logarithm gives Stockfish's.
pub fn reductions_table() -> [i32; MAX_MOVES] {
    let mut table = [0; MAX_MOVES];
    for (i, r) in table.iter_mut().enumerate().skip(1) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_precision_loss,
            reason = "C++'s double-to-int conversion of a value below 125"
        )]
        {
            *r = (f64::from(P.lmr_table_scale()) / 128.0 * (i as f64).ln()) as i32;
        }
    }
    table
}

/// `VALUE_DRAW` varied by a unit either way by the node count, so repeated
/// lines are not all scored alike.
#[inline(always)]
pub fn value_draw(nodes: u64) -> Value {
    -1 + i32::from(nodes & 2 != 0) * 2
}
