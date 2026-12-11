//! Compact 16-bit move encoding and fixed-capacity move lists.
//!
//! Layout:
//! - bits  0..6:  `from` square (0..=63)
//! - bits  6..12: `to` square (0..=63)
//! - bits 12..14: promotion piece (0=Knight, 1=Bishop, 2=Rook, 3=Queen)
//! - bits 14..16: `MoveKind` (0=Normal, 1=Promotion, 2=EnPassant, 3=Castling)
//!
//! Normal moves carry no capture or double-push flag, so emitting a move in
//! move generation needs no occupancy test.

use std::{fmt, mem::MaybeUninit, slice};

use super::piece::Piece;
use super::square::Square;

/// Special move category in bits 14..16 of [`Move`].
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
#[repr(u16)]
pub enum MoveKind {
    Normal = 0,
    Promotion = 1,
    EnPassant = 2,
    Castling = 3,
}

#[derive(Copy, Clone, PartialEq, Eq, Default, Hash, Debug)]
pub struct Move(pub u16);

pub(super) const KIND_SHIFT: u16 = 14;
pub(super) const KIND_PROMOTION: u16 = 1 << KIND_SHIFT;
pub(super) const KIND_EN_PASSANT: u16 = 2 << KIND_SHIFT;
pub(super) const KIND_CASTLING: u16 = 3 << KIND_SHIFT;

pub(super) const PROMO_KNIGHT_BITS: u16 = KIND_PROMOTION;
pub(super) const PROMO_BISHOP_BITS: u16 = KIND_PROMOTION | (1 << 12);
pub(super) const PROMO_ROOK_BITS: u16 = KIND_PROMOTION | (2 << 12);
pub(super) const PROMO_QUEEN_BITS: u16 = KIND_PROMOTION | (3 << 12);

impl Move {
    pub const NULL: Self = Self(0);

    #[inline(always)]
    pub const fn normal(from: Square, to: Square) -> Self {
        Self((from.0 as u16) | ((to.0 as u16) << 6))
    }

    #[inline(always)]
    pub const fn make_promotion(from: Square, to: Square, piece: Piece) -> Self {
        let promo_bits = match piece {
            Piece::Knight => PROMO_KNIGHT_BITS,
            Piece::Bishop => PROMO_BISHOP_BITS,
            Piece::Rook => PROMO_ROOK_BITS,
            _ => PROMO_QUEEN_BITS,
        };
        Self((from.0 as u16) | ((to.0 as u16) << 6) | promo_bits)
    }

    #[inline(always)]
    pub const fn promotion_raw(from: Square, to: Square, promo_bits: u16) -> Self {
        Self((from.0 as u16) | ((to.0 as u16) << 6) | promo_bits)
    }

    #[inline(always)]
    pub const fn en_passant(from: Square, to: Square) -> Self {
        Self((from.0 as u16) | ((to.0 as u16) << 6) | KIND_EN_PASSANT)
    }

    #[inline(always)]
    pub const fn castling(from: Square, to: Square) -> Self {
        Self((from.0 as u16) | ((to.0 as u16) << 6) | KIND_CASTLING)
    }

    #[inline(always)]
    pub const fn from_sq(self) -> Square {
        Square((self.0 & 0x3F) as u8)
    }

    #[inline(always)]
    pub const fn to_sq(self) -> Square {
        Square(((self.0 >> 6) & 0x3F) as u8)
    }

    #[inline(always)]
    pub const fn kind(self) -> MoveKind {
        match self.0 >> KIND_SHIFT {
            0 => MoveKind::Normal,
            1 => MoveKind::Promotion,
            2 => MoveKind::EnPassant,
            _ => MoveKind::Castling,
        }
    }

    #[inline(always)]
    pub const fn is_normal(self) -> bool {
        self.0 < KIND_PROMOTION
    }

    #[inline(always)]
    pub const fn is_promo(self) -> bool {
        (self.0 & 0xC000) == KIND_PROMOTION
    }

    #[inline(always)]
    pub const fn is_en_passant(self) -> bool {
        (self.0 & 0xC000) == KIND_EN_PASSANT
    }

    #[inline(always)]
    pub const fn is_castling(self) -> bool {
        (self.0 & 0xC000) == KIND_CASTLING
    }

    #[inline(always)]
    pub const fn is_castle_kingside(self) -> bool {
        self.is_castling() && self.to_sq().0 > self.from_sq().0
    }

    /// Promotion piece (only meaningful when `is_promo()` is true).
    #[inline(always)]
    pub const fn promo_piece(self) -> Piece {
        match (self.0 >> 12) & 3 {
            0 => Piece::Knight,
            1 => Piece::Bishop,
            2 => Piece::Rook,
            _ => Piece::Queen,
        }
    }

