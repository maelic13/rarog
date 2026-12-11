//! Board v2 representation: compact 6+2 bitboards, bit-encoded mailbox,
//! cached king squares, and a cache-line-split per-ply `State` stack with lazy
//! pin and check-info caches.
//!
//! `make_move` writes only the 64-byte hot prefix of the next `State` slot and
//! advances `sp`; `unmake_move` undoes physical piece placement and decrements
//! `sp` with zero state-field copy-back.

use std::cell::Cell;
use std::fmt;

use crate::eval::classical::PsqSum;
use crate::infra;

use super::attacks::{ATTACKS, knight_attacks_of, pawn_attacks_of};
use super::bitboard::Bitboard;
use super::cuckoo::CUCKOO;
use super::geometry::{KING_DISTANCE, between, ray_through};
use super::movegen::generate_legal_moves;
use super::moves::{Move, MoveKind, MoveList, UciMove};
use super::piece::{CastlingRights, Color, Piece};
use super::square::{Rank, Square};
use super::zobrist::ZOBRIST;

/// Material scale used by static exchange evaluation.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct SeeValues {
    values: [i32; 6],
}

impl SeeValues {
    pub const fn new(
        pawn: i32,
        knight: i32,
        bishop: i32,
        rook: i32,
        queen: i32,
        king: i32,
    ) -> Self {
        Self {
            values: [pawn, knight, bishop, rook, queen, king],
        }
    }

    pub const fn as_array(self) -> [i32; 6] {
        self.values
    }

    #[inline(always)]
    pub(super) const fn value(self, piece: Piece) -> i32 {
        self.values[piece as usize]
    }
}

/// The shipped SEE scale. Legal SEE always orders the king last regardless of
/// `values[King]`.
pub const PRODUCTION_SEE_VALUES: SeeValues = SeeValues::new(100, 320, 330, 500, 900, 20_000);

/// Frozen `cross-engine-board-v1`/`v3` comparison scale.
pub const CROSS_ENGINE_SEE_VALUES: SeeValues = SeeValues::new(100, 300, 300, 500, 900, 20_000);

/// What a threshold exchange test does with a non-capturing move.
#[derive(Clone, Copy)]
enum QuietSee {
    /// Answered by immediate gain (0, or promotion delta).
    Gain,
    /// Played through the exchange with the moved piece at risk.
    Exchange,
}

// -----------------------------------------------------------------------
// Mailbox piece encoding: White = 0..=5, Black = 8..=13, Empty = 15
// -----------------------------------------------------------------------

pub(super) const NO_PIECE: u8 = 15;
pub(super) const NO_EP: u8 = 64;

pub(super) const CACHE_BLOCKERS: u8 = 1;
pub(super) const CACHE_CHECK_INFO: u8 = 2;

const PIECE_FROM_LOW3: [Piece; 8] = [
    Piece::Pawn,
    Piece::Knight,
    Piece::Bishop,
    Piece::Rook,
    Piece::Queen,
    Piece::King,
    Piece::Pawn,
    Piece::Pawn,
];

#[inline(always)]
pub(super) const fn encode_piece(color: Color, piece: Piece) -> u8 {
    ((color as u8) << 3) | (piece as u8)
}

#[inline(always)]
pub(super) const fn piece_of_enc(enc: u8) -> Piece {
    PIECE_FROM_LOW3[(enc & 7) as usize]
}

#[inline(always)]
pub(super) const fn color_of_enc(enc: u8) -> Color {
    if (enc & 8) == 0 {
        Color::White
    } else {
        Color::Black
    }
}

/// True iff `enc` holds a piece belonging to `color` (non-empty and matching color).
#[inline(always)]
pub(super) const fn is_color_piece(enc: u8, color: Color) -> bool {
    (enc ^ ((color as u8) << 3)) < 6
}

#[inline(always)]
pub(super) const fn decode_piece(enc: u8) -> Option<(Color, Piece)> {
    if enc == NO_PIECE {
        None
    } else {
        Some((color_of_enc(enc), piece_of_enc(enc)))
    }
}

// -----------------------------------------------------------------------
// Per-ply State — 128 bytes split across two 64-byte cache lines
// -----------------------------------------------------------------------

