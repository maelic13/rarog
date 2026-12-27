//! The board's data: the placement, a state for every ply, and the facts a
//! position's queries share.

use std::cell::Cell;
use std::fmt;

use super::attacks::{ATTACKS, knight_attacks_of, pawn_attacks_of};
use super::bitboard::Bitboard;
use super::geometry::between;
use super::material::Material;
use super::piece::{CastlingRights, Color, Piece};
use super::square::Square;
use super::zobrist::NO_EP;
use crate::eval::classical::PsqSum;

/// The states the board keeps, as a ring: more than any line takes back. A
/// search takes back no deeper than it went, at most its ply cap and a few
/// plies, and nothing else reads an earlier state than the current one.
pub(crate) const STATES: usize = 512;
const _: () = assert!(STATES.is_power_of_two());

/// The keys it keeps, as another ring. A repetition is looked for at most
/// [`REPETITION_REACH`] plies back, and as far again behind a position that
/// had itself repeated, so no key still wanted is overwritten, however long
/// the game.
pub(super) const KEYS: usize = 1024;
pub(super) const REPETITION_REACH: usize = 511;
const _: () = assert!(KEYS.is_power_of_two() && KEYS > 2 * REPETITION_REACH);

/// The derived keys' places in [`State::derived`].
pub(super) const PAWN_KEY: usize = 0;
pub(super) const MINOR_KEY: usize = 1;
/// White's; Black's follows.
pub(super) const NON_PAWN_KEY: usize = 2;

/// Which of a state's shared facts are known: in bits 0 and 1 the blockers
/// of White's and Black's king, then the check squares and the enemy's
/// attacks.
const CHECKS_KNOWN: u8 = 4;
const ATTACKS_KNOWN: u8 = 8;

/// One ply: what make computes in the first cache line, what the position's
/// queries find and share in the other two, beside the count of men.
#[derive(Clone)]
#[repr(C, align(64))]
pub(super) struct State {
    /// The pawn key, the minor-piece key and each side's non-pawn key.
    pub(super) derived: [u64; 4],
    pub(super) checkers: Bitboard,
    /// The evaluation's material and piece-square sum.
    pub(super) psq: PsqSum,
    /// Plies since the last capture or pawn move; a null move leaves it.
    /// The counters have four bytes each because the compiler may read that
    /// many: a read that spans two stores of the make before has to wait for
    /// both.
    pub(super) rule50: u32,
    /// Plies since the last null move or since the board was set up.
    pub(super) since_null: u32,
    pub(super) fullmove: u32,
    pub(super) castling: CastlingRights,
    /// The square a pawn can be taken on in passing, when some capture there
    /// is legal, else [`NO_EP`].
    pub(super) ep: u8,
    /// The code of the man the last move took, 0 for none.
    pub(super) captured: u8,
    known: Cell<u8>,

    /// By piece type from 1, the squares from which a piece of the side to
    /// move checks, the king's empty; on either side of them White's king's
    /// blockers (0) and Black's (7).
    node: [Cell<Bitboard>; 8],

    /// By colour, its sliders that pin a man of the other colour to its king.
    pinners: [Cell<Bitboard>; 2],
    /// By [`AttackedBy`], the squares the side not to move attacks.
    attacked: [Cell<Bitboard>; 4],
    /// Written by make, and here because the first line is full.
    pub(super) material: Material,
}

const _: () = assert!(size_of::<State>() == 192 && std::mem::offset_of!(State, node) == 64);

impl State {
    /// The key over the men alone, which a null move leaves as it is.
    #[cfg(debug_assertions)]
    const fn placement_key(&self) -> u64 {
        self.derived[PAWN_KEY] ^ self.derived[NON_PAWN_KEY] ^ self.derived[NON_PAWN_KEY + 1]
    }

    /// The squares from which a man of type code `kind` checks, if known.
    #[inline(always)]
    pub(super) fn known_checks(&self, kind: usize) -> Bitboard {
        debug_assert!(self.known.get() & CHECKS_KNOWN != 0);
        self.node[kind & 7].get()
    }

