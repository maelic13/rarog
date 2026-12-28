//! Checked numeric conversions.
//!
//! Rarog is 64-bit-only (compile-guarded in `lib.rs`/`main.rs`), and its
//! quantities are domain-bounded: plies ≤ 128, depths ≤ 100, move counts
//! ≤ 256, piece counts ≤ 10, squares < 64. A bare `as` cast would be harmless
//! for each of them, but nothing would check that. Every narrowing in the
//! crate goes through one of these functions instead: the conversion is named,
//! `debug_assert!`ed (the debug suite exercises it), and the only `as` casts
//! live in this one annotated block.
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "the crate's one block of named, checked numeric casts"
)]

/// `u64 → usize` for hash/key indexing. Lossless: the crate compiles only on
/// 64-bit targets, so `usize` is exactly `u64`-wide.
#[inline(always)]
pub const fn index(x: u64) -> usize {
    x as usize
}

/// `f64 → i32` for a score average: rounded to the nearest whole unit and
/// clamped to the score range, so the cast cannot truncate.
#[inline(always)]
pub fn score_from_f64(x: f64) -> i32 {
    x.round().clamp(-32_000.0, 32_000.0) as i32
}

/// The low and high 32-bit halves of a word that holds the sum of two
/// numbers, `(high << 32) + low`: a negative low half borrowed from the high.
#[inline(always)]
pub(crate) const fn split_i64(word: i64) -> (i32, i32) {
    let low = word as i32;
    (low, ((word - low as i64) >> 32) as i32)
}

/// The index of the lowest set bit, 64 when none is set.
#[inline(always)]
pub(crate) const fn low_bit_index(bits: u64) -> u16 {
    bits.trailing_zeros() as u16
}

/// Domain-bounded narrowing to `i32` (plies, depths, counts, bit indices).
#[inline(always)]
pub(crate) fn to_i32<T: SmallInt>(x: T) -> i32 {
    x.to_i32()
}

/// Non-negative, domain-bounded `i32 → usize` (table indices).
#[inline(always)]
pub(crate) fn to_usize(x: i32) -> usize {
    debug_assert!(x >= 0, "negative value used as an index: {x}");
    x as usize
}

/// Stack size for every thread that runs a search: the engine thread and the
/// helpers. A `Searcher` is tens of kilobytes inline and debug frames are
/// unoptimised, so the platform default overflows in debug builds. libtest
/// threads get the same budget from `RUST_MIN_STACK` in `.cargo/config.toml`.
pub const THREAD_STACK_SIZE: usize = 16 * 1024 * 1024;

/// Flush stdout, dropping the error: a failed flush means the GUI closed the
/// pipe, which ends a UCI session normally and must not abort the process.
pub(crate) fn flush_stdout() {
    use std::io::Write;
    let _ = std::io::stdout().flush();
}

/// Set, for the whole process, once a write to standard output has failed:
/// the GUI has closed the pipe, so the engine quits.
static STDOUT_CLOSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// One line to standard output, for `uci_println!`. `println!` panics on a
/// closed pipe, and under `panic = "abort"` a normal GUI shutdown would end
/// the engine as a crash; a failed write is recorded instead.
pub fn write_stdout_line(line: std::fmt::Arguments<'_>) {
    use std::io::Write;
    if writeln!(std::io::stdout().lock(), "{line}").is_err() {
        STDOUT_CLOSED.store(true, std::sync::atomic::Ordering::Release);
    }
}

/// Whether a write to standard output has failed.
pub(crate) fn stdout_closed() -> bool {
    STDOUT_CLOSED.load(std::sync::atomic::Ordering::Acquire)
}

/// Domain-bounded narrowing to `u8` (squares, files, ranks).
#[inline(always)]
pub(crate) fn to_u8<T: SmallInt>(x: T) -> u8 {
    let v = x.to_i32();
    debug_assert!((0..=255).contains(&v), "value out of u8 range: {v}");
    v as u8
}

/// Integers that are small by domain. Each impl narrows through `i32` with a
/// debug-time range check; implement it only for source types that actually
/// appear in the engine.
pub trait SmallInt: Copy {
    fn to_i32(self) -> i32;
}

impl SmallInt for usize {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        debug_assert!(
            i32::try_from(self).is_ok(),
            "usize too large for i32: {self}"
        );
        self as i32
    }
}

impl SmallInt for i64 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        debug_assert!(i32::try_from(self).is_ok(), "i64 too large for i32: {self}");
        self as i32
    }
}

impl SmallInt for u64 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        debug_assert!(i32::try_from(self).is_ok(), "u64 too large for i32: {self}");
        self as i32
    }
}

impl SmallInt for u32 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        debug_assert!(i32::try_from(self).is_ok(), "u32 too large for i32: {self}");
        self as i32
    }
}

impl SmallInt for i32 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        self
    }
}

impl SmallInt for i16 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        i32::from(self)
    }
}

impl SmallInt for i8 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        i32::from(self)
    }
}

impl SmallInt for u8 {
    #[inline(always)]
    fn to_i32(self) -> i32 {
        i32::from(self)
    }
}

pub fn capitalize_first_letter(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}
