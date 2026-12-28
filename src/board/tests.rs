//! The board's own contracts: the shared facts, the emission order, the keys,
//! the exchange test and the rings.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::geometry::ray_through;
use super::moves::MoveList;
use super::state::{KEYS, REPETITION_REACH, table_key};
use super::zobrist::ZOBRIST;
use super::*;

/// Positions with castling, en passant, promotions, pins and checks.
const FENS: [&str; 8] = [
    STARTING_FEN,
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
    "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1",
    "4k3/8/8/8/8/8/4r3/4K3 w - - 0 1",
    "8/5pk1/6p1/3P3p/4P3/5K2/8/8 b - - 73 54",
];

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap_or_else(|err| panic!("{fen}: {err}"))
}

/// Calls `check` on every position below `board` to `depth`.
fn walk(board: &mut Board, depth: u32, check: &mut impl FnMut(&Board)) {
    check(board);
    if depth == 0 {
        return;
    }
    for mv in board.generate_legal_moves() {
        board.make_move(mv);
        walk(board, depth - 1, check);
        board.unmake_move(mv);
    }
}

// ---- What a position's queries share ------------------------------------------

/// The shared facts survive the children: asked before the moves and after,
/// and against a fresh board, whatever was asked in between.
#[test]
fn shared_facts_are_the_positions_own() {
    let mut positions = 0;
    for fen in FENS {
        let mut board = board(fen);
        walk(&mut board, 2, &mut |board| {
            positions += 1;
            board
                .check_consistency()
                .unwrap_or_else(|err| panic!("{}: {err}", board.to_fen()));
        });
        for mv in board.generate_legal_moves() {
            board.make_move(mv);
            let _ = (board.blockers(Color::White), board.checks_by(Piece::Queen));
            board.unmake_move(mv);
            board
                .check_consistency()
                .unwrap_or_else(|err| panic!("{fen} after taking back {mv}: {err}"));
        }
    }
    assert!(positions > 5_000, "{positions}");
}

/// A king's blockers, by walking each of the eight lines from it.
fn blockers_by_walking(board: &Board, color: Color) -> Bitboard {
    let king = board.king_sq(color);
    let mut blockers = Bitboard::EMPTY;
    for (rank_step, file_step) in [
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ] {
        let diagonal = rank_step != 0 && file_step != 0;
        let (mut rank, mut file) = (i16::from(king.0 >> 3), i16::from(king.0 & 7));
        let mut first = None;
        loop {
            rank += rank_step;
            file += file_step;
            if !(0..8).contains(&rank) || !(0..8).contains(&file) {
                break;
            }
            let sq = Square(u8::try_from(rank * 8 + file).unwrap());
            let Some((man_color, man)) = board.piece_at(sq) else {
                continue;
            };
            let slides =
                man == Piece::Queen || man == if diagonal { Piece::Bishop } else { Piece::Rook };
            let sniper = man_color != color && slides;
            match (first, sniper) {
                // Any enemy slider of the line sees through another.
                (None, true) => {}
                (None, false) => first = Some(sq),
                (Some(blocker), true) => {
                    blockers |= Bitboard::from(blocker);
                    break;
                }
                (Some(_), false) => break,
            }
        }
    }
    blockers
}

#[test]
fn blockers_match_a_walk_along_the_kings_lines() {
    let (mut found, mut behind_a_checker) = (0, 0);
    for (fen, ..) in order_rows() {
        let board = board(fen);
        for color in [Color::White, Color::Black] {
            let expected = blockers_by_walking(&board, color);
            assert_eq!(board.blockers(color), expected, "{color:?} in {fen}");
            found += expected.count();
            if color == board.side_to_move() && board.is_in_check() {
                let king = board.king_sq(color);
                behind_a_checker += u32::from(Iterator::any(&mut board.checkers(), |checker| {
                    (ray_through(king, checker) & expected).any()
                }));
            }
        }
    }
    assert!(found > 500, "{found} blockers");
    assert!(behind_a_checker > 0, "no man behind a checking slider");
}

