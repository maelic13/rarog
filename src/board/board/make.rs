//! Allocation-free reversible state transitions.
//!
//! `make_move` updates physical bitboards/mailbox, computes new Zobrist keys
//! and PSQ sums in registers, writes only cache line 0 of `states[sp + 1]`,
//! and increments `sp`. `unmake_move` reverses only physical placement and
//! decrements `sp` — zero state restoration copies.

use super::*;

#[inline(always)]
fn toggle_derived(
    pawn_hash: &mut u64,
    non_pawn_hash: &mut [u64; 2],
    color: Color,
    piece: Piece,
    key: u64,
) {
    let pawn_mask = 0u64.wrapping_sub(u64::from(piece == Piece::Pawn));
    *pawn_hash ^= key & pawn_mask;
    non_pawn_hash[color as usize] ^= key & !pawn_mask;
}

impl Board {
    #[inline(always)]
    pub fn make_move(&mut self, mv: Move) {
        crate::diag_count!(board_make_plain_calls);
        self.make_move_inner(mv, None);
    }

    #[inline(always)]
    pub fn make_move_with_check(&mut self, mv: Move, gives_check: bool) {
        crate::diag_count!(board_make_with_check_calls);
        self.make_move_inner(mv, Some(gives_check));
    }

    #[inline(always)]
    fn make_move_inner(&mut self, mv: Move, check_hint: Option<bool>) {
        let next_sp = self.sp + 1;
        if next_sp >= self.states.len() {
            self.grow_states();
        }
        #[cfg(feature = "diag")]
        crate::diag_count!(board_history_pushes);

        if mv.is_normal() {
            self.make_normal(mv, next_sp, check_hint);
        } else {
            self.make_special(mv, next_sp, check_hint);
        }
    }

    #[inline(always)]
    fn make_normal(&mut self, mv: Move, next_sp: usize, check_hint: Option<bool>) {
        let from = mv.from_sq();
        let to = mv.to_sq();
        let us = self.side_to_move;
        let them = !us;
        let zob = &ZOBRIST;

        let (
            mut hash,
            mut pawn_hash,
            mut non_pawn_hash,
            mut psq,
            old_castling,
            old_ep_sq,
            old_hmc,
            old_fullmove,
            old_pfn,
        ) = {
            let p = self.state();
            (
                p.hash,
                p.pawn_hash,
                p.non_pawn_hash,
                p.psq,
                p.castling,
                p.ep_sq,
                p.halfmove_clock,
                p.fullmove,
                p.plies_from_null,
            )
        };

        if old_ep_sq != NO_EP {
            hash ^= zob.ep(Square(old_ep_sq).file());
        }

        let moving_enc = self.mailbox[from.index()];
        debug_assert!(is_color_piece(moving_enc, us));
        let moving = piece_of_enc(moving_enc);
        let cap_enc = self.mailbox[to.index()];
        let from_bb = Bitboard::from(from);
        let to_bb = Bitboard::from(to);
        let move_bb = from_bb | to_bb;

        let mut halfmove_clock;
        if cap_enc == NO_PIECE {
            self.mailbox[from.index()] = NO_PIECE;
            self.mailbox[to.index()] = moving_enc;
            self.by_type[moving as usize] ^= move_bb;
            self.by_color[us as usize] ^= move_bb;
            self.occupied ^= move_bb;
            halfmove_clock = old_hmc.saturating_add(1);
        } else {
            debug_assert!(is_color_piece(cap_enc, them));
            let cap_piece = piece_of_enc(cap_enc);
            self.mailbox[from.index()] = NO_PIECE;
            self.mailbox[to.index()] = moving_enc;
            self.by_type[cap_piece as usize] ^= to_bb;
            self.by_color[them as usize] ^= to_bb;
            self.by_type[moving as usize] ^= move_bb;
            self.by_color[us as usize] ^= move_bb;
            self.occupied ^= from_bb;

            let cap_key = zob.piece_enc(cap_enc, to);
            hash ^= cap_key;
            toggle_derived(&mut pawn_hash, &mut non_pawn_hash, them, cap_piece, cap_key);
            psq.remove(them, cap_piece, to);
            halfmove_clock = 0;
        }

        let move_key = zob.piece_enc(moving_enc, from) ^ zob.piece_enc(moving_enc, to);
        hash ^= move_key;
        toggle_derived(&mut pawn_hash, &mut non_pawn_hash, us, moving, move_key);
        psq.relocate(us, moving, from, to);

        let mut new_ep_sq = NO_EP;
        if moving == Piece::Pawn {
            halfmove_clock = 0;
            if (from.0 ^ to.0) == 16 {
                let ep = Square((from.0 + to.0) >> 1);
                if self.legal_ep_capture_exists(them, ep) {
                    new_ep_sq = ep.0;
                    hash ^= zob.ep(ep.file());
                }
            }
        } else if moving == Piece::King {
            self.king_sq[us as usize] = to;
        }

        let new_castling = old_castling.update(from, to);
        if new_castling != old_castling {
            hash ^= zob.castling(old_castling) ^ zob.castling(new_castling);
        }

        hash ^= zob.side();
        self.side_to_move = them;
        let fullmove = old_fullmove.saturating_add(u16::from(us as u8));

        let checkers = self.compute_new_checkers(check_hint, mv);

        // SAFETY: `next_sp < self.states.len()` was established before entry.
        let child = unsafe { self.states.get_unchecked_mut(next_sp) };
        child.hash = hash;
        child.pawn_hash = pawn_hash;
        child.non_pawn_hash = non_pawn_hash;
        child.psq = psq;
        child.checkers = checkers;
        child.plies_from_null = old_pfn.saturating_add(1);
        child.fullmove = fullmove;
        child.castling = new_castling;
        child.ep_sq = new_ep_sq;
        child.captured = cap_enc;
        child.halfmove_clock = halfmove_clock;
        child.cache_flags.set(0);
        self.sp = next_sp;
    }