    /// The blockers of `color`'s king, if known.
    #[inline(always)]
    pub(super) fn known_blockers(&self, color: Color) -> Bitboard {
        debug_assert!(self.known.get() & 1 << color as u8 != 0);
        self.node[color as usize * 7].get()
    }

    const fn empty() -> Self {
        Self {
            derived: [0; 4],
            checkers: Bitboard::EMPTY,
            psq: PsqSum::ZERO,
            rule50: 0,
            since_null: 0,
            fullmove: 1,
            castling: CastlingRights::NONE,
            ep: NO_EP,
            captured: 0,
            known: Cell::new(0),
            node: [const { Cell::new(Bitboard::EMPTY) }; 8],
            pinners: [const { Cell::new(Bitboard::EMPTY) }; 2],
            attacked: [const { Cell::new(Bitboard::EMPTY) }; 4],
            material: Material::NONE,
        }
    }

    /// Marks this as a position nothing has been asked of.
    #[inline(always)]
    pub(super) fn forget(&mut self) {
        self.known.set(0);
    }
}

/// The enemy's attacks, graded by the dearest man among the attackers.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AttackedBy {
    Pawns = 0,
    /// Pawns, knights and bishops.
    MinorsOrLess = 1,
    /// All of those and rooks.
    RooksOrLess = 2,
    Anything = 3,
}

#[derive(Clone)]
#[repr(align(64))]
pub(super) struct Mailbox(pub(super) [u8; 64]);

/// A chess position and the line that led to it.
#[repr(C, align(64))]
pub struct Board {
    /// The men by type from 1, both colours; every man at 0.
    pub(super) by_type: [Bitboard; 8],
    pub(super) by_color: [Bitboard; 2],
    pub(super) states: Box<[State; STATES]>,
    /// Every position's key, on its own so that the repetition tests read
    /// eight positions a cache line.
    pub(super) keys: Box<[u64; KEYS]>,
    /// Moves made since the board was set up, null moves included.
    pub(super) ply: usize,
    pub(super) kings: [Square; 2],
    pub(super) side_to_move: Color,
    /// The man on each square, by its code (see [`Piece`]).
    pub(super) mailbox: Mailbox,
}

impl Clone for Board {
    fn clone(&self) -> Self {
        let mut clone = Self::empty();
        clone.by_type = self.by_type;
        clone.by_color = self.by_color;
        let states = STATES.min(self.ply + 1);
        clone.states[..states].clone_from_slice(&self.states[..states]);
        clone.keys.copy_from_slice(&self.keys[..]);
        clone.ply = self.ply;
        clone.kings = self.kings;
        clone.side_to_move = self.side_to_move;
        clone.mailbox = self.mailbox.clone();
        clone
    }
}

/// A key as the transposition table sees it: from rule-50 clock 14 on it
/// changes every eight plies, so positions far apart on the clock do not
/// share entries.
#[inline(always)]
pub const fn table_key(key: u64, rule50: u32) -> u64 {
    if rule50 < 14 {
        key
    } else {
        // One step of Knuth's linear congruential generator.
        let step = ((rule50 - 14) / 8) as u64;
        key ^ (step
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407)
            << 1)
    }
}

impl Board {
    /// A board without men, for the set-up code to fill.
    pub(super) fn empty() -> Self {
        fn boxed<T: Clone, const N: usize>(value: T) -> Box<[T; N]> {
            let ring: Result<Box<[T; N]>, _> = vec![value; N].into_boxed_slice().try_into();
            ring.unwrap_or_else(|_| unreachable!("the slice has N items"))
        }
        Self {
            by_type: [Bitboard::EMPTY; 8],
            by_color: [Bitboard::EMPTY; 2],
            states: boxed(State::empty()),
            keys: boxed(0),
            ply: 0,
            kings: [Square::A1; 2],
            side_to_move: Color::White,
            mailbox: Mailbox([0; 64]),
        }
    }

