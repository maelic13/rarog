//! The position as the search reads it: Rarog's board seen through
//! Stockfish's vocabulary.
//!
//! The search indexes its tables with Stockfish's pieces (`colour * 8 +
//! type`, types from 1) and Stockfish's move identities: a castling move is
//! the king taking its own rook, and a move's 16-bit index is Stockfish's
//! `raw()`. Rarog's `Move` keeps its own encoding (castling as the king's
//! destination, capture and double-push flags); the helpers here give the
//! donor's view of one, so every table index and every comparison the donor
//! makes on a move is made on the same identity.

use std::cell::Cell;

use crate::board::geometry::ray_through;
use crate::board::movegen::sf_order;
use crate::board::{Bitboard, Board, Color, Move, MoveList, Piece, Square};

use super::types::{MAX_PLY, PIECE_VALUE, Value};

/// A Stockfish piece: `colour * 8 + type`, types numbered from 1 (pawn) to
/// 6 (king); 0 is no piece.
pub type SfPiece = usize;
/// A Stockfish piece type, 1 (pawn) to 6 (king); 0 is no piece and, as an
/// argument to a set query, every type.
pub type SfPieceType = usize;

pub const NO_PIECE: SfPiece = 0;
pub const ALL_PIECES: SfPieceType = 0;
pub const PAWN: SfPieceType = 1;
pub const KNIGHT: SfPieceType = 2;
pub const BISHOP: SfPieceType = 3;
pub const ROOK: SfPieceType = 4;
pub const QUEEN: SfPieceType = 5;
pub const KING: SfPieceType = 6;

/// The type of a Stockfish piece.
#[inline(always)]
pub const fn type_of(pc: SfPiece) -> SfPieceType {
    pc & 7
}

/// The Stockfish piece of a board piece of `color`.
#[inline(always)]
pub const fn sf_piece(color: Color, piece: Piece) -> SfPiece {
    (color as usize) * 8 + piece as usize + 1
}

/// The board piece of a Stockfish piece type (1 to 6).
#[inline(always)]
pub const fn board_piece(pt: SfPieceType) -> Piece {
    match pt {
        PAWN => Piece::Pawn,
        KNIGHT => Piece::Knight,
        BISHOP => Piece::Bishop,
        ROOK => Piece::Rook,
        QUEEN => Piece::Queen,
        _ => Piece::King,
    }
}

/// A Stockfish move's kind, the two top bits of its `raw()`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MoveType {
    Normal = 0,
    Promotion = 1,
    EnPassant = 2,
    Castling = 3,
}

/// No move: the zero move, never legal (its squares coincide).
pub const MOVE_NONE: Move = Move::NULL;
/// The null move's marker on the stack: Stockfish's `Move::null()`, squares
/// b1 to b1 in either encoding, so never a legal move either.
pub const MOVE_NULL: Move = Move(65);

/// Stockfish's `Move::is_ok()`: neither no move nor the null move.
#[inline(always)]
pub const fn is_ok(m: Move) -> bool {
    m.0 != MOVE_NONE.0 && m.0 != MOVE_NULL.0
}

/// The move's kind as Stockfish encodes it.
#[inline(always)]
pub fn move_type(m: Move) -> MoveType {
    if m.is_castling() {
        MoveType::Castling
    } else if m.is_en_passant() {
        MoveType::EnPassant
    } else if m.is_promo() {
        MoveType::Promotion
    } else {
        MoveType::Normal
    }
}

/// Stockfish's `to_sq()`: the destination, except that castling names the
/// rook's square.
#[inline(always)]
pub fn sf_to(m: Move) -> Square {
    let to = m.to_sq();
    if m.is_castling() {
        let from = m.from_sq().0;
        // The king steps two files towards the rook on h (kingside) or a.
        if to.0 > from {
            Square(from + 3)
        } else {
            Square(from - 4)
        }
    } else {
        to
    }
}

/// Stockfish's `raw()`: `to | from << 6 | (promotion - knight) << 12 |
/// type << 14`, the index of the butterfly and low-ply histories.
#[inline(always)]
pub fn sf_raw(m: Move) -> usize {
    let to = sf_to(m).index();
    let from = m.from_sq().index();
    let kind = move_type(m);
    let promo = if kind == MoveType::Promotion {
        // Knight 0, bishop 1, rook 2, queen 3, as Rarog numbers them too.
        m.promo_piece() as usize - Piece::Knight as usize
    } else {
        0
    };
    to | (from << 6) | (promo << 12) | ((kind as usize) << 14)
}

