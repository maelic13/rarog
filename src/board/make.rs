//! Making moves and taking them back.
//!
//! A make writes the next ply's state and changes the placement in place;
//! taking the move back changes the placement back and steps to the ply
//! before, whose state was never touched.

use super::attacks::ATTACKS;
use super::bitboard::Bitboard;
use super::moves::{Move, MoveKind};
use super::piece::{Color, Piece};
use super::placement::{MadeMove, Man};
use super::square::Square;
use super::state::{Board, KEYS, MINOR_KEY, NON_PAWN_KEY, PAWN_KEY, STATES, State, table_key};
use super::zobrist::{NO_EP, ZOBRIST};
use crate::infra;

/// All ones for each derived key a man is part of. Aligned as it is read, one
/// vector a man.
#[repr(align(32))]
struct KeyMasks([u64; 4]);

/// By a man's code, which derived keys its key enters, in the order of
/// [`State::derived`]: pawn, minor piece, White's and Black's non-pawn.
static DERIVED_MASKS: [KeyMasks; 16] = {
    let mut masks = [const { KeyMasks([0; 4]) }; 16];
    let mut color = 0;
    while color < 2 {
        let row = color * 8;
        masks[row + PAWN].0[PAWN_KEY] = u64::MAX;
        masks[row + Piece::Knight.type_code()].0[MINOR_KEY] = u64::MAX;
        masks[row + Piece::Bishop.type_code()].0[MINOR_KEY] = u64::MAX;
        let mut piece = Piece::Knight.type_code();
        while piece <= KING {
            masks[row + piece].0[NON_PAWN_KEY + color] = u64::MAX;
            piece += 1;
        }
        color += 1;
    }
    masks
};

const PAWN: usize = Piece::Pawn.type_code();
const KING: usize = Piece::King.type_code();

impl State {
    /// Folds a man appearing on a square, or leaving it, into the derived
    /// keys.
    #[inline(always)]
    fn toggle_derived(&mut self, code: usize, key: u64) {
        for (derived, mask) in self.derived.iter_mut().zip(&DERIVED_MASKS[code & 15].0) {
            *derived ^= key & mask;
        }
    }
}

impl Board {
    /// Plays a legal move.
    pub fn make_move(&mut self, mv: Move) {
        self.make_move_with(mv, |_| ());
    }

