//! The sums kept by the move and by the refreshes against the sums from
//! nothing, over whole trees of moves.

use super::super::tests::dense;
use super::super::{Network, WIDTH, fixtures::fixtures};
use super::*;
use crate::board::Move;

/// A line of moves, and a network that follows it.
struct Line<const W: usize> {
    board: Board,
    sums: AccumulatorStack<Layer<W>>,
    thread: ThreadNetwork<W>,
}

/// When a walk evaluates, and from what.
#[derive(Copy, Clone, Debug)]
enum Evaluate {
    /// At every position, from the sums of the one before.
    Always,
    /// At about one position in five, across the moves passed over.
    Sometimes,
    /// At every position, with every sum forgotten first.
    Refreshed,
}

/// What a walk evaluated a position after or from.
#[derive(Debug, Default)]
struct Seen {
    quiets: u32,
    captures: u32,
    in_passing: u32,
    promotions: u32,
    capturing_promotions: u32,
    /// By colour, to the h-side and to the a-side.
    castled: [[u32; 2]; 2],
    /// A king's crossings of the board's centre, to files a to d and e to h.
    crossings: [u32; 2],
    /// Rebuilds from an earlier refresh, and from nothing.
    refreshes: [u32; 2],
}

impl Seen {
    fn note(&mut self, mv: Move, change: PlacementChange, mover: Color) {
        let kind = match (change, mv.is_promotion()) {
            (PlacementChange::Moved { .. }, false) => &mut self.quiets,
            (PlacementChange::Moved { .. }, true) => &mut self.promotions,
            (PlacementChange::Took { .. }, true) => &mut self.capturing_promotions,
            (PlacementChange::Took { .. }, false) if mv.is_en_passant() => &mut self.in_passing,
            (PlacementChange::Took { .. }, false) => &mut self.captures,
            (
                PlacementChange::Castled {
                    king_from, king_to, ..
                },
                _,
            ) => &mut self.castled[mover as usize][usize::from(king_to < king_from)],
        };
        *kind += 1;
        let king = Man::new(mover, Piece::King);
        let from = change.left().find(|placed| placed.man == king);
        let to = change.appeared().find(|placed| placed.man == king);
        if let (Some(from), Some(to)) = (from, to)
            && on_files_e_to_h(from.on) != on_files_e_to_h(to.on)
        {
            self.crossings[usize::from(on_files_e_to_h(to.on))] += 1;
        }
    }
}

impl<const W: usize> Line<W> {
    fn new(network: &Arc<Network<W>>, fen: &str) -> Self {
        let board = Board::from_fen(fen).unwrap_or_else(|err| panic!("{fen}: {err}"));
        let mut line = Self {
            sums: AccumulatorStack::default(),
            thread: ThreadNetwork::new(Arc::clone(network)),
            board,
        };
        line.sums.reset(&line.board);
        line.sums.rebuild(&mut line.thread, &line.board);
        line
    }

    fn make(&mut self, mv: Move) -> PlacementChange {
        let made = self.board.make_move_with(mv, |_| ());
        self.sums.push(&self.board, made);
        made.change()
    }

    fn play(&mut self, moves: &[&str]) {
        for text in moves {
            let mv = self.board.parse_move(text).expect("a legal move");
            self.make(mv);
        }
    }

    fn unmake(&mut self, mv: Move) {
        self.board.unmake_move(mv);
        self.sums.pop();
    }

    /// The refresh that a rebuild for `perspective` would start from.
    fn refreshed(&self, perspective: Color) -> &Refreshed<W> {
        let half = on_files_e_to_h(self.board.king_sq(perspective));
        &self.thread.refreshed[perspective as usize][usize::from(half)]
    }

    /// The sums and the value are the ones from nothing.
    fn check(&mut self) {
        let network = Arc::clone(&self.thread.network);
        let (board, fen) = (&self.board, self.board.to_fen());
        let sums = self.sums.bring_up_to_date(&mut self.thread, board);
        assert!(sums == &network.sums(board), "the sums of {fen}");
        let value = network.value_of_sums(sums, board);
        assert_eq!(value, network.value(board), "the value of {fen}");
    }

