//! The contracts the classical evaluation keeps for the search: the value of
//! a position is the value of its colour flip, it does not depend on the
//! halfmove clock, and its pawn and material tables never change a value.
//! The allocation contract is `tests/classical_allocation.rs`.

use rarog::board::Board;
use rarog::eval::classical::{ClassicalEvaluator, ClassicalValue};

const FIXTURE: &str = include_str!("data/eval-parity-v1.tsv");
const SYMMETRY: &str = include_str!("data/eval-symmetry-v1.tsv");

/// The FENs of a table's rows, comment lines skipped, in column `column`.
fn fens(text: &str, column: usize) -> Vec<&str> {
    text.lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.split('\t').nth(column).expect("a FEN column"))
        .collect()
}

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap_or_else(|error| panic!("bad FEN {fen}: {error}"))
}

/// The position with the colours exchanged and the board turned over: the
/// same position from the other side.
fn mirror_fen(fen: &str) -> String {
    let fields: Vec<&str> = fen.split_whitespace().collect();
    let swap_case = |c: char| {
        if c.is_ascii_uppercase() {
            c.to_ascii_lowercase()
        } else {
            c.to_ascii_uppercase()
        }
    };
    let placement = fields[0]
        .split('/')
        .rev()
        .map(|rank| rank.chars().map(swap_case).collect::<String>())
        .collect::<Vec<_>>()
        .join("/");
    let side = if fields[1] == "w" { "b" } else { "w" };
    let castling = if fields[2] == "-" {
        "-".to_string()
    } else {
        let swapped: String = fields[2].chars().map(swap_case).collect();
        ['K', 'Q', 'k', 'q']
            .into_iter()
            .filter(|c| swapped.contains(*c))
            .collect()
    };
    let en_passant = match fields[3].as_bytes() {
        [file, rank] => format!("{}{}", char::from(*file), char::from(b'9' - (rank - b'0'))),
        _ => "-".to_string(),
    };
    let halfmove = fields.get(4).copied().unwrap_or("0");
    let fullmove = fields.get(5).copied().unwrap_or("1");
    format!("{placement} {side} {castling} {en_passant} {halfmove} {fullmove}")
}

/// The FEN with its halfmove clock replaced.
fn with_clock(fen: &str, clock: u32) -> String {
    let mut fields: Vec<String> = fen.split_whitespace().map(str::to_string).collect();
    while fields.len() < 6 {
        fields.push(if fields.len() == 4 {
            "0".into()
        } else {
            "1".into()
        });
    }
    fields[4] = clock.to_string();
    fields.join(" ")
}

fn assert_symmetric(evaluator: &mut ClassicalEvaluator, name: &str, rows: &[&str]) {
    let mut asymmetric = Vec::new();
    for fen in rows {
        let mirror = mirror_fen(fen);
        let ours = evaluator.value(&board(fen));
        let theirs = evaluator.value(&board(&mirror));
        if ours != theirs {
            asymmetric.push(format!("{fen} {ours:?} | {mirror} {theirs:?}"));
        }
    }
    assert!(
        asymmetric.is_empty(),
        "{name}: {} of {} rows differ from their colour flip:\n{}",
        asymmetric.len(),
        rows.len(),
        asymmetric
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn the_value_equals_its_colour_flip() {
    let mut evaluator = ClassicalEvaluator::default();
    let fixture = fens(FIXTURE, 0);
    let sample = fens(SYMMETRY, 1);
    assert_eq!(fixture.len(), 6_151);
    assert_eq!(sample.len(), 2_016);
    assert_symmetric(&mut evaluator, "eval-parity-v1", &fixture);
    assert_symmetric(&mut evaluator, "eval-symmetry-v1", &sample);
    // A lopsided position leaves by the lazy exit and never reaches the piece
    // terms, so both tables are read again without it.
    evaluator.set_lazy_threshold(i32::MAX);
    assert_symmetric(&mut evaluator, "eval-parity-v1, no lazy exit", &fixture);
    assert_symmetric(&mut evaluator, "eval-symmetry-v1, no lazy exit", &sample);
}

#[test]
fn the_value_does_not_depend_on_the_halfmove_clock() {
    let mut evaluator = ClassicalEvaluator::default();
    let mut moved = Vec::new();
    for fen in fens(FIXTURE, 0) {
        let at_zero = evaluator.value(&board(&with_clock(fen, 0)));
        for clock in [1, 37, 99] {
            let position = board(&with_clock(fen, clock));
            assert_eq!(
                position.halfmove_clock(),
                clock,
                "the clock is on the board"
            );
            let at_clock = evaluator.value(&position);
            if at_clock != at_zero {
                moved.push(format!(
                    "{fen} at clock {clock}: {at_clock:?} against {at_zero:?}"
                ));
            }
        }
    }
    assert!(
        moved.is_empty(),
        "{} values move with the clock:\n{}",
        moved.len(),
        moved.join("\n")
    );
}

/// Values from an emptied evaluator, a warm one in the table's order and a
/// warm one in reverse: the tables never change a value.
fn assert_cache_exact(name: &str, rows: &[String]) {
    let boards: Vec<Board> = rows.iter().map(|fen| board(fen)).collect();
    let mut cold = ClassicalEvaluator::default();
    let cold_values: Vec<ClassicalValue> = boards
        .iter()
        .map(|board| {
            cold.clear();
            cold.value(board)
        })
        .collect();

    let mut forward = ClassicalEvaluator::default();
    let mut reverse = ClassicalEvaluator::default();
    let forward_values: Vec<ClassicalValue> =
        boards.iter().map(|board| forward.value(board)).collect();
    let mut reverse_values: Vec<ClassicalValue> = boards
        .iter()
        .rev()
        .map(|board| reverse.value(board))
        .collect();
    reverse_values.reverse();

    let mut differ = Vec::new();
    for (index, fen) in rows.iter().enumerate() {
        let (c, f, r) = (
            cold_values[index],
            forward_values[index],
            reverse_values[index],
        );
        if c != f || c != r {
            differ.push(format!("{fen}: cold {c:?}, warm {f:?}, reverse {r:?}"));
        }
    }
    assert!(
        differ.is_empty(),
        "{name}: {} of {} values depend on what was evaluated before:\n{}",
        differ.len(),
        rows.len(),
        differ
            .iter()
            .take(20)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn the_tables_never_change_a_value() {
    let fixture: Vec<String> = fens(FIXTURE, 0).into_iter().map(str::to_string).collect();
    assert_cache_exact("eval-parity-v1", &fixture);

    // Lines of play, where the same pawns meet other kings and castling
    // rights and the same material meets other placements: the first
    // legal move in text order, forty plies from each of a spread of rows.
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
    assert!(
        walked.len() > 2_000,
        "a broad walk, {} positions",
        walked.len()
    );
    assert_cache_exact("walked lines", &walked);
}
