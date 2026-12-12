//! Legal move generation in four kinds whose emission order is a contract.
//!
//! A move picker that sorts stably, or only partially, leaves ties and its
//! unsorted tail in generation order, so the order below is part of the
//! search, not an implementation detail. It is Stockfish's (`movegen.cpp`
//! at `feb944e2`), which the search being rebuilt is compared with node for
//! node; `tests/fixtures/sf_move_order.tsv` pins it. Squares are always
//! visited lowest first.
//!
//! Captures, quiets and evasions (single check), in this order:
//! 1. pawns: single pushes, then double pushes (quiets, evasions); then, from
//!    the seventh rank, promotions capturing "up-right" (White north-east,
//!    Black south-west), capturing "up-left" (White north-west, Black
//!    south-east), then pushing; then plain captures up-right, up-left, and en
//!    passant by capturing pawn (captures, evasions). Every set is ordered by
//!    destination, pinned pawns merged in through per-direction pin masks.
//!    Promotion pieces: captures list Q R B N for a capturing promotion and Q
//!    alone for a push; quiets list R B N for a push and nothing for a
//!    capture; evasions list Q R B N for both;
//! 2. knights, then bishops, rooks and queens, each type's unpinned pieces
//!    before its pinned ones;
//! 3. the king;
//! 4. castling, kingside first (quiets only).
//!
//! In double check an evasion list holds only king moves. The full list is
//! the evasions in check, else the captures followed by the quiets.
//!
//! Every function appends to `moves`, so a caller can keep earlier entries.

use super::super::attacks::ATTACKS;
use super::super::bitboard::Bitboard;
use super::super::board::Board;
use super::super::geometry::{between, ray_through};
use super::super::moves::{
    CAPTURE, DOUBLE_PUSH, EN_PASSANT, MoveList, PROMO_BISHOP, PROMO_CAPTURE_BISHOP,
    PROMO_CAPTURE_KNIGHT, PROMO_CAPTURE_QUEEN, PROMO_CAPTURE_ROOK, PROMO_KNIGHT, PROMO_QUEEN,
    PROMO_ROOK, QUIET,
};
use super::super::piece::{Color, Piece};
use super::super::square::Square;
use super::{Move, MoveSink, compute_pinned, emit_king_targets, gen_castling};
use crate::infra;

#[cfg(test)]
mod tests;

/// Which list a generation pass produces.
const CAPTURES: u8 = 0;
const QUIETS: u8 = 1;
const EVASIONS: u8 = 2;

/// Append the legal captures and queen promotions. The side to move must
/// not be in check.
pub(crate) fn generate_captures(board: &Board, moves: &mut MoveList) {
    debug_assert!(board.checkers().is_empty(), "captures generated in check");
    let pinned = quiet_position_blockers(board);
    let mut cursor = moves.append_cursor();
    generate::<CAPTURES, _>(board, pinned, &mut cursor);
    cursor.finish();
}

/// Append the legal non-captures: quiet moves, rook, bishop and knight push
/// promotions, castling. The side to move must not be in check.
pub(crate) fn generate_quiets(board: &Board, moves: &mut MoveList) {
    debug_assert!(board.checkers().is_empty(), "quiets generated in check");
    let pinned = quiet_position_blockers(board);
    let mut cursor = moves.append_cursor();
    generate::<QUIETS, _>(board, pinned, &mut cursor);
    cursor.finish();
}

/// Append the legal moves out of check. The side to move must be in check.
pub(crate) fn generate_evasions(board: &Board, moves: &mut MoveList) {
    debug_assert!(board.checkers().any(), "evasions generated out of check");
    let pinned = evasion_blockers(board);
    let mut cursor = moves.append_cursor();
    generate::<EVASIONS, _>(board, pinned, &mut cursor);
    cursor.finish();
}

/// Append every legal move: the evasions in check, else the captures
/// followed by the quiets.
pub(crate) fn generate_all(board: &Board, moves: &mut MoveList) {
    let mut cursor = moves.append_cursor();
    if board.checkers().any() {
        generate::<EVASIONS, _>(board, evasion_blockers(board), &mut cursor);
    } else {
        let pinned = quiet_position_blockers(board);
        generate::<CAPTURES, _>(board, pinned, &mut cursor);
        generate::<QUIETS, _>(board, pinned, &mut cursor);
    }
    cursor.finish();
}

/// Our pieces that alone stand between our king and an enemy slider, when
/// the side to move is not in check: then they are exactly the pinned pieces.
#[inline(always)]
fn quiet_position_blockers(board: &Board) -> Bitboard {
    let us = board.side_to_move();
    compute_pinned(board, board.king_sq(us), us, !us)
}

