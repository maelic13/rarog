//! Fast pin-aware static exchange evaluation (SEE).
//!
//! Computes `attackers_to(target, occupied)` once, exits immediately on
//! undefended targets before any pin/sniper work, computes empty-board king
//! snipers lazily per side with zero PEXT lookups, outlines cold pin filtering
//! and discovered-check checks, handles back-rank pawn promotions inline, and
//! always orders the king last regardless of `values[King]`.

use super::*;

#[inline(always)]
const fn is_standard_order(values: SeeValues) -> bool {
    let v = values.as_array();
    v[0] <= v[1] && v[1] <= v[2] && v[2] <= v[3] && v[3] <= v[4]
}

/// Non-king piece order sorted ascending by `values`, used only when a caller
/// injects a non-monotone value vector.
#[cold]
#[inline(never)]
fn custom_non_king_order(values: SeeValues) -> [Piece; 5] {
    let mut order = [
        Piece::Pawn,
        Piece::Knight,
        Piece::Bishop,
        Piece::Rook,
        Piece::Queen,
    ];
    for i in 1..5 {
        let key = order[i];
        let key_v = values.value(key);
        let mut j = i;
        while j > 0 && values.value(order[j - 1]) > key_v {
            order[j] = order[j - 1];
            j -= 1;
        }
        order[j] = key;
    }
    order
}

impl Board {
    /// Enemy sliders standing on empty-board rays from `side`'s king (0 PEXT lookups).
    #[inline(always)]
    fn see_snipers_for(&self, side: Color, bq: Bitboard, rq: Bitboard) -> Bitboard {
        let king = self.king_sq(side);
        let enemy_occ = self.by_color[(!side) as usize];
        ((ATTACKS.bishop_rays(king) & bq) | (ATTACKS.rook_rays(king) & rq)) & enemy_occ
    }

    #[cold]
    #[inline(never)]
    fn see_pin_filtered(
        &self,
        raw: Bitboard,
        side: Color,
        occupied: Bitboard,
        target_bb: Bitboard,
        side_snipers: Bitboard,
    ) -> Bitboard {
        let king = self.king_sq(side);
        let mut pinned_away = Bitboard::EMPTY;
        let mut snipers = side_snipers;
        while snipers.any() {
            let sniper = snipers.pop_lsb();
            if (ray_through(king, sniper) & target_bb).any() {
                continue;
            }
            let b = between(king, sniper) & occupied;
            if b.any() && !b.more_than_one() {
                pinned_away |= b;
            }
        }
        raw & !pinned_away
    }

    /// True if vacating `from` (by `mover_side`) uncovers a slider attack on
    /// `!mover_side`'s king away from `target_bb`.
    #[inline(always)]
    fn see_discovers_check(
        &self,
        from: Square,
        target_bb: Bitboard,
        enemy: Color,
        occupied: Bitboard,
        enemy_snipers: Bitboard,
    ) -> bool {
        let active = enemy_snipers & occupied;
        if active.is_empty() {
            return false;
        }
        let enemy_king = self.king_sq(enemy);
        if (ATTACKS.queen_rays(enemy_king) & Bitboard::from(from)).is_empty() {
            return false;
        }
        self.see_discovers_check_cold(enemy_king, from, target_bb, occupied, active)
    }

    #[cold]
    #[inline(never)]
    fn see_discovers_check_cold(
        &self,
        enemy_king: Square,
        from: Square,
        target_bb: Bitboard,
        occupied: Bitboard,
        enemy_snipers: Bitboard,
    ) -> bool {
        let line = ray_through(enemy_king, from);
        if (line & target_bb).any() {
            return false;
        }
        let mut aligned = enemy_snipers & line;
        while aligned.any() {
            let sniper = aligned.pop_lsb();
            if (between(enemy_king, sniper) & occupied).is_empty() {
                return true;
            }
        }
        false
    }

