//! Stockfish's position services with Stockfish's exact semantics, over
//! Rarog's board and Rarog's Zobrist tables: the queries its search, move
//! picker and histories call, its static exchange test, its view of a move,
//! its keys, its draw and repetition rules and its null move.
//!
//! Everything here is additive. Nothing in make or unmake changes: what
//! Stockfish keeps per state is either already in the undo record (the key,
//! the clocks, the captured piece) or computed on demand. The per-position
//! bitboards Stockfish recomputes in every `do_move` (blockers, pinners,
//! check squares) are one [`DonorState`] a caller computes once per node;
//! the threat sets Stockfish computes lazily per state are
//! [`Board::threats`], which a caller computes at most once per node.
//!
//! Names are Stockfish's, in snake case; where Rarog already has a method of
//! that name with other semantics, the port carries a `donor_` prefix.
//! Services Rarog already provides exactly are not repeated here: Stockfish's
//! `checkers`, `gives_check`, `side_to_move` and `dtz_is_dtm` are Rarog's
//! methods of those names, `threats_by` is [`Board::threats`] (by type and
//! the union), the raw `st->key` is [`Board::hash`], `count<ALL_PIECES>` is
//! [`Board::occupied_count`], and `do_move` and `undo_move` are
//! [`Board::make_move_with_check`] and [`Board::unmake_move`].

use super::*;
use crate::board::geometry::ray_through;

/// Stockfish's piece values by Rarog piece type, the king 0: its static
/// exchange test, its non-pawn material and every search margin that adds a
/// piece's value use them.
pub const DONOR_PIECE_VALUES: [i32; 6] = [208, 781, 825, 1276, 2538, 0];

/// Stockfish keeps 512 states in a ring, so no repetition window is longer
/// than 511 plies.
const REP_WINDOW_CAP: usize = 511;

/// Stockfish's linear congruential step, which [`adjust_key50`] uses.
pub const fn make_key(seed: u64) -> u64 {
    seed.wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407)
}

/// The key the transposition table sees: from rule-50 clock 14 on, the raw
/// key changes every eight plies, so positions far apart on the clock do not
/// share entries.
pub fn adjust_key50(key: u64, rule50: i32) -> u64 {
    if rule50 < 14 {
        key
    } else {
        key ^ (make_key(u64::from((rule50 - 14).unsigned_abs() / 8)) << 1)
    }
}

/// A coloured piece in Stockfish's coding, which its history tables index:
/// 0 is no piece, white pawn to king are 1 to 6, black pawn to king 9 to 14.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DonorPiece(u8);

/// By Rarog's mailbox code (`color * 6 + piece`, 255 empty) masked to four
/// bits, Stockfish's piece code: codes 12 to 15 are empty squares.
const DONOR_PIECE_OF_MAILBOX: [u8; 16] = [1, 2, 3, 4, 5, 6, 9, 10, 11, 12, 13, 14, 0, 0, 0, 0];

impl DonorPiece {
    pub const NONE: Self = Self(0);

    pub const fn new(color: Color, piece: Piece) -> Self {
        Self(color as u8 * 8 + piece as u8 + 1)
    }

    const fn from_mailbox(code: u8) -> Self {
        Self(DONOR_PIECE_OF_MAILBOX[(code & 15) as usize])
    }

    /// The code itself, 0 to 15.
    pub const fn index(self) -> usize {
        self.0 as usize
    }

    pub const fn is_none(self) -> bool {
        self.0 == 0
    }

    /// Stockfish's `type_of`: 0 for no piece, pawn 1 to king 6.
    pub const fn type_code(self) -> u8 {
        self.0 & 7
    }

    pub fn color(self) -> Option<Color> {
        match self.0 {
            1..=6 => Some(Color::White),
            9..=14 => Some(Color::Black),
            _ => None,
        }
    }

