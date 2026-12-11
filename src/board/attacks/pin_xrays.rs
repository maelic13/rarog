//! Pin-only slider vision strictly after the first blocker, through the second.

use super::{
    ATTACKS, AttackTables, BISHOP_TABLE_SIZE, Bitboard, ROOK_TABLE_SIZE, SliderEntry, Square,
    bishop_attacks_slow, rook_attacks_slow,
};

static BISHOP_RAYS: [u64; 64] = full_rays(false);
static ROOK_RAYS: [u64; 64] = full_rays(true);
static BISHOP_XRAYS: [u16; BISHOP_TABLE_SIZE] = build(&ATTACKS.bishop, &BISHOP_RAYS, false, 0, 64);
const ROOK_CHUNK_LEN: usize = ROOK_TABLE_SIZE / 5;

// Every chunk is a contiguous run of the original offsets. Separate const
// evaluations keep each run within the compiler's evaluation budget.
static ROOK_XRAYS: [[u16; ROOK_CHUNK_LEN]; 5] = [
    const { build(&ATTACKS.rook, &ROOK_RAYS, true, 0, 8) },
    const { build(&ATTACKS.rook, &ROOK_RAYS, true, 8, 24) },
    const { build(&ATTACKS.rook, &ROOK_RAYS, true, 24, 40) },
    const { build(&ATTACKS.rook, &ROOK_RAYS, true, 40, 56) },
    const { build(&ATTACKS.rook, &ROOK_RAYS, true, 56, 64) },
];

impl AttackTables {
    #[inline(always)]
    pub(crate) fn bishop_pin_xrays(&self, square: Square, occupied: Bitboard) -> Bitboard {
        let index = square.index();
        lookup(
            &BISHOP_XRAYS,
            &self.bishop[index],
            BISHOP_RAYS[index],
            occupied,
        )
    }

    #[inline(always)]
    pub(crate) fn rook_pin_xrays(&self, square: Square, occupied: Bitboard) -> Bitboard {
        let index = square.index();
        lookup(
            ROOK_XRAYS.as_flattened(),
            &self.rook[index],
            ROOK_RAYS[index],
            occupied,
        )
    }
}

#[inline(always)]
fn lookup(table: &[u16], entry: &SliderEntry, rays: u64, occupied: Bitboard) -> Bitboard {
    let slot = entry.slot(occupied);
    debug_assert!(
        slot >= entry.offset
            && slot - entry.offset < 1 << entry.mask.count_ones()
            && slot < table.len()
    );
    // SAFETY: build fills the same checked offset runs as the ordinary
    // slider table. PEXT only produces slots in the chosen square's run.
    // The parent PEXT configuration requires BMI2 for PDEP as well.
    unsafe {
        Bitboard(std::arch::x86_64::_pdep_u64(
            u64::from(*table.get_unchecked(slot)),
            rays,
        ))
    }
}

const fn attacks(square: Square, occupied: u64, rook: bool) -> u64 {
    if rook {
        rook_attacks_slow(square, occupied)
    } else {
        bishop_attacks_slow(square, occupied)
    }
}

const fn full_rays(rook: bool) -> [u64; 64] {
    let mut result = [0; 64];
    let mut square = 0u8;
    while square < 64 {
        let rays = attacks(Square(square), 0, rook);
        assert!(rays.count_ones() <= 16);
        result[square as usize] = rays;
        square += 1;
    }
    result
}

const fn pack(attacks: u64, rays: u64) -> u16 {
    let mut compact = 0;
    let mut remaining = attacks & rays;
    while remaining != 0 {
        let bit = remaining.isolate_lowest_one();
        let rank = (rays & (bit - 1)).count_ones();
        compact |= 1 << rank;
        remaining ^= bit;
    }
    compact
}

const fn build<const N: usize>(
    entries: &[SliderEntry; 64],
    rays: &[u64; 64],
    rook: bool,
    begin: u8,
    end: u8,
) -> [u16; N] {
    let mut table = [0; N];
    let start_offset = entries[begin as usize].offset;
    let mut offset = 0;
    let mut square_index = begin;
    while square_index < end {
        let index = square_index as usize;
        let entry = &entries[index];
        let square = Square(square_index);
        let relative = entry.offset - start_offset;
        assert!(relative == offset);
        let mut occupied = 0u64;
        loop {
            let first = attacks(square, occupied, rook);
            let extended = attacks(square, occupied & !first, rook);
            // A terminal square's occupancy cannot affect a farther square.
            // The occupancy key omits it, but the result mask retains it.
            table[offset] = pack(extended & !first, rays[index]);
            offset += 1;
            occupied = occupied.wrapping_sub(entry.mask) & entry.mask;
            if occupied == 0 {
                break;
            }
        }
        assert!(offset - relative == 1 << entry.mask.count_ones());
        square_index += 1;
    }
    assert!(offset == N);
    table
}

#[cfg(test)]
#[test]
fn pext_pin_xrays_match_every_full_ray_subset() {
    fn coordinate_xray(square: Square, occupied: u64, directions: [(i32, i32); 4]) -> u64 {
        let origin_rank = i32::from(square.0 / 8);
        let origin_file = i32::from(square.0 % 8);
        let mut result = 0;
        for (dr, df) in directions {
            let (mut rank, mut file) = (origin_rank + dr, origin_file + df);
            let mut first_seen = false;
            while (0..8).contains(&rank) && (0..8).contains(&file) {
                let bit = 1u64 << (rank * 8 + file);
                let blocked = occupied & bit != 0;
                if first_seen {
                    result |= bit;
                    if blocked {
                        break;
                    }
                } else {
                    first_seen = blocked;
                }
                rank += dr;
                file += df;
            }
        }
        result
    }

    let diagonal = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
    let straight = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    for index in 0..64u8 {
        let square = Square(index);
        for (rook, directions) in [(false, diagonal), (true, straight)] {
            let rays = attacks(square, 0, rook);
            let mut subset = 0u64;
            loop {
                // Include every endpoint combination and poison all unrelated
                // squares and the source to exercise the index mask.
                let occupancy = subset | !rays;
                let got = if rook {
                    ATTACKS.rook_pin_xrays(square, Bitboard(occupancy))
                } else {
                    ATTACKS.bishop_pin_xrays(square, Bitboard(occupancy))
                };
                assert_eq!(
                    got.0,
                    coordinate_xray(square, occupancy, directions),
                    "square {square}, rook {rook}, occupancy {occupancy:#018x}"
                );
                subset = subset.wrapping_sub(rays) & rays;
                if subset == 0 {
                    break;
                }
            }
        }
    }
}