/// Stockfish's `make_key`: one step of a linear congruential generator.
#[inline(always)]
const fn make_key(seed: u64) -> u64 {
    seed.wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407)
}

/// The table's key: `key`, varied by the fifty-move counter `r50` in steps of
/// eight plies from fourteen on.
#[inline(always)]
fn adjust_key50(key: u64, r50: u8) -> u64 {
    if r50 < 14 {
        key
    } else {
        key ^ (make_key(u64::from((r50 - 14) / 8)) << 1)
    }
}

/// The per-position sets Stockfish keeps in its state: the enemy attacks,
/// the check squares and both kings' blockers and pinners. Each is computed
/// the first time a node asks for it and kept until the node's position is
/// left by a move; a frame per ply, so a parent's sets survive its children.
#[derive(Clone, Default)]
struct NodeSets {
    /// Which of the sets below hold this position's values.
    filled: Cell<u8>,
    /// Enemy attacks by piece, then their union.
    threats: [Cell<Bitboard>; 7],
    check_squares: [Cell<Bitboard>; 6],
    blockers: [Cell<Bitboard>; 2],
    pinners: [Cell<Bitboard>; 2],
}

const THREATS: u8 = 1;
const CHECK_SQUARES: u8 = 2;
const PINS: u8 = 4;

/// The frames, used as a ring: a frame is reused only this many plies
/// deeper, and no line unmakes that far back (a search stays within
/// `MAX_PLY` plus a few plies of its root; the tablebase variation walk goes
/// deeper but unmakes only its last move or two).
const NODE_SETS: usize = 512;
const _: () = assert!(NODE_SETS.is_power_of_two() && NODE_SETS > MAX_PLY as usize + 16);

/// The search's position: a board with Stockfish's queries.
#[derive(Clone)]
pub struct Position {
    board: Board,
    /// One frame per ply from the root, as a ring; `ply` names the current one.
    sets: Box<[NodeSets]>,
    ply: usize,
}

impl Position {
    pub fn new(board: Board) -> Self {
        Self {
            board,
            sets: (0..NODE_SETS).map(|_| NodeSets::default()).collect(),
            ply: 0,
        }
    }

    #[inline(always)]
    fn sets(&self) -> &NodeSets {
        &self.sets[self.ply & (NODE_SETS - 1)]
    }

    /// Enters a new position: its frame starts empty.
    #[inline(always)]
    fn enter(&mut self) {
        self.ply += 1;
        self.sets[self.ply & (NODE_SETS - 1)].filled.set(0);
    }

    #[inline(always)]
    fn threat_sets(&self) -> &[Cell<Bitboard>; 7] {
        let sets = self.sets();
        if sets.filled.get() & THREATS == 0 {
            let threats = self.board.threats();
            for (cell, &bb) in sets.threats.iter().zip(threats.by_piece.iter()) {
                cell.set(bb);
            }
            sets.threats[6].set(threats.all);
            sets.filled.set(sets.filled.get() | THREATS);
        }
        &sets.threats
    }

    /// Both kings' blockers and pinners, `[white, black]` each.
    #[inline(always)]
    fn pins(&self) -> ([Bitboard; 2], [Bitboard; 2]) {
        let sets = self.sets();
        if sets.filled.get() & PINS == 0 {
            let (blockers, pinners) = self.board.donor_pins();
            for i in 0..2 {
                sets.blockers[i].set(blockers[i]);
                sets.pinners[i].set(pinners[i]);
            }
            sets.filled.set(sets.filled.get() | PINS);
        }
        (
            [sets.blockers[0].get(), sets.blockers[1].get()],
            [sets.pinners[0].get(), sets.pinners[1].get()],
        )
    }

    /// Our king's blockers.
    #[inline(always)]
    fn our_blockers(&self) -> Bitboard {
        self.pins().0[self.side_to_move() as usize]
    }

    #[inline(always)]
    pub fn board(&self) -> &Board {
        &self.board
    }

    #[inline(always)]
    pub fn side_to_move(&self) -> Color {
        self.board.side_to_move()
    }

    #[inline(always)]
    pub fn checkers(&self) -> Bitboard {
        self.board.checkers()
    }