    pub fn piece(self) -> Option<Piece> {
        let code = self.type_code();
        (1..=6)
            .contains(&code)
            .then(|| Piece::ALL[usize::from(code - 1)])
    }

    /// Stockfish's `PieceValue`: 0 for no piece and for a king.
    pub fn value(self) -> i32 {
        self.piece()
            .map_or(0, |piece| DONOR_PIECE_VALUES[piece as usize])
    }
}

/// Stockfish's four move types.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum DonorMoveType {
    Normal = 0,
    Promotion = 1,
    EnPassant = 2,
    Castling = 3,
}

impl Move {
    /// Stockfish's type of this move. Rarog's quiet, double-push and capture
    /// flags are all Stockfish's normal move; Rarog has no flags 6 and 7,
    /// which read as normal.
    pub fn donor_type(self) -> DonorMoveType {
        match self.flags() {
            CASTLE_KINGSIDE | CASTLE_QUEENSIDE => DonorMoveType::Castling,
            EN_PASSANT => DonorMoveType::EnPassant,
            flags if flags >= PROMO_KNIGHT => DonorMoveType::Promotion,
            _ => DonorMoveType::Normal,
        }
    }

    /// Stockfish's destination square: a castling move is encoded as the
    /// king taking its own rook, so its destination is the rook's square.
    pub fn donor_to_sq(self) -> Square {
        if self.donor_type() == DonorMoveType::Castling {
            let rank = self.from_sq().0 & !7;
            Square(if self.flags() == CASTLE_KINGSIDE {
                rank | 7
            } else {
                rank
            })
        } else {
            self.to_sq()
        }
    }

    /// Stockfish's `from << 6 | to`, 0 to 4095, with its destination.
    pub fn donor_from_to(self) -> usize {
        usize::from(self.from_sq().0) << 6 | usize::from(self.donor_to_sq().0)
    }

    /// The 16 bits Stockfish stores for this move (`raw()`): destination in
    /// bits 0-5, origin 6-11, promotion piece less a knight 12-13, type
    /// 14-15. [`Move::NULL`] is Stockfish's `Move::none()`, 0.
    pub fn donor_raw(self) -> u16 {
        let from_to = u16::from(self.from_sq().0) << 6 | u16::from(self.donor_to_sq().0);
        let kind = self.donor_type();
        let promotion = if kind == DonorMoveType::Promotion {
            (self.flags() & 3) << 12
        } else {
            0
        };
        (kind as u16) << 14 | promotion | from_to
    }
}

/// Stockfish's per-position bitboards that `do_move` recomputes for every
/// state: the pieces of either colour standing alone between each king and
/// an enemy slider, the sliders pinning a piece to the enemy king, and the
/// squares from which each piece type of the side to move gives check.
/// [`Board::donor_state`] computes it; a search computes it once per node
/// and passes it to [`Board::donor_see_ge_with`] and the move picker.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DonorState {
    blockers_for_king: [Bitboard; 2],
    pinners: [Bitboard; 2],
    check_squares: [Bitboard; 6],
}

impl DonorState {
    /// Pieces of either colour that are the only piece between `color`'s king
    /// and an enemy slider.
    pub fn blockers_for_king(&self, color: Color) -> Bitboard {
        self.blockers_for_king[color as usize]
    }

    /// `color`'s sliders that pin a piece of the other colour to its king.
    pub fn pinners(&self, color: Color) -> Bitboard {
        self.pinners[color as usize]
    }

    /// Squares from which the side to move's `piece` checks the enemy king,
    /// the king's entry empty.
    pub fn check_squares(&self, piece: Piece) -> Bitboard {
        self.check_squares[piece as usize]
    }
}

impl Board {
    // -------------------------------------------------------------------
    // Pieces and material
    // -------------------------------------------------------------------

    /// The piece on `sq` in Stockfish's coding.
    #[inline(always)]
    pub fn piece_on(&self, sq: Square) -> DonorPiece {
        DonorPiece::from_mailbox(self.mailbox[sq.index()])
    }

