use super::*;
use crate::search_next::types::{DEPTH_QS, DEPTH_UNSEARCHED, mate_in};

/// A 1 MiB table: 32768 clusters, so a key's top 15 bits are its cluster.
fn table() -> TranspositionTable {
    let mut tt = TranspositionTable::default();
    tt.resize(1, 1).expect("1 MiB must allocate");
    tt
}

/// A key in cluster `cluster` of a 1 MiB table with low 21 bits `low`.
fn key(cluster: u64, low: u64) -> u64 {
    (cluster << 49) | (0x0123_4567 << 21) | low
}

fn mv(raw: u16) -> Move {
    Move(raw)
}

#[test]
fn entries_and_clusters_have_the_donors_sizes() {
    assert_eq!(size_of::<TTEntry>(), 8);
    assert_eq!(size_of::<Cluster>(), 32);
    assert_eq!(std::mem::align_of::<Cluster>(), 32);
    assert_eq!(size_of::<TTWriter<'_>>(), 16);
    let tt = table();
    assert_eq!(tt.cluster_count(), 32768);
    for cluster in [0, 1, 777, 32767] {
        let expected = &tt.table[crate::infra::index(cluster)];
        assert!(std::ptr::eq(tt.get_cluster(key(cluster, 5)), expected));
    }
}

/// Stockfish's portable `mul_hi64`, from 32-bit halves.
fn mul_hi64_halves(a: u64, b: u64) -> u64 {
    let (a_lo, a_hi) = (a & 0xFFFF_FFFF, a >> 32);
    let (b_lo, b_hi) = (b & 0xFFFF_FFFF, b >> 32);
    let c1 = (a_lo * b_lo) >> 32;
    let c2 = a_hi * b_lo + c1;
    let c3 = a_lo * b_hi + (c2 & 0xFFFF_FFFF);
    a_hi * b_hi + (c2 >> 32) + (c3 >> 32)
}

#[test]
fn the_index_is_the_products_high_half() {
    assert_eq!(mul_hi64(u64::MAX, 32768), 32767);
    assert_eq!(mul_hi64(1 << 63, 1000), 500);
    assert_eq!(mul_hi64(0x8000_0000_0000_0001, 3), 1);
    assert_eq!(mul_hi64(0, 12345), 0);
    let mut seed = 0x2545_F491_4F6C_DD1D_u64;
    for _ in 0..10_000 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let count = crate::infra::index(seed.rotate_left(17) >> 20) | 1;
        let index = mul_hi64(seed, count);
        assert!(index < count);
        assert_eq!(index as u64, mul_hi64_halves(seed, count as u64));
        let wide = (u128::from(seed) * count as u128) >> 64;
        assert_eq!(index as u128, wide);
    }
}

#[test]
fn an_empty_table_misses_with_the_empty_sentinel() {
    let tt = table();
    let (found, data, writer) = tt.probe(key(9, 0x1F_FFFF));
    assert!(!found);
    assert_eq!(
        data,
        TTData {
            mv: Move::NULL,
            value: VALUE_NONE,
            eval: VALUE_NONE,
            depth: DEPTH_NONE,
            bound: Bound::None,
            is_pv: false,
        }
    );
    assert_eq!(writer.index, 0);

    // Low key bits of zero match an empty slot's zero bits: not found, the
    // slot's raw data, the writer at that slot.
    let (found, data, writer) = tt.probe(key(9, 0));
    assert!(!found);
    assert_eq!(data.value, 0);
    assert_eq!(data.eval, 0);
    assert_eq!(data.depth, DEPTH_NONE);
    assert_eq!(data.bound, Bound::None);
    assert_eq!(writer.index, 0);
}

