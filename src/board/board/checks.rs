//! Check, pin, attack, threat, and move-legality queries.
//!
//! Pin (`king_blockers`) and check (`check_info`) tables are lazily populated
//! onto cache line 1 of the current `State` via `#[cold] #[inline(never)]`
//! helpers, so `make_move` pays zero cost for nodes that never read them and
//! repeated queries at the same node hit L1 cache with zero slider lookups.

use super::*;

impl Board {
    // -----------------------------------------------------------------------
    // Lazy pin and check-info caches
    // -----------------------------------------------------------------------

    /// All pieces (both colors) that are the sole occupant between
    /// `king_color`'s king and an opponent slider on an empty-board ray.
    /// Zero slider PEXT/magic lookups.
    #[inline(always)]
    pub(super) fn compute_king_blockers(&self, king_color: Color) -> Bitboard {
        let pinner_color = !king_color;
        let king = self.king_sq(king_color);
        let pinner_occ = self.by_color[pinner_color as usize];
        let bq = (self.by_type[Piece::Bishop as usize] | self.by_type[Piece::Queen as usize])
            & pinner_occ;
        let rq =
            (self.by_type[Piece::Rook as usize] | self.by_type[Piece::Queen as usize]) & pinner_occ;
        let mut snipers = (ATTACKS.bishop_rays(king) & bq) | (ATTACKS.rook_rays(king) & rq);
        let mut blockers = Bitboard::EMPTY;
        let occ = self.occupied;
        while snipers.any() {
            let sniper = snipers.pop_lsb();
            let b = between(king, sniper) & occ;
            if b.any() && !b.more_than_one() {
                blockers |= b;
            }
        }
        blockers
    }

    #[cold]
    #[inline(never)]
    fn populate_king_blockers(&self) -> Bitboard {
        crate::diag_count!(board_compute_pinned_calls);
        let blockers = self.compute_king_blockers(self.side_to_move);
        let st = self.state();
        st.king_blockers.set(blockers);
        st.cache_flags.set(st.cache_flags.get() | CACHE_BLOCKERS);
        blockers
    }

    /// All-color slider blockers for the side-to-move's king (lazily cached).
    #[inline(always)]
    pub(super) fn king_blockers(&self) -> Bitboard {
        let st = self.state();
        if (st.cache_flags.get() & CACHE_BLOCKERS) == 0 {
            return self.populate_king_blockers();
        }
        st.king_blockers.get()
    }

    /// Side-to-move's absolutely pinned pieces (lazily cached).
    #[inline(always)]
    pub(crate) fn pinned(&self) -> Bitboard {
        self.king_blockers() & self.by_color[self.side_to_move as usize]
    }

    #[cold]
    #[inline(never)]
    fn populate_check_info(&self) {
        crate::diag_count!(board_check_info_calls);
        let us = self.side_to_move;
        let them = !us;
        let ek = self.king_sq(them);
        let occ = self.occupied;
        let blockers = self.compute_king_blockers(them) & self.by_color[us as usize];
        let b_checks = ATTACKS.bishop(ek, occ);
        let r_checks = ATTACKS.rook(ek, occ);

        let st = self.state();
        st.blockers_for_enemy_king.set(blockers);
        st.check_squares[Piece::Pawn as usize].set(ATTACKS.pawn(them, ek));
        st.check_squares[Piece::Knight as usize].set(ATTACKS.knight(ek));
        st.check_squares[Piece::Bishop as usize].set(b_checks);
        st.check_squares[Piece::Rook as usize].set(r_checks);
        st.check_squares[Piece::Queen as usize].set(b_checks | r_checks);
        st.check_squares[Piece::King as usize].set(Bitboard::EMPTY);
        st.cache_flags.set(st.cache_flags.get() | CACHE_CHECK_INFO);
    }

    #[inline(always)]
    fn ensure_check_info(&self) -> &State {
        let st = self.state();
        if (st.cache_flags.get() & CACHE_CHECK_INFO) == 0 {
            self.populate_check_info();
        }
        st
    }

