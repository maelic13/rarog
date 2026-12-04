//! Specialised endgames: value functions that replace the evaluation for
//! their material, and scaling rules that set the endgame half's scale when
//! their pattern is on the board. The material table selects them from the
//! piece counts; each knows which side is the strong one.
//!
//! The king-and-pawn truth is Rarog's KPK bitbase, which `tests/kpk_syzygy.rs`
//! holds to the tablebases.

use super::{
    ClassicalParams, DARK_SQUARES, FILE_A, FILE_H, KNOWN_VALUE_CAP, distance, file_distance,
    file_mask, file_of, flip_rank, forward, forward_file, forward_ranks, frontmost, make_square,
    opposite, opposite_colors, passed_pawn_span, pieces_of, rank_distance, rank_of, relative_rank,
    relative_square,
};
use crate::board::{ATTACKS, Bitboard, Board, Color, Piece, Square};
use crate::eval::endgame::kpk;

/// The value functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EndingKind {
    /// Mating material against a bare king.
    LoneKing,
    BishopKnightMate,
    KingPawn,
    RookVsPawn,
    RookVsBishop,
    RookVsKnight,
    QueenVsPawn,
    QueenVsRook,
    KnightsVsPawn,
    KnightsVsKing,
}

/// A value function and its strong side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Ending {
    pub(super) kind: EndingKind,
    pub(super) strong: Color,
}

/// The scaling rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScaleKind {
    /// A bishop and pawns against anything: the wrong rook pawn, and the
    /// blocked knight pawn.
    BishopPawns,
    /// A queen against a rook and pawns: the third-rank fortress.
    QueenVsRookPawns,
    RookPawnVsRook,
    RookPawnVsBishop,
    RookPawnsVsRookPawn,
    /// Pawns against a bare king: all on one rook file, the king in front.
    PawnsVsKing,
    BishopPawnVsBishop,
    BishopPawnsVsBishop,
    BishopPawnVsKnight,
    KnightPawn,
    KnightPawnVsBishop,
    PawnVsPawn,
}

/// A scaling rule and the side it scales.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScaleRule {
    pub(super) kind: ScaleKind,
    pub(super) strong: Color,
}

/// The scale factor of a draw.
const DRAW: i32 = 0;

/// The value of the position for the side to move.
pub(super) fn value(ending: Ending, board: &Board, p: &ClassicalParams) -> i32 {
    let strong = ending.strong;
    let weak = opposite(strong);
    let result = match ending.kind {
        EndingKind::LoneKing => {
            if board.side_to_move() == weak && !king_can_move(board, weak) {
                return 0;
            }
            lone_king(board, p, strong)
        }
        EndingKind::BishopKnightMate => {
            let winner = board.king_sq(strong);
            let loser = board.king_sq(weak);
            let bishop = board.pieces(strong, Piece::Bishop).lsb();
            // Toward the corner of the bishop's colour: a dark bishop drives
            // the king to a1 or h8.
            let corner_sq = if opposite_colors(bishop, Square::A1) {
                flip_rank(loser)
            } else {
                loser
            };
            p.known_win[0] + push_close(p, winner, loser) + p.push_to_corners[corner_sq.index()]
        }
        EndingKind::KingPawn => {
            let pawn = board.pieces(strong, Piece::Pawn).lsb();
            let strong_king = normalize(strong, pawn, board.king_sq(strong));
            let weak_king = normalize(strong, pawn, board.king_sq(weak));
            let pawn = normalize(strong, pawn, pawn);
            if !kpk::probe(
                board.side_to_move() == strong,
                strong_king.index(),
                weak_king.index(),
                pawn.index(),
            ) {
                return 0;
            }
            p.known_win[0] + p.piece_value_eg[Piece::Pawn as usize] + i32::from(rank_of(pawn))
        }
        EndingKind::RookVsPawn => rook_vs_pawn(board, p, strong),
        EndingKind::RookVsBishop => p.push_to_edges[board.king_sq(weak).index()],
        EndingKind::RookVsKnight => {
            let king = board.king_sq(weak);
            let knight = board.pieces(weak, Piece::Knight).lsb();
            p.push_to_edges[king.index()] + p.push_away[distance_index(king, knight)]
        }
        EndingKind::QueenVsPawn => {
            let winner = board.king_sq(strong);
            let loser = board.king_sq(weak);
            let pawn = board.pieces(weak, Piece::Pawn).lsb();
            let mut result = push_close(p, winner, loser);
            let drawing_files = FILE_A | file_mask(2) | file_mask(5) | FILE_H;
            if relative_rank(weak, pawn) != 6
                || distance(loser, pawn) != 1
                || !drawing_files.contains(pawn)
            {
                result += p.piece_value_eg[Piece::Queen as usize]
                    - p.piece_value_eg[Piece::Pawn as usize];
            }
            result
        }
        EndingKind::QueenVsRook => {
            let winner = board.king_sq(strong);
            let loser = board.king_sq(weak);
            p.piece_value_eg[Piece::Queen as usize] - p.piece_value_eg[Piece::Rook as usize]
                + p.push_to_edges[loser.index()]
                + push_close(p, winner, loser)
        }
        EndingKind::KnightsVsPawn => {
            2 * p.piece_value_eg[Piece::Knight as usize] - p.piece_value_eg[Piece::Pawn as usize]
                + p.push_to_edges[board.king_sq(weak).index()]
        }
        EndingKind::KnightsVsKing => 0,
    };
    if board.side_to_move() == strong {
        result
    } else {
        -result
    }
}

