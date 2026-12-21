//! The evaluation that needs attack maps: pieces and mobility, king safety,
//! threats, passed pawns and space.
//!
//! The maps are the evaluation's own, not the move generator's: a bishop
//! sees through queens, a rook through queens and its own rooks, and a piece
//! that blocks a line to its own king attacks only along that line.

use super::pawns::PawnEntry;
#[cfg(feature = "texel")]
use super::trace::{
    Target, add, constant, danger_reads, half, pair, pair_both, record_danger, record_mobility,
    truncated,
};
use super::{
    CENTER, CENTER_FILES, ClassicalParams, CountI32, DARK_SQUARES, KING_FLANK, Score, at_scale,
    distance, down, edge_file, family, file_mask, file_of, forward, forward_file, make_square,
    opposite, passed_pawn_span, pawn_attacks, pawn_double_attacks, pieces_of, rank_mask, rank_of,
    relative_rank, up,
};
use crate::board::geometry::{between, ray_through};
use crate::board::{ATTACKS, Bitboard, Board, Color, Piece, Square};

/// The attack maps of both sides and what the pieces' pass gathers.
struct Maps {
    /// Squares attacked by each side's pieces of one kind.
    by: [[Bitboard; 6]; 2],
    /// Squares attacked by each side.
    all: [Bitboard; 2],
    /// Squares attacked twice by each side (a pawn's diagonal x-ray not
    /// counted).
    twice: [Bitboard; 2],
    /// The squares around each king, less those two of its pawns defend.
    king_ring: [Bitboard; 2],
    /// A side's pieces that attack the enemy king ring, their weights, and
    /// their attacks next to the enemy king.
    attackers_count: [i32; 2],
    attackers_weight: [i32; 2],
    attacks_count: [i32; 2],
    mobility_area: [Bitboard; 2],
    mobility: [Score; 2],
    /// Pieces of either colour alone between a king and an enemy slider.
    blockers: [Bitboard; 2],
    /// A side's pieces that attack the enemy king ring, by kind from the
    /// knight, for the trace.
    #[cfg(feature = "texel")]
    attackers_by_kind: [[i32; 4]; 2],
}

/// Pieces, mobility, king safety, threats, passed pawns and space, from
/// White. `shelter` is each side's king safety from the pawn table.
pub(super) fn evaluate(
    board: &Board,
    p: &ClassicalParams,
    pawns: &PawnEntry,
    shelter: [Score; 2],
) -> Score {
    let mut maps = Maps::new(board, pawns);
    let mut score = Score::ZERO;
    score += maps.both_sides::<{ Piece::Knight as usize }>(board, p, pawns);
    score += maps.both_sides::<{ Piece::Bishop as usize }>(board, p, pawns);
    score += maps.both_sides::<{ Piece::Rook as usize }>(board, p, pawns);
    score += maps.both_sides::<{ Piece::Queen as usize }>(board, p, pawns);
    score += at_scale(p, family::MOBILITY, maps.mobility[0] - maps.mobility[1]);

    let npm: i32 = [Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen]
        .into_iter()
        .map(|piece| {
            super::CountI32::count_i32(pieces_of(board, piece)) * p.piece_value_mg[piece as usize]
        })
        .sum();
    let king = maps.king(board, p, Color::White, shelter[0])
        - maps.king(board, p, Color::Black, shelter[1]);
    score += at_scale(p, family::KING, king);
    let threats = maps.threats(board, p, Color::White) - maps.threats(board, p, Color::Black);
    score += at_scale(p, family::THREATS, threats);
    let passed =
        maps.passed(board, p, pawns, Color::White) - maps.passed(board, p, pawns, Color::Black);
    score += at_scale(p, family::PASSED, passed);
    let space = maps.space(board, p, npm, Color::White) - maps.space(board, p, npm, Color::Black);
    score += at_scale(p, family::SPACE, space);
    score
}