    #[inline(always)]
    pub(crate) fn check_info(&self) -> CheckInfo {
        let st = self.ensure_check_info();
        CheckInfo {
            check_squares: [
                st.check_squares[0].get(),
                st.check_squares[1].get(),
                st.check_squares[2].get(),
                st.check_squares[3].get(),
                st.check_squares[4].get(),
                st.check_squares[5].get(),
            ],
        }
    }

    // -----------------------------------------------------------------------
    // Check detection (direct + discovered + special moves)
    // -----------------------------------------------------------------------

    /// Reports whether legal move `mv` gives check without making it.
    #[inline(always)]
    pub fn gives_check(&self, mv: Move) -> bool {
        crate::diag_count!(board_gives_check_full_calls);
        if !mv.is_normal() {
            return self.gives_check_special(mv);
        }
        let st = self.ensure_check_info();
        let from = mv.from_sq();
        let to = mv.to_sq();
        let to_bb = Bitboard::from(to);
        let pt = self.occupant_type(from);
        if (st.check_squares[pt as usize].get() & to_bb).any() {
            return true;
        }
        let blockers = st.blockers_for_enemy_king.get();
        (blockers & Bitboard::from(from)).any()
            && (ray_through(self.king_sq(!self.side_to_move), from) & to_bb).is_empty()
    }

    #[cold]
    #[inline(never)]
    fn gives_check_special(&self, mv: Move) -> bool {
        let st = self.ensure_check_info();
        let us = self.side_to_move;
        let them = !us;
        let from = mv.from_sq();
        let to = mv.to_sq();
        let from_bb = Bitboard::from(from);
        let to_bb = Bitboard::from(to);
        let ek = self.king_sq(them);
        let ek_bb = Bitboard::from(ek);

        match mv.kind() {
            MoveKind::Promotion => {
                if (st.blockers_for_enemy_king.get() & from_bb).any()
                    && (ray_through(ek, from) & to_bb).is_empty()
                {
                    return true;
                }
                let occ = self.occupied ^ from_bb;
                let atk = match mv.promo_piece() {
                    Piece::Knight => ATTACKS.knight(to),
                    Piece::Bishop => ATTACKS.bishop(to, occ),
                    Piece::Rook => ATTACKS.rook(to, occ),
                    Piece::Queen => ATTACKS.queen(to, occ),
                    _ => Bitboard::EMPTY,
                };
                (atk & ek_bb).any()
            }
            MoveKind::EnPassant => {
                if (ATTACKS.pawn(us, to) & ek_bb).any() {
                    return true;
                }
                let cap_sq = if us == Color::White {
                    Square(to.0 - 8)
                } else {
                    Square(to.0 + 8)
                };
                let occ = (self.occupied ^ from_bb ^ Bitboard::from(cap_sq)) | to_bb;
                let our_occ = self.by_color[us as usize];
                let rq = (self.by_type[Piece::Rook as usize] | self.by_type[Piece::Queen as usize])
                    & our_occ;
                if rq.any() && (ATTACKS.rook(ek, occ) & rq).any() {
                    return true;
                }
                let bq = (self.by_type[Piece::Bishop as usize]
                    | self.by_type[Piece::Queen as usize])
                    & our_occ;
                bq.any() && (ATTACKS.bishop(ek, occ) & bq).any()
            }
            MoveKind::Castling => {
                let (rook_from, rook_to) = super::make::castling_rook_squares(to);
                if (ATTACKS.rook_rays(rook_to) & ek_bb).is_empty() {
                    return false;
                }
                let occ = self.occupied
                    ^ from_bb
                    ^ to_bb
                    ^ Bitboard::from(rook_from)
                    ^ Bitboard::from(rook_to);
                (ATTACKS.rook(rook_to, occ) & ek_bb).any()
            }
            MoveKind::Normal => unreachable!(),
        }
    }