#[test]
fn a_write_reads_back() {
    let tt = table();
    tt.new_search();
    let k = key(100, 0x1_2345);
    let (_, _, writer) = tt.probe(k);
    writer.write(
        k,
        117,
        true,
        Bound::Lower,
        10,
        mv(0x1234),
        -50,
        tt.generation(),
    );
    let (found, data, writer) = tt.probe(k);
    assert!(found);
    assert_eq!(writer.index, 0);
    assert_eq!(
        data,
        TTData {
            mv: mv(0x1234),
            value: 117,
            eval: -50,
            depth: 10,
            bound: Bound::Lower,
            is_pv: true,
        }
    );
    let entry = &tt.table[100].entry[0];
    assert_eq!(entry.depth8.load(Ordering::Relaxed), 13);
    assert_eq!(
        entry.gen_bound8.load(Ordering::Relaxed),
        1 | (2 << 5) | (1 << 7)
    );
    assert_eq!(tt.table[100].keys.load(Ordering::Relaxed), 0x1_2345);

    // The lowest depths the search stores survive the offset.
    let k2 = key(101, 7);
    let (_, _, writer) = tt.probe(k2);
    writer.write(
        k2,
        VALUE_NONE,
        false,
        Bound::None,
        DEPTH_UNSEARCHED,
        Move::NULL,
        -3,
        tt.generation(),
    );
    let (found, data, _) = tt.probe(k2);
    assert!(found);
    assert_eq!(data.depth, DEPTH_UNSEARCHED);
    assert_eq!(data.value, VALUE_NONE);
    let (_, _, writer) = tt.probe(k2);
    writer.write(
        k2,
        5,
        false,
        Bound::Upper,
        DEPTH_QS,
        Move::NULL,
        5,
        tt.generation(),
    );
    assert_eq!(tt.probe(k2).1.depth, DEPTH_QS);
}

#[test]
fn a_write_without_a_move_keeps_the_positions_move() {
    let tt = table();
    let k = key(5, 0xABCDE);
    let (_, _, writer) = tt.probe(k);
    writer.write(
        k,
        10,
        false,
        Bound::Upper,
        8,
        mv(0x0F0F),
        3,
        tt.generation(),
    );
    writer.write(
        k,
        12,
        false,
        Bound::Exact,
        9,
        Move::NULL,
        3,
        tt.generation(),
    );
    assert_eq!(tt.probe(k).1.mv, mv(0x0F0F));
    writer.write(
        k,
        12,
        false,
        Bound::Exact,
        9,
        mv(0x0101),
        3,
        tt.generation(),
    );
    assert_eq!(tt.probe(k).1.mv, mv(0x0101));

    // Another position in the slot takes the slot's move with it, even none.
    let other = key(5, 0x00011);
    writer.write(
        other,
        1,
        false,
        Bound::Upper,
        1,
        Move::NULL,
        1,
        tt.generation(),
    );
    let (found, data, _) = tt.probe(other);
    assert!(found);
    assert_eq!(data.mv, Move::NULL);
    assert!(!tt.probe(k).0);
}

/// Writes a lower bound of depth 10 for `k`, then a write of depth `d`.
fn rewrite(d: Depth, pv: bool, b: Bound, value: Value) -> (Depth, Value) {
    let tt = table();
    let k = key(3, 0x77);
    let (_, _, writer) = tt.probe(k);
    writer.write(k, value, false, Bound::Lower, 10, mv(1), 0, tt.generation());
    writer.write(k, 40, pv, b, d, Move::NULL, 0, tt.generation());
    let data = tt.probe(k).1;
    (data.depth, data.value)
}

#[test]
fn a_shallow_inexact_write_keeps_a_current_entry() {
    // Replaced when d + 3 + 2 * pv > 13 - 4.
    assert_eq!(rewrite(6, false, Bound::Upper, 100), (10, 100));
    assert_eq!(rewrite(7, false, Bound::Upper, 100), (7, 40));
    assert_eq!(rewrite(4, true, Bound::Lower, 100), (10, 100));
    assert_eq!(rewrite(5, true, Bound::Lower, 100), (5, 40));
    // An exact result always replaces.
    assert_eq!(rewrite(1, false, Bound::Exact, 100), (1, 40));
}