    /// The piece on the move's origin: the king for castling.
    #[inline(always)]
    pub fn moved_piece(&self, mv: Move) -> DonorPiece {
        self.piece_on(mv.from_sq())
    }

    /// The piece the move into this position captured: the enemy pawn for en
    /// passant, none after castling, a null move or setting up the position.
    pub fn donor_captured_piece(&self) -> DonorPiece {
        self.history.last().map_or(DonorPiece::NONE, |info| {
            DonorPiece::from_mailbox(info.captured)
        })
    }

    /// `color`'s men of type `piece`.
    #[inline(always)]
    pub fn count(&self, color: Color, piece: Piece) -> i32 {
        infra::to_i32(self.pieces(color, piece).count())
    }

    /// `color`'s knights, bishops, rooks and queens at Stockfish's values.
    pub fn non_pawn_material(&self, color: Color) -> i32 {
        [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen]
            .into_iter()
            .map(|piece| self.count(color, piece) * DONOR_PIECE_VALUES[piece as usize])
            .sum()
    }

    /// Both sides' [`Board::non_pawn_material`].
    pub fn non_pawn_material_total(&self) -> i32 {
        self.non_pawn_material(Color::White) + self.non_pawn_material(Color::Black)
    }

    /// Stockfish's `capture`: a normal move or promotion onto an occupied
    /// square, or en passant; never castling. Read from the board, not from
    /// the move's capture flag.
    pub fn capture(&self, mv: Move) -> bool {
        match mv.donor_type() {
            DonorMoveType::Normal | DonorMoveType::Promotion => {
                self.mailbox[mv.to_sq().index()] < 12
            }
            DonorMoveType::EnPassant => true,
            DonorMoveType::Castling => false,
        }
    }

    /// Stockfish's `capture_stage`: a capture, or any promotion to a queen.
    pub fn capture_stage(&self, mv: Move) -> bool {
        match mv.donor_type() {
            DonorMoveType::Normal => self.mailbox[mv.to_sq().index()] < 12,
            DonorMoveType::Promotion => {
                self.mailbox[mv.to_sq().index()] < 12 || mv.promo_piece() == Piece::Queen
            }
            DonorMoveType::EnPassant => true,
            DonorMoveType::Castling => false,
        }
    }

    /// Always false: Rarog plays standard chess only.
    pub fn is_chess960(&self) -> bool {
        false
    }

    // -------------------------------------------------------------------
    // Blockers, pinners, check squares
    // -------------------------------------------------------------------

    /// Stockfish's `update_slider_blockers(color)`: the blockers of `color`'s
    /// king and the enemy sliders pinning one of `color`'s pieces. A slider
    /// on the king's line behind another one sees through it.
    fn slider_blockers(&self, color: Color) -> (Bitboard, Bitboard) {
        let atk = &ATTACKS;
        let ksq = self.king_sq(color);
        let queens = self.both(Piece::Queen);
        let snipers = ((atk.rook(ksq, Bitboard::EMPTY) & (queens | self.both(Piece::Rook)))
            | (atk.bishop(ksq, Bitboard::EMPTY) & (queens | self.both(Piece::Bishop))))
            & self.color_occ(!color);
        let occupancy = self.all_occ ^ snipers;
        let mut blockers = Bitboard::EMPTY;
        let mut pinners = Bitboard::EMPTY;
        for sniper in snipers {
            let between = between(ksq, sniper) & occupancy;
            if between.any() && !between.more_than_one() {
                blockers |= between;
                if (between & self.color_occ(color)).any() {
                    pinners |= Bitboard::from(sniper);
                }
            }
        }
        (blockers, pinners)
    }

