//! What one search thread keeps of the network it evaluates with: the sums
//! of the last positions rebuilt, from which the next rebuild starts.

use std::mem;
use std::sync::Arc;

use super::{Layer, Network, on_files_e_to_h};
use crate::board::{Bitboard, Board, Color, Man, Piece, Placed, PlacementChange, Square};
use crate::eval::accumulator::{AccumulatorStack, Transformer, View};

/// The squares of each man: by colour, by type.
type Men = [[Bitboard; 6]; 2];

/// Where a rebuild starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// From the sums an earlier rebuild left.
    Earlier,
    /// From the biases, with every man to add.
    Biases,
}

/// The sums of one placement of the men.
#[derive(Clone)]
struct Refreshed<const W: usize> {
    sums: Layer<W>,
    men: Men,
}

impl<const W: usize> Refreshed<W> {
    /// An empty board's.
    fn new(network: &Network<W>) -> Self {
        Self {
            sums: network.hidden_biases.clone(),
            men: Men::default(),
        }
    }

    /// The men by which this placement and `board`'s differ, one that moved
    /// counted twice.
    fn men_that_differ(&self, board: &Board) -> u32 {
        men_of(board)
            .as_flattened()
            .iter()
            .zip(self.men.as_flattened())
            .map(|(&now, &held)| (now ^ held).count())
            .sum()
    }

    /// Where these sums are brought to `board`'s from: from themselves only if
    /// that is less work.
    fn refresh_to(&self, board: &Board) -> Refresh {
        if self.men_that_differ(board) < board.occupied_count() {
            Refresh::Earlier
        } else {
            Refresh::Biases
        }
    }

    /// Makes these sums `board`'s.
    fn bring_to(&mut self, network: &Network<W>, board: &Board, view: View) {
        crate::diag_add!(
            network_rebuild_men_differed,
            u64::from(self.men_that_differ(board))
        );
        crate::diag_add!(
            network_rebuild_men_on_board,
            u64::from(board.occupied_count())
        );
        if self.refresh_to(board) == Refresh::Biases {
            crate::diag_count!(network_rebuilds_from_biases);
            self.sums.0 = network.hidden_biases.0;
            self.men = Men::default();
        }
        for color in [Color::White, Color::Black] {
            for piece in Piece::ALL {
                let man = Man::new(color, piece);
                let now = board.pieces(color, piece);
                let held = mem::replace(&mut self.men[color as usize][piece as usize], now);
                for on in now & !held {
                    self.sums.add_man(network.weights(view, Placed { man, on }));
                }
                for on in held & !now {
                    self.sums
                        .take_man(network.weights(view, Placed { man, on }));
                }
            }
        }
    }
}

fn men_of(board: &Board) -> Men {
    [Color::White, Color::Black].map(|color| Piece::ALL.map(|piece| board.pieces(color, piece)))
}

/// A network as one thread evaluates with it. The weights are every thread's;
/// the rest is its own, and depends on the network alone.
#[derive(Clone)]
pub struct ThreadNetwork<const W: usize> {
    network: Arc<Network<W>>,
    /// By perspective, then by the half of the board its king stands on,
    /// which decides what the inputs mean.
    refreshed: Box<[[Refreshed<W>; 2]; 2]>,
}

impl<const W: usize> ThreadNetwork<W> {
    pub const REFRESHED_BYTES: usize = size_of::<[[Refreshed<W>; 2]; 2]>();

    pub fn new(network: Arc<Network<W>>) -> Self {
        let halves = || std::array::from_fn(|_| Refreshed::new(&network));
        Self {
            refreshed: Box::new([halves(), halves()]),
            network,
        }
    }

    pub fn network(&self) -> &Network<W> {
        &self.network
    }

    /// How `perspective`'s sums of `board` would be rebuilt after `change` led
    /// to it, if they would be.
    pub fn rebuild_after(
        &self,
        change: PlacementChange,
        board: &Board,
        perspective: Color,
    ) -> Option<Refresh> {
        self.forces_rebuild(change, perspective).then(|| {
            self.refreshed(View::of(board, perspective))
                .refresh_to(board)
        })
    }