impl Maps {
    /// The kings' and pawns' maps, the king rings and the mobility areas.
    fn new(board: &Board, pawns: &PawnEntry) -> Self {
        let mut maps = Self {
            by: [[Bitboard::EMPTY; 6]; 2],
            all: [Bitboard::EMPTY; 2],
            twice: [Bitboard::EMPTY; 2],
            king_ring: [Bitboard::EMPTY; 2],
            attackers_count: [0; 2],
            attackers_weight: [0; 2],
            attacks_count: [0; 2],
            mobility_area: [Bitboard::EMPTY; 2],
            mobility: [Score::ZERO; 2],
            blockers: board.both_blockers(),
            #[cfg(feature = "texel")]
            attackers_by_kind: [[0; 4]; 2],
        };
        for us in [Color::White, Color::Black] {
            let them = opposite(us);
            let (u, t) = (us as usize, them as usize);
            let king = board.king_sq(us);
            let our_pawns = board.pieces(us, Piece::Pawn);
            let double_pawn = pawn_double_attacks(us, our_pawns);

            // Pawns with no move, or not yet past the third rank.
            let low_ranks = match us {
                Color::White => rank_mask(1) | rank_mask(2),
                Color::Black => rank_mask(6) | rank_mask(5),
            };
            let held = our_pawns & (down(us, board.occupied()) | low_ranks);
            maps.mobility_area[u] = !(held
                | board.pieces(us, Piece::King)
                | board.pieces(us, Piece::Queen)
                | maps.blockers[u]
                | pawns.attacks[t]);

            let king_attacks = ATTACKS.king(king);
            maps.by[u][Piece::King as usize] = king_attacks;
            maps.by[u][Piece::Pawn as usize] = pawns.attacks[u];
            maps.all[u] = king_attacks | pawns.attacks[u];
            maps.twice[u] = double_pawn | (king_attacks & pawns.attacks[u]);

            let ring_center = make_square(file_of(king).clamp(1, 6), rank_of(king).clamp(1, 6));
            let ring = ATTACKS.king(ring_center) | Bitboard::from(ring_center);
            maps.attackers_count[t] = (ring & pawns.attacks[t]).count_i32();
            maps.attacks_count[t] = 0;
            maps.attackers_weight[t] = 0;
            maps.king_ring[u] = ring & !double_pawn;
        }
        maps
    }

    /// Both sides' pieces of one kind, from White.
    fn both_sides<const KIND: usize>(
        &mut self,
        board: &Board,
        p: &ClassicalParams,
        pawns: &PawnEntry,
    ) -> Score {
        let terms = self.pieces::<KIND>(board, p, pawns, Color::White)
            - self.pieces::<KIND>(board, p, pawns, Color::Black);
        at_scale(p, family::KNIGHTS + KIND - 1, terms)
    }

