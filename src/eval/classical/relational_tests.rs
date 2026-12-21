//! The relational cells with tables that are not zero: the pawn entry keeps
//! the pair score valid, and each family keeps the colour flip and the file
//! mirror.

use super::{ClassicalEvaluator, ClassicalParams, ClassicalValue};
use crate::board::Board;

const FIXTURE: &str = include_str!("../../../tests/data/eval-parity-v1.tsv");

/// The relational cells' tables.
pub(super) const TABLES: [&str; 5] = [
    "pawn_pair_own",
    "pawn_pair_enemy",
    "mobility_queenless",
    "king_flank_counts",
    "passed_blocker",
];

/// The default weights with every cell of `tables` drawn from -40 to 40.
pub(super) fn with_cells(tables: &[&str], seed: u64) -> ClassicalParams {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut params = ClassicalParams::DEFAULT;
    for &name in tables {
        let len = ClassicalParams::NAMES
            .iter()
            .find(|&&(field, _)| field == name)
            .expect("a cell table")
            .1;
        for index in 0..len {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let value = i32::try_from(state % 81).expect("under 81") - 40;
            params.set(name, index, value);
        }
    }
    params
}

fn fixture() -> Vec<String> {
    FIXTURE
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').next().expect("a FEN").to_string())
        .collect()
}

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap_or_else(|error| panic!("bad FEN {fen}: {error}"))
}

/// The position with the colours exchanged and the board turned over.
fn colour_flip(fen: &str) -> String {
    let fields: Vec<&str> = fen.split_whitespace().collect();
    let swap = |c: char| {
        if c.is_ascii_uppercase() {
            c.to_ascii_lowercase()
        } else {
            c.to_ascii_uppercase()
        }
    };
    let placement = fields[0]
        .split('/')
        .rev()
        .map(|rank| rank.chars().map(swap).collect::<String>())
        .collect::<Vec<_>>()
        .join("/");
    let side = if fields[1] == "w" { "b" } else { "w" };
    let castling = if fields[2] == "-" {
        "-".to_string()
    } else {
        let swapped: String = fields[2].chars().map(swap).collect();
        ['K', 'Q', 'k', 'q']
            .into_iter()
            .filter(|c| swapped.contains(*c))
            .collect()
    };
    let en_passant = match fields[3].as_bytes() {
        [file, rank] => format!("{}{}", char::from(*file), char::from(b'9' - (rank - b'0'))),
        _ => "-".to_string(),
    };
    format!("{placement} {side} {castling} {en_passant} 0 1")
}

/// The positions whose two values differ, at most twenty shown.
fn differing(pairs: &[(String, ClassicalValue, ClassicalValue)]) -> String {
    pairs
        .iter()
        .filter(|(_, a, b)| a != b)
        .take(20)
        .map(|(fen, a, b)| format!("{fen}: {a:?} against {b:?}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Lines of play from a spread of fixture rows, where the same pawns meet
/// other kings, castling rights and pieces.
fn walked(fixture: &[String]) -> Vec<String> {
    let mut walked = Vec::new();
    for fen in fixture.iter().step_by(60) {
        let mut position = board(fen);
        for _ in 0..40 {
            if !position.is_in_check() {
                walked.push(position.to_fen());
            }
            let mut moves = position.generate_legal_moves();
            if moves.is_empty() {
                break;
            }
            moves.sort_by_key(std::string::ToString::to_string);
            position.make_move(moves[0]);
        }
    }
    walked
}

/// With every family's table drawn, a value from an emptied evaluator is a
/// warm one's in either order: the pawn entry's pair score depends on the
/// two pawn sets alone, and its passers, attacks, span and king safety stay
/// keyed as they were.
#[test]
fn the_pawn_entry_holds_with_the_cells() {
    let params = with_cells(&TABLES, 11);
    let fixture = fixture();
    let mut rows = walked(&fixture);
    assert!(rows.len() > 2_000, "a broad walk, {} positions", rows.len());
    rows.extend(fixture);
    let boards: Vec<Board> = rows.iter().map(|fen| board(fen)).collect();
    let mut cold = ClassicalEvaluator::with_params(params.clone());
    let mut forward = ClassicalEvaluator::with_params(params.clone());
    let mut reverse = ClassicalEvaluator::with_params(params);
    let cold_values: Vec<ClassicalValue> = boards
        .iter()
        .map(|board| {
            cold.clear();
            cold.value(board)
        })
        .collect();
    let forward_values: Vec<ClassicalValue> =
        boards.iter().map(|board| forward.value(board)).collect();
    let mut reverse_values: Vec<ClassicalValue> = boards
        .iter()
        .rev()
        .map(|board| reverse.value(board))
        .collect();
    reverse_values.reverse();
    for warm in [forward_values, reverse_values] {
        let pairs: Vec<(String, ClassicalValue, ClassicalValue)> = rows
            .iter()
            .zip(cold_values.iter().zip(warm))
            .map(|(fen, (&c, w))| (fen.clone(), c, w))
            .collect();
        let shown = differing(&pairs);
        assert!(shown.is_empty(), "warm values differ:\n{shown}");
    }
}

/// Each family alone, its table drawn, keeps the value of the colour flip.
#[test]
fn each_family_keeps_the_colour_flip() {
    let fixture = fixture();
    for (seed, table) in (1..).zip(TABLES) {
        let mut evaluator = ClassicalEvaluator::with_params(with_cells(&[table], seed));
        let pairs: Vec<(String, ClassicalValue, ClassicalValue)> = fixture
            .iter()
            .map(|fen| {
                let ours = evaluator.value(&board(fen));
                let theirs = evaluator.value(&board(&colour_flip(fen)));
                (fen.clone(), ours, theirs)
            })
            .collect();
        let shown = differing(&pairs);
        assert!(shown.is_empty(), "{table} breaks the colour flip:\n{shown}");
    }
}

/// The pawn pairs, both tables drawn, score the reflection from the a file
/// to the h file as the position: a pair and its mirror image share a cell,
/// and the own pawn's file is folded. The other families read no file.
#[test]
fn the_pawn_pairs_keep_the_file_mirror() {
    use crate::board::{Bitboard, Color, Piece};
    let params = with_cells(&TABLES[..2], 5);
    let reflect = |bb: Bitboard| Bitboard(bb.0.reverse_bits().swap_bytes());
    let mut pairs = 0;
    for fen in fixture() {
        let position = board(&fen);
        for us in [Color::White, Color::Black] {
            let ours = position.pieces(us, Piece::Pawn);
            let theirs = position.pieces(super::opposite(us), Piece::Pawn);
            let score = super::relational::pawn_pairs(&params, us, ours, theirs);
            let reflected =
                super::relational::pawn_pairs(&params, us, reflect(ours), reflect(theirs));
            assert_eq!(score, reflected, "{fen}, {us:?}");
            pairs += usize::from(score != super::Score::ZERO);
        }
    }
    assert!(pairs > 5_000, "{pairs} sides with pairs");
}
