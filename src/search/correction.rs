//! Static-evaluation correction: the tables, the corrected-eval formula that
//! reads them and the update that trains them.

use std::sync::atomic::{AtomicI16, Ordering};

use crate::board::{Board, Color};
use crate::infra;

use super::Searcher;
use super::history::{CONT_SIZE, apply_bonus, piece_to};

/// Key slots per side to move in a keyed correction table.
const KEY_SLOTS: usize = 65_536;
/// Fifty-move buckets: the clock below 16 plies shares bucket 0, then one
/// bucket per 8 plies up to bucket 15.
const RULE50_BUCKETS: usize = 16;
const KEYED_SIZE: usize = RULE50_BUCKETS * 2 * KEY_SLOTS;
/// Table units per evaluation unit: a correction is read as `sum / 64`.
const TABLE_SCALE: i64 = 64;

fn saturate(value: i64) -> i32 {
    i32::try_from(value).unwrap_or(if value < 0 { i32::MIN } else { i32::MAX })
}

fn zeroed<const N: usize>() -> Box<[i16; N]> {
    vec![0i16; N]
        .into_boxed_slice()
        .try_into()
        .unwrap_or_else(|_| unreachable!("length is N by construction"))
}

fn zeroed_shared<const N: usize>() -> Box<[AtomicI16; N]> {
    (0..N)
        .map(|_| AtomicI16::new(0))
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .try_into()
        .unwrap_or_else(|_| unreachable!("length is N by construction"))
}

/// Train one shared entry by the gravity formula. The load and the store
/// are separate, so an update racing another thread's may be lost; an entry
/// is one atomic 16-bit value, so it is never torn.
#[inline(always)]
fn train_shared(entry: &AtomicI16, bonus: i32, max: i32) {
    let mut value = entry.load(Ordering::Relaxed);
    apply_bonus(&mut value, bonus, max);
    entry.store(value, Ordering::Relaxed);
}

#[inline(always)]
fn rule50_bucket(board: &Board) -> usize {
    (usize::from(board.halfmove_clock()).saturating_sub(8) / 8).min(RULE50_BUCKETS - 1)
}

#[inline(always)]
fn keyed_index(bucket: usize, stm: Color, key: u64) -> usize {
    (bucket * 2 + stm as usize) * KEY_SLOTS + (infra::index(key) & (KEY_SLOTS - 1))
}

/// The keyed correction tables of one search, which every thread of that
/// search reads and trains: what one thread learns of the evaluation's
/// residual at a pawn or non-pawn structure, the others use. An entry is
/// read with a relaxed load and trained with a relaxed load and store.
pub(super) struct SharedCorrection {
    /// `[rule-50 bucket][side to move][pawn key]`.
    pawn: Box<[AtomicI16; KEYED_SIZE]>,
    /// `[colour][rule-50 bucket][side to move][that colour's non-pawn key]`.
    non_pawn: [Box<[AtomicI16; KEYED_SIZE]>; 2],
}

impl Default for SharedCorrection {
    fn default() -> Self {
        Self {
            pawn: zeroed_shared(),
            non_pawn: [zeroed_shared(), zeroed_shared()],
        }
    }
}

impl SharedCorrection {
    /// Forget everything, for a new game: once for the search, while no
    /// thread of it searches.
    pub(super) fn clear(&self) {
        for table in [&self.pawn, &self.non_pawn[0], &self.non_pawn[1]] {
            for entry in table.iter() {
                entry.store(0, Ordering::Relaxed);
            }
        }
    }
}

/// One thread's continuation correction, which stays its own: it is keyed
/// by the moves on that thread's line.
pub(super) struct CorrectionTables {
    /// `[context two or four plies back][previous move's coloured piece and
    /// destination]`, one table for both.
    continuation_2: Box<[i16; CONT_SIZE]>,
}

impl Default for CorrectionTables {
    fn default() -> Self {
        Self {
            continuation_2: zeroed(),
        }
    }
}