    /// One side's pieces of one kind: their attacks, mobility and placement.
    /// Compiled once for each kind: a piece that branches on its own kind
    /// costs the engine 2% of its speed.
    fn pieces<const KIND: usize>(
        &mut self,
        board: &Board,
        p: &ClassicalParams,
        pawns: &PawnEntry,
        us: Color,
    ) -> Score {
        let piece = const { Piece::ALL[KIND] };
        let them = opposite(us);
        let (u, t) = (us as usize, them as usize);
        let occupied = board.occupied();
        let queens = pieces_of(board, Piece::Queen);
        let king = board.king_sq(us);
        let all_pawns = pieces_of(board, Piece::Pawn);
        let outpost_ranks = match us {
            Color::White => rank_mask(3) | rank_mask(4) | rank_mask(5),
            Color::Black => rank_mask(4) | rank_mask(3) | rank_mask(2),
        };
        let mut score = Score::ZERO;
        self.by[u][piece as usize] = Bitboard::EMPTY;

        for sq in board.pieces(us, piece) {
            let mut attacks = match piece {
                Piece::Bishop => ATTACKS.bishop(sq, occupied ^ queens),
                Piece::Rook => ATTACKS.rook(sq, occupied ^ queens ^ board.pieces(us, Piece::Rook)),
                Piece::Knight => ATTACKS.knight(sq),
                _ => ATTACKS.queen(sq, occupied),
            };
            if self.blockers[u].contains(sq) {
                attacks &= ray_through(king, sq);
            }
            self.twice[u] |= self.all[u] & attacks;
            self.by[u][piece as usize] |= attacks;
            self.all[u] |= attacks;

            if (attacks & self.king_ring[t]).any() {
                self.attackers_count[u] += 1;
                self.attackers_weight[u] += p.king_attack_weight[piece as usize - 1];
                #[cfg(feature = "texel")]
                {
                    self.attackers_by_kind[u][piece as usize - 1] += 1;
                }
                self.attacks_count[u] += (attacks & self.by[t][Piece::King as usize]).count_i32();
            }

            let mob = crate::infra::to_usize((attacks & self.mobility_area[u]).count_i32());
            self.mobility[u] += mobility(p, piece, mob);
            #[cfg(feature = "relational")]
            if super::relational::QUEENLESS && piece != Piece::Queen && queens.is_empty() {
                self.mobility[u] += super::relational::queenless_mobility(p, piece, mob);
            }
            traced! {
                let (mg, eg) = match piece {
                    Piece::Knight => (slot!(mobility_knight_mg), slot!(mobility_knight_eg)),
                    Piece::Bishop => (slot!(mobility_bishop_mg), slot!(mobility_bishop_eg)),
                    Piece::Rook => (slot!(mobility_rook_mg), slot!(mobility_rook_eg)),
                    _ => (slot!(mobility_queen_mg), slot!(mobility_queen_eg)),
                };
                record_mobility(us, mg + mob, eg + mob);
                if super::trace::cells() && queens.is_empty() && piece != Piece::Queen {
                    use super::trace::family::{E, MOBILITY, slot};
                    let cell = slot(E, MOBILITY[piece as usize - 1] + mob);
                    record_mobility(us, cell, cell + 1);
                }
            }

            match piece {
                Piece::Knight | Piece::Bishop => {
                    let outposts =
                        outpost_ranks & self.by[u][Piece::Pawn as usize] & !pawns.attack_span[t];
                    let factor = p.outpost_factor[usize::from(piece == Piece::Bishop)];
                    if outposts.contains(sq) {
                        score += Score::pair(p.outpost) * factor;
                        traced! {
                            pair(us, slot!(outpost), f64::from(factor));
                        }
                    } else if piece == Piece::Knight
                        && (outposts & attacks & !board.color_occ(us)).any()
                    {
                        score += Score::pair(p.reachable_outpost);
                        traced! {
                            pair(us, slot!(reachable_outpost), 1.0);
                        }
                    }
                    if down(us, all_pawns).contains(sq) {
                        score += Score::pair(p.minor_behind_pawn);
                        traced! {
                            pair(us, slot!(minor_behind_pawn), 1.0);
                        }
                    }
                    score -= Score::pair(p.king_protector) * distance(sq, king);
                    traced! {
                        pair(us, slot!(king_protector), -f64::from(distance(sq, king)));
                    }

                    if piece == Piece::Bishop {
                        let our_pawns = board.pieces(us, Piece::Pawn);
                        let blocked = our_pawns & down(us, occupied);
                        let same_colour = if DARK_SQUARES.contains(sq) {
                            DARK_SQUARES
                        } else {
                            !DARK_SQUARES
                        };
                        score -= Score::pair(p.bishop_pawns)
                            * (our_pawns & same_colour).count_i32()
                            * (p.bishop_pawns_base[0] + (blocked & CENTER_FILES).count_i32());
                        traced! {
                            let times = (our_pawns & same_colour).count_i32()
                                * (p.bishop_pawns_base[0] + (blocked & CENTER_FILES).count_i32());
                            pair(us, slot!(bishop_pawns), -f64::from(times));
                        }
                        if (ATTACKS.bishop(sq, all_pawns) & CENTER).more_than_one() {
                            score += Score::pair(p.long_diagonal_bishop);
                            traced! {
                                pair(us, slot!(long_diagonal_bishop), 1.0);
                            }
                        }
                    }
                }
                Piece::Rook => {
                    if (file_mask(file_of(sq)) & queens).any() {
                        score += Score::pair(p.rook_on_queen_file);
                        traced! {
                            pair(us, slot!(rook_on_queen_file), 1.0);
                        }
                    }
                    let file = file_mask(file_of(sq));
                    if (board.pieces(us, Piece::Pawn) & file).is_empty() {
                        let open = usize::from((board.pieces(them, Piece::Pawn) & file).is_empty());
                        score += Score::new(p.rook_on_file_mg[open], p.rook_on_file_eg[open]);
                        traced! {
                            half(us, Target::Mg, slot!(rook_on_file_mg) + open, 1.0);
                            half(us, Target::Eg, slot!(rook_on_file_eg) + open, 1.0);
                        }
                    } else if crate::infra::to_i32(mob) <= p.trapped_rook_mobility[0] {
                        let king_file = file_of(king);
                        if (king_file < 4) == (file_of(sq) < king_file) {
                            let cannot_castle = i32::from(!can_castle(board, us));
                            score -= Score::pair(p.trapped_rook)
                                * (p.trapped_rook_factor[0]
                                    + p.trapped_rook_factor[1] * cannot_castle);
                            traced! {
                                let times = p.trapped_rook_factor[0]
                                    + p.trapped_rook_factor[1] * cannot_castle;
                                pair(us, slot!(trapped_rook), -f64::from(times));
                            }
                        }
                    }
                }
                _ => {
                    let sliders =
                        board.pieces(them, Piece::Rook) | board.pieces(them, Piece::Bishop);
                    if slider_blockers(board, sliders, sq).any() {
                        score -= Score::pair(p.weak_queen);
                        traced! {
                            pair(us, slot!(weak_queen), -1.0);
                        }
                    }
                }
            }
        }
        score
    }

