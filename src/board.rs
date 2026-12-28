//! The board: where the men stand, what the rules remember, and what one
//! position's queries share.
//!
//! [`Board`] plays and takes back moves in place. Each ply has a state of its
//! own, written by the move that enters it and left behind by the move's
//! undoing, which therefore restores nothing. What a node's queries find
//! (the men that shield each king, the squares that give check, the enemy's
//! attacks) is found once, kept in that state and shared by the search, the
//! generator, the exchange test and the evaluation.

pub mod attacks;
pub(crate) mod bitboard;
mod cuckoo;
mod exchange;
mod generate;
pub(crate) mod geometry;
mod make;
mod material;
pub mod moves;
pub mod piece;
mod placement;
mod rules;
mod setup;
pub mod square;
mod state;
pub(crate) mod zobrist;

#[cfg(test)]
mod tests;

pub use attacks::ATTACKS;
pub use bitboard::Bitboard;
pub use exchange::EXCHANGE_VALUES;
pub use material::Material;
pub use moves::{FixedList, Move, MoveKind, MoveList, UciMove};
pub use piece::{CastlingRights, Color, Piece};
pub use placement::{MadeMove, Man, Placed, PlacementChange};
pub use rules::GameResult;
pub use setup::STARTING_FEN;
pub use square::{File, Rank, Square};
pub(crate) use state::STATES;
pub use state::{AttackedBy, Board, table_key};