// ---- The emission order ----------------------------------------------------------

/// Positions chosen to cover every case of the order, each with a hash of the
/// lists an independent generator of the same order gives there: `fen`, `C`
/// (not in check: captures, then quiets) or `E` (in check: the answers, then
/// an empty list), and the FNV-1a hashes of the space-separated UCI lists.
const ORDER_FIXTURE: &str = include_str!("../../tests/fixtures/move_order.tsv");

fn order_rows() -> impl Iterator<Item = (&'static str, bool, u64, u64)> {
    ORDER_FIXTURE
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 4, "malformed fixture line {line}");
            let in_check = match fields[1] {
                "E" => true,
                "C" => false,
                other => panic!("unknown kind {other} in {line}"),
            };
            let hash = |field: &str| u64::from_str_radix(field, 16).expect("hex hash");
            (fields[0], in_check, hash(fields[2]), hash(fields[3]))
        })
}

fn uci_list(moves: &MoveList) -> String {
    let texts: Vec<String> = moves.iter().map(ToString::to_string).collect();
    texts.join(" ")
}

fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The two stages of a position: the captures and the quiets, or in check
/// every answer and nothing.
fn stages(board: &Board) -> (MoveList, MoveList) {
    let (mut first, mut second) = (MoveList::new(), MoveList::new());
    if board.is_in_check() {
        board.generate_evasions(&mut first);
    } else {
        board.generate_captures(&mut first);
        board.generate_quiets(&mut second);
    }
    (first, second)
}

#[test]
fn the_emission_order_matches_the_fixture() {
    let (mut checked, mut in_check, mut failures) = (0, 0, Vec::new());
    for (fen, expected_check, first_hash, second_hash) in order_rows() {
        let board = board(fen);
        let (first, second) = stages(&board);
        let all = board.generate_legal_movelist();
        let mut joined = first.as_slice().to_vec();
        joined.extend_from_slice(second.as_slice());
        // The king's squares come from the attack map once it is known, and
        // one by one before.
        let _ = board.attacked(AttackedBy::Anything);
        let (mapped_first, mapped_second) = stages(&board);
        if board.is_in_check() != expected_check
            || fnv1a(&uci_list(&first)) != first_hash
            || fnv1a(&uci_list(&second)) != second_hash
            || all.as_slice() != joined
            || board.count_legal() != joined.len()
            || mapped_first.as_slice() != first.as_slice()
            || mapped_second.as_slice() != second.as_slice()
        {
            failures.push(fen);
        }
        checked += 1;
        in_check += usize::from(expected_check);
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} positions differ, first: {:?}",
        failures.len(),
        &failures[..failures.len().min(10)]
    );
    assert!(checked >= 2000, "fixture unexpectedly thin: {checked}");
    assert!(in_check >= 200, "fixture has few checks: {in_check}");
}

/// The capture stage holds the captures and, of a promoting push, the queen
/// alone; nothing is listed twice; every listed move is legal, and no other
/// 16 bits are.
#[test]
fn the_stages_hold_what_the_search_takes_them_to_hold() {
    let mut kinds = BTreeMap::new();
    for (fen, in_check, ..) in order_rows().step_by(35) {
        let board = board(fen);
        let (first, second) = stages(&board);
        for (list, capture_stage) in [(&first, true), (&second, false)] {
            for &mv in list {
                let expected = board.is_capture(mv) || mv.promotion() == Some(Piece::Queen);
                assert!(in_check || expected == capture_stage, "{mv} in {fen}");
                *kinds
                    .entry((format!("{:?}", mv.kind()), board.is_capture(mv)))
                    .or_insert(0) += 1;
            }
        }
        let mut listed: Vec<u16> = first.iter().chain(&second).map(|mv| mv.0).collect();
        listed.sort_unstable();
        let legal: Vec<u16> = (0..=u16::MAX)
            .filter(|&raw| board.is_legal(Move(raw)))
            .collect();
        assert_eq!(listed, legal, "{fen}");
    }
    // Normal and promotion, each with and without a capture, en passant and
    // castling.
    assert_eq!(kinds.len(), 6, "{kinds:?}");
}

