//! The search's scalar vocabulary: values, depths, bounds and the mate and
//! tablebase bands, with Stockfish's constants and helpers. The board's own
//! types (`Color`, `Piece`, `Square`, `Move`) come from `crate::board`.

use crate::board::Piece;

/// A search value. Values the search produces stay in
/// `(-VALUE_NONE, VALUE_NONE]`.
pub type Value = i32;

/// A search depth, in plies.
pub type Depth = i32;

pub const MAX_MOVES: usize = 256;
pub const MAX_PLY: i32 = 246;

// The sizes of Stockfish's index spaces, which the history tables keep: a
// piece is `colour * 8 + type` with the types numbered from 1 (pawn) to 6
// (king), so sixteen pieces and eight types.
pub const COLOR_NB: usize = 2;
pub const PIECE_TYPE_NB: usize = 8;
pub const PIECE_NB: usize = 16;
pub const SQUARE_NB: usize = 64;

/// What a stored value says about the true one. The two low bits are the
/// two one-sided bounds; an exact value is both.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bound {
    None = 0,
    Upper = 1,
    Lower = 2,
    Exact = 3,
}

impl Bound {
    /// The bound held in the two low bits of `bits`.
    #[inline(always)]
    pub const fn from_bits(bits: u8) -> Self {
        match bits & 0b11 {
            0 => Self::None,
            1 => Self::Upper,
            2 => Self::Lower,
            _ => Self::Exact,
        }
    }

    /// Whether this bound shares a bit with `other`: Stockfish's
    /// `bound & BOUND_LOWER` read as a truth value.
    #[inline(always)]
    pub const fn includes(self, other: Self) -> bool {
        (self as u8) & (other as u8) != 0
    }
}

pub const VALUE_ZERO: Value = 0;
pub const VALUE_DRAW: Value = 0;
pub const VALUE_NONE: Value = 32002;
pub const VALUE_INFINITE: Value = 32001;

pub const VALUE_MATE: Value = 32000;
pub const VALUE_MATE_IN_MAX_PLY: Value = VALUE_MATE - MAX_PLY;
pub const VALUE_MATED_IN_MAX_PLY: Value = -VALUE_MATE_IN_MAX_PLY;

pub const VALUE_TB: Value = VALUE_MATE_IN_MAX_PLY - 1;
pub const VALUE_TB_WIN_IN_MAX_PLY: Value = VALUE_TB - MAX_PLY;
pub const VALUE_TB_LOSS_IN_MAX_PLY: Value = -VALUE_TB_WIN_IN_MAX_PLY;

#[inline(always)]
pub const fn is_valid(value: Value) -> bool {
    value != VALUE_NONE
}

/// A tablebase win or a mate for the side to move.
#[inline(always)]
pub const fn is_win(value: Value) -> bool {
    debug_assert!(is_valid(value));
    value >= VALUE_TB_WIN_IN_MAX_PLY
}

/// A tablebase loss or a mate against the side to move.
#[inline(always)]
pub const fn is_loss(value: Value) -> bool {
    debug_assert!(is_valid(value));
    value <= VALUE_TB_LOSS_IN_MAX_PLY
}

#[inline(always)]
pub const fn is_decisive(value: Value) -> bool {
    is_win(value) || is_loss(value)
}

#[inline(always)]
pub const fn is_mate(value: Value) -> bool {
    debug_assert!(is_valid(value));
    value >= VALUE_MATE_IN_MAX_PLY
}

#[inline(always)]
pub const fn is_mated(value: Value) -> bool {
    debug_assert!(is_valid(value));
    value <= VALUE_MATED_IN_MAX_PLY
}

#[inline(always)]
pub const fn is_mate_or_mated(value: Value) -> bool {
    is_mate(value) || is_mated(value)
}

#[inline(always)]
pub const fn mate_in(ply: i32) -> Value {
    VALUE_MATE - ply
}

#[inline(always)]
pub const fn mated_in(ply: i32) -> Value {
    -VALUE_MATE + ply
}

// The material values identify the non-pawn material uniquely, a property
// the search's material keys rely on.
pub const PAWN_VALUE: Value = 208;
pub const KNIGHT_VALUE: Value = 781;
pub const BISHOP_VALUE: Value = 825;
pub const ROOK_VALUE: Value = 1276;
pub const QUEEN_VALUE: Value = 2538;

/// Stockfish's piece-indexed values (see [`PIECE_NB`]); kings are worth
/// nothing.
pub const PIECE_VALUE: [Value; PIECE_NB] = [
    VALUE_ZERO,
    PAWN_VALUE,
    KNIGHT_VALUE,
    BISHOP_VALUE,
    ROOK_VALUE,
    QUEEN_VALUE,
    VALUE_ZERO,
    VALUE_ZERO,
    VALUE_ZERO,
    PAWN_VALUE,
    KNIGHT_VALUE,
    BISHOP_VALUE,
    ROOK_VALUE,
    QUEEN_VALUE,
    VALUE_ZERO,
    VALUE_ZERO,
];

/// [`PIECE_VALUE`] for a piece of the board's type, whose colour does not
/// change it.
#[inline(always)]
pub const fn piece_value(piece: Piece) -> Value {
    PIECE_VALUE[piece as usize + 1]
}

// The depth stored with a transposition entry. A regular search stores its
// depth; quiescence stores `DEPTH_QS`, below every regular depth; an entry
// written without any search stores `DEPTH_UNSEARCHED`, below that. The table
// keeps depths offset by `DEPTH_NONE`, so a stored zero marks an empty slot.
pub const DEPTH_QS: Depth = 0;
pub const DEPTH_UNSEARCHED: Depth = -2;
pub const DEPTH_NONE: Depth = -3;

/// A mate or tablebase value moved from "plies from the root" to "plies from
/// this node", as the transposition table stores it. Other values are
/// unchanged.
#[inline(always)]
pub const fn value_to_tt(v: Value, ply: i32) -> Value {
    if is_win(v) {
        v + ply
    } else if is_loss(v) {
        v - ply
    } else {
        v
    }
}

/// The inverse of [`value_to_tt`]. A mate or tablebase value further away
/// than the fifty-move counter `r50c` leaves room for may be false, through
/// the rule or through a path that reached the entry, so it reads back as the
/// largest value that is not one.
#[inline(always)]
pub const fn value_from_tt(v: Value, ply: i32, r50c: i32) -> Value {
    if !is_valid(v) {
        return VALUE_NONE;
    }

    if is_win(v) {
        if is_mate(v) && VALUE_MATE - v > 100 - r50c {
            return VALUE_TB_WIN_IN_MAX_PLY - 1;
        }
        if VALUE_TB - v > 100 - r50c {
            return VALUE_TB_WIN_IN_MAX_PLY - 1;
        }
        return v - ply;
    }

    if is_loss(v) {
        if is_mated(v) && VALUE_MATE + v > 100 - r50c {
            return VALUE_TB_LOSS_IN_MAX_PLY + 1;
        }
        if VALUE_TB + v > 100 - r50c {
            return VALUE_TB_LOSS_IN_MAX_PLY + 1;
        }
        return v + ply;
    }

    v
}

#[cfg(test)]
mod tests;
