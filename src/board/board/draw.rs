//! Draw rules: fifty moves (mate-first), lazy repetition walks over the flat
//! `State` stack, Cuckoo upcoming-repetition detection, and dead material.

use super::*;

impl Board {
    #[inline(always)]
    fn is_rule50_draw(&self) -> bool {
        self.state().halfmove_clock >= 100 && (!self.is_in_check() || self.has_legal_move())
    }

    #[cold]
    #[inline(never)]
    fn has_legal_move(&self) -> bool {
        let mut moves = MoveList::new();
        self.generate_legal_movelist_into(&mut moves);
        !moves.is_empty()
    }

    pub fn can_declare_draw(&self) -> bool {
        self.is_rule50_draw() || self.has_insufficient_material() || self.is_threefold_repetition()
    }

    pub fn has_repeated_position(&self) -> bool {
        self.state().halfmove_clock >= 4 && self.is_repetition(2)
    }

    pub fn is_draw_at(&self, ply: usize) -> bool {
        self.is_dead_material() || self.is_rule50_draw() || self.repetition_draw_at(ply)
    }

    /// No pawn, rook or queen, and: three men or fewer; a minor each unless a
    /// king stands in a corner; or two bishops on one square color.
    #[inline(always)]
    pub(crate) fn is_dead_material(&self) -> bool {
        if (self.by_type[Piece::Pawn as usize]
            | self.by_type[Piece::Rook as usize]
            | self.by_type[Piece::Queen as usize])
            .any()
        {
            return false;
        }
        let men = self.occupied_count();
        if men != 4 {
            return men < 4;
        }
        let stm = self.side_to_move;
        let minors = self.by_type[Piece::Knight as usize] | self.by_type[Piece::Bishop as usize];
        if (minors & self.by_color[stm as usize]).count() == 1 {
            const CORNERS: Bitboard = Bitboard(0x8100_0000_0000_0081);
            return (self.by_type[Piece::King as usize] & CORNERS).is_empty();
        }
        if self.by_type[Piece::Knight as usize].any() {
            return false;
        }
        const ONE_SQUARE_COLOUR: Bitboard = Bitboard(0x55AA_55AA_55AA_55AA);
        (self.by_type[Piece::Bishop as usize] & ONE_SQUARE_COLOUR).count() != 1
    }

    #[inline(always)]
    pub(super) fn repetition_window(&self) -> usize {
        let st = self.state();
        usize::from(st.halfmove_clock)
            .min(usize::from(st.plies_from_null))
            .min(self.sp)
    }

    #[inline(always)]
    pub(super) fn key_back(&self, plies: usize) -> u64 {
        debug_assert!(plies <= self.sp);
        // SAFETY: `plies <= self.sp < self.states.len()`.
        unsafe { self.states.get_unchecked(self.sp - plies).hash }
    }

    fn repeats_back(&self, plies: usize, window: usize) -> bool {
        let key = self.key_back(plies);
        let mut older = plies + 4;
        while older <= window {
            if self.key_back(older) == key {
                return true;
            }
            older += 2;
        }
        false
    }

    fn repetition_draw_at(&self, ply: usize) -> bool {
        let window = self.repetition_window();
        if window < 4 {
            return false;
        }
        let hash = self.state().hash;
        let mut plies = 4;
        while plies <= window {
            if self.key_back(plies) == hash {
                return plies < ply || self.repeats_back(plies, window);
            }
            plies += 2;
        }
        false
    }

    pub(crate) fn upcoming_repetition(&self, ply: usize) -> bool {
        let window = self.repetition_window();
        if window < 3 {
            return false;
        }
        let hash = self.state().hash;
        let side = ZOBRIST.side();
        let mut theirs = hash ^ self.key_back(1) ^ side;
        let mut plies = 3;
        while plies <= window {
            theirs ^= self.key_back(plies - 1) ^ self.key_back(plies) ^ side;
            if theirs == 0
                && let Some((from, to)) = CUCKOO.reversible_move(hash ^ self.key_back(plies))
                && (between(from, to) & self.occupied).is_empty()
                && (ply > plies || self.repeats_back(plies, window))
            {
                return true;
            }
            plies += 2;
        }
        false
    }

    pub(crate) fn is_arbiter_draw(&self, rule50: bool) -> bool {
        (rule50 && self.is_rule50_draw()) || self.is_threefold_repetition()
    }

    pub(crate) fn has_repetition_since_zeroing(&self) -> bool {
        let window = usize::from(self.state().halfmove_clock).min(self.sp);
        if window < 4 {
            return false;
        }
        for newer in 0..=window - 4 {
            let key = self.key_back(newer);
            let mut older = newer + 4;
            while older <= window {
                if self.key_back(older) == key {
                    return true;
                }
                older += 2;
            }
        }
        false
    }

    pub(crate) fn dtz_is_dtm(&self) -> bool {
        let pawns = self.by_type[Piece::Pawn as usize];
        let heavy = self.by_type[Piece::Queen as usize] | self.by_type[Piece::Rook as usize];
        let men = self.occupied_count();
        pawns.is_empty() && (men == 3 || (men == 4 && heavy.is_empty()))
    }

    pub fn game_result(&self) -> Option<GameResult> {
        if self.can_declare_draw() {
            return Some(GameResult::Draw);
        }

        if !self.has_legal_move() {
            if self.is_in_check() {
                return match self.side_to_move {
                    Color::White => Some(GameResult::BlackCheckmates),
                    Color::Black => Some(GameResult::WhiteCheckmates),
                };
            }
            return Some(GameResult::Stalemate);
        }
        None
    }

    fn has_insufficient_material(&self) -> bool {
        if (self.by_type[Piece::Pawn as usize]
            | self.by_type[Piece::Rook as usize]
            | self.by_type[Piece::Queen as usize])
            .any()
        {
            return false;
        }
        let knights = self.by_type[Piece::Knight as usize];
        let bishops = self.by_type[Piece::Bishop as usize];
        let minors = knights | bishops;
        if minors.count() <= 1 {
            return true;
        }
        if knights.any() {
            return false;
        }
        const ONE_SQUARE_COLOUR: Bitboard = Bitboard(0x55AA_55AA_55AA_55AA);
        let light = (bishops & ONE_SQUARE_COLOUR).any();
        let dark = (bishops & !ONE_SQUARE_COLOUR).any();
        !(light && dark)
    }

    fn is_threefold_repetition(&self) -> bool {
        self.is_repetition(3)
    }

    fn is_repetition(&self, needed_count: usize) -> bool {
        let mut count = 1usize;
        let max_plies = usize::from(self.state().halfmove_clock).min(self.sp);
        let hash = self.state().hash;
        let mut plies_back = 2usize;

        while plies_back <= max_plies {
            if self.key_back(plies_back) == hash {
                count += 1;
                if count >= needed_count {
                    return true;
                }
            }
            plies_back += 2;
        }

        false
    }
}