    #[cold]
    #[inline(never)]
    fn see_promo_threat(
        &self,
        attackers: Bitboard,
        side: Color,
        occupied: Bitboard,
        target_bb: Bitboard,
        side_snipers: Bitboard,
        values: SeeValues,
    ) -> i32 {
        let bonus = (values.value(Piece::Queen) - values.value(Piece::Pawn)).max(0);
        if bonus == 0 {
            return 0;
        }
        let raw_pawns = attackers
            & self.by_color[side as usize]
            & self.by_type[Piece::Pawn as usize]
            & occupied;
        if raw_pawns.is_empty() {
            return 0;
        }
        let active_snipers = side_snipers & occupied;
        let pawns = if active_snipers.any() {
            self.see_pin_filtered(raw_pawns, side, occupied, target_bb, active_snipers)
        } else {
            raw_pawns
        };
        if pawns.any() { bonus } else { 0 }
    }

    /// Pick the least-valuable legal non-king attacker for `side`.
    #[inline(always)]
    fn pick_lva_non_king(
        &self,
        side_attackers: Bitboard,
        side: Color,
        occupied: Bitboard,
        target_bb: Bitboard,
        side_snipers: Bitboard,
        values: SeeValues,
    ) -> Option<(Bitboard, Piece)> {
        if is_standard_order(values) {
            if side_snipers.is_empty() {
                for pt in [
                    Piece::Pawn,
                    Piece::Knight,
                    Piece::Bishop,
                    Piece::Rook,
                    Piece::Queen,
                ] {
                    let raw = side_attackers & self.by_type[pt as usize];
                    if raw.any() {
                        return Some((raw, pt));
                    }
                }
            } else {
                for pt in [
                    Piece::Pawn,
                    Piece::Knight,
                    Piece::Bishop,
                    Piece::Rook,
                    Piece::Queen,
                ] {
                    let raw = side_attackers & self.by_type[pt as usize];
                    if raw.any() {
                        let candidates =
                            self.see_pin_filtered(raw, side, occupied, target_bb, side_snipers);
                        if candidates.any() {
                            return Some((candidates, pt));
                        }
                    }
                }
            }
            return None;
        }

        let order = custom_non_king_order(values);
        for pt in order {
            let raw = side_attackers & self.by_type[pt as usize];
            if raw.any() {
                let candidates = if side_snipers.any() {
                    self.see_pin_filtered(raw, side, occupied, target_bb, side_snipers)
                } else {
                    raw
                };
                if candidates.any() {
                    return Some((candidates, pt));
                }
            }
        }
        None
    }

    #[inline(always)]
    pub fn see(&self, mv: Move) -> i32 {
        crate::diag_count!(board_see_full_calls);
        self.see_with_values(mv, PRODUCTION_SEE_VALUES)
    }