    #[cold]
    #[inline(never)]
    fn make_special(&mut self, mv: Move, next_sp: usize, check_hint: Option<bool>) {
        let from = mv.from_sq();
        let to = mv.to_sq();
        let us = self.side_to_move;
        let them = !us;
        let zob = &ZOBRIST;

        let (
            mut hash,
            mut pawn_hash,
            mut non_pawn_hash,
            mut psq,
            old_castling,
            old_ep_sq,
            old_hmc,
            old_fullmove,
            old_pfn,
        ) = {
            let p = self.state();
            (
                p.hash,
                p.pawn_hash,
                p.non_pawn_hash,
                p.psq,
                p.castling,
                p.ep_sq,
                p.halfmove_clock,
                p.fullmove,
                p.plies_from_null,
            )
        };

        if old_ep_sq != NO_EP {
            hash ^= zob.ep(Square(old_ep_sq).file());
        }

        let (captured, halfmove_clock) = match mv.kind() {
            MoveKind::Promotion => {
                let cap_enc = self.mailbox[to.index()];
                if cap_enc != NO_PIECE {
                    debug_assert!(is_color_piece(cap_enc, them));
                    let cap_piece = piece_of_enc(cap_enc);
                    self.remove_physical(them, cap_piece, to);
                    let cap_key = zob.piece(them, cap_piece, to);
                    hash ^= cap_key;
                    toggle_derived(&mut pawn_hash, &mut non_pawn_hash, them, cap_piece, cap_key);
                    psq.remove(them, cap_piece, to);
                }
                self.remove_physical(us, Piece::Pawn, from);
                let pawn_key = zob.piece(us, Piece::Pawn, from);
                hash ^= pawn_key;
                pawn_hash ^= pawn_key;
                psq.remove(us, Piece::Pawn, from);

                let promo = mv.promo_piece();
                self.add_physical(us, promo, to);
                let promo_key = zob.piece(us, promo, to);
                hash ^= promo_key;
                non_pawn_hash[us as usize] ^= promo_key;
                psq.add(us, promo, to);
                (cap_enc, 0)
            }
            MoveKind::EnPassant => {
                let cap_sq = if us == Color::White {
                    Square(to.0 - 8)
                } else {
                    Square(to.0 + 8)
                };
                self.remove_physical(them, Piece::Pawn, cap_sq);
                let cap_key = zob.piece(them, Piece::Pawn, cap_sq);
                hash ^= cap_key;
                pawn_hash ^= cap_key;
                psq.remove(them, Piece::Pawn, cap_sq);

                let moving_enc = encode_piece(us, Piece::Pawn);
                self.move_physical(us, Piece::Pawn, moving_enc, from, to);
                let move_key = zob.piece(us, Piece::Pawn, from) ^ zob.piece(us, Piece::Pawn, to);
                hash ^= move_key;
                pawn_hash ^= move_key;
                psq.relocate(us, Piece::Pawn, from, to);
                (encode_piece(them, Piece::Pawn), 0)
            }
            MoveKind::Castling => {
                let king_enc = encode_piece(us, Piece::King);
                self.move_physical(us, Piece::King, king_enc, from, to);
                self.king_sq[us as usize] = to;
                let k_key = zob.piece(us, Piece::King, from) ^ zob.piece(us, Piece::King, to);
                hash ^= k_key;
                non_pawn_hash[us as usize] ^= k_key;
                psq.relocate(us, Piece::King, from, to);

                let (rook_from, rook_to) = castling_rook_squares(to);
                let rook_enc = encode_piece(us, Piece::Rook);
                self.move_physical(us, Piece::Rook, rook_enc, rook_from, rook_to);
                let r_key =
                    zob.piece(us, Piece::Rook, rook_from) ^ zob.piece(us, Piece::Rook, rook_to);
                hash ^= r_key;
                non_pawn_hash[us as usize] ^= r_key;
                psq.relocate(us, Piece::Rook, rook_from, rook_to);
                (NO_PIECE, old_hmc.saturating_add(1))
            }
            MoveKind::Normal => unreachable!(),
        };

        let new_castling = old_castling.update(from, to);
        if new_castling != old_castling {
            hash ^= zob.castling(old_castling) ^ zob.castling(new_castling);
        }

        hash ^= zob.side();
        self.side_to_move = them;
        let fullmove = if us == Color::Black {
            old_fullmove.saturating_add(1)
        } else {
            old_fullmove
        };

        let checkers = self.compute_new_checkers(check_hint, mv);

        // SAFETY: `next_sp < self.states.len()` was established before entry.
        let child = unsafe { self.states.get_unchecked_mut(next_sp) };
        child.hash = hash;
        child.pawn_hash = pawn_hash;
        child.non_pawn_hash = non_pawn_hash;
        child.psq = psq;
        child.checkers = checkers;
        child.plies_from_null = old_pfn.saturating_add(1);
        child.fullmove = fullmove;
        child.castling = new_castling;
        child.ep_sq = NO_EP;
        child.captured = captured;
        child.halfmove_clock = halfmove_clock;
        child.cache_flags.set(0);
        self.sp = next_sp;
    }

