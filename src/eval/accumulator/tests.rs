//! States kept by the move against states built from nothing, with a small
//! layer of fixed random weights over mirrored piece-square inputs.

use std::cell::Cell;

use super::*;
use crate::board::{Man, Move, Piece, Placed};

const WIDTH: usize = 8;
const INPUTS: usize = 768;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
struct Sums([i32; WIDTH]);

/// The layer, which counts its work.
struct TestLayer {
    weights: Vec<[i32; WIDTH]>,
    rebuilds: Cell<usize>,
    updates: Cell<usize>,
}

/// Repeatable random numbers.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `bound`.
    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).expect("below a usize")
    }
}

/// The input `placed` is, seen as `view` sees it: its own men first, the
/// board turned for Black, and mirrored when its king stands on files e to h.
fn input(placed: Placed, view: View) -> usize {
    let side = usize::from(placed.man.color() != view.perspective);
    let turned = match view.perspective {
        Color::White => placed.on.index(),
        Color::Black => placed.on.index() ^ 56,
    };
    let square = if on_the_right(view.king) {
        turned ^ 7
    } else {
        turned
    };
    384 * side + 64 * placed.man.piece() as usize + square
}

fn on_the_right(king: Square) -> bool {
    king.index() % 8 >= 4
}

/// The squares `perspective`'s king left and reached, if it moved.
fn king_move(change: PlacementChange, perspective: Color) -> Option<(Square, Square)> {
    let king = Man::new(perspective, Piece::King);
    let from = change.left().find(|placed| placed.man == king)?;
    let to = change.appeared().find(|placed| placed.man == king)?;
    Some((from.on, to.on))
}

impl TestLayer {
    fn new() -> Self {
        let mut random = Random(1);
        let mut weight = || i32::try_from(random.below(2_001)).expect("small") - 1_000;
        Self {
            weights: (0..INPUTS)
                .map(|_| std::array::from_fn(|_| weight()))
                .collect(),
            rebuilds: Cell::new(0),
            updates: Cell::new(0),
        }
    }

    fn add(&self, state: &mut Sums, placed: Placed, view: View, sign: i32) {
        for (sum, weight) in state.0.iter_mut().zip(self.weights[input(placed, view)]) {
            *sum += sign * weight;
        }
    }

    /// Both perspectives' states of `board` from nothing, uncounted.
    fn built_from_nothing(&self, board: &Board) -> [Sums; 2] {
        [Color::White, Color::Black].map(|perspective| self.built(board, perspective))
    }

    fn built(&self, board: &Board, perspective: Color) -> Sums {
        let view = View {
            perspective,
            king: board.king_sq(perspective),
        };
        let mut state = Sums([7; WIDTH]);
        for square in 0..64 {
            let on = Square(square);
            if let Some((color, piece)) = board.piece_at(on) {
                let man = Man::new(color, piece);
                self.add(&mut state, Placed { man, on }, view, 1);
            }
        }
        state
    }

    /// Rebuilds and updates since the last call.
    fn work(&self) -> (usize, usize) {
        (self.rebuilds.take(), self.updates.take())
    }
}

impl Transformer for TestLayer {
    type State = Sums;

    fn rebuild(&mut self, state: &mut Sums, board: &Board, perspective: Color) {
        self.rebuilds.set(self.rebuilds.get() + 1);
        *state = self.built(board, perspective);
    }

    fn update(&self, state: &mut Sums, before: &Sums, change: PlacementChange, view: View) {
        self.updates.set(self.updates.get() + 1);
        *state = *before;
        for placed in change.left() {
            self.add(state, placed, view, -1);
        }
        for placed in change.appeared() {
            self.add(state, placed, view, 1);
        }
    }

    fn forces_rebuild(&self, change: PlacementChange, perspective: Color) -> bool {
        king_move(change, perspective)
            .is_some_and(|(from, to)| on_the_right(from) != on_the_right(to))
    }
}

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap_or_else(|err| panic!("{fen}: {err}"))
}

/// A line on a board with the stack that follows it.
struct Line {
    board: Board,
    stack: AccumulatorStack<Sums>,
}

impl Line {
    fn new(layer: &mut TestLayer, fen: &str) -> Self {
        let board = board(fen);
        let mut stack = AccumulatorStack::default();
        stack.reset(&board);
        stack.rebuild(layer, &board);
        layer.work();
        Self { board, stack }
    }

    fn make(&mut self, mv: Move) -> PlacementChange {
        let made = self.board.make_move_with(mv, |_| ());
        self.stack.push(&self.board, made);
        made.change()
    }

    fn play(&mut self, moves: &[&str]) -> Vec<Move> {
        moves
            .iter()
            .map(|text| {
                let mv = self.board.parse_move(text).expect("a legal move");
                self.make(mv);
                mv
            })
            .collect()
    }