    /// Stockfish's `set_extra_bitboards`, for one node.
    pub fn donor_state(&self) -> DonorState {
        let (white_blockers, black_pinners) = self.slider_blockers(Color::White);
        let (black_blockers, white_pinners) = self.slider_blockers(Color::Black);
        let check_info = self.check_info();
        DonorState {
            blockers_for_king: [white_blockers, black_blockers],
            pinners: [white_pinners, black_pinners],
            check_squares: Piece::ALL.map(|piece| check_info.direct_check_squares(piece)),
        }
    }

    /// Both colours' king blockers and pinners, `[white, black]` each: the
    /// pins [`DonorState`] holds, without its check squares.
    pub fn donor_pins(&self) -> ([Bitboard; 2], [Bitboard; 2]) {
        let (white_blockers, black_pinners) = self.slider_blockers(Color::White);
        let (black_blockers, white_pinners) = self.slider_blockers(Color::Black);
        (
            [white_blockers, black_blockers],
            [white_pinners, black_pinners],
        )
    }

    /// [`DonorState::blockers_for_king`], computed for this call.
    pub fn blockers_for_king(&self, color: Color) -> Bitboard {
        self.slider_blockers(color).0
    }

    /// [`DonorState::pinners`], computed for this call.
    pub fn pinners(&self, color: Color) -> Bitboard {
        self.slider_blockers(!color).1
    }

    /// [`DonorState::check_squares`], computed for this call: Rarog's
    /// direct-check squares under Stockfish's name.
    pub fn check_squares(&self, piece: Piece) -> Bitboard {
        self.check_info().direct_check_squares(piece)
    }

    #[inline(always)]
    fn both(&self, piece: Piece) -> Bitboard {
        self.pieces(Color::White, piece) | self.pieces(Color::Black, piece)
    }

    // -------------------------------------------------------------------
    // Moves: exchange, legality
    // -------------------------------------------------------------------

    /// Stockfish's `see_ge`: whether the static exchange on the move's
    /// destination gains at least `threshold` at Stockfish's piece values.
    /// Promotions, en passant and castling pass exactly when `threshold` is
    /// at most 0. A piece pinned to its king may not recapture while its
    /// pinner is still on the board, by this position's pins; capturing with
    /// the king loses when the opponent still attacks the square.
    pub fn donor_see_ge(&self, mv: Move, threshold: i32) -> bool {
        self.donor_see_ge_lazy(mv, threshold, || self.donor_pins())
    }

    /// [`Board::donor_see_ge`] with this node's precomputed pins.
    pub fn donor_see_ge_with(&self, state: &DonorState, mv: Move, threshold: i32) -> bool {
        self.donor_see_ge_lazy(mv, threshold, || (state.blockers_for_king, state.pinners))
    }