#[test]
fn generators_append_to_the_list() {
    for fen in [FENS[1], FENS[6]] {
        let board = board(fen);
        let alone = board.generate_legal_movelist();
        let mut appended = MoveList::new();
        appended.push(Move::NULL);
        appended.push(Move::NULL);
        board.generate_all(&mut appended);
        assert_eq!(&appended.as_slice()[..2], &[Move::NULL, Move::NULL]);
        assert_eq!(&appended.as_slice()[2..], alone.as_slice());
    }
}

/// Prints a position's lists: `RAROG_FEN=<fen> cargo test --release
/// board::tests::print_lists -- --ignored --nocapture`.
#[test]
#[ignore = "developer tool: RAROG_FEN=<fen>"]
fn print_lists() {
    let board = board(&std::env::var("RAROG_FEN").expect("set RAROG_FEN"));
    let (first, second) = stages(&board);
    println!("{} | {}", uci_list(&first), uci_list(&second));
}

// ---- What a move changed -----------------------------------------------------

/// Every legal move's change, applied to the placement before it, gives the
/// placement after it, for each kind of move there is.
#[test]
fn a_moves_change_turns_the_placement_before_into_the_one_after() {
    fn placement(board: &Board) -> [Option<Man>; 64] {
        std::array::from_fn(|index| {
            let sq = Square(u8::try_from(index).expect("a square"));
            let (color, piece) = board.piece_at(sq)?;
            Some(Man::new(color, piece))
        })
    }
    let mut kinds = BTreeMap::new();
    for fen in FENS {
        walk(&mut board(fen), 2, &mut |position| {
            let mut position = position.clone();
            let before = placement(&position);
            for mv in position.generate_legal_moves() {
                let moved = position.code_on(mv.from_sq());
                position.make_move(mv);
                let change = position.made_move(mv, moved).change();
                let mut placement_now = before;
                for Placed { man, on } in change.left() {
                    let left = placement_now[on.index()].take();
                    assert_eq!(left, Some(man), "{mv} leaves {on} in {fen}");
                }
                for Placed { man, on } in change.appeared() {
                    let there = placement_now[on.index()].replace(man);
                    assert_eq!(there, None, "{mv} lands on {on} in {fen}");
                }
                assert_eq!(placement_now, placement(&position), "{mv} in {fen}");

                let took = matches!(change, PlacementChange::Took { .. });
                let wing = mv.is_castling().then(|| mv.to_sq() > mv.from_sq());
                let kind = (
                    format!("{:?} {:?}", mv.kind(), position.side_to_move()),
                    mv.promotion().map(Piece::promotion_char),
                    wing,
                    took,
                );
                *kinds.entry(kind).or_insert(0) += 1;
                position.unmake_move(mv);
            }
        });
    }
    // For each colour: quiet and capture, each of the four promotions with
    // and without a capture, castling to both sides and en passant.
    assert_eq!(kinds.len(), 2 * (2 + 8 + 2 + 1), "{kinds:?}");
}

// ---- Keys ----------------------------------------------------------------------------

/// A position has one key however it is reached, and the key a make reports
/// early is the one the table is then probed with.
#[test]
fn a_make_reports_the_new_key_before_it_is_done() {
    let mut twice = 0;
    for fen in FENS {
        let mut board = board(fen);
        walk(&mut board.clone(), 2, &mut |position| {
            let mut position = position.clone();
            for mv in position.generate_legal_moves() {
                let mut reported = Vec::new();
                position.make_move_with(mv, |key| reported.push(key));
                assert_eq!(reported.last(), Some(&position.key()), "{mv}");
                assert!(reported.len() <= 2);
                // Only a new en-passant square corrects the first report.
                assert_eq!(reported.len() == 2, position.ep_square().is_some(), "{mv}");
                twice += usize::from(reported.len() == 2);
                assert_eq!(
                    Board::from_fen(&position.to_fen()).unwrap().key(),
                    position.key()
                );
                position.unmake_move(mv);
            }
        });
        let before = board.key();
        if !board.is_in_check() {
            board.make_null_move();
            board.unmake_null_move();
        }
        assert_eq!(board.key(), before);
    }
    assert!(twice > 0, "no double push set an en-passant square");
}