    pub fn see_with_values(&self, mv: Move, values: SeeValues) -> i32 {
        if mv.is_castling() {
            return 0;
        }
        let Some(victim) = self.captured_piece(mv) else {
            return if mv.is_promo() {
                values.value(mv.promo_piece()) - values.value(Piece::Pawn)
            } else {
                0
            };
        };

        let us = self.side_to_move;
        let them = !us;
        let from = mv.from_sq();
        let target = mv.to_sq();
        let from_bb = Bitboard::from(from);
        let target_bb = Bitboard::from(target);

        let moving = self.occupant_type(from);
        let mut occupant = if mv.is_promo() {
            mv.promo_piece()
        } else {
            moving
        };

        let mut gains = [0i32; 32];
        gains[0] = values.value(victim)
            + if mv.is_promo() {
                values.value(occupant) - values.value(Piece::Pawn)
            } else {
                0
            };
        if moving == Piece::King {
            return gains[0];
        }

        let mut occupied = self.occupied ^ from_bb;
        let ep_cap_sq = if mv.is_en_passant() {
            let cap = if us == Color::White {
                Square(target.0 - 8)
            } else {
                Square(target.0 + 8)
            };
            occupied ^= Bitboard::from(cap);
            Some(cap)
        } else {
            occupied &= !target_bb;
            None
        };

        let mut attackers = self.attackers_to(target, occupied);
        if (attackers & self.by_color[them as usize]).is_empty() {
            return gains[0];
        }

        let queens = self.by_type[Piece::Queen as usize];
        let bq = self.by_type[Piece::Bishop as usize] | queens;
        let rq = self.by_type[Piece::Rook as usize] | queens;
        let snipers = [
            self.see_snipers_for(Color::White, bq, rq),
            self.see_snipers_for(Color::Black, bq, rq),
        ];

        if self.see_discovers_check(from, target_bb, them, occupied, snipers[them as usize]) {
            return gains[0];
        }
        if let Some(ep_cap) = ep_cap_sq
            && self.see_discovers_check(ep_cap, target_bb, them, occupied, snipers[them as usize])
        {
            return gains[0];
        }

        let promo_sq = matches!(target.rank(), Rank::R1 | Rank::R8);
        let promo_bonus = values.value(Piece::Queen) - values.value(Piece::Pawn);

        let mut side = them;
        let mut depth = 0usize;
        loop {
            attackers &= occupied;
            let side_attackers = attackers & self.by_color[side as usize];
            if side_attackers.is_empty() {
                break;
            }

            let side_snipers = snipers[side as usize] & occupied;
            let Some((attacker_bb, pt)) = self.pick_lva_non_king(
                side_attackers,
                side,
                occupied,
                target_bb,
                side_snipers,
                values,
            ) else {
                if (side_attackers & self.by_type[Piece::King as usize]).any()
                    && (attackers & self.by_color[(!side) as usize]).is_empty()
                {
                    depth += 1;
                    gains[depth] = values.value(occupant) - gains[depth - 1];
                }
                break;
            };

            depth += 1;
            let promotes = promo_sq && pt == Piece::Pawn;
            gains[depth] =
                values.value(occupant) + if promotes { promo_bonus } else { 0 } - gains[depth - 1];
            occupant = if promotes { Piece::Queen } else { pt };

            let lva_bit = Bitboard(attacker_bb.0 & attacker_bb.0.wrapping_neg());
            occupied ^= lva_bit;
            let opp = !side;
            if self.see_discovers_check(
                lva_bit.lsb(),
                target_bb,
                opp,
                occupied,
                snipers[opp as usize],
            ) {
                break;
            }
            attackers &= occupied;
            if matches!(pt, Piece::Pawn | Piece::Bishop | Piece::Queen) {
                attackers |= ATTACKS.bishop(target, occupied) & bq & occupied;
            }
            if matches!(pt, Piece::Rook | Piece::Queen) {
                attackers |= ATTACKS.rook(target, occupied) & rq & occupied;
            }
            side = opp;
        }

        while depth > 0 {
            depth -= 1;
            gains[depth] = -gains[depth + 1].max(-gains[depth]);
        }
        gains[0]
    }

    #[inline(always)]
    pub fn see_ge(&self, mv: Move, threshold: i32) -> bool {
        crate::diag_count!(board_see_threshold_calls);
        self.see_ge_impl(mv, threshold, QuietSee::Gain, PRODUCTION_SEE_VALUES)
    }

    #[inline(always)]
    pub fn see_ge_with_values(&self, mv: Move, threshold: i32, values: SeeValues) -> bool {
        self.see_ge_impl(mv, threshold, QuietSee::Gain, values)
    }

    #[inline(always)]
    pub fn see_ge_exchange_with_values(&self, mv: Move, threshold: i32, values: SeeValues) -> bool {
        self.see_ge_impl(mv, threshold, QuietSee::Exchange, values)
    }