#[repr(C, align(64))]
#[derive(Clone)]
pub(super) struct State {
    // --- Cache line 0 (bytes 0..64): written by make_move ---
    pub(super) hash: u64,
    pub(super) pawn_hash: u64,
    pub(super) non_pawn_hash: [u64; 2],
    pub(super) psq: PsqSum,
    pub(super) checkers: Bitboard,
    pub(super) plies_from_null: u16,
    pub(super) fullmove: u16,
    pub(super) castling: CastlingRights,
    pub(super) ep_sq: u8,
    pub(super) captured: u8,
    pub(super) halfmove_clock: u8,
    pub(super) cache_flags: Cell<u8>,
    _pad: [u8; 7],

    // --- Cache line 1 (bytes 64..128): lazy per-node caches, untouched by make_move ---
    /// All-color slider blockers for the side-to-move's king.
    /// Friendly pinned pieces are `king_blockers & by_color[stm]`.
    pub(super) king_blockers: Cell<Bitboard>,
    /// Side-to-move's pieces blocking our sliders against the enemy king
    /// (discovered-check candidates).
    pub(super) blockers_for_enemy_king: Cell<Bitboard>,
    /// Direct check squares indexed by `Piece as usize` (King entry is EMPTY).
    pub(super) check_squares: [Cell<Bitboard>; 6],
}

impl State {
    pub(super) const fn empty() -> Self {
        Self {
            hash: 0,
            pawn_hash: 0,
            non_pawn_hash: [0; 2],
            psq: PsqSum::ZERO,
            checkers: Bitboard::EMPTY,
            plies_from_null: 0,
            fullmove: 1,
            castling: CastlingRights::NONE,
            ep_sq: NO_EP,
            captured: NO_PIECE,
            halfmove_clock: 0,
            cache_flags: Cell::new(0),
            _pad: [0; 7],
            king_blockers: Cell::new(Bitboard::EMPTY),
            blockers_for_enemy_king: Cell::new(Bitboard::EMPTY),
            check_squares: [const { Cell::new(Bitboard::EMPTY) }; 6],
        }
    }
}

const _: () = assert!(
    core::mem::offset_of!(State, king_blockers) == 64,
    "State lazy caches must begin on cache line 1 (offset 64)"
);
const _: () = assert!(
    core::mem::size_of::<State>() == 128,
    "State must stay exactly two cache lines (128 bytes)"
);

// -----------------------------------------------------------------------
// Board
// -----------------------------------------------------------------------

pub const STARTING_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum GameResult {
    WhiteCheckmates,
    BlackCheckmates,
    Stalemate,
    Draw,
}

#[repr(C)]
pub struct Board {
    /// Combined piece-type bitboards (`Pawn = 0 .. King = 5`).
    pub(super) by_type: [Bitboard; 6],
    /// Occupancy per color (`White = 0, Black = 1`).
    pub(super) by_color: [Bitboard; 2],
    /// Union of both color occupancies.
    pub(super) occupied: Bitboard,
    /// Bit-encoded piece on each square (`0..=5` White, `8..=13` Black, `15` Empty).
    pub(super) mailbox: [u8; 64],
    /// Cached king squares per color.
    pub(super) king_sq: [Square; 2],
    /// Side to move.
    pub(super) side_to_move: Color,
    /// Current ply index into `states` (`states[sp]` is the active position state).
    pub(super) sp: usize,
    /// Pre-allocated per-ply state stack. `states.len() > sp` always holds.
    pub(super) states: Vec<State>,
}

const _: () = assert!(
    core::mem::size_of::<Board>() <= 192,
    "Board v2 physical struct grew past 192 bytes"
);

/// The squares the side not to move attacks, by attacking piece type and in
/// total. See [`Board::threats`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Threats {
    pub all: Bitboard,
    pub by_piece: [Bitboard; 6],
}

/// Per-node direct-check masks — backed by the board's lazy cache.
#[derive(Copy, Clone)]
pub(crate) struct CheckInfo {
    check_squares: [Bitboard; 6],
}

impl CheckInfo {
    #[inline(always)]
    pub(crate) fn direct_check_squares(&self, piece: Piece) -> Bitboard {
        self.check_squares[piece as usize]
    }
}

