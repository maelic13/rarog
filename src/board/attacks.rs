//! Attack tables and empty-board slider rays.
//!
//! All tables are const-evaluated and 64-byte aligned. Slider lookups store a
//! direct pointer into the flat attack table so PEXT/magic indexing needs no
//! base-offset addition on the hot path.

use crate::infra;

use super::bitboard::Bitboard;
use super::piece::Color;
use super::square::Square;

/// Slider table entries: one per relevant blocker subset of every square, the
/// same count in the PEXT and magic layouts.
const BISHOP_TABLE_SIZE: usize = 5_248;
const ROOK_TABLE_SIZE: usize = 102_400;

#[repr(align(64))]
struct Aligned<T>(T);

/// Read-only pointer into a static attack table.
#[derive(Copy, Clone)]
struct TablePtr(*const Bitboard);

// SAFETY: Every `TablePtr` points into the immutable static `BISHOP_TABLE` or
// `ROOK_TABLE`, which live for `'static` and are never mutated.
unsafe impl Sync for TablePtr {}

#[derive(Copy, Clone)]
#[repr(C)]
struct SliderEntry {
    mask: u64,
    ptr: TablePtr,
    #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
    magic: u64,
    #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
    shift: u32,
}

impl SliderEntry {
    #[inline(always)]
    fn lookup(&self, occ: Bitboard) -> Bitboard {
        #[cfg(all(rarog_pext, target_arch = "x86_64"))]
        let idx = pext_index(occ.0, self.mask);

        #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
        let idx = infra::index(((occ.0 & self.mask).wrapping_mul(self.magic)) >> self.shift);

        debug_assert!(
            idx < (1_usize << self.mask.count_ones()),
            "slider index {idx} outside 2^{}",
            self.mask.count_ones()
        );
        // SAFETY: `self.ptr` points to the start of this square's `2^popcount(mask)`
        // slice inside the static `BISHOP_TABLE` or `ROOK_TABLE`, and `idx` is
        // strictly below `2^popcount(mask)` (PEXT yields a subset rank; magic
        // shifts right by `64 - popcount(mask)`).
        // KEEP-UNSAFE: direct pointer indexing avoids both a bounds check and
        // an extra base-address + offset addition on the hottest load in the engine.
        unsafe { *self.ptr.0.add(idx) }
    }
}

struct SliderData<const N: usize> {
    table: [Bitboard; N],
    meta: [(u64, usize); 64],
}

static BISHOP_DATA: Aligned<SliderData<BISHOP_TABLE_SIZE>> =
    Aligned(build_slider_table::<BISHOP_TABLE_SIZE>(false));
static ROOK_DATA: Aligned<SliderData<ROOK_TABLE_SIZE>> =
    Aligned(build_slider_table::<ROOK_TABLE_SIZE>(true));

static BISHOP_ENTRIES: Aligned<[SliderEntry; 64]> = Aligned(build_entries(
    &BISHOP_DATA.0.table,
    &BISHOP_DATA.0.meta,
    false,
));
static ROOK_ENTRIES: Aligned<[SliderEntry; 64]> =
    Aligned(build_entries(&ROOK_DATA.0.table, &ROOK_DATA.0.meta, true));

/// Empty-board slider rays: 1 load, zero PEXT lookups for pin/legality/SEE guards.
static BISHOP_RAYS: Aligned<[Bitboard; 64]> = Aligned(build_rays(false));
static ROOK_RAYS: Aligned<[Bitboard; 64]> = Aligned(build_rays(true));
static QUEEN_RAYS: Aligned<[Bitboard; 64]> = Aligned(build_queen_rays());

/// All non-slider attack tables, 64-byte aligned.
#[repr(align(64))]
pub struct AttackTables {
    pub(crate) pawn_attacks: [[Bitboard; 64]; 2],
    knight_attacks: [Bitboard; 64],
    pub(crate) king_attacks: [Bitboard; 64],
}

