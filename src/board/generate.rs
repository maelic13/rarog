//! Legal move generation.
//!
//! The order of the moves is part of the search, not an implementation
//! detail: a picker that sorts stably, or only in part, leaves ties and its
//! unsorted tail in it. `tests/fixtures/move_order.tsv` pins it. Squares are
//! visited lowest first throughout:
//!
//! 1. pawns: single pushes, then double pushes; then, from the seventh rank,
//!    promotions capturing "up-right" (White north-east, Black south-west),
//!    capturing "up-left" (White north-west, Black south-east), then pushing;
//!    then plain captures up-right, up-left, and en passant by capturing
//!    pawn. Both colours so list the captures along their a1-h8 diagonal
//!    first. A promotion lists queen, rook, bishop, knight;
//! 2. knights, then bishops, rooks and queens, each type's unpinned men
//!    before its pinned ones;
//! 3. the king; then castling, kingside first.
//!
//! The capture stage holds the captures and, of a promoting push, the queen
//! alone; the quiet stage holds the rest. In check there is one list, each
//! man's answers together, and in double check it holds only king moves. The
//! full list is the answers in check, else the captures followed by the
//! quiets.
//!
//! The generators append, so a caller can keep earlier moves.

use super::attacks::ATTACKS;
use super::bitboard::Bitboard;
use super::geometry::{between, ray_through};
use super::moves::{Move, MoveCounter, MoveList, MoveSink, MoveWriter};
use super::piece::{CastlingRights, Color, Piece};
use super::square::Square;
use super::state::Board;

/// Which list a generation pass produces.
const CAPTURES: u8 = 0;
const QUIETS: u8 = 1;
/// In check: both together.
const EVASIONS: u8 = 2;

/// Moves written at a time: a man has few captures and more quiets.
const CAPTURE_STRIDE: usize = 2;
const QUIET_STRIDE: usize = 4;

impl Board {
    /// Appends the captures and queen promotions. Not in check.
    #[inline(always)]
    pub fn generate_captures(&self, moves: &mut MoveList) {
        debug_assert!(!self.is_in_check(), "captures generated in check");
        self.append::<CAPTURES, CAPTURE_STRIDE>(moves);
    }

    /// Appends the moves the capture stage leaves: quiet moves, pushes that
    /// promote to less than a queen, castling. Not in check.
    #[inline(always)]
    pub fn generate_quiets(&self, moves: &mut MoveList) {
        debug_assert!(!self.is_in_check(), "quiets generated in check");
        self.append::<QUIETS, QUIET_STRIDE>(moves);
    }

    /// Appends the moves out of check.
    #[inline(always)]
    pub fn generate_evasions(&self, moves: &mut MoveList) {
        debug_assert!(self.is_in_check(), "evasions generated out of check");
        self.append::<EVASIONS, CAPTURE_STRIDE>(moves);
    }

    /// Appends every legal move.
    pub fn generate_all(&self, moves: &mut MoveList) {
        if self.is_in_check() {
            self.generate_evasions(moves);
        } else {
            self.generate_captures(moves);
            self.generate_quiets(moves);
        }
    }

    /// Every legal move, for callers off the hot path.
    pub fn generate_legal_movelist(&self) -> MoveList {
        let mut moves = MoveList::new();
        self.generate_all(&mut moves);
        moves
    }

    pub fn generate_legal_moves(&self) -> Vec<Move> {
        self.generate_legal_movelist().as_slice().to_vec()
    }

    /// How many legal moves there are, without writing them.
    pub fn count_legal(&self) -> usize {
        let mut count = MoveCounter::default();
        if self.is_in_check() {
            self.generate::<EVASIONS, CAPTURE_STRIDE>(&mut count);
        } else {
            self.generate::<CAPTURES, CAPTURE_STRIDE>(&mut count);
            self.generate::<QUIETS, QUIET_STRIDE>(&mut count);
        }
        count.0
    }

