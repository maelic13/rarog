//! Moves, and the lists that hold them.

use std::{fmt, mem::MaybeUninit, slice};

use super::bitboard::Bitboard;
use super::piece::Piece;
use super::square::Square;
use crate::infra;

/// A move in 16 bits: the destination in bits 0 to 5, the origin in 6 to 11,
/// the promotion piece less a knight in 12 and 13, the kind in 14 and 15.
/// Castling is written as the king taking its own rook. The bits are also the
/// move's index in the search's histories.
#[derive(Copy, Clone, PartialEq, Eq, Default, Hash, Debug)]
pub struct Move(pub u16);

#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum MoveKind {
    /// Any move that only takes a man from one square to another.
    Normal = 0,
    Promotion = 1,
    EnPassant = 2,
    Castling = 3,
}

const PROMOTION: u16 = 1 << 14;
const EN_PASSANT: u16 = 2 << 14;
const CASTLING: u16 = 3 << 14;

impl Move {
    /// No move. Its squares coincide, so it is never legal.
    pub const NULL: Self = Self(0);

    #[inline(always)]
    pub const fn new(from: Square, to: Square) -> Self {
        Self((from.0 as u16) << 6 | to.0 as u16)
    }

    #[inline(always)]
    pub const fn promotion_to(from: Square, to: Square, piece: Piece) -> Self {
        Self(PROMOTION | (piece as u16 - Piece::Knight as u16) << 12 | Self::new(from, to).0)
    }

    #[inline(always)]
    pub const fn en_passant(from: Square, to: Square) -> Self {
        Self(EN_PASSANT | Self::new(from, to).0)
    }

    /// The king on `king` castles with the rook on `rook`.
    #[inline(always)]
    pub const fn castling(king: Square, rook: Square) -> Self {
        Self(CASTLING | Self::new(king, rook).0)
    }

    #[inline(always)]
    pub const fn from_sq(self) -> Square {
        Square((self.0 >> 6 & 63) as u8)
    }

    /// The destination; for castling, the square of the rook.
    #[inline(always)]
    pub const fn to_sq(self) -> Square {
        Square((self.0 & 63) as u8)
    }

    #[inline(always)]
    pub const fn kind(self) -> MoveKind {
        match self.0 >> 14 {
            0 => MoveKind::Normal,
            1 => MoveKind::Promotion,
            2 => MoveKind::EnPassant,
            _ => MoveKind::Castling,
        }
    }

    /// A normal move with nothing in the promotion bits, as every move the
    /// board makes has it.
    #[inline(always)]
    pub const fn is_normal(self) -> bool {
        self.0 < 1 << 12
    }

    #[inline(always)]
    pub const fn is_promotion(self) -> bool {
        self.0 >> 14 == PROMOTION >> 14
    }

    #[inline(always)]
    pub const fn is_en_passant(self) -> bool {
        self.0 >> 14 == EN_PASSANT >> 14
    }

    #[inline(always)]
    pub const fn is_castling(self) -> bool {
        self.0 >> 14 == CASTLING >> 14
    }

    /// The piece a promotion makes; meaningless for any other kind.
    #[inline(always)]
    pub const fn promotion_piece(self) -> Piece {
        match self.0 >> 12 & 3 {
            0 => Piece::Knight,
            1 => Piece::Bishop,
            2 => Piece::Rook,
            _ => Piece::Queen,
        }
    }

    #[inline(always)]
    pub fn promotion(self) -> Option<Piece> {
        self.is_promotion().then(|| self.promotion_piece())
    }

    /// Where castling takes the king and the rook.
    #[inline(always)]
    pub(super) const fn castled_squares(self) -> (Square, Square) {
        let (king, rook) = (self.from_sq().0, self.to_sq().0);
        if rook > king {
            (Square(king + 2), Square(king + 1))
        } else {
            (Square(king - 2), Square(king - 1))
        }
    }

    /// The square the moved man stands on afterwards.
    #[inline(always)]
    pub const fn landing_sq(self) -> Square {
        if self.is_castling() {
            self.castled_squares().0
        } else {
            self.to_sq()
        }
    }

    /// The move's place in a table over all 16 bits.
    #[inline(always)]
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    #[inline(always)]
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_null() {
            write!(f, "0000")
        } else {
            UciMove::from(*self).fmt(f)
        }
    }
}

/// A move as UCI text names it: the moved man's two squares and the piece a
/// promotion makes. Only [`Board::legal_uci_move`](super::Board::legal_uci_move)
/// turns one into a [`Move`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UciMove {
    from: Square,
    to: Square,
    promotion: Option<Piece>,
}