    /// The piece on `sq`, `NO_PIECE` if it is empty.
    #[inline(always)]
    pub fn piece_on(&self, sq: Square) -> SfPiece {
        match self.board.piece_at(sq) {
            Some((color, piece)) => sf_piece(color, piece),
            None => NO_PIECE,
        }
    }

    /// The piece a move moves: the king for castling.
    #[inline(always)]
    pub fn moved_piece(&self, m: Move) -> SfPiece {
        self.piece_on(m.from_sq())
    }

    #[inline(always)]
    pub fn pieces(&self, color: Color, pt: SfPieceType) -> Bitboard {
        self.board.pieces(color, board_piece(pt))
    }

    /// Whether either side has a queen.
    #[inline(always)]
    pub fn has_queen(&self) -> bool {
        (self.pieces(Color::White, QUEEN) | self.pieces(Color::Black, QUEEN)).any()
    }

    #[inline(always)]
    pub fn occupied(&self) -> Bitboard {
        self.board.occupied()
    }

    /// The pawns of both sides.
    #[inline(always)]
    pub fn pawn_count(&self) -> i32 {
        crate::infra::to_i32(
            (self.pieces(Color::White, PAWN) | self.pieces(Color::Black, PAWN)).count(),
        )
    }

    /// Stockfish's `rule50_count()`.
    #[inline(always)]
    pub fn rule50_count(&self) -> i32 {
        i32::from(self.board.halfmove_clock())
    }

    /// The position's raw Zobrist key, which repetition compares.
    #[inline(always)]
    pub fn raw_key(&self) -> u64 {
        self.board.hash()
    }

    /// The key the transposition table is probed with: the raw key, varied
    /// by the fifty-move counter in steps of eight plies from fourteen on.
    #[inline(always)]
    pub fn key(&self) -> u64 {
        adjust_key50(self.raw_key(), self.board.halfmove_clock())
    }

    /// The table key the position will have after `m`: exact for a plain
    /// move or capture, a guess for the rest. A cache hint, nothing else.
    #[inline(always)]
    pub fn prefetch_key(&self, m: Move) -> u64 {
        let board = &self.board;
        let resets = board.capture(m) || board.moving_piece(m) == Piece::Pawn;
        let r50 = if resets {
            0
        } else {
            board.halfmove_clock().saturating_add(1)
        };
        adjust_key50(board.key_after_hint(m), r50)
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

    /// The value of `color`'s knights, bishops, rooks and queens, in
    /// Stockfish's piece values.
    #[inline(always)]
    pub fn non_pawn_material(&self, color: Color) -> Value {
        [KNIGHT, BISHOP, ROOK, QUEEN]
            .into_iter()
            .map(|pt| crate::infra::to_i32(self.pieces(color, pt).count()) * PIECE_VALUE[pt])
            .sum()
    }

    /// Whether the move takes a piece: an occupied destination, or en
    /// passant.
    #[inline(always)]
    pub fn capture(&self, m: Move) -> bool {
        match move_type(m) {
            MoveType::Normal | MoveType::Promotion => self.board.piece_at(m.to_sq()).is_some(),
            MoveType::EnPassant => true,
            MoveType::Castling => false,
        }
    }

    /// Whether the picker's capture stage generates the move: a capture or
    /// a queen promotion.
    #[inline(always)]
    pub fn capture_stage(&self, m: Move) -> bool {
        match move_type(m) {
            MoveType::Normal => self.board.piece_at(m.to_sq()).is_some(),
            MoveType::Promotion => {
                self.board.piece_at(m.to_sq()).is_some() || m.promo_piece() == Piece::Queen
            }
            MoveType::EnPassant => true,
            MoveType::Castling => false,
        }
    }

    /// The board, for the moves that change it.
    #[inline(always)]
    pub fn board_mut(&mut self) -> &mut Board {
        &mut self.board
    }
}

// The board's Stockfish services.
impl Position {
    /// Whether `m` checks. A normal move checks directly from a check
    /// square, or by uncovering a slider when it leaves the enemy king's
    /// line through a blocker, both read from the node's sets; castling, en
    /// passant and promotions go to the board's full test.
    #[inline(always)]
    pub fn gives_check(&self, m: Move) -> bool {
        if move_type(m) != MoveType::Normal {
            return self.board.gives_check(m);
        }
        let from = m.from_sq();
        let to = m.to_sq();
        let them = !self.side_to_move();
        let checks = self
            .check_squares(type_of(self.piece_on(from)))
            .contains(to)
            || (self.pins().0[them as usize].contains(from)
                && !ray_through(from, to).contains(self.board.king_sq(them)));
        debug_assert_eq!(checks, self.board.gives_check(m));
        checks
    }