    /// [`Board::donor_see_ge`] with this position's [`Board::donor_pins`]
    /// from `pins`, called only when the exchange gets past its fast exits.
    #[inline(always)]
    pub fn donor_see_ge_lazy(
        &self,
        mv: Move,
        threshold: i32,
        pins: impl FnOnce() -> ([Bitboard; 2], [Bitboard; 2]),
    ) -> bool {
        if mv.donor_type() != DonorMoveType::Normal {
            return 0 >= threshold;
        }
        let from = mv.from_sq();
        let to = mv.to_sq();

        let mut swap = self.piece_on(to).value() - threshold;
        if swap < 0 {
            return false;
        }
        swap = self.piece_on(from).value() - swap;
        if swap <= 0 {
            return true;
        }

        let (blockers, pinners) = pins();
        let atk = &ATTACKS;
        let bishops_queens = self.both(Piece::Bishop) | self.both(Piece::Queen);
        let rooks_queens = self.both(Piece::Rook) | self.both(Piece::Queen);
        // Clearing `to` matters for pins: a pinned piece moving along its
        // pin onto `to` keeps the line closed.
        let mut occupied = self.all_occ ^ Bitboard::from(from) ^ Bitboard::from(to);
        let mut stm = self.side_to_move;
        let mut attackers = self.attackers_to(to, occupied);
        let mut res = 1;

        loop {
            stm = !stm;
            attackers &= occupied;
            let mut stm_attackers = attackers & self.color_occ(stm);
            if stm_attackers.is_empty() {
                break;
            }
            if (pinners[(!stm) as usize] & occupied).any() {
                stm_attackers &= !blockers[stm as usize];
                if stm_attackers.is_empty() {
                    break;
                }
            }
            res ^= 1;

            let take = |bb: Bitboard| Bitboard::from(bb.lsb());
            let pawns = stm_attackers & self.both(Piece::Pawn);
            let knights = stm_attackers & self.both(Piece::Knight);
            let bishops = stm_attackers & self.both(Piece::Bishop);
            let rooks = stm_attackers & self.both(Piece::Rook);
            let queens = stm_attackers & self.both(Piece::Queen);
            if pawns.any() {
                swap = DONOR_PIECE_VALUES[Piece::Pawn as usize] - swap;
                if swap < res {
                    break;
                }
                occupied ^= take(pawns);
                attackers |= atk.bishop(to, occupied) & bishops_queens;
            } else if knights.any() {
                swap = DONOR_PIECE_VALUES[Piece::Knight as usize] - swap;
                if swap < res {
                    break;
                }
                occupied ^= take(knights);
            } else if bishops.any() {
                swap = DONOR_PIECE_VALUES[Piece::Bishop as usize] - swap;
                if swap < res {
                    break;
                }
                occupied ^= take(bishops);
                attackers |= atk.bishop(to, occupied) & bishops_queens;
            } else if rooks.any() {
                swap = DONOR_PIECE_VALUES[Piece::Rook as usize] - swap;
                if swap < res {
                    break;
                }
                occupied ^= take(rooks);
                attackers |= atk.rook(to, occupied) & rooks_queens;
            } else if queens.any() {
                swap = DONOR_PIECE_VALUES[Piece::Queen as usize] - swap;
                occupied ^= take(queens);
                attackers |= (atk.bishop(to, occupied) & bishops_queens)
                    | (atk.rook(to, occupied) & rooks_queens);
            } else {
                // The king takes last: it wins only if nothing recaptures.
                let reversed = (attackers & !self.color_occ(stm)).any();
                return (if reversed { res ^ 1 } else { res }) != 0;
            }
        }
        res != 0
    }

    /// Stockfish's `legal`: whether a move read from the transposition table
    /// is legal here. Rarog's flags map to Stockfish's types (see
    /// [`Move::donor_type`]), so a stored move is accepted exactly when
    /// Stockfish accepts its own encoding of it, whatever capture flag it
    /// carries; [`Board::legal_canonical`] gives the move to play.
    pub fn legal(&self, mv: Move) -> bool {
        self.legal_canonical(mv).is_some()
    }

    /// [`Board::legal`], returning the legal move with the flags this
    /// position gives it.
    pub fn legal_canonical(&self, mv: Move) -> Option<Move> {
        self.legal_canonical_with(
            mv,
            || self.threats().all,
            || self.slider_blockers(self.side_to_move).0,
        )
    }

    /// [`Board::legal_canonical`] with this position's enemy attacks and our
    /// king's blockers from `threats_all` and `our_blockers`, called only
    /// when the move needs them.
    #[inline(always)]
    pub fn legal_canonical_with(
        &self,
        mv: Move,
        threats_all: impl FnOnce() -> Bitboard,
        our_blockers: impl FnOnce() -> Bitboard,
    ) -> Option<Move> {
        if matches!(mv.flags(), 6 | 7) {
            return None;
        }
        self.donor_legal_raw_with(mv.donor_raw(), threats_all, our_blockers)
    }

    /// Stockfish's `legal` on Stockfish's 16-bit encoding of a move:
    /// normal moves by its rule, the other types by membership in the legal
    /// move list. Returns the legal move in Rarog's encoding.
    pub fn donor_legal_raw(&self, raw: u16) -> Option<Move> {
        self.donor_legal_raw_with(
            raw,
            || self.threats().all,
            || self.slider_blockers(self.side_to_move).0,
        )
    }

