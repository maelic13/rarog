//! The transposition table: one table for the engine and all its threads.
//!
//! Threads probe and write it without a lock. Every field is a relaxed atomic,
//! so concurrent access is free of data races in Rust's memory model while
//! compiling to the plain loads and stores the donor's `RelaxedAtomic`
//! fields give. A reader may still copy an entry while another thread writes
//! it and so see fields of two different writes; the search tolerates such a
//! copy, as it tolerates a key collision, and synchronising would cost more
//! thinking time than the rare bad entry costs.
//!
//! [`TTData`] is a local copy of an entry; [`TTWriter`] writes to the table.

use std::collections::TryReserveError;
use std::mem::size_of;
use std::sync::atomic::{AtomicI16, AtomicU8, AtomicU16, AtomicU64, Ordering};

use super::params::P;
use super::types::{Bound, DEPTH_NONE, Depth, VALUE_INFINITE, VALUE_NONE, Value, is_decisive};
use crate::board::Move;

// An entry's packed byte: generation in bits 0-4, bound in bits 5-6, the PV
// flag in bit 7.
const GENERATION_BITS: u8 = 5;
const GENERATION_MASK: u8 = (1 << GENERATION_BITS) - 1;
const BOUND_SHIFT: u8 = GENERATION_BITS;
const BOUND_MASK: u8 = 0b11 << BOUND_SHIFT;
const PV_SHIFT: u8 = BOUND_SHIFT + 2;
const PV_MASK: u8 = 1 << PV_SHIFT;

pub const CLUSTER_SIZE: usize = 3;
const KEY_BITS: usize = 21;
const KEY_MASK: u64 = (1 << KEY_BITS) - 1;

/// C++'s conversion of an `int` to the entry's narrower fields: the value
/// modulo the field's width. The search stores only values that fit.
#[inline(always)]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "C++'s int-to-uint8 conversion, exact for every depth stored"
)]
const fn to_u8(value: i32) -> u8 {
    value as u8
}

#[inline(always)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "C++'s int-to-int16 conversion, exact for every value stored"
)]
const fn to_i16(value: i32) -> i16 {
    value as i16
}

/// The high half of `a * b`: an index below `b` spread evenly over all keys.
#[inline(always)]
#[expect(
    clippy::cast_possible_truncation,
    reason = "the product's high half is below `b`, a usize"
)]
pub fn mul_hi64(a: u64, b: usize) -> usize {
    ((u128::from(a) * b as u128) >> 64) as usize
}

/// A copy of an entry's data, possibly of a colliding position and possibly
/// self-inconsistent under a concurrent write.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TTData {
    pub mv: Move,
    pub value: Value,
    pub eval: Value,
    pub depth: Depth,
    pub bound: Bound,
    pub is_pv: bool,
}

/// One position's entry, eight bytes; the key's low 21 bits are kept in the
/// cluster. The stored depth is offset by `DEPTH_NONE`, so a stored zero is
/// an empty slot.
#[derive(Debug, Default)]
#[repr(C)]
pub struct TTEntry {
    depth8: AtomicU8,
    gen_bound8: AtomicU8,
    move16: AtomicU16,
    value16: AtomicI16,
    eval16: AtomicI16,
}

impl TTEntry {
    /// The entry's data, field by field.
    #[inline(always)]
    pub fn read(&self) -> TTData {
        let gen_bound8 = self.gen_bound8.load(Ordering::Relaxed);
        TTData {
            mv: Move(self.move16.load(Ordering::Relaxed)),
            value: Value::from(self.value16.load(Ordering::Relaxed)),
            eval: Value::from(self.eval16.load(Ordering::Relaxed)),
            depth: DEPTH_NONE + Depth::from(self.depth8.load(Ordering::Relaxed)),
            bound: Bound::from_bits((gen_bound8 & BOUND_MASK) >> BOUND_SHIFT),
            is_pv: gen_bound8 & PV_MASK != 0,
        }
    }

    #[inline(always)]
    pub fn is_occupied(&self) -> bool {
        self.depth8.load(Ordering::Relaxed) != 0
    }