    // -----------------------------------------------------------------------
    // Fast TT-move validation (zero PEXT on pseudo-legal and unaligned rays)
    // -----------------------------------------------------------------------

    /// Validates arbitrary encoded `mv` for pseudo-legality with zero slider PEXT lookups.
    #[inline(always)]
    pub fn is_pseudo_legal_move(&self, mv: Move) -> bool {
        if mv.0 == 0 {
            return false;
        }
        let us = self.side_to_move;
        let from = mv.from_sq();
        let moving_enc = self.mailbox[from.index()];
        if !is_color_piece(moving_enc, us) {
            return false;
        }
        if !mv.is_well_formed() {
            return false;
        }
        let to = mv.to_sq();
        let cap_enc = self.mailbox[to.index()];
        if cap_enc != NO_PIECE
            && (is_color_piece(cap_enc, us) || piece_of_enc(cap_enc) == Piece::King)
        {
            return false;
        }

        let to_bb = Bitboard::from(to);
        match piece_of_enc(moving_enc) {
            Piece::Pawn => self.pseudo_legal_pawn(mv, us, from, to, cap_enc),
            Piece::Knight => mv.is_normal() && (ATTACKS.knight(from) & to_bb).any(),
            Piece::Bishop => {
                mv.is_normal()
                    && (ATTACKS.bishop_rays(from) & to_bb).any()
                    && (between(from, to) & self.occupied).is_empty()
            }
            Piece::Rook => {
                mv.is_normal()
                    && (ATTACKS.rook_rays(from) & to_bb).any()
                    && (between(from, to) & self.occupied).is_empty()
            }
            Piece::Queen => {
                mv.is_normal()
                    && (ATTACKS.queen_rays(from) & to_bb).any()
                    && (between(from, to) & self.occupied).is_empty()
            }
            Piece::King => match mv.kind() {
                MoveKind::Normal => (ATTACKS.king(from) & to_bb).any(),
                MoveKind::Castling => self.pseudo_legal_castling(us, from, to),
                MoveKind::Promotion | MoveKind::EnPassant => false,
            },
        }
    }

    #[inline(always)]
    fn pseudo_legal_pawn(
        &self,
        mv: Move,
        us: Color,
        from: Square,
        to: Square,
        cap_enc: u8,
    ) -> bool {
        let kind = mv.kind();
        if kind == MoveKind::Castling {
            return false;
        }
        let to_bb = Bitboard::from(to);
        if kind == MoveKind::EnPassant {
            let ep = self.state().ep_sq;
            return ep != NO_EP
                && to.0 == ep
                && cap_enc == NO_PIECE
                && (ATTACKS.pawn(us, from) & to_bb).any();
        }
        let promo_rank = if us == Color::White {
            Rank::R8
        } else {
            Rank::R1
        };
        if (to.rank() == promo_rank) != (kind == MoveKind::Promotion) {
            return false;
        }
        if cap_enc != NO_PIECE {
            return (ATTACKS.pawn(us, from) & to_bb).any();
        }
        let delta = i16::from(to.0) - i16::from(from.0);
        let forward = if us == Color::White { 8i16 } else { -8i16 };
        if delta == forward {
            return true;
        }
        let start_rank = if us == Color::White {
            Rank::R2
        } else {
            Rank::R7
        };
        if delta == 2 * forward && from.rank() == start_rank {
            let mid = Square((from.0 + to.0) >> 1);
            return self.mailbox[mid.index()] == NO_PIECE;
        }
        false
    }