/// The scale factor the rule gives the position, or `None` when its
/// pattern is not on the board.
pub(super) fn scale(rule: ScaleRule, board: &Board, p: &ClassicalParams) -> Option<i32> {
    let strong = rule.strong;
    let weak = opposite(strong);
    match rule.kind {
        ScaleKind::BishopPawns => bishop_pawns(board, strong),
        ScaleKind::QueenVsRookPawns => {
            let king = board.king_sq(weak);
            let rook = board.pieces(weak, Piece::Rook).lsb();
            let guarded =
                board.pieces(weak, Piece::Pawn) & ATTACKS.king(king) & ATTACKS.pawn(strong, rook);
            (relative_rank(weak, king) <= 1
                && relative_rank(weak, board.king_sq(strong)) >= 3
                && relative_rank(weak, rook) == 2
                && guarded.any())
            .then_some(DRAW)
        }
        ScaleKind::RookPawnVsRook => rook_pawn_vs_rook(board, p, strong),
        ScaleKind::RookPawnVsBishop => rook_pawn_vs_bishop(board, p, strong),
        ScaleKind::RookPawnsVsRookPawn => {
            let pawns = board.pieces(strong, Piece::Pawn);
            let (first, second) = (pawns.lsb(), pawns.msb());
            let king = board.king_sq(weak);
            if pawn_passed(board, strong, first) || pawn_passed(board, strong, second) {
                return None;
            }
            let rank = relative_rank(strong, first).max(relative_rank(strong, second));
            (file_distance(king, first) <= 1
                && file_distance(king, second) <= 1
                && relative_rank(strong, king) > rank)
                .then(|| p.krppkrp_scale[usize::from(rank)])
        }
        ScaleKind::PawnsVsKing => {
            let king = board.king_sq(weak);
            let pawns = board.pieces(strong, Piece::Pawn);
            ((pawns & !forward_ranks(weak, king)).is_empty()
                && !((pawns & !FILE_A).any() && (pawns & !FILE_H).any())
                && file_distance(king, pawns.lsb()) <= 1)
                .then_some(DRAW)
        }
        ScaleKind::BishopPawnVsBishop => {
            let pawn = board.pieces(strong, Piece::Pawn).lsb();
            let strong_bishop = board.pieces(strong, Piece::Bishop).lsb();
            let weak_bishop = board.pieces(weak, Piece::Bishop).lsb();
            let king = board.king_sq(weak);
            (king_blocks_bishop_pawn(strong, pawn, strong_bishop, king)
                || opposite_colors(strong_bishop, weak_bishop))
            .then_some(DRAW)
        }
        ScaleKind::BishopPawnsVsBishop => bishop_pawns_vs_bishop(board, strong),
        ScaleKind::BishopPawnVsKnight => {
            let pawn = board.pieces(strong, Piece::Pawn).lsb();
            let bishop = board.pieces(strong, Piece::Bishop).lsb();
            king_blocks_bishop_pawn(strong, pawn, bishop, board.king_sq(weak)).then_some(DRAW)
        }
        ScaleKind::KnightPawn => {
            let pawn = board.pieces(strong, Piece::Pawn).lsb();
            let king = normalize(strong, pawn, board.king_sq(weak));
            (normalize(strong, pawn, pawn) == Square::A7 && distance(Square::A8, king) <= 1)
                .then_some(DRAW)
        }
        ScaleKind::KnightPawnVsBishop => {
            let pawn = board.pieces(strong, Piece::Pawn).lsb();
            let bishop = board.pieces(weak, Piece::Bishop).lsb();
            let king = board.king_sq(weak);
            (forward_file(strong, pawn) & ATTACKS.bishop(bishop, board.occupied()))
                .any()
                .then(|| distance(king, pawn))
        }
        ScaleKind::PawnVsPawn => {
            let pawn = board.pieces(strong, Piece::Pawn).lsb();
            let strong_king = normalize(strong, pawn, board.king_sq(strong));
            let weak_king = normalize(strong, pawn, board.king_sq(weak));
            let normal_pawn = normalize(strong, pawn, pawn);
            // An advanced pawn off the rook file can win even with the other
            // pawn on the board.
            if rank_of(normal_pawn) >= 4 && file_of(normal_pawn) != 0 {
                return None;
            }
            let wins = kpk::probe(
                board.side_to_move() == strong,
                strong_king.index(),
                weak_king.index(),
                normal_pawn.index(),
            );
            (!wins).then_some(DRAW)
        }
    }
}