    /// The generations since the entry was written, counted as a clock counts
    /// hours: `0 - 1` is 31. The subtraction wraps, so the bound and PV bits
    /// above the generation do not disturb it.
    #[inline(always)]
    pub fn relative_age(&self, curr_generation: u8) -> u8 {
        curr_generation.wrapping_sub(self.gen_bound8.load(Ordering::Relaxed)) & GENERATION_MASK
    }

    fn clear(&self) {
        self.depth8.store(0, Ordering::Relaxed);
        self.gen_bound8.store(0, Ordering::Relaxed);
        self.move16.store(0, Ordering::Relaxed);
        self.value16.store(0, Ordering::Relaxed);
        self.eval16.store(0, Ordering::Relaxed);
    }
}

/// Three entries and their keys' low 21 bits, packed into one `u64`: 32
/// bytes, so a cluster never straddles a cache line.
#[derive(Debug, Default)]
#[repr(C, align(32))]
pub struct Cluster {
    keys: AtomicU64,
    entry: [TTEntry; CLUSTER_SIZE],
}

const _: () = assert!(size_of::<TTEntry>() == 8);
const _: () = assert!(size_of::<Cluster>() == 32);

impl Cluster {
    fn clear(&self) {
        self.keys.store(0, Ordering::Relaxed);
        for entry in &self.entry {
            entry.clear();
        }
    }
}

/// A write access to one entry, chosen at probe time. Writes are not
/// guaranteed: the entry keeps old data it judges more valuable.
#[derive(Copy, Clone, Debug)]
pub struct TTWriter<'a> {
    cluster: &'a Cluster,
    index: usize,
}

impl TTWriter<'_> {
    /// Writes a node's result over the entry, or keeps the entry and ages it.
    ///
    /// A new move replaces the stored one, and so does any move for another
    /// position; a write without a move keeps the position's move. The
    /// result replaces the entry when it is exact, for another position,
    /// deep enough, or the entry is of an older search. Otherwise a deep
    /// enough decisive inexact entry loses a ply, which keeps mate searches
    /// from trusting an old bound forever.
    #[inline(always)]
    pub fn write(
        &self,
        k: u64,
        v: Value,
        pv: bool,
        b: Bound,
        d: Depth,
        m: Move,
        ev: Value,
        generation8: u8,
    ) {
        let shift = KEY_BITS * self.index;
        let keys = self.cluster.keys.load(Ordering::Relaxed);
        let key_diff = ((keys >> shift) ^ k) & KEY_MASK;
        let entry = &self.cluster.entry[self.index];

        if !m.is_null() || key_diff != 0 {
            entry.move16.store(m.0, Ordering::Relaxed);
        }

        let depth8 = i32::from(entry.depth8.load(Ordering::Relaxed));
        if b == Bound::Exact
            || key_diff != 0
            || d - DEPTH_NONE + P.tt_write_pv_bonus() * i32::from(pv)
                > depth8 - P.tt_write_depth_margin()
            || entry.relative_age(generation8) != 0
        {
            debug_assert!(d > DEPTH_NONE);
            debug_assert!(d - DEPTH_NONE < 256);
            debug_assert!(generation8 <= GENERATION_MASK);

            self.cluster
                .keys
                .store(keys ^ (key_diff << shift), Ordering::Relaxed);
            entry.depth8.store(to_u8(d - DEPTH_NONE), Ordering::Relaxed);
            entry.gen_bound8.store(
                generation8 | ((b as u8) << BOUND_SHIFT) | (u8::from(pv) << PV_SHIFT),
                Ordering::Relaxed,
            );
            entry.value16.store(to_i16(v), Ordering::Relaxed);
            entry.eval16.store(to_i16(ev), Ordering::Relaxed);
        } else if depth8 + DEPTH_NONE >= P.tt_aging_min_depth()
            && Bound::from_bits(
                (entry.gen_bound8.load(Ordering::Relaxed) & BOUND_MASK) >> BOUND_SHIFT,
            ) != Bound::Exact
        {
            let v16 = i32::from(entry.value16.load(Ordering::Relaxed));

            // A racy copy can hold any value; one outside the value range
            // leaves the entry alone.
            if v16.abs() < VALUE_INFINITE && is_decisive(v16) {
                entry
                    .depth8
                    .store(to_u8((depth8 - 1).max(0)), Ordering::Relaxed);
            }
        }
    }

    /// Lowers the stored depth by `penalty`; at zero the entry reads as
    /// empty.
    #[inline(always)]
    pub fn penalize(&self, penalty: i32) {
        let entry = &self.cluster.entry[self.index];
        let depth8 = i32::from(entry.depth8.load(Ordering::Relaxed));
        entry
            .depth8
            .store(to_u8((depth8 - penalty).max(0)), Ordering::Relaxed);
    }
}

