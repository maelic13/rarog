//! What men are on the board, whatever their squares.

use super::exchange::EXCHANGE_VALUES;
use super::piece::{Color, Piece};

/// How many men of each kind are on the board and what the pieces are worth.
/// Only a capture, an en-passant capture or a promotion changes it, so the
/// board keeps it from move to move and nobody counts men again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Material {
    /// Four bits for each man's code (see [`Piece`]): a side has at most
    /// fifteen men beside its king.
    counts: u64,
    /// Both sides' knights, bishops, rooks and queens at their exchange
    /// values.
    piece_value: i32,
}

const PIECE_VALUES: [i32; 16] = {
    let mut values = EXCHANGE_VALUES;
    values[Piece::Pawn.type_code()] = 0;
    values[8 + Piece::Pawn.type_code()] = 0;
    values
};

impl Material {
    pub(super) const NONE: Self = Self {
        counts: 0,
        piece_value: 0,
    };

    /// With one more man of `code`.
    #[inline(always)]
    pub(super) fn with(self, code: usize) -> Self {
        debug_assert!(code != 0);
        Self {
            counts: self.counts + (1 << (4 * code)),
            piece_value: self.piece_value + PIECE_VALUES[code & 15],
        }
    }

    /// With one man of `code` less; nothing changes for code 0, an empty
    /// square's.
    #[inline(always)]
    pub(super) fn without(self, code: usize) -> Self {
        Self {
            counts: self.counts - (u64::from(code != 0) << (4 * code)),
            piece_value: self.piece_value - PIECE_VALUES[code & 15],
        }
    }

    /// The count of `men`.
    pub(crate) fn of(men: impl IntoIterator<Item = (Color, Piece)>) -> Self {
        men.into_iter()
            .fold(Self::NONE, |material, (color, piece)| {
                material.with(piece.code(color) as usize)
            })
    }

    /// A number every set of men has for its own.
    #[inline(always)]
    pub const fn key(self) -> u64 {
        self.counts
    }

    /// How many men of type `piece` `color` has.
    #[inline(always)]
    pub fn count(self, color: Color, piece: Piece) -> i32 {
        (self.counts >> (4 * piece.code(color)) & 15) as i32
    }

    /// Both sides' knights, bishops, rooks and queens at their exchange
    /// values.
    #[inline(always)]
    pub const fn piece_value(self) -> i32 {
        self.piece_value
    }
}