/// Our pieces that alone stand between our king and an enemy slider, the
/// other enemy sliders on its line left out of the count.
///
/// Out of check this is the pinned set. In check by a slider it also holds a
/// piece of ours standing behind the checker with another enemy slider of
/// the same line behind it: such a piece moves only along that line here,
/// which leaves its legal moves unchanged (every square that answers the
/// check is on the line) but makes it a pinned piece in the emission order.
fn evasion_blockers(board: &Board) -> Bitboard {
    let us = board.side_to_move();
    let them = !us;
    let king_sq = board.king_sq(us);
    let atk = &ATTACKS;
    let snipers = (atk.rook(king_sq, Bitboard::EMPTY)
        & (board.pieces(them, Piece::Rook) | board.pieces(them, Piece::Queen)))
        | (atk.bishop(king_sq, Bitboard::EMPTY)
            & (board.pieces(them, Piece::Bishop) | board.pieces(them, Piece::Queen)));
    let occupancy = board.occupied() ^ snipers;
    let mut blockers = Bitboard::EMPTY;
    for sniper in snipers {
        let between_them = between(king_sq, sniper) & occupancy;
        if between_them.any() && !between_them.more_than_one() {
            blockers |= between_them;
        }
    }
    blockers & board.color_occ(us)
}

/// One kind's moves in contract order. `pinned` is the blocker set the kind
/// requires ([`quiet_position_blockers`] or [`evasion_blockers`]).
#[inline(always)]
fn generate<const KIND: u8, S: MoveSink>(board: &Board, pinned: Bitboard, moves: &mut S) {
    let us = board.side_to_move();
    let king_sq = board.king_sq(us);
    let checkers = board.checkers();
    let our_occ = board.color_occ(us);
    let their_occ = board.color_occ(!us);
    let all_occ = board.occupied();

    if KIND != EVASIONS || !checkers.more_than_one() {
        let target = match KIND {
            EVASIONS => between(king_sq, checkers.lsb()) | checkers,
            CAPTURES => their_occ,
            _ => !all_occ,
        };
        match us {
            Color::White => pawn_moves::<KIND, true, S>(board, pinned, king_sq, target, moves),
            Color::Black => pawn_moves::<KIND, false, S>(board, pinned, king_sq, target, moves),
        }
        piece_moves::<KIND, KNIGHT, S>(board, pinned, king_sq, target, their_occ, moves);
        piece_moves::<KIND, BISHOP, S>(board, pinned, king_sq, target, their_occ, moves);
        piece_moves::<KIND, ROOK, S>(board, pinned, king_sq, target, their_occ, moves);
        piece_moves::<KIND, QUEEN, S>(board, pinned, king_sq, target, their_occ, moves);
    }

    let king_steps = ATTACKS.king(king_sq);
    match KIND {
        CAPTURES => emit_king_targets::<true, false, S>(
            board,
            king_sq,
            king_steps & their_occ,
            their_occ,
            None,
            moves,
        ),
        QUIETS => emit_king_targets::<false, true, S>(
            board,
            king_sq,
            king_steps & !all_occ,
            their_occ,
            None,
            moves,
        ),
        _ => emit_king_targets::<true, true, S>(
            board,
            king_sq,
            king_steps & !our_occ,
            their_occ,
            None,
            moves,
        ),
    }

    if KIND == QUIETS {
        gen_castling(board, us, !us, all_occ, moves);
    }
}

// -----------------------------------------------------------------------
// Pawns
// -----------------------------------------------------------------------

/// The square `delta` steps (in square indices) behind `to`.
#[inline(always)]
fn behind(to: Square, delta: i16) -> Square {
    Square(infra::to_u8(i16::from(to.0) - delta))
}

/// The file through `sq`.
#[inline(always)]
fn file_mask(sq: Square) -> Bitboard {
    Bitboard(Bitboard::FILE_A.0 << (sq.0 & 7))
}

/// The a1-h8 diagonal through `sq`.
#[inline(always)]
fn diagonal_mask(sq: Square) -> Bitboard {
    const A1_H8: u64 = 0x8040_2010_0804_0201;
    let file = i16::from(sq.0 & 7);
    let rank = i16::from(sq.0 >> 3);
    let shift = 8 * (file - rank);
    Bitboard(if shift >= 0 {
        A1_H8 >> shift
    } else {
        A1_H8 << -shift
    })
}

/// The a8-h1 diagonal through `sq`.
#[inline(always)]
fn anti_diagonal_mask(sq: Square) -> Bitboard {
    const A8_H1: u64 = 0x0102_0408_1020_4080;
    let sum = i16::from(sq.0 & 7) + i16::from(sq.0 >> 3);
    let shift = 8 * (sum - 7);
    Bitboard(if shift >= 0 {
        A8_H1 << shift
    } else {
        A8_H1 >> -shift
    })
}