    /// Plays a legal move. `on_key` is called with the new position's table key as soon as it is
    /// known, before the rest of the work, and once more if an en-passant
    /// square then changes it. Returns the men it moved and took.
    #[inline(always)]
    pub(crate) fn make_move_with(&mut self, mv: Move, mut on_key: impl FnMut(u64)) -> MadeMove {
        crate::diag_count!(board_makes);
        if !mv.is_normal() {
            let made = self.make_special(mv);
            on_key(self.key());
            return made;
        }
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let us = self.side_to_move;
        let them = !us;
        let moving = self.code_on(from);
        let taken = self.code_on(to);
        debug_assert!(moving != 0 && moving >> 3 == us as usize);

        // Up to the placement no step branches on what the move is: an empty
        // square's keys and values are zero.
        let parent = self.state_with_checks();
        let old_rights = parent.castling;
        let rights = old_rights.after(from, to);
        let moved_key = ZOBRIST.men[moving][from.index()] ^ ZOBRIST.men[moving][to.index()];
        let taken_key = ZOBRIST.men[taken][to.index()];
        let key = self.hash()
            ^ ZOBRIST.side()
            ^ moved_key
            ^ taken_key
            ^ ZOBRIST.ep(parent.ep)
            ^ ZOBRIST.castling(old_rights)
            ^ ZOBRIST.castling(rights);
        let is_pawn = moving & 7 == PAWN;
        // All ones for a move that can be taken back on the board.
        let reversible = u32::from(is_pawn | (taken != 0)).wrapping_sub(1);
        let rule50 = (parent.rule50 + 1) & reversible;
        on_key(table_key(key, rule50));

        // The moved man's own check, from what the parent's queries share. A
        // man that uncovers one leaves the line, and then there may be two.
        let checks = parent.known_checks(moving) & Bitboard::from(to);
        let uncovers = parent.known_blockers(them).contains(from);

        let (moved_masks, taken_masks) = (&DERIVED_MASKS[moving].0, &DERIVED_MASKS[taken].0);
        let mut derived = parent.derived;
        for (key, mask) in derived.iter_mut().zip(moved_masks) {
            *key ^= moved_key & mask;
        }
        for (key, mask) in derived.iter_mut().zip(taken_masks) {
            *key ^= taken_key & mask;
        }
        let psq = parent.psq.after(moving, taken, from, to);
        let material = parent.material.without(taken);
        let since_null = parent.since_null + 1;
        let fullmove = parent.fullmove + us as u32;

        self.keys[(self.ply + 1) & (KEYS - 1)] = key;
        let next = (self.ply + 1) & (STATES - 1);
        let child = &mut self.states[next];
        child.derived = derived;
        child.checkers = checks;
        child.psq = psq;
        child.rule50 = rule50;
        child.since_null = since_null;
        child.fullmove = fullmove;
        child.castling = rights;
        child.ep = NO_EP;
        child.captured = self.mailbox.0[to.index()];
        child.material = material;
        child.forget();

        // A capture leaves the total occupancy of `to` alone; on an empty
        // square type 0, the total, takes the toggle instead.
        let from_bb = Bitboard::from(from);
        let to_bb = Bitboard::from(to);
        self.by_type[0] ^= from_bb;
        self.by_type[taken & 7] ^= to_bb;
        self.by_type[moving & 7] ^= from_bb | to_bb;
        self.by_color[us as usize] ^= from_bb | to_bb;
        self.by_color[them as usize] &= !to_bb;
        self.mailbox.0[to.index()] = self.mailbox.0[from.index()];
        self.mailbox.0[from.index()] = 0;
        if moving & 7 == KING {
            self.kings[us as usize] = to;
        }
        self.side_to_move = them;
        self.ply += 1;

        if uncovers {
            self.states[next].checkers = self.find_checkers();
        }
        debug_assert_eq!(self.checkers(), self.find_checkers(), "{mv}");

        if is_pawn && from.0 ^ to.0 == 16 {
            let ep = Square(u8::midpoint(from.0, to.0));
            if (ATTACKS.pawn(us, ep) & self.pieces(them, Piece::Pawn)).any()
                && self.set_ep_square(ep)
            {
                on_key(table_key(self.hash(), 0));
            }
        }
        MadeMove {
            mv,
            moved: Man::from_code(infra::to_u8(moving)).expect("a move moves a man"),
            taken: Man::from_code(infra::to_u8(taken)),
        }
    }