/// The table's key is the position's up to thirteen plies, then changes once
/// in eight.
#[test]
fn the_table_key_changes_every_eight_plies_from_fourteen_on() {
    let key = 0x0123_4567_89AB_CDEF;
    let keys: Vec<u64> = (0..=100).map(|clock| table_key(key, clock)).collect();
    assert!(keys[..14].iter().all(|&k| k == key));
    for clock in 14..100 {
        let same_step = (clock - 14) / 8 == (clock + 1 - 14) / 8;
        assert_eq!(keys[clock] == keys[clock + 1], same_step, "{clock}");
    }
    let mut steps = keys;
    steps.dedup();
    let distinct = steps.len();
    steps.sort_unstable();
    steps.dedup();
    assert_eq!(steps.len(), distinct);
}

/// A null move keeps the halfmove clock, ends the repetition window, drops
/// the en-passant square and is no capture; taking it back restores all.
#[test]
fn a_null_move_keeps_the_clock_and_ends_the_window() {
    let mut board = board(STARTING_FEN);
    for mv in ["g1f3", "g8f6", "f3g1"] {
        assert!(board.play_uci(mv));
    }
    assert_eq!((board.halfmove_clock(), board.repetition_window()), (3, 3));
    board.make_null_move();
    assert_eq!((board.halfmove_clock(), board.repetition_window()), (3, 0));
    board.unmake_null_move();
    assert_eq!((board.halfmove_clock(), board.repetition_window()), (3, 3));
    let mut passing = self::board("4k3/8/8/2KPp3/8/8/8/8 w - e6 0 1");
    assert_eq!(passing.ep_square(), Some(Square::E6));
    let key = passing.hash();
    passing.make_null_move();
    assert_eq!(passing.ep_square(), None);
    assert_eq!(passing.captured(), None);
    passing.unmake_null_move();
    assert_eq!(
        (passing.ep_square(), passing.hash()),
        (Some(Square::E6), key)
    );
}

// ---- The rings ------------------------------------------------------------------------

/// A game longer than the rings: repetitions are still found, a line as deep
/// as a search goes is still taken back, and the oldest states are not read.
#[test]
fn a_game_outlasts_the_rings() {
    let mut board = board("8/8/8/8/8/8/8/K5k1 w - - 0 1");
    let cycle = ["a1a2", "g1g2", "a2a1", "g2g1"];
    for ply in 0..3 * KEYS {
        let mv = board.parse_move(cycle[ply % 4]).expect("a legal shuffle");
        board.make_move(mv);
    }
    assert_eq!(board.repetition_window(), REPETITION_REACH);
    assert!(board.is_repetition(1) && board.has_repeated() && board.upcoming_repetition(1));
    let line: Vec<Move> = (0..crate::score::MAX_PLY + 16)
        .map(|ply| {
            let mv = board.parse_move(cycle[ply % 4]).expect("a legal shuffle");
            board.make_move(mv);
            mv
        })
        .collect();
    let copy = board.clone();
    for mv in line.into_iter().rev() {
        board.unmake_move(mv);
        board
            .check_consistency()
            .expect("consistent on the way back");
    }
    assert!(board.is_repetition(1) && copy.is_repetition(1));
}

/// A position that occurred before counts at once inside the search, and
/// twice at or before its root.
#[test]
fn a_repetition_counts_once_inside_the_search_and_twice_before_it() {
    let after = |moves: &[&str]| {
        let mut board = board(STARTING_FEN);
        for mv in moves {
            assert!(board.play_uci(mv));
        }
        board
    };
    let cycle = ["g1f3", "g8f6", "f3g1", "f6g8"];
    let once = after(&cycle);
    assert!(once.is_repetition(5), "four plies back, five from the root");
    assert!(!once.is_repetition(4), "four plies back is the root");
    assert!(
        after(&cycle.repeat(2)).is_repetition(1),
        "a third occurrence"
    );
    // A move before it, the same position is one move away.
    let before = after(&cycle[..3]);
    assert!(before.upcoming_repetition(4) && !before.upcoming_repetition(3));
}