    #[inline(always)]
    fn donor_legal_raw_with(
        &self,
        raw: u16,
        threats_all: impl FnOnce() -> Bitboard,
        our_blockers: impl FnOnce() -> Bitboard,
    ) -> Option<Move> {
        let to = Square(infra::to_u8(i32::from(raw & 63)));
        let from = Square(infra::to_u8(i32::from(raw >> 6 & 63)));
        if raw >> 14 != DonorMoveType::Normal as u16 {
            return self.legal_list_member(raw);
        }
        let us = self.side_to_move;
        let them = !us;
        let (color, piece) = self.piece_at(from)?;
        if color != us || self.color_occ(us).contains(to) {
            return None;
        }
        let atk = &ATTACKS;
        let target = self.piece_at(to);
        let mut flags = if target.is_some() { CAPTURE } else { QUIET };
        if piece == Piece::Pawn {
            if matches!(to.rank(), Rank::R1 | Rank::R8) {
                return None;
            }
            let push: i16 = if us == Color::White { 8 } else { -8 };
            let delta = i16::from(to.0) - i16::from(from.0);
            let start = if us == Color::White {
                Rank::R2
            } else {
                Rank::R7
            };
            let is_capture = (atk.pawn(us, from) & self.color_occ(them)).contains(to);
            let is_single_push = delta == push && target.is_none();
            let is_double_push = delta == 2 * push
                && from.rank() == start
                && target.is_none()
                && self.mailbox[usize::from(infra::to_u8(i16::from(to.0) - push))] >= 12;
            if !(is_capture || is_single_push || is_double_push) {
                return None;
            }
            if is_double_push {
                flags = DOUBLE_PUSH;
            }
        } else {
            let attacks = match piece {
                Piece::Knight => atk.knight(from),
                Piece::Bishop => atk.bishop(from, self.all_occ),
                Piece::Rook => atk.rook(from, self.all_occ),
                Piece::Queen => atk.queen(from, self.all_occ),
                _ => atk.king(from),
            };
            if !attacks.contains(to) {
                return None;
            }
        }

        let legal = if piece == Piece::King {
            !threats_all().contains(to)
        } else {
            let ksq = self.king_sq(us);
            if self.checkers.any() {
                if self.checkers.more_than_one() {
                    return None;
                }
                // Stockfish's `between_bb` holds the checker's square too.
                let checker = self.checkers.lsb();
                if !(between(ksq, checker) | self.checkers).contains(to) {
                    return None;
                }
            }
            !our_blockers().contains(from) || ray_through(from, to).contains(ksq)
        };
        legal.then(|| Move::new(from, to, flags))
    }

    /// The legal move whose Stockfish encoding is `raw`, if any.
    #[cold]
    #[inline(never)]
    fn legal_list_member(&self, raw: u16) -> Option<Move> {
        let mut moves = MoveList::new();
        // Stockfish's own test: membership in its full legal list.
        crate::board::movegen::sf_order::generate_all(self, &mut moves);
        moves.iter().copied().find(|mv| mv.donor_raw() == raw)
    }

    // -------------------------------------------------------------------
    // Keys
    // -------------------------------------------------------------------

    /// The key the transposition table is probed with: [`Board::hash`]
    /// through [`adjust_key50`] at this position's rule-50 clock.
    #[inline(always)]
    pub fn key(&self) -> u64 {
        adjust_key50(self.hash, self.rule50_count())
    }

    /// Stockfish's `pawn_key`: the pawns' key with the side to move, 0 or 1,
    /// XORed into bit 0.
    #[inline(always)]
    pub fn donor_pawn_key(&self) -> u64 {
        self.pawn_hash ^ self.side_to_move as u64
    }

