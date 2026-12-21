//! The pawn table: for one placement of the pawns, each side's pawn-structure
//! score, its passed pawns, its pawn attacks and their span, and, kept beside
//! them by king square and castling rights, each king's shelter and storm.

#[cfg(feature = "texel")]
use super::trace::{Target, half, pair, truncated};
use super::{
    ClassicalParams, Score, adjacent_files, backward, distance, edge_file, file_mask, file_of,
    forward, forward_file, forward_ranks, opposite, passed_pawn_span, pawn_attack_span,
    pawn_attacks, pawn_double_attacks, pieces_of, rank_mask, rank_of, relative_rank,
    relative_square, up,
};
use crate::board::{ATTACKS, Bitboard, Board, CastlingRights, Color, Piece, Square};

/// Entries a table holds.
pub(super) const TABLE_SIZE: usize = 16_384;

/// No king square cached.
const NO_KING: u8 = 64;

#[derive(Clone, Copy)]
pub(super) struct PawnEntry {
    /// White's and Black's pawns; all squares set for an empty slot, which
    /// no placement of pawns is.
    key: [u64; 2],
    pub(super) score: [Score; 2],
    pub(super) passed: [Bitboard; 2],
    pub(super) attacks: [Bitboard; 2],
    /// The pawn attacks and the squares ahead on the files beside each pawn
    /// that is neither backward nor blocked.
    pub(super) attack_span: [Bitboard; 2],
    /// The king square and the side's castling rights the cached king
    /// safety was computed for.
    king_square: [u8; 2],
    castling: [u8; 2],
    king_safety: [Score; 2],
}

impl PawnEntry {
    pub(super) const EMPTY: Self = Self {
        key: [u64::MAX; 2],
        score: [Score::ZERO; 2],
        passed: [Bitboard::EMPTY; 2],
        attacks: [Bitboard::EMPTY; 2],
        attack_span: [Bitboard::EMPTY; 2],
        king_square: [NO_KING; 2],
        castling: [0; 2],
        king_safety: [Score::ZERO; 2],
    };

    /// Passed pawns of both sides.
    pub(super) fn passed_count(&self) -> i32 {
        super::CountI32::count_i32(self.passed[0] | self.passed[1])
    }

    /// The side's king safety from its pawns: computed when its king or its
    /// castling rights differ from the cached one's.
    pub(super) fn king_safety(&mut self, board: &Board, p: &ClassicalParams, us: Color) -> Score {
        let king = board.king_sq(us);
        let rights = castling_rights(board, us);
        let side = us as usize;
        if self.king_square[side] != king.0 || self.castling[side] != rights {
            self.king_square[side] = king.0;
            self.castling[side] = rights;
            self.king_safety[side] = compute_king_safety(board, p, us, king, rights);
        }
        self.king_safety[side]
    }
}

/// The side's own castling rights.
fn castling_rights(board: &Board, us: Color) -> u8 {
    let own = match us {
        Color::White => CastlingRights::WHITE_KINGSIDE.0 | CastlingRights::WHITE_QUEENSIDE.0,
        Color::Black => CastlingRights::BLACK_KINGSIDE.0 | CastlingRights::BLACK_QUEENSIDE.0,
    };
    board.castling().0 & own
}

/// The position's pawn entry, computed when its slot holds other pawns.
pub(super) fn probe<'a>(
    table: &'a mut [PawnEntry],
    board: &Board,
    p: &ClassicalParams,
) -> &'a mut PawnEntry {
    let key = [
        board.pieces(Color::White, Piece::Pawn).0,
        board.pieces(Color::Black, Piece::Pawn).0,
    ];
    let slot = crate::infra::index(board.pawn_key()) & (TABLE_SIZE - 1);
    let entry = &mut table[slot];
    let stale = entry.key != key;
    // A traced evaluation sees every pawn term.
    #[cfg(feature = "texel")]
    let stale = stale || super::trace::on();
    if stale {
        *entry = PawnEntry {
            key,
            ..PawnEntry::EMPTY
        };
        for us in [Color::White, Color::Black] {
            entry.score[us as usize] = evaluate_side(board, p, us, entry);
        }
        #[cfg(feature = "texel")]
        if super::trace::cells() {
            trace_pawn_pairs(board);
        }
    }
    entry
}

/// The pawn-pair families' counts, each side in its own view: two own pawns,
/// and an own pawn with an enemy one.
#[cfg(feature = "texel")]
fn trace_pawn_pairs(board: &Board) {
    use super::trace::family::{A, B, enemy_pair, own_pair, slot};
    let view = |color: Color, us: Color| -> Vec<(usize, usize)> {
        board
            .pieces(color, Piece::Pawn)
            .map(|sq| {
                let own = relative_square(us, sq);
                (usize::from(file_of(own)), usize::from(rank_of(own)))
            })
            .collect()
    };
    for us in [Color::White, Color::Black] {
        let ours = view(us, us);
        let theirs = view(opposite(us), us);
        for (i, &a) in ours.iter().enumerate() {
            for &b in &ours[i + 1..] {
                if let Some(cell) = own_pair(a, b) {
                    super::trace::family_count(us, slot(A, cell), 1.0);
                }
            }
            for &b in &theirs {
                if let Some(cell) = enemy_pair(a, b) {
                    super::trace::family_count(us, slot(B, cell), 1.0);
                }
            }
        }
    }
}

