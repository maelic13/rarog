//! Building a board: the start position, placement, FEN in and out, and
//! full consistency validation.

use super::*;

impl Board {
    fn empty_with_states(capacity: usize) -> Self {
        Self {
            by_type: [Bitboard::EMPTY; 6],
            by_color: [Bitboard::EMPTY; 2],
            occupied: Bitboard::EMPTY,
            mailbox: [NO_PIECE; 64],
            king_sq: [Square::A1; 2],
            side_to_move: Color::White,
            sp: 0,
            states: vec![State::empty(); capacity.max(1)],
        }
    }

    pub fn starting_position() -> Self {
        Self::from_fen(STARTING_FEN).expect("starting FEN is valid")
    }

    /// Build a position from 12 `[WP..WK, BP..BK]` bitboards without parsing FEN.
    pub fn from_placement(
        pieces: [Bitboard; 12],
        side_to_move: Color,
        castling: CastlingRights,
        halfmove_clock: u8,
    ) -> Result<Self, String> {
        let mut board = Self::empty_with_states(1);
        board.side_to_move = side_to_move;
        board.state_mut().halfmove_clock = halfmove_clock;

        let back_ranks = Bitboard(0xFF00_0000_0000_00FF);
        for color in [Color::White, Color::Black] {
            for piece in Piece::ALL {
                let set = pieces[color as usize * 6 + piece as usize];
                if (set & board.occupied).any() {
                    return Err("two pieces on one square".to_string());
                }
                if piece == Piece::Pawn && (set & back_ranks).any() {
                    return Err("pawns are not legal on the first or eighth rank".to_string());
                }
                for sq in set {
                    board.add_piece_setup(color, piece, sq);
                }
            }
        }
        if side_to_move == Color::Black {
            board.state_mut().hash ^= ZOBRIST.side();
        }
        validate_castling_rights(&board, castling)?;
        {
            let st = board.state_mut();
            st.castling = castling;
            st.hash ^= ZOBRIST.castling(castling);
        }
        board.validate_position()?;
        let checkers = board.calculate_checkers();
        board.state_mut().checkers = checkers;
        Ok(board)
    }

    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let mut board = Self::empty_with_states(128);

        let parts = fen.split_whitespace().collect::<Vec<_>>();
        if !(4..=6).contains(&parts.len()) {
            return Err("FEN must contain 4 to 6 fields".to_string());
        }

        // 1. Piece placement
        let placement = parts[0];
        let mut rank = 7u8;
        let mut file = 0u8;
        for ch in placement.chars() {
            match ch {
                '/' => {
                    if file != 8 {
                        return Err(format!("incomplete FEN rank before '/' in {placement}"));
                    }
                    if rank == 0 {
                        return Err(format!("too many FEN ranks in {placement}"));
                    }
                    rank -= 1;
                    file = 0;
                }
                '1'..='8' => {
                    file += ch as u8 - b'0';
                    if file > 8 {
                        return Err(format!("too many squares in FEN rank {rank}"));
                    }
                }
                c => {
                    let (color, piece) = fen_char_to_piece(c)?;
                    if file >= 8 {
                        return Err(format!("too many squares in FEN rank {rank}"));
                    }
                    if piece == Piece::Pawn && (rank == 0 || rank == 7) {
                        return Err("pawns are not legal on the first or eighth rank".to_string());
                    }
                    let sq = Square(rank * 8 + file);
                    board.add_piece_setup(color, piece, sq);
                    file += 1;
                }
            }
        }
        if rank != 0 || file != 8 {
            return Err(format!(
                "piece placement must contain 8 complete ranks: {placement}"
            ));
        }

        // 2. Side to move
        match parts[1] {
            "w" => board.side_to_move = Color::White,
            "b" => {
                board.side_to_move = Color::Black;
                board.state_mut().hash ^= ZOBRIST.side();
            }
            s => return Err(format!("invalid side to move: {s}")),
        }

        // 3. Castling rights
        let castling_str = parts[2];
        let mut cr = CastlingRights::NONE;
        if castling_str.contains('-') && castling_str.len() > 1 {
            return Err(format!("invalid castling rights: {castling_str}"));
        }
        for c in castling_str.chars() {
            match c {
                'K' if !cr.has(CastlingRights::WHITE_KINGSIDE) => {
                    cr.0 |= CastlingRights::WHITE_KINGSIDE.0;
                }
                'Q' if !cr.has(CastlingRights::WHITE_QUEENSIDE) => {
                    cr.0 |= CastlingRights::WHITE_QUEENSIDE.0;
                }
                'k' if !cr.has(CastlingRights::BLACK_KINGSIDE) => {
                    cr.0 |= CastlingRights::BLACK_KINGSIDE.0;
                }
                'q' if !cr.has(CastlingRights::BLACK_QUEENSIDE) => {
                    cr.0 |= CastlingRights::BLACK_QUEENSIDE.0;
                }
                '-' => {}
                c => return Err(format!("invalid castling char: {c}")),
            }
        }
        validate_castling_rights(&board, cr)?;
        {
            let st = board.state_mut();
            st.castling = cr;
            st.hash ^= ZOBRIST.castling(cr);
        }

