//! Direct legal move generation and bulk-counted perft.
//!
//! Specialized at compile time on `(WHITE: bool, MODE: u8, IN_CHECK: bool)`
//! with pointer-advancing `MoveWriter`, lazy zero-PEXT pin detection, split
//! unpinned/pinned piece loops, and zero capture-flag branching on move emission.

use super::attacks::{ATTACKS, pawn_attacks_of};
use super::bitboard::Bitboard;
use super::board::Board;
use super::geometry::{between, on_same_ray, ray_through};
use super::moves::{
    Move, MoveList, MoveWriter, PROMO_BISHOP_BITS, PROMO_KNIGHT_BITS, PROMO_QUEEN_BITS,
    PROMO_ROOK_BITS,
};
use super::piece::{CastlingRights, Color, Piece};
use super::square::Square;

const MODE_ALL: u8 = 0;
/// Captures + all 4 promotions (`cross-engine-board-v3` tactical stage).
const MODE_TACTICALS: u8 = 1;
/// Quiet non-promotions (`cross-engine-board-v3` quiet stage).
const MODE_NON_TACTICAL_QUIETS: u8 = 2;
/// Captures only (including capture-promotions, no quiet promos).
const MODE_CAPTURES: u8 = 3;
/// Non-captures including quiet promotions.
const MODE_QUIETS: u8 = 4;
/// Captures + quiet queen promotions (compact search noisy stage).
const MODE_NOISY_QUEEN_PROMO: u8 = 5;

const fn wants_captures(mode: u8) -> bool {
    matches!(
        mode,
        MODE_ALL | MODE_TACTICALS | MODE_CAPTURES | MODE_NOISY_QUEEN_PROMO
    )
}

const fn wants_quiets(mode: u8) -> bool {
    matches!(mode, MODE_ALL | MODE_NON_TACTICAL_QUIETS | MODE_QUIETS)
}

const fn wants_quiet_promos(mode: u8) -> bool {
    matches!(
        mode,
        MODE_ALL | MODE_TACTICALS | MODE_QUIETS | MODE_NOISY_QUEEN_PROMO
    )
}

const fn quiet_promo_queen_only(mode: u8) -> bool {
    mode == MODE_NOISY_QUEEN_PROMO
}

// -----------------------------------------------------------------------
// Public / crate entry points
// -----------------------------------------------------------------------

pub(crate) fn generate_legal_moves(board: &Board) -> Vec<Move> {
    let mut list = MoveList::new();
    generate_legal_into(board, &mut list);
    crate::diag_count!(board_gen_vec_calls);
    crate::diag_add!(board_gen_vec_moves, list.len() as u64);
    list.as_slice().to_vec()
}

#[inline(always)]
pub(super) fn generate_legal_into(board: &Board, moves: &mut MoveList) {
    generate_mode::<MODE_ALL>(board, None, moves);
    crate::diag_count!(board_gen_full_calls);
    crate::diag_add!(board_gen_full_moves, moves.len() as u64);
}

pub(crate) fn generate_legal_movelist(board: &Board) -> MoveList {
    let mut moves = MoveList::new();
    generate_legal_into(board, &mut moves);
    moves
}

#[inline(always)]
pub(super) fn generate_tacticals_into(board: &Board, moves: &mut MoveList) {
    generate_mode::<MODE_TACTICALS>(board, None, moves);
}

#[inline(always)]
pub(super) fn generate_non_tactical_quiets_into(board: &Board, moves: &mut MoveList) {
    generate_mode::<MODE_NON_TACTICAL_QUIETS>(board, None, moves);
}

#[inline(always)]
pub(super) fn generate_captures_into(
    board: &Board,
    king_danger: Option<Bitboard>,
    moves: &mut MoveList,
) {
    generate_mode::<MODE_CAPTURES>(board, king_danger, moves);
    crate::diag_count!(board_gen_staged_capture_calls);
    crate::diag_add!(board_gen_staged_capture_moves, moves.len() as u64);
}