impl UciMove {
    pub fn parse(input: &str) -> Option<Self> {
        // UCI moves are ASCII. Check that before byte-indexing: a four-byte
        // UTF-8 token such as `aé1` has no valid [0..2] character boundary.
        if !input.is_ascii() || (input.len() != 4 && input.len() != 5) {
            return None;
        }
        let input = input.to_ascii_lowercase();
        let promotion = match input.as_bytes().get(4) {
            Some(&c) => Some(Piece::from_promotion_char(c as char)?),
            None => None,
        };
        Some(Self {
            from: Square::from_algebraic(&input[0..2])?,
            to: Square::from_algebraic(&input[2..4])?,
            promotion,
        })
    }

    /// Whether `mv` is the move this text names.
    #[inline(always)]
    pub fn names(self, mv: Move) -> bool {
        self == Self::from(mv)
    }
}

impl From<Move> for UciMove {
    fn from(mv: Move) -> Self {
        Self {
            from: mv.from_sq(),
            to: mv.landing_sq(),
            promotion: mv.promotion(),
        }
    }
}

impl fmt::Display for UciMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.from, self.to)?;
        match self.promotion {
            Some(piece) => write!(f, "{}", piece.promotion_char()),
            None => Ok(()),
        }
    }
}

// KEEP-UNSAFE (measured): a plain `[Move; 256]` with `Move::NULL` init
// (and the analogous scored lists) was tried on 2026-07-19 and cost −10% NPS
// on both the pext and magic builds: the per-node initialization of list
// memory is exactly what the `MaybeUninit` pattern avoids. The unsafe is
// confined to `as_slice`, whose invariant is local to this file: only the
// `..len` prefix is exposed and every element below `len` was written by
// `push`, `retain` or a [`MoveWriter`].
/// A list of at most `N` items on the stack, nothing written until pushed:
/// the move lists, the scored lists and a node's searched moves.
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

    /// Append what `make` makes of each item of `from`, which must fit.
    #[inline(always)]
    pub fn extend_from<U: Copy>(&mut self, from: &[U], mut make: impl FnMut(U) -> T) {
        let end = self.len + from.len();
        for (slot, &item) in self.items[self.len..end].iter_mut().zip(from) {
            slot.write(make(item));
        }
        self.len = end;
    }

    /// Reset the list to empty without touching any element: nothing below
    /// the new `len` is read, so a caller-owned list is reusable at no cost.
    #[inline(always)]
    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Keep only the first `len` items (all of them if there are fewer);
    /// like [`Self::clear`], it touches no element.
    #[inline(always)]
    pub fn truncate(&mut self, len: usize) {
        self.len = self.len.min(len);
    }

    /// Overwrite the item at `index`, which must be below `len`.
    #[inline(always)]
    pub fn set(&mut self, index: usize, item: T) {
        assert!(index < self.len, "FixedList::set past the end");
        self.items[index].write(item);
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
        // SAFETY: only the prefix below `len` is exposed and each element
        // below `len` was initialized by `push`, `extend_from`, `retain` or
        // a `MoveWriter`.
        unsafe { slice::from_raw_parts(self.items.as_ptr().cast::<T>(), self.len) }
    }

    #[inline(always)]
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        // SAFETY: as for `as_slice`; the borrow of the list is exclusive.
        unsafe { slice::from_raw_parts_mut(self.items.as_mut_ptr().cast::<T>(), self.len) }
    }

    /// Keep the items `keep` accepts, in their order, without allocating.
    pub fn retain(&mut self, mut keep: impl FnMut(T) -> bool) {
        let mut kept = 0;
        for read in 0..self.len {
            let item = self.as_slice()[read];
            if keep(item) {
                // `kept <= read`, so every slot below the new `len` holds an
                // item written by `push` or by this loop.
                self.items[kept].write(item);
                kept += 1;
            }
        }
        self.len = kept;
    }
}

