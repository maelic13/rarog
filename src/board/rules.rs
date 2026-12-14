//! The rules around a move and a line: whether a move checks, whether it is
//! legal, and when the game is drawn.

use super::attacks::ATTACKS;
use super::bitboard::Bitboard;
use super::cuckoo::CUCKOO;
use super::geometry::{between, ray_through};
use super::make::passed_pawn_square;
use super::moves::{Move, MoveKind, UciMove};
use super::piece::{Color, Piece};
use super::square::Square;
use super::state::{AttackedBy, Board, REPETITION_REACH};
use super::zobrist::ZOBRIST;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum GameResult {
    WhiteCheckmates,
    BlackCheckmates,
    Stalemate,
    Draw,
}

impl Board {
    // ---- Checks ------------------------------------------------------------

    /// Whether a legal move gives check: the moved man from where it lands,
    /// or a slider it uncovers by leaving the line to the king.
    #[inline(always)]
    pub fn gives_check(&self, mv: Move) -> bool {
        if !mv.is_normal() {
            return self.special_gives_check(mv);
        }
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let them = !self.side_to_move();
        let state = self.state_with_checks();
        state.known_checks(self.code_on(from)).contains(to)
            || (state.known_blockers(them).contains(from)
                && !ray_through(from, to).contains(self.king_sq(them)))
    }

    #[inline(never)]
    fn special_gives_check(&self, mv: Move) -> bool {
        let us = self.side_to_move();
        let king = self.king_sq(!us);
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let mut occupied = self.occupied() ^ Bitboard::from(from);
        if mv.is_castling() {
            // Only the rook can check, along the back rank past its own king
            // or up its new file: the king and rook left the edge of the
            // board, which shields nothing.
            let (king_to, rook_to) = mv.castled_squares();
            occupied ^= Bitboard::from(to) ^ Bitboard::from(king_to) ^ Bitboard::from(rook_to);
            return ATTACKS.rook(rook_to, occupied).contains(king);
        }
        occupied |= Bitboard::from(to);
        let queens = self.pieces(us, Piece::Queen);
        let mut diagonal = self.pieces(us, Piece::Bishop) | queens;
        let mut straight = self.pieces(us, Piece::Rook) | queens;
        match mv.promotion() {
            None => {
                if ATTACKS.pawn(us, to).contains(king) {
                    return true;
                }
                occupied ^= Bitboard::from(passed_pawn_square(to));
            }
            Some(piece) => {
                if piece == Piece::Knight && ATTACKS.knight(to).contains(king) {
                    return true;
                }
                if matches!(piece, Piece::Bishop | Piece::Queen) {
                    diagonal |= Bitboard::from(to);
                }
                if matches!(piece, Piece::Rook | Piece::Queen) {
                    straight |= Bitboard::from(to);
                }
            }
        }
        (ATTACKS.bishop(king, occupied) & diagonal).any()
            || (ATTACKS.rook(king, occupied) & straight).any()
    }

    // ---- Legality ----------------------------------------------------------

    /// Whether `mv`, any 16 bits, is a legal move here.
    #[inline(always)]
    pub fn is_legal(&self, mv: Move) -> bool {
        if !mv.is_normal() {
            return self.is_listed(mv);
        }
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let us = self.side_to_move();
        let ours = self.color_occ(us);
        if !ours.contains(from) || ours.contains(to) {
            return false;
        }
        let Some((_, piece)) = self.piece_at(from) else {
            return false;
        };
        let occupied = self.occupied();
        let reaches = match piece {
            Piece::Pawn => return self.is_legal_pawn_move(from, to),
            Piece::King => {
                return ATTACKS.king(from).contains(to)
                    && !self.attacked(AttackedBy::Anything).contains(to);
            }
            Piece::Knight => ATTACKS.knight(from).contains(to),
            Piece::Bishop => ATTACKS.bishop(from, occupied).contains(to),
            Piece::Rook => ATTACKS.rook(from, occupied).contains(to),
            Piece::Queen => ATTACKS.queen(from, occupied).contains(to),
        };
        reaches && self.leaves_king_safe(from, to)
    }

    /// A pawn's push or plain capture; a move to the last rank without a
    /// promotion piece is none.
    fn is_legal_pawn_move(&self, from: Square, to: Square) -> bool {
        let us = self.side_to_move();
        if matches!(to.0 >> 3, 0 | 7) {
            return false;
        }
        let occupied = self.occupied();
        let (ahead, start) = match us {
            Color::White => (Bitboard::from(from).north(), 1),
            Color::Black => (Bitboard::from(from).south(), 6),
        };
        let pushes = if (ahead & occupied).any() {
            Bitboard::EMPTY
        } else if from.0 >> 3 == start {
            let beyond = match us {
                Color::White => ahead.north(),
                Color::Black => ahead.south(),
            };
            ahead | (beyond & !occupied)
        } else {
            ahead
        };
        let captures = ATTACKS.pawn(us, from) & self.color_occ(!us);
        (pushes | captures).contains(to) && self.leaves_king_safe(from, to)
    }

