//! Board geometry: the squares between and through two squares and the king
//! distance, as tables built at compile time.

use super::{Bitboard, Square};

/// Bitboard of squares strictly between `a` and `b` on a rank, file, or diagonal.
/// Returns `EMPTY` if they are not aligned.
pub(crate) fn between(a: Square, b: Square) -> Bitboard {
    // Use precomputed table
    BETWEEN[a.index()][b.index()]
}

/// Full ray through both `a` and `b` (including both endpoints).
pub(crate) fn ray_through(a: Square, b: Square) -> Bitboard {
    LINE[a.index()][b.index()]
}

/// Returns true if `from`, `to`, and `king` are all on the same rank/file/diagonal.
#[inline]
pub(crate) fn on_same_ray(from: Square, to: Square, king: Square) -> bool {
    (ray_through(from, to) & Bitboard::from(king)).any()
}

static BETWEEN: [[Bitboard; 64]; 64] = init_between();
static LINE: [[Bitboard; 64]; 64] = init_line();

const fn abs_i8(v: i8) -> i8 {
    if v < 0 { -v } else { v }
}

const fn signum_i8(v: i8) -> i8 {
    if v > 0 {
        1
    } else if v < 0 {
        -1
    } else {
        0
    }
}

const fn aligned(ar: i8, af: i8, br: i8, bf: i8) -> bool {
    ar == br || af == bf || abs_i8(br - ar) == abs_i8(bf - af)
}

// Const-evaluated init — helpers are non-const; any out-of-range would fail
// the compile-time evaluation itself, so plain casts are sound here.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a const-evaluated table: every value is in range, and one out of range fails the build"
)]
const fn init_between() -> [[Bitboard; 64]; 64] {
    let mut table = [[Bitboard::EMPTY; 64]; 64];
    let mut a = 0usize;
    while a < 64 {
        let mut b = 0usize;
        while b < 64 {
            if a != b {
                let ar = (a / 8) as i8;
                let af = (a % 8) as i8;
                let br = (b / 8) as i8;
                let bf = (b % 8) as i8;

                if aligned(ar, af, br, bf) {
                    let sr = signum_i8(br - ar);
                    let sf = signum_i8(bf - af);
                    let mut r = ar + sr;
                    let mut f = af + sf;
                    let mut bits = 0u64;
                    while r != br || f != bf {
                        bits |= 1u64 << ((r as u8) * 8 + f as u8);
                        r += sr;
                        f += sf;
                    }
                    table[a][b] = Bitboard(bits);
                }
            }
            b += 1;
        }
        a += 1;
    }
    table
}

// Const-evaluated init — helpers are non-const; any out-of-range would fail
// the compile-time evaluation itself, so plain casts are sound here.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a const-evaluated table: every value is in range, and one out of range fails the build"
)]
const fn init_line() -> [[Bitboard; 64]; 64] {
    let mut table = [[Bitboard::EMPTY; 64]; 64];
    let mut a = 0usize;
    while a < 64 {
        let mut b = 0usize;
        while b < 64 {
            if a != b {
                let ar = (a / 8) as i8;
                let af = (a % 8) as i8;
                let br = (b / 8) as i8;
                let bf = (b % 8) as i8;

                if aligned(ar, af, br, bf) {
                    let sr = signum_i8(br - ar);
                    let sf = signum_i8(bf - af);
                    let mut bits = (1u64 << a) | (1u64 << b);

                    let mut r = ar + sr;
                    let mut f = af + sf;
                    while r >= 0 && r < 8 && f >= 0 && f < 8 {
                        bits |= 1u64 << ((r as u8) * 8 + f as u8);
                        r += sr;
                        f += sf;
                    }

                    let mut r = ar - sr;
                    let mut f = af - sf;
                    while r >= 0 && r < 8 && f >= 0 && f < 8 {
                        bits |= 1u64 << ((r as u8) * 8 + f as u8);
                        r -= sr;
                        f -= sf;
                    }

                    table[a][b] = Bitboard(bits);
                }
            }
            b += 1;
        }
        a += 1;
    }
    table
}

/// Chebyshev (king) distance between two squares.
pub(crate) const KING_DISTANCE: [[u8; 64]; 64] = init_distance();

// Const-evaluated init: the `infra` helpers are not `const fn`, each
// difference is larger-minus-smaller in 0..=7, and any out-of-range would
// surface at compile time.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "a const-evaluated table: every value is in range, and one out of range fails the build"
)]
const fn init_distance() -> [[u8; 64]; 64] {
    let mut table = [[0u8; 64]; 64];
    let mut a = 0usize;
    while a < 64 {
        let af = (a & 7) as i32;
        let ar = (a >> 3) as i32;
        let mut b = 0usize;
        while b < 64 {
            let bf = (b & 7) as i32;
            let br = (b >> 3) as i32;
            let df = if af > bf { af - bf } else { bf - af };
            let dr = if ar > br { ar - br } else { br - ar };
            table[a][b] = if df > dr { df as u8 } else { dr as u8 };
            b += 1;
        }
        a += 1;
    }
    table
}