    /// The king's shelter and the danger to it.
    fn king(&self, board: &Board, p: &ClassicalParams, us: Color, shelter: Score) -> Score {
        let them = opposite(us);
        let (u, t) = (us as usize, them as usize);
        let king = board.king_sq(us);
        let mut score = shelter;
        let by_us = &self.by[u];
        let by_them = &self.by[t];

        // Attacked squares we defend at most once, and then only by the king
        // or the queen.
        let weak = self.all[t]
            & !self.twice[u]
            & (!self.all[u] | by_us[Piece::King as usize] | by_us[Piece::Queen as usize]);
        let safe = !board.color_occ(them) & (!self.all[u] | (weak & self.twice[t]));

        let without_queen = board.occupied() ^ board.pieces(us, Piece::Queen);
        let rook_lines = ATTACKS.rook(king, without_queen);
        let bishop_lines = ATTACKS.bishop(king, without_queen);

        let mut danger = 0;
        let mut unsafe_checks = Bitboard::EMPTY;
        let rook_checks = rook_lines & safe & by_them[Piece::Rook as usize];
        if rook_checks.any() {
            danger += p.safe_check[2];
        } else {
            unsafe_checks |= rook_lines & by_them[Piece::Rook as usize];
        }
        // A queen check counts only where no rook check is.
        let queen_checks = (rook_lines | bishop_lines)
            & by_them[Piece::Queen as usize]
            & safe
            & !by_us[Piece::Queen as usize]
            & !rook_checks;
        if queen_checks.any() {
            danger += p.safe_check[3];
        }
        // A bishop check counts only where no queen check is.
        let bishop_checks = bishop_lines & by_them[Piece::Bishop as usize] & safe & !queen_checks;
        if bishop_checks.any() {
            danger += p.safe_check[1];
        } else {
            unsafe_checks |= bishop_lines & by_them[Piece::Bishop as usize];
        }
        let knight_checks = ATTACKS.knight(king) & by_them[Piece::Knight as usize];
        if (knight_checks & safe).any() {
            danger += p.safe_check[0];
        } else {
            unsafe_checks |= knight_checks;
        }

        // Their attacks on our king's flank, those twice, and our defence.
        let camp = match us {
            Color::White => !(rank_mask(5) | rank_mask(6) | rank_mask(7)),
            Color::Black => !(rank_mask(0) | rank_mask(1) | rank_mask(2)),
        };
        let flank = KING_FLANK[usize::from(file_of(king))];
        let attacked = self.all[t] & flank & camp;
        let attacked_twice = attacked & self.twice[t];
        let defended = self.all[u] & flank & camp;
        let flank_attack = attacked.count_i32() + attacked_twice.count_i32();
        let flank_defense = defended.count_i32();

        danger += self.attackers_count[t] * self.attackers_weight[t]
            + p.danger_weak_ring[0] * (self.king_ring[u] & weak).count_i32()
            + p.danger_unsafe_checks[0] * unsafe_checks.count_i32()
            + p.danger_blockers[0] * self.blockers[u].count_i32()
            + p.danger_king_attacks[0] * self.attacks_count[t]
            + p.danger_flank_attack_mul[0] * flank_attack * flank_attack
                / p.danger_flank_attack_div[0]
            + (self.mobility[t] - self.mobility[u]).mg()
            - p.danger_no_queen[0] * i32::from(board.pieces(them, Piece::Queen).is_empty())
            - p.danger_knight_defender[0]
                * i32::from((by_us[Piece::Knight as usize] & by_us[Piece::King as usize]).any())
            - p.danger_shelter_mul[0] * score.mg() / p.danger_shelter_div[0]
            - p.danger_flank_defense[0] * flank_defense
            + p.danger_constant[0];

        traced! {
            let target = Target::Danger(us);
            let checks = [
                (knight_checks & safe).any(),
                bishop_checks.any(),
                rook_checks.any(),
                queen_checks.any(),
            ];
            for (kind, check) in checks.into_iter().enumerate() {
                add(target, slot!(safe_check) + kind, f64::from(i32::from(check)));
            }
            for kind in 0..4 {
                let times = self.attackers_count[t] * self.attackers_by_kind[t][kind];
                add(target, slot!(king_attack_weight) + kind, f64::from(times));
            }
            let counts = [
                (slot!(danger_weak_ring), (self.king_ring[u] & weak).count_i32()),
                (slot!(danger_unsafe_checks), unsafe_checks.count_i32()),
                (slot!(danger_blockers), self.blockers[u].count_i32()),
                (slot!(danger_king_attacks), self.attacks_count[t]),
                (
                    slot!(danger_no_queen),
                    -i32::from(board.pieces(them, Piece::Queen).is_empty()),
                ),
                (
                    slot!(danger_knight_defender),
                    -i32::from((by_us[Piece::Knight as usize] & by_us[Piece::King as usize]).any()),
                ),
                (slot!(danger_flank_defense), -flank_defense),
                (slot!(danger_constant), 1),
            ];
            for (flat, times) in counts {
                add(target, flat, f64::from(times));
            }
            let flank_squared = f64::from(flank_attack * flank_attack);
            let flank_div = f64::from(p.danger_flank_attack_div[0]);
            add(target, slot!(danger_flank_attack_mul), flank_squared / flank_div);
            truncated(target);
            // The shelter's part is bilinear in its multiplier and the
            // shelter's weights; the trace carries the weights' side.
            danger_reads(us, p.danger_shelter_mul[0], p.danger_shelter_div[0]);
        }
        traced! {
            let penalty = if danger > p.danger_threshold[0] {
                [danger * danger / p.danger_map_mg_div[0], danger / p.danger_map_eg_div[0]]
            } else {
                [0, 0]
            };
            record_danger(us, danger, penalty);
        }
        if danger > p.danger_threshold[0] {
            score -= Score::new(
                danger * danger / p.danger_map_mg_div[0],
                danger / p.danger_map_eg_div[0],
            );
        }
        if (pieces_of(board, Piece::Pawn) & flank).is_empty() {
            score -= Score::pair(p.pawnless_flank);
            traced! {
                pair(us, slot!(pawnless_flank), -1.0);
            }
        }
        score -= Score::pair(p.flank_attacks) * flank_attack;
        #[cfg(feature = "relational")]
        if super::relational::FLANK {
            let counts = [
                attacked.count_i32(),
                attacked_twice.count_i32(),
                defended.count_i32(),
                (self.twice[u] & flank & camp).count_i32(),
            ];
            score += super::relational::flank_counts(p, counts);
        }
        traced! {
            pair(us, slot!(flank_attacks), -f64::from(flank_attack));
            use super::trace::family::{G, slot};
            let counts = [
                attacked.count_i32(),
                attacked_twice.count_i32(),
                defended.count_i32(),
                (self.twice[u] & flank & camp).count_i32(),
            ];
            for (cell, count) in counts.into_iter().enumerate() {
                super::trace::family_count(us, slot(G, cell), f64::from(count));
            }
        }
        score
    }