    #[inline(always)]
    fn see_ge_impl(&self, mv: Move, threshold: i32, quiet: QuietSee, values: SeeValues) -> bool {
        let target = mv.to_sq();
        let from = mv.from_sq();
        let us = self.side_to_move;
        let them = !us;

        let (initial_gain, occupant, is_ep) = if mv.is_normal() {
            let cap_enc = self.mailbox[target.index()];
            let gain = if cap_enc == NO_PIECE {
                if matches!(quiet, QuietSee::Gain) {
                    return 0 >= threshold;
                }
                0
            } else {
                values.value(piece_of_enc(cap_enc))
            };
            if gain - threshold < 0 {
                return false;
            }
            let moving = self.occupant_type(from);
            if moving == Piece::King {
                return true;
            }
            (gain, moving, false)
        } else {
            if mv.is_castling() {
                return threshold <= 0;
            }
            let is_ep = mv.is_en_passant();
            let captured = if is_ep {
                Some(Piece::Pawn)
            } else {
                let enc = self.mailbox[target.index()];
                (enc != NO_PIECE).then(|| piece_of_enc(enc))
            };
            let is_promo = mv.is_promo();
            if captured.is_none() && matches!(quiet, QuietSee::Gain) {
                let gain = if is_promo {
                    values.value(mv.promo_piece()) - values.value(Piece::Pawn)
                } else {
                    0
                };
                return gain >= threshold;
            }
            let gain = captured.map_or(0, |p| values.value(p))
                + if is_promo {
                    values.value(mv.promo_piece()) - values.value(Piece::Pawn)
                } else {
                    0
                };
            if gain - threshold < 0 {
                return false;
            }
            let occupant = if is_promo {
                mv.promo_piece()
            } else {
                self.occupant_type(from)
            };
            (gain, occupant, is_ep)
        };

        let mut balance = initial_gain - threshold;
        let promo_sq = matches!(target.rank(), Rank::R1 | Rank::R8);
        balance = values.value(occupant) - balance;
        if balance <= 0 && !promo_sq {
            return true;
        }

        let from_bb = Bitboard::from(from);
        let target_bb = Bitboard::from(target);

        let mut occupied = self.occupied ^ from_bb;
        let ep_cap_sq = if is_ep {
            let cap = if us == Color::White {
                Square(target.0 - 8)
            } else {
                Square(target.0 + 8)
            };
            occupied ^= Bitboard::from(cap);
            Some(cap)
        } else {
            occupied &= !target_bb;
            None
        };

        let mut attackers = self.attackers_to(target, occupied);
        // Immediate no-defender exit: skips all sniper/pin/discovered-check work.
        if (attackers & self.by_color[them as usize]).is_empty() {
            return true;
        }

        let queens = self.by_type[Piece::Queen as usize];
        let bq = self.by_type[Piece::Bishop as usize] | queens;
        let rq = self.by_type[Piece::Rook as usize] | queens;

        // Compute `them`'s snipers first; `us`'s snipers are computed lazily only
        // if the exchange continues past `them`'s initial recapture.
        let snipers_them = self.see_snipers_for(them, bq, rq);
        if self.see_discovers_check(from, target_bb, them, occupied, snipers_them) {
            return true;
        }
        if let Some(ep_cap) = ep_cap_sq
            && self.see_discovers_check(ep_cap, target_bb, them, occupied, snipers_them)
        {
            return true;
        }
        if promo_sq
            && balance
                + self.see_promo_threat(attackers, them, occupied, target_bb, snipers_them, values)
                <= 0
        {
            return true;
        }

        let mut snipers_us: Option<Bitboard> = None;
        let mut side = us;
        let mut result: i32 = 1;
        loop {
            side = !side;
            attackers &= occupied;
            let side_attackers = attackers & self.by_color[side as usize];
            if side_attackers.is_empty() {
                break;
            }

            let raw_side_snipers = if side == them {
                snipers_them
            } else {
                *snipers_us.get_or_insert_with(|| self.see_snipers_for(us, bq, rq))
            };
            let side_snipers = raw_side_snipers & occupied;

            let Some((attacker_bb, pt)) = self.pick_lva_non_king(
                side_attackers,
                side,
                occupied,
                target_bb,
                side_snipers,
                values,
            ) else {
                if (side_attackers & self.by_type[Piece::King as usize]).any()
                    && (attackers & self.by_color[(!side) as usize]).is_empty()
                {
                    result ^= 1;
                }
                break;
            };

            result ^= 1;
            balance = values.value(pt) - balance;
            if balance < result && !promo_sq {
                break;
            }

            let lva_bit = Bitboard(attacker_bb.0 & attacker_bb.0.wrapping_neg());
            occupied ^= lva_bit;
            let opp = !side;
            let opp_snipers = if opp == them {
                snipers_them
            } else {
                *snipers_us.get_or_insert_with(|| self.see_snipers_for(us, bq, rq))
            };
            if self.see_discovers_check(lva_bit.lsb(), target_bb, opp, occupied, opp_snipers) {
                break;
            }
            attackers &= occupied;
            if matches!(pt, Piece::Pawn | Piece::Bishop | Piece::Queen) {
                attackers |= ATTACKS.bishop(target, occupied) & bq & occupied;
            }
            if matches!(pt, Piece::Rook | Piece::Queen) {
                attackers |= ATTACKS.rook(target, occupied) & rq & occupied;
            }
            if promo_sq
                && balance
                    + self.see_promo_threat(
                        attackers,
                        opp,
                        occupied,
                        target_bb,
                        opp_snipers,
                        values,
                    )
                    < result
            {
                break;
            }
        }
        result != 0
    }
}
