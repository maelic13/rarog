//! The hidden-layer sums of an evaluation network, kept from move to move.
//!
//! Each perspective's sum depends only on where the men stand, and a move
//! changes a few of them. The search pushes what each move changed and pops
//! it with the unmake; the sums themselves are brought up to date only when
//! an evaluation asks.

use crate::board::{Board, Color, MadeMove, PlacementChange, Square};
use crate::search::worker::STACK_SIZE;

/// One side's view of the board.
#[derive(Copy, Clone, Debug)]
pub struct View {
    pub perspective: Color,
    /// Where the perspective's own king stands in the position evaluated, also
    /// for a change made some moves before it. Only the half of the board it
    /// lies on may be read: that half was the same then, as a crossing forces
    /// a rebuild, and the square may not have been.
    pub king: Square,
}

impl View {
    #[inline]
    pub fn of(board: &Board, perspective: Color) -> Self {
        Self {
            perspective,
            king: board.king_sq(perspective),
        }
    }
}

/// Computes one perspective's state, from nothing or from the state one move
/// earlier.
pub trait Transformer {
    type State;

    /// Writes the state of `board`, whatever `state` held.
    fn rebuild(&mut self, state: &mut Self::State, board: &Board, perspective: Color);

    /// Writes the state after `change` from the state before it. The change
    /// is never one that [`Self::forces_rebuild`].
    fn update(
        &self,
        state: &mut Self::State,
        before: &Self::State,
        change: PlacementChange,
        view: View,
    );

    /// Whether `change` alters what the perspective's inputs mean, as its own
    /// king's crossing to the board's other half does with mirrored inputs.
    fn forces_rebuild(&self, change: PlacementChange, perspective: Color) -> bool;
}

/// The perspectives whose state is computed, a bit each.
#[derive(Copy, Clone)]
struct Computed(u8);

impl Computed {
    const NEITHER: Self = Self(0);

    #[inline(always)]
    fn has(self, perspective: Color) -> bool {
        self.0 & 1 << perspective as u8 != 0
    }

    #[inline(always)]
    fn insert(&mut self, perspective: Color) {
        self.0 |= 1 << perspective as u8;
    }
}

/// What is known of one position of the line. Kept apart from the states, so
/// a push writes these eight bytes and touches no state.
#[derive(Copy, Clone)]
#[repr(align(8))]
struct Entry {
    /// The move that led here; `None` at the root.
    made: Option<MadeMove>,
    computed: Computed,
}

const _: () = assert!(size_of::<Entry>() == 8);

/// A `u8` counts the entries, so it cannot index past them.
const _: () = assert!(STACK_SIZE == 1 << u8::BITS);

impl Entry {
    const ROOT: Self = Self {
        made: None,
        computed: Computed::NEITHER,
    };
}

/// The line from the search's root to its current node, with a state for each
/// position and perspective.
#[derive(Clone)]
pub struct AccumulatorStack<S> {
    entries: Box<[Entry; STACK_SIZE]>,
    /// By entry, White's and Black's.
    states: Box<[[S; 2]]>,
    /// The current position's entry.
    top: u8,
    /// By entry, the placement it stands for, by which a debug build finds a
    /// push or a pop left out.
    #[cfg(debug_assertions)]
    placements: Box<[Option<u64>; STACK_SIZE]>,
}

impl<S: Clone + Default> Default for AccumulatorStack<S> {
    fn default() -> Self {
        Self {
            entries: Box::new([Entry::ROOT; STACK_SIZE]),
            states: vec![<[S; 2]>::default(); STACK_SIZE].into_boxed_slice(),
            top: 0,
            #[cfg(debug_assertions)]
            placements: Box::new([None; STACK_SIZE]),
        }
    }
}

impl<S> AccumulatorStack<S> {
    pub const BYTES: usize = STACK_SIZE * (size_of::<Entry>() + size_of::<[S; 2]>());

    /// Starts a line at `root`, with no state computed.
    pub fn reset(&mut self, root: &Board) {
        self.top = 0;
        self.entries[0] = Entry::ROOT;
        #[cfg(debug_assertions)]
        {
            self.placements[0] = Some(root.placement_key());
        }
        #[cfg(not(debug_assertions))]
        let _ = root;
    }

