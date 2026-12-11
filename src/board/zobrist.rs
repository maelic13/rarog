/// Zobrist hash tables.
///
/// Keys are generated with splitmix64 at compile time, matching basilisk's
/// seed for reproducibility across restarts.
use super::piece::{CastlingRights, Color, Piece};
use super::square::{File, Square};

pub(crate) struct ZobristKeys {
    /// `piece_keys[color][piece][square]`
    piece_keys: [[[u64; 64]; 6]; 2],
    /// Direct lookup indexed by mailbox piece encoding (`(color << 3) | piece`, 0..16).
    piece_keys_enc: [[u64; 64]; 16],
    /// XOR in when it is black's turn to move.
    side_key: u64,
    /// `castling_keys[rights.0 as usize]` — 16 entries
    castling_keys: [u64; 16],
    /// `ep_keys[file]` — XOR in when en passant is available on that file
    ep_keys: [u64; 8],
}

pub(super) static ZOBRIST: ZobristKeys = ZobristKeys::init();

impl ZobristKeys {
    pub(super) const fn init() -> Self {
        let mut state = 0xDEAD_BEEF_CAFE_BABE_u64;

        let mut piece_keys = [[[0u64; 64]; 6]; 2];
        let mut piece_keys_enc = [[0u64; 64]; 16];
        let mut c = 0;
        while c < 2 {
            let mut pt = 0;
            while pt < 6 {
                let enc = (c << 3) | pt;
                let mut sq = 0;
                while sq < 64 {
                    let k = sm64_next(&mut state);
                    piece_keys[c][pt][sq] = k;
                    piece_keys_enc[enc][sq] = k;
                    sq += 1;
                }
                pt += 1;
            }
            c += 1;
        }

        let side_key = sm64_next(&mut state);

        let mut castling_keys = [0u64; 16];
        let mut i = 0;
        while i < 16 {
            castling_keys[i] = sm64_next(&mut state);
            i += 1;
        }

        let mut ep_keys = [0u64; 8];
        let mut i = 0;
        while i < 8 {
            ep_keys[i] = sm64_next(&mut state);
            i += 1;
        }

        Self {
            piece_keys,
            piece_keys_enc,
            side_key,
            castling_keys,
            ep_keys,
        }
    }

    #[inline(always)]
    pub(crate) fn piece(&self, color: Color, piece: Piece, sq: Square) -> u64 {
        self.piece_keys[color as usize][piece as usize][sq.index()]
    }

    #[inline(always)]
    pub(crate) fn piece_enc(&self, enc: u8, sq: Square) -> u64 {
        self.piece_keys_enc[(enc & 15) as usize][sq.index()]
    }

    #[inline(always)]
    pub(crate) fn side(&self) -> u64 {
        self.side_key
    }

    #[inline(always)]
    pub fn castling(&self, rights: CastlingRights) -> u64 {
        self.castling_keys[rights.0 as usize]
    }

    #[inline(always)]
    pub(crate) fn ep(&self, file: File) -> u64 {
        self.ep_keys[file as usize]
    }

    /// The key change of `color`'s `piece` moving between `from` and `to`
    /// with nothing else changing: both piece-square keys and the side key.
    pub(super) const fn move_key(&self, color: Color, piece: Piece, from: u8, to: u8) -> u64 {
        let keys = &self.piece_keys[color as usize][piece as usize];
        keys[from as usize] ^ keys[to as usize] ^ self.side_key
    }
}

/// splitmix64 PRNG — same algorithm as basilisk.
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
        let keys = ZOBRIST
            .piece_keys
            .iter()
            .flatten()
            .flatten()
            .chain([&ZOBRIST.side_key])
            .chain(&ZOBRIST.castling_keys)
            .chain(&ZOBRIST.ep_keys);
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
