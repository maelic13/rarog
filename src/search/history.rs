//! The search's statistics tables: move-ordering histories, correction
//! histories and the tables threads share.
//!
//! Every table keeps Stockfish's dimensions and index spaces. A piece index
//! is Stockfish's (`colour * 8 + type`, types from 1), a move index is
//! Stockfish's 16-bit `from_to` space, and the caller maps a board move to
//! them; the tables only take `usize` indices.
//!
//! Entries a thread owns are plain `i16`. Entries threads share are relaxed
//! atomics, read and written without a lock: two threads may update one entry
//! at once and one update be lost, which costs a little ordering quality and
//! nothing else. A relaxed atomic compiles to the plain load and store, so the
//! race is the donor's and is still free of undefined behaviour.

use std::sync::atomic::{AtomicI16, Ordering};

use super::types::{COLOR_NB, PIECE_NB, PIECE_TYPE_NB, SQUARE_NB};

pub const PAWN_HISTORY_BASE_SIZE: usize = 8192;
pub const UINT_16_HISTORY_SIZE: usize = 1 << 16;
pub const CORRHIST_BASE_SIZE: usize = 2 * UINT_16_HISTORY_SIZE;
pub const CORRECTION_HISTORY_LIMIT: i32 = 1024;
pub const LOW_PLY_HISTORY_SIZE: usize = 5;

const _: () = assert!(PAWN_HISTORY_BASE_SIZE.is_power_of_two());
const _: () = assert!(CORRHIST_BASE_SIZE.is_power_of_two());

// Each table's bound: updates keep an entry within `[-D, D]`.
pub const BUTTERFLY_HISTORY_LIMIT: i32 = 7183;
pub const LOW_PLY_HISTORY_LIMIT: i32 = 7183;
pub const CAPTURE_HISTORY_LIMIT: i32 = 10692;
pub const PIECE_TO_HISTORY_LIMIT: i32 = 30000;
pub const PAWN_HISTORY_LIMIT: i32 = 8192;
pub const TT_MOVE_HISTORY_LIMIT: i32 = 8192;

/// The narrowing C++ applies when an `int` is stored in an `i16` entry. The
/// gravity update keeps every stored value within its limit, so it never
/// changes one.
#[inline(always)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "C++'s int-to-int16 conversion, exact for every value the tables hold"
)]
const fn to_entry(value: i32) -> i16 {
    value as i16
}

/// The gravity update: `bonus` clamped to `[-D, D]` moves the value toward
/// the bonus's side by a step that shrinks as the value nears the limit, so
/// the value never leaves `[-D, D]`. Integer division truncates, as in C++.
#[inline(always)]
const fn gravity<const D: i32>(value: i32, bonus: i32) -> i32 {
    let clamped = if bonus < -D {
        -D
    } else if bonus > D {
        D
    } else {
        bonus
    };
    value + clamped - value * clamped.abs() / D
}

/// The limit's bounds: within `i16`, and small enough that `value * bonus`
/// cannot overflow an `i32`.
const fn check_limit(d: i32) {
    assert!(d > 0 && d <= 32767 && d <= i32::MAX / d);
}

/// One statistic a thread owns, bounded by `D`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct StatsEntry<const D: i32>(i16);

impl<const D: i32> StatsEntry<D> {
    const LIMIT_IS_SOUND: () = check_limit(D);

    pub const fn new(value: i32) -> Self {
        Self(to_entry(value))
    }

    #[inline(always)]
    pub fn get(&self) -> i32 {
        i32::from(self.0)
    }

    #[inline(always)]
    pub fn set(&mut self, value: i32) {
        self.0 = to_entry(value);
    }

    /// Stockfish's `entry << bonus`.
    #[inline(always)]
    pub fn update(&mut self, bonus: i32) {
        let () = Self::LIMIT_IS_SOUND;
        let value = gravity::<D>(self.get(), bonus);
        debug_assert!(value.abs() <= D);
        self.set(value);
    }
}

/// One statistic threads share, bounded by `D`. The update loads and then
/// stores, as the donor's does: a concurrent update between the two is lost.
#[derive(Debug, Default)]
#[repr(transparent)]
pub struct AtomicStatsEntry<const D: i32>(AtomicI16);

