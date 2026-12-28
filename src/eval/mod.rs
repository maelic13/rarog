//! Static evaluation: the network (`network`) and the stack that keeps its
//! hidden layer from move to move (`accumulator`); the classical
//! evaluation (`classical`), played without a network, and the KPK bitbase
//! its pawn endings read (`endgame`).
//!
//! `Evaluator` is what a searching thread holds: the network in use, the
//! classical evaluation's tables and lazy threshold, and in a `foreign-eval`
//! build the evaluation installed in place of both.

pub mod accumulator;
pub mod classical;
pub(crate) mod endgame;
pub mod network;

#[cfg(test)]
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

#[cfg(feature = "diag")]
use crate::board::Piece;
use crate::board::{Board, Color, GameResult, MadeMove};
use accumulator::AccumulatorStack;
use classical::ClassicalEvaluator;
use network::layer::Layer;
use network::thread::ThreadNetwork;
use network::{SharedNetwork, WIDTH};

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
    /// The engine's network. Without one, as an evaluator is made, the
    /// classical evaluation is played.
    network: Option<ThreadNetwork<WIDTH>>,
    /// The classical evaluation, with its pawn and material tables.
    classical: ClassicalEvaluator,
    /// Follows the search's line and keeps the network's hidden layer for it.
    /// Without a network no state is computed or read.
    accumulators: AccumulatorStack<Layer<WIDTH>>,
    /// The installed evaluation, read once when the evaluator is
    /// made, so a node reads a field and no shared state.
    #[cfg(feature = "foreign-eval")]
    foreign: Option<ForeignEval>,
    /// Set by a test: where each evaluation of a line with a network is
    /// compared with the network's own from nothing.
    #[cfg(test)]
    pub(crate) comparison: Option<Arc<Comparison>>,
}

/// The evaluations compared, and the ones that differed.
#[cfg(test)]
#[derive(Default)]
pub(crate) struct Comparison {
    pub compared: AtomicU64,
    pub differed: AtomicU64,
}

/// An evaluator reads the installed evaluation when it is made.
#[cfg(feature = "foreign-eval")]
impl Default for Evaluator {
    fn default() -> Self {
        Self {
            network: None,
            classical: ClassicalEvaluator::default(),
            accumulators: AccumulatorStack::default(),
            #[cfg(feature = "foreign-eval")]
            foreign: FOREIGN.get().copied(),
            #[cfg(test)]
            comparison: None,
        }
    }
}

impl Evaluator {
    /// What a thread keeps for its network, beside the weights all share.
    pub const NETWORK_BYTES: usize =
        AccumulatorStack::<Layer<WIDTH>>::BYTES + ThreadNetwork::<WIDTH>::REFRESHED_BYTES;

    /// Evaluates with `network` from now on, or without one with the
    /// classical evaluation. A caller that keeps evaluations drops them.
    pub fn set_network(&mut self, network: Option<SharedNetwork>) {
        self.network = network.map(ThreadNetwork::new);
        self.accumulators.forget_states();
    }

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

    /// Starts a search's line at `root`.
    pub fn start_line(&mut self, root: &Board) {
        self.accumulators.reset(root);
        if let Some(network) = &mut self.network {
            self.accumulators.rebuild(network, root);
        }
    }

    /// Follows the search into `board`, the position `made` has just led to. A
    /// null move is not pushed: it moves no man.
    #[inline(always)]
    pub fn push_move(&mut self, board: &Board, made: MadeMove) {
        self.accumulators.push(board, made);
    }

    /// Follows the search back over the last pushed move.
    #[inline(always)]
    pub fn pop_move(&mut self) {
        self.accumulators.pop();
    }

    /// The pushed moves not yet popped.
    pub fn line_depth(&self) -> usize {
        self.accumulators.depth()
    }

    /// [`Self::evaluate`] for the position the search's line stands at, which
    /// gives a network its hidden layer without summing it anew.
    #[inline(always)]
    pub fn evaluate_line(&mut self, board: &Board) -> i32 {
        #[cfg(debug_assertions)]
        self.accumulators.assert_stands_at(board);
        #[cfg(feature = "foreign-eval")]
        if let Some(foreign) = self.foreign {
            return foreign(board, None);
        }
        #[cfg(feature = "diag")]
        count_endgame_family(board);
        if let Some(network) = &mut self.network {
            let value = network.evaluate(&mut self.accumulators, board);
            #[cfg(test)]
            if let Some(comparison) = &self.comparison {
                let differs = value != network.network().evaluate(board);
                comparison.compared.fetch_add(1, Ordering::Relaxed);
                comparison
                    .differed
                    .fetch_add(u64::from(differs), Ordering::Relaxed);
            }
            #[cfg(not(feature = "network-beside"))]
            return value;
            #[cfg(feature = "network-beside")]
            std::hint::black_box(value);
        }
        self.classical.evaluate(board)
    }

    /// The raw evaluation of any board, from the side to move, in search
    /// units. The halfmove clock is not read: the search damps this value by
    /// the clock itself, and stores it damped under a key that varies with
    /// the clock.
    pub fn evaluate(&mut self, board: &Board) -> i32 {
        #[cfg(feature = "foreign-eval")]
        if let Some(foreign) = self.foreign {
            return foreign(board, None);
        }
        #[cfg(feature = "diag")]
        count_endgame_family(board);
        #[cfg(not(feature = "network-beside"))]
        if let Some(network) = &self.network {
            return network.network().evaluate(board);
        }
        self.classical.evaluate(board)
    }
}

/// Endgame-family occurrence in the search tree, counted at every evaluation.
/// Compiled out entirely without `--features diag`.
#[cfg(feature = "diag")]
fn count_endgame_family(board: &Board) {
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