#[inline(always)]
pub(super) fn generate_quiets_into(
    board: &Board,
    king_danger: Option<Bitboard>,
    moves: &mut MoveList,
) {
    generate_mode::<MODE_QUIETS>(board, king_danger, moves);
    crate::diag_count!(board_gen_staged_quiet_calls);
    crate::diag_add!(board_gen_staged_quiet_moves, moves.len() as u64);
}

#[inline(always)]
pub(super) fn generate_noisy_queen_promo_into(
    board: &Board,
    king_danger: Option<Bitboard>,
    moves: &mut MoveList,
) {
    generate_mode::<MODE_NOISY_QUEEN_PROMO>(board, king_danger, moves);
    crate::diag_count!(board_gen_staged_capture_calls);
    crate::diag_add!(board_gen_staged_capture_moves, moves.len() as u64);
}

/// Bulk-counted legal perft using `generate_legal_into` and `make_move`/`unmake_move`.
pub(crate) fn perft(board: &mut Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut moves = MoveList::new();
    generate_legal_into(board, &mut moves);
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut nodes = 0u64;
    for &mv in moves.as_slice() {
        board.make_move(mv);
        nodes += perft(board, depth - 1);
        board.unmake_move(mv);
    }
    nodes
}

// -----------------------------------------------------------------------
// Compile-time specialized core
// -----------------------------------------------------------------------

#[inline(always)]
fn generate_mode<const MODE: u8>(
    board: &Board,
    king_danger: Option<Bitboard>,
    moves: &mut MoveList,
) {
    let mut writer = MoveWriter::new(moves);
    match board.side_to_move() {
        Color::White => generate_for::<true, MODE>(board, king_danger, &mut writer),
        Color::Black => generate_for::<false, MODE>(board, king_danger, &mut writer),
    }
    writer.finish();
}

#[inline(always)]
fn generate_for<const WHITE: bool, const MODE: u8>(
    board: &Board,
    king_danger: Option<Bitboard>,
    out: &mut MoveWriter<'_>,
) {
    let us = if WHITE { Color::White } else { Color::Black };
    let them = if WHITE { Color::Black } else { Color::White };
    let our_occ = board.color_occ(us);
    let their_occ = board.color_occ(them);
    let all_occ = board.occupied();
    let king_sq = board.king_sq(us);

    let target = if wants_captures(MODE) && wants_quiets(MODE) {
        !our_occ
    } else if wants_captures(MODE) {
        their_occ
    } else {
        !all_occ
    };

    // --- King moves ---
    gen_king::<WHITE>(board, king_sq, target, all_occ, king_danger, out);

    let checkers = board.checkers();
    if checkers.is_empty() {
        gen_non_king::<WHITE, MODE, false>(
            board,
            king_sq,
            their_occ,
            all_occ,
            target,
            Bitboard::FULL,
            out,
        );
    } else {
        if checkers.more_than_one() {
            return;
        }
        let checker_sq = checkers.lsb();
        let check_mask = checkers | between(king_sq, checker_sq);
        gen_non_king::<WHITE, MODE, true>(
            board, king_sq, their_occ, all_occ, target, check_mask, out,
        );
    }
}

