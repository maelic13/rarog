//! The position as the search reads it: the board through the search's own
//! small vocabulary.
//!
//! The search's tables are indexed by a man's code and by a move's 16 bits,
//! which are the board's own ([`crate::board::Piece`], [`Move`]), so nothing
//! is translated here. Castling names the rook's square as its destination,
//! in the tables as on the board.

use crate::board::{
    AttackedBy, Bitboard, Board, Color, MadeMove, Move, MoveList, Piece, STATES, Square,
};

use super::types::{MAX_PLY, Value};

// A line takes back at most its own plies and a few more.
const _: () = assert!(STATES > MAX_PLY as usize + 16);

/// A man's code: `colour * 8 + type`; 0 is no man.
pub type ManCode = usize;
/// A type's number in that code, 1 (pawn) to 6 (king); 0 is none.
pub type TypeCode = usize;

pub const NO_MAN: ManCode = 0;
pub const PAWN: TypeCode = 1;
pub const KNIGHT: TypeCode = 2;
pub const BISHOP: TypeCode = 3;
pub const ROOK: TypeCode = 4;
pub const QUEEN: TypeCode = 5;
pub const KING: TypeCode = 6;

/// The type of a man.
#[inline(always)]
pub const fn type_of(man: ManCode) -> TypeCode {
    man & 7
}

/// No move: the zero move, never legal (its squares coincide).
pub const MOVE_NONE: Move = Move::NULL;
/// The null move's marker on the stack, b1 to b1, so never a legal move
/// either.
pub const MOVE_NULL: Move = Move(65);

/// Whether `m` is a move of the game: neither no move nor the null move.
#[inline(always)]
pub const fn is_ok(m: Move) -> bool {
    m.0 != MOVE_NONE.0 && m.0 != MOVE_NULL.0
}

/// The search's position.
#[derive(Clone)]
pub struct Position {
    board: Board,
}

impl Position {
    pub fn new(board: Board) -> Self {
        Self { board }
    }

    #[inline(always)]
    pub fn board(&self) -> &Board {
        &self.board
    }