    #[inline(always)]
    fn compute_new_checkers(&self, check_hint: Option<bool>, mv: Move) -> Bitboard {
        match check_hint {
            Some(false) => {
                debug_assert!(
                    self.calculate_checkers().is_empty(),
                    "check hint claimed no check, but {mv} gives check"
                );
                Bitboard::EMPTY
            }
            hint => {
                let checkers = self.calculate_checkers();
                debug_assert!(
                    hint != Some(true) || checkers.any(),
                    "check hint claimed check, but {mv} does not give check"
                );
                checkers
            }
        }
    }

    #[inline(always)]
    pub fn unmake_move(&mut self, mv: Move) {
        crate::diag_count!(board_unmake_calls);
        debug_assert!(self.sp > 0, "unmake_move with empty history");

        if mv.is_normal() {
            let captured = self.state().captured;
            let us = !self.side_to_move;
            self.side_to_move = us;
            let from = mv.from_sq();
            let to = mv.to_sq();
            let from_bb = Bitboard::from(from);
            let to_bb = Bitboard::from(to);
            let move_bb = from_bb | to_bb;

            let moving_enc = self.mailbox[to.index()];
            debug_assert!(is_color_piece(moving_enc, us));
            let moving = piece_of_enc(moving_enc);
            self.mailbox[from.index()] = moving_enc;
            self.by_type[moving as usize] ^= move_bb;
            self.by_color[us as usize] ^= move_bb;
            if moving == Piece::King {
                self.king_sq[us as usize] = from;
            }
            if captured == NO_PIECE {
                self.mailbox[to.index()] = NO_PIECE;
                self.occupied ^= move_bb;
            } else {
                let them = !us;
                debug_assert!(is_color_piece(captured, them));
                self.mailbox[to.index()] = captured;
                self.by_type[piece_of_enc(captured) as usize] ^= to_bb;
                self.by_color[them as usize] ^= to_bb;
                self.occupied ^= from_bb;
            }
            self.sp -= 1;
        } else {
            self.unmake_special(mv);
        }
    }