    #[inline(always)]
    fn pseudo_legal_castling(&self, us: Color, from: Square, to: Square) -> bool {
        let rights = self.state().castling;
        let (king_sq, ks_to, qs_to, ks_flag, qs_flag, ks_empty, qs_empty, ks_rook, qs_rook) =
            if us == Color::White {
                (
                    Square::E1,
                    Square::G1,
                    Square::C1,
                    CastlingRights::WHITE_KINGSIDE,
                    CastlingRights::WHITE_QUEENSIDE,
                    Bitboard(0x0000_0000_0000_0060),
                    Bitboard(0x0000_0000_0000_000E),
                    Square::H1,
                    Square::A1,
                )
            } else {
                (
                    Square::E8,
                    Square::G8,
                    Square::C8,
                    CastlingRights::BLACK_KINGSIDE,
                    CastlingRights::BLACK_QUEENSIDE,
                    Bitboard(0x6000_0000_0000_0000),
                    Bitboard(0x0E00_0000_0000_0000),
                    Square::H8,
                    Square::A8,
                )
            };
        if from != king_sq {
            return false;
        }
        if to == ks_to {
            rights.has(ks_flag)
                && (self.occupied & ks_empty).is_empty()
                && self.mailbox[ks_rook.index()] == encode_piece(us, Piece::Rook)
        } else if to == qs_to {
            rights.has(qs_flag)
                && (self.occupied & qs_empty).is_empty()
                && self.mailbox[qs_rook.index()] == encode_piece(us, Piece::Rook)
        } else {
            false
        }
    }

    #[cold]
    #[inline(never)]
    fn legal_castling(&self, us: Color, to: Square) -> bool {
        if self.is_in_check() {
            return false;
        }
        let them = !us;
        let (mid, dest) = match to.0 {
            6 => (Square::F1, Square::G1),
            2 => (Square::D1, Square::C1),
            62 => (Square::F8, Square::G8),
            58 => (Square::D8, Square::C8),
            _ => return false,
        };
        !self.is_attacked(mid, them) && !self.is_attacked(dest, them)
    }

    /// Fully validates an encoded `Move` (e.g. a TT move) without move generation.
    /// Fused pseudo-legal + king-safety check: decodes `mailbox[from]` once and
    /// rejects foreign-square moves in two instructions.
    #[inline(always)]
    pub fn is_legal_move(&self, mv: Move) -> bool {
        if mv.0 == 0 {
            return false;
        }
        let us = self.side_to_move;
        let from = mv.from_sq();
        let moving_enc = self.mailbox[from.index()];
        if !is_color_piece(moving_enc, us) {
            return false;
        }
        if !mv.is_well_formed() {
            return false;
        }
        let to = mv.to_sq();
        let cap_enc = self.mailbox[to.index()];
        if cap_enc != NO_PIECE
            && (is_color_piece(cap_enc, us) || piece_of_enc(cap_enc) == Piece::King)
        {
            return false;
        }

        let them = !us;
        let from_bb = Bitboard::from(from);
        let to_bb = Bitboard::from(to);
        let pt = piece_of_enc(moving_enc);

        match pt {
            Piece::Pawn => {
                if !self.pseudo_legal_pawn(mv, us, from, to, cap_enc) {
                    return false;
                }
                if mv.is_en_passant() {
                    let cap_sq = if us == Color::White {
                        Square(to.0 - 8)
                    } else {
                        Square(to.0 + 8)
                    };
                    return self.ep_capture_is_legal(us, from, to, cap_sq);
                }
            }
            Piece::Knight => {
                if !mv.is_normal() || (ATTACKS.knight(from) & to_bb).is_empty() {
                    return false;
                }
            }
            Piece::Bishop => {
                if !mv.is_normal()
                    || (ATTACKS.bishop_rays(from) & to_bb).is_empty()
                    || (between(from, to) & self.occupied).any()
                {
                    return false;
                }
            }
            Piece::Rook => {
                if !mv.is_normal()
                    || (ATTACKS.rook_rays(from) & to_bb).is_empty()
                    || (between(from, to) & self.occupied).any()
                {
                    return false;
                }
            }
            Piece::Queen => {
                if !mv.is_normal()
                    || (ATTACKS.queen_rays(from) & to_bb).is_empty()
                    || (between(from, to) & self.occupied).any()
                {
                    return false;
                }
            }
            Piece::King => {
                return match mv.kind() {
                    MoveKind::Normal => {
                        (ATTACKS.king(from) & to_bb).any()
                            && !self.attacked_by(to, them, self.occupied ^ from_bb, Bitboard::FULL)
                    }
                    MoveKind::Castling => {
                        self.pseudo_legal_castling(us, from, to) && self.legal_castling(us, to)
                    }
                    MoveKind::Promotion | MoveKind::EnPassant => false,
                };
            }
        }

        let king = self.king_sq(us);
        let st = self.state();
        let checkers = st.checkers;
        if checkers.any() {
            if checkers.more_than_one() {
                return false;
            }
            let checker = checkers.lsb();
            let check_mask = checkers | between(king, checker);
            if (to_bb & check_mask).is_empty() {
                return false;
            }
        }

        if (st.cache_flags.get() & CACHE_BLOCKERS) != 0 {
            return (st.king_blockers.get() & from_bb).is_empty()
                || (ray_through(king, from) & to_bb).any();
        }

        if (ATTACKS.queen_rays(king) & from_bb).is_empty() {
            return true;
        }
        if (ray_through(king, from) & to_bb).any() {
            return true;
        }

        self.is_legal_on_king_ray(king, from, from_bb, to_bb, them)
    }