impl<const D: i32> AtomicStatsEntry<D> {
    const LIMIT_IS_SOUND: () = check_limit(D);

    pub const fn new(value: i32) -> Self {
        Self(AtomicI16::new(to_entry(value)))
    }

    #[inline(always)]
    pub fn get(&self) -> i32 {
        i32::from(self.0.load(Ordering::Relaxed))
    }

    #[inline(always)]
    pub fn set(&self, value: i32) {
        self.0.store(to_entry(value), Ordering::Relaxed);
    }

    /// Stockfish's `entry << bonus`.
    #[inline(always)]
    pub fn update(&self, bonus: i32) {
        let () = Self::LIMIT_IS_SOUND;
        let value = gravity::<D>(self.get(), bonus);
        debug_assert!(value.abs() <= D);
        self.set(value);
    }
}

/// A table of thread-owned entries set to one value throughout.
pub trait Fill {
    fn fill(&mut self, value: i32);
}

impl<const D: i32> Fill for StatsEntry<D> {
    #[inline(always)]
    fn fill(&mut self, value: i32) {
        self.set(value);
    }
}

impl<T: Fill, const N: usize> Fill for [T; N] {
    fn fill(&mut self, value: i32) {
        for entry in self {
            entry.fill(value);
        }
    }
}

/// A table of shared entries set to one value throughout.
pub trait FillShared {
    fn fill(&self, value: i32);
}

impl<const D: i32> FillShared for AtomicStatsEntry<D> {
    #[inline(always)]
    fn fill(&self, value: i32) {
        self.set(value);
    }
}

impl<T: FillShared, const N: usize> FillShared for [T; N] {
    fn fill(&self, value: i32) {
        for entry in self {
            entry.fill(value);
        }
    }
}

/// A table's zero, built in place of a `Default` that arrays past 32
/// elements lack.
pub trait Zeroed: Sized {
    fn zeroed() -> Self;
}

impl<const D: i32> Zeroed for StatsEntry<D> {
    fn zeroed() -> Self {
        Self::new(0)
    }
}

impl<const D: i32> Zeroed for AtomicStatsEntry<D> {
    fn zeroed() -> Self {
        Self::new(0)
    }
}

impl<T: Zeroed, const N: usize> Zeroed for [T; N] {
    fn zeroed() -> Self {
        std::array::from_fn(|_| T::zeroed())
    }
}

/// `count` zeroed elements on the heap. Each element is built on the stack
/// and moved, so an element must stay small; the tables split themselves
/// into rows of at most 128 KB for this.
fn zeroed_slice<T: Zeroed>(count: usize) -> Box<[T]> {
    let mut elements = Vec::with_capacity(count);
    elements.resize_with(count, T::zeroed);
    elements.into_boxed_slice()
}

/// A zeroed table on the heap, never built whole on the stack: a table of
/// `N` rows of `T`, as [`zeroed_slice`] builds them.
pub fn zeroed_table<T: Zeroed, const N: usize>() -> Box<[T; N]> {
    match zeroed_slice::<T>(N).try_into() {
        Ok(table) => table,
        Err(_) => unreachable!("the slice was built with N elements"),
    }
}

/// How often quiet moves succeeded, by side to move and the move's
/// `from_to`: `[colour][from_to]`. Build with [`zeroed_table`].
pub type ButterflyHistory = [[StatsEntry<BUTTERFLY_HISTORY_LIMIT>; UINT_16_HISTORY_SIZE]; COLOR_NB];

/// The quiet history of the first plies, `[ply][from_to]` for
/// `ply < LOW_PLY_HISTORY_SIZE`. Build with [`zeroed_table`].
pub type LowPlyHistory =
    [[StatsEntry<LOW_PLY_HISTORY_LIMIT>; UINT_16_HISTORY_SIZE]; LOW_PLY_HISTORY_SIZE];

pub type CaptureHistoryEntry = StatsEntry<CAPTURE_HISTORY_LIMIT>;

/// Capture history, `[moved piece][to][to is threatened][captured type]`.
pub type CapturePieceToHistory = [[[[CaptureHistoryEntry; PIECE_TYPE_NB]; 2]; SQUARE_NB]; PIECE_NB];