// ---- Exchanges ---------------------------------------------------------------------------

/// The exchange played out on the board: each side takes back with its least
/// valuable man the rule allows, or stops when that is better.
fn exchange_by_playing(board: &Board, mv: Move) -> i32 {
    fn value(man: Option<(Color, Piece)>) -> i32 {
        man.map_or(0, |(_, piece)| EXCHANGE_VALUES[piece.type_code()])
    }
    let (from, to) = (mv.from_sq(), mv.to_sq());
    let mut occupied = board.occupied() ^ Bitboard::from(from) ^ Bitboard::from(to);
    let mut side = board.side_to_move();
    let mut standing = value(board.piece_at(from));
    // What each capture wins, from the mover's first on.
    let mut gains = vec![value(board.piece_at(to))];
    loop {
        side = !side;
        let mut men = board.attackers_to(to, occupied) & occupied & board.color_occ(side);
        if (board.pinners(!side) & occupied).any() {
            men &= !board.blockers(side);
        }
        let Some(taker) = Piece::ALL
            .into_iter()
            .map(|piece| men & board.pieces(side, piece))
            .find(|set| set.any())
            .map(Bitboard::lsb)
        else {
            break;
        };
        let rest = board.attackers_to(to, occupied) & occupied & board.color_occ(!side);
        if board.piece_at(taker).expect("a man").1 == Piece::King && rest.any() {
            break;
        }
        gains.push(standing);
        standing = value(board.piece_at(taker));
        occupied ^= Bitboard::from(taker);
    }
    // Back from the end: a side takes only when it gains by it.
    let mut score = 0;
    for &gain in gains.iter().skip(1).rev() {
        score = (gain - score).max(0);
    }
    gains[0] - score
}

#[test]
fn the_exchange_test_agrees_with_playing_the_exchange_out() {
    let (mut tested, mut lost) = (0, 0);
    for (fen, ..) in order_rows().step_by(3) {
        let board = board(fen);
        for &mv in &board.generate_legal_movelist() {
            if !mv.is_normal() {
                assert!(board.see_ge(mv, 0) && !board.see_ge(mv, 1), "{mv} in {fen}");
                continue;
            }
            let score = exchange_by_playing(&board, mv);
            assert!(board.see_ge(mv, score), "{mv} in {fen}: {score}");
            assert!(!board.see_ge(mv, score + 1), "{mv} in {fen}: {score}");
            tested += 1;
            lost += usize::from(score < 0);
        }
    }
    assert!(
        tested > 10_000 && lost > 1_000,
        "{tested} tested, {lost} lost"
    );
}

// ---- Setting up ------------------------------------------------------------------------------