    /// Stockfish's `minor_piece_key`: both sides' knights and bishops, with
    /// the side to move XORed into bit 0.
    #[inline(always)]
    pub fn minor_piece_key(&self) -> u64 {
        self.minor_hash ^ self.side_to_move as u64
    }

    /// Stockfish's `non_pawn_key(color)`: `color`'s knights, bishops, rooks,
    /// queens and king, with the side to move XORed into bit 0.
    #[inline(always)]
    pub fn donor_non_pawn_key(&self, color: Color) -> u64 {
        self.non_pawn_hash[color as usize] ^ self.side_to_move as u64
    }

    // -------------------------------------------------------------------
    // Clocks, draws and repetitions
    // -------------------------------------------------------------------

    /// Stockfish's `rule50_count`: [`Board::halfmove_clock`], which
    /// [`Board::do_null_move`] leaves unchanged.
    #[inline(always)]
    pub fn rule50_count(&self) -> i32 {
        i32::from(self.halfmove_clock)
    }

    /// Stockfish's `game_ply`: plies since the game's start, which null
    /// moves do not advance. Not for per-node use: it walks the history.
    pub fn game_ply(&self) -> i32 {
        let derived = 2 * (i32::from(self.fullmove) - 1) + self.side_to_move as i32;
        // Each null move advanced the move number as a real move does.
        let nulls = (1..=self.history.len())
            .filter(|&state| self.state_plies_from_null(state) == 0)
            .count();
        derived - infra::to_i32(nulls)
    }

    /// State `state` of the line: 0 is the set-up position, the history's
    /// length the current one.
    #[inline(always)]
    fn state_key(&self, state: usize) -> u64 {
        self.history.get(state).map_or(self.hash, |info| info.hash)
    }

    #[inline(always)]
    fn state_halfmove_clock(&self, state: usize) -> u8 {
        self.history
            .get(state)
            .map_or(self.halfmove_clock, |info| info.halfmove_clock)
    }

    #[inline(always)]
    fn state_plies_from_null(&self, state: usize) -> u16 {
        self.history
            .get(state)
            .map_or(self.plies_from_null, |info| info.plies_from_null)
    }

    /// Stockfish's `repWindow` of a state: plies since the last capture, pawn
    /// move, null move or set-up, at most 511.
    fn rep_window_of(&self, state: usize) -> usize {
        let clock = self.state_halfmove_clock(state);
        let since_zeroing = if clock < u8::MAX {
            usize::from(clock)
        } else {
            // The clock saturates; past it, find the zeroing move itself.
            (0..=state)
                .rev()
                .find(|&older| self.state_halfmove_clock(older) == 0)
                .map_or(state, |older| state - older)
        };
        usize::from(self.state_plies_from_null(state))
            .min(state)
            .min(since_zeroing)
            .min(REP_WINDOW_CAP)
    }

    /// Stockfish's `repetition` of a state: the distance to the nearest
    /// earlier occurrence inside its window, negated when that one had
    /// itself occurred before, or 0. Stockfish also compares the packed
    /// piece placement, which a 64-bit key match implies but for a collision.
    fn repetition_of(&self, state: usize) -> i32 {
        let key = self.state_key(state);
        let window = self.rep_window_of(state);
        (4..=window)
            .step_by(2)
            .find(|&plies| self.state_key(state - plies) == key)
            .map_or(0, |plies| {
                let distance = infra::to_i32(plies);
                if self.repetition_of(state - plies) == 0 {
                    distance
                } else {
                    -distance
                }
            })
    }

    /// Stockfish's `rep_window`.
    pub fn rep_window(&self) -> i32 {
        infra::to_i32(self.rep_window_of(self.history.len()))
    }

    /// Stockfish's per-state `repetition` of the current position.
    pub fn repetition(&self) -> i32 {
        self.repetition_of(self.history.len())
    }

    /// Stockfish's `is_repetition(ply)`: a repetition inside the search,
    /// fewer than `ply` plies back, or of a position that had already
    /// occurred twice.
    pub fn donor_is_repetition(&self, ply: i32) -> bool {
        let repetition = self.repetition();
        repetition != 0 && repetition < ply
    }