    // ---- The placement ---------------------------------------------------

    /// `color`'s men of type `piece`.
    #[inline(always)]
    pub fn pieces(&self, color: Color, piece: Piece) -> Bitboard {
        self.by_type[piece.type_code()] & self.by_color[color as usize]
    }

    /// Both sides' men of type `piece`.
    #[inline(always)]
    pub fn pieces_of(&self, piece: Piece) -> Bitboard {
        self.by_type[piece.type_code()]
    }

    /// The men with the code `code` (see [`Piece`]).
    #[inline(always)]
    pub(crate) fn men_of_code(&self, code: u8) -> Bitboard {
        self.by_type[(code & 7) as usize] & self.by_color[(code >> 3 & 1) as usize]
    }

    #[inline(always)]
    pub fn color_occ(&self, color: Color) -> Bitboard {
        self.by_color[color as usize]
    }

    #[inline(always)]
    pub fn occupied(&self) -> Bitboard {
        self.by_type[0]
    }

    #[inline(always)]
    pub fn occupied_count(&self) -> u32 {
        self.occupied().count()
    }

    /// The colour and type of the man on `sq`.
    #[inline(always)]
    pub fn piece_at(&self, sq: Square) -> Option<(Color, Piece)> {
        Piece::decode(self.mailbox.0[sq.index()])
    }

    /// The code of the man on `sq`, 0 to 15, 0 for an empty square.
    #[inline(always)]
    pub(crate) fn code_on(&self, sq: Square) -> usize {
        (self.mailbox.0[sq.index()] & 15) as usize
    }

    /// The type of the man `mv` moves.
    pub fn moving_piece(&self, mv: super::Move) -> Piece {
        let man = self.piece_at(mv.from_sq());
        man.expect("a move starts on a man").1
    }

    #[inline(always)]
    pub fn king_sq(&self, color: Color) -> Square {
        self.kings[color as usize]
    }

    // ---- The state -------------------------------------------------------

    #[inline(always)]
    pub(super) fn state(&self) -> &State {
        &self.states[self.ply & (STATES - 1)]
    }

    /// The key `plies` back.
    #[inline(always)]
    pub(super) fn key_back(&self, plies: usize) -> u64 {
        self.keys[self.ply.wrapping_sub(plies) & (KEYS - 1)]
    }

    #[inline(always)]
    pub fn side_to_move(&self) -> Color {
        self.side_to_move
    }

    #[inline(always)]
    pub fn castling(&self) -> CastlingRights {
        self.state().castling
    }

    /// The square a pawn can be taken on in passing, if a capture there is
    /// legal.
    #[inline(always)]
    pub fn ep_square(&self) -> Option<Square> {
        let ep = self.state().ep;
        (ep != NO_EP).then_some(Square(ep))
    }

    /// Plies since the last capture or pawn move, at most the largest number
    /// a FEN can carry.
    #[inline(always)]
    pub fn halfmove_clock(&self) -> u32 {
        self.state().rule50.min(u8::MAX.into())
    }

    /// The number of the current move, at most the largest a FEN can carry.
    #[inline(always)]
    pub fn fullmove(&self) -> u32 {
        self.state().fullmove.min(u16::MAX.into())
    }

    /// The position's key, which repetitions compare.
    #[inline(always)]
    pub fn hash(&self) -> u64 {
        self.key_back(0)
    }

    /// The key the transposition table is probed with ([`table_key`]).
    #[inline(always)]
    pub fn key(&self) -> u64 {
        table_key(self.hash(), self.halfmove_clock())
    }

    /// The key over the pawns alone.
    #[inline(always)]
    pub fn pawn_key(&self) -> u64 {
        self.state().derived[PAWN_KEY]
    }

    /// The key over both sides' knights and bishops.
    #[inline(always)]
    pub fn minor_key(&self) -> u64 {
        self.state().derived[MINOR_KEY]
    }