    /// Castling, en passant and promotion.
    #[inline(never)]
    fn make_special(&mut self, mv: Move) -> MadeMove {
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let us = self.side_to_move;
        let parent = self.state();
        let mut child = parent.clone();
        child.since_null = parent.since_null + 1;
        child.fullmove = parent.fullmove + us as u32;
        child.castling = parent.castling.after(from, to);
        child.ep = NO_EP;
        child.captured = 0;
        child.forget();
        let mut key = self.hash()
            ^ ZOBRIST.side()
            ^ ZOBRIST.ep(parent.ep)
            ^ ZOBRIST.castling(parent.castling)
            ^ ZOBRIST.castling(child.castling);

        let mut fold = |child: &mut State, code: u8, sq: Square, placed: bool| {
            let code = (code & 15) as usize;
            let man_key = ZOBRIST.men[code][sq.index()];
            key ^= man_key;
            child.toggle_derived(code, man_key);
            if placed {
                child.psq.add(code, sq);
                child.material = child.material.with(code);
            } else {
                child.psq.remove(code, sq);
                child.material = child.material.without(code);
            }
        };
        let mover = if mv.kind() == MoveKind::Castling {
            let (king_to, rook_to) = mv.castled_squares();
            let (king, rook) = (Piece::King.code(us), Piece::Rook.code(us));
            for (code, old, new) in [(king, from, king_to), (rook, to, rook_to)] {
                fold(&mut child, code, old, false);
                fold(&mut child, code, new, true);
            }
            self.lift(from);
            self.lift(to);
            self.place(king, king_to);
            self.place(rook, rook_to);
            child.rule50 += 1;
            Piece::King
        } else {
            let victim = taken_square(mv);
            let pawn = Piece::Pawn.code(us);
            let landed = mv.promotion().map_or(pawn, |piece| piece.code(us));
            child.captured = self.mailbox.0[victim.index()];
            if child.captured != 0 {
                let captured = child.captured;
                fold(&mut child, captured, victim, false);
                self.lift(victim);
            }
            fold(&mut child, pawn, from, false);
            fold(&mut child, landed, to, true);
            self.lift(from);
            self.place(landed, to);
            child.rule50 = 0;
            Piece::Pawn
        };

        self.keys[(self.ply + 1) & (KEYS - 1)] = key;
        let next = (self.ply + 1) & (STATES - 1);
        self.side_to_move = !us;
        self.ply += 1;
        child.checkers = self.find_checkers();
        let made = MadeMove {
            mv,
            moved: Man::new(us, mover),
            taken: Man::from_code(child.captured),
        };
        self.states[next] = child;
        made
    }

    /// Takes back the last move made, which was `mv`.
    #[inline(always)]
    pub fn unmake_move(&mut self, mv: Move) {
        debug_assert!(self.ply > 0, "no move to take back");
        if !mv.is_normal() {
            self.unmake_special(mv);
            return;
        }
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let captured = self.state().captured;
        let taken = self.captured_code();
        let moving = self.code_on(to);
        let them = self.side_to_move;
        let us = !them;
        let from_bb = Bitboard::from(from);
        let to_bb = Bitboard::from(to);
        self.by_type[0] ^= from_bb;
        self.by_type[taken & 7] ^= to_bb;
        self.by_type[moving & 7] ^= from_bb | to_bb;
        self.by_color[us as usize] ^= from_bb | to_bb;
        self.by_color[them as usize] |= Bitboard(u64::from(taken != 0) << to.0);
        self.mailbox.0[from.index()] = self.mailbox.0[to.index()];
        self.mailbox.0[to.index()] = captured;
        if moving & 7 == KING {
            self.kings[us as usize] = from;
        }
        self.side_to_move = us;
        self.ply -= 1;
    }

    #[inline(never)]
    fn unmake_special(&mut self, mv: Move) {
        let (from, to) = (mv.from_sq(), mv.to_sq());
        let captured = self.state().captured;
        let us = !self.side_to_move;
        self.side_to_move = us;
        if mv.is_castling() {
            let (king_to, rook_to) = mv.castled_squares();
            self.lift(king_to);
            self.lift(rook_to);
            self.place(Piece::King.code(us), from);
            self.place(Piece::Rook.code(us), to);
        } else {
            self.lift(to);
            self.place(Piece::Pawn.code(us), from);
            if captured != 0 {
                self.place(captured, taken_square(mv));
            }
        }
        self.ply -= 1;
    }