    #[inline(always)]
    pub const fn promotion_opt(self) -> Option<Piece> {
        if self.is_promo() {
            Some(self.promo_piece())
        } else {
            None
        }
    }

    #[inline(always)]
    pub(crate) const fn promotion(self) -> Option<Piece> {
        self.promotion_opt()
    }

    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }

    /// True if `self` is non-null and its origin/destination differ (excludes
    /// sentinel encodings while keeping normal, promotion, EP, and castling).
    #[inline(always)]
    pub const fn is_well_formed(self) -> bool {
        if self.from_sq().0 == self.to_sq().0 {
            return false;
        }
        // Only Promotion uses bits 12..14; Normal/EnPassant/Castling must have them 0.
        self.is_promo() || (self.0 & 0x3000) == 0
    }

    #[inline(always)]
    pub const fn same_uci_move(self, other: Move) -> bool {
        self.from_sq().0 == other.from_sq().0
            && self.to_sq().0 == other.to_sq().0
            && self.is_promo() == other.is_promo()
            && (!self.is_promo() || ((self.0 ^ other.0) & 0x3000) == 0)
    }

    #[cfg(test)]
    pub(crate) fn from_uci(input: &str) -> Option<Move> {
        UciMove::parse(input).map(|mv| mv.0)
    }
}

/// A list of at most `N` items on the stack, nothing written until pushed.
// KEEP-UNSAFE (measured): avoiding zero-initialization of 512-byte move lists
// saves ~10% NPS; only `..len` is exposed and every slot below `len` is written.
pub struct FixedList<T: Copy, const N: usize> {
    items: [MaybeUninit<T>; N],
    len: usize,
}

impl<T: Copy, const N: usize> FixedList<T, N> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            items: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    #[inline(always)]
    pub fn push(&mut self, item: T) {
        debug_assert!(self.len < N);
        self.items[self.len].write(item);
        self.len += 1;
    }

    #[inline(always)]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[inline(always)]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline(always)]
    pub fn iter(&self) -> slice::Iter<'_, T> {
        self.as_slice().iter()
    }

    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: only the prefix below `len` is exposed and every element
        // below `len` was initialized by `push`, `retain`, or `MoveWriter`.
        unsafe { slice::from_raw_parts(self.items.as_ptr().cast::<T>(), self.len) }
    }

    #[inline(always)]
    pub(crate) fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: only the initialized prefix below `len` is exposed.
        unsafe { slice::from_raw_parts_mut(self.items.as_mut_ptr().cast::<T>(), self.len) }
    }

    pub fn retain(&mut self, mut keep: impl FnMut(T) -> bool) {
        let mut kept = 0;
        for read in 0..self.len {
            let item = self.as_slice()[read];
            if keep(item) {
                self.items[kept].write(item);
                kept += 1;
            }
        }
        self.len = kept;
    }

    #[inline(always)]
    pub(super) fn as_uninit_mut_ptr(&mut self) -> *mut T {
        self.items.as_mut_ptr().cast::<T>()
    }

    /// Update length after direct pointer writes into `0..new_len`.
    ///
    /// # Safety
    /// Caller must have initialized `0..new_len` and ensured `new_len <= N`.
    #[inline(always)]
    pub(super) unsafe fn set_len(&mut self, new_len: usize) {
        debug_assert!(new_len <= N);
        self.len = new_len;
    }
}

impl<T: Copy, const N: usize> Clone for FixedList<T, N> {
    #[inline(always)]
    fn clone(&self) -> Self {
        let mut cloned = Self::new();
        let len = self.len;
        // SAFETY: `self.items[..len]` is initialized and `len <= N`.
        unsafe {
            core::ptr::copy_nonoverlapping(
                self.items.as_ptr().cast::<T>(),
                cloned.items.as_mut_ptr().cast::<T>(),
                len,
            );
            cloned.set_len(len);
        }
        cloned
    }
}

impl<T: Copy, const N: usize> Default for FixedList<T, N> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, T: Copy, const N: usize> IntoIterator for &'a FixedList<T, N> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// The moves of one generation, at most 256 (max legal chess moves = 218).
pub type MoveList = FixedList<Move, 256>;

/// Pointer-advancing writer into a [`MoveList`] for tight move-generation loops.
/// Avoids reloading/storing `list.len` and checking bounds on every move.
pub(super) struct MoveWriter<'a> {
    list: &'a mut MoveList,
    start: *mut Move,
    cur: *mut Move,
    #[cfg(debug_assertions)]
    end: *mut Move,
}

