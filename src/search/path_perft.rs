//! Perft through the search's own move path: the move picker in its
//! stage order, the transposition-table move through the search's legality
//! test, and the search's make and unmake.
//!
//! The board's perft walks the plain legal generator, so a picker that
//! drops, repeats or invents a move would pass it and show up only as an
//! unexplained loss in games. Here every node rebuilds the board's derived
//! fields after each make and unmake, every emitted move must be legal and
//! emitted once, and the leaf count must equal the reference count.

use crate::board::{Board, Move, MoveList, Square};

use super::history::SharedHistories;
use super::movepick::{MovePicker, PickerTables};
use super::position::{NO_PIECE, Position};
use super::worker::Worker;

/// Where in the picker's order a move came from.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Source {
    TtMove,
    /// A capture before any quiet move: the good captures.
    GoodCapture,
    Quiet,
    /// A capture after a quiet move: the bad captures.
    BadCapture,
    /// Any move of a node in check.
    Evasion,
}

const SOURCES: [Source; 5] = [
    Source::TtMove,
    Source::GoodCapture,
    Source::Quiet,
    Source::BadCapture,
    Source::Evasion,
];

/// A broken picker, as the walk simulates it.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Fault {
    /// The first move of this source is lost.
    Drop(Source),
    /// The first move of this source is handed out twice.
    Repeat(Source),
    /// An illegal move is handed out before the first one of this source.
    Invent(Source),
}

/// What one walk saw, and the fault planted in it, if any.
#[derive(Default)]
struct Walk {
    /// Moves emitted per [`Source`], so a walk proves every stage was reached.
    emitted: [u64; 5],
    fault: Option<Fault>,
    planted: bool,
}

/// The state make and unmake must restore exactly, beyond what
/// [`Board::check_consistency`] rebuilds from the mailbox.
fn restorable(board: &Board) -> (u64, u8, Option<Square>, u8, u16) {
    (
        board.hash(),
        board.castling().0,
        board.ep_square(),
        board.halfmove_clock(),
        board.fullmove(),
    )
}

/// A move as the transposition table could hand the node, through the
/// search's own reading of it: none, a legal move as generated, the same
/// move re-read from its UCI text (its flags lost), or arbitrary bits, as a
/// key collision returns. Chosen from the key, so a walk reproduces exactly.
fn tt_move(pos: &Position) -> Move {
    let board = pos.board();
    let mix = board.hash().wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    let mut list = MoveList::new();
    pos.generate_all(&mut list);
    let legal = list.as_slice();
    let pick = |legal: &[Move]| legal[usize::try_from(mix >> 2).expect("32 bits") % legal.len()];
    let candidate = match mix % 4 {
        _ if legal.is_empty() => Move::NULL,
        0 => Move::NULL,
        1 => pick(legal),
        2 => Move::from_uci(&pick(legal).to_string()).expect("a generated move prints as UCI"),
        _ => Move(u16::try_from((mix >> 8) & 0xFFFF).expect("16 bits")),
    };
    if candidate.is_null() {
        candidate
    } else {
        pos.tt_move(candidate).unwrap_or(candidate)
    }
}

/// A move no position allows: one from an empty square.
fn invented(pos: &Position) -> Move {
    let empty = (0..64u32)
        .find(|&sq| pos.occupied().0 & (1u64 << sq) == 0)
        .expect("an empty square");
    let name = |sq: u32| {
        let file = char::from(b'a' + u8::try_from(sq % 8).expect("a file"));
        let rank = char::from(b'1' + u8::try_from(sq / 8).expect("a rank"));
        format!("{file}{rank}")
    };
    Move::from_uci(&format!("{}{}", name(empty), name((empty + 9) % 64))).expect("a UCI move")
}

struct Tables {
    worker: Box<Worker>,
    shared: SharedHistories,
}