#[inline(always)]
fn gen_king<const WHITE: bool>(
    board: &Board,
    king_sq: Square,
    target: Bitboard,
    all_occ: Bitboard,
    king_danger: Option<Bitboard>,
    out: &mut MoveWriter<'_>,
) {
    let them = if WHITE { Color::Black } else { Color::White };
    let mut destinations = ATTACKS.king(king_sq) & target;
    if destinations.is_empty() {
        return;
    }
    if let Some(danger) = king_danger {
        destinations &= !danger;
        while destinations.any() {
            out.push(Move::normal(king_sq, destinations.pop_lsb()));
        }
        return;
    }
    // Eliminate enemy king and pawn attacks in bulk before per-square checks.
    destinations &= !ATTACKS.king(board.king_sq(them));
    let them_pawns = board.pieces(them, Piece::Pawn);
    destinations &= !pawn_attacks_of(them, them_pawns);
    if destinations.is_empty() {
        return;
    }
    let occ_no_king = all_occ ^ Bitboard::from(king_sq);
    let them_knights = board.pieces(them, Piece::Knight);
    let them_queens = board.pieces(them, Piece::Queen);
    let them_bq = board.pieces(them, Piece::Bishop) | them_queens;
    let them_rq = board.pieces(them, Piece::Rook) | them_queens;
    while destinations.any() {
        let to = destinations.pop_lsb();
        if (ATTACKS.knight(to) & them_knights).any() {
            continue;
        }
        if (ATTACKS.bishop_rays(to) & them_bq).any()
            && (ATTACKS.bishop(to, occ_no_king) & them_bq).any()
        {
            continue;
        }
        if (ATTACKS.rook_rays(to) & them_rq).any()
            && (ATTACKS.rook(to, occ_no_king) & them_rq).any()
        {
            continue;
        }
        out.push(Move::normal(king_sq, to));
    }
}

#[inline(always)]
fn gen_non_king<const WHITE: bool, const MODE: u8, const IN_CHECK: bool>(
    board: &Board,
    king_sq: Square,
    their_occ: Bitboard,
    all_occ: Bitboard,
    target: Bitboard,
    check_mask: Bitboard,
    out: &mut MoveWriter<'_>,
) {
    let us = if WHITE { Color::White } else { Color::Black };
    let pinned = board.pinned();
    let mask = if IN_CHECK {
        target & check_mask
    } else {
        target
    };

    // --- Pawns ---
    gen_pawns::<WHITE, MODE, IN_CHECK>(board, king_sq, pinned, their_occ, all_occ, check_mask, out);

    // --- Knights (pinned knights never move) ---
    let mut knights = board.pieces(us, Piece::Knight) & !pinned;
    while knights.any() {
        let from = knights.pop_lsb();
        let mut dests = ATTACKS.knight(from) & mask;
        while dests.any() {
            out.push(Move::normal(from, dests.pop_lsb()));
        }
    }

    // --- Bishops ---
    gen_sliders::<0, MODE>(
        board.pieces(us, Piece::Bishop),
        king_sq,
        pinned,
        all_occ,
        mask,
        out,
    );

    // --- Rooks ---
    gen_sliders::<1, MODE>(
        board.pieces(us, Piece::Rook),
        king_sq,
        pinned,
        all_occ,
        mask,
        out,
    );

    // --- Queens ---
    gen_sliders::<2, MODE>(
        board.pieces(us, Piece::Queen),
        king_sq,
        pinned,
        all_occ,
        mask,
        out,
    );

    // --- Castling ---
    if wants_quiets(MODE) && !IN_CHECK {
        gen_castling::<WHITE>(board, all_occ, out);
    }
}

/// `SLIDER_KIND`: 0 = Bishop, 1 = Rook, 2 = Queen.
/// In capture-only modes, an empty-board ray check skips PEXT table loads for
/// sliders with no enemy piece along their rays.
#[inline(always)]
fn gen_sliders<const SLIDER_KIND: u8, const MODE: u8>(
    pieces: Bitboard,
    king_sq: Square,
    pinned: Bitboard,
    all_occ: Bitboard,
    mask: Bitboard,
    out: &mut MoveWriter<'_>,
) {
    if pieces.is_empty() {
        return;
    }
    let ray_guard = wants_captures(MODE) && !wants_quiets(MODE);
    let pinned_pieces = pieces & pinned;
    let mut unpinned = if pinned_pieces.is_empty() {
        pieces
    } else {
        pieces & !pinned
    };
    while unpinned.any() {
        let from = unpinned.pop_lsb();
        if ray_guard {
            let rays = match SLIDER_KIND {
                0 => ATTACKS.bishop_rays(from),
                1 => ATTACKS.rook_rays(from),
                _ => ATTACKS.queen_rays(from),
            };
            if (rays & mask).is_empty() {
                continue;
            }
        }
        let attacks = match SLIDER_KIND {
            0 => ATTACKS.bishop(from, all_occ),
            1 => ATTACKS.rook(from, all_occ),
            _ => ATTACKS.queen(from, all_occ),
        };
        let mut dests = attacks & mask;
        while dests.any() {
            out.push(Move::normal(from, dests.pop_lsb()));
        }
    }
    if pinned_pieces.any() {
        gen_pinned_sliders::<SLIDER_KIND, MODE>(pinned_pieces, king_sq, all_occ, mask, out);
    }
}