impl CorrectionTables {
    /// Forget everything, for a new game.
    pub(super) fn clear(&mut self) {
        self.continuation_2.fill(0);
    }
}

/// The slots one position reads and trains.
struct CorrectionSlots {
    pawn: usize,
    non_pawn: [usize; 2],
    /// `(context, slot)` at two and four plies back, when both moves exist.
    continuation: [Option<usize>; 2],
}

impl Searcher {
    /// The compact kernel's slots: its non-pawn keys include each side's king.
    fn compact_correction_slots(&self, board: &Board, ply: usize) -> CorrectionSlots {
        let non_pawn = [Color::White, Color::Black].map(|color| board.non_pawn_key(color));
        self.correction_slots_keyed(board, ply, non_pawn)
    }

    fn correction_slots_keyed(
        &self,
        board: &Board,
        ply: usize,
        non_pawn: [u64; 2],
    ) -> CorrectionSlots {
        let stm = board.side_to_move();
        let bucket = rule50_bucket(board);
        let previous = self.td.stack.back(ply, 1);
        let mut continuation = [None; 2];
        if !previous.mv.is_null() {
            let slot = piece_to(!stm, previous.piece, previous.mv.to_sq());
            for (index, back) in [2, 4].into_iter().enumerate() {
                continuation[index] = self.cont_context_back(ply, back).map(|ctx| ctx + slot);
            }
        }
        CorrectionSlots {
            pawn: keyed_index(bucket, stm, board.pawn_key()),
            non_pawn: non_pawn.map(|key| keyed_index(bucket, stm, key)),
            continuation,
        }
    }

    /// The compact kernel's correction for the position at `ply`: the plain
    /// sum of the pawn, both non-pawn and two continuation
    /// readings, over the table scale. Its non-pawn keys include the kings,
    /// its continuation readings, two and four plies back, share one table,
    /// and it reads no minor table.
    pub(super) fn compact_correction(&self, board: &Board, ply: usize) -> i32 {
        let slots = self.compact_correction_slots(board, ply);
        let keyed = &*self.shared.corr;
        let mut sum = i64::from(keyed.pawn[slots.pawn].load(Ordering::Relaxed))
            + i64::from(keyed.non_pawn[0][slots.non_pawn[0]].load(Ordering::Relaxed))
            + i64::from(keyed.non_pawn[1][slots.non_pawn[1]].load(Ordering::Relaxed));
        for slot in slots.continuation.into_iter().flatten() {
            sum += i64::from(self.td.corr.continuation_2[slot]);
        }
        saturate(sum / TABLE_SCALE)
    }

    /// Train the compact kernel's tables for the node at `ply` by `bonus`,
    /// already scaled and clamped: the pawn and both non-pawn tables, and
    /// the one continuation table at the contexts two and four plies back.
    pub(super) fn compact_train_correction(&mut self, board: &Board, ply: usize, bonus: i32) {
        // A pricing probe leaves the corrections as the measured search had them.
        #[cfg(feature = "pricing")]
        if self.td.pricing.probing {
            return;
        }
        let slots = self.compact_correction_slots(board, ply);
        let seeds = self.seeds();
        let (keyed_max, cont_max) = (seeds.corr_keyed_max, seeds.corr_cont_max);
        let keyed = &*self.shared.corr;
        train_shared(&keyed.pawn[slots.pawn], bonus, keyed_max);
        train_shared(&keyed.non_pawn[0][slots.non_pawn[0]], bonus, keyed_max);
        train_shared(&keyed.non_pawn[1][slots.non_pawn[1]], bonus, keyed_max);
        for slot in slots.continuation.into_iter().flatten() {
            apply_bonus(&mut self.td.corr.continuation_2[slot], bonus, cont_max);
            #[cfg(feature = "probes")]
            self.td
                .rates
                .record(super::compact::probes::Kind::Gravity, true);
        }
    }

    pub(super) fn raw_eval(&mut self, board: &Board) -> i32 {
        self.td.evaluator.evaluate(board)
    }
}

#[cfg(test)]
mod tests;
