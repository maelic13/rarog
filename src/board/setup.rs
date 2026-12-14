//! Building a board: the start position, a placement, FEN in and out, and
//! the checks a set-up position must pass.

use super::bitboard::Bitboard;
use super::geometry::KING_DISTANCE;
use super::material::Material;
use super::piece::{CastlingRights, Color, Piece};
use super::square::Square;
use super::state::{AttackedBy, Board, MINOR_KEY, NON_PAWN_KEY, PAWN_KEY};
use super::zobrist::{NO_EP, ZOBRIST};
use crate::eval::classical::PsqSum;
use crate::infra;

pub const STARTING_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

impl Board {
    pub fn starting_position() -> Self {
        Self::from_fen(STARTING_FEN).expect("starting FEN is valid")
    }

    /// A position from its piece placement, as another engine's search hands
    /// it over: twelve bitboards in `[WP..WK, BP..BK]` order, the side to
    /// move, the castling rights and the rule-50 clock, with no en-passant
    /// square and move number 1. It applies [`Board::from_fen`]'s checks
    /// without writing or parsing text.
    pub fn from_placement(
        pieces: [Bitboard; 12],
        side_to_move: Color,
        castling: CastlingRights,
        halfmove_clock: u32,
    ) -> Result<Self, String> {
        let mut board = Self::empty();
        let back_ranks = Bitboard(0xFF00_0000_0000_00FF);
        for color in [Color::White, Color::Black] {
            for piece in Piece::ALL {
                let set = pieces[color as usize * 6 + piece as usize];
                if (set & board.occupied()).any() {
                    return Err("two pieces on one square".to_string());
                }
                if piece == Piece::Pawn && (set & back_ranks).any() {
                    return Err("pawns are not legal on the first or eighth rank".to_string());
                }
                for sq in set {
                    board.set_up(color, piece, sq);
                }
            }
        }
        board.set_side_to_move(side_to_move);
        board.set_castling(castling)?;
        board.states[0].rule50 = halfmove_clock;
        board.validate_position()?;
        board.states[0].checkers = board.find_checkers();
        Ok(board)
    }

    pub fn from_fen(fen: &str) -> Result<Self, String> {
        let mut board = Self::empty();
        let parts = fen.split_whitespace().collect::<Vec<_>>();
        if !(4..=6).contains(&parts.len()) {
            return Err("FEN must contain 4 to 6 fields".to_string());
        }
        board.read_placement(parts[0])?;

        match parts[1] {
            "w" => board.set_side_to_move(Color::White),
            "b" => board.set_side_to_move(Color::Black),
            s => return Err(format!("invalid side to move: {s}")),
        }

        board.set_castling(read_castling_rights(parts[2])?)?;

        let ep = match parts[3] {
            "-" => None,
            text => Some(
                Square::from_algebraic(text).ok_or_else(|| format!("invalid ep square: {text}"))?,
            ),
        };
        if let Some(s) = parts.get(4) {
            board.states[0].rule50 = s
                .parse::<u8>()
                .map_err(|_| format!("invalid halfmove clock: {s}"))?
                .into();
        }
        if let Some(s) = parts.get(5) {
            board.states[0].fullmove = s
                .parse::<u16>()
                .map_err(|_| format!("invalid fullmove number: {s}"))?
                .max(1)
                .into();
        }

        board.validate_position()?;
        if let Some(ep) = ep {
            board.check_ep_square(ep)?;
            // The square is part of the position only when a capture there
            // is legal.
            board.set_ep_square(ep);
        }
        board.states[0].checkers = board.find_checkers();
        // Nothing asked while setting up is an answer about the position.
        board.states[0].forget();
        Ok(board)
    }