    /// The leaves of the legal move tree `depth` plies deep.
    pub fn perft(&mut self, depth: u32) -> u64 {
        match depth {
            0 => 1,
            1 => self.count_legal() as u64,
            _ => {
                let moves = self.generate_legal_movelist();
                let mut leaves = 0;
                for &mv in &moves {
                    self.make_move(mv);
                    leaves += self.perft(depth - 1);
                    self.unmake_move(mv);
                }
                leaves
            }
        }
    }

    #[inline(always)]
    fn append<const STAGE: u8, const STRIDE: usize>(&self, moves: &mut MoveList) {
        crate::diag_count!(board_generations);
        let mut writer = MoveWriter::append(moves);
        self.generate::<STAGE, STRIDE>(&mut writer);
        writer.finish();
    }

    #[inline(always)]
    fn generate<const STAGE: u8, const STRIDE: usize>(&self, sink: &mut impl MoveSink) {
        match self.side_to_move() {
            Color::White => self.generate_for::<STAGE, STRIDE, true>(sink),
            Color::Black => self.generate_for::<STAGE, STRIDE, false>(sink),
        }
    }

    /// One stage's moves in the module's order, `WHITE` to move.
    #[inline(always)]
    fn generate_for<const STAGE: u8, const STRIDE: usize, const WHITE: bool>(
        &self,
        sink: &mut impl MoveSink,
    ) {
        let us = if WHITE { Color::White } else { Color::Black };
        let king = self.king_sq(us);
        let checkers = self.checkers();
        let stage = match STAGE {
            CAPTURES => self.color_occ(!us),
            QUIETS => !self.occupied(),
            _ => !self.color_occ(us),
        };

        // Two checks leave only the king a move.
        if STAGE != EVASIONS || !checkers.more_than_one() {
            let pinned = self.blockers(us) & self.color_occ(us);
            // In check, a man must land between the king and the checker or
            // take it.
            let targets = if STAGE == EVASIONS {
                between(king, checkers.lsb()) | checkers
            } else {
                stage
            };
            self.pawn_moves::<STAGE, STRIDE, WHITE>(pinned, targets, sink);
            // A pinned knight never moves.
            for from in self.pieces(us, Piece::Knight) & !pinned {
                man_moves::<STRIDE>(from, ATTACKS.knight(from) & targets, sink);
            }
            let occupied = self.occupied();
            let lines = Lines {
                king,
                pinned,
                targets,
            };
            let bishops = self.pieces(us, Piece::Bishop);
            lines.slider_moves::<STRIDE>(bishops, |sq| ATTACKS.bishop(sq, occupied), sink);
            let rooks = self.pieces(us, Piece::Rook);
            lines.slider_moves::<STRIDE>(rooks, |sq| ATTACKS.rook(sq, occupied), sink);
            let queens = self.pieces(us, Piece::Queen);
            lines.slider_moves::<STRIDE>(queens, |sq| ATTACKS.queen(sq, occupied), sink);
        }

        let steps = ATTACKS.king(king) & stage;
        if steps.any() {
            man_moves::<STRIDE>(king, self.safe_for_king(us, steps), sink);
        }
        if STAGE == QUIETS {
            self.castling_moves::<WHITE>(sink);
        }
    }

    /// Those of `squares` the enemy does not attack with `us`'s king off the
    /// board.
    #[inline(always)]
    fn safe_for_king(&self, us: Color, squares: Bitboard) -> Bitboard {
        if let Some(attacked) = self.attacked_if_known() {
            return squares & !attacked;
        }
        // What the king and the pawns guard, at once; the rest a square at a
        // time.
        let pawns = self.pieces(!us, Piece::Pawn);
        let by_pawns = match us {
            Color::White => pawns.south_east() | pawns.south_west(),
            Color::Black => pawns.north_east() | pawns.north_west(),
        };
        let squares = squares & !(ATTACKS.king(self.king_sq(!us)) | by_pawns);
        let occupied = self.occupied() ^ Bitboard::from(self.king_sq(us));
        let mut safe = squares;
        for sq in squares {
            if self.is_attacked(sq, !us, occupied) {
                safe ^= Bitboard::from(sq);
            }
        }
        safe
    }

