//! A value for each neuron of one perspective, and the loops that run over
//! them wherever the network evaluates.
//!
//! Each loop is a function of its own, never inlined, so that a build can be
//! searched for it by name and shown to use the CPU's vector instructions.
//! The adds wrap: a pass that adds before it takes away can leave 16 bits for
//! a moment, and comes back exact since no board's sum does.

use super::file::HIDDEN_ONE;

/// The most neurons whose products [`Layer::sum_in_blocks`] adds in 32 bits.
pub(super) const BLOCK: usize = 256;
/// The largest output weight, either side of zero, that it takes.
pub const MAX_BLOCK_WEIGHT: u16 = 127;

/// A clamped value times a weight fits 16 bits, and a block's sum, whatever
/// the order of its adds, 32.
const _: () = {
    let one = HIDDEN_ONE as u64;
    let product = one * MAX_BLOCK_WEIGHT as u64;
    assert!(product <= i16::MAX.unsigned_abs() as u64);
    assert!(product * one * BLOCK as u64 <= i32::MAX.unsigned_abs() as u64);
};

/// A value for each neuron.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(align(64))]
pub struct Layer<const W: usize>(pub [i16; W]);

impl<const W: usize> Default for Layer<W> {
    fn default() -> Self {
        Self([0; W])
    }
}

impl<const W: usize> Layer<W> {
    /// The sums after a man went from one square to another, from the sums
    /// `before`: `appeared` and `left` are the weights of its two inputs.
    #[inline(never)]
    pub fn after_move(&mut self, before: &Self, appeared: &Self, left: &Self) {
        for (neuron, sum) in self.0.iter_mut().enumerate() {
            *sum = before.0[neuron]
                .wrapping_add(appeared.0[neuron])
                .wrapping_sub(left.0[neuron]);
        }
    }

    /// The sums after a capture: `left` holds the weights of the man that
    /// took and of the one taken.
    #[inline(never)]
    pub fn after_capture(&mut self, before: &Self, appeared: &Self, left: [&Self; 2]) {
        let [taker, taken] = left;
        for (neuron, sum) in self.0.iter_mut().enumerate() {
            *sum = before.0[neuron]
                .wrapping_add(appeared.0[neuron])
                .wrapping_sub(taker.0[neuron])
                .wrapping_sub(taken.0[neuron]);
        }
    }

    /// The sums after castling, with the weights of the king and the rook.
    #[inline(never)]
    pub fn after_castling(&mut self, before: &Self, appeared: [&Self; 2], left: [&Self; 2]) {
        let ([king_to, rook_to], [king_from, rook_from]) = (appeared, left);
        for (neuron, sum) in self.0.iter_mut().enumerate() {
            *sum = before.0[neuron]
                .wrapping_add(king_to.0[neuron])
                .wrapping_add(rook_to.0[neuron])
                .wrapping_sub(king_from.0[neuron])
                .wrapping_sub(rook_from.0[neuron]);
        }
    }

    /// Adds one man's weights.
    #[inline(never)]
    pub fn add_man(&mut self, weights: &Self) {
        for (sum, &weight) in self.0.iter_mut().zip(&weights.0) {
            *sum = sum.wrapping_add(weight);
        }
    }

    /// The sum over the neurons of the clamped value, squared, times its
    /// weight, where no weight is larger than [`MAX_BLOCK_WEIGHT`]. The
    /// compiler finds its vector instructions in this plain form and loses
    /// them in most others.
    #[inline(never)]
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    pub fn sum_in_blocks(&self, weights: &Self) -> i64 {
        super::avx2::sum_in_blocks(&self.0, &weights.0)
    }

    /// The same sum, where the CPU may have no 256-bit instructions.
    #[inline(never)]
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2")))]
    pub fn sum_in_blocks(&self, weights: &Self) -> i64 {
        const ONE: i16 = HIDDEN_ONE.cast_signed();
        let blocks = self.0.chunks(BLOCK).zip(weights.0.chunks(BLOCK));
        let mut sum = 0;
        for (values, weights) in blocks {
            let block: i32 = values
                .iter()
                .zip(weights)
                .map(|(&value, &weight)| {
                    let clamped = value.clamp(0, ONE);
                    i32::from(clamped * weight) * i32::from(clamped)
                })
                .sum();
            sum += i64::from(block);
        }
        sum
    }

    /// Takes one man's weights away.
    #[inline(never)]
    pub fn take_man(&mut self, weights: &Self) {
        for (sum, &weight) in self.0.iter_mut().zip(&weights.0) {
            *sum = sum.wrapping_sub(weight);
        }
    }
}