    /// Threats on their pieces by kind of attacker and victim.
    fn threats(&self, board: &Board, p: &ClassicalParams, us: Color) -> Score {
        let them = opposite(us);
        let (u, t) = (us as usize, them as usize);
        let occupied = board.occupied();
        let mut score = Score::ZERO;

        let non_pawn_enemies = board.color_occ(them) & !pieces_of(board, Piece::Pawn);
        // Defended by a pawn, or twice and not attacked twice by us.
        let strongly_protected =
            self.by[t][Piece::Pawn as usize] | (self.twice[t] & !self.twice[u]);
        let defended = non_pawn_enemies & strongly_protected;
        let weak = board.color_occ(them) & !strongly_protected & self.all[u];

        if (defended | weak).any() {
            let minors = self.by[u][Piece::Knight as usize] | self.by[u][Piece::Bishop as usize];
            for sq in (defended | weak) & minors {
                score += victim_score(board, sq, &p.threat_by_minor_mg, &p.threat_by_minor_eg);
                traced! {
                    trace_victim(board, us, sq, slot!(threat_by_minor_mg), slot!(threat_by_minor_eg));
                    trace_defended_victim(board, us, sq, self.all[t], 0);
                }
            }
            for sq in weak & self.by[u][Piece::Rook as usize] {
                score += victim_score(board, sq, &p.threat_by_rook_mg, &p.threat_by_rook_eg);
                traced! {
                    trace_victim(board, us, sq, slot!(threat_by_rook_mg), slot!(threat_by_rook_eg));
                    trace_defended_victim(board, us, sq, self.all[t], 5);
                }
            }
            if (weak & self.by[u][Piece::King as usize]).any() {
                score += Score::pair(p.threat_by_king);
                traced! {
                    pair(us, slot!(threat_by_king), 1.0);
                }
            }
            let hanging = !self.all[t] | (non_pawn_enemies & self.twice[u]);
            score += Score::pair(p.hanging) * (weak & hanging).count_i32();
            traced! {
                pair(us, slot!(hanging), f64::from((weak & hanging).count_i32()));
            }
        }

        let restricted = self.all[t] & !strongly_protected & self.all[u];
        score += Score::pair(p.restricted_piece) * restricted.count_i32();
        traced! {
            pair(us, slot!(restricted_piece), f64::from(restricted.count_i32()));
        }

        // Protected or unattacked squares.
        let safe = !self.all[t] | self.all[u];
        let safe_pawns = board.pieces(us, Piece::Pawn) & safe;
        score += Score::pair(p.threat_by_safe_pawn)
            * (pawn_attacks(us, safe_pawns) & non_pawn_enemies).count_i32();
        traced! {
            let times = (pawn_attacks(us, safe_pawns) & non_pawn_enemies).count_i32();
            pair(us, slot!(threat_by_safe_pawn), f64::from(times));
        }

        // Safe pawn pushes that would attack a piece.
        let third_rank = match us {
            Color::White => rank_mask(2),
            Color::Black => rank_mask(5),
        };
        let mut pushes = up(us, board.pieces(us, Piece::Pawn)) & !occupied;
        pushes |= up(us, pushes & third_rank) & !occupied;
        pushes &= !self.by[t][Piece::Pawn as usize] & safe;
        score += Score::pair(p.threat_by_pawn_push)
            * (pawn_attacks(us, pushes) & non_pawn_enemies).count_i32();
        traced! {
            let times = (pawn_attacks(us, pushes) & non_pawn_enemies).count_i32();
            pair(us, slot!(threat_by_pawn_push), f64::from(times));
        }

        // Threats next move against their only queen.
        let their_queens = board.pieces(them, Piece::Queen);
        if their_queens.count() == 1 {
            let queen = their_queens.lsb();
            let safe = self.mobility_area[u] & !strongly_protected;
            let knight_hits = self.by[u][Piece::Knight as usize] & ATTACKS.knight(queen);
            score += Score::pair(p.knight_on_queen) * (knight_hits & safe).count_i32();
            traced! {
                pair(us, slot!(knight_on_queen), f64::from((knight_hits & safe).count_i32()));
            }
            let slider_hits = (self.by[u][Piece::Bishop as usize]
                & ATTACKS.bishop(queen, occupied))
                | (self.by[u][Piece::Rook as usize] & ATTACKS.rook(queen, occupied));
            score +=
                Score::pair(p.slider_on_queen) * (slider_hits & safe & self.twice[u]).count_i32();
            traced! {
                let times = (slider_hits & safe & self.twice[u]).count_i32();
                pair(us, slot!(slider_on_queen), f64::from(times));
            }
        }
        score
    }