    /// The board for a tablebase probe, which plays on it and takes every move
    /// back.
    #[inline(always)]
    pub(super) fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }

    #[inline(always)]
    pub fn side_to_move(&self) -> Color {
        self.board.side_to_move()
    }

    #[inline(always)]
    pub fn checkers(&self) -> Bitboard {
        self.board.checkers()
    }

    /// The man on `sq`, [`NO_MAN`] if it is empty.
    #[inline(always)]
    pub fn man_on(&self, sq: Square) -> ManCode {
        self.board.code_on(sq)
    }

    /// The man a move moves: the king for castling.
    #[inline(always)]
    pub fn moved_man(&self, m: Move) -> ManCode {
        self.man_on(m.from_sq())
    }

    /// The man the last move took, [`NO_MAN`] after a quiet or null move.
    #[inline(always)]
    pub fn captured_man(&self) -> ManCode {
        self.board.captured_code()
    }

    #[inline(always)]
    pub fn pawns(&self, color: Color) -> Bitboard {
        self.board.pieces(color, Piece::Pawn)
    }

    /// Whether either side has a queen.
    #[inline(always)]
    pub fn has_queen(&self) -> bool {
        self.board.pieces_of(Piece::Queen).any()
    }

    #[inline(always)]
    pub fn occupied(&self) -> Bitboard {
        self.board.occupied()
    }

    /// The pawns of both sides.
    #[inline(always)]
    pub fn pawn_count(&self) -> i32 {
        crate::infra::to_i32(self.board.pieces_of(Piece::Pawn).count())
    }

    /// Plies since the last capture or pawn move.
    #[inline(always)]
    pub fn rule50_count(&self) -> i32 {
        crate::infra::to_i32(self.board.halfmove_clock())
    }

    /// The key the transposition table is probed with, which varies with the
    /// fifty-move counter.
    #[inline(always)]
    pub fn key(&self) -> u64 {
        self.board.key()
    }

    /// The pawn structure's key, varied by the side to move.
    #[inline(always)]
    pub fn pawn_key(&self) -> u64 {
        self.board.pawn_key() ^ self.side_to_move() as u64
    }

    #[inline(always)]
    pub fn minor_piece_key(&self) -> u64 {
        self.board.minor_key() ^ self.side_to_move() as u64
    }

    #[inline(always)]
    pub fn non_pawn_key(&self, color: Color) -> u64 {
        self.board.non_pawn_key(color) ^ self.side_to_move() as u64
    }

    /// The value of both sides' knights, bishops, rooks and queens.
    #[inline(always)]
    pub fn non_pawn_material(&self) -> Value {
        self.board.material().piece_value()
    }

    /// Whether `color` has a knight, bishop, rook or queen.
    #[inline(always)]
    pub fn has_officer(&self, color: Color) -> bool {
        self.board.officers(color).any()
    }

    /// Whether the man on `sq` is `color`'s only one beside king and pawns.
    #[inline(always)]
    pub fn is_only_officer(&self, color: Color, sq: Square) -> bool {
        self.board.officers(color) == Bitboard::from(sq)
    }

    /// Whether the move takes a man: an occupied destination, or en passant.
    #[inline(always)]
    pub fn capture(&self, m: Move) -> bool {
        self.board.is_capture(m)
    }

    /// Whether the picker's capture stage generates the move: a capture or
    /// a queen promotion.
    #[inline(always)]
    pub fn capture_stage(&self, m: Move) -> bool {
        if m.is_normal() {
            self.man_on(m.to_sq()) != NO_MAN
        } else {
            self.capture(m) || (m.is_promotion() && m.promotion_piece() == Piece::Queen)
        }
    }

    /// Whether a legal move gives check.
    #[inline(always)]
    pub fn gives_check(&self, m: Move) -> bool {
        self.board.gives_check(m)
    }

    /// Whether the exchange `m` starts gains at least `threshold`.
    #[inline(always)]
    pub fn see_ge(&self, m: Move, threshold: Value) -> bool {
        self.board.see_ge(m, threshold)
    }

    /// Whether `m`, possibly another position's, is a legal move here.
    #[inline(always)]
    pub fn legal(&self, m: Move) -> bool {
        self.board.is_legal(m)
    }

    /// The squares the side not to move attacks with men up to a value, our
    /// king removed from the occupancy.
    #[inline(always)]
    pub fn attacked(&self, by: AttackedBy) -> Bitboard {
        self.board.attacked(by)
    }

    #[inline(always)]
    pub fn is_draw(&self, ply: i32) -> bool {
        self.board.is_draw(ply)
    }

    #[inline(always)]
    pub fn is_repetition(&self, ply: i32) -> bool {
        self.board.is_repetition(ply)
    }

    /// Material neither side can mate with, whatever the moves.
    #[inline(always)]
    pub fn is_dead_material(&self) -> bool {
        self.board.is_dead_material()
    }

    #[inline(always)]
    pub fn upcoming_repetition(&self, ply: i32) -> bool {
        self.board.upcoming_repetition(ply)
    }

    #[inline(always)]
    pub fn repetition_window(&self) -> usize {
        self.board.repetition_window()
    }

    /// Whether the side to move has a legal move.
    #[inline(always)]
    pub fn has_legal_move(&self) -> bool {
        self.board.has_legal_move()
    }

    /// Plays `m`; `on_key` is handed the new position's table key as early
    /// as it is known, and again if it then changes. Returns the men it moved
    /// and took.
    #[inline(always)]
    pub fn do_move(&mut self, m: Move, on_key: impl FnMut(u64)) -> MadeMove {
        self.board.make_move_with(m, on_key)
    }

    #[inline(always)]
    pub fn undo_move(&mut self, m: Move) {
        self.board.unmake_move(m);
    }

    #[inline(always)]
    pub fn do_null_move(&mut self) {
        self.board.make_null_move();
    }

    #[inline(always)]
    pub fn undo_null_move(&mut self) {
        self.board.unmake_null_move();
    }

    /// Appends the legal captures and queen promotions. Not in check.
    #[inline(always)]
    pub fn generate_captures(&self, moves: &mut MoveList) {
        self.board.generate_captures(moves);
    }

    /// Appends the legal moves the capture stage leaves. Not in check.
    #[inline(always)]
    pub fn generate_quiets(&self, moves: &mut MoveList) {
        self.board.generate_quiets(moves);
    }

    /// Appends the legal moves out of check.
    #[inline(always)]
    pub fn generate_evasions(&self, moves: &mut MoveList) {
        self.board.generate_evasions(moves);
    }

    /// Appends every legal move.
    #[inline(always)]
    pub fn generate_all(&self, moves: &mut MoveList) {
        self.board.generate_all(moves);
    }
}