/// The engine's one transposition table.
#[derive(Debug)]
pub struct TranspositionTable {
    table: Box<[Cluster]>,
    generation8: AtomicU8,
}

impl Default for TranspositionTable {
    /// A table of no clusters: [`Self::resize`] gives it its size before any
    /// probe.
    fn default() -> Self {
        Self {
            table: Box::new([]),
            generation8: AtomicU8::new(0),
        }
    }
}

impl TranspositionTable {
    /// Sets the size to `mb_size` MiB of clusters, empty, at generation 0.
    /// The old table is freed before the new one is allocated, so the two
    /// never coexist. On a refused allocation the table is left with no
    /// clusters and the error returned; Stockfish exits there, and the caller
    /// decides here.
    ///
    /// The clusters are zeroed as they are built, which is the state
    /// [`Self::clear`] gives, so the threads Stockfish clears with are not
    /// needed for a second pass; large pages come from the process allocator
    /// for an allocation this size.
    pub fn resize(&mut self, mb_size: usize, _threads: usize) -> Result<(), TryReserveError> {
        self.table = Box::new([]);
        self.generation8.store(0, Ordering::Relaxed);

        let cluster_count = mb_size * 1024 * 1024 / size_of::<Cluster>();
        let mut clusters = Vec::new();
        clusters.try_reserve_exact(cluster_count)?;
        clusters.resize_with(cluster_count, Cluster::default);
        self.table = clusters.into_boxed_slice();
        Ok(())
    }

    /// Empties the table, the work split over `threads` threads: thread `i`
    /// clears a contiguous `1 / threads` of the clusters, the last one the
    /// remainder.
    pub fn clear(&self, threads: usize) {
        self.generation8.store(0, Ordering::Relaxed);
        let thread_count = threads.max(1);
        let cluster_count = self.table.len();
        let stride = cluster_count / thread_count;
        std::thread::scope(|scope| {
            for i in 0..thread_count {
                let start = stride * i;
                let len = if i + 1 == thread_count {
                    cluster_count - start
                } else {
                    stride
                };
                let part = &self.table[start..start + len];
                scope.spawn(move || part.iter().for_each(Cluster::clear));
            }
        });
    }

    /// Starts a new root search: entries of earlier searches age by one.
    pub fn new_search(&self) {
        let next = self.generation8.load(Ordering::Relaxed).wrapping_add(1);
        self.generation8
            .store(next & GENERATION_MASK, Ordering::Relaxed);
    }

    /// The current generation, written with every new entry.
    #[inline(always)]
    pub fn generation(&self) -> u8 {
        self.generation8.load(Ordering::Relaxed)
    }

    /// The share, in permille, of the first thousand clusters' entries that
    /// are occupied and at most `max_age` generations old.
    pub fn hashfull(&self, max_age: i32) -> i32 {
        let generation8 = self.generation();
        let mut cnt = 0;
        for cluster in &self.table[..1000] {
            for entry in &cluster.entry {
                cnt += i32::from(
                    entry.is_occupied() && i32::from(entry.relative_age(generation8)) <= max_age,
                );
            }
        }
        cnt / crate::infra::to_i32(CLUSTER_SIZE)
    }