#[cold]
#[inline(never)]
fn gen_pinned_sliders<const SLIDER_KIND: u8, const MODE: u8>(
    mut pinned_pieces: Bitboard,
    king_sq: Square,
    all_occ: Bitboard,
    mask: Bitboard,
    out: &mut MoveWriter<'_>,
) {
    let ray_guard = wants_captures(MODE) && !wants_quiets(MODE);
    while pinned_pieces.any() {
        let from = pinned_pieces.pop_lsb();
        let line_mask = mask & ray_through(from, king_sq);
        if line_mask.is_empty() {
            continue;
        }
        if ray_guard {
            let rays = match SLIDER_KIND {
                0 => ATTACKS.bishop_rays(from),
                1 => ATTACKS.rook_rays(from),
                _ => ATTACKS.queen_rays(from),
            };
            if (rays & line_mask).is_empty() {
                continue;
            }
        }
        let attacks = match SLIDER_KIND {
            0 => ATTACKS.bishop(from, all_occ),
            1 => ATTACKS.rook(from, all_occ),
            _ => ATTACKS.queen(from, all_occ),
        };
        let mut dests = attacks & line_mask;
        while dests.any() {
            out.push(Move::normal(from, dests.pop_lsb()));
        }
    }
}

#[inline(always)]
fn push_all_promos(from: Square, to: Square, out: &mut MoveWriter<'_>) {
    out.push(Move::promotion_raw(from, to, PROMO_QUEEN_BITS));
    out.push(Move::promotion_raw(from, to, PROMO_ROOK_BITS));
    out.push(Move::promotion_raw(from, to, PROMO_BISHOP_BITS));
    out.push(Move::promotion_raw(from, to, PROMO_KNIGHT_BITS));
}

#[inline(always)]
fn push_quiet_promos<const MODE: u8>(from: Square, to: Square, out: &mut MoveWriter<'_>) {
    if quiet_promo_queen_only(MODE) {
        out.push(Move::promotion_raw(from, to, PROMO_QUEEN_BITS));
    } else {
        push_all_promos(from, to, out);
    }
}

#[inline(always)]
fn shift_forward<const WHITE: bool>(bb: Bitboard) -> Bitboard {
    if WHITE { bb.north() } else { bb.south() }
}

#[inline(always)]
fn shift_cap_east<const WHITE: bool>(bb: Bitboard) -> Bitboard {
    if WHITE {
        bb.north_east()
    } else {
        bb.south_east()
    }
}

#[inline(always)]
fn shift_cap_west<const WHITE: bool>(bb: Bitboard) -> Bitboard {
    if WHITE {
        bb.north_west()
    } else {
        bb.south_west()
    }
}

#[inline(always)]
fn from_sq_delta(to: Square, delta: i8) -> Square {
    #[expect(
        clippy::cast_possible_wrap,
        clippy::cast_sign_loss,
        reason = "valid board square plus directional pawn offset stays in 0..=63"
    )]
    Square((to.0 as i8 - delta) as u8)
}

