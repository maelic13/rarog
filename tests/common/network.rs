//! The network fixtures, `tests/fixtures/network/`, and the same networks at
//! another width, so that a build of any width can load them.

/// Positions, and what each network of the fixtures gives for them.
pub const VECTORS: &str = include_str!("../fixtures/network/vectors.tsv");

const HEADER: usize = 128;
/// The rows as long as the width: a row for each input, the hidden biases,
/// and two for each output.
const ROWS: usize = 768 + 1 + 16;

pub struct Fixture {
    pub name: String,
    pub file: Vec<u8>,
}

/// The networks the vectors name, in the order of their columns.
pub fn fixtures() -> Vec<Fixture> {
    let titles = VECTORS
        .lines()
        .find(|line| !line.starts_with('#'))
        .expect("a line of titles");
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/network");
    titles
        .split('\t')
        .skip(4)
        .map(|name| Fixture {
            name: name.to_string(),
            file: std::fs::read(format!("{folder}/{name}"))
                .unwrap_or_else(|err| panic!("{name}: {err}")),
        })
        .collect()
}

/// The network of `file` with neurons added up to `width`. The new ones have
/// no weights, so every value stays the same.
pub fn widened(file: &[u8], width: usize) -> Vec<u8> {
    let narrow = u32::from_le_bytes(file[20..24].try_into().expect("four bytes"));
    let narrow = 2 * usize::try_from(narrow).expect("a width");
    assert!(2 * width >= narrow, "a network cannot be narrowed");
    let (rows, rest) = file[HEADER..].split_at(ROWS * narrow);

    let mut wide = file[..HEADER].to_vec();
    let field = u32::try_from(width).expect("a width").to_le_bytes();
    wide[20..24].copy_from_slice(&field);
    for row in rows.chunks_exact(narrow) {
        wide.extend_from_slice(row);
        wide.resize(wide.len() + 2 * width - narrow, 0);
    }
    wide.extend_from_slice(&rest[..16]);
    wide.resize(wide.len().next_multiple_of(64), 0);
    wide
}
