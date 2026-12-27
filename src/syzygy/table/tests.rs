use super::*;

fn fixture(name: &str) -> Vec<u8> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/syzygy");
    std::fs::read(format!("{folder}/{name}")).expect("a committed table")
}

fn parse(data: &[u8], name: &str, kind: Kind) -> Result<(), Damage> {
    let men = Men::parse(name).expect("a table's name");
    Table::parse(data, &men, kind).map(|_| ())
}

#[test]
fn a_file_that_is_not_the_named_table_is_refused() {
    let table = fixture("KRvK.rtbw");
    assert_eq!(parse(&table, "KRvK", Kind::Wdl), Ok(()));
    assert!(parse(&table, "KRvK", Kind::Dtz).is_err(), "another kind");
    assert!(parse(&table, "KQvK", Kind::Wdl).is_err(), "other men");
    assert!(parse(&table, "KRvKR", Kind::Wdl).is_err(), "more men");
    assert!(parse(&table, "KPvK", Kind::Wdl).is_err(), "pawns");
}

/// Cut by a block or more, down to nothing, a file is refused.
#[test]
fn a_file_that_was_cut_short_is_refused() {
    for (name, kind) in [
        ("KRvK", Kind::Wdl),
        ("KRvK", Kind::Dtz),
        ("KPvK", Kind::Wdl),
        ("KRvKR", Kind::Dtz),
    ] {
        let table = fixture(&format!("{name}.{}", kind.extension()));
        for len in 0..table.len() - 64 {
            assert!(parse(&table[..len], name, kind).is_err(), "{name} at {len}");
        }
    }
}

/// Any byte of the header may be wrong: the file is then refused or read, and
/// neither panics, whatever position is asked.
#[test]
fn a_damaged_header_never_panics() {
    let board = Board::from_fen("8/8/8/3k4/8/8/4K2R/8 w - - 0 1").expect("valid FEN");
    let men = Men::parse("KRvK").expect("a table's name");
    for kind in [Kind::Wdl, Kind::Dtz] {
        let table = fixture(&format!("KRvK.{}", kind.extension()));
        let mut refused = 0;
        for at in 0..table.len().min(400) {
            for value in [0, 1, 0x7F, 0x80, 0xFF, table[at] ^ 0x10] {
                let mut damaged = table.clone();
                damaged[at] = value;
                match Table::parse(&damaged, &men, kind) {
                    Ok(read) if kind == Kind::Wdl => drop(read.wdl(&damaged, &board, false)),
                    Ok(read) => drop(read.distance(&damaged, &board, false, 2)),
                    Err(_) => refused += 1,
                }
            }
        }
        assert!(refused > 0);
    }
}

/// A pair that contains itself, at once or through another, has no end.
#[test]
fn a_cycle_among_the_symbols_is_refused() {
    let leaf = |value: u32| NO_SYMBOL << 12 | value;
    let pair = |first: u32, second: u32| second << 12 | first;
    let count = |words: &[u32]| {
        let mut symbols: Symbols = Box::new([leaf(0); SYMBOLS]);
        symbols[..words.len()].copy_from_slice(words);
        let mut counted = vec![false; words.len()];
        (0..words.len())
            .map(|symbol| count_values(&mut symbols, &mut counted, symbol, 0))
            .collect::<Result<Vec<_>, _>>()
    };
    assert_eq!(count(&[pair(2, 1), pair(2, 2), leaf(3)]), Ok(vec![2, 1, 0]));
    assert!(count(&[pair(0, 1), leaf(3)]).is_err(), "itself");
    assert!(
        count(&[pair(1, 2), pair(2, 0), leaf(3)]).is_err(),
        "through another"
    );
    assert!(
        count(&[pair(1, 2), leaf(3)]).is_err(),
        "a symbol that is not there"
    );
    // Eight doublings are 256 values, the most a symbol has.
    let mut words = vec![leaf(1)];
    words.extend((0..8).map(|symbol| pair(symbol, symbol)));
    assert_eq!(count(&words).map(|counts| counts[8]), Ok(255));
    words.push(pair(8, 0));
    assert!(count(&words).is_err(), "257 values");
}