    #[cold]
    #[inline(never)]
    fn unmake_special(&mut self, mv: Move) {
        let captured = self.state().captured;
        let us = !self.side_to_move;
        let them = !us;
        self.side_to_move = us;
        let from = mv.from_sq();
        let to = mv.to_sq();

        match mv.kind() {
            MoveKind::Promotion => {
                self.remove_physical(us, mv.promo_piece(), to);
                self.add_physical(us, Piece::Pawn, from);
                if captured != NO_PIECE {
                    self.add_physical(them, piece_of_enc(captured), to);
                }
            }
            MoveKind::EnPassant => {
                let moving_enc = encode_piece(us, Piece::Pawn);
                self.move_physical(us, Piece::Pawn, moving_enc, to, from);
                let cap_sq = if us == Color::White {
                    Square(to.0 - 8)
                } else {
                    Square(to.0 + 8)
                };
                self.add_physical(them, Piece::Pawn, cap_sq);
            }
            MoveKind::Castling => {
                let king_enc = encode_piece(us, Piece::King);
                self.move_physical(us, Piece::King, king_enc, to, from);
                self.king_sq[us as usize] = from;
                let (rook_from, rook_to) = castling_rook_squares(to);
                let rook_enc = encode_piece(us, Piece::Rook);
                self.move_physical(us, Piece::Rook, rook_enc, rook_to, rook_from);
            }
            MoveKind::Normal => unreachable!(),
        }
        self.sp -= 1;
    }

    pub fn make_null_move(&mut self) {
        crate::diag_count!(board_make_null_calls);
        debug_assert!(!self.is_in_check(), "null move while in check");

        let next_sp = self.sp + 1;
        if next_sp >= self.states.len() {
            self.grow_states();
        }
        #[cfg(feature = "diag")]
        crate::diag_count!(board_history_pushes);

        let (mut hash, pawn_hash, non_pawn_hash, psq, castling, old_ep_sq, hmc, old_fullmove) = {
            let p = self.state();
            (
                p.hash,
                p.pawn_hash,
                p.non_pawn_hash,
                p.psq,
                p.castling,
                p.ep_sq,
                p.halfmove_clock,
                p.fullmove,
            )
        };

        if old_ep_sq != NO_EP {
            hash ^= ZOBRIST.ep(Square(old_ep_sq).file());
        }
        let fullmove = if self.side_to_move == Color::Black {
            old_fullmove.saturating_add(1)
        } else {
            old_fullmove
        };
        hash ^= ZOBRIST.side();
        self.side_to_move = !self.side_to_move;

        // SAFETY: `next_sp < self.states.len()` was established above.
        let child = unsafe { self.states.get_unchecked_mut(next_sp) };
        child.hash = hash;
        child.pawn_hash = pawn_hash;
        child.non_pawn_hash = non_pawn_hash;
        child.psq = psq;
        child.checkers = Bitboard::EMPTY;
        child.plies_from_null = 0;
        child.fullmove = fullmove;
        child.castling = castling;
        child.ep_sq = NO_EP;
        child.captured = NO_PIECE;
        child.halfmove_clock = hmc.saturating_add(1);
        child.cache_flags.set(0);
        self.sp = next_sp;
    }