#[test]
fn a_kept_decisive_entry_ages_a_ply() {
    let mate = mate_in(9);
    assert_eq!(rewrite(2, false, Bound::Upper, mate), (9, mate));
    assert_eq!(rewrite(2, false, Bound::Upper, -mate), (9, -mate));
    // Not a decisive value, or not a value at all: unchanged.
    assert_eq!(rewrite(2, false, Bound::Upper, 300), (10, 300));
    assert_eq!(
        rewrite(2, false, Bound::Upper, VALUE_NONE),
        (10, VALUE_NONE)
    );

    // An exact entry, or one below depth 5, does not age.
    let tt = table();
    let k = key(4, 0x99);
    let (_, _, writer) = tt.probe(k);
    writer.write(k, mate, false, Bound::Exact, 10, mv(1), 0, tt.generation());
    writer.write(
        k,
        40,
        false,
        Bound::Upper,
        2,
        Move::NULL,
        0,
        tt.generation(),
    );
    assert_eq!(tt.probe(k).1.depth, 10);
    let k = key(5, 0x99);
    let (_, _, writer) = tt.probe(k);
    writer.write(k, mate, false, Bound::Lower, 5, mv(1), 0, tt.generation());
    writer.write(
        k,
        40,
        false,
        Bound::Upper,
        0,
        Move::NULL,
        0,
        tt.generation(),
    );
    assert_eq!(tt.probe(k).1.depth, 4);
    writer.write(
        k,
        40,
        false,
        Bound::Upper,
        0,
        Move::NULL,
        0,
        tt.generation(),
    );
    assert_eq!(tt.probe(k).1.depth, 4);
}

#[test]
fn an_entry_of_an_earlier_search_is_replaced() {
    let tt = table();
    let k = key(8, 0x5);
    let (_, _, writer) = tt.probe(k);
    writer.write(k, 100, false, Bound::Lower, 20, mv(1), 0, tt.generation());
    tt.new_search();
    writer.write(
        k,
        40,
        false,
        Bound::Upper,
        1,
        Move::NULL,
        0,
        tt.generation(),
    );
    let data = tt.probe(k).1;
    assert_eq!((data.depth, data.value, data.mv), (1, 40, mv(1)));
}

#[test]
fn a_miss_replaces_the_least_valuable_slot() {
    let tt = table();
    let keys = [key(77, 0xA), key(77, 0xB), key(77, 0xC), key(77, 0xD)];
    let slot = |k: u64, d: Depth| {
        let (_, _, writer) = tt.probe(k);
        writer.write(k, 0, false, Bound::Lower, d, mv(1), 0, tt.generation());
        writer.index
    };
    // Empty slots are worth 0, so the first goes first.
    assert_eq!(slot(keys[0], 10), 0);
    assert_eq!(slot(keys[1], 5), 1);
    assert_eq!(slot(keys[2], 20), 2);
    // Worth is depth8: 13, 8, 23.
    assert_eq!(tt.probe(keys[3]).2.index, 1);

    // Two searches later every slot is worth 16 less; rewriting slots 1 and
    // 2 at the current generation leaves slot 0 worth 13 - 16.
    tt.new_search();
    tt.new_search();
    assert_eq!(tt.probe(keys[3]).2.index, 1);
    assert_eq!(slot(keys[1], 5), 1);
    assert_eq!(slot(keys[2], 20), 2);
    assert_eq!(tt.probe(keys[3]).2.index, 0);

    // Equal worth: the first of the equals.
    let tt = table();
    let keys = [key(78, 0xA), key(78, 0xB), key(78, 0xC), key(78, 0xD)];
    for (i, k) in keys[..3].iter().enumerate() {
        let (_, _, writer) = tt.probe(*k);
        assert_eq!(writer.index, i);
        writer.write(*k, 0, false, Bound::Lower, 6, mv(1), 0, tt.generation());
    }
    assert_eq!(tt.probe(keys[3]).2.index, 0);
}

#[test]
fn a_probe_finds_the_first_matching_slot() {
    let tt = table();
    let keys = [key(60, 0x1_0000), key(60, 0x0_FFFF), key(60, 0x1F_FFFF)];
    for (i, k) in keys.iter().enumerate() {
        let (_, _, writer) = tt.probe(*k);
        assert_eq!(writer.index, i);
        writer.write(
            *k,
            crate::infra::to_i32(i),
            false,
            Bound::Exact,
            3,
            mv(1),
            0,
            tt.generation(),
        );
    }
    for (i, k) in keys.iter().enumerate() {
        let (found, data, writer) = tt.probe(*k);
        assert!(found);
        assert_eq!(writer.index, i);
        assert_eq!(data.value, crate::infra::to_i32(i));
    }
    // Keys that differ only above bit 20 share the stored bits.
    let (found, _, writer) = tt.probe(keys[1] ^ (1 << 30));
    assert!(found);
    assert_eq!(writer.index, 1);
}