/// Pawn moves of one kind. `WHITE` names the side to move; "up-right" is
/// White's north-east and Black's south-west, "up-left" White's north-west
/// and Black's south-east, so both colours list their a1-h8 diagonal
/// captures first.
#[inline(always)]
fn pawn_moves<const KIND: u8, const WHITE: bool, S: MoveSink>(
    board: &Board,
    pinned: Bitboard,
    king_sq: Square,
    target: Bitboard,
    moves: &mut S,
) {
    let (us, rank7, rank3, up, up_right, up_left) = if WHITE {
        (Color::White, Bitboard::RANK_7, Bitboard::RANK_3, 8, 9, 7)
    } else {
        (Color::Black, Bitboard::RANK_2, Bitboard::RANK_6, -8, -9, -7)
    };
    let shift_up = |bb: Bitboard| if WHITE { bb.north() } else { bb.south() };
    let shift_up_right = |bb: Bitboard| {
        if WHITE {
            bb.north_east()
        } else {
            bb.south_west()
        }
    };
    let shift_up_left = |bb: Bitboard| {
        if WHITE {
            bb.north_west()
        } else {
            bb.south_east()
        }
    };

    let pawns = board.pieces(us, Piece::Pawn);
    let empty = !board.occupied();
    let enemies = if KIND == EVASIONS {
        board.checkers()
    } else {
        board.color_occ(!us)
    };
    let on_seventh = pawns & rank7;
    let below_seventh = pawns & !rank7;

    // A pinned pawn may push only on the king's file and capture only along
    // the diagonal through the king that the capture follows.
    let (pushable, can_capture_right, can_capture_left) = if (pawns & pinned).is_empty() {
        (Bitboard::FULL, Bitboard::FULL, Bitboard::FULL)
    } else {
        let free = !pinned;
        (
            free | file_mask(king_sq),
            free | diagonal_mask(king_sq),
            free | anti_diagonal_mask(king_sq),
        )
    };

    if KIND != CAPTURES {
        let mut single = shift_up(below_seventh & pushable) & empty;
        let mut double = shift_up(single & rank3) & empty;
        if KIND == EVASIONS {
            single &= target;
            double &= target;
        }
        for to in single {
            moves.push_move(Move::new(behind(to, up), to, QUIET));
        }
        for to in double {
            moves.push_move(Move::new(behind(to, 2 * up), to, DOUBLE_PUSH));
        }
    }

    if on_seventh.any() {
        if KIND != QUIETS {
            for to in shift_up_right(on_seventh & can_capture_right) & enemies {
                capture_promotions::<KIND, S>(behind(to, up_right), to, moves);
            }
            for to in shift_up_left(on_seventh & can_capture_left) & enemies {
                capture_promotions::<KIND, S>(behind(to, up_left), to, moves);
            }
        }
        let mut pushes = shift_up(on_seventh & pushable) & empty;
        if KIND == EVASIONS {
            pushes &= target;
        }
        for to in pushes {
            push_promotions::<KIND, S>(behind(to, up), to, moves);
        }
    }

    if KIND != QUIETS {
        for to in shift_up_right(below_seventh & can_capture_right) & enemies {
            moves.push_move(Move::new(behind(to, up_right), to, CAPTURE));
        }
        for to in shift_up_left(below_seventh & can_capture_left) & enemies {
            moves.push_move(Move::new(behind(to, up_left), to, CAPTURE));
        }

        if let Some(ep_sq) = board.ep_square() {
            en_passant::<KIND, WHITE, S>(
                board,
                below_seventh,
                can_capture_right,
                can_capture_left,
                ep_sq,
                moves,
            );
        }
    }
}

/// En passant captures by capturing pawn. The board records an en passant
/// square only when some capture onto it is legal, but not every capturer's
/// need be (one may uncover its king along the rank the two pawns leave), so
/// each is tested.
#[inline(never)]
fn en_passant<const KIND: u8, const WHITE: bool, S: MoveSink>(
    board: &Board,
    below_seventh: Bitboard,
    can_capture_right: Bitboard,
    can_capture_left: Bitboard,
    ep_sq: Square,
    moves: &mut S,
) {
    let us = if WHITE { Color::White } else { Color::Black };
    let ep = Bitboard::from(ep_sq);
    let (from_right, from_left, captured) = if WHITE {
        (ep.south_west(), ep.south_east(), behind(ep_sq, 8))
    } else {
        (ep.north_east(), ep.north_west(), behind(ep_sq, -8))
    };
    // A knight or a pawn other than the captured one giving check is not
    // answered by any en passant capture; the slider test below covers the rest.
    let them = !us;
    let unanswered = if KIND == EVASIONS {
        board.checkers()
            & (board.pieces(them, Piece::Knight) | board.pieces(them, Piece::Pawn))
            & !Bitboard::from(captured)
    } else {
        Bitboard::EMPTY
    };
    if unanswered.any() {
        return;
    }
    let capturers =
        below_seventh & ((can_capture_right & from_right) | (can_capture_left & from_left));
    for from in capturers {
        if board.ep_capture_is_legal(us, from, ep_sq, captured) {
            moves.push_move(Move::new(from, ep_sq, EN_PASSANT));
        }
    }
}