fn node(
    tables: &Tables,
    pos: &mut Position,
    depth: i32,
    ply: i32,
    walk: &mut Walk,
) -> Result<u64, String> {
    if depth == 0 {
        return Ok(1);
    }
    let sentinel = &tables.shared.continuation_history(0, 0)[NO_PIECE][0];
    let picker_tables = PickerTables {
        main_history: &tables.worker.main_history,
        low_ply_history: &tables.worker.low_ply_history,
        capture_history: &tables.worker.capture_history,
        shared: &tables.shared,
    };
    let tt = tt_move(pos);
    let in_check = pos.checkers().any();
    let tt_legal = !tt.is_null() && pos.legal(tt);
    let mut picker = MovePicker::new(pos, tt, tt_legal, depth, [sentinel; 6], ply);
    let mut first = true;
    let mut quiet_seen = false;
    let mut seen = Vec::new();
    let mut leaves = 0;
    let mut queue: Vec<Move> = Vec::new();
    loop {
        let m = match queue.pop() {
            Some(m) => m,
            None => {
                let m = picker.next_move(pos, &picker_tables);
                if m.is_null() {
                    break;
                }
                m
            }
        };
        let source = if in_check {
            Source::Evasion
        } else if first && m == tt && !tt.is_null() {
            Source::TtMove
        } else if pos.capture_stage(m) {
            if quiet_seen {
                Source::BadCapture
            } else {
                Source::GoodCapture
            }
        } else {
            quiet_seen = true;
            Source::Quiet
        };
        first = false;

        if !walk.planted {
            match walk.fault {
                Some(Fault::Drop(s)) if s == source => {
                    walk.planted = true;
                    continue;
                }
                Some(Fault::Repeat(s)) if s == source => {
                    walk.planted = true;
                    queue.push(m);
                }
                Some(Fault::Invent(s)) if s == source => {
                    walk.planted = true;
                    queue.push(m);
                    queue.push(invented(pos));
                    continue;
                }
                _ => {}
            }
        }

        if !pos.legal(m) {
            return Err(format!(
                "{}: {m} from {source:?} is not legal",
                pos.board().to_fen()
            ));
        }
        if seen.contains(&m) {
            return Err(format!(
                "{}: {m} emitted twice, again from {source:?}",
                pos.board().to_fen()
            ));
        }
        seen.push(m);
        walk.emitted[source as usize] += 1;

        let before = restorable(pos.board());
        let gives_check = pos.gives_check(m);
        pos.do_move(m, gives_check);
        if let Err(err) = pos.board().check_consistency() {
            pos.undo_move(m);
            return Err(format!("{}: after making {m}: {err}", pos.board().to_fen()));
        }
        let below = node(tables, pos, depth - 1, ply + 1, walk);
        pos.undo_move(m);
        let below = below?;
        if let Err(err) = pos.board().check_consistency() {
            return Err(format!(
                "{}: after unmaking {m}: {err}",
                pos.board().to_fen()
            ));
        }
        if restorable(pos.board()) != before {
            return Err(format!(
                "{}: unmaking {m} did not restore the position",
                pos.board().to_fen()
            ));
        }
        leaves += below;
    }
    Ok(leaves)
}

fn search_path_perft(fen: &str, depth: i32, walk: &mut Walk) -> Result<u64, String> {
    let tables = Tables {
        worker: Box::new(Worker::new(0, 0, 1, true)),
        shared: SharedHistories::new(1),
    };
    let mut board = Board::from_fen(fen).map_err(|err| format!("{fen}: {err}"))?;
    board.reserve_history(64);
    board
        .check_consistency()
        .map_err(|err| format!("{fen}: at the root: {err}"))?;
    let mut pos = Position::new(board);
    node(&tables, &mut pos, depth, 0, walk)
}

const STARTPOS: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const POSITION_3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POSITION_4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POSITION_5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
const POSITION_6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

/// The standard perft positions with their published counts, shallower in a
/// debug build.
fn reference_cases() -> &'static [(&'static str, i32, u64)] {
    if cfg!(debug_assertions) {
        &[
            (STARTPOS, 3, 8_902),
            (KIWIPETE, 2, 2_039),
            (POSITION_3, 3, 2_812),
            (POSITION_4, 3, 9_467),
            (POSITION_5, 2, 1_486),
            (POSITION_6, 2, 2_079),
        ]
    } else {
        &[
            (STARTPOS, 5, 4_865_609),
            (KIWIPETE, 4, 4_085_603),
            (POSITION_3, 5, 674_624),
            (POSITION_4, 4, 422_333),
            (POSITION_5, 4, 2_103_487),
            (POSITION_6, 4, 3_894_594),
        ]
    }
}

/// Runs `body` on a thread with room for the walk's recursion in a debug
/// build.
fn on_big_stack(body: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(body)
        .expect("a test thread")
        .join()
        .expect("the walk");
}

#[test]
fn the_picker_hands_every_legal_move_exactly_once() {
    on_big_stack(|| {
        let mut emitted = [0u64; 5];
        for &(fen, depth, expected) in reference_cases() {
            let mut walk = Walk::default();
            let leaves =
                search_path_perft(fen, depth, &mut walk).unwrap_or_else(|err| panic!("{err}"));
            assert_eq!(leaves, expected, "search-path perft({depth}) of {fen}");
            for (total, count) in emitted.iter_mut().zip(walk.emitted) {
                *total += count;
            }
        }
        for source in SOURCES {
            assert!(
                emitted[source as usize] > 0,
                "no move came from {source:?}, so the walk did not test that stage"
            );
        }
    });
}

/// The planted faults: a picker that loses, repeats or invents a move of any
/// one stage fails the walk.
#[test]
fn a_move_dropped_repeated_or_invented_at_any_stage_fails_the_walk() {
    on_big_stack(|| {
        // Depth 3, so the nodes in check below the root's checks pick too.
        let (fen, depth, expected) = (KIWIPETE, 3, 97_862);
        for source in SOURCES {
            for fault in [
                Fault::Drop(source),
                Fault::Repeat(source),
                Fault::Invent(source),
            ] {
                let mut walk = Walk {
                    fault: Some(fault),
                    ..Walk::default()
                };
                let result = search_path_perft(fen, depth, &mut walk);
                assert!(walk.planted, "{fault:?}: the source emitted nothing");
                assert_ne!(result, Ok(expected), "{fault:?} went unseen");
            }
        }
    });
}