    #[cold]
    #[inline(never)]
    fn is_legal_on_king_ray(
        &self,
        king: Square,
        _from: Square,
        from_bb: Bitboard,
        to_bb: Bitboard,
        them: Color,
    ) -> bool {
        let after = (self.occupied ^ from_bb) | to_bb;
        let them_present = self.by_color[them as usize] & !to_bb;
        if (ATTACKS.rook_rays(king) & from_bb).any() {
            let rq = (self.by_type[Piece::Rook as usize] | self.by_type[Piece::Queen as usize])
                & them_present;
            rq.is_empty() || (ATTACKS.rook(king, after) & rq).is_empty()
        } else {
            let bq = (self.by_type[Piece::Bishop as usize] | self.by_type[Piece::Queen as usize])
                & them_present;
            bq.is_empty() || (ATTACKS.bishop(king, after) & bq).is_empty()
        }
    }

    /// Canonicalize a `UciMove` (which lacks Castling/EnPassant bits) into a
    /// legal `Move` for the current position.
    pub fn legal_uci_move(&self, uci: UciMove) -> Option<Move> {
        let raw = uci.0;
        if raw.is_null() {
            return None;
        }
        let from = raw.from_sq();
        let to = raw.to_sq();
        let us = self.side_to_move;
        let moving_enc = self.mailbox[from.index()];
        if !is_color_piece(moving_enc, us) {
            return None;
        }
        let candidate = match piece_of_enc(moving_enc) {
            Piece::King if !raw.is_promo() && (from.0.abs_diff(to.0) == 2) => {
                Move::castling(from, to)
            }
            Piece::Pawn
                if !raw.is_promo() && self.state().ep_sq != NO_EP && to.0 == self.state().ep_sq =>
            {
                Move::en_passant(from, to)
            }
            _ => raw,
        };
        self.is_legal_move(candidate).then_some(candidate)
    }

    #[inline(always)]
    pub(crate) fn legal_move(&self, mv: Move) -> Option<Move> {
        self.is_legal_move(mv).then_some(mv)
    }

    #[inline(always)]
    pub fn is_pseudo_legal(&self, mv: impl Into<UciMove>) -> bool {
        let uci = mv.into();
        let raw = uci.0;
        if raw.is_null() {
            return false;
        }
        let from = raw.from_sq();
        let to = raw.to_sq();
        let us = self.side_to_move;
        let moving_enc = self.mailbox[from.index()];
        if !is_color_piece(moving_enc, us) {
            return false;
        }
        let candidate = match piece_of_enc(moving_enc) {
            Piece::King if !raw.is_promo() && from.0.abs_diff(to.0) == 2 => {
                if !self.pseudo_legal_castling(us, from, to) {
                    return false;
                }
                return self.legal_castling(us, to);
            }
            Piece::Pawn
                if !raw.is_promo() && self.state().ep_sq != NO_EP && to.0 == self.state().ep_sq =>
            {
                Move::en_passant(from, to)
            }
            _ => raw,
        };
        self.is_pseudo_legal_move(candidate)
    }

