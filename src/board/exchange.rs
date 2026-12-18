//! The static exchange test.

use super::attacks::ATTACKS;
use super::bitboard::Bitboard;
use super::moves::Move;
use super::piece::{Color, Piece};
use super::square::Square;
use super::state::Board;

/// What the test counts a man as, by its code. A king is never taken, so it
/// counts nothing; neither does an empty square.
pub const EXCHANGE_VALUES: [i32; 16] = [
    0, 208, 781, 825, 1276, 2538, 0, 0, //
    0, 208, 781, 825, 1276, 2538, 0, 0,
];

const PAWN: i32 = EXCHANGE_VALUES[Piece::Pawn.type_code()];
const KNIGHT: i32 = EXCHANGE_VALUES[Piece::Knight.type_code()];
const BISHOP: i32 = EXCHANGE_VALUES[Piece::Bishop.type_code()];
const ROOK: i32 = EXCHANGE_VALUES[Piece::Rook.type_code()];
const QUEEN: i32 = EXCHANGE_VALUES[Piece::Queen.type_code()];

impl Board {
    /// Whether the exchange a legal move starts on its destination, each side
    /// taking back with its least valuable man, gains at least `threshold`.
    ///
    /// Castling, en passant and promotions count as even. A man pinned in
    /// this position does not take back while a slider that pins one of its
    /// side is still on the board, and the king takes back only a square the
    /// other side no longer attacks.
    #[inline(always)]
    pub fn see_ge(&self, mv: Move, threshold: i32) -> bool {
        crate::diag_count!(board_exchange_tests);
        if !mv.is_normal() {
            return threshold <= 0;
        }
        let (from, to) = (mv.from_sq(), mv.to_sq());
        // What the move wins at once, and then what is left of it when the
        // moved man is lost: most exchanges end on one of the two.
        let gain = EXCHANGE_VALUES[self.code_on(to)] - threshold;
        if gain < 0 {
            return false;
        }
        let at_stake = EXCHANGE_VALUES[self.code_on(from)] - gain;
        at_stake <= 0 || self.exchange_holds(from, to, at_stake)
    }

    /// Plays the exchange out. `swap` is what the side to take back stands to
    /// win beyond what it must.
    #[inline(never)]
    fn exchange_holds(&self, from: Square, to: Square, mut swap: i32) -> bool {
        crate::diag_count!(board_exchanges_played);
        let diagonal = self.pieces_of(Piece::Bishop) | self.pieces_of(Piece::Queen);
        let straight = self.pieces_of(Piece::Rook) | self.pieces_of(Piece::Queen);
        // Taking `to` off matters for pins: a pinned man moving along its pin
        // onto `to` keeps the line closed.
        let mut occupied = self.occupied() ^ Bitboard::from(from) ^ Bitboard::from(to);
        let mut side: Color = self.side_to_move();
        let mut attackers = self.attackers_to(to, occupied);
        let mut result = 1;

        loop {
            side = !side;
            attackers &= occupied;
            let mut men = attackers & self.color_occ(side);
            if men.is_empty() {
                break;
            }
            if (self.pinners(!side) & occupied).any() {
                men &= !self.blockers(side);
                if men.is_empty() {
                    break;
                }
            }
            result ^= 1;

            // The least valuable man takes, opening the line it stood on; a
            // side that stays behind even so has lost the exchange.
            let first = |men: Bitboard| Bitboard(men.0 & men.0.wrapping_neg());
            let pawns = men & self.pieces_of(Piece::Pawn);
            if pawns.any() {
                swap = PAWN - swap;
                if swap < result {
                    break;
                }
                occupied ^= first(pawns);
                attackers |= ATTACKS.bishop(to, occupied) & diagonal;
                continue;
            }
            let knights = men & self.pieces_of(Piece::Knight);
            if knights.any() {
                swap = KNIGHT - swap;
                if swap < result {
                    break;
                }
                occupied ^= first(knights);
                continue;
            }
            let bishops = men & self.pieces_of(Piece::Bishop);
            if bishops.any() {
                swap = BISHOP - swap;
                if swap < result {
                    break;
                }
                occupied ^= first(bishops);
                attackers |= ATTACKS.bishop(to, occupied) & diagonal;
                continue;
            }
            let rooks = men & self.pieces_of(Piece::Rook);
            if rooks.any() {
                swap = ROOK - swap;
                if swap < result {
                    break;
                }
                occupied ^= first(rooks);
                attackers |= ATTACKS.rook(to, occupied) & straight;
                continue;
            }
            let queens = men & self.pieces_of(Piece::Queen);
            if queens.any() {
                swap = QUEEN - swap;
                occupied ^= first(queens);
                attackers |= (ATTACKS.bishop(to, occupied) & diagonal)
                    | (ATTACKS.rook(to, occupied) & straight);
                continue;
            }
            // The king takes last, and only a square nothing defends.
            if (attackers & self.color_occ(!side)).any() {
                result ^= 1;
            }
            break;
        }
        result != 0
    }
}