    /// Looks `key` up. Returns whether the entry was found (which may be a
    /// collision) and is occupied, a copy of its data, and a writer to it.
    /// On a miss the writer points at the slot of least
    /// `depth - weight * age`, the first of equals, and the data is empty.
    ///
    /// A slot whose stored key bits match `key` is the position's slot even
    /// when it is empty: the probe returns not found, and its raw data, with
    /// the writer pointing there.
    #[inline(always)]
    pub fn probe(&self, key: u64) -> (bool, TTData, TTWriter<'_>) {
        let cluster = self.get_cluster(key);
        let tte = &cluster.entry;
        let key21 = key & KEY_MASK;

        // Subtracting one from each 21-bit block of `keys ^ key21 * ...`
        // borrows into a block's top bit only when the block is zero, so the
        // lowest set top bit marks the first block that matches; blocks after
        // it may hold garbage from the borrow, which the lowest bit ignores.
        const KEY_LSB: u64 = 1 | (1 << KEY_BITS) | (1 << (2 * KEY_BITS));
        const KEY_MSB: u64 = KEY_LSB << (KEY_BITS - 1);
        let keys = cluster.keys.load(Ordering::Relaxed);
        let key_xors = keys ^ KEY_LSB.wrapping_mul(key21);
        let matches = key_xors.wrapping_sub(KEY_LSB) & !key_xors & KEY_MSB;

        if matches != 0 {
            const _: () = assert!(KEY_BITS == 21);
            // Top bits 20, 41 and 62 give slots 0, 1 and 2.
            let i = (matches.trailing_zeros() >> 4) as usize - 1;
            return (
                tte[i].is_occupied(),
                tte[i].read(),
                TTWriter { cluster, index: i },
            );
        }

        let generation8 = self.generation();
        let age_weight = P.tt_replace_age_weight();
        let worth = |entry: &TTEntry| {
            i32::from(entry.depth8.load(Ordering::Relaxed))
                - age_weight * i32::from(entry.relative_age(generation8))
        };
        let mut replace = 0;
        let mut replace_value = worth(&tte[0]);
        for (i, entry) in tte.iter().enumerate().skip(1) {
            let value = worth(entry);
            if replace_value > value {
                replace = i;
                replace_value = value;
            }
        }

        (
            false,
            TTData {
                mv: Move::NULL,
                value: VALUE_NONE,
                eval: VALUE_NONE,
                depth: DEPTH_NONE,
                bound: Bound::None,
                is_pv: false,
            },
            TTWriter {
                cluster,
                index: replace,
            },
        )
    }

    /// The cluster `key` maps to; outside the table, only for prefetching.
    #[inline(always)]
    pub fn get_cluster(&self, key: u64) -> &Cluster {
        &self.table[mul_hi64(key, self.table.len())]
    }

    /// Asks the cache for the cluster `key` maps to, so a probe that follows
    /// finds it loaded.
    #[inline(always)]
    pub fn prefetch(&self, key: u64) {
        prefetch(self.get_cluster(key));
    }

    /// The number of clusters.
    pub fn cluster_count(&self) -> usize {
        self.table.len()
    }
}

/// Brings the cache line holding `value` towards the core, without waiting
/// for it.
#[inline(always)]
pub fn prefetch<T>(value: &T) {
    let ptr: *const T = value;
    // SAFETY: `_mm_prefetch` is a cache hint that never dereferences its
    // pointer, so it is sound for any address; it is `unsafe` only as a
    // `std::arch` intrinsic, and SSE is baseline on every x86_64 target.
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::x86_64::_mm_prefetch(ptr.cast::<i8>(), core::arch::x86_64::_MM_HINT_T0);
    }

    // SAFETY: `prfm` is an architectural cache hint: it reads no memory as a
    // Rust access, writes none, and touches neither flags nor stack. The two
    // arms are `cfg`-exclusive, so a target compiles one unsafe block here.
    #[cfg(target_arch = "aarch64")]
    unsafe {
        core::arch::asm!(
            "prfm pldl1keep, [{address}]",
            address = in(reg) ptr,
            options(readonly, nostack, preserves_flags)
        );
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = ptr;
    }
}

#[cfg(test)]
mod tests;
