// `clippy::module_inception` allowed. `board::board` holds the `Board`
// type itself while the sibling modules hold its supporting concepts
// (bitboard, movegen, moves, piece, square, zobrist). Renaming it would churn
// every `use crate::board::board::…` path for a naming-style lint with no
// functional effect. The re-exports below mean callers write
// `crate::board::Board` regardless.
#![expect(
    clippy::module_inception,
    reason = "`board::board` holds the `Board` type, its siblings its parts"
)]

pub mod attacks;
pub(crate) mod bitboard;
pub mod board;
mod cuckoo;
pub(crate) mod geometry;
pub(crate) mod movegen;
pub mod moves;
pub mod piece;
pub mod square;
pub(crate) mod zobrist;

// Convenient re-exports of the most commonly used types.
pub use attacks::ATTACKS;
pub use bitboard::Bitboard;
pub(crate) use board::CheckInfo;
pub use board::{
    Board, CROSS_ENGINE_SEE_VALUES, DONOR_PIECE_VALUES, DonorMoveType, DonorPiece, DonorState,
    GameResult, PRODUCTION_SEE_VALUES, STARTING_FEN, SeeValues, Threats, adjust_key50, make_key,
};
pub use moves::{FixedList, Move, MoveList, UciMove};
pub use piece::{CastlingRights, Color, Piece};
pub use square::{File, Rank, Square};