impl Clone for Board {
    /// Clones preserve state-stack headroom so search helpers inherit the root
    /// reservation and never allocate in the hot path.
    fn clone(&self) -> Self {
        let len = self.states.len().max(self.sp + 128);
        let mut states = vec![State::empty(); len];
        states[..=self.sp].clone_from_slice(&self.states[..=self.sp]);
        Self {
            by_type: self.by_type,
            by_color: self.by_color,
            occupied: self.occupied,
            mailbox: self.mailbox,
            king_sq: self.king_sq,
            side_to_move: self.side_to_move,
            sp: self.sp,
            states,
        }
    }
}

impl Board {
    #[inline(always)]
    pub(super) fn state(&self) -> &State {
        debug_assert!(self.sp < self.states.len());
        // SAFETY: `self.sp` is always `< self.states.len()`; constructors
        // initialize at least 128 slots and `make_move`/`make_null_move` grow
        // before incrementing `sp`.
        unsafe { self.states.get_unchecked(self.sp) }
    }

    #[inline(always)]
    pub(super) fn state_mut(&mut self) -> &mut State {
        debug_assert!(self.sp < self.states.len());
        // SAFETY: same invariant as `state()`.
        unsafe { self.states.get_unchecked_mut(self.sp) }
    }

    #[cold]
    #[inline(never)]
    pub(super) fn grow_states(&mut self) {
        let new_len = (self.states.len() * 2).max(self.sp + 128);
        self.states.resize(new_len, State::empty());
    }

    // -----------------------------------------------------------------------
    // Piece and state accessors
    // -----------------------------------------------------------------------

    #[inline(always)]
    pub fn pieces(&self, color: Color, piece: Piece) -> Bitboard {
        self.by_type[piece as usize] & self.by_color[color as usize]
    }

    #[inline(always)]
    pub fn color_occ(&self, color: Color) -> Bitboard {
        self.by_color[color as usize]
    }

    #[inline(always)]
    pub fn piece_at(&self, sq: Square) -> Option<(Color, Piece)> {
        decode_piece(self.mailbox[sq.index()])
    }

    #[inline(always)]
    pub fn king_sq(&self, color: Color) -> Square {
        let sq = self.king_sq[color as usize];
        debug_assert_eq!(
            self.mailbox[sq.index()],
            encode_piece(color, Piece::King),
            "cached king_sq out of sync with mailbox"
        );
        sq
    }

    #[inline(always)]
    pub fn ep_square(&self) -> Option<Square> {
        let ep = self.state().ep_sq;
        if ep == NO_EP { None } else { Some(Square(ep)) }
    }

    #[inline(always)]
    pub fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    #[inline(always)]
    pub fn castling(&self) -> CastlingRights {
        self.state().castling
    }

    #[inline(always)]
    pub fn halfmove_clock(&self) -> u8 {
        self.state().halfmove_clock
    }

    #[inline(always)]
    pub fn fullmove(&self) -> u16 {
        self.state().fullmove
    }

    #[inline(always)]
    pub fn hash(&self) -> u64 {
        self.state().hash
    }

    #[inline(always)]
    pub fn pawn_key(&self) -> u64 {
        self.state().pawn_hash
    }

    #[inline(always)]
    pub fn non_pawn_key(&self, color: Color) -> u64 {
        self.state().non_pawn_hash[color as usize]
    }

    #[cfg(any(not(any(feature = "tune", feature = "texel")), test))]
    #[inline(always)]
    pub(crate) fn psq_sum(&self) -> PsqSum {
        self.state().psq
    }

    #[inline(always)]
    pub fn occupied_count(&self) -> u32 {
        self.occupied.count()
    }

    #[inline(always)]
    pub fn occupied(&self) -> Bitboard {
        self.occupied
    }

    #[inline(always)]
    pub fn moving_piece(&self, mv: Move) -> Piece {
        self.occupant_type(mv.from_sq())
    }

    #[inline(always)]
    pub fn is_capture(&self, mv: Move) -> bool {
        mv.is_en_passant() || (!mv.is_castling() && self.mailbox[mv.to_sq().index()] != NO_PIECE)
    }

    #[inline(always)]
    pub fn is_tactical(&self, mv: Move) -> bool {
        mv.is_promo() || self.is_capture(mv)
    }