    /// The key over `color`'s knights, bishops, rooks, queens and king.
    #[inline(always)]
    pub fn non_pawn_key(&self, color: Color) -> u64 {
        self.state().derived[NON_PAWN_KEY + color as usize]
    }

    /// The key over the men alone, by which a debug build tells placements
    /// apart.
    #[cfg(debug_assertions)]
    pub(crate) fn placement_key(&self) -> u64 {
        self.state().placement_key()
    }

    /// [`Self::placement_key`] of the position before the last move.
    #[cfg(debug_assertions)]
    pub(crate) fn placement_key_before(&self) -> u64 {
        self.states[self.ply.wrapping_sub(1) & (STATES - 1)].placement_key()
    }

    /// The compiled-in weights' material and piece-square sum, from White.
    /// The builds whose weights change sum every man instead, so they have
    /// it only in their tests.
    #[cfg(any(not(any(feature = "tune", feature = "texel")), test))]
    #[inline(always)]
    pub(crate) fn psq_sum(&self) -> PsqSum {
        self.state().psq
    }

    /// The men on the board, by kind.
    #[inline(always)]
    pub fn material(&self) -> Material {
        self.state().material
    }

    /// `color`'s knights, bishops, rooks and queens.
    #[inline(always)]
    pub fn officers(&self, color: Color) -> Bitboard {
        self.color_occ(color) & !(self.pieces_of(Piece::Pawn) | self.pieces_of(Piece::King))
    }

    /// The enemy men giving check.
    #[inline(always)]
    pub fn checkers(&self) -> Bitboard {
        self.state().checkers
    }

    #[inline(always)]
    pub fn is_in_check(&self) -> bool {
        self.checkers().any()
    }

    /// The man the last move took, if it took one.
    pub fn captured(&self) -> Option<(Color, Piece)> {
        Piece::decode(self.state().captured)
    }

    /// The code of the man the last move took, 0 after any other move and on
    /// a board just set up.
    #[inline(always)]
    pub(crate) fn captured_code(&self) -> usize {
        (self.state().captured & 15) as usize
    }

    // ---- What a position's queries share -----------------------------------

    /// The men of either colour that alone stand between `color`'s king and
    /// an enemy slider: its own are pinned, the enemy's uncover a check by
    /// leaving the line.
    #[inline(always)]
    pub fn blockers(&self, color: Color) -> Bitboard {
        let state = self.state();
        if state.known.get() & (1 << color as u8) == 0 {
            self.find_blockers(color);
        }
        state.node[color as usize * 7].get()
    }

    /// Both kings' blockers, White's first.
    #[inline(always)]
    pub(crate) fn both_blockers(&self) -> [Bitboard; 2] {
        const BOTH: u8 = 1 << Color::White as u8 | 1 << Color::Black as u8;
        let state = self.state();
        if state.known.get() & BOTH != BOTH {
            self.find_both_blockers();
        }
        [
            state.known_blockers(Color::White),
            state.known_blockers(Color::Black),
        ]
    }

    /// `color`'s sliders that pin a man of the other colour to its king.
    #[inline(always)]
    pub fn pinners(&self, color: Color) -> Bitboard {
        // They are found with the blockers of the king they aim at.
        self.blockers(!color);
        self.state().pinners[color as usize].get()
    }

    /// The squares from which a man of each type, by its number from 1,
    /// checks for the side to move. The king's entry is empty; 0 and 7 hold
    /// something else.
    #[inline(always)]
    pub(crate) fn check_squares(&self) -> &[Cell<Bitboard>; 8] {
        &self.state_with_checks().node
    }

    /// The squares from which `piece` of the side to move gives direct check.
    pub fn checks_by(&self, piece: Piece) -> Bitboard {
        self.check_squares()[piece.type_code()].get()
    }