    /// Passed pawns: by rank, the kings' distances, a free path, and halved
    /// for a candidate.
    fn passed(&self, board: &Board, p: &ClassicalParams, pawns: &PawnEntry, us: Color) -> Score {
        let them = opposite(us);
        let (u, t) = (us as usize, them as usize);
        let proximity = |color: Color, sq: Square| {
            distance(board.king_sq(color), sq).min(p.passed_king_distance_cap[0])
        };
        let heavy = pieces_of(board, Piece::Rook) | pieces_of(board, Piece::Queen);
        let all_pawns = pieces_of(board, Piece::Pawn);
        let mut score = Score::ZERO;

        for sq in pawns.passed[u] {
            #[cfg(feature = "texel")]
            let mark = super::trace::on().then(super::trace::mark);
            let rank = relative_rank(us, sq);
            let index = usize::from(rank) - 1;
            let mut bonus = Score::new(p.passed_rank_mg[index], p.passed_rank_eg[index]);
            traced! {
                half(us, Target::Mg, slot!(passed_rank_mg) + index, 1.0);
                half(us, Target::Eg, slot!(passed_rank_eg) + index, 1.0);
            }

            if rank > 2 {
                let r = i32::from(rank);
                let w = p.passed_weight_mul[0] * r - p.passed_weight_offset[0];
                let block = forward(us, sq);
                let kings = proximity(them, block) * p.passed_their_king_mul[0]
                    / p.passed_their_king_div[0]
                    - proximity(us, block) * p.passed_our_king[0];
                bonus += Score::new(0, kings * w);
                if rank != 6 {
                    bonus -= Score::new(0, proximity(us, forward(us, block)) * w);
                }
                traced! {
                    let theirs = proximity(them, block) * p.passed_their_king_mul[0]
                        / p.passed_their_king_div[0];
                    constant(us, 0, theirs * w);
                    let ours = proximity(us, block) * w;
                    half(us, Target::Eg, slot!(passed_our_king), -f64::from(ours));
                    if rank != 6 {
                        constant(us, 0, -proximity(us, forward(us, block)) * w);
                    }
                }

                if !board.occupied().contains(block) {
                    let to_queen = forward_file(us, sq);
                    let mut unsafe_squares = passed_pawn_span(us, sq);
                    let behind = forward_file(them, sq) & heavy;
                    if (board.color_occ(them) & behind).is_empty() {
                        unsafe_squares &= self.all[t];
                    }
                    let free = &p.passed_free;
                    let mut k = if unsafe_squares.is_empty() {
                        free[0]
                    } else if (unsafe_squares & to_queen).is_empty() {
                        free[1]
                    } else if !unsafe_squares.contains(block) {
                        free[2]
                    } else {
                        free[3]
                    };
                    if (board.color_occ(us) & behind).any() || self.all[u].contains(block) {
                        k += p.passed_defended[0];
                    }
                    bonus += Score::new(k * w, k * w);
                    traced! {
                        let free = if unsafe_squares.is_empty() {
                            0
                        } else if (unsafe_squares & to_queen).is_empty() {
                            1
                        } else if !unsafe_squares.contains(block) {
                            2
                        } else {
                            3
                        };
                        let w = f64::from(w);
                        pair_both(us, slot!(passed_free) + free, w);
                        if (board.color_occ(us) & behind).any() || self.all[u].contains(block) {
                            pair_both(us, slot!(passed_defended), w);
                        }
                    }
                }
            }

            // A candidate that needs more than one push to pass, or with a
            // pawn in front.
            let ahead = forward(us, sq);
            let passed_after_push =
                (board.pieces(them, Piece::Pawn) & passed_pawn_span(us, ahead)).is_empty();
            if !passed_after_push || all_pawns.contains(ahead) {
                bonus = bonus / p.passed_candidate_div[0];
                #[cfg(feature = "texel")]
                if let Some(mark) = mark {
                    super::trace::divide_since(mark, p.passed_candidate_div[0]);
                }
            }
            score += bonus - Score::pair(p.passed_file) * i32::from(edge_file(file_of(sq)));
            #[cfg(feature = "relational")]
            if super::relational::BLOCKER
                && (3..=6).contains(&rank)
                && let Some(ahead) = board.piece_at(forward(us, sq))
            {
                score += super::relational::passed_blocker(p, us, rank, ahead);
            }
            traced! {
                pair(us, slot!(passed_file), -f64::from(edge_file(file_of(sq))));
                if (3..=6).contains(&rank)
                    && let Some((color, man)) = board.piece_at(forward(us, sq))
                {
                    use super::trace::family::{I, ahead_of_passer, slot};
                    let own = color == us;
                    if let Some(cell) = ahead_of_passer(usize::from(rank), own, man as usize) {
                        super::trace::family_count(us, slot(I, cell), 1.0);
                    }
                }
            }
        }
        score
    }