/// One side's pawn structure; fills its passed pawns, attacks and span.
fn evaluate_side(board: &Board, p: &ClassicalParams, us: Color, entry: &mut PawnEntry) -> Score {
    let them = opposite(us);
    let ours = board.pieces(us, Piece::Pawn);
    let theirs = board.pieces(them, Piece::Pawn);
    let double_attacked_by_them = pawn_double_attacks(them, theirs);
    let side = us as usize;
    entry.passed[side] = Bitboard::EMPTY;
    entry.attacks[side] = pawn_attacks(us, ours);
    entry.attack_span[side] = entry.attacks[side];

    let mut score = Score::ZERO;
    for sq in ours {
        let rank = relative_rank(us, sq);
        let ahead = forward(us, sq);
        let behind = backward(us, sq);
        let opposed = (theirs & forward_file(us, sq)).any();
        let blocked = theirs & Bitboard::from(ahead);
        let stoppers = theirs & passed_pawn_span(us, sq);
        let lever = theirs & ATTACKS.pawn(us, sq);
        let lever_push = theirs & ATTACKS.pawn(us, ahead);
        let doubled = ours.contains(behind);
        let neighbours = ours & adjacent_files(sq);
        let phalanx = neighbours & rank_mask(rank_of(sq));
        let support = neighbours & rank_mask(rank_of(behind));

        // Behind every pawn of its side on the files beside it, and unable
        // to advance safely.
        let is_backward =
            (neighbours & forward_ranks(them, ahead)).is_empty() && (lever_push | blocked).any();
        if !is_backward && blocked.is_empty() {
            entry.attack_span[side] |= pawn_attack_span(us, sq);
        }

        // Passed: no stoppers but levers; or only push-levers, outnumbered
        // by its phalanx; or one blocker on the fifth or beyond that a
        // supporting pawn can lever.
        let passed = (stoppers ^ lever).is_empty()
            || ((stoppers ^ lever_push).is_empty() && phalanx.count() >= lever_push.count())
            || (stoppers == blocked
                && rank >= 4
                && (up(us, support) & !(theirs | double_attacked_by_them)).any());
        if passed {
            entry.passed[side] |= Bitboard::from(sq);
        }

        if (support | phalanx).any() {
            let r = i32::from(rank);
            let v = p.pawn_connected[usize::from(rank) - 1]
                * (p.pawn_connected_factor[0] + i32::from(phalanx.any()) - i32::from(opposed))
                + p.pawn_connected_support[0] * super::CountI32::count_i32(support);
            score += Score::new(
                v,
                v * (r - p.pawn_connected_eg_rank_offset[0]) / p.pawn_connected_eg_divisor[0],
            );
            traced! {
                let times = f64::from(
                    p.pawn_connected_factor[0] + i32::from(phalanx.any()) - i32::from(opposed),
                );
                let supports = f64::from(super::CountI32::count_i32(support));
                let eg = f64::from(r - p.pawn_connected_eg_rank_offset[0])
                    / f64::from(p.pawn_connected_eg_divisor[0]);
                let base = slot!(pawn_connected) + usize::from(rank) - 1;
                half(us, Target::Mg, base, times);
                half(us, Target::Eg, base, times * eg);
                half(us, Target::Mg, slot!(pawn_connected_support), supports);
                half(us, Target::Eg, slot!(pawn_connected_support), supports * eg);
                truncated(Target::Eg);
            }
        } else if neighbours.is_empty() {
            score -= Score::pair(p.pawn_isolated)
                + Score::pair(p.pawn_weak_unopposed) * i32::from(!opposed);
            traced! {
                pair(us, slot!(pawn_isolated), -1.0);
                pair(us, slot!(pawn_weak_unopposed), -f64::from(i32::from(!opposed)));
            }
        } else if is_backward {
            score -= Score::pair(p.pawn_backward)
                + Score::pair(p.pawn_weak_unopposed) * i32::from(!opposed);
            traced! {
                pair(us, slot!(pawn_backward), -1.0);
                pair(us, slot!(pawn_weak_unopposed), -f64::from(i32::from(!opposed)));
            }
        }

        if support.is_empty() {
            score -= Score::pair(p.pawn_doubled) * i32::from(doubled)
                + Score::pair(p.pawn_weak_lever) * i32::from(lever.more_than_one());
            traced! {
                pair(us, slot!(pawn_doubled), -f64::from(i32::from(doubled)));
                pair(us, slot!(pawn_weak_lever), -f64::from(i32::from(lever.more_than_one())));
            }
        }
    }
    #[cfg(feature = "relational")]
    if super::relational::PAWN_PAIRS {
        score += super::relational::pawn_pairs(p, us, ours, theirs);
    }
    score
}