/// The promotions of a pawn capturing onto `to`, in contract order.
#[inline(always)]
fn capture_promotions<const KIND: u8, S: MoveSink>(from: Square, to: Square, moves: &mut S) {
    // Quiets hold no capture; captures and evasions list every piece.
    if KIND != QUIETS {
        moves.push_move(Move::new(from, to, PROMO_CAPTURE_QUEEN));
        moves.push_move(Move::new(from, to, PROMO_CAPTURE_ROOK));
        moves.push_move(Move::new(from, to, PROMO_CAPTURE_BISHOP));
        moves.push_move(Move::new(from, to, PROMO_CAPTURE_KNIGHT));
    }
}

/// The promotions of a pawn pushing onto `to`: the queen with the captures,
/// the rest with the quiets, all four in an evasion list.
#[inline(always)]
fn push_promotions<const KIND: u8, S: MoveSink>(from: Square, to: Square, moves: &mut S) {
    if KIND != QUIETS {
        moves.push_move(Move::new(from, to, PROMO_QUEEN));
    }
    if KIND != CAPTURES {
        moves.push_move(Move::new(from, to, PROMO_ROOK));
        moves.push_move(Move::new(from, to, PROMO_BISHOP));
        moves.push_move(Move::new(from, to, PROMO_KNIGHT));
    }
}

// -----------------------------------------------------------------------
// Knights, bishops, rooks, queens
// -----------------------------------------------------------------------

const KNIGHT: u8 = Piece::Knight as u8;
const BISHOP: u8 = Piece::Bishop as u8;
const ROOK: u8 = Piece::Rook as u8;
const QUEEN: u8 = Piece::Queen as u8;

#[inline(always)]
fn piece_moves<const KIND: u8, const PIECE: u8, S: MoveSink>(
    board: &Board,
    pinned: Bitboard,
    king_sq: Square,
    target: Bitboard,
    their_occ: Bitboard,
    moves: &mut S,
) {
    let us = board.side_to_move();
    let piece = match PIECE {
        KNIGHT => Piece::Knight,
        BISHOP => Piece::Bishop,
        ROOK => Piece::Rook,
        _ => Piece::Queen,
    };
    let all_occ = board.occupied();
    let atk = &ATTACKS;
    let attacks = |from: Square| match PIECE {
        KNIGHT => atk.knight(from),
        BISHOP => atk.bishop(from, all_occ),
        ROOK => atk.rook(from, all_occ),
        _ => atk.queen(from, all_occ),
    };
    let ours = board.pieces(us, piece);
    for from in ours & !pinned {
        emit_targets::<KIND, PIECE, S>(from, attacks(from) & target, their_occ, moves);
    }
    // A pinned knight never moves.
    if PIECE != KNIGHT {
        for from in ours & pinned {
            let targets = attacks(from) & target & ray_through(king_sq, from);
            emit_targets::<KIND, PIECE, S>(from, targets, their_occ, moves);
        }
    }
}

/// One piece's moves to `targets`, lowest destination first.
#[inline(always)]
fn emit_targets<const KIND: u8, const PIECE: u8, S: MoveSink>(
    from: Square,
    targets: Bitboard,
    their_occ: Bitboard,
    moves: &mut S,
) {
    match KIND {
        CAPTURES => {
            for to in targets {
                moves.push_move(Move::new(from, to, CAPTURE));
            }
        }
        QUIETS => {
            #[cfg(all(
                rarog_pext,
                target_arch = "x86_64",
                target_feature = "bmi2",
                target_feature = "ssse3"
            ))]
            if (PIECE == BISHOP && moves.try_dense_slider::<false, false>(from, targets, their_occ))
                || (PIECE == ROOK
                    && moves.try_dense_slider::<true, false>(from, targets, their_occ))
            {
                return;
            }
            for to in targets {
                moves.push_move(Move::new(from, to, QUIET));
            }
        }
        _ => {
            for to in targets {
                let flag = if their_occ.contains(to) {
                    CAPTURE
                } else {
                    QUIET
                };
                moves.push_move(Move::new(from, to, flag));
            }
        }
    }
}