    /// Passes the turn. The en-passant square goes and the repetition window
    /// restarts; the halfmove clock stands still. Not in check.
    pub fn make_null_move(&mut self) {
        debug_assert!(!self.is_in_check(), "null move while in check");
        crate::diag_count!(board_null_makes);
        let us = self.side_to_move;
        let parent = self.state();
        let key = self.hash() ^ ZOBRIST.side() ^ ZOBRIST.ep(parent.ep);
        let derived = parent.derived;
        let psq = parent.psq;
        let material = parent.material;
        let rule50 = parent.rule50;
        let castling = parent.castling;
        let fullmove = parent.fullmove + us as u32;
        self.keys[(self.ply + 1) & (KEYS - 1)] = key;
        let next = (self.ply + 1) & (STATES - 1);
        let child = &mut self.states[next];
        child.derived = derived;
        child.checkers = Bitboard::EMPTY;
        child.psq = psq;
        child.rule50 = rule50;
        child.since_null = 0;
        child.fullmove = fullmove;
        child.castling = castling;
        child.ep = NO_EP;
        child.captured = 0;
        child.material = material;
        child.forget();
        self.side_to_move = !us;
        self.ply += 1;
    }

    pub fn unmake_null_move(&mut self) {
        debug_assert!(self.ply > 0, "no move to take back");
        self.side_to_move = !self.side_to_move;
        self.ply -= 1;
    }

    /// The enemy men attacking the side to move's king.
    #[inline(always)]
    pub(super) fn find_checkers(&self) -> Bitboard {
        let king = self.king_sq(self.side_to_move);
        self.attackers_to(king, self.occupied()) & self.color_occ(!self.side_to_move)
    }

    /// Records `ep` in this position and its key if a capture there is legal:
    /// a position is its legal moves, and a square nobody can use would split
    /// equal ones.
    pub(super) fn set_ep_square(&mut self, ep: Square) -> bool {
        if !self.ep_capture_exists(ep) {
            return false;
        }
        self.states[self.ply & (STATES - 1)].ep = ep.0;
        self.keys[self.ply & (KEYS - 1)] ^= ZOBRIST.ep(ep.0);
        true
    }

    /// Puts a man on an empty square, the keys and sums aside.
    pub(super) fn place(&mut self, code: u8, sq: Square) {
        debug_assert_eq!(self.mailbox.0[sq.index()], 0);
        let bb = Bitboard::from(sq);
        let color = (code >> 3 & 1) as usize;
        self.by_type[0] |= bb;
        self.by_type[(code & 7) as usize] |= bb;
        self.by_color[color] |= bb;
        self.mailbox.0[sq.index()] = code;
        if (code & 7) as usize == KING {
            self.kings[color] = sq;
        }
    }

    /// Takes the man off `sq`, the keys and sums aside.
    pub(super) fn lift(&mut self, sq: Square) {
        let code = self.mailbox.0[sq.index()];
        debug_assert_ne!(code, 0);
        let bb = Bitboard::from(sq);
        self.by_type[0] ^= bb;
        self.by_type[(code & 7) as usize] ^= bb;
        self.by_color[(code >> 3 & 1) as usize] ^= bb;
        self.mailbox.0[sq.index()] = 0;
    }

    /// Puts a man on an empty square of a position being set up.
    pub(super) fn set_up(&mut self, color: Color, piece: Piece, sq: Square) {
        let code = piece.code(color);
        self.place(code, sq);
        let key = ZOBRIST.piece(color, piece, sq);
        self.keys[self.ply & (KEYS - 1)] ^= key;
        let state = &mut self.states[self.ply & (STATES - 1)];
        state.toggle_derived(code as usize, key);
        state.psq.add(code as usize, sq);
        state.material = state.material.with(code as usize);
    }
}

/// The square of the man a promotion or an en-passant capture takes.
#[inline(always)]
pub(super) const fn taken_square(mv: Move) -> Square {
    if mv.is_en_passant() {
        passed_pawn_square(mv.to_sq())
    } else {
        mv.to_sq()
    }
}

/// The square of the pawn that passed over `ep`, taken by a capture there.
#[inline(always)]
pub(super) const fn passed_pawn_square(ep: Square) -> Square {
    // Rank 6 to rank 5, or rank 3 to rank 4.
    Square(ep.0 ^ 8)
}