    fn read_placement(&mut self, placement: &str) -> Result<(), String> {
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
                    let (color, piece) = Piece::from_letter(c)
                        .ok_or_else(|| format!("invalid FEN piece char: {c}"))?;
                    if file >= 8 {
                        return Err(format!("too many squares in FEN rank {rank}"));
                    }
                    if piece == Piece::Pawn && (rank == 0 || rank == 7) {
                        return Err("pawns are not legal on the first or eighth rank".to_string());
                    }
                    self.set_up(color, piece, Square(rank * 8 + file));
                    file += 1;
                }
            }
        }
        if rank != 0 || file != 8 {
            return Err(format!(
                "piece placement must contain 8 complete ranks: {placement}"
            ));
        }
        Ok(())
    }

    fn set_side_to_move(&mut self, color: Color) {
        self.side_to_move = color;
        if color == Color::Black {
            self.keys[0] ^= ZOBRIST.side();
        }
    }

    /// Grants `rights`, each of which needs its king and rook at home.
    fn set_castling(&mut self, rights: CastlingRights) -> Result<(), String> {
        for (right, king, rook, color) in [
            (
                CastlingRights::WHITE_KINGSIDE,
                Square::E1,
                Square::H1,
                Color::White,
            ),
            (
                CastlingRights::WHITE_QUEENSIDE,
                Square::E1,
                Square::A1,
                Color::White,
            ),
            (
                CastlingRights::BLACK_KINGSIDE,
                Square::E8,
                Square::H8,
                Color::Black,
            ),
            (
                CastlingRights::BLACK_QUEENSIDE,
                Square::E8,
                Square::A8,
                Color::Black,
            ),
        ] {
            if rights.has(right)
                && (self.piece_at(king) != Some((color, Piece::King))
                    || self.piece_at(rook) != Some((color, Piece::Rook)))
            {
                return Err(format!(
                    "castling right {} does not match king/rook placement",
                    right.as_str()
                ));
            }
        }
        self.states[0].castling = rights;
        self.keys[0] ^= ZOBRIST.castling(rights);
        Ok(())
    }

    /// Serialize the board to a FEN string.
    pub fn to_fen(&self) -> String {
        let mut fen = String::with_capacity(80);
        for rank in (0..8).rev() {
            let mut empty = 0u8;
            for file in 0..8u8 {
                if let Some((color, piece)) = self.piece_at(Square(rank * 8 + file)) {
                    if empty > 0 {
                        fen.push((b'0' + empty) as char);
                        empty = 0;
                    }
                    fen.push(piece.letter(color));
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
        let side = match self.side_to_move() {
            Color::White => 'w',
            Color::Black => 'b',
        };
        let ep = self
            .ep_square()
            .map_or_else(|| "-".to_string(), |sq| sq.to_string());
        format!(
            "{fen} {side} {} {ep} {} {}",
            self.castling().as_str(),
            self.halfmove_clock(),
            self.fullmove()
        )
    }

    /// Rebuild every redundant field from the mailbox and compare it with
    /// what the moves have kept: the type and colour sets, the king squares,
    /// the keys, the piece-square sum, the checkers, and the shared facts
    /// this position has been asked for.
    ///
    /// `to_fen()` reads the mailbox, so a FEN comparison validates the
    /// mailbox and nothing else, and a desync in the rest is silent: the
    /// derived keys index the pawn and correction tables, so a drifted one
    /// returns another position's values rather than crashing.
    ///
    /// Returns `Err` with the first mismatch rather than panicking, so tests
    /// can report instead of aborting. Not on any hot path.
    pub fn check_consistency(&self) -> Result<(), String> {
        let mut fresh = Self::empty();
        let mut psq = PsqSum::ZERO;
        let mut material = Material::NONE;
        let mut derived = [0u64; 4];
        let mut key = 0;
        for sq in (0..64).map(Square) {
            let Some((color, piece)) = self.piece_at(sq) else {
                if self.mailbox.0[sq.index()] != 0 {
                    return Err(format!("{sq} holds no man's code"));
                }
                continue;
            };
            fresh.place(piece.code(color), sq);
            psq.add(piece.code(color) as usize, sq);
            material = material.with(piece.code(color) as usize);
            let man_key = ZOBRIST.piece(color, piece, sq);
            key ^= man_key;
            match piece {
                Piece::Pawn => derived[PAWN_KEY] ^= man_key,
                Piece::Knight | Piece::Bishop => {
                    derived[MINOR_KEY] ^= man_key;
                    derived[NON_PAWN_KEY + color as usize] ^= man_key;
                }
                Piece::Rook | Piece::Queen | Piece::King => {
                    derived[NON_PAWN_KEY + color as usize] ^= man_key;
                }
            }
        }
        if self.side_to_move() == Color::Black {
            key ^= ZOBRIST.side();
        }
        key ^= ZOBRIST.castling(self.castling());
        key ^= ZOBRIST.ep(self.ep_square().map_or(NO_EP, |sq| sq.0));

        let state = self.state();
        let same = |what: &str, same: bool| {
            if same {
                Ok(())
            } else {
                Err(format!("{what} desynced from the mailbox"))
            }
        };
        same("a type set", self.by_type == fresh.by_type)?;
        same("a colour set", self.by_color == fresh.by_color)?;
        same("a king square", self.kings == fresh.kings)?;
        same("the key", self.hash() == key)?;
        same("the pawn key", state.derived[PAWN_KEY] == derived[PAWN_KEY])?;
        same(
            "the minor key",
            state.derived[MINOR_KEY] == derived[MINOR_KEY],
        )?;
        same(
            "a non-pawn key",
            state.derived[NON_PAWN_KEY..] == derived[NON_PAWN_KEY..],
        )?;
        same("the piece-square sum", state.psq == psq)?;
        same("the count of men", state.material == material)?;
        same("the checkers", self.checkers() == self.find_checkers())?;

        // What the queries found, against a board that has been asked nothing.
        fresh.side_to_move = self.side_to_move();
        for color in [Color::White, Color::Black] {
            same(
                "a king's blockers",
                self.blockers(color) == fresh.blockers(color),
            )?;
            same(
                "a side's pinners",
                self.pinners(color) == fresh.pinners(color),
            )?;
        }
        for piece in Piece::ALL {
            let code = piece.type_code();
            same(
                "the check squares",
                self.check_squares()[code] == fresh.check_squares()[code],
            )?;
        }
        for by in [
            AttackedBy::Pawns,
            AttackedBy::MinorsOrLess,
            AttackedBy::RooksOrLess,
            AttackedBy::Anything,
        ] {
            same(
                "the attacked squares",
                self.attacked(by) == fresh.attacked(by),
            )?;
        }
        Ok(())
    }

    fn validate_position(&self) -> Result<(), String> {
        for color in [Color::White, Color::Black] {
            let count = |piece| infra::to_i32(self.pieces(color, piece).count());
            if count(Piece::King) != 1 {
                return Err("FEN must contain exactly one king for each side".to_string());
            }
            // Pawn count and promoted-piece consistency, which the other checks
            // (back-rank pawns, king counts, adjacency, side not to move in
            // check) do not cover: a FEN with 9 pawns must be rejected, not
            // searched.
            let pawns = count(Piece::Pawn);
            if pawns > 8 {
                return Err(format!("{color:?} has more than 8 pawns"));
            }
            // Each promotion consumes one of the side's pawns.
            let promoted = (count(Piece::Knight) - 2).max(0)
                + (count(Piece::Bishop) - 2).max(0)
                + (count(Piece::Rook) - 2).max(0)
                + (count(Piece::Queen) - 1).max(0);
            if promoted > 8 - pawns {
                return Err(format!(
                    "{color:?} has more promoted pieces than missing pawns allow"
                ));
            }
        }

        let to_move = self.side_to_move();
        let (ours, theirs) = (self.king_sq(to_move), self.king_sq(!to_move));
        if KING_DISTANCE[ours.index()][theirs.index()] <= 1 {
            return Err("kings may not be adjacent".to_string());
        }
        if self.is_attacked(theirs, to_move, self.occupied()) {
            return Err("side not to move may not be in check".to_string());
        }
        // No move gives three checks at once (a discovered double check is the
        // most), so a third checker makes the position unreachable.
        if self.find_checkers().count() > 2 {
            return Err("side to move may not be in check from more than two pieces".to_string());
        }
        Ok(())
    }

    /// Whether a double push can have passed over `ep` a move ago.
    fn check_ep_square(&self, ep: Square) -> Result<(), String> {
        let us = self.side_to_move();
        let expected_rank = match us {
            Color::White => 5,
            Color::Black => 2,
        };
        if ep.0 >> 3 != expected_rank {
            return Err(format!("invalid en passant rank: {ep}"));
        }
        if self.piece_at(ep).is_some() {
            return Err(format!("en passant target square is occupied: {ep}"));
        }
        let pawn = super::make::passed_pawn_square(ep);
        if self.piece_at(pawn) != Some((!us, Piece::Pawn)) {
            return Err(format!("missing en passant capturable pawn at {pawn}"));
        }
        // The square it started from lies as far on the other side.
        let origin = Square(2 * ep.0 - pawn.0);
        if self.piece_at(origin).is_some() {
            return Err(format!("en passant origin square is occupied: {origin}"));
        }
        Ok(())
    }
}

fn read_castling_rights(text: &str) -> Result<CastlingRights, String> {
    if text.contains('-') && text.len() > 1 {
        return Err(format!("invalid castling rights: {text}"));
    }
    let mut rights = CastlingRights::NONE;
    for c in text.chars() {
        let right = match c {
            'K' => CastlingRights::WHITE_KINGSIDE,
            'Q' => CastlingRights::WHITE_QUEENSIDE,
            'k' => CastlingRights::BLACK_KINGSIDE,
            'q' => CastlingRights::BLACK_QUEENSIDE,
            '-' => continue,
            c => return Err(format!("invalid castling char: {c}")),
        };
        // Each right is named once.
        if rights.has(right) {
            return Err(format!("invalid castling char: {c}"));
        }
        rights.0 |= right.0;
    }
    Ok(rights)
}