pub static ATTACKS: AttackTables = AttackTables::build();

impl AttackTables {
    #[inline(always)]
    pub(crate) fn pawn(&self, color: Color, sq: Square) -> Bitboard {
        self.pawn_attacks[color as usize][sq.index()]
    }

    #[inline(always)]
    pub(crate) fn knight(&self, sq: Square) -> Bitboard {
        self.knight_attacks[sq.index()]
    }

    #[inline(always)]
    pub(crate) fn king(&self, sq: Square) -> Bitboard {
        self.king_attacks[sq.index()]
    }

    #[inline(always)]
    pub fn bishop(&self, sq: Square, occ: Bitboard) -> Bitboard {
        BISHOP_ENTRIES.0[sq.index()].lookup(occ)
    }

    #[inline(always)]
    pub fn rook(&self, sq: Square, occ: Bitboard) -> Bitboard {
        ROOK_ENTRIES.0[sq.index()].lookup(occ)
    }

    #[inline(always)]
    pub(crate) fn queen(&self, sq: Square, occ: Bitboard) -> Bitboard {
        self.bishop(sq, occ) | self.rook(sq, occ)
    }

    #[inline(always)]
    pub(crate) fn bishop_rays(&self, sq: Square) -> Bitboard {
        BISHOP_RAYS.0[sq.index()]
    }

    #[inline(always)]
    pub(crate) fn rook_rays(&self, sq: Square) -> Bitboard {
        ROOK_RAYS.0[sq.index()]
    }

    #[inline(always)]
    pub(crate) fn queen_rays(&self, sq: Square) -> Bitboard {
        QUEEN_RAYS.0[sq.index()]
    }

    const fn build() -> Self {
        let mut pawn_attacks = [[Bitboard::EMPTY; 64]; 2];
        let mut knight_attacks = [Bitboard::EMPTY; 64];
        let mut king_attacks = [Bitboard::EMPTY; 64];
        let mut idx = 0usize;
        while idx < 64 {
            let bb = Bitboard(1u64 << idx);
            pawn_attacks[Color::White as usize][idx] = pawn_attacks_of(Color::White, bb);
            pawn_attacks[Color::Black as usize][idx] = pawn_attacks_of(Color::Black, bb);
            knight_attacks[idx] = knight_attacks_of(bb);
            king_attacks[idx] = king_attacks_of(bb);
            idx += 1;
        }
        Self {
            pawn_attacks,
            knight_attacks,
            king_attacks,
        }
    }
}

const fn build_rays(is_rook: bool) -> [Bitboard; 64] {
    let mut rays = [Bitboard::EMPTY; 64];
    let mut sq = 0u8;
    while sq < 64 {
        rays[sq as usize] = Bitboard(if is_rook {
            rook_attacks_slow(Square(sq), 0)
        } else {
            bishop_attacks_slow(Square(sq), 0)
        });
        sq += 1;
    }
    rays
}

const fn build_queen_rays() -> [Bitboard; 64] {
    let mut rays = [Bitboard::EMPTY; 64];
    let mut sq = 0u8;
    while sq < 64 {
        rays[sq as usize] =
            Bitboard(rook_attacks_slow(Square(sq), 0) | bishop_attacks_slow(Square(sq), 0));
        sq += 1;
    }
    rays
}