    #[inline(always)]
    fn castling_moves<const WHITE: bool>(&self, sink: &mut impl MoveSink) {
        let (us, king, kingside, queenside, rank) = if WHITE {
            (
                Color::White,
                Square::E1,
                CastlingRights::WHITE_KINGSIDE,
                CastlingRights::WHITE_QUEENSIDE,
                0,
            )
        } else {
            (
                Color::Black,
                Square::E8,
                CastlingRights::BLACK_KINGSIDE,
                CastlingRights::BLACK_QUEENSIDE,
                56,
            )
        };
        let rights = self.castling();
        if !rights.has(kingside) && !rights.has(queenside) {
            return;
        }
        // The squares between king and rook, and those the king crosses.
        let sides = [
            (kingside, 0x60_u64, 0x60_u64, 7),
            (queenside, 0x0E, 0x0C, 0),
        ];
        for (right, empty, path, rook) in sides {
            let path = Bitboard(path << rank);
            if rights.has(right)
                && (self.occupied() & Bitboard(empty << rank)).is_empty()
                && self.safe_for_king(us, path) == path
            {
                sink.one(Move::castling(king, Square(rank + rook)));
            }
        }
    }

    /// The pawns' moves. In check `targets` is the squares that answer it.
    #[inline(always)]
    fn pawn_moves<const STAGE: u8, const STRIDE: usize, const WHITE: bool>(
        &self,
        pinned: Bitboard,
        targets: Bitboard,
        sink: &mut impl MoveSink,
    ) {
        let (us, rank7, rank3, up, up_right, up_left): (_, _, _, i16, i16, i16) = if WHITE {
            (Color::White, Bitboard::RANK_7, Bitboard::RANK_3, 8, 9, 7)
        } else {
            (Color::Black, Bitboard::RANK_2, Bitboard::RANK_6, -8, -9, -7)
        };
        let forward = |bb: Bitboard| if WHITE { bb.north() } else { bb.south() };
        let to_right = |bb: Bitboard| {
            if WHITE {
                bb.north_east()
            } else {
                bb.south_west()
            }
        };
        let to_left = |bb: Bitboard| {
            if WHITE {
                bb.north_west()
            } else {
                bb.south_east()
            }
        };
        let pawns = self.pieces(us, Piece::Pawn);
        let empty = !self.occupied();
        let enemies = if STAGE == EVASIONS {
            self.checkers()
        } else {
            self.color_occ(!us)
        };

        // A pinned pawn pushes only on its king's file and captures only
        // along the diagonal it shares with the king.
        let (mut pushers, mut right, mut left) = (pawns, pawns, pawns);
        if (pawns & pinned).any() {
            let king = self.king_sq(us);
            pushers &= !pinned | file_through(king);
            right &= !pinned | diagonal_through(king);
            left &= !pinned | anti_diagonal_through(king);
        }

        if STAGE != CAPTURES {
            let mut single = forward(pushers & !rank7) & empty;
            let mut double = forward(single & rank3) & empty;
            if STAGE == EVASIONS {
                single &= targets;
                double &= targets;
            }
            sink.run::<STRIDE>(single, |to| from_behind(to, up));
            sink.run::<STRIDE>(double, |to| from_behind(to, 2 * up));
        }

        if (pawns & rank7).any() {
            if STAGE != QUIETS {
                promotions::<true, true>(to_right(right & rank7) & enemies, up_right, sink);
                promotions::<true, true>(to_left(left & rank7) & enemies, up_left, sink);
            }
            let mut pushes = forward(pushers & rank7) & empty;
            if STAGE == EVASIONS {
                pushes &= targets;
            }
            match STAGE {
                CAPTURES => promotions::<true, false>(pushes, up, sink),
                QUIETS => promotions::<false, true>(pushes, up, sink),
                _ => promotions::<true, true>(pushes, up, sink),
            }
        }

        if STAGE != QUIETS {
            sink.run::<STRIDE>(to_right(right & !rank7) & enemies, |to| {
                from_behind(to, up_right)
            });
            sink.run::<STRIDE>(to_left(left & !rank7) & enemies, |to| {
                from_behind(to, up_left)
            });
            if let Some(ep) = self.ep_square() {
                self.en_passant_moves(us, pawns, ep, sink);
            }
        }
    }