    #[inline(always)]
    pub fn is_legal(&self, mv: impl Into<UciMove>) -> bool {
        self.legal_uci_move(mv.into()).is_some()
    }

    // -----------------------------------------------------------------------
    // Attack, checker, and threat queries
    // -----------------------------------------------------------------------

    pub(crate) fn threats(&self) -> Threats {
        let us = self.side_to_move;
        let them = !us;
        let atk = &ATTACKS;
        let their_occ = self.by_color[them as usize];
        let occ = self.occupied ^ Bitboard::from(self.king_sq(us));
        let mut by_piece = [Bitboard::EMPTY; 6];
        by_piece[Piece::Pawn as usize] =
            pawn_attacks_of(them, self.by_type[Piece::Pawn as usize] & their_occ);
        by_piece[Piece::Knight as usize] =
            knight_attacks_of(self.by_type[Piece::Knight as usize] & their_occ);
        let mut bishops = self.by_type[Piece::Bishop as usize] & their_occ;
        while bishops.any() {
            by_piece[Piece::Bishop as usize] |= atk.bishop(bishops.pop_lsb(), occ);
        }
        let mut rooks = self.by_type[Piece::Rook as usize] & their_occ;
        while rooks.any() {
            by_piece[Piece::Rook as usize] |= atk.rook(rooks.pop_lsb(), occ);
        }
        let mut queens = self.by_type[Piece::Queen as usize] & their_occ;
        while queens.any() {
            by_piece[Piece::Queen as usize] |= atk.queen(queens.pop_lsb(), occ);
        }
        by_piece[Piece::King as usize] = atk.king(self.king_sq(them));
        let all = by_piece[0] | by_piece[1] | by_piece[2] | by_piece[3] | by_piece[4] | by_piece[5];
        Threats { all, by_piece }
    }

    #[inline(always)]
    pub fn attackers_to_color(&self, sq: Square, occ: Bitboard, color: Color) -> Bitboard {
        let atk = &ATTACKS;
        let c_occ = self.by_color[color as usize] & occ;
        let queens = self.by_type[Piece::Queen as usize];
        let diagonal = self.by_type[Piece::Bishop as usize] | queens;
        let orthogonal = self.by_type[Piece::Rook as usize] | queens;

        (atk.pawn(!color, sq) & self.by_type[Piece::Pawn as usize]
            | atk.knight(sq) & self.by_type[Piece::Knight as usize]
            | atk.king(sq) & self.by_type[Piece::King as usize]
            | atk.bishop(sq, occ) & diagonal
            | atk.rook(sq, occ) & orthogonal)
            & c_occ
    }

    /// Bitboard of all pieces of BOTH colors attacking `sq` through `occ`.
    #[inline(always)]
    pub fn attackers_to(&self, sq: Square, occ: Bitboard) -> Bitboard {
        let atk = &ATTACKS;
        let pawns = self.by_type[Piece::Pawn as usize];
        let queens = self.by_type[Piece::Queen as usize];
        (atk.pawn(Color::Black, sq) & (pawns & self.by_color[Color::White as usize])
            | atk.pawn(Color::White, sq) & (pawns & self.by_color[Color::Black as usize])
            | atk.knight(sq) & self.by_type[Piece::Knight as usize]
            | atk.king(sq) & self.by_type[Piece::King as usize]
            | atk.bishop(sq, occ) & (self.by_type[Piece::Bishop as usize] | queens)
            | atk.rook(sq, occ) & (self.by_type[Piece::Rook as usize] | queens))
            & occ
    }

