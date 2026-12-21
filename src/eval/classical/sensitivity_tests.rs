//! Every weight is pinned: changed by one either way, it moves the value or
//! the raw evaluation of at least one row of the parity fixture. A weight no
//! legal position reaches is listed with the reason.

use super::{ClassicalEvaluator, ClassicalParams};
use crate::board::Board;

const FIXTURE: &str = include_str!("../../../tests/data/eval-parity-v1.tsv");

/// The tune's coordinates, not the evaluation's weights: identity at their
/// default, read by `every_family_scale_is_live` instead.
const TUNE_COORDINATES: &[&str] = &["family_scale", "endgame_half_scale"];

/// The relational cells' tables, which only a build with the `relational`
/// feature reads: their own tests pin them.
fn is_cell_table(name: &str) -> bool {
    use super::trace::family::{ALL, Place};
    ALL.iter()
        .any(|f| matches!(f.place, Place::Weights(table) if table == name))
}

/// Changes no legal position can see: name, index, the changes, reason.
const UNREACHABLE: &[(&str, usize, &[i32], &str)] = &[
    (
        "imbalance_theirs",
        0,
        &[1, -1],
        "the diagonal: each side adds the same product, which cancels",
    ),
    (
        "imbalance_theirs",
        2,
        &[1, -1],
        "the diagonal: each side adds the same product, which cancels",
    ),
    (
        "imbalance_theirs",
        5,
        &[1, -1],
        "the diagonal: each side adds the same product, which cancels",
    ),
    (
        "imbalance_theirs",
        9,
        &[1, -1],
        "the diagonal: each side adds the same product, which cancels",
    ),
    (
        "imbalance_theirs",
        14,
        &[1, -1],
        "the diagonal: each side adds the same product, which cancels",
    ),
    (
        "imbalance_theirs",
        20,
        &[1, -1],
        "the diagonal: each side adds the same product, which cancels",
    ),
    (
        "shelter_base",
        1,
        &[1, -1],
        "both kings' shelters carry it, which cancels; the danger index reads only the middlegame part",
    ),
    (
        "space_threshold",
        0,
        &[1],
        "no set of pieces sums to 12,222, the one material that +1 would exclude",
    ),
    (
        "push_close",
        0,
        &[1, -1],
        "two kings stand at least two squares apart",
    ),
    (
        "push_close",
        1,
        &[1, -1],
        "two kings stand at least two squares apart",
    ),
    (
        "push_away",
        0,
        &[1, -1],
        "a king and a knight stand on different squares",
    ),
    (
        "krppkrp_scale",
        0,
        &[1, -1],
        "no pawn stands on its first rank",
    ),
    (
        "krppkrp_scale",
        6,
        &[1, -1],
        "a pawn on its seventh rank is passed, and the rule needs neither pawn passed",
    ),
    (
        "krppkrp_scale",
        7,
        &[1, -1],
        "no pawn stands on its eighth rank",
    ),
];

fn boards() -> Vec<Board> {
    FIXTURE
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            Board::from_fen(line.split('\t').next().expect("a FEN")).expect("a fixture FEN")
        })
        .collect()
}

/// The value and the raw evaluation of every board.
fn values(evaluator: &mut ClassicalEvaluator, boards: &[Board]) -> Vec<(i32, i32)> {
    boards
        .iter()
        .map(|board| {
            let value = evaluator.value(board).value;
            (value, evaluator.to_search_units(value))
        })
        .collect()
}

/// Whether some board's value or raw evaluation differs from `base`'s.
fn moves_a_value(
    evaluator: &mut ClassicalEvaluator,
    boards: &[Board],
    base: &[(i32, i32)],
) -> bool {
    boards.iter().zip(base).any(|(board, &expected)| {
        let value = evaluator.value(board).value;
        (value, evaluator.to_search_units(value)) != expected
    })
}