#[inline(always)]
fn gen_pawns<const WHITE: bool, const MODE: u8, const IN_CHECK: bool>(
    board: &Board,
    king_sq: Square,
    pinned: Bitboard,
    their_occ: Bitboard,
    all_occ: Bitboard,
    check_mask: Bitboard,
    out: &mut MoveWriter<'_>,
) {
    let us = if WHITE { Color::White } else { Color::Black };
    let pawns = board.pieces(us, Piece::Pawn);
    if pawns.is_empty() {
        return;
    }

    let empty = !all_occ;
    let promo_rank = if WHITE {
        Bitboard::RANK_7
    } else {
        Bitboard::RANK_2
    };
    let rank3_for_double = if WHITE {
        Bitboard::RANK_3
    } else {
        Bitboard::RANK_6
    };
    let push_delta: i8 = if WHITE { 8 } else { -8 };
    let double_delta: i8 = if WHITE { 16 } else { -16 };
    let east_delta: i8 = if WHITE { 9 } else { -7 };
    let west_delta: i8 = if WHITE { 7 } else { -9 };

    let free = pawns & !pinned;
    let free_promo = free & promo_rank;
    let free_non_promo = free & !promo_rank;

    // --- Unpinned non-promo pushes ---
    if wants_quiets(MODE) {
        let single = shift_forward::<WHITE>(free_non_promo) & empty;
        let mut s_targets = if IN_CHECK {
            single & check_mask
        } else {
            single
        };
        while s_targets.any() {
            let to = s_targets.pop_lsb();
            out.push(Move::normal(from_sq_delta(to, push_delta), to));
        }

        let double_raw = shift_forward::<WHITE>(single & rank3_for_double) & empty;
        let mut d_targets = if IN_CHECK {
            double_raw & check_mask
        } else {
            double_raw
        };
        while d_targets.any() {
            let to = d_targets.pop_lsb();
            out.push(Move::normal(from_sq_delta(to, double_delta), to));
        }
    }

    // --- Unpinned non-promo captures ---
    if wants_captures(MODE) {
        let cap_mask = if IN_CHECK {
            their_occ & check_mask
        } else {
            their_occ
        };
        let mut east = shift_cap_east::<WHITE>(free_non_promo) & cap_mask;
        while east.any() {
            let to = east.pop_lsb();
            out.push(Move::normal(from_sq_delta(to, east_delta), to));
        }
        let mut west = shift_cap_west::<WHITE>(free_non_promo) & cap_mask;
        while west.any() {
            let to = west.pop_lsb();
            out.push(Move::normal(from_sq_delta(to, west_delta), to));
        }
    }

    // --- Unpinned promotions (rare: skipped when no pawn on 7th rank) ---
    if free_promo.any() {
        if wants_quiet_promos(MODE) {
            let mut promo_push = shift_forward::<WHITE>(free_promo) & empty;
            if IN_CHECK {
                promo_push &= check_mask;
            }
            while promo_push.any() {
                let to = promo_push.pop_lsb();
                push_quiet_promos::<MODE>(from_sq_delta(to, push_delta), to, out);
            }
        }
        if wants_captures(MODE) {
            let cap_mask = if IN_CHECK {
                their_occ & check_mask
            } else {
                their_occ
            };
            let mut east = shift_cap_east::<WHITE>(free_promo) & cap_mask;
            while east.any() {
                let to = east.pop_lsb();
                push_all_promos(from_sq_delta(to, east_delta), to, out);
            }
            let mut west = shift_cap_west::<WHITE>(free_promo) & cap_mask;
            while west.any() {
                let to = west.pop_lsb();
                push_all_promos(from_sq_delta(to, west_delta), to, out);
            }
        }
    }

    // --- Pinned pawns (rare: skipped when no pawn is pinned) ---
    let mut pinned_pawns = pawns & pinned;
    if pinned_pawns.any() {
        let start_rank = if WHITE {
            Bitboard::RANK_2
        } else {
            Bitboard::RANK_7
        };
        while pinned_pawns.any() {
            let from = pinned_pawns.pop_lsb();
            let from_bb = Bitboard::from(from);
            let pin_ray = ray_through(from, king_sq);
            let is_promo = (from_bb & promo_rank).any();

            if (is_promo && wants_quiet_promos(MODE)) || (!is_promo && wants_quiets(MODE)) {
                let single_bb = shift_forward::<WHITE>(from_bb) & empty;
                if single_bb.any() && (single_bb & pin_ray).any() {
                    let single_sq = single_bb.lsb();
                    if !IN_CHECK || (single_bb & check_mask).any() {
                        if is_promo {
                            push_quiet_promos::<MODE>(from, single_sq, out);
                        } else {
                            out.push(Move::normal(from, single_sq));
                        }
                    }
                    if !is_promo && (from_bb & start_rank).any() {
                        let double_bb = shift_forward::<WHITE>(single_bb) & empty;
                        if double_bb.any() && (!IN_CHECK || (double_bb & check_mask).any()) {
                            out.push(Move::normal(from, double_bb.lsb()));
                        }
                    }
                }
            }

            if wants_captures(MODE) {
                let mut caps = ATTACKS.pawn(us, from) & their_occ & pin_ray;
                if IN_CHECK {
                    caps &= check_mask;
                }
                while caps.any() {
                    let to = caps.pop_lsb();
                    if is_promo {
                        push_all_promos(from, to, out);
                    } else {
                        out.push(Move::normal(from, to));
                    }
                }
            }
        }
    }

    // --- En passant (rare: skipped when no EP square) ---
    if wants_captures(MODE)
        && let Some(ep_sq) = board.ep_square()
    {
        gen_en_passant::<WHITE, IN_CHECK>(board, pawns, king_sq, pinned, ep_sq, check_mask, out);
    }
}