    /// The squares the side not to move attacks with men up to a value, seen
    /// through the side to move's king, so that the squares a checked king
    /// cannot step back to are among them.
    #[inline(always)]
    pub fn attacked(&self, by: AttackedBy) -> Bitboard {
        let state = self.state();
        if state.known.get() & ATTACKS_KNOWN == 0 {
            self.find_attacked();
        }
        state.attacked[by as usize].get()
    }

    /// Every attacked square, if this position has been asked for them.
    #[inline(always)]
    pub(super) fn attacked_if_known(&self) -> Option<Bitboard> {
        let state = self.state();
        (state.known.get() & ATTACKS_KNOWN != 0).then(|| state.attacked[3].get())
    }

    /// The state, with what says whether a move of the side to move checks:
    /// the check squares and the blockers of the enemy king.
    #[inline(always)]
    pub(super) fn state_with_checks(&self) -> &State {
        let state = self.state();
        let needed = CHECKS_KNOWN | 1 << !self.side_to_move as u8;
        if state.known.get() & needed == needed {
            return state;
        }
        self.find_checks()
    }

    #[inline(never)]
    fn find_checks(&self) -> &State {
        let state = self.state();
        let them = !self.side_to_move;
        if state.known.get() & CHECKS_KNOWN == 0 {
            self.set_check_squares(state);
        }
        if state.known.get() & 1 << them as u8 == 0 {
            self.set_blockers(state, them);
        }
        state
    }

    #[inline(never)]
    fn find_both_blockers(&self) {
        let state = self.state();
        for color in [Color::White, Color::Black] {
            if state.known.get() & 1 << color as u8 == 0 {
                self.set_blockers(state, color);
            }
        }
    }

    #[inline(never)]
    fn find_blockers(&self, color: Color) {
        self.set_blockers(self.state(), color);
    }

    #[inline(always)]
    fn set_blockers(&self, state: &State, color: Color) {
        crate::diag_count!(board_blocker_searches);
        let king = self.king_sq(color);
        let queens = self.pieces_of(Piece::Queen);
        let snipers = ((ATTACKS.rook_rays(king) & (queens | self.pieces_of(Piece::Rook)))
            | (ATTACKS.bishop_rays(king) & (queens | self.pieces_of(Piece::Bishop))))
            & self.color_occ(!color);
        // The snipers do not shield the king from one another.
        let others = self.occupied() ^ snipers;
        let ours = self.color_occ(color);
        let mut blockers = Bitboard::EMPTY;
        let mut pinners = Bitboard::EMPTY;
        for sniper in snipers {
            let line = between(king, sniper) & others;
            if line.any() && !line.more_than_one() {
                blockers |= line;
                if (line & ours).any() {
                    pinners |= Bitboard::from(sniper);
                }
            }
        }
        state.node[color as usize * 7].set(blockers);
        state.pinners[(!color) as usize].set(pinners);
        state.known.set(state.known.get() | (1 << color as u8));
    }

    #[inline(always)]
    fn set_check_squares(&self, state: &State) {
        crate::diag_count!(board_check_square_sets);
        let them = !self.side_to_move;
        let king = self.king_sq(them);
        let diagonals = ATTACKS.bishop(king, self.occupied());
        let lines = ATTACKS.rook(king, self.occupied());
        // A pawn of ours checks from where a pawn of theirs on the king's
        // square would attack.
        state.node[Piece::Pawn.type_code()].set(ATTACKS.pawn(them, king));
        state.node[Piece::Knight.type_code()].set(ATTACKS.knight(king));
        state.node[Piece::Bishop.type_code()].set(diagonals);
        state.node[Piece::Rook.type_code()].set(lines);
        state.node[Piece::Queen.type_code()].set(diagonals | lines);
        state.node[Piece::King.type_code()].set(Bitboard::EMPTY);
        state.known.set(state.known.get() | CHECKS_KNOWN);
    }