    fn unmake(&mut self, mv: Move) {
        self.board.unmake_move(mv);
        self.stack.pop();
    }

    fn check(&mut self, layer: &mut TestLayer) {
        let kept = *self.stack.bring_up_to_date(layer, &self.board);
        assert_eq!(
            kept,
            layer.built_from_nothing(&self.board),
            "{}",
            self.board.to_fen()
        );
    }
}

/// Which special king moves a walk evaluated a position after.
#[derive(Default)]
struct Seen {
    /// Crossings of the board's centre, to files a to d and to e to h.
    crossings: [u32; 2],
    /// By colour, castling to the h-side and to the a-side.
    castled: [[u32; 2]; 2],
}

impl Seen {
    fn note(&mut self, color: Color, mv: Move, change: PlacementChange) {
        let Some((from, to)) = king_move(change, color) else {
            return;
        };
        if on_the_right(from) != on_the_right(to) {
            self.crossings[usize::from(on_the_right(to))] += 1;
        }
        if mv.is_castling() {
            self.castled[color as usize][usize::from(to < from)] += 1;
        }
    }
}

/// Visits every position to `depth`, evaluating one in `one_in` of those
/// below the root.
fn visit(
    line: &mut Line,
    layer: &mut TestLayer,
    depth: u32,
    one_in: usize,
    random: &mut Random,
    seen: &mut Seen,
) {
    for mv in line.board.generate_legal_moves() {
        let change = line.make(mv);
        if random.below(one_in) == 0 {
            line.check(layer);
            seen.note(!line.board.side_to_move(), mv, change);
        }
        if depth > 1 {
            visit(line, layer, depth - 1, one_in, random, seen);
        }
        line.unmake(mv);
    }
}

/// Castling to each side for both colours, and kings about the centre files.
const KING_WALKS: [&str; 3] = [
    "r3k2r/8/3n4/8/8/3N4/8/R3K2R w KQkq - 0 1",
    "8/3k4/8/2p1P3/8/8/4K3/8 w - - 0 1",
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
];

/// Whatever is evaluated on the way and whatever is passed over, a kept state
/// is the one built from nothing.
#[test]
fn a_state_kept_by_the_move_is_the_one_built_from_nothing() {
    let mut layer = TestLayer::new();
    for one_in in [1, 5] {
        let mut seen = Seen::default();
        let mut random = Random(2);
        for (fen, depth) in KING_WALKS.into_iter().zip([3, 4, 2]) {
            let mut line = Line::new(&mut layer, fen);
            visit(&mut line, &mut layer, depth, one_in, &mut random, &mut seen);
            assert_eq!(line.stack.depth(), 0);
        }
        assert!(seen.crossings.iter().all(|&n| n > 100), "crossings");
        assert!(
            seen.castled.as_flattened().iter().all(|&n| n > 0),
            "castled"
        );
    }
}

/// The work of an evaluation: each ply once for each perspective, kept for
/// the next one, and a rebuild of the top alone for the king that crossed.
#[test]
fn an_evaluation_computes_each_ply_once_and_rebuilds_only_after_a_crossing() {
    let mut layer = TestLayer::new();
    let mut line = Line::new(&mut layer, KING_WALKS[1]);
    let moves = line.play(&["e2f2", "d7c7", "f2f3", "c7c6"]);
    line.check(&mut layer);
    assert_eq!(layer.work(), (0, 8), "four plies from the root's states");
    line.unmake(moves[3]);
    line.check(&mut layer);
    assert_eq!(layer.work(), (0, 0), "the ply below is already computed");

    line.play(&["c5c4", "f3e3", "c4c3", "e3d3", "c3c2"]);
    line.check(&mut layer);
    assert_eq!(
        layer.work(),
        (1, 5),
        "White's king crossed, Black's did not"
    );
    line.play(&["d3c2"]);
    line.check(&mut layer);
    assert_eq!(layer.work(), (0, 2), "one ply from the rebuilt state");
}

/// Two threads' stacks, cloned from one, go on without disturbing each other.
#[test]
fn cloned_stacks_do_not_disturb_each_other() {
    let mut layer = TestLayer::new();
    let mut first = Line::new(&mut layer, KING_WALKS[0]);
    first.play(&["e1c1", "e8g8"]);
    let mut second = Line {
        board: first.board.clone(),
        stack: first.stack.clone(),
    };
    first.play(&["c1b1", "a8a1"]);
    second.play(&["d3e5", "d6b5", "e5f7"]);
    second.check(&mut layer);
    first.check(&mut layer);
    second.check(&mut layer);
    assert_eq!((first.stack.depth(), second.stack.depth()), (4, 5));
}