        // 4. En passant
        let ep_str = parts[3];
        let ep_candidate = if ep_str != "-" {
            let sq = Square::from_algebraic(ep_str)
                .ok_or_else(|| format!("invalid ep square: {ep_str}"))?;
            Some(sq)
        } else {
            None
        };

        // 5. Halfmove clock
        if let Some(s) = parts.get(4) {
            board.state_mut().halfmove_clock = s
                .parse::<u8>()
                .map_err(|_| format!("invalid halfmove clock: {s}"))?;
        }

        // 6. Fullmove number
        if let Some(s) = parts.get(5) {
            board.state_mut().fullmove = s
                .parse::<u16>()
                .map_err(|_| format!("invalid fullmove number: {s}"))?
                .max(1);
        }

        board.validate_position()?;
        if let Some(ep_sq) = ep_candidate {
            board.set_legal_ep_square(ep_sq)?;
        }
        let checkers = board.calculate_checkers();
        board.state_mut().checkers = checkers;
        Ok(board)
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::with_capacity(80);
        for rank in (0..8).rev() {
            let mut empty = 0u8;
            for file in 0..8u8 {
                let sq = Square(rank * 8 + file);
                if let Some((color, piece)) = self.piece_at(sq) {
                    if empty > 0 {
                        fen.push((b'0' + empty) as char);
                        empty = 0;
                    }
                    let c = match piece {
                        Piece::Pawn => 'p',
                        Piece::Knight => 'n',
                        Piece::Bishop => 'b',
                        Piece::Rook => 'r',
                        Piece::Queen => 'q',
                        Piece::King => 'k',
                    };
                    fen.push(if color == Color::White {
                        c.to_ascii_uppercase()
                    } else {
                        c
                    });
                } else {
                    empty += 1;
                }
            }
            if empty > 0 {
                fen.push((b'0' + empty) as char);
            }
            if rank > 0 {
                fen.push('/');
            }
        }