const fn build_slider_table<const N: usize>(is_rook: bool) -> SliderData<N> {
    let mut table = [Bitboard::EMPTY; N];
    let mut meta = [(0u64, 0usize); 64];
    let mut offset = 0usize;
    let mut sq = 0u8;
    while sq < 64 {
        let square = Square(sq);
        let mask = if is_rook {
            rook_mask(square)
        } else {
            bishop_mask(square)
        };
        #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
        let magic = if is_rook {
            ROOK_MAGICS[sq as usize]
        } else {
            BISHOP_MAGICS[sq as usize]
        };
        #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
        let shift = 64 - mask.count_ones();

        let mut occ = 0u64;
        let mut rank = 0usize;
        loop {
            let attacks = if is_rook {
                rook_attacks_slow(square, occ)
            } else {
                bishop_attacks_slow(square, occ)
            };
            #[cfg(all(rarog_pext, target_arch = "x86_64"))]
            let slot = offset + rank;
            #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
            let slot = offset + infra::index(occ.wrapping_mul(magic) >> shift);
            assert!(
                table[slot].is_empty() || table[slot].0 == attacks,
                "a baked magic sends two attack sets to one slot"
            );
            table[slot] = Bitboard(attacks);
            rank += 1;
            occ = occ.wrapping_sub(mask) & mask;
            if occ == 0 {
                break;
            }
        }
        assert!(rank == 1 << mask.count_ones());
        meta[sq as usize] = (mask, offset);
        offset += 1 << mask.count_ones();
        sq += 1;
    }
    assert!(offset == N);
    SliderData { table, meta }
}

const fn build_entries(
    table: &'static [Bitboard],
    meta: &[(u64, usize); 64],
    is_rook: bool,
) -> [SliderEntry; 64] {
    let _ = is_rook;
    let mut entries = [SliderEntry {
        mask: 0,
        ptr: TablePtr(core::ptr::null()),
        #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
        magic: 0,
        #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
        shift: 0,
    }; 64];
    let mut sq = 0usize;
    while sq < 64 {
        let (mask, offset) = meta[sq];
        // SAFETY: `offset < table.len()` is asserted in `build_slider_table`.
        let ptr = TablePtr(unsafe { table.as_ptr().add(offset) });
        #[cfg(all(rarog_pext, target_arch = "x86_64"))]
        {
            entries[sq] = SliderEntry { mask, ptr };
        }
        #[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
        {
            let magic = if is_rook {
                ROOK_MAGICS[sq]
            } else {
                BISHOP_MAGICS[sq]
            };
            entries[sq] = SliderEntry {
                mask,
                ptr,
                magic,
                shift: 64 - mask.count_ones(),
            };
        }
        sq += 1;
    }
    entries
}

/// The squares attacked by pawns of `color` standing on `pawns`.
#[inline(always)]
pub(crate) const fn pawn_attacks_of(color: Color, pawns: Bitboard) -> Bitboard {
    match color {
        Color::White => Bitboard(pawns.north_east().0 | pawns.north_west().0),
        Color::Black => Bitboard(pawns.south_east().0 | pawns.south_west().0),
    }
}

/// The squares attacked by knights standing on `knights`.
#[inline(always)]
pub(crate) const fn knight_attacks_of(knights: Bitboard) -> Bitboard {
    let h1 = Bitboard(knights.east().0 | knights.west().0);
    let h2 = Bitboard(knights.east().east().0 | knights.west().west().0);
    Bitboard(h1.north().north().0 | h1.south().south().0 | h2.north().0 | h2.south().0)
}

/// The squares a king on `king` attacks.
pub(super) const fn king_attacks_of(king: Bitboard) -> Bitboard {
    Bitboard(
        king.north().0
            | king.south().0
            | king.east().0
            | king.west().0
            | king.north_east().0
            | king.north_west().0
            | king.south_east().0
            | king.south_west().0,
    )
}

// -----------------------------------------------------------------------
// Slow (reference) attack generators — used only to build the tables
// -----------------------------------------------------------------------

const fn rook_mask(sq: Square) -> u64 {
    let r = sq.0 / 8;
    let f = sq.0 % 8;
    let mut mask = 0u64;
    let mut i = r + 1;
    while i < 7 {
        mask |= 1u64 << (i * 8 + f);
        i += 1;
    }
    let mut i = 1;
    while i < r {
        mask |= 1u64 << (i * 8 + f);
        i += 1;
    }
    let mut i = f + 1;
    while i < 7 {
        mask |= 1u64 << (r * 8 + i);
        i += 1;
    }
    let mut i = 1;
    while i < f {
        mask |= 1u64 << (r * 8 + i);
        i += 1;
    }
    mask
}