    /// En passant captures by capturing pawn. The board records the square
    /// only when some capture onto it is legal, but not every capturer's need
    /// be, so each is tested.
    #[inline(never)]
    fn en_passant_moves(&self, us: Color, pawns: Bitboard, ep: Square, sink: &mut impl MoveSink) {
        let them = !us;
        // A check by a knight, or by a pawn other than the one to be taken,
        // is not answered here; the test below covers the sliders.
        let other_leapers = (self.pieces(them, Piece::Knight) | self.pieces(them, Piece::Pawn))
            & !Bitboard::from(super::make::passed_pawn_square(ep));
        if (self.checkers() & other_leapers).any() {
            return;
        }
        for from in ATTACKS.pawn(them, ep) & pawns {
            if self.ep_capture_is_safe(us, from, ep) {
                sink.one(Move::en_passant(from, ep));
            }
        }
    }
}

/// The moves of the man on `from` to each of `targets`.
#[inline(always)]
fn man_moves<const STRIDE: usize>(from: Square, targets: Bitboard, sink: &mut impl MoveSink) {
    let origin = u16::from(from.0) << 6;
    sink.run::<STRIDE>(targets, |to| origin | to);
}

/// What limits a side's sliders.
struct Lines {
    king: Square,
    pinned: Bitboard,
    targets: Bitboard,
}

impl Lines {
    /// The moves of `men`, all of one type: the free ones, then the pinned
    /// ones, which keep to their king's line.
    #[inline(always)]
    fn slider_moves<const STRIDE: usize>(
        &self,
        men: Bitboard,
        reach: impl Fn(Square) -> Bitboard,
        sink: &mut impl MoveSink,
    ) {
        for from in men & !self.pinned {
            man_moves::<STRIDE>(from, reach(from) & self.targets, sink);
        }
        for from in men & self.pinned {
            let line = ray_through(self.king, from);
            man_moves::<STRIDE>(from, reach(from) & line & self.targets, sink);
        }
    }
}

/// A move onto `to` by the pawn `step` squares behind it.
#[inline(always)]
fn from_behind(to: u16, step: i16) -> u16 {
    to.wrapping_add_signed(-step) << 6 | to
}

#[inline(always)]
fn promotions<const QUEEN: bool, const LESSER: bool>(
    targets: Bitboard,
    step: i16,
    sink: &mut impl MoveSink,
) {
    for to in targets {
        let from = Move(from_behind(u16::from(to.0), step)).from_sq();
        if QUEEN {
            sink.one(Move::promotion_to(from, to, Piece::Queen));
        }
        if LESSER {
            sink.one(Move::promotion_to(from, to, Piece::Rook));
            sink.one(Move::promotion_to(from, to, Piece::Bishop));
            sink.one(Move::promotion_to(from, to, Piece::Knight));
        }
    }
}

#[inline(always)]
fn file_through(sq: Square) -> Bitboard {
    Bitboard(Bitboard::FILE_A.0 << (sq.0 & 7))
}

/// The a1-h8 diagonal through `sq`.
#[inline(always)]
fn diagonal_through(sq: Square) -> Bitboard {
    const A1_H8: u64 = 0x8040_2010_0804_0201;
    let shift = 8 * (i16::from(sq.0 & 7) - i16::from(sq.0 >> 3));
    Bitboard(if shift >= 0 {
        A1_H8 >> shift
    } else {
        A1_H8 << -shift
    })
}

/// The a8-h1 diagonal through `sq`.
#[inline(always)]
fn anti_diagonal_through(sq: Square) -> Bitboard {
    const A8_H1: u64 = 0x0102_0408_1020_4080;
    let shift = 8 * (i16::from(sq.0 & 7) + i16::from(sq.0 >> 3) - 7);
    Bitboard(if shift >= 0 {
        A8_H1 << shift
    } else {
        A8_H1 >> -shift
    })
}