#[cold]
#[inline(never)]
fn gen_en_passant<const WHITE: bool, const IN_CHECK: bool>(
    board: &Board,
    pawns: Bitboard,
    king_sq: Square,
    pinned: Bitboard,
    ep_sq: Square,
    check_mask: Bitboard,
    out: &mut MoveWriter<'_>,
) {
    let us = if WHITE { Color::White } else { Color::Black };
    let them = if WHITE { Color::Black } else { Color::White };
    let ep_cap_sq = if WHITE {
        Square(ep_sq.0 - 8)
    } else {
        Square(ep_sq.0 + 8)
    };
    if IN_CHECK && (check_mask & (Bitboard::from(ep_sq) | Bitboard::from(ep_cap_sq))).is_empty() {
        return;
    }
    let mut attackers = ATTACKS.pawn(them, ep_sq) & pawns;
    while attackers.any() {
        let from = attackers.pop_lsb();
        if (pinned & Bitboard::from(from)).any() && !on_same_ray(from, ep_sq, king_sq) {
            continue;
        }
        if board.ep_capture_is_legal(us, from, ep_sq, ep_cap_sq) {
            out.push(Move::en_passant(from, ep_sq));
        }
    }
}

#[inline(always)]
fn gen_castling<const WHITE: bool>(board: &Board, all_occ: Bitboard, out: &mut MoveWriter<'_>) {
    let rights = board.castling();
    let side_mask = if WHITE {
        CastlingRights(CastlingRights::WHITE_KINGSIDE.0 | CastlingRights::WHITE_QUEENSIDE.0)
    } else {
        CastlingRights(CastlingRights::BLACK_KINGSIDE.0 | CastlingRights::BLACK_QUEENSIDE.0)
    };
    if (rights.0 & side_mask.0) == 0 {
        return;
    }
    let us = if WHITE { Color::White } else { Color::Black };
    let them = if WHITE { Color::Black } else { Color::White };
    let (king_sq, ks_flag, qs_flag, ks_empty, qs_empty, ks_f, ks_g, qs_d, qs_c) = if WHITE {
        (
            Square::E1,
            CastlingRights::WHITE_KINGSIDE,
            CastlingRights::WHITE_QUEENSIDE,
            Bitboard(0x0000_0000_0000_0060),
            Bitboard(0x0000_0000_0000_000E),
            Square::F1,
            Square::G1,
            Square::D1,
            Square::C1,
        )
    } else {
        (
            Square::E8,
            CastlingRights::BLACK_KINGSIDE,
            CastlingRights::BLACK_QUEENSIDE,
            Bitboard(0x6000_0000_0000_0000),
            Bitboard(0x0E00_0000_0000_0000),
            Square::F8,
            Square::G8,
            Square::D8,
            Square::C8,
        )
    };

    if rights.has(ks_flag)
        && (all_occ & ks_empty).is_empty()
        && !board.is_attacked(ks_f, them)
        && !board.is_attacked(ks_g, them)
    {
        debug_assert_eq!(board.piece_at(king_sq), Some((us, Piece::King)));
        out.push(Move::castling(king_sq, ks_g));
    }
    if rights.has(qs_flag)
        && (all_occ & qs_empty).is_empty()
        && !board.is_attacked(qs_d, them)
        && !board.is_attacked(qs_c, them)
    {
        debug_assert_eq!(board.piece_at(king_sq), Some((us, Piece::King)));
        out.push(Move::castling(king_sq, qs_c));
    }
}