const fn bishop_mask(sq: Square) -> u64 {
    let r = (sq.0 / 8) as i32;
    let f = (sq.0 % 8) as i32;
    let mut mask = 0u64;
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r + i, f + i);
        if nr >= 7 || nf >= 7 {
            break;
        }
        mask |= 1u64 << (nr * 8 + nf);
        i += 1;
    }
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r + i, f - i);
        if nr >= 7 || nf <= 0 {
            break;
        }
        mask |= 1u64 << (nr * 8 + nf);
        i += 1;
    }
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r - i, f + i);
        if nr <= 0 || nf >= 7 {
            break;
        }
        mask |= 1u64 << (nr * 8 + nf);
        i += 1;
    }
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r - i, f - i);
        if nr <= 0 || nf <= 0 {
            break;
        }
        mask |= 1u64 << (nr * 8 + nf);
        i += 1;
    }
    mask
}

pub(super) const fn rook_attacks_slow(sq: Square, occ: u64) -> u64 {
    let r = sq.0 / 8;
    let f = sq.0 % 8;
    let mut att = 0u64;
    let mut i = r + 1;
    while i < 8 {
        att |= 1u64 << (i * 8 + f);
        if (occ >> (i * 8 + f)) & 1 != 0 {
            break;
        }
        i += 1;
    }
    let mut i = r;
    while i > 0 {
        i -= 1;
        att |= 1u64 << (i * 8 + f);
        if (occ >> (i * 8 + f)) & 1 != 0 {
            break;
        }
    }
    let mut i = f + 1;
    while i < 8 {
        att |= 1u64 << (r * 8 + i);
        if (occ >> (r * 8 + i)) & 1 != 0 {
            break;
        }
        i += 1;
    }
    let mut i = f;
    while i > 0 {
        i -= 1;
        att |= 1u64 << (r * 8 + i);
        if (occ >> (r * 8 + i)) & 1 != 0 {
            break;
        }
    }
    att
}

pub(super) const fn bishop_attacks_slow(sq: Square, occ: u64) -> u64 {
    let r = (sq.0 / 8) as i32;
    let f = (sq.0 % 8) as i32;
    let mut att = 0u64;
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r + i, f + i);
        if nr >= 8 || nf >= 8 {
            break;
        }
        att |= 1u64 << (nr * 8 + nf);
        if (occ >> (nr * 8 + nf)) & 1 != 0 {
            break;
        }
        i += 1;
    }
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r + i, f - i);
        if nr >= 8 || nf < 0 {
            break;
        }
        att |= 1u64 << (nr * 8 + nf);
        if (occ >> (nr * 8 + nf)) & 1 != 0 {
            break;
        }
        i += 1;
    }
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r - i, f + i);
        if nr < 0 || nf >= 8 {
            break;
        }
        att |= 1u64 << (nr * 8 + nf);
        if (occ >> (nr * 8 + nf)) & 1 != 0 {
            break;
        }
        i += 1;
    }
    let mut i = 1;
    while i < 8 {
        let (nr, nf) = (r - i, f - i);
        if nr < 0 || nf < 0 {
            break;
        }
        att |= 1u64 << (nr * 8 + nf);
        if (occ >> (nr * 8 + nf)) & 1 != 0 {
            break;
        }
        i += 1;
    }
    att
}

#[cfg(all(rarog_pext, target_arch = "x86_64", not(target_feature = "bmi2")))]
compile_error!("`--cfg rarog_pext` needs `-C target-feature=+bmi2`");

#[cfg(all(rarog_pext, target_arch = "x86_64"))]
#[inline(always)]
fn pext_index(occ: u64, mask: u64) -> usize {
    // SAFETY: `_pext_u64` needs BMI2. This path compiles only under
    // `--cfg rarog_pext`, which refuses to build without
    // `-C target-feature=+bmi2`.
    infra::index(unsafe { std::arch::x86_64::_pext_u64(occ, mask) })
}