    /// Whether a man other than the king may go from `from` to `to`: it
    /// answers a check, and does not leave its king's line when pinned.
    #[inline(always)]
    fn leaves_king_safe(&self, from: Square, to: Square) -> bool {
        let us = self.side_to_move();
        let king = self.king_sq(us);
        let checkers = self.checkers();
        if checkers.any()
            && (checkers.more_than_one()
                || !(between(king, checkers.lsb()) | checkers).contains(to))
        {
            return false;
        }
        !self.blockers(us).contains(from) || ray_through(from, to).contains(king)
    }

    /// Membership in the list of legal moves: castling, en passant and
    /// promotions are few, and the generator knows their rules.
    #[cold]
    #[inline(never)]
    fn is_listed(&self, mv: Move) -> bool {
        self.generate_legal_movelist().iter().any(|&m| m == mv)
    }

    /// The legal move UCI text names, the only way from text to a move that
    /// can be played.
    pub fn legal_uci_move(&self, text: UciMove) -> Option<Move> {
        self.generate_legal_movelist()
            .iter()
            .copied()
            .find(|&mv| text.names(mv))
    }

    pub fn parse_move(&self, input: &str) -> Option<Move> {
        self.legal_uci_move(UciMove::parse(input)?)
    }

    /// Plays the legal move `input` names; whether there was one.
    pub fn play_uci(&mut self, input: &str) -> bool {
        let mv = self.parse_move(input);
        if let Some(mv) = mv {
            self.make_move(mv);
        }
        mv.is_some()
    }

    /// Whether the move takes a man: an occupied destination, or en passant.
    #[inline(always)]
    pub fn is_capture(&self, mv: Move) -> bool {
        match mv.kind() {
            MoveKind::Normal | MoveKind::Promotion => self.code_on(mv.to_sq()) != 0,
            MoveKind::EnPassant => true,
            MoveKind::Castling => false,
        }
    }

    /// Whether the side to move has a legal capture onto the en-passant
    /// square `ep`.
    pub(super) fn ep_capture_exists(&self, ep: Square) -> bool {
        let us = self.side_to_move();
        Iterator::any(
            &mut (ATTACKS.pawn(!us, ep) & self.pieces(us, Piece::Pawn)),
            |from| self.ep_capture_is_safe(us, from, ep),
        )
    }

    /// Whether `us`'s pawn on `from` may take on `ep` without uncovering a
    /// slider on its own king along the rank or a diagonal the two pawns
    /// leave.
    pub(super) fn ep_capture_is_safe(&self, us: Color, from: Square, ep: Square) -> bool {
        let king = self.king_sq(us);
        let occupied =
            (self.occupied() ^ Bitboard::from(from) ^ Bitboard::from(passed_pawn_square(ep)))
                | Bitboard::from(ep);
        let queens = self.pieces(!us, Piece::Queen);
        (ATTACKS.rook(king, occupied) & (queens | self.pieces(!us, Piece::Rook))).is_empty()
            && (ATTACKS.bishop(king, occupied) & (queens | self.pieces(!us, Piece::Bishop)))
                .is_empty()
    }

    // ---- Draws -------------------------------------------------------------

    /// The search's draw at `ply` plies from the root: fifty moves without a
    /// capture or pawn move, unless the last of them mates, or a repetition.
    /// Dead material is asked apart ([`Board::is_dead_material`]).
    #[inline(always)]
    pub fn is_draw(&self, ply: i32) -> bool {
        self.is_fifty_move_draw() || self.is_repetition(ply)
    }

    #[inline(always)]
    fn is_fifty_move_draw(&self) -> bool {
        self.halfmove_clock() >= 100 && (!self.is_in_check() || self.has_legal_move())
    }

    #[cold]
    #[inline(never)]
    pub fn has_legal_move(&self) -> bool {
        self.count_legal() != 0
    }

    /// No pawn, rook or queen, and: three men or fewer; a minor each, unless
    /// a king stands in a corner, where a mate can still be forced; or two
    /// bishops on one side that stand on squares of one colour.
    pub fn is_dead_material(&self) -> bool {
        let heavy = self.pieces_of(Piece::Pawn)
            | self.pieces_of(Piece::Rook)
            | self.pieces_of(Piece::Queen);
        if heavy.any() {
            return false;
        }
        let men = self.occupied_count();
        if men != 4 {
            return men < 4;
        }
        let minors = !self.pieces_of(Piece::King) & self.color_occ(Color::White);
        if minors.count() == 1 {
            const CORNERS: Bitboard = Bitboard(0x8100_0000_0000_0081);
            return (self.pieces_of(Piece::King) & CORNERS).is_empty();
        }
        const ONE_SQUARE_COLOUR: Bitboard = Bitboard(0x55AA_55AA_55AA_55AA);
        self.pieces_of(Piece::Knight).is_empty()
            && (self.pieces_of(Piece::Bishop) & ONE_SQUARE_COLOUR).count() != 1
    }