    #[inline(always)]
    pub fn captured_piece(&self, mv: Move) -> Option<Piece> {
        if mv.is_en_passant() {
            return Some(Piece::Pawn);
        }
        if mv.is_castling() {
            return None;
        }
        let enc = self.mailbox[mv.to_sq().index()];
        if enc == NO_PIECE {
            None
        } else {
            Some(piece_of_enc(enc))
        }
    }

    /// Prefetch key hint for `mv`: exact for normal moves/captures that keep
    /// castling rights and set no EP square.
    #[inline(always)]
    pub(crate) fn key_after_hint(&self, mv: Move) -> u64 {
        let zob = &ZOBRIST;
        let st = self.state();
        let us = self.side_to_move;
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let piece = self.occupant_type(from);
        let mut key = st.hash ^ zob.side() ^ zob.piece(us, piece, from) ^ zob.piece(us, piece, to);
        if st.ep_sq != NO_EP {
            key ^= zob.ep(Square(st.ep_sq).file());
        }
        let cap = self.mailbox[to.index()];
        if cap != NO_PIECE && !mv.is_castling() {
            key ^= zob.piece(!us, piece_of_enc(cap), to);
        }
        key
    }

    /// Reserve room for `plies` further make/unmake pairs so the search never
    /// allocates on the hot path.
    pub(crate) fn reserve_history(&mut self, plies: usize) {
        let needed = self.sp + plies + 1;
        if self.states.len() < needed {
            self.states.resize(needed, State::empty());
        }
    }

    pub fn parse_move(&self, input: &str) -> Option<Move> {
        self.legal_uci_move(UciMove::parse(input)?)
    }

    pub fn play_uci(&mut self, input: &str) -> bool {
        if let Some(mv) = self.parse_move(input) {
            self.make_move(mv);
            true
        } else {
            false
        }
    }

    // -----------------------------------------------------------------------
    // Move generation facades
    // -----------------------------------------------------------------------

    pub fn generate_legal_moves(&self) -> Vec<Move> {
        generate_legal_moves(self)
    }

    pub fn generate_legal_movelist(&self) -> MoveList {
        super::movegen::generate_legal_movelist(self)
    }

    pub fn generate_legal_movelist_into(&self, moves: &mut MoveList) {
        super::movegen::generate_legal_into(self, moves);
    }

    /// Generate all tactical legal moves (captures + all 4 promotions) into `moves`.
    pub fn generate_tacticals_into(&self, moves: &mut MoveList) {
        super::movegen::generate_tacticals_into(self, moves);
    }

    /// Generate all non-tactical quiet legal moves (neither captures nor promotions) into `moves`.
    pub fn generate_non_tactical_quiets_into(&self, moves: &mut MoveList) {
        super::movegen::generate_non_tactical_quiets_into(self, moves);
    }

    /// Legacy captures-only generator (captures including capture-promotions, no quiet promos).
    pub fn generate_legal_captures(&self) -> MoveList {
        let mut moves = MoveList::new();
        super::movegen::generate_captures_into(self, None, &mut moves);
        moves
    }

    /// Legacy quiets generator (non-captures including quiet promotions).
    pub fn generate_legal_quiets(&self) -> MoveList {
        let mut moves = MoveList::new();
        super::movegen::generate_quiets_into(self, None, &mut moves);
        moves
    }

    pub fn generate_legal_captures_pinned_into(&self, moves: &mut MoveList) -> Bitboard {
        super::movegen::generate_captures_into(self, None, moves);
        self.pinned()
    }

    pub fn generate_legal_quiets_pinned_into(&self, _pinned: Bitboard, moves: &mut MoveList) {
        super::movegen::generate_quiets_into(self, None, moves);
    }

    pub(crate) fn generate_legal_noisy_staged_into(
        &self,
        threats: &Threats,
        moves: &mut MoveList,
    ) -> Bitboard {
        super::movegen::generate_noisy_queen_promo_into(self, Some(threats.all), moves);
        self.pinned()
    }

    pub(crate) fn generate_legal_quiets_staged_into(
        &self,
        _pinned: Bitboard,
        threats: &Threats,
        moves: &mut MoveList,
    ) {
        super::movegen::generate_quiets_into(self, Some(threats.all), moves);
    }