/// A board built from its placement is the board its FEN builds without the
/// en-passant square, over positions with castling, promotions, checks and
/// rule-50 clocks. Inconsistent placements are refused.
#[test]
fn a_placement_builds_the_board_its_fen_builds() {
    fn placement(board: &Board) -> [Bitboard; 12] {
        let mut pieces = [Bitboard::EMPTY; 12];
        for color in [Color::White, Color::Black] {
            for piece in Piece::ALL {
                pieces[color as usize * 6 + piece as usize] = board.pieces(color, piece);
            }
        }
        pieces
    }
    let mut checked = 0;
    for fen in FENS {
        walk(&mut board(fen), 2, &mut |position| {
            let fen = position.to_fen();
            let mut fields: Vec<&str> = fen.split_whitespace().collect();
            fields[3] = "-";
            fields[5] = "1";
            let expected = board(&fields.join(" "));
            let built = Board::from_placement(
                placement(position),
                position.side_to_move(),
                position.castling(),
                position.halfmove_clock(),
            )
            .expect("a legal placement");
            assert_eq!(built.to_fen(), expected.to_fen());
            assert_eq!(built.key(), expected.key(), "{fen}");
            assert_eq!(built.checkers(), expected.checkers(), "{fen}");
            built.check_consistency().expect("a consistent board");
            checked += 1;
        });
    }
    assert!(checked > 2_000, "only {checked} positions");

    let start = Board::starting_position();
    let refused = |pieces, rights, why: &str| {
        assert!(
            Board::from_placement(pieces, Color::White, rights, 0).is_err(),
            "{why}"
        );
    };
    let mut overlap = placement(&start);
    overlap[1] |= Bitboard(1 << 12);
    refused(overlap, CastlingRights::NONE, "two men on a square");
    let mut back_rank_pawn = [Bitboard::EMPTY; 12];
    back_rank_pawn[5] = Bitboard(1 << 4);
    back_rank_pawn[11] = Bitboard(1 << 60);
    back_rank_pawn[0] = Bitboard(1 << 56);
    refused(
        back_rank_pawn,
        CastlingRights::NONE,
        "a pawn on the last rank",
    );
    let mut no_king = placement(&start);
    no_king[5] = Bitboard::EMPTY;
    refused(no_king, CastlingRights::NONE, "no king");
    let mut rookless = placement(&start);
    rookless[3] = Bitboard(rookless[3].0 & !(1 << 7));
    refused(rookless, CastlingRights(0xF), "a right without its rook");
}

/// The derived keys are the keys of their men, the king's among the non-pawn
/// ones, so the pawn and correction tables read what their names say.
#[test]
fn each_derived_key_is_its_mens_keys_xored() {
    for fen in FENS {
        walk(&mut board(fen), 1, &mut |board| {
            let over = |colors: &[Color], pieces: &[Piece]| {
                let mut key = 0;
                for &color in colors {
                    for &piece in pieces {
                        for sq in board.pieces(color, piece) {
                            key ^= ZOBRIST.piece(color, piece, sq);
                        }
                    }
                }
                key
            };
            let both = [Color::White, Color::Black];
            assert_eq!(board.pawn_key(), over(&both, &[Piece::Pawn]));
            assert_eq!(
                board.minor_key(),
                over(&both, &[Piece::Knight, Piece::Bishop])
            );
            for color in both {
                assert_eq!(board.non_pawn_key(color), over(&[color], &Piece::ALL[1..]));
            }
        });
    }
}

#[test]
fn dead_material_is_what_neither_side_can_mate_with() {
    let mut report = String::new();
    for (fen, dead, what) in [
        ("8/8/4k3/8/8/4K3/8/8 w - - 0 1", true, "bare kings"),
        ("8/8/4k3/8/8/4K3/4N3/8 w - - 0 1", true, "a knight"),
        ("8/8/4k3/8/8/4K3/4B3/8 b - - 0 1", true, "a bishop"),
        ("8/4n3/4k3/8/8/4K3/4B3/8 w - - 0 1", true, "a minor each"),
        ("k7/4n3/8/8/8/4K3/4B3/8 w - - 0 1", false, "a cornered king"),
        (
            "8/8/4k3/8/8/4K3/3BN3/8 w - - 0 1",
            false,
            "bishop and knight",
        ),
        (
            "8/8/4k3/8/8/4K3/2B1B3/8 w - - 0 1",
            true,
            "bishops on one colour",
        ),
        (
            "8/8/4k3/8/8/4K3/2B1B3/8 b - - 0 1",
            true,
            "the same, Black to move",
        ),
        (
            "8/8/4k3/8/8/4K3/3BB3/8 w - - 0 1",
            false,
            "bishops on both colours",
        ),
        ("8/8/4k3/8/8/4K3/4P3/8 w - - 0 1", false, "a pawn"),
    ] {
        if board(fen).is_dead_material() != dead {
            writeln!(report, "{what}: {fen}").expect("writing to a String");
        }
    }
    assert!(report.is_empty(), "{report}");
}