    /// Plies back to the last capture, pawn move, null move or set-up, as
    /// seen from `back` plies ago.
    #[inline(always)]
    fn reversible_plies(&self, back: usize) -> usize {
        let state = self.state();
        (state.rule50.min(state.since_null) as usize)
            .saturating_sub(back)
            .min(REPETITION_REACH)
    }

    /// How far back this position could have occurred before.
    #[inline(always)]
    pub fn repetition_window(&self) -> usize {
        self.reversible_plies(0)
    }

    /// Plies back to the nearest earlier occurrence of the position `back`
    /// plies ago.
    #[inline(always)]
    fn last_occurrence(&self, back: usize) -> Option<usize> {
        let window = self.reversible_plies(back);
        let key = self.key_back(back);
        let mut plies = 4;
        while plies <= window {
            if self.key_back(back + plies) == key {
                return Some(plies);
            }
            plies += 2;
        }
        None
    }

    /// A repetition inside the search, fewer than `ply` plies back, or of a
    /// position that had itself occurred before.
    #[inline(always)]
    pub fn is_repetition(&self, ply: i32) -> bool {
        self.last_occurrence(0).is_some_and(|plies| {
            crate::infra::to_i32(plies) < ply || self.last_occurrence(plies).is_some()
        })
    }

    /// Whether any position since the last capture, pawn move or null move
    /// had occurred before.
    pub fn has_repeated(&self) -> bool {
        (0..=self.repetition_window().saturating_sub(4))
            .any(|back| self.last_occurrence(back).is_some())
    }

    /// The same past null moves, which the game never has: a winning side
    /// that has already repeated must make progress by distance to zeroing.
    pub(crate) fn has_repetition_since_zeroing(&self) -> bool {
        let window = (self.halfmove_clock() as usize)
            .min(self.ply)
            .min(REPETITION_REACH);
        (0..=window.saturating_sub(4)).any(|newer| {
            (newer + 4..=window)
                .step_by(2)
                .any(|older| self.key_back(older) == self.key_back(newer))
        })
    }

    /// Whether the side to move has a reversible move to a position that
    /// [`Board::is_repetition`] would call one at `ply`, found from the keys
    /// without generating a move.
    #[inline(always)]
    pub fn upcoming_repetition(&self, ply: i32) -> bool {
        let window = self.repetition_window();
        if window < 3 {
            return false;
        }
        let key = self.hash();
        let side = ZOBRIST.side();
        // The opponent's moves since the position `plies` back cancel exactly
        // when `other` is 0; what is left is then one move of ours.
        let mut other = key ^ self.key_back(1) ^ side;
        let mut plies = 3;
        while plies <= window {
            other ^= self.key_back(plies - 1) ^ self.key_back(plies) ^ side;
            if other == 0
                && let Some((from, to)) = CUCKOO.reversible_move(key ^ self.key_back(plies))
                && (between(from, to) & self.occupied()).is_empty()
                && (crate::infra::to_i32(plies) < ply || self.last_occurrence(plies).is_some())
            {
                return true;
            }
            plies += 2;
        }
        false
    }

    /// Whether distance to zeroing is distance to mate here: no pawns, and
    /// three men, or four with neither queen nor rook.
    pub(crate) fn dtz_is_dtm(&self) -> bool {
        let heavy = self.pieces_of(Piece::Queen) | self.pieces_of(Piece::Rook);
        let men = self.occupied_count();
        self.pieces_of(Piece::Pawn).is_empty() && (men == 3 || (men == 4 && heavy.is_empty()))
    }

    /// The game's result by the laws: mate, stalemate, fifty moves, a third
    /// occurrence, or material no sequence of moves can mate with.
    pub fn game_result(&self) -> Option<GameResult> {
        let stuck = !self.has_legal_move();
        if stuck && self.is_in_check() {
            return Some(match self.side_to_move() {
                Color::White => GameResult::BlackCheckmates,
                Color::Black => GameResult::WhiteCheckmates,
            });
        }
        let third_occurrence = self
            .last_occurrence(0)
            .is_some_and(|plies| self.last_occurrence(plies).is_some());
        if self.halfmove_clock() >= 100 || third_occurrence || self.cannot_be_mated() {
            Some(GameResult::Draw)
        } else {
            stuck.then_some(GameResult::Stalemate)
        }
    }

    /// Bare kings, a lone minor, or bishops alone on squares of one colour.
    fn cannot_be_mated(&self) -> bool {
        const LIGHT: Bitboard = Bitboard(0x55AA_55AA_55AA_55AA);
        let heavy = self.pieces_of(Piece::Pawn)
            | self.pieces_of(Piece::Rook)
            | self.pieces_of(Piece::Queen);
        let (knights, bishops) = (self.pieces_of(Piece::Knight), self.pieces_of(Piece::Bishop));
        heavy.is_empty()
            && ((knights | bishops).count() <= 1
                || (knights.is_empty()
                    && ((bishops & LIGHT).is_empty() || (bishops & !LIGHT).is_empty())))
    }
}