/// The changes that move no fixture value: name, index, delta.
fn unpinned(
    evaluator: &mut ClassicalEvaluator,
    boards: &[Board],
    base: &[(i32, i32)],
) -> (usize, Vec<(&'static str, usize, i32)>) {
    let mut unpinned = Vec::new();
    let mut weights = 0;
    for &(name, len) in ClassicalParams::NAMES {
        if TUNE_COORDINATES.contains(&name) || is_cell_table(name) {
            continue;
        }
        for index in 0..len {
            weights += 1;
            for delta in [1, -1] {
                let mut params = ClassicalParams::DEFAULT;
                params.set(name, index, params.get(name, index) + delta);
                evaluator.set_params(params);
                if !moves_a_value(evaluator, boards, base) {
                    unpinned.push((name, index, delta));
                }
            }
        }
    }
    evaluator.set_params(ClassicalParams::DEFAULT);
    (weights, unpinned)
}

/// A working aid, not a check: for each change the fixture does not pin,
/// the first position of `RAROG_WITNESS_FROM` whose value the change moves,
/// written as FENs to `RAROG_WITNESS_OUT`, and the changes no position
/// there pins. A row is `FEN` or `FEN<TAB>value`: the pool's table carries
/// the expected value, which the evaluation must equal, and a list of
/// positions written by hand carries none. A witness's value enters the
/// fixture from that table, never from here.
#[test]
#[ignore = "reads the candidates named by RAROG_WITNESS_FROM"]
fn find_witnesses() {
    let from_path =
        std::env::var("RAROG_WITNESS_FROM").expect("RAROG_WITNESS_FROM names the candidates");
    let out_path = std::env::var("RAROG_WITNESS_OUT").expect("RAROG_WITNESS_OUT names the output");
    let text = std::fs::read_to_string(&from_path).expect("the candidates");
    let mut evaluator = ClassicalEvaluator::default();
    let pool: Vec<(String, Board, i32)> = text
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
        .map(|line| {
            let mut fields = line.split('\t');
            let fen = fields.next().expect("a FEN").to_string();
            let board = Board::from_fen(&fen).expect("a candidate FEN");
            let ours = evaluator.value(&board).value;
            if let Some(value) = fields.next() {
                let value: i32 = value.parse().expect("an integer");
                assert_eq!(ours, value, "not the expected value at {fen}");
            }
            (fen, board, ours)
        })
        .collect();

    let boards = boards();
    let base = values(&mut evaluator, &boards);
    let (_, unpinned) = unpinned(&mut evaluator, &boards, &base);

    let mut witnesses: Vec<String> = Vec::new();
    let mut unwitnessed = Vec::new();
    for (name, index, delta) in unpinned {
        let mut params = ClassicalParams::DEFAULT;
        params.set(name, index, params.get(name, index) + delta);
        evaluator.set_params(params);
        let found = pool.iter().find(|(_, board, value)| {
            let moved = evaluator.value(board).value;
            (moved, evaluator.to_search_units(moved)) != (*value, evaluator.to_search_units(*value))
        });
        match found {
            Some((fen, _, _)) => {
                println!("{name}[{index}] {delta:+}: {fen}");
                if !witnesses.contains(fen) {
                    witnesses.push(fen.clone());
                }
            }
            None => unwitnessed.push(format!("{name}[{index}] {delta:+}")),
        }
    }
    std::fs::write(&out_path, witnesses.join("\n") + "\n").expect("write the witnesses");
    println!(
        "{} witnesses; no pool row pins: {}",
        witnesses.len(),
        unwitnessed.join(", ")
    );
}

#[test]
fn every_weight_moves_a_fixture_value_both_ways() {
    let boards = boards();
    assert_eq!(boards.len(), 6_151);
    let mut evaluator = ClassicalEvaluator::default();
    let base = values(&mut evaluator, &boards);

    let (weights, unpinned) = unpinned(&mut evaluator, &boards, &base);

    let listed = |name: &str, index: usize, delta: i32| {
        UNREACHABLE
            .iter()
            .any(|&(n, i, deltas, _)| n == name && i == index && deltas.contains(&delta))
    };
    let missing: Vec<String> = unpinned
        .iter()
        .filter(|&&(name, index, delta)| !listed(name, index, delta))
        .map(|(name, index, delta)| format!("{name}[{index}] {delta:+}"))
        .collect();
    let stale: Vec<String> = UNREACHABLE
        .iter()
        .flat_map(|&(name, index, deltas, _)| deltas.iter().map(move |&delta| (name, index, delta)))
        .filter(|entry| !unpinned.contains(entry))
        .map(|(name, index, delta)| format!("{name}[{index}] {delta:+}"))
        .collect();
    assert!(weights > 900, "{weights} weights");
    assert!(
        missing.is_empty(),
        "{} changes of {weights} weights move no fixture value:\n{}",
        missing.len(),
        missing.join("\n")
    );
    assert!(
        stale.is_empty(),
        "listed as unreachable but pinned: {}",
        stale.join(", ")
    );
}

/// Each family scale reaches its family: at 0 it moves a fixture value.
#[test]
fn every_family_scale_is_live() {
    let boards = boards();
    let mut evaluator = ClassicalEvaluator::default();
    let base = values(&mut evaluator, &boards);
    let families = ClassicalParams::DEFAULT.family_scale.len();
    let dead: Vec<usize> = (0..families)
        .filter(|&family| {
            let mut params = ClassicalParams::DEFAULT;
            params.family_scale[family] = 0;
            evaluator.set_params(params);
            !moves_a_value(&mut evaluator, &boards, &base)
        })
        .collect();
    assert_eq!(families, 13);
    assert!(
        dead.is_empty(),
        "family scales that move no fixture value: {dead:?}"
    );
}