#[test]
fn generations_wrap_after_thirty_two_searches() {
    let tt = table();
    for _ in 0..31 {
        tt.new_search();
    }
    assert_eq!(tt.generation(), 31);
    let k = key(12, 0x3);
    let (_, _, writer) = tt.probe(k);
    writer.write(k, 1, true, Bound::Lower, 4, mv(1), 0, tt.generation());
    let entry = &tt.table[12].entry[0];
    assert_eq!(entry.gen_bound8.load(Ordering::Relaxed), 0xDF);
    assert_eq!(entry.relative_age(31), 0);
    tt.new_search();
    assert_eq!(tt.generation(), 0);
    assert_eq!(entry.relative_age(0), 1);
    assert_eq!(entry.relative_age(30), 31);
}

#[test]
fn hashfull_counts_current_entries_of_the_first_thousand_clusters() {
    let tt = table();
    tt.new_search();
    for cluster in 0..600 {
        let k = key(cluster, 1);
        let (_, _, writer) = tt.probe(k);
        writer.write(k, 0, false, Bound::Lower, 1, mv(1), 0, tt.generation());
    }
    for cluster in 1000..1300 {
        let k = key(cluster, 1);
        let (_, _, writer) = tt.probe(k);
        writer.write(k, 0, false, Bound::Lower, 1, mv(1), 0, tt.generation());
    }
    assert_eq!(tt.hashfull(0), 200);
    tt.new_search();
    assert_eq!(tt.hashfull(0), 0);
    assert_eq!(tt.hashfull(1), 200);
    // 601 entries count 200: the share truncates.
    let k = key(600, 1);
    tt.probe(k)
        .2
        .write(k, 0, false, Bound::Lower, 1, mv(1), 0, tt.generation());
    assert_eq!(tt.hashfull(0), 0);
    assert_eq!(tt.hashfull(1), 200);
    let k = key(601, 1);
    tt.probe(k)
        .2
        .write(k, 0, false, Bound::Lower, 1, mv(1), 0, tt.generation());
    assert_eq!(tt.hashfull(1), 200);
    let k = key(602, 1);
    tt.probe(k)
        .2
        .write(k, 0, false, Bound::Lower, 1, mv(1), 0, tt.generation());
    assert_eq!(tt.hashfull(1), 201);
}

#[test]
fn penalize_lowers_the_depth_to_empty() {
    let tt = table();
    let k = key(20, 0x20);
    let (_, _, writer) = tt.probe(k);
    writer.write(k, 0, false, Bound::Lower, 10, mv(1), 0, tt.generation());
    writer.penalize(1);
    assert_eq!(tt.probe(k).1.depth, 9);
    writer.penalize(100);
    assert!(!tt.probe(k).0);
}

#[test]
fn clear_empties_every_cluster_and_resets_the_generation() {
    let tt = table();
    tt.new_search();
    for cluster in [0, 10_922, 10_923, 32_767] {
        let k = key(cluster, 0x41);
        tt.probe(k)
            .2
            .write(k, 0, false, Bound::Lower, 3, mv(1), 0, tt.generation());
    }
    tt.clear(3);
    assert_eq!(tt.generation(), 0);
    for cluster in tt.table.iter() {
        assert_eq!(cluster.keys.load(Ordering::Relaxed), 0);
        assert!(cluster.entry.iter().all(|e| !e.is_occupied()));
    }
}

/// Threads probing and writing one small region at once: the accesses race,
/// as designed, and every read stays a well-formed entry.
#[test]
fn concurrent_probes_and_writes_are_sound() {
    let tt = table();
    std::thread::scope(|scope| {
        for t in 0..4_u64 {
            let tt = &tt;
            scope.spawn(move || {
                for i in 0..20_000_u64 {
                    let k = key(i % 7, (i * 31 + t) & 0x3F);
                    let (_, data, writer) = tt.probe(k);
                    assert!(data.depth >= DEPTH_NONE);
                    let d = crate::infra::to_i32(i % 20);
                    writer.write(k, d, t % 2 == 0, Bound::Lower, d, mv(1), 0, tt.generation());
                }
            });
        }
    });
}