impl<'a> MoveWriter<'a> {
    #[inline(always)]
    pub(super) fn new(list: &'a mut MoveList) -> Self {
        let start = list.as_uninit_mut_ptr();
        Self {
            list,
            start,
            cur: start,
            #[cfg(debug_assertions)]
            // SAFETY: `MoveList` has capacity 256.
            end: unsafe { start.add(256) },
        }
    }

    #[inline(always)]
    pub(super) fn push(&mut self, mv: Move) {
        #[cfg(debug_assertions)]
        debug_assert!(
            self.cur < self.end,
            "MoveWriter overflowed 256-move capacity"
        );
        // SAFETY: Legal chess positions have at most 218 moves (< 256), and
        // `cur` advances sequentially within `list.items`.
        unsafe {
            self.cur.write(mv);
            self.cur = self.cur.add(1);
        }
    }

    #[inline(always)]
    pub(super) fn finish(self) {
        // SAFETY: `cur >= start` and both point into `self.list.items`; every
        // slot in `start..cur` was initialized by `push`.
        let count = unsafe { self.cur.offset_from(self.start) };
        debug_assert!((0..=256).contains(&count));
        #[expect(
            clippy::cast_sign_loss,
            reason = "`cur >= start` is maintained monotonically by `push`"
        )]
        let len = count as usize;
        // SAFETY: `0..len` was written sequentially by `push` and `len <= 256`.
        unsafe {
            self.list.set_len(len);
        }
    }
}

/// A move as UCI text names it: origin, destination, and optional promotion,
/// without castling or en-passant kind bits.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UciMove(pub(in crate::board) Move);

impl UciMove {
    pub fn parse(input: &str) -> Option<UciMove> {
        if !input.is_ascii() || (input.len() != 4 && input.len() != 5) {
            return None;
        }
        let input = input.to_ascii_lowercase();
        let from = Square::from_algebraic(&input[0..2])?;
        let to = Square::from_algebraic(&input[2..4])?;
        let mv = if input.len() == 5 {
            let piece = Piece::from_promo_char(input.as_bytes()[4] as char)?;
            Move::make_promotion(from, to, piece)
        } else {
            Move::normal(from, to)
        };
        Some(UciMove(mv))
    }

    #[inline(always)]
    pub fn names(self, mv: Move) -> bool {
        self.0.same_uci_move(mv)
    }
}

impl From<Move> for UciMove {
    #[inline(always)]
    fn from(mv: Move) -> Self {
        let stripped = if mv.is_promo() {
            mv
        } else {
            Move::normal(mv.from_sq(), mv.to_sq())
        };
        UciMove(stripped)
    }
}

impl fmt::Display for UciMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_null() {
            return write!(f, "0000");
        }
        write!(f, "{}{}", self.from_sq(), self.to_sq())?;
        if self.is_promo() {
            write!(f, "{}", self.promo_piece().promo_char())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn a_push_past_the_last_slot_panics() {
        let mut list = MoveList::new();
        let mv = Move::from_uci("e2e4").expect("valid UCI move shape");
        for _ in 0..256 {
            list.push(mv);
        }
        assert_eq!(list.as_slice().len(), 256);
        list.push(mv);
    }

    #[test]
    fn a_legal_move_round_trips_through_uci_move() {
        let mut kinds = std::collections::BTreeSet::new();
        for fen in [
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3",
            "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1",
            "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N w - - 0 1",
        ] {
            let board = crate::board::Board::from_fen(fen).expect("valid FEN");
            let legal = board.generate_legal_movelist();
            kinds.extend(legal.iter().map(|mv| mv.kind() as u16));
            for &mv in &legal {
                let text = UciMove::from(mv);
                assert_eq!(text.to_string(), mv.to_string(), "{fen}");
                assert_eq!(UciMove::parse(&mv.to_string()), Some(text), "{fen} {mv}");
                assert!(text.names(mv), "{fen} {mv}");
                assert_eq!(board.legal_uci_move(text), Some(mv), "{fen} {mv}");
            }
        }
        assert_eq!(kinds, std::collections::BTreeSet::from([0, 1, 2, 3]));
    }

    #[test]
    fn retain_keeps_the_accepted_moves_in_order() {
        let mut list = MoveList::new();
        for raw in 1..=8 {
            list.push(Move(raw));
        }
        list.retain(|mv| mv.0 % 3 != 0);
        assert_eq!(list.as_slice(), [1, 2, 4, 5, 7, 8].map(Move).as_slice());
        list.retain(|mv| mv.0 > 4);
        assert_eq!(list.as_slice(), [5, 7, 8].map(Move).as_slice());
        list.retain(|_| false);
        assert!(list.is_empty());
    }
}