/// The square as if the strong side were White with its one pawn on files
/// a to d.
fn normalize(strong: Color, pawn: Square, sq: Square) -> Square {
    let sq = if file_of(pawn) >= 4 {
        Square(sq.0 ^ 7)
    } else {
        sq
    };
    relative_square(strong, sq)
}

fn distance_index(a: Square, b: Square) -> usize {
    crate::infra::to_usize(distance(a, b))
}

fn push_close(p: &ClassicalParams, a: Square, b: Square) -> i32 {
    p.push_close[distance_index(a, b)]
}

/// Whether `color`'s king, the only man on its side, has a legal move.
fn king_can_move(board: &Board, color: Color) -> bool {
    let king = board.king_sq(color);
    let without_king = board.occupied() ^ Bitboard::from(king);
    Iterator::any(&mut ATTACKS.king(king), |to| {
        board
            .attackers_to_color(to, without_king, opposite(color))
            .is_empty()
    })
}

/// Mating material against a bare king: the material, the loser driven to
/// the edge and the kings brought together, a known win when the material
/// can force mate.
fn lone_king(board: &Board, p: &ClassicalParams, strong: Color) -> i32 {
    let weak = opposite(strong);
    let winner = board.king_sq(strong);
    let loser = board.king_sq(weak);
    let count = |piece| super::count(board, strong, piece);
    let npm: i32 = [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen]
        .into_iter()
        .map(|piece| count(piece) * p.piece_value_mg[piece as usize])
        .sum();
    let mut result = npm
        + count(Piece::Pawn) * p.piece_value_eg[Piece::Pawn as usize]
        + p.push_to_edges[loser.index()]
        + push_close(p, winner, loser);
    let bishops = board.pieces(strong, Piece::Bishop);
    if count(Piece::Queen) > 0
        || count(Piece::Rook) > 0
        || (count(Piece::Bishop) > 0 && count(Piece::Knight) > 0)
        || ((bishops & !DARK_SQUARES).any() && (bishops & DARK_SQUARES).any())
    {
        result = (result + p.known_win[0]).min(KNOWN_VALUE_CAP);
    }
    result
}

