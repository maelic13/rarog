//! Optional packed writes of five or more already-filtered quiet destinations.

use super::{GenerationCursor, MOVE_LIST_CAPACITY, QUIET, Square};
use crate::board::{attacks, bitboard::Bitboard};

#[derive(Clone, Copy)]
struct RayLanes {
    mask: u64,
    squares: [u8; 16],
}

static BISHOPS: [RayLanes; 64] = ray_lanes(false);
static ROOKS: [RayLanes; 64] = ray_lanes(true);
static SHUFFLE: [u64; 256] = byte_order();

const fn ray_lanes(rook: bool) -> [RayLanes; 64] {
    let mut table = [RayLanes {
        mask: 0,
        squares: [0; 16],
    }; 64];
    let mut from = 0u8;
    while from < 64 {
        let mask = if rook {
            attacks::rook_attacks_slow(Square(from), 0)
        } else {
            attacks::bishop_attacks_slow(Square(from), 0)
        };
        let entry = &mut table[from as usize];
        entry.mask = mask;
        let mut remaining = mask;
        let mut lane = 0;
        while remaining != 0 {
            entry.squares[lane] = remaining.trailing_zeros().to_le_bytes()[0];
            remaining &= remaining - 1;
            lane += 1;
        }
        from += 1;
    }
    table
}

const fn byte_order() -> [u64; 256] {
    let mut table = [0; 256];
    let mut mask = 0;
    while mask < table.len() {
        let mut bits = mask;
        let mut lane = 0;
        while bits != 0 {
            table[mask] |= (bits.trailing_zeros() as u64) << (lane * 8);
            bits &= bits - 1;
            lane += 1;
        }
        mask += 1;
    }
    table
}

impl GenerationCursor<'_> {
    #[inline(always)]
    pub(in crate::board) fn try_dense_slider<const ROOK: bool, const HAS_CAPTURES: bool>(
        &mut self,
        from: Square,
        targets: Bitboard,
        their_occ: Bitboard,
    ) -> bool {
        use core::arch::x86_64::{
            __m128i, _mm_loadu_si128, _mm_or_si128, _mm_set1_epi16, _mm_setzero_si128,
            _mm_shuffle_epi8, _mm_slli_epi16, _mm_storeu_si128, _mm_unpackhi_epi8,
            _mm_unpacklo_epi8, _pext_u64,
        };

        let count = targets.count() as usize;
        if !(5..=14).contains(&count) || (HAS_CAPTURES && (targets & their_occ).any()) {
            return false;
        }
        let width = if count > 8 { 16 } else { 8 };
        if self.written > MOVE_LIST_CAPACITY - width {
            return false;
        }
        let entries = if ROOK { &ROOKS } else { &BISHOPS };
        let entry = &entries[from.index()];
        debug_assert_eq!(targets.0 & !entry.mask, 0);
        // SAFETY: this module needs BMI2 via rarog_pext and SSSE3. Each
        // table source and shuffle input is 16 bytes. The guard reserves a
        // contiguous 8 or 16 slots at the cursor end. Move is transparent
        // over u16. Only the exact packed prefix is published by finish.
        unsafe {
            let [low, high, ..] = _pext_u64(targets.0, entry.mask).to_le_bytes();
            let lower = u128::from(SHUFFLE[usize::from(low)]);
            let upper = u128::from(SHUFFLE[usize::from(high)] | 0x0808_0808_0808_0808);
            let order = (lower | (upper << (low.count_ones() * 8))).to_le_bytes();
            let source = _mm_loadu_si128(entry.squares.as_ptr().cast::<__m128i>());
            let shuffle = _mm_loadu_si128(order.as_ptr().cast::<__m128i>());
            let to = _mm_shuffle_epi8(source, shuffle);
            let zero = _mm_setzero_si128();
            let from_and_flags = u16::from(from.0) | (QUIET << 12);
            let base = _mm_set1_epi16(from_and_flags.cast_signed());
            let start = self
                .list
                .items
                .as_mut_ptr()
                .add(self.written)
                .cast::<__m128i>();
            let first = _mm_slli_epi16::<6>(_mm_unpacklo_epi8(to, zero));
            _mm_storeu_si128(start, _mm_or_si128(base, first));
            if count > 8 {
                let second = _mm_slli_epi16::<6>(_mm_unpackhi_epi8(to, zero));
                _mm_storeu_si128(start.add(1), _mm_or_si128(base, second));
            }
        }
        self.written += count;
        true
    }
}

#[cfg(test)]
#[test]
fn dense_slider_cursor_matches_native_order_and_tail() {
    use super::{CAPTURE, Move, MoveList};

    fn check<const ROOK: bool>(from: Square, targets: Bitboard, captures: Bitboard, used: usize) {
        let sentinel = Move(0xace0);
        let mut list = MoveList::new();
        let mut cursor = list.generation_cursor();
        for _ in 0..used {
            cursor.push_generated(sentinel);
        }
        let count = targets.count() as usize;
        let expected = (5..=14).contains(&count)
            && captures.is_empty()
            && used <= MOVE_LIST_CAPACITY - if count > 8 { 16 } else { 8 };
        let packed = cursor.try_dense_slider::<ROOK, true>(from, targets, captures);
        assert_eq!(packed, expected);
        assert_eq!(cursor.written, if packed { used + count } else { used });
        if !packed {
            for to in targets {
                let flag = if captures.contains(to) {
                    CAPTURE
                } else {
                    QUIET
                };
                cursor.push_generated(Move::new(from, to, flag));
            }
        }
        if used + count < MOVE_LIST_CAPACITY {
            cursor.push_generated(sentinel);
        }
        cursor.finish();
        let moves = list.as_slice();
        assert!(moves[..used].iter().all(|&mv| mv == sentinel));
        let reference = targets.map(|to| {
            let flag = if captures.contains(to) {
                CAPTURE
            } else {
                QUIET
            };
            Move::new(from, to, flag)
        });
        assert!(moves[used..used + count].iter().copied().eq(reference));
        if used + count < MOVE_LIST_CAPACITY {
            assert_eq!(moves.last(), Some(&sentinel));
        }
    }

    fn all_subsets<const ROOK: bool>(from: Square, mask: u64) {
        let mut remaining = 0u64;
        loop {
            check::<ROOK>(from, Bitboard(remaining), Bitboard::EMPTY, 0);
            remaining = remaining.wrapping_sub(mask) & mask;
            if remaining == 0 {
                break;
            }
        }
    }

    let rook = Square::A1;
    let rook_mask = attacks::rook_attacks_slow(rook, 0);
    let bishop = Square::D4;
    let bishop_mask = attacks::bishop_attacks_slow(bishop, 0);
    all_subsets::<true>(rook, rook_mask);
    all_subsets::<false>(bishop, bishop_mask);
    for (used, expected_count) in [(240, 14), (241, 14), (248, 5), (249, 5)] {
        let mut targets = Bitboard::EMPTY;
        for to in Bitboard(rook_mask).take(expected_count) {
            targets |= Bitboard::from(to);
        }
        check::<true>(rook, targets, Bitboard::EMPTY, used);
        check::<true>(rook, targets, Bitboard::from(targets.lsb()), used);
    }
}