#[cfg(test)]
mod pin_tests {
    use super::*;

    fn ray_walk_pins(board: &Board, us: Color) -> Bitboard {
        let king = board.king_sq(us);
        let mut result = Bitboard::EMPTY;
        for (df, dr) in [
            (-1, -1),
            (-1, 0),
            (-1, 1),
            (0, -1),
            (0, 1),
            (1, -1),
            (1, 0),
            (1, 1),
        ] {
            let mut file = i16::from(king.0 % 8) + df;
            let mut rank = i16::from(king.0 / 8) + dr;
            let mut blocker = None;
            while (0..8).contains(&file) && (0..8).contains(&rank) {
                let sq = Square(u8::try_from(rank * 8 + file).unwrap());
                if let Some((color, piece)) = board.piece_at(sq) {
                    if color == us && blocker.is_none() {
                        blocker = Some(sq);
                    } else {
                        if color != us
                            && (piece == Piece::Queen
                                || (df != 0 && dr != 0 && piece == Piece::Bishop)
                                || ((df == 0 || dr == 0) && piece == Piece::Rook))
                            && let Some(pinned) = blocker
                        {
                            result |= Bitboard::from(pinned);
                        }
                        break;
                    }
                }
                file += df;
                rank += dr;
            }
        }
        result
    }

    #[test]
    fn sniper_pins_match_independent_ray_walk() {
        let profile = include_str!("../../tests/data/board-v2.tsv");
        let mut rng = 0x9e37_79b9_7f4a_7c15u64;
        let mut checked = 0;
        for row in profile
            .lines()
            .filter(|row| !row.starts_with('#') && !row.is_empty())
        {
            let fields: Vec<_> = row.split('|').collect();
            let mut board = Board::from_fen(fields[2]).unwrap();
            for _ in 0..100 {
                let us = board.side_to_move();
                assert_eq!(
                    board.pinned(),
                    ray_walk_pins(&board, us),
                    "pins for {us:?} in {}",
                    board.to_fen()
                );
                checked += 1;
                let moves = board.generate_legal_movelist();
                if moves.is_empty() {
                    break;
                }
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                let index = usize::try_from(rng % u64::try_from(moves.len()).unwrap()).unwrap();
                board.make_move(moves.as_slice()[index]);
            }
        }
        assert!(
            checked >= 500,
            "pin oracle walk unexpectedly thin: {checked}"
        );
    }
}