    pub fn perft(&mut self, depth: u32) -> u64 {
        super::movegen::perft(self, depth)
    }
}

impl Default for Board {
    fn default() -> Self {
        Board::starting_position()
    }
}

// -----------------------------------------------------------------------
// FEN & display helpers
// -----------------------------------------------------------------------

fn validate_castling_rights(board: &Board, rights: CastlingRights) -> Result<(), String> {
    let required = [
        (
            CastlingRights::WHITE_KINGSIDE,
            Square::E1,
            Square::H1,
            Color::White,
        ),
        (
            CastlingRights::WHITE_QUEENSIDE,
            Square::E1,
            Square::A1,
            Color::White,
        ),
        (
            CastlingRights::BLACK_KINGSIDE,
            Square::E8,
            Square::H8,
            Color::Black,
        ),
        (
            CastlingRights::BLACK_QUEENSIDE,
            Square::E8,
            Square::A8,
            Color::Black,
        ),
    ];

    for (right, king_sq, rook_sq, color) in required {
        if rights.has(right)
            && (board.piece_at(king_sq) != Some((color, Piece::King))
                || board.piece_at(rook_sq) != Some((color, Piece::Rook)))
        {
            return Err(format!(
                "castling right {} does not match king/rook placement",
                right.as_str()
            ));
        }
    }

    Ok(())
}

fn ep_capture_square(capturer: Color, ep_sq: Square) -> Option<Square> {
    match capturer {
        Color::White => ep_sq.0.checked_sub(8).map(Square),
        Color::Black => ep_sq.0.checked_add(8).filter(|sq| *sq < 64).map(Square),
    }
}

fn ep_origin_square(capturer: Color, ep_sq: Square) -> Option<Square> {
    match capturer {
        Color::White => ep_sq.0.checked_add(8).filter(|sq| *sq < 64).map(Square),
        Color::Black => ep_sq.0.checked_sub(8).map(Square),
    }
}

fn fen_char_to_piece(c: char) -> Result<(Color, Piece), String> {
    match c {
        'P' => Ok((Color::White, Piece::Pawn)),
        'N' => Ok((Color::White, Piece::Knight)),
        'B' => Ok((Color::White, Piece::Bishop)),
        'R' => Ok((Color::White, Piece::Rook)),
        'Q' => Ok((Color::White, Piece::Queen)),
        'K' => Ok((Color::White, Piece::King)),
        'p' => Ok((Color::Black, Piece::Pawn)),
        'n' => Ok((Color::Black, Piece::Knight)),
        'b' => Ok((Color::Black, Piece::Bishop)),
        'r' => Ok((Color::Black, Piece::Rook)),
        'q' => Ok((Color::Black, Piece::Queen)),
        'k' => Ok((Color::Black, Piece::King)),
        c => Err(format!("invalid FEN piece char: {c}")),
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  +-----------------+")?;
        for rank in (0..8).rev() {
            write!(f, "{} | ", rank + 1)?;
            for file in 0..8u8 {
                let sq = Square(rank * 8 + file);
                if let Some((color, piece)) = self.piece_at(sq) {
                    let c = match piece {
                        Piece::Pawn => 'p',
                        Piece::Knight => 'n',
                        Piece::Bishop => 'b',
                        Piece::Rook => 'r',
                        Piece::Queen => 'q',
                        Piece::King => 'k',
                    };
                    let c = if color == Color::White {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    };
                    write!(f, "{c} ")?;
                } else {
                    write!(f, ". ")?;
                }
            }
            writeln!(f, "|")?;
        }
        writeln!(f, "  +-----------------+")?;
        writeln!(f, "    a b c d e f g h")?;
        writeln!(f, "  Side: {:?}", self.side_to_move)?;
        writeln!(f, "  Castling: {}", self.castling().as_str())?;
        if let Some(ep) = self.ep_square() {
            writeln!(f, "  EP: {ep}")?;
        }
        writeln!(f, "  Hash: 0x{:016X}", self.hash())?;
        Ok(())
    }
}

mod checks;
mod draw;
mod fen;
mod make;
mod see;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod repetition_tests;