    /// Computes the states of `board`, the current position, anew. A search
    /// does it at its root, which often takes its evaluation from the table:
    /// the lines below it would then find nothing to start from.
    pub fn rebuild<T: Transformer<State = S>>(&mut self, transformer: &mut T, board: &Board) {
        #[cfg(debug_assertions)]
        self.assert_stands_at(board);
        for perspective in [Color::White, Color::Black] {
            crate::diag_count!(network_rebuilds_root);
            self.rebuild_top(transformer, board, perspective);
        }
    }

    /// Forgets every state, as a change of what computes them asks. The line
    /// stays.
    pub fn forget_states(&mut self) {
        for entry in self.entries.iter_mut() {
            entry.computed = Computed::NEITHER;
        }
    }

    /// Follows the search into `board`, the position `made` has just led to.
    #[inline(always)]
    pub fn push(&mut self, board: &Board, made: MadeMove) {
        #[cfg(debug_assertions)]
        assert_eq!(
            self.placements[self.depth()],
            Some(board.placement_key_before()),
            "{made:?} was made from another position than the stack's top"
        );
        #[cfg(not(debug_assertions))]
        let _ = board;
        self.top += 1;
        self.entries[self.depth()] = Entry {
            made: Some(made),
            computed: Computed::NEITHER,
        };
        #[cfg(debug_assertions)]
        {
            self.placements[self.depth()] = Some(board.placement_key());
        }
    }

    /// Goes back with the search to the position before the last pushed move.
    #[inline(always)]
    pub fn pop(&mut self) {
        debug_assert!(self.top > 0, "no move to go back over");
        self.top -= 1;
    }

    /// Moves from the root to the current position, null moves aside.
    #[inline(always)]
    pub fn depth(&self) -> usize {
        usize::from(self.top)
    }

    #[cfg(debug_assertions)]
    pub fn assert_stands_at(&self, board: &Board) {
        assert_eq!(
            self.placements[self.depth()],
            Some(board.placement_key()),
            "the stack's top is not the position {}",
            board.to_fen()
        );
    }

    /// The states of `board`, the current position, White's and Black's.
    /// Each is updated from the nearest computed one below, and every state
    /// on the way is kept for the positions beside this one.
    pub fn bring_up_to_date<T: Transformer<State = S>>(
        &mut self,
        transformer: &mut T,
        board: &Board,
    ) -> &[S; 2] {
        #[cfg(debug_assertions)]
        self.assert_stands_at(board);
        for perspective in [Color::White, Color::Black] {
            match self.nearest_computed(transformer, perspective) {
                Some(base) => {
                    self.update_from(transformer, base, View::of(board, perspective));
                }
                None => self.rebuild_top(transformer, board, perspective),
            }
        }
        &self.states[self.depth()]
    }

    /// The highest entry with this perspective's state, if every change above
    /// it can be applied to that state.
    #[inline]
    fn nearest_computed<T: Transformer<State = S>>(
        &self,
        transformer: &T,
        perspective: Color,
    ) -> Option<usize> {
        for (at, entry) in self.entries[..=self.depth()].iter().enumerate().rev() {
            if entry.computed.has(perspective) {
                return Some(at);
            }
            let Some(made) = entry.made else { break };
            if transformer.forces_rebuild(made.change(), perspective) {
                crate::diag_count!(network_rebuilds_crossed);
                return None;
            }
        }
        crate::diag_count!(network_rebuilds_nothing_below);
        None
    }

    #[inline]
    fn update_from<T: Transformer<State = S>>(&mut self, transformer: &T, base: usize, view: View) {
        let side = view.perspective as usize;
        for at in base + 1..=self.depth() {
            let entry = &mut self.entries[at];
            let made = entry.made;
            let change = made
                .expect("a move led to every entry but the root")
                .change();
            let (below, above) = self.states.split_at_mut(at);
            transformer.update(&mut above[0][side], &below[at - 1][side], change, view);
            entry.computed.insert(view.perspective);
        }
    }

    #[inline]
    fn rebuild_top<T: Transformer<State = S>>(
        &mut self,
        transformer: &mut T,
        board: &Board,
        perspective: Color,
    ) {
        let top = self.depth();
        let state = &mut self.states[top][perspective as usize];
        transformer.rebuild(state, board, perspective);
        self.entries[top].computed.insert(perspective);
    }
}

#[cfg(test)]
mod tests;
