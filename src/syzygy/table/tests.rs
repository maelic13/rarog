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