    /// Stockfish's `is_draw(ply)`: the fifty-move rule unless checkmated, or
    /// [`Board::donor_is_repetition`]. Material is not a draw here.
    pub fn is_draw(&self, ply: i32) -> bool {
        (self.halfmove_clock > 99 && (self.checkers.is_empty() || self.has_any_legal_move()))
            || self.donor_is_repetition(ply)
    }

    #[cold]
    #[inline(never)]
    fn has_any_legal_move(&self) -> bool {
        let mut moves = MoveList::new();
        self.generate_legal_movelist_into(&mut moves);
        !moves.is_empty()
    }

    /// Stockfish's `has_repeated`: whether any position of the last
    /// `rep_window - 3` states repeated an earlier one.
    pub fn has_repeated(&self) -> bool {
        let len = self.history.len();
        let window = self.rep_window_of(len);
        window >= 4 && (0..=window - 4).any(|back| self.repetition_of(len - back) != 0)
    }

    /// Stockfish's `upcoming_repetition(ply)`: whether the side to move has
    /// a reversible move to a position [`Board::is_draw`] would score as a
    /// repetition. The cuckoo table holds the same 3,668 reversible moves
    /// under the same keys as Stockfish's table, and both answer exact
    /// membership.
    pub fn donor_upcoming_repetition(&self, ply: i32) -> bool {
        let len = self.history.len();
        let window = self.rep_window_of(len);
        if window < 3 {
            return false;
        }
        let side = ZOBRIST.side();
        let mut other = self.hash ^ self.state_key(len - 1) ^ side;
        for plies in (3..=window).step_by(2) {
            other ^= self.state_key(len - plies + 1) ^ self.state_key(len - plies) ^ side;
            if other != 0 {
                continue;
            }
            if let Some((from, to)) =
                CUCKOO.reversible_move(self.hash ^ self.state_key(len - plies))
                && (between(from, to) & self.all_occ).is_empty()
                && (ply > infra::to_i32(plies) || self.repetition_of(len - plies) != 0)
            {
                return true;
            }
        }
        false
    }

    // -------------------------------------------------------------------
    // Null move
    // -------------------------------------------------------------------

    /// Stockfish's `do_null_move`: the side to move passes. The en-passant
    /// square and its key go, the side key flips, the repetition window
    /// restarts and no piece is captured; the rule-50 clock stays, unlike
    /// [`Board::make_null_move`]'s. Not in check.
    pub fn do_null_move(&mut self) {
        debug_assert!(self.checkers.is_empty(), "null move while in check");
        self.history.push(UnmakeInfo {
            captured: NO_PIECE,
            castling: self.castling,
            ep_sq: self.ep_sq,
            halfmove_clock: self.halfmove_clock,
            fullmove: self.fullmove,
            plies_from_null: self.plies_from_null,
            hash: self.hash,
            pawn_hash: self.pawn_hash,
            minor_hash: self.minor_hash,
            non_pawn_hash: self.non_pawn_hash,
            psq: self.psq,
            checkers: self.checkers,
        });
        if self.ep_sq != 255 {
            self.hash ^= ZOBRIST.ep(Square(self.ep_sq).file());
            self.ep_sq = 255;
        }
        // The move number advances as for any move; `game_ply` discounts it.
        if self.side_to_move == Color::Black {
            self.fullmove = self.fullmove.checked_add(1).unwrap_or(MAX_FULLMOVE);
        }
        self.plies_from_null = 0;
        self.side_to_move = !self.side_to_move;
        self.hash ^= ZOBRIST.side();
        self.checkers = Bitboard::EMPTY;
    }

    /// Stockfish's `undo_null_move`, of either null move.
    pub fn undo_null_move(&mut self) {
        self.unmake_null_move();
    }
}