    /// Safe squares behind our pawns on the centre files, in the opening.
    fn space(&self, board: &Board, p: &ClassicalParams, npm: i32, us: Color) -> Score {
        if npm < p.space_threshold[0] {
            return Score::ZERO;
        }
        let them = opposite(us);
        let t = them as usize;
        let ranks = match us {
            Color::White => rank_mask(1) | rank_mask(2) | rank_mask(3),
            Color::Black => rank_mask(6) | rank_mask(5) | rank_mask(4),
        };
        let our_pawns = board.pieces(us, Piece::Pawn);
        let safe = CENTER_FILES & ranks & !our_pawns & !self.by[t][Piece::Pawn as usize];
        let mut behind = our_pawns;
        behind |= down(us, behind);
        behind |= down(us, down(us, behind));
        let bonus = safe.count_i32() + (behind & safe & !self.all[t]).count_i32();
        let weight = board.color_occ(us).count_i32() - p.space_weight_offset[0];
        traced! {
            constant(us, bonus * weight * weight / p.space_divisor[0], 0);
        }
        Score::new(bonus * weight * weight / p.space_divisor[0], 0)
    }
}

/// The weight of a piece that reaches `squares` squares of its mobility area.
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
fn mobility(_: &ClassicalParams, piece: Piece, squares: usize) -> Score {
    super::params::MOBILITY[(piece as usize - 1) & 3][squares & 31]
}