impl<T: Copy, const N: usize> Clone for FixedList<T, N> {
    #[inline(always)]
    fn clone(&self) -> Self {
        let mut cloned = Self::new();
        for &item in self.as_slice() {
            cloned.push(item);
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

/// No position has more than 218 legal moves. A [`MoveWriter`] writes a few
/// slots past the moves it counts, so that maximum plus the overrun must fit.
const MOVE_LIST_CAPACITY: usize = 256;
const _: () = assert!(MOVE_LIST_CAPACITY.is_power_of_two());

/// The moves of one generation.
pub type MoveList = FixedList<Move, MOVE_LIST_CAPACITY>;

/// Where a generation's moves go: into a list, or only counted.
pub(super) trait MoveSink {
    /// The moves onto `targets`, lowest square first, each `encode`d from its
    /// destination. `STRIDE` is how many are written at a time.
    fn run<const STRIDE: usize>(&mut self, targets: Bitboard, encode: impl Fn(u16) -> u16);

    fn one(&mut self, mv: Move);
}

/// Appends moves to a list without asking, for each, whether another is
/// left: a run is written `STRIDE` at a time, and the slots past its last
/// move are overwritten by the next run or left behind by the length. The
/// question would be mispredicted about once a man.
pub(super) struct MoveWriter<'a> {
    list: &'a mut MoveList,
    len: usize,
}

impl<'a> MoveWriter<'a> {
    #[inline(always)]
    pub(super) fn append(list: &'a mut MoveList) -> Self {
        let len = list.len;
        Self { list, len }
    }

    /// Publishes what was written.
    #[inline(always)]
    pub(super) fn finish(self) {
        // Every slot below `len` was written: a run counts its targets and
        // writes at least that many slots from where the last one ended.
        assert!(self.len <= MOVE_LIST_CAPACITY, "a move list overflowed");
        self.list.len = self.len;
    }
}

impl MoveSink for MoveWriter<'_> {
    #[inline(always)]
    fn run<const STRIDE: usize>(&mut self, mut targets: Bitboard, encode: impl Fn(u16) -> u16) {
        let mut at = self.len;
        self.len += targets.count() as usize;
        loop {
            // One bounds check for the group.
            for slot in &mut self.list.items[at..at + STRIDE] {
                let to = infra::low_bit_index(targets.0);
                slot.write(Move(encode(to)));
                targets.0 &= targets.0.wrapping_sub(1);
            }
            at += STRIDE;
            if targets.is_empty() {
                break;
            }
        }
    }

    #[inline(always)]
    fn one(&mut self, mv: Move) {
        self.list.items[self.len & (MOVE_LIST_CAPACITY - 1)].write(mv);
        self.len += 1;
    }
}

/// Counts moves without writing any.
#[derive(Default)]
pub(super) struct MoveCounter(pub(super) usize);

impl MoveSink for MoveCounter {
    #[inline(always)]
    fn run<const STRIDE: usize>(&mut self, targets: Bitboard, _: impl Fn(u16) -> u16) {
        self.0 += targets.count() as usize;
    }

    #[inline(always)]
    fn one(&mut self, _: Move) {
        self.0 += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `as_slice` exposes `..len` as initialized, so `len` must never pass the
    /// last slot `push` wrote: the push after a full list panics
    /// instead (the debug assertion or, in release, the checked index).
    #[test]
    #[should_panic]
    fn a_push_past_the_last_slot_panics() {
        let mut list = MoveList::new();
        let mv = Move::new(Square::E2, Square::E4);
        for _ in 0..256 {
            list.push(mv);
        }
        assert_eq!(list.as_slice().len(), 256);
        list.push(mv);
    }

    /// A run writes whole strides; the list holds exactly its targets, and a
    /// writer that ran past the list publishes nothing.
    #[test]
    fn a_writer_publishes_exactly_what_it_counted() {
        for targets in [0, 1, 0b1011, 0x8000_0000_0000_0001, 0xFF00, u64::MAX >> 5] {
            let mut list = MoveList::new();
            list.push(Move(9999));
            let mut writer = MoveWriter::append(&mut list);
            writer.run::<4>(Bitboard(targets), |to| to);
            writer.run::<2>(Bitboard(targets), |to| to | 64);
            writer.finish();
            let squares: Vec<u16> = Bitboard(targets).map(|sq| u16::from(sq.0)).collect();
            let expected: Vec<Move> = [9999]
                .into_iter()
                .chain(squares.iter().copied())
                .chain(squares.iter().map(|to| to | 64))
                .map(Move)
                .collect();
            assert_eq!(list.as_slice(), expected);
            let mut counter = MoveCounter::default();
            counter.run::<4>(Bitboard(targets), |to| to);
            assert_eq!(counter.0, squares.len());
        }
        let mut list = MoveList::new();
        let overflow = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut writer = MoveWriter::append(&mut list);
            for _ in 0..5 {
                writer.run::<4>(Bitboard(u64::MAX), |to| to);
            }
            writer.finish();
        }));
        assert!(overflow.is_err());
        assert!(list.is_empty());
    }

    /// Every legal move survives the trip through its text form: printed,
    /// parsed or converted, the board gives it back.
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
            kinds.extend(legal.iter().map(|mv| mv.0 >> 12));
            for &mv in &legal {
                let text = UciMove::from(mv);
                assert_eq!(text.to_string(), mv.to_string(), "{fen}");
                assert_eq!(UciMove::parse(&mv.to_string()), Some(text), "{fen} {mv}");
                assert!(text.names(mv), "{fen} {mv}");
                assert_eq!(board.legal_uci_move(text), Some(mv), "{fen} {mv}");
            }
        }
        // Each kind, and each promotion piece, occurred.
        assert_eq!(
            kinds,
            std::collections::BTreeSet::from([0, 4, 5, 6, 7, 8, 12])
        );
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
