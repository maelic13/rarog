//! The output's sum written with 256-bit instructions by name, for builds whose
//! every function may use them.

use std::arch::x86_64::*;

use super::file::HIDDEN_ONE;
use super::layer::BLOCK;

/// The values in one register.
const LANES: usize = 16;

/// The output's sum over one perspective, as [`super::layer::Layer::sum_in_blocks`]
/// says.
#[inline(always)]
pub(super) fn sum_in_blocks<const W: usize>(sums: &[i16; W], weights: &[i16; W]) -> i64 {
    // SAFETY: this module is compiled only where the whole program is built
    // for AVX2, so any CPU that runs it has the instructions.
    unsafe { sum_of_blocks(sums, weights) }
}

#[inline]
#[target_feature(enable = "avx2")]
fn sum_of_blocks<const W: usize>(sums: &[i16; W], weights: &[i16; W]) -> i64 {
    sums.chunks(BLOCK)
        .zip(weights.chunks(BLOCK))
        .map(|(values, weights)| i64::from(sum_of_block(values, weights)))
        .sum()
}

#[inline]
#[target_feature(enable = "avx2")]
fn sum_of_block(values: &[i16], weights: &[i16]) -> i32 {
    const ONE: i16 = HIDDEN_ONE.cast_signed();
    let (values, values_rest) = values.as_chunks::<LANES>();
    let (weights, weights_rest) = weights.as_chunks::<LANES>();
    let (zero, one) = (_mm256_setzero_si256(), _mm256_set1_epi16(ONE));
    let mut sum = zero;
    for (values, weights) in values.iter().zip(weights) {
        let clamped = _mm256_min_epi16(_mm256_max_epi16(load(values), zero), one);
        let product = _mm256_mullo_epi16(clamped, load(weights));
        sum = _mm256_add_epi32(sum, _mm256_madd_epi16(product, clamped));
    }
    let half = _mm_add_epi32(
        _mm256_castsi256_si128(sum),
        _mm256_extracti128_si256::<1>(sum),
    );
    let quarter = _mm_add_epi32(half, _mm_shuffle_epi32::<0b01_00_11_10>(half));
    let whole = _mm_add_epi32(quarter, _mm_shuffle_epi32::<0b10_11_00_01>(quarter));
    let rest: i32 = values_rest
        .iter()
        .zip(weights_rest)
        .map(|(&value, &weight)| {
            let clamped = value.clamp(0, ONE);
            i32::from(clamped * weight) * i32::from(clamped)
        })
        .sum();
    _mm_cvtsi128_si32(whole) + rest
}

#[inline]
#[target_feature(enable = "avx2")]
fn load(from: &[i16; LANES]) -> __m256i {
    let &[a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = from;
    _mm256_setr_epi16(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p)
}