#[cfg(any(feature = "tune", feature = "texel", test))]
fn mobility(p: &ClassicalParams, piece: Piece, squares: usize) -> Score {
    match piece {
        Piece::Knight => Score::new(p.mobility_knight_mg[squares], p.mobility_knight_eg[squares]),
        Piece::Bishop => Score::new(p.mobility_bishop_mg[squares], p.mobility_bishop_eg[squares]),
        Piece::Rook => Score::new(p.mobility_rook_mg[squares], p.mobility_rook_eg[squares]),
        _ => Score::new(p.mobility_queen_mg[squares], p.mobility_queen_eg[squares]),
    }
}

/// The threat's value by the kind of the piece on `sq`; nothing for a king,
/// which a legal position never has under attack here.
fn victim_score(board: &Board, sq: Square, mg: &[i32; 5], eg: &[i32; 5]) -> Score {
    match board.piece_at(sq) {
        Some((_, Piece::King)) | None => Score::ZERO,
        Some((_, piece)) => Score::new(mg[piece as usize], eg[piece as usize]),
    }
}

/// A threat on the piece on `sq`, traced in the tables at `mg` and `eg`.
#[cfg(feature = "texel")]
fn trace_victim(board: &Board, us: Color, sq: Square, mg: usize, eg: usize) {
    use super::trace::{Target, half};
    if let Some((_, piece)) = board.piece_at(sq)
        && piece != Piece::King
    {
        half(us, Target::Mg, mg + piece as usize, 1.0);
        half(us, Target::Eg, eg + piece as usize, 1.0);
    }
}

/// Family F: a threat on a piece its side defends, the attacker's first cell
/// `first` (0 a minor, 5 a rook) plus the victim's kind.
#[cfg(feature = "texel")]
fn trace_defended_victim(board: &Board, us: Color, sq: Square, defended: Bitboard, first: usize) {
    use super::trace::family::{F, slot};
    if let Some((_, piece)) = board.piece_at(sq)
        && piece != Piece::King
        && defended.contains(sq)
    {
        super::trace::family_count(us, slot(F, first + piece as usize), 1.0);
    }
}

/// Whether the side keeps any castling right.
fn can_castle(board: &Board, us: Color) -> bool {
    let own = match us {
        Color::White => 0b0011,
        Color::Black => 0b1100,
    };
    board.castling().0 & own != 0
}

/// The pieces of either colour that stand alone between `target` and one of
/// `sliders` aligned with it.
fn slider_blockers(board: &Board, sliders: Bitboard, target: Square) -> Bitboard {
    let rooks_and_queens = pieces_of(board, Piece::Rook) | pieces_of(board, Piece::Queen);
    let bishops_and_queens = pieces_of(board, Piece::Bishop) | pieces_of(board, Piece::Queen);
    let snipers = ((ATTACKS.rook_rays(target) & rooks_and_queens)
        | (ATTACKS.bishop_rays(target) & bishops_and_queens))
        & sliders;
    let occupancy = board.occupied() ^ snipers;
    let mut blockers = Bitboard::EMPTY;
    for sniper in snipers {
        let line = between(target, sniper) & occupancy;
        if line.any() && !line.more_than_one() {
            blockers |= line;
        }
    }
    blockers
}