/// Rook against pawn, from the strong side as White.
fn rook_vs_pawn(board: &Board, p: &ClassicalParams, strong: Color) -> i32 {
    let weak = opposite(strong);
    let strong_king = relative_square(strong, board.king_sq(strong));
    let weak_king = relative_square(strong, board.king_sq(weak));
    let rook = relative_square(strong, board.pieces(strong, Piece::Rook).lsb());
    let pawn = relative_square(strong, board.pieces(weak, Piece::Pawn).lsb());
    let queening = make_square(file_of(pawn), 0);
    let rook_value = p.piece_value_eg[Piece::Rook as usize];
    let weak_to_move = i32::from(board.side_to_move() == weak);
    let strong_to_move = i32::from(board.side_to_move() == strong);
    let below_pawn = Square(pawn.0 - 8);

    if forward_file(Color::White, strong_king).contains(pawn) {
        // The strong king is in front of the pawn.
        rook_value - distance(strong_king, pawn)
    } else if distance(weak_king, pawn) >= 3 + weak_to_move && distance(weak_king, rook) >= 3 {
        // The weak king is too far from the pawn and the rook.
        rook_value - distance(strong_king, pawn)
    } else if rank_of(weak_king) <= 2
        && distance(weak_king, pawn) == 1
        && rank_of(strong_king) >= 3
        && distance(strong_king, pawn) > 2 + strong_to_move
    {
        // An advanced pawn its king supports, the strong king far away.
        p.krkp_drawish[0] - p.krkp_drawish[1] * distance(strong_king, pawn)
    } else {
        p.krkp_general[0]
            - p.krkp_general[1]
                * (distance(strong_king, below_pawn)
                    - distance(weak_king, below_pawn)
                    - distance(pawn, queening))
    }
}

/// A bishop and pawns: the rook pawn whose queening square the bishop does
/// not cover, and the knight pawn blocked on the seventh.
fn bishop_pawns(board: &Board, strong: Color) -> Option<i32> {
    let weak = opposite(strong);
    let pawns = board.pieces(strong, Piece::Pawn);
    let pawns_file = file_of(pawns.lsb());
    let bishop = board.pieces(strong, Piece::Bishop).lsb();

    if (pawns_file == 0 || pawns_file == 7) && (pawns & !file_mask(pawns_file)).is_empty() {
        let queening = relative_square(strong, make_square(pawns_file, 7));
        if opposite_colors(queening, bishop) && distance(queening, board.king_sq(weak)) <= 1 {
            return Some(DRAW);
        }
    }

    let weak_pawns = board.pieces(weak, Piece::Pawn);
    let weak_has_pieces = [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen]
        .into_iter()
        .any(|piece| board.pieces(weak, piece).any());
    if (pawns_file == 1 || pawns_file == 6)
        && (pieces_of(board, Piece::Pawn) & !file_mask(pawns_file)).is_empty()
        && !weak_has_pieces
        && weak_pawns.any()
    {
        let weak_pawn = frontmost(strong, weak_pawns);
        let strong_king = board.king_sq(strong);
        let weak_king = board.king_sq(weak);
        if relative_rank(strong, weak_pawn) == 6
            && pawns.contains(forward(weak, weak_pawn))
            && (opposite_colors(bishop, weak_pawn) || pawns.count() == 1)
        {
            let strong_distance = distance(weak_pawn, strong_king);
            let weak_distance = distance(weak_pawn, weak_king);
            if relative_rank(strong, weak_king) >= 6
                && weak_distance <= 2
                && weak_distance <= strong_distance
            {
                return Some(DRAW);
            }
        }
    }
    None
}