    fn visit(&mut self, depth: u32, evaluate: Evaluate, seen: &mut Seen) {
        for mv in self.board.generate_legal_moves() {
            let change = self.make(mv);
            let evaluated = match evaluate {
                Evaluate::Always => true,
                Evaluate::Sometimes => self.board.hash().is_multiple_of(5),
                Evaluate::Refreshed => {
                    for perspective in [Color::White, Color::Black] {
                        let differ = self.refreshed(perspective).men_that_differ(&self.board);
                        let from_nothing = differ >= self.board.occupied_count();
                        seen.refreshes[usize::from(from_nothing)] += 1;
                    }
                    self.sums.forget_states();
                    true
                }
            };
            if evaluated {
                self.check();
                seen.note(mv, change, !self.board.side_to_move());
            }
            if depth > 1 {
                self.visit(depth - 1, evaluate, seen);
            }
            self.unmake(mv);
        }
    }
}

/// Castling to each side for both colours; kings about the centre files, in a
/// full board and in a bare one; promotions; pawns taken in passing.
const WALKS: [(&str, u32); 5] = [
    ("r3k2r/8/3n4/8/8/3N4/8/R3K2R w KQkq - 0 1", 2),
    ("8/3k4/8/2p1P3/8/8/4K3/8 w - - 0 1", 3),
    (
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        2,
    ),
    ("n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1", 2),
    ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 3),
];

/// Walks the trees `deeper` plies past their own depth with one network.
fn walk<const W: usize>(network: &Arc<Network<W>>, evaluate: Evaluate, deeper: u32) -> Seen {
    let mut seen = Seen::default();
    for (fen, depth) in WALKS {
        let mut line = Line::new(network, fen);
        line.check();
        line.visit(depth + deeper, evaluate, &mut seen);
        assert_eq!(line.sums.depth(), 0);
        line.check();
    }
    seen
}

fn assert_every_move_was_seen(seen: &Seen, evaluate: Evaluate) {
    let castled = seen.castled.as_flattened();
    let kinds = [
        seen.quiets,
        seen.captures,
        seen.in_passing,
        seen.promotions,
        seen.capturing_promotions,
    ];
    assert!(
        kinds
            .iter()
            .chain(castled)
            .chain(&seen.crossings)
            .all(|&n| n > 0),
        "{evaluate:?}: {seen:?}"
    );
}

/// Whatever is evaluated on the way, a kept sum is the one from nothing: for
/// a network with small output weights and one with large, and at this
/// build's width.
#[test]
fn sums_kept_by_the_move_are_the_ones_from_nothing() {
    for fixture in &fixtures()[..2] {
        let network = Network::<32>::read(&fixture.file).expect(&fixture.name);
        for evaluate in [Evaluate::Always, Evaluate::Sometimes] {
            assert_every_move_was_seen(&walk(&network, evaluate, 1), evaluate);
        }
    }
    let network = Network::<WIDTH>::read(&dense(WIDTH)).expect("a network");
    let evaluate = Evaluate::Always;
    assert_every_move_was_seen(&walk(&network, evaluate, 0), evaluate);
}

/// The same with every evaluation rebuilt, both from an earlier refresh and
/// from nothing.
#[test]
fn refreshed_sums_are_the_ones_from_nothing() {
    for fixture in &fixtures()[..2] {
        let network = Network::<32>::read(&fixture.file).expect(&fixture.name);
        let seen = walk(&network, Evaluate::Refreshed, 1);
        assert_every_move_was_seen(&seen, Evaluate::Refreshed);
        assert!(seen.refreshes.iter().all(|&n| n > 100), "{seen:?}");
    }
}

/// Hundreds of positions with White's king on the other half leave the first
/// refresh as it was, and the king that comes back starts from it.
#[test]
fn a_refresh_is_used_again_after_many_unrelated_positions() {
    let fixture = &fixtures()[0];
    let network = Network::<32>::read(&fixture.file).expect(&fixture.name);
    let mut line = Line::new(&network, "4k3/pppppppp/8/8/8/8/PPPPPPPP/3K4 w - - 0 1");
    line.play(&["d1e1", "e8f8", "e1f1", "f8e8"]);
    let mut seen = Seen::default();
    line.visit(2, Evaluate::Refreshed, &mut seen);
    assert!(seen.quiets > 200, "{seen:?}");

    line.play(&["f1e1", "a7a6", "e1d1"]);
    let refreshed = line.refreshed(Color::White);
    assert_eq!(refreshed.men_that_differ(&line.board), 2, "a pawn's move");
    line.check();
}
