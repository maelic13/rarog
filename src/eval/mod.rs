//! Static evaluation: the classical evaluation (`classical`) and the KPK
//! bitbase its pawn endings read (`endgame`).
//!
//! `Evaluator` is what a searching thread holds: the evaluation's tables,
//! its lazy threshold, and in a `foreign-eval` build the evaluation
//! installed in its place.

pub mod classical;
pub(crate) mod endgame;

#[cfg(feature = "diag")]
use crate::board::Piece;
use crate::board::{Board, Color, GameResult};
use classical::ClassicalEvaluator;

/// An evaluation called in place of this one, for diagnostics, from the side
/// to move's point of view: the board, and the root's last score this search
/// in this evaluation's units, which the search does not hand over, so it
/// is always `None`.
#[cfg(feature = "foreign-eval")]
pub type ForeignEval = fn(&Board, Option<i32>) -> i32;

#[cfg(feature = "foreign-eval")]
static FOREIGN: std::sync::OnceLock<ForeignEval> = std::sync::OnceLock::new();

/// Install the evaluation every evaluator made afterwards calls.
/// False when one is installed already.
#[cfg(feature = "foreign-eval")]
pub fn install_foreign_eval(eval: ForeignEval) -> bool {
    FOREIGN.set(eval).is_ok()
}

#[derive(Clone)]
#[cfg_attr(not(feature = "foreign-eval"), derive(Default))]
pub struct Evaluator {
    /// The evaluation the engine plays, with its pawn and material tables.
    classical: ClassicalEvaluator,
    /// The installed evaluation, read once when the evaluator is
    /// made, so a node reads a field and no shared state.
    #[cfg(feature = "foreign-eval")]
    foreign: Option<ForeignEval>,
}

/// An evaluator reads the installed evaluation when it is made.
#[cfg(feature = "foreign-eval")]
impl Default for Evaluator {
    fn default() -> Self {
        Self {
            classical: ClassicalEvaluator::default(),
            #[cfg(feature = "foreign-eval")]
            foreign: FOREIGN.get().copied(),
        }
    }
}

impl Evaluator {
    /// Overrides the evaluation's lazy threshold, in its own units. Returns
    /// whether the evaluation changed, so a caller that caches raw
    /// evaluations can drop them. The search never calls it: it plays the
    /// evaluation's own threshold.
    pub fn set_lazy_margin(&mut self, margin: i32) -> bool {
        self.classical.set_lazy_threshold(margin)
    }

    pub(crate) fn clear_pawn_table(&mut self) {
        self.classical.clear();
    }

    /// The classical evaluation's weights, which a tune build's options set.
    #[cfg(all(test, feature = "tune"))]
    pub(crate) fn classical_params(&self) -> &classical::ClassicalParams {
        self.classical.params()
    }

    /// Changes the classical evaluation's weights: its tables are rebuilt
    /// and emptied.
    #[cfg(feature = "tune")]
    pub(crate) fn set_classical_params(&mut self, params: classical::ClassicalParams) {
        self.classical.set_params(params);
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

    /// The raw evaluation from the side to move, in search units. The
    /// halfmove clock is not read: the search damps this value by the clock
    /// itself, and stores it damped under a key that varies with the clock.
    pub fn evaluate(&mut self, board: &Board) -> i32 {
        #[cfg(feature = "foreign-eval")]
        if let Some(foreign) = self.foreign {
            return foreign(board, None);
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