    #[inline(always)]
    pub fn unmake_null_move(&mut self) {
        crate::diag_count!(board_unmake_null_calls);
        debug_assert!(self.sp > 0, "unmake_null_move with empty history");
        debug_assert_eq!(self.state().captured, NO_PIECE);
        self.side_to_move = !self.side_to_move;
        self.sp -= 1;
    }

    // -----------------------------------------------------------------------
    // Physical placement helpers
    // -----------------------------------------------------------------------

    #[inline(always)]
    pub(super) fn add_physical(&mut self, color: Color, piece: Piece, sq: Square) {
        let bb = Bitboard::from(sq);
        self.mailbox[sq.index()] = encode_piece(color, piece);
        self.by_type[piece as usize] |= bb;
        self.by_color[color as usize] |= bb;
        self.occupied |= bb;
    }

    #[inline(always)]
    pub(super) fn remove_physical(&mut self, color: Color, piece: Piece, sq: Square) {
        let bb = Bitboard::from(sq);
        self.mailbox[sq.index()] = NO_PIECE;
        self.by_type[piece as usize] ^= bb;
        self.by_color[color as usize] ^= bb;
        self.occupied ^= bb;
    }

    #[inline(always)]
    fn move_physical(&mut self, color: Color, piece: Piece, encoded: u8, from: Square, to: Square) {
        debug_assert_eq!(self.mailbox[to.index()], NO_PIECE);
        debug_assert_ne!(from, to);
        let mask = Bitboard::from(from) | Bitboard::from(to);
        self.mailbox[from.index()] = NO_PIECE;
        self.mailbox[to.index()] = encoded;
        self.by_type[piece as usize] ^= mask;
        self.by_color[color as usize] ^= mask;
        self.occupied ^= mask;
    }

    #[inline(always)]
    pub(super) fn add_piece_setup(&mut self, color: Color, piece: Piece, sq: Square) {
        self.add_physical(color, piece, sq);
        if piece == Piece::King {
            self.king_sq[color as usize] = sq;
        }
        let piece_key = ZOBRIST.piece(color, piece, sq);
        let st = self.state_mut();
        st.hash ^= piece_key;
        toggle_derived(
            &mut st.pawn_hash,
            &mut st.non_pawn_hash,
            color,
            piece,
            piece_key,
        );
        st.psq.add(color, piece, sq);
    }

    #[inline(always)]
    pub(super) fn occupant_type(&self, sq: Square) -> Piece {
        let enc = self.mailbox[sq.index()];
        debug_assert_ne!(enc, NO_PIECE, "occupant_type called on empty square {sq}");
        piece_of_enc(enc)
    }
}

#[inline(always)]
pub(super) const fn castling_rook_squares(king_to: Square) -> (Square, Square) {
    match king_to.0 {
        6 => (Square::H1, Square::F1),  // G1
        2 => (Square::A1, Square::D1),  // C1
        62 => (Square::H8, Square::F8), // G8
        58 => (Square::A8, Square::D8), // C8
        _ => (Square::A1, Square::A1),
    }
}