    #[inline(always)]
    pub(crate) fn attacked_by(
        &self,
        sq: Square,
        attacker: Color,
        occ: Bitboard,
        present: Bitboard,
    ) -> bool {
        let atk = &ATTACKS;
        let c_occ = self.by_color[attacker as usize] & present;
        if (atk.pawn(!attacker, sq) & self.by_type[Piece::Pawn as usize] & c_occ).any() {
            return true;
        }
        if (atk.knight(sq) & self.by_type[Piece::Knight as usize] & c_occ).any() {
            return true;
        }
        if (atk.king(sq) & self.by_type[Piece::King as usize] & c_occ).any() {
            return true;
        }
        let queens = self.by_type[Piece::Queen as usize];
        let diag = (self.by_type[Piece::Bishop as usize] | queens) & c_occ;
        if (atk.bishop_rays(sq) & diag).any() && (atk.bishop(sq, occ) & diag).any() {
            return true;
        }
        let ortho = (self.by_type[Piece::Rook as usize] | queens) & c_occ;
        (atk.rook_rays(sq) & ortho).any() && (atk.rook(sq, occ) & ortho).any()
    }

    #[inline(always)]
    pub(crate) fn is_attacked(&self, sq: Square, attacker: Color) -> bool {
        self.attacked_by(sq, attacker, self.occupied, Bitboard::FULL)
    }

    #[inline(always)]
    pub fn is_in_check(&self) -> bool {
        self.state().checkers.any()
    }

    #[inline(always)]
    pub fn checkers(&self) -> Bitboard {
        self.state().checkers
    }

    #[inline(always)]
    pub(super) fn calculate_checkers(&self) -> Bitboard {
        crate::diag_count!(board_calculate_checkers_calls);
        let attacker = !self.side_to_move;
        let king_sq = self.king_sq(self.side_to_move);
        let atk = &ATTACKS;
        let a_occ = self.by_color[attacker as usize];
        let queens = self.by_type[Piece::Queen as usize];

        let mut checkers = (atk.pawn(!attacker, king_sq) & self.by_type[Piece::Pawn as usize]
            | atk.knight(king_sq) & self.by_type[Piece::Knight as usize])
            & a_occ;

        let diag = (self.by_type[Piece::Bishop as usize] | queens) & a_occ;
        if (atk.bishop_rays(king_sq) & diag).any() {
            checkers |= atk.bishop(king_sq, self.occupied) & diag;
        }
        let ortho = (self.by_type[Piece::Rook as usize] | queens) & a_occ;
        if (atk.rook_rays(king_sq) & ortho).any() {
            checkers |= atk.rook(king_sq, self.occupied) & ortho;
        }
        checkers
    }

    pub(super) fn legal_ep_capture_exists(&self, capturer: Color, ep_sq: Square) -> bool {
        let Some(cap_sq) = ep_capture_square(capturer, ep_sq) else {
            return false;
        };
        let mut attackers = ATTACKS.pawn(!capturer, ep_sq) & self.pieces(capturer, Piece::Pawn);
        while attackers.any() {
            let from = attackers.pop_lsb();
            if self.ep_capture_is_legal(capturer, from, ep_sq, cap_sq) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub(in crate::board) fn ep_capture_is_legal(
        &self,
        capturer: Color,
        from: Square,
        ep_sq: Square,
        cap_sq: Square,
    ) -> bool {
        let them = !capturer;
        let king_sq = self.king_sq(capturer);
        let occ_after =
            (self.occupied ^ Bitboard::from(from) ^ Bitboard::from(cap_sq)) | Bitboard::from(ep_sq);
        let their_occ = self.by_color[them as usize];
        let queens = self.by_type[Piece::Queen as usize];
        let rq = (self.by_type[Piece::Rook as usize] | queens) & their_occ;
        if (ATTACKS.rook_rays(king_sq) & rq).any() && (ATTACKS.rook(king_sq, occ_after) & rq).any()
        {
            return false;
        }
        let bq = (self.by_type[Piece::Bishop as usize] | queens) & their_occ;
        !(ATTACKS.bishop_rays(king_sq) & bq).any()
            || (ATTACKS.bishop(king_sq, occ_after) & bq).is_empty()
    }
}