/// The weak king on the pawn's file ahead of it, where the bishop cannot
/// drive it away.
fn king_blocks_bishop_pawn(strong: Color, pawn: Square, bishop: Square, king: Square) -> bool {
    file_of(king) == file_of(pawn)
        && relative_rank(strong, pawn) < relative_rank(strong, king)
        && (opposite_colors(king, bishop) || relative_rank(strong, king) <= 5)
}

/// Rook and pawn against rook, from the strong side as White with the pawn
/// on files a to d.
fn rook_pawn_vs_rook(board: &Board, p: &ClassicalParams, strong: Color) -> Option<i32> {
    let weak = opposite(strong);
    let pawn_sq = board.pieces(strong, Piece::Pawn).lsb();
    let norm = |sq| normalize(strong, pawn_sq, sq);
    let wk = norm(board.king_sq(strong));
    let bk = norm(board.king_sq(weak));
    let wr = norm(board.pieces(strong, Piece::Rook).lsb());
    let wp = norm(pawn_sq);
    let br = norm(board.pieces(weak, Piece::Rook).lsb());

    let file = file_of(wp);
    let rank = rank_of(wp);
    let queening = make_square(file, 7);
    let tempo = i32::from(board.side_to_move() == strong);
    let ahead = Square(wp.0 + 8);

    // The third-rank defence.
    if rank <= 4
        && distance(bk, queening) <= 1
        && wk.0 <= Square::H5.0
        && (rank_of(br) == 5 || (rank <= 2 && rank_of(wr) != 5))
    {
        return Some(DRAW);
    }
    // Checks from behind once the pawn is on the sixth.
    if rank == 5
        && distance(bk, queening) <= 1
        && i32::from(rank_of(wk)) + tempo <= 5
        && (rank_of(br) == 0 || (tempo == 0 && file_distance(br, wp) >= 3))
    {
        return Some(DRAW);
    }
    if rank >= 5 && bk == queening && rank_of(br) == 0 && (tempo == 0 || distance(wk, wp) >= 2) {
        return Some(DRAW);
    }
    // a7 and a8 against a king on g7 or h7 and a rook behind the pawn.
    if wp == Square::A7
        && wr == Square::A8
        && (bk == Square::H7 || bk == Square::G7)
        && file_of(br) == 0
        && (rank_of(br) <= 2 || file_of(wk) >= 3 || rank_of(wk) <= 4)
    {
        return Some(DRAW);
    }
    // The weak king blocks the pawn and the strong king is far.
    if rank <= 4 && bk == ahead && distance(wk, wp) - tempo >= 2 && distance(wk, br) - tempo >= 2 {
        return Some(DRAW);
    }
    // The pawn on the seventh, the rook behind it, the strong king nearer.
    if rank == 6
        && file != 0
        && file_of(wr) == file
        && wr != queening
        && distance(wk, queening) < distance(bk, queening) - 2 + tempo
        && distance(wk, queening) < distance(bk, wr) + tempo
    {
        return Some(p.krpkr_seventh[0] - p.krpkr_seventh[1] * distance(wk, queening));
    }
    // The same with the pawn further back.
    if file != 0
        && file_of(wr) == file
        && wr.0 < wp.0
        && distance(wk, queening) < distance(bk, queening) - 2 + tempo
        && distance(wk, ahead) < distance(bk, ahead) - 2 + tempo
        && (distance(bk, wr) + tempo >= 3
            || (distance(wk, queening) < distance(bk, wr) + tempo
                && distance(wk, ahead) < distance(bk, wr) + tempo))
    {
        let behind = &p.krpkr_behind;
        return Some(
            behind[0] - behind[1] * distance(wp, queening) - behind[2] * distance(wk, queening),
        );
    }
    // The weak king in the path of a pawn not far advanced.
    if rank <= 3 && bk.0 > wp.0 {
        if file_of(bk) == file_of(wp) {
            return Some(p.krpkr_in_path[0]);
        }
        if file_distance(bk, wp) == 1 && distance(wk, bk) > 2 {
            return Some(p.krpkr_beside[0] - p.krpkr_beside[1] * distance(wk, bk));
        }
    }
    None
}

