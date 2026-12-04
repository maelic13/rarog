//! Static evaluation: Stockfish 11's classical evaluation at halfmove clock
//! 0, written in Rarog's structure (`classical`), and the draw verdict the
//! search passes on uncorrected (`endgame`).
//!
//! `Evaluator` is what a searching thread holds: the evaluation's tables,
//! the lazy threshold the search sets, and in the diagnostic bridge's build
//! a foreign evaluation installed in its place.

pub mod classical;
pub(crate) mod endgame;

#[cfg(feature = "diag")]
use crate::board::Piece;
use crate::board::{Board, Color, GameResult};
use classical::ClassicalEvaluator;

/// A foreign evaluation called in place of this one, from the side to
/// move's point of view: the board, and the root's last score this search
/// in this evaluation's units once a root window has returned. The
/// diagnostic bridge's hook (E.4.0.1).
#[cfg(feature = "donor-eval")]
pub type DonorEval = fn(&Board, Option<i32>) -> i32;

#[cfg(feature = "donor-eval")]
static DONOR: std::sync::OnceLock<DonorEval> = std::sync::OnceLock::new();

/// Install the foreign evaluation every evaluator made afterwards calls.
/// False when one is installed already.
#[cfg(feature = "donor-eval")]
pub fn install_donor(donor: DonorEval) -> bool {
    DONOR.set(donor).is_ok()
}

#[derive(Clone)]
#[cfg_attr(not(feature = "donor-eval"), derive(Default))]
pub struct Evaluator {
    /// The evaluation the engine plays, with its pawn and material tables.
    classical: ClassicalEvaluator,
    /// The installed foreign evaluation, read once when the evaluator is
    /// made, so a node reads a field and no shared state.
    #[cfg(feature = "donor-eval")]
    donor: Option<DonorEval>,
    #[cfg(feature = "donor-eval")]
    donor_root: Option<i32>,
}

/// The bridge's evaluator reads the installed foreign evaluation when it is
/// made.
#[cfg(feature = "donor-eval")]
impl Default for Evaluator {
    fn default() -> Self {
        Self {
            classical: ClassicalEvaluator::default(),
            #[cfg(feature = "donor-eval")]
            donor: DONOR.get().copied(),
            #[cfg(feature = "donor-eval")]
            donor_root: None,
        }
    }
}

impl Evaluator {
    /// Override the lazy-eval margin (the search's `LazyMargin` parameter),
    /// the evaluation's lazy threshold in its own units. Returns whether the
    /// evaluation changed, so the search owner can invalidate the raw
    /// evaluations it caches. The search's default equals the evaluation's
    /// own threshold, so a fresh process's first search clears nothing.
    pub fn set_lazy_margin(&mut self, margin: i32) -> bool {
        self.classical.set_lazy_threshold(margin)
    }

    /// The root's last score this search, for a foreign evaluation whose
    /// lazy cut reads it; `None` until the search's first window returns.
    #[cfg(feature = "donor-eval")]
    pub(crate) fn set_donor_root(&mut self, score: Option<i32>) {
        self.donor_root = score;
    }

    pub(crate) fn clear_pawn_table(&mut self) {
        self.classical.clear();
    }

    /// The evaluation's tables allocated again, empty; the old ones are
    /// released first.
    pub(crate) fn reallocate_pawn_table(&mut self) {
        self.classical.reallocate();
    }

    pub fn evaluate_result(&self, result: GameResult, color: Color, ply: usize) -> i32 {
        let mate = crate::score::mate_in(ply);
        match (result, color) {
            (GameResult::WhiteCheckmates, Color::White)
            | (GameResult::BlackCheckmates, Color::Black) => mate,
            (GameResult::WhiteCheckmates, Color::Black)
            | (GameResult::BlackCheckmates, Color::White) => -mate,
            (GameResult::Stalemate, _) | (GameResult::Draw, _) => 0,
        }
    }

    /// The raw evaluation from the side to move, in Rarog's units. The
    /// halfmove clock is not read: the search stores this value in its
    /// transposition table, keyed without the clock, and damps by the clock
    /// itself.
    pub fn evaluate(&mut self, board: &Board) -> i32 {
        #[cfg(feature = "donor-eval")]
        if let Some(donor) = self.donor {
            return donor(board, self.donor_root);
        }
        // Endgame-family occurrence in the search tree, counted on every call.
        // Compiled out entirely without `--features diag`.
        #[cfg(feature = "diag")]
        {
            let counts = |c: Color| {
                [
                    board.pieces(c, Piece::Pawn).count(),
                    board.pieces(c, Piece::Knight).count(),
                    board.pieces(c, Piece::Bishop).count(),
                    board.pieces(c, Piece::Rook).count(),
                    board.pieces(c, Piece::Queen).count(),
                ]
            };
            crate::diag::record_endgame_family(counts(Color::White), counts(Color::Black));
        }
        self.classical.evaluate(board)
    }
}