/// A history addressed by a move's `[piece][to]`, shared between threads.
pub type PieceToHistory = [[AtomicStatsEntry<PIECE_TO_HISTORY_LIMIT>; SQUARE_NB]; PIECE_NB];

/// The history of a move given an earlier one: `[earlier piece][earlier
/// to]` selects the [`PieceToHistory`] of the moves that follow it.
pub type ContinuationHistory = [[PieceToHistory; SQUARE_NB]; PIECE_NB];

/// A pawn structure's history, `[piece][to]`, shared between threads.
pub type PawnHistoryEntry = [[AtomicStatsEntry<PAWN_HISTORY_LIMIT>; SQUARE_NB]; PIECE_NB];

/// Pawn-structure histories, as many per thread as
/// [`PAWN_HISTORY_BASE_SIZE`].
pub type PawnHistory = DynStats<PawnHistoryEntry, PAWN_HISTORY_BASE_SIZE>;

/// A correction history addressed by a move's `[piece][to]`, thread-owned.
pub type PieceToCorrectionHistory = [[StatsEntry<CORRECTION_HISTORY_LIMIT>; SQUARE_NB]; PIECE_NB];

/// The correction history of a move pair, `[earlier piece][earlier to]`
/// then `[piece][to]`, thread-owned. Build with [`zeroed_table`].
pub type ContinuationCorrectionHistory = [[PieceToCorrectionHistory; SQUARE_NB]; PIECE_NB];

/// Whether the previous move was a capture: the second continuation index.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum StatsType {
    NoCaptures = 0,
    Captures = 1,
}

/// The correction entries one position's keys select: the pawn structure's
/// (by whether a queen is on the board), the minor pieces' and each side's
/// non-pawn material's. One bundle serves every key; each key's lookup
/// reads its own field.
#[derive(Debug, Default)]
pub struct CorrectionBundle {
    pub pawn: [AtomicStatsEntry<CORRECTION_HISTORY_LIMIT>; 2],
    pub minor: AtomicStatsEntry<CORRECTION_HISTORY_LIMIT>,
    pub non_pawn_white: AtomicStatsEntry<CORRECTION_HISTORY_LIMIT>,
    pub non_pawn_black: AtomicStatsEntry<CORRECTION_HISTORY_LIMIT>,
}

impl FillShared for CorrectionBundle {
    fn fill(&self, value: i32) {
        self.pawn[0].set(value);
        self.pawn[1].set(value);
        self.minor.set(value);
        self.non_pawn_white.set(value);
        self.non_pawn_black.set(value);
    }
}

impl Zeroed for CorrectionBundle {
    fn zeroed() -> Self {
        Self::default()
    }
}

/// The correction bundles, as many per thread as [`CORRHIST_BASE_SIZE`].
pub type UnifiedCorrectionHistory = DynStats<CorrectionBundle, CORRHIST_BASE_SIZE>;

/// The move a transposition entry suggested: how often it was best.
pub type TTMoveHistory = StatsEntry<TT_MOVE_HISTORY_LIMIT>;

/// A shared table whose size grows with the threads: `MULTIPLIER` entries
/// per thread.
pub struct DynStats<T, const MULTIPLIER: usize> {
    data: Box<[T]>,
}

impl<T: Zeroed + FillShared, const MULTIPLIER: usize> DynStats<T, MULTIPLIER> {
    /// The table for `threads` threads, zeroed.
    pub fn new(threads: usize) -> Self {
        Self {
            data: zeroed_slice(threads * MULTIPLIER),
        }
    }

    /// Fills thread `thread_idx`'s share of the table with `value`; the
    /// `numa_total` threads together cover it, the last one to the end.
    pub fn clear_range(&self, value: i32, thread_idx: usize, numa_total: usize) {
        let size = self.data.len();
        let share =
            |thread: usize| crate::infra::index(thread as u64 * size as u64 / numa_total as u64);
        let start = share(thread_idx);
        debug_assert!(start < size);
        let end = if thread_idx + 1 == numa_total {
            size
        } else {
            share(thread_idx + 1)
        };
        for entry in &self.data[start..end] {
            entry.fill(value);
        }
    }
}

impl<T, const MULTIPLIER: usize> DynStats<T, MULTIPLIER> {
    pub fn get_size(&self) -> usize {
        self.data.len()
    }
}