/// The distance file of KPvK in which every position of a part holds one
/// value: by the leading pawn's file, the part's flags, value and maps.
fn flat_distances(parts: [(u8, u8, &[u8]); 4]) -> Vec<u8> {
    let mut file = Kind::Dtz.magic().to_vec();
    // White's pawn leads: the header of an unsymmetric table with pawns.
    file.push(3);
    for _ in 0..4 {
        file.extend([0x00, 1, 6, 14]);
    }
    file.resize(file.len().next_multiple_of(2), 0);
    for (flags, value, _) in parts {
        file.extend([flag::ONE_VALUE | flags, value]);
    }
    for (flags, _, maps) in parts {
        if flags & flag::WIDE != 0 {
            file.resize(file.len().next_multiple_of(2), 0);
        }
        file.extend(maps);
    }
    file.resize(file.len().next_multiple_of(64) + 16, 0);
    file
}

/// Each result has a map of its own, of one or two bytes a value, and only the
/// flagged wins and losses are in plies. Narrow and wide maps can be mixed, a
/// wide one then starting at an even place.
#[test]
fn distances_are_read_through_the_map_of_their_result() {
    // The length, then the values: of wins, losses, cursed wins, blessed losses.
    let narrow = [2, 0, 10, 2, 0, 20, 2, 0, 30, 2, 0, 40];
    let odd = [2, 0, 11, 2, 0, 21, 2, 0, 31, 3, 0, 41, 0];
    let wide = [
        2, 0, 0, 0, 0x2C, 1, 2, 0, 0, 0, 0x90, 1, 2, 0, 0, 0, 0xF4, 1, 2, 0, 0, 0, 0x58, 2,
    ];
    let mapped = flag::MAPPED;
    let in_plies = flag::WINS_IN_PLIES | flag::LOSSES_IN_PLIES;
    let file = flat_distances([
        (mapped, 1, &narrow),
        (mapped | in_plies, 1, &odd),
        (mapped | flag::WIDE, 1, &wide),
        (0, 7, &[]),
    ]);
    let men = Men::parse("KPvK").expect("a table's name");
    let table = Table::parse(&file, &men, Kind::Dtz).expect("a sound file");
    let read = |file_name: char, wdl: i32| {
        let rank = "PPPPPPPP".replace('P', "1");
        let at = usize::from(u8::try_from(file_name).expect("a file") - b'a');
        let rank = format!("{}P{}", &rank[..at], &rank[at + 1..]);
        let fen = format!("4k3/8/8/8/{rank}/8/8/4K3 w - - 0 1");
        let board = Board::from_fen(&fen).expect("valid FEN");
        table.distance(&file, &board, false, wdl)
    };
    for (file_name, plies) in [
        ('a', [21, 41, 61, 81]),
        ('b', [12, 22, 63, 83]),
        ('c', [601, 801, 1001, 1201]),
        ('d', [15, 15, 15, 15]),
        ('h', [21, 41, 61, 81]),
    ] {
        for (wdl, plies) in [2, -2, 1, -1].into_iter().zip(plies) {
            let expected = Some(Distance::Plies(plies));
            assert_eq!(read(file_name, wdl), expected, "{file_name} {wdl}");
        }
    }

    // A value past the end of its map contradicts the file.
    let past = flat_distances([(mapped, 2, &narrow), (0, 0, &[]), (0, 0, &[]), (0, 0, &[])]);
    let table = Table::parse(&past, &men, Kind::Dtz).expect("a sound header");
    let board = Board::from_fen("4k3/8/8/8/P7/8/8/4K3 w - - 0 1").expect("valid FEN");
    assert_eq!(table.distance(&past, &board, false, 2), None);
}