#[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
const BISHOP_MAGICS: [u64; 64] = [
    0x00500202205C0100,
    0x2002921404008000,
    0x2C08008434820000,
    0x0008208B20000000,
    0x4502021080800000,
    0x0008280808020180,
    0x0491009010081400,
    0x42C2010401010810,
    0x2000206091020085,
    0x4000200101020886,
    0x8A00040408920000,
    0x0000382080200512,
    0x2006045040008800,
    0x00002088044020D0,
    0x0800008088201041,
    0x2A0801A40904100C,
    0xC025404204080600,
    0x8850C120890A0081,
    0x340A0010022A0820,
    0x9008000424210013,
    0x800410220202029E,
    0x4006000108210411,
    0x0050501208044421,
    0x2008801A00940100,
    0x8602315120743000,
    0x00192001C4480210,
    0x0082120120408400,
    0x1020080023004028,
    0x0201010000104001,
    0x1040410008900800,
    0x0201012004042900,
    0x020880220D040202,
    0x0010843108045000,
    0xA00841040E082800,
    0x000C020120020400,
    0x8A92008020020200,
    0x4020008400050410,
    0x04101001A004C400,
    0xC044040400008090,
    0x110C206200008482,
    0x5001415010004084,
    0x240238090C012800,
    0x0000220030022200,
    0x800000A018020100,
    0x0003C0010A080300,
    0x2010121002480100,
    0x0102088904101100,
    0x8002520202011C20,
    0x0014420821080000,
    0x0010904802100011,
    0x0030004200D00040,
    0x500006002A080048,
    0x0104001202020280,
    0x8200202082808101,
    0x1910108200C40010,
    0x0004812401020018,
    0x0223040105080300,
    0x1010012901103008,
    0x8242000021280800,
    0x1000000000208800,
    0x8006000012020200,
    0x1010081004082820,
    0x1001C02441020600,
    0x0C08101888830202,
];

#[cfg(not(all(rarog_pext, target_arch = "x86_64")))]
const ROOK_MAGICS: [u64; 64] = [
    0x0080001820804000,
    0x0040004020001004,
    0x0200208042001008,
    0x0100081000050021,
    0x0200042010020008,
    0x120002002C181045,
    0x0400280120921004,
    0x00800D0003402080,
    0x0020801080204002,
    0x1001002040011081,
    0x8213004020001304,
    0x0082000A00421022,
    0xC145000500080010,
    0x0E96001084020008,
    0x0001010001040200,
    0x2060802840800900,
    0x0C2081800020400C,
    0x3000404000201000,
    0x8002020020804012,
    0x0410018008001080,
    0x0288808008000401,
    0x0001010004000802,
    0x0086040010018802,
    0x0A00020000A40AC5,
    0x0080004440002000,
    0x8800200040005008,
    0x21A0080040401000,
    0x0000090100100020,
    0x0000080100110004,
    0x0001000300080400,
    0x2080500400186B22,
    0x1020304200008401,
    0x0200400024800089,
    0x4020402002401009,
    0x0000802004801004,
    0x0030008008080100,
    0x1002002012000904,
    0x0090800400800200,
    0x0014021004000108,
    0x8000244882000104,
    0x0002824000228000,
    0x0100201000404001,
    0x0181004020010010,
    0x0060100061030008,
    0x0000080011010004,
    0x1080020004008080,
    0x1000010208040010,
    0x2040041142860021,
    0x0880004000200040,
    0x140300E8820C4600,
    0x1081007E40200100,
    0x0100801000080080,
    0x1408008008040080,
    0x2240040080020080,
    0x2800880142100400,
    0x160210508D040200,
    0x8000120484204102,
    0xD422030082281042,
    0x0005108009204202,
    0x2008081000042101,
    0x0002000850218402,
    0x0011000802040001,
    0x2108009058020104,
    0x0001010406482282,
];