impl<T, const MULTIPLIER: usize> std::ops::Index<usize> for DynStats<T, MULTIPLIER> {
    type Output = T;

    #[inline(always)]
    fn index(&self, index: usize) -> &T {
        &self.data[index]
    }
}

/// The continuation histories of both check states and both kinds of
/// earlier move: `[in check][capture]`, each a [`ContinuationHistory`].
/// Stored as rows of `[PieceToHistory; SQUARE_NB]` so that no row built on
/// the stack is large.
pub struct ContinuationHistoryBlock {
    rows: Box<[[PieceToHistory; SQUARE_NB]]>,
}

impl ContinuationHistoryBlock {
    pub fn new() -> Self {
        Self {
            rows: zeroed_slice(2 * 2 * PIECE_NB),
        }
    }

    /// `table[in_check][capture]`.
    #[inline(always)]
    pub fn table(&self, in_check: usize, capture: usize) -> &ContinuationHistory {
        let start = (in_check * 2 + capture) * PIECE_NB;
        match self.rows[start..start + PIECE_NB].try_into() {
            Ok(table) => table,
            Err(_) => unreachable!("the range has PIECE_NB rows"),
        }
    }

    /// Sets every entry of every table to `value`.
    pub fn fill(&self, value: i32) {
        for row in &self.rows {
            row.fill(value);
        }
    }
}

impl Default for ContinuationHistoryBlock {
    fn default() -> Self {
        Self::new()
    }
}

/// The histories all search threads share. Stockfish keeps one set per
/// NUMA node; Rarog keeps one for all threads, sized as Stockfish sizes the
/// set of a node that holds every thread.
pub struct SharedHistories {
    pub correction_history: UnifiedCorrectionHistory,
    pub continuation_history_block: ContinuationHistoryBlock,
    pub pawn_history: PawnHistory,
    size_minus1: usize,
    pawn_hist_size_minus1: usize,
}

impl SharedHistories {
    /// The tables for `thread_count` threads, which must be a power of two:
    /// the thread pool passes its thread count rounded up to one
    /// (`usize::next_power_of_two`, which gives 1 for 0 and 1 as Stockfish's
    /// `next_power_of_two` does).
    pub fn new(thread_count: usize) -> Self {
        assert!(thread_count.is_power_of_two());
        let correction_history = UnifiedCorrectionHistory::new(thread_count);
        let pawn_history = PawnHistory::new(thread_count);
        let size_minus1 = correction_history.get_size() - 1;
        let pawn_hist_size_minus1 = pawn_history.get_size() - 1;
        Self {
            correction_history,
            continuation_history_block: ContinuationHistoryBlock::new(),
            pawn_history,
            size_minus1,
            pawn_hist_size_minus1,
        }
    }

    /// `continuationHistory()[in_check][capture]`.
    #[inline(always)]
    pub fn continuation_history(&self, in_check: usize, capture: usize) -> &ContinuationHistory {
        self.continuation_history_block.table(in_check, capture)
    }

    pub fn get_size(&self) -> usize {
        self.size_minus1 + 1
    }

    /// The pawn structure's history. The key's lowest bit, the side to move,
    /// is dropped, so both sides share it.
    #[inline(always)]
    pub fn pawn_entry(&self, pawn_key: u64) -> &PawnHistoryEntry {
        &self.pawn_history[crate::infra::index(pawn_key >> 1) & self.pawn_hist_size_minus1]
    }

    #[inline(always)]
    pub fn pawn_correction_entry(&self, pawn_key: u64) -> &CorrectionBundle {
        &self.correction_history[crate::infra::index(pawn_key) & self.size_minus1]
    }

    #[inline(always)]
    pub fn minor_piece_correction_entry(&self, minor_piece_key: u64) -> &CorrectionBundle {
        &self.correction_history[crate::infra::index(minor_piece_key) & self.size_minus1]
    }

    /// One side's non-pawn correction entry: the caller passes that side's
    /// non-pawn key and reads the side's field of the bundle.
    #[inline(always)]
    pub fn nonpawn_correction_entry(&self, non_pawn_key: u64) -> &CorrectionBundle {
        &self.correction_history[crate::infra::index(non_pawn_key) & self.size_minus1]
    }
}

#[cfg(test)]
mod tests;
