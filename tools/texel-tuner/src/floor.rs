//! The cell floor: which weights too few fit rows reach to be fitted.
//!
//! A table of several thousand cells has some that a handful of games decide.
//! Such a cell stays at zero, where it says nothing.

use std::collections::{BTreeSet, HashSet};

use rarog::board::Board;
use rarog::eval::classical::trace::CONSTANT;
use rarog::eval::classical::{ClassicalEvaluator, ClassicalParams, EvalPath};

use crate::rows::{RawRow, par_chunks};

/// A cell reached by fewer rows, or by the rows of fewer games, is thin.
pub const MIN_ROWS: usize = 2000;
pub const MIN_STARTS: usize = 1000;

/// What reaches one cell. The games are counted up to [`MIN_STARTS`], so the
/// count stays small whatever the rows.
#[derive(Clone, Default)]
struct Reach {
    rows: usize,
    starts: HashSet<u64>,
}

impl Reach {
    fn add_start(&mut self, start: u64) {
        if self.starts.len() < MIN_STARTS {
            self.starts.insert(start);
        }
    }
}

/// The weights of `cells` (flat indices) that are thin on `rows`, traced at
/// `params`. A row reaches a cell when one of its terms carries it, whether or
/// not the two sides' terms cancel; rows in check and rows in a specialised
/// ending, which no fit reads, reach none.
pub fn thin(rows: &[RawRow], params: &ClassicalParams, cells: &[usize]) -> BTreeSet<usize> {
    let mut place = vec![usize::MAX; ClassicalParams::FLAT_SIZE];
    for (index, &flat) in cells.iter().enumerate() {
        place[flat] = index;
    }
    let parts = par_chunks(rows, |part| {
        let mut evaluator = ClassicalEvaluator::with_params(params.clone());
        let mut reach = vec![Reach::default(); cells.len()];
        let mut last_row = vec![usize::MAX; cells.len()];
        for (number, row) in part.iter().enumerate() {
            let board = Board::from_fen(&row.fen).expect("a position");
            if board.is_in_check() {
                continue;
            }
            let trace = evaluator.trace(&board);
            if trace.path == Some(EvalPath::Endgame) {
                continue;
            }
            for term in &trace.terms {
                if term.slot == CONSTANT || term.coef == 0.0 {
                    continue;
                }
                let cell = place[usize::from(term.slot)];
                if cell == usize::MAX || last_row[cell] == number {
                    continue;
                }
                last_row[cell] = number;
                reach[cell].rows += 1;
                reach[cell].add_start(row.cluster);
            }
        }
        reach
    });
    let mut total = vec![Reach::default(); cells.len()];
    for part in parts {
        for (all, one) in total.iter_mut().zip(part) {
            all.rows += one.rows;
            for start in one.starts {
                all.add_start(start);
            }
        }
    }
    cells
        .iter()
        .zip(&total)
        .filter(|(_, reach)| reach.rows < MIN_ROWS || reach.starts.len() < MIN_STARTS)
        .map(|(&flat, _)| flat)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::field_slots;

    /// White's knight on `square` in `rows` rows of `starts` games; each other
    /// man stands where the counted tables do not look.
    fn rows(square: &str, rows: usize, starts: usize) -> Vec<RawRow> {
        let fen = match square {
            "a1" => "4k3/pppp4/8/8/8/8/PPPP4/N3K3 w - - 0 1",
            "b1" => "4k3/pppp4/8/8/8/8/PPPP4/1N2K3 w - - 0 1",
            "d1" => "4k3/pppp4/8/8/8/8/PPPP4/3NK3 w - - 0 1",
            other => panic!("{other}"),
        };
        (0..rows)
            .map(|i| RawRow {
                fen: fen.to_string(),
                result: 0.5,
                group: None,
                cluster: (i % starts) as u64,
            })
            .collect()
    }

    /// A cell needs both counts: one row or one game short, it is thin, as is
    /// a cell nothing reaches.
    #[test]
    fn a_cell_needs_enough_rows_and_enough_games() {
        let mut all = rows("a1", MIN_ROWS, MIN_STARTS);
        all.extend(rows("b1", MIN_ROWS - 1, MIN_STARTS));
        all.extend(rows("d1", 2 * MIN_ROWS, MIN_STARTS - 1));
        let cells: Vec<usize> = field_slots("psq_knight_mg").expect("a field").collect();
        let thin = thin(&all, &ClassicalParams::DEFAULT, &cells);
        // Of the table's first rank only a1 is fitted.
        let first = cells[0];
        assert!(!thin.contains(&first));
        assert!(thin.contains(&(first + 1)) && thin.contains(&(first + 3)));
        assert_eq!(thin.len(), cells.len() - 1);
    }
}
