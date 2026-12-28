//! A build's own check of its network: over whole trees of moves, the hidden
//! layer kept by the move and the value made from it are the ones from
//! nothing. It runs on the program that ships, whose loops no test runs.

use super::thread::Refresh;
use crate::board::{Board, Color, MadeMove, PlacementChange};
use crate::eval::Evaluator;

/// The roots: castling to each side for both colours, kings about the centre
/// files, pawns taken in passing and promotions, full boards and bare ones.
const ROOTS: [&str; 6] = [
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "r3k2r/8/3n4/8/8/3N4/8/R3K2R b KQkq - 0 1",
    "8/3k4/8/2p1P3/8/8/4K3/8 w - - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1",
    "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
];

/// The positions compared, and how each perspective's sums were made there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Checked {
    pub positions: u64,
    pub moves: u64,
    pub captures: u64,
    pub castlings: u64,
    /// Rebuilt from the sums an earlier rebuild left.
    pub refreshed: u64,
    /// Rebuilt from the biases.
    pub from_biases: u64,
}

/// Why a check did not pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckFailure {
    /// The classical evaluation plays.
    NoNetwork,
    /// The kept sums, or the value from them, are not the ones from nothing.
    Differs { fen: String, what: &'static str },
    /// The trees never needed one of the ways to make the sums, so it is
    /// unproved: they were not deep enough.
    Unreached(Checked),
}

impl Evaluator {
    /// Compares the network's evaluation with the one from nothing at every
    /// position to `depth` moves from the check's roots.
    pub fn check_network(&mut self, depth: u32) -> Result<Checked, CheckFailure> {
        let mut checked = Checked::default();
        for fen in ROOTS {
            let mut board = Board::from_fen(fen).expect("the roots are valid");
            self.start_line(&board);
            self.check_position(&board)?;
            self.check_below(&mut board, depth, &mut checked)?;
        }
        let ways = [
            checked.moves,
            checked.captures,
            checked.castlings,
            checked.refreshed,
            checked.from_biases,
        ];
        if ways.contains(&0) {
            return Err(CheckFailure::Unreached(checked));
        }
        Ok(checked)
    }

    fn check_below(
        &mut self,
        board: &mut Board,
        depth: u32,
        checked: &mut Checked,
    ) -> Result<(), CheckFailure> {
        if depth == 0 {
            return Ok(());
        }
        for mv in board.generate_legal_moves() {
            let made = board.make_move_with(mv, |_| ());
            self.push_move(board, made);
            self.count_ways(board, made, checked);
            self.check_position(board)?;
            self.check_below(board, depth - 1, checked)?;
            board.unmake_move(mv);
            self.pop_move();
        }
        Ok(())
    }

    /// Counts how the coming evaluation of `board` makes its sums, the sums
    /// before `made` being computed.
    fn count_ways(&self, board: &Board, made: MadeMove, checked: &mut Checked) {
        checked.positions += 1;
        let Some(network) = &self.network else {
            return;
        };
        let change = made.change();
        for perspective in [Color::White, Color::Black] {
            let way = match network.rebuild_after(change, board, perspective) {
                Some(Refresh::Biases) => &mut checked.from_biases,
                Some(Refresh::Earlier) => &mut checked.refreshed,
                None => match change {
                    PlacementChange::Moved { .. } => &mut checked.moves,
                    PlacementChange::Took { .. } => &mut checked.captures,
                    PlacementChange::Castled { .. } => &mut checked.castlings,
                },
            };
            *way += 1;
        }
    }

    /// Evaluates `board`, where the line stands, both ways.
    fn check_position(&mut self, board: &Board) -> Result<(), CheckFailure> {
        let Some(thread) = &mut self.network else {
            return Err(CheckFailure::NoNetwork);
        };
        let value = thread.evaluate(&mut self.accumulators, board);
        // Already up to date: this only reads them.
        let kept = self.accumulators.bring_up_to_date(thread, board);
        let network = thread.network();
        let what = if kept != &network.sums(board) {
            "sums"
        } else if network.value_of_sums(kept, board) != network.value(board)
            || value != network.evaluate(board)
        {
            "value"
        } else {
            return Ok(());
        };
        let fen = board.to_fen();
        Err(CheckFailure::Differs { fen, what })
    }
}

#[cfg(test)]
mod tests;