    #[inline(never)]
    fn find_attacked(&self) {
        crate::diag_count!(board_attack_maps);
        let us = self.side_to_move;
        let them = !us;
        let occupied = self.occupied() ^ Bitboard::from(self.king_sq(us));
        let pawns = pawn_attacks_of(them, self.pieces(them, Piece::Pawn));
        let mut minors = pawns | knight_attacks_of(self.pieces(them, Piece::Knight));
        for sq in self.pieces(them, Piece::Bishop) {
            minors |= ATTACKS.bishop(sq, occupied);
        }
        let mut rooks = minors;
        for sq in self.pieces(them, Piece::Rook) {
            rooks |= ATTACKS.rook(sq, occupied);
        }
        let mut all = rooks | ATTACKS.king(self.king_sq(them));
        for sq in self.pieces(them, Piece::Queen) {
            all |= ATTACKS.queen(sq, occupied);
        }
        let state = self.state();
        for (cell, set) in state.attacked.iter().zip([pawns, minors, rooks, all]) {
            cell.set(set);
        }
        state.known.set(state.known.get() | ATTACKS_KNOWN);
    }

    // ---- Attacks -----------------------------------------------------------

    /// The men of both colours attacking `sq` through `occupied`.
    #[inline(always)]
    pub fn attackers_to(&self, sq: Square, occupied: Bitboard) -> Bitboard {
        let queens = self.pieces_of(Piece::Queen);
        ATTACKS.pawn(Color::Black, sq) & self.pieces(Color::White, Piece::Pawn)
            | ATTACKS.pawn(Color::White, sq) & self.pieces(Color::Black, Piece::Pawn)
            | ATTACKS.knight(sq) & self.pieces_of(Piece::Knight)
            | ATTACKS.king(sq) & self.pieces_of(Piece::King)
            | ATTACKS.bishop(sq, occupied) & (queens | self.pieces_of(Piece::Bishop))
            | ATTACKS.rook(sq, occupied) & (queens | self.pieces_of(Piece::Rook))
    }

    /// Whether `by` attacks `sq` through `occupied`. The leapers and the
    /// empty-board lines answer most squares without a slider lookup.
    #[inline(always)]
    pub(crate) fn is_attacked(&self, sq: Square, by: Color, occupied: Bitboard) -> bool {
        let theirs = self.color_occ(by);
        let leapers = ATTACKS.pawn(!by, sq) & self.pieces_of(Piece::Pawn)
            | ATTACKS.knight(sq) & self.pieces_of(Piece::Knight)
            | ATTACKS.king(sq) & self.pieces_of(Piece::King);
        if (leapers & theirs).any() {
            return true;
        }
        let queens = self.pieces_of(Piece::Queen);
        let diagonal = (queens | self.pieces_of(Piece::Bishop)) & theirs;
        let straight = (queens | self.pieces_of(Piece::Rook)) & theirs;
        ((ATTACKS.bishop_rays(sq) & diagonal).any()
            && (ATTACKS.bishop(sq, occupied) & diagonal).any())
            || ((ATTACKS.rook_rays(sq) & straight).any()
                && (ATTACKS.rook(sq, occupied) & straight).any())
    }
}

impl Default for Board {
    fn default() -> Self {
        Self::starting_position()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  +-----------------+")?;
        for rank in (0..8).rev() {
            write!(f, "{} | ", rank + 1)?;
            for file in 0..8u8 {
                match self.piece_at(Square(rank * 8 + file)) {
                    Some((color, piece)) => write!(f, "{} ", piece.letter(color))?,
                    None => write!(f, ". ")?,
                }
            }
            writeln!(f, "|")?;
        }
        writeln!(f, "  +-----------------+")?;
        writeln!(f, "    a b c d e f g h")?;
        writeln!(f, "  Side: {:?}", self.side_to_move)?;
        writeln!(f, "  Castling: {}", self.castling().as_str())?;
        if let Some(ep) = self.ep_square() {
            writeln!(f, "  EP: {ep}")?;
        }
        writeln!(f, "  Hash: 0x{:016X}", self.hash())
    }
}