    fn refreshed(&self, view: View) -> &Refreshed<W> {
        &self.refreshed[view.perspective as usize][usize::from(on_files_e_to_h(view.king))]
    }

    /// Keeps `board`'s sums with the last neuron one off, as a fault in the
    /// loops would.
    #[cfg(test)]
    pub(super) fn damage(&mut self, board: &Board) {
        for perspective in [Color::White, Color::Black] {
            self.rebuild(&mut Layer::default(), board, perspective);
        }
        for refreshed in self.refreshed.as_flattened_mut() {
            refreshed.sums.0[W - 1] += 1;
        }
    }

    /// The value of `board`, the position `line` stands at, for the side to
    /// move. Never inlined: the classical evaluation has the same callers, and
    /// would pay for this one's stack frame at every call.
    #[inline(never)]
    pub fn evaluate(&mut self, line: &mut AccumulatorStack<Layer<W>>, board: &Board) -> i32 {
        crate::diag_count!(network_evaluations);
        let sums = line.bring_up_to_date(self, board);
        self.network.evaluate_sums(sums, board)
    }
}

impl<const W: usize> Transformer for ThreadNetwork<W> {
    type State = Layer<W>;

    /// Ends with a copy: the sums kept here serve later rebuilds, and the
    /// line's own are written over as the search goes on.
    fn rebuild(&mut self, state: &mut Layer<W>, board: &Board, perspective: Color) {
        let view = View::of(board, perspective);
        let halves = &mut self.refreshed[perspective as usize];
        let refreshed = &mut halves[usize::from(on_files_e_to_h(view.king))];
        refreshed.bring_to(&self.network, board, view);
        state.0 = refreshed.sums.0;
    }

    #[inline]
    fn update(&self, state: &mut Layer<W>, before: &Layer<W>, change: PlacementChange, view: View) {
        let weights = |placed| self.network.weights(view, placed);
        crate::diag_add!(
            network_moves_applied_white,
            u64::from(view.perspective == Color::White)
        );
        crate::diag_add!(
            network_moves_applied_black,
            u64::from(view.perspective == Color::Black)
        );
        match change {
            PlacementChange::Moved { left, appeared } => {
                state.after_move(before, weights(appeared), weights(left));
            }
            PlacementChange::Took {
                left,
                taken,
                appeared,
            } => {
                let left = [weights(left), weights(taken)];
                state.after_capture(before, weights(appeared), left);
            }
            PlacementChange::Castled {
                color,
                king_from,
                king_to,
                rook_from,
                rook_to,
            } => {
                let king_and_rook = |king: Square, rook: Square| {
                    let king_man = Man::new(color, Piece::King);
                    let rook_man = Man::new(color, Piece::Rook);
                    [(king_man, king), (rook_man, rook)]
                        .map(|(man, on)| weights(Placed { man, on }))
                };
                let appeared = king_and_rook(king_to, rook_to);
                state.after_castling(before, appeared, king_and_rook(king_from, rook_from));
            }
        }
    }

    /// The board is mirrored by the half its king stands on. Castling moves a
    /// king too, and its change names the king's squares apart.
    #[inline]
    fn forces_rebuild(&self, change: PlacementChange, perspective: Color) -> bool {
        let own_king = Man::new(perspective, Piece::King);
        let (from, to) = match change {
            PlacementChange::Moved { left, appeared }
            | PlacementChange::Took { left, appeared, .. }
                if left.man == own_king =>
            {
                (left.on, appeared.on)
            }
            PlacementChange::Castled {
                color,
                king_from,
                king_to,
                ..
            } if color == perspective => (king_from, king_to),
            _ => return false,
        };
        on_files_e_to_h(from) != on_files_e_to_h(to)
    }
}

#[cfg(test)]
mod tests;