/// The rank of the pawn of `bb` nearest `us`, from its side, 0 when there is
/// none: without a branch, since a file's pawns follow no pattern.
#[inline(always)]
fn nearest_rank(us: Color, bb: Bitboard) -> u8 {
    let before = match us {
        Color::White => bb.0.trailing_zeros(),
        Color::Black => bb.0.leading_zeros(),
    };
    crate::infra::to_u8(before >> 3 & 7)
}

/// The king's shelter: on the king's file and the two beside it (the b and
/// g files for a king on the edge), our nearest pawn ahead and their storm.
fn shelter(board: &Board, p: &ClassicalParams, us: Color, king: Square) -> Score {
    let them = opposite(us);
    let pawns = pieces_of(board, Piece::Pawn) & !forward_ranks(them, king);
    let ours = pawns & board.pieces(us, Piece::Pawn);
    let theirs = pawns & board.pieces(them, Piece::Pawn);

    let mut bonus = Score::pair(p.shelter_base);
    traced! {
        pair(us, slot!(shelter_base), 1.0);
    }
    let center = file_of(king).clamp(1, 6);
    for file in center - 1..=center + 1 {
        let our_rank = nearest_rank(us, ours & file_mask(file));
        let their_rank = nearest_rank(us, theirs & file_mask(file));

        let index = usize::from(edge_file(file)) * 7;
        bonus += Score::new(p.shelter_strength[index + usize::from(our_rank)], 0);
        let blocked = our_rank != 0 && our_rank + 1 == their_rank;
        let storm = [
            Score::new(p.unblocked_storm[index + usize::from(their_rank)], 0),
            Score::pair(p.blocked_storm) * i32::from(their_rank == 2),
        ];
        bonus -= storm[usize::from(blocked)];
        traced! {
            let strength = slot!(shelter_strength) + index + usize::from(our_rank);
            half(us, Target::Mg, strength, 1.0);
            if blocked {
                pair(us, slot!(blocked_storm), -f64::from(i32::from(their_rank == 2)));
            } else {
                let storm = slot!(unblocked_storm) + index + usize::from(their_rank);
                half(us, Target::Mg, storm, -1.0);
            }
        }
    }
    bonus
}

/// The shelter where the king stands, or after castling when that is
/// better in the middlegame, and the endgame's pull toward the nearest pawn.
fn compute_king_safety(
    board: &Board,
    p: &ClassicalParams,
    us: Color,
    king: Square,
    rights: u8,
) -> Score {
    let (kingside, queenside) = match us {
        Color::White => (
            CastlingRights::WHITE_KINGSIDE.0,
            CastlingRights::WHITE_QUEENSIDE.0,
        ),
        Color::Black => (
            CastlingRights::BLACK_KINGSIDE.0,
            CastlingRights::BLACK_QUEENSIDE.0,
        ),
    };
    // A traced evaluation keeps the terms of the shelter chosen.
    #[cfg(feature = "texel")]
    let mark = super::trace::on().then(super::trace::mark);
    #[cfg(feature = "texel")]
    let candidate = || mark.map(super::trace::take_since);
    let mut best = shelter(board, p, us, king);
    #[cfg(feature = "texel")]
    let mut best_terms = candidate();
    if rights & kingside != 0 {
        let castled = shelter(board, p, us, relative_square(us, Square::G1));
        #[cfg(feature = "texel")]
        let terms = candidate();
        if best.mg() < castled.mg() {
            best = castled;
            #[cfg(feature = "texel")]
            {
                best_terms = terms;
            }
        }
    }
    if rights & queenside != 0 {
        let castled = shelter(board, p, us, relative_square(us, Square::C1));
        #[cfg(feature = "texel")]
        let terms = candidate();
        if best.mg() < castled.mg() {
            best = castled;
            #[cfg(feature = "texel")]
            {
                best_terms = terms;
            }
        }
    }
    #[cfg(feature = "texel")]
    if let Some(terms) = best_terms {
        super::trace::record_shelter(us, terms);
    }

    let pawns = board.pieces(us, Piece::Pawn);
    let nearest = if pawns.is_empty() {
        0
    } else if (pawns & ATTACKS.king(king)).any() {
        1
    } else {
        pawns.map(|sq| distance(king, sq)).min().unwrap_or(0)
    };
    traced! {
        half(us, Target::Eg, slot!(king_pawn_distance), -f64::from(nearest));
    }
    best - Score::new(0, p.king_pawn_distance[0] * nearest)
}