/// Rook and rook pawn against bishop: the fortress when the bishop controls
/// the pawn's path.
fn rook_pawn_vs_bishop(board: &Board, p: &ClassicalParams, strong: Color) -> Option<i32> {
    if (pieces_of(board, Piece::Pawn) & (FILE_A | FILE_H)).is_empty() {
        return None;
    }
    let weak = opposite(strong);
    let king = board.king_sq(weak);
    let bishop = board.pieces(weak, Piece::Bishop).lsb();
    let pawn = board.pieces(strong, Piece::Pawn).lsb();
    let rank = relative_rank(strong, pawn);
    let push = if strong == Color::White { 8 } else { -8 };
    let ahead = |steps: i32| Square(crate::infra::to_u8(i32::from(pawn.0) + steps * push));

    if rank == 4 && !opposite_colors(bishop, pawn) {
        let d = distance(ahead(3), king);
        let king_index = i32::from(king.0);
        let strong_king_two_ahead = i32::from(board.king_sq(strong).0) + 2 * push;
        if d <= 2 && !(d == 0 && king_index == strong_king_two_ahead) {
            return Some(p.krpkb[0]);
        }
        return Some(p.krpkb[1]);
    }
    if rank == 5
        && distance(ahead(2), king) <= 1
        && ATTACKS.bishop(bishop, Bitboard::EMPTY).contains(ahead(1))
        && file_distance(bishop, pawn) >= 2
    {
        return Some(p.krpkb[2]);
    }
    None
}

/// Bishop and two pawns against bishop, the bishops on opposite colours:
/// the defender holding the square in front of the leading pawn.
fn bishop_pawns_vs_bishop(board: &Board, strong: Color) -> Option<i32> {
    let weak = opposite(strong);
    let strong_bishop = board.pieces(strong, Piece::Bishop).lsb();
    let weak_bishops = board.pieces(weak, Piece::Bishop);
    let weak_bishop = weak_bishops.lsb();
    if !opposite_colors(strong_bishop, weak_bishop) {
        return None;
    }
    let king = board.king_sq(weak);
    let pawns = board.pieces(strong, Piece::Pawn);
    let (first, second) = (pawns.lsb(), pawns.msb());
    let (block1, block2) = if relative_rank(strong, first) > relative_rank(strong, second) {
        (
            forward(strong, first),
            make_square(file_of(second), rank_of(first)),
        )
    } else {
        (
            forward(strong, second),
            make_square(file_of(first), rank_of(second)),
        )
    };
    let king_safe = opposite_colors(king, strong_bishop);
    let weak_bishop_sees = |sq: Square| (ATTACKS.bishop(sq, board.occupied()) & weak_bishops).any();

    match file_distance(first, second) {
        0 => (file_of(king) == file_of(block1)
            && relative_rank(strong, king) >= relative_rank(strong, block1)
            && king_safe)
            .then_some(DRAW),
        // Adjacent files: the king on one block square, the other held by
        // the bishop (or, from the first, the pawns a rank or more apart).
        1 => {
            let on_first = king == block1
                && (weak_bishop == block2
                    || weak_bishop_sees(block2)
                    || rank_distance(first, second) >= 2);
            let on_second = king == block2 && (weak_bishop == block1 || weak_bishop_sees(block1));
            (king_safe && (on_first || on_second)).then_some(DRAW)
        }
        _ => None,
    }
}

/// No enemy pawn ahead on the pawn's file or the files beside it.
fn pawn_passed(board: &Board, color: Color, sq: Square) -> bool {
    (board.pieces(opposite(color), Piece::Pawn) & passed_pawn_span(color, sq)).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_mirrors_the_pawn_onto_the_queenside_and_white() {
        // A black pawn on g4 is a White pawn on b5.
        assert_eq!(normalize(Color::Black, Square::G4, Square::G4), Square::B5);
    }
}