    #[inline(always)]
    pub fn see_ge(&self, m: Move, threshold: Value) -> bool {
        self.board.donor_see_ge_lazy(m, threshold, || self.pins())
    }

    /// Whether `m` is a legal move here, by Stockfish's identity of a move.
    #[inline(always)]
    pub fn legal(&self, m: Move) -> bool {
        self.tt_move(m).is_some()
    }

    /// The legal move here with the identity of `m`, a move read from the
    /// transposition table, possibly another position's.
    #[inline(always)]
    pub fn tt_move(&self, m: Move) -> Option<Move> {
        self.board
            .legal_canonical_with(m, || self.threats_by(ALL_PIECES), || self.our_blockers())
    }

    /// The squares the side not to move attacks with pieces of type `pt`
    /// (`ALL_PIECES`: with any), our king removed from the occupancy.
    #[inline(always)]
    pub fn threats_by(&self, pt: SfPieceType) -> Bitboard {
        let threats = self.threat_sets();
        if pt == ALL_PIECES {
            threats[6].get()
        } else {
            threats[board_piece(pt) as usize].get()
        }
    }

    /// The squares from which a piece of type `pt` of the side to move
    /// would give check.
    #[inline(always)]
    pub fn check_squares(&self, pt: SfPieceType) -> Bitboard {
        let sets = self.sets();
        if sets.filled.get() & CHECK_SQUARES == 0 {
            let info = self.board.check_info();
            for (cell, piece) in sets.check_squares.iter().zip(Piece::ALL) {
                cell.set(info.direct_check_squares(piece));
            }
            sets.filled.set(sets.filled.get() | CHECK_SQUARES);
        }
        sets.check_squares[board_piece(pt) as usize].get()
    }

    /// The piece the last move took, `NO_PIECE` after a quiet or null move.
    #[inline(always)]
    pub fn captured_piece(&self) -> SfPiece {
        self.board.donor_captured_piece().index()
    }

    #[inline(always)]
    pub fn is_draw(&self, ply: i32) -> bool {
        self.board.is_draw(ply)
    }

    /// Material neither side can mate with, whatever the moves.
    #[inline(always)]
    pub fn is_dead_material(&self) -> bool {
        self.board.is_dead_material()
    }

    #[inline(always)]
    pub fn upcoming_repetition(&self, ply: i32) -> bool {
        self.board.donor_upcoming_repetition(ply)
    }

    #[inline(always)]
    pub fn rep_window(&self) -> i32 {
        self.board.rep_window()
    }

    #[inline(always)]
    pub fn do_move(&mut self, m: Move, gives_check: bool) {
        self.board.make_move_with_check(m, gives_check);
        self.enter();
    }

    #[inline(always)]
    pub fn undo_move(&mut self, m: Move) {
        self.board.unmake_move(m);
        self.ply -= 1;
    }

    #[inline(always)]
    pub fn do_null_move(&mut self) {
        self.board.do_null_move();
        self.enter();
    }

    #[inline(always)]
    pub fn undo_null_move(&mut self) {
        self.board.undo_null_move();
        self.ply -= 1;
    }

    /// Appends the legal captures and queen promotions.
    #[inline(always)]
    pub fn generate_captures(&self, moves: &mut MoveList) {
        sf_order::generate_captures(&self.board, moves);
    }

    /// Appends the legal moves the capture stage leaves.
    #[inline(always)]
    pub fn generate_quiets(&self, moves: &mut MoveList) {
        sf_order::generate_quiets(&self.board, moves);
    }

    /// Appends the legal moves out of check.
    #[inline(always)]
    pub fn generate_evasions(&self, moves: &mut MoveList) {
        sf_order::generate_evasions(&self.board, moves);
    }

    /// Appends every legal move.
    #[inline(always)]
    pub fn generate_all(&self, moves: &mut MoveList) {
        sf_order::generate_all(&self.board, moves);
    }
}

impl Position {
    /// Whether the side to move has a legal move.
    pub fn has_legal_move(&self) -> bool {
        let mut moves = MoveList::new();
        self.generate_all(&mut moves);
        !moves.is_empty()
    }
}
