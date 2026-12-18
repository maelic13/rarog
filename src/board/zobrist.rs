//! The position keys' random numbers.
//!
//! They come from splitmix64 at compile time, so a position has the same key
//! in every build. The tables are laid out for make: a man's keys by its
//! code, with the codes that name no man all zero, and the en-passant keys by
//! square, "none" zero too, so a key is folded in without asking whether
//! there was anything to fold.
use super::piece::{CastlingRights, Color, Piece};
use super::square::Square;

/// The en-passant square of a position without one.
pub(super) const NO_EP: u8 = 64;

pub(crate) struct ZobristKeys {
    /// By a man's code, then square.
    pub(super) men: [[u64; 64]; 16],
    /// Folded in when Black is to move.
    side: u64,
    /// By the four rights' bits.
    castling: [u64; 16],
    /// By the en-passant square, [`NO_EP`]'s entry zero. Sized so that a
    /// masked index needs no bounds check.
    ep: [u64; 128],
}

pub(super) static ZOBRIST: ZobristKeys = ZobristKeys::init();

impl ZobristKeys {
    pub(super) const fn init() -> Self {
        let mut state = 0xDEAD_BEEF_CAFE_BABE_u64;
        let mut keys = Self {
            men: [[0; 64]; 16],
            side: 0,
            castling: [0; 16],
            ep: [0; 128],
        };
        let mut color = 0;
        while color < 2 {
            let mut piece = 0;
            while piece < 6 {
                let mut sq = 0;
                while sq < 64 {
                    keys.men[color * 8 + piece + 1][sq] = sm64_next(&mut state);
                    sq += 1;
                }
                piece += 1;
            }
            color += 1;
        }
        keys.side = sm64_next(&mut state);
        let mut i = 0;
        while i < 16 {
            keys.castling[i] = sm64_next(&mut state);
            i += 1;
        }
        // One key a file, on both ranks a pawn can be taken on in passing.
        let mut file = 0;
        while file < 8 {
            let key = sm64_next(&mut state);
            keys.ep[16 + file] = key;
            keys.ep[40 + file] = key;
            file += 1;
        }
        keys
    }

    #[inline(always)]
    pub(crate) fn piece(&self, color: Color, piece: Piece, sq: Square) -> u64 {
        self.men[(piece.code(color) & 15) as usize][sq.index()]
    }

    #[inline(always)]
    pub(crate) fn side(&self) -> u64 {
        self.side
    }

    #[inline(always)]
    pub(super) fn castling(&self, rights: CastlingRights) -> u64 {
        self.castling[(rights.0 & 15) as usize]
    }

    /// The key of the en-passant square `ep`, zero for [`NO_EP`].
    #[inline(always)]
    pub(super) fn ep(&self, ep: u8) -> u64 {
        self.ep[(ep & 127) as usize]
    }

    /// The key change of `color`'s `piece` moving between `from` and `to`
    /// with nothing else changing: both piece-square keys and the side key.
    pub(super) const fn move_key(&self, color: Color, piece: Piece, from: u8, to: u8) -> u64 {
        let keys = &self.men[piece.code(color) as usize];
        keys[from as usize] ^ keys[to as usize] ^ self.side
    }
}

/// splitmix64 PRNG — Vigna's splitmix64.
#[inline(always)]
const fn sm64_next(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::ZOBRIST;

    /// Every hash is an XOR of these keys, so the hashes can only reach the
    /// subspace the keys span. A narrower generator (32 random bits widened
    /// to 64 spans 32) makes unrelated positions share a key and the table
    /// return false hits. Full rank also gives the table index and the tag,
    /// which are bit slices of the hash, their full ranges.
    #[test]
    fn the_hash_keys_span_all_64_bits() {
        let men = ZOBRIST.men.iter().flatten().filter(|&&key| key != 0);
        let keys = men
            .chain([&ZOBRIST.side])
            .chain(&ZOBRIST.castling)
            .chain(&ZOBRIST.ep[16..24]);
        let mut basis = [0u64; 64];
        let mut rank = 0;
        let mut count = 0;
        for &key in keys {
            count += 1;
            let mut v = key;
            for bit in (0..64).rev() {
                if (v >> bit) & 1 == 0 {
                    continue;
                }
                if basis[bit] == 0 {
                    basis[bit] = v;
                    rank += 1;
                    break;
                }
                v ^= basis[bit];
            }
        }
        assert_eq!(count, 2 * 6 * 64 + 1 + 16 + 8);
        assert_eq!(rank, 64);
    }
}