        let st = self.state();
        fen.push(' ');
        fen.push(if self.side_to_move == Color::White {
            'w'
        } else {
            'b'
        });
        fen.push(' ');
        fen.push_str(st.castling.as_str());
        fen.push(' ');
        if st.ep_sq == NO_EP {
            fen.push('-');
        } else {
            fen.push_str(&Square(st.ep_sq).to_string());
        }
        fen.push(' ');
        fen.push_str(&st.halfmove_clock.to_string());
        fen.push(' ');
        fen.push_str(&st.fullmove.to_string());
        fen
    }

    /// Rebuild every redundant physical and derived field from the mailbox and
    /// compare against the incremental state and any populated lazy caches.
    pub fn check_consistency(&self) -> Result<(), String> {
        let mut by_type = [Bitboard::EMPTY; 6];
        let mut by_color = [Bitboard::EMPTY; 2];
        let mut king_sq = [Square::A1; 2];
        let mut king_count = [0u8; 2];
        let mut hash = 0u64;
        let mut pawn_hash = 0u64;
        let mut non_pawn_hash = [0u64; 2];
        let mut psq = PsqSum::ZERO;

        for index in 0..64u8 {
            let sq = Square(index);
            let enc = self.mailbox[sq.index()];
            let Some((color, piece)) = decode_piece(enc) else {
                continue;
            };
            let bb = Bitboard::from(sq);
            by_type[piece as usize] |= bb;
            by_color[color as usize] |= bb;
            if piece == Piece::King {
                king_sq[color as usize] = sq;
                king_count[color as usize] += 1;
            }
            psq.add(color, piece, sq);
            let piece_key = ZOBRIST.piece(color, piece, sq);
            hash ^= piece_key;
            if piece == Piece::Pawn {
                pawn_hash ^= piece_key;
            } else {
                non_pawn_hash[color as usize] ^= piece_key;
            }
        }

        let st = self.state();
        if self.side_to_move == Color::Black {
            hash ^= ZOBRIST.side();
        }
        hash ^= ZOBRIST.castling(st.castling);
        if st.ep_sq != NO_EP {
            hash ^= ZOBRIST.ep(Square(st.ep_sq).file());
        }

        for (i, expected) in by_type.iter().enumerate() {
            if self.by_type[i] != *expected {
                return Err(format!(
                    "by_type[{i}] desynced from mailbox: have {:?}, expected {:?}",
                    self.by_type[i], expected
                ));
            }
        }
        for (i, expected) in by_color.iter().enumerate() {
            if self.by_color[i] != *expected {
                return Err(format!("by_color[{i}] desynced from mailbox"));
            }
        }
        if self.occupied != (by_color[0] | by_color[1]) {
            return Err("occupied is not the union of both colors".to_string());
        }
        for i in 0..2 {
            if king_count[i] != 1 || self.king_sq[i] != king_sq[i] {
                return Err(format!("king_sq[{i}] desynced from mailbox"));
            }
        }
        if st.hash != hash {
            return Err(format!(
                "hash desynced: incremental {:#018x}, recomputed {hash:#018x}",
                st.hash
            ));
        }
        if st.pawn_hash != pawn_hash {
            return Err(format!(
                "pawn_hash desynced: incremental {:#018x}, recomputed {pawn_hash:#018x}",
                st.pawn_hash
            ));
        }
        for color in [Color::White, Color::Black] {
            let i = color as usize;
            if st.non_pawn_hash[i] != non_pawn_hash[i] {
                return Err(format!(
                    "non_pawn_hash[{color:?}] desynced: incremental {:#018x}, recomputed {:#018x}",
                    st.non_pawn_hash[i], non_pawn_hash[i]
                ));
            }
        }
        if st.psq != psq {
            return Err(format!(
                "piece-square sum desynced: incremental {:?}, recomputed {psq:?}",
                st.psq
            ));
        }
        let checkers = self.calculate_checkers();
        if st.checkers != checkers {
            return Err("checkers desynced from a fresh calculation".to_string());
        }
        let flags = st.cache_flags.get();
        if (flags & CACHE_BLOCKERS) != 0 {
            let expected = self.compute_king_blockers(self.side_to_move);
            if st.king_blockers.get() != expected {
                return Err("cached king_blockers desynced".to_string());
            }
        }
        if (flags & CACHE_CHECK_INFO) != 0 {
            let us = self.side_to_move;
            let them = !us;
            let ek = self.king_sq(them);
            let expected_blockers = self.compute_king_blockers(them) & self.by_color[us as usize];
            if st.blockers_for_enemy_king.get() != expected_blockers {
                return Err("cached blockers_for_enemy_king desynced".to_string());
            }
            let expected_b = ATTACKS.bishop(ek, self.occupied);
            let expected_r = ATTACKS.rook(ek, self.occupied);
            if st.check_squares[Piece::Bishop as usize].get() != expected_b
                || st.check_squares[Piece::Rook as usize].get() != expected_r
                || st.check_squares[Piece::Queen as usize].get() != (expected_b | expected_r)
            {
                return Err("cached check_squares desynced".to_string());
            }
        }
        Ok(())
    }

    fn validate_position(&self) -> Result<(), String> {
        let white_king = self.pieces(Color::White, Piece::King);
        let black_king = self.pieces(Color::Black, Piece::King);
        if white_king.count() != 1 || black_king.count() != 1 {
            return Err("FEN must contain exactly one king for each side".to_string());
        }

        for color in [Color::White, Color::Black] {
            let pawns = infra::to_i32(self.pieces(color, Piece::Pawn).count());
            if pawns > 8 {
                return Err(format!("{color:?} has more than 8 pawns"));
            }
            let promoted = (infra::to_i32(self.pieces(color, Piece::Knight).count()) - 2).max(0)
                + (infra::to_i32(self.pieces(color, Piece::Bishop).count()) - 2).max(0)
                + (infra::to_i32(self.pieces(color, Piece::Rook).count()) - 2).max(0)
                + (infra::to_i32(self.pieces(color, Piece::Queen).count()) - 1).max(0);
            if promoted > 8 - pawns {
                return Err(format!(
                    "{color:?} has more promoted pieces than missing pawns allow"
                ));
            }
        }

        let white_king_sq = white_king.lsb();
        let black_king_sq = black_king.lsb();
        if KING_DISTANCE[white_king_sq.index()][black_king_sq.index()] <= 1 {
            return Err("kings may not be adjacent".to_string());
        }

        let just_moved = !self.side_to_move;
        if self.is_attacked(self.king_sq(just_moved), self.side_to_move) {
            return Err("side not to move may not be in check".to_string());
        }

        let to_move = self.side_to_move;
        if self
            .attackers_to_color(self.king_sq(to_move), self.occupied(), !to_move)
            .count()
            > 2
        {
            return Err("side to move may not be in check from more than two pieces".to_string());
        }

        Ok(())
    }

    fn set_legal_ep_square(&mut self, ep_sq: Square) -> Result<(), String> {
        let capturer = self.side_to_move;
        let captured = !capturer;
        let expected_rank = if capturer == Color::White { 5 } else { 2 };
        if ep_sq.rank() as u8 != expected_rank {
            return Err(format!("invalid en passant rank: {ep_sq}"));
        }
        if self.piece_at(ep_sq).is_some() {
            return Err(format!("en passant target square is occupied: {ep_sq}"));
        }

        let cap_sq = ep_capture_square(capturer, ep_sq)
            .ok_or_else(|| format!("invalid en passant square: {ep_sq}"))?;
        if self.piece_at(cap_sq) != Some((captured, Piece::Pawn)) {
            return Err(format!("missing en passant capturable pawn at {cap_sq}"));
        }

        let origin_sq = ep_origin_square(capturer, ep_sq)
            .ok_or_else(|| format!("invalid en passant square: {ep_sq}"))?;
        if self.piece_at(origin_sq).is_some() {
            return Err(format!("en passant origin square is occupied: {origin_sq}"));
        }

        if self.legal_ep_capture_exists(capturer, ep_sq) {
            let st = self.state_mut();
            st.ep_sq = ep_sq.0;
            st.hash ^= ZOBRIST.ep(ep_sq.file());
        }
        Ok(())
    }
}
