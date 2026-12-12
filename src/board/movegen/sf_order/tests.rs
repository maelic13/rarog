//! The emission-order contract against Stockfish's own lists.
//!
//! `tests/fixtures/sf_move_order.tsv` holds positions chosen to cover every
//! case of the contract, each with a hash of the move lists Stockfish
//! `feb944e2` generates there (a debug build printing `MoveList<CAPTURES>`,
//! `<QUIETS>`, `<EVASIONS>` and `<ALL>`, castling written as the king's
//! two-square move). Lines: `fen`, `C` (not in check: captures then quiets)
//! or `E` (in check: evasions, then an empty list), and the two FNV-1a
//! hashes of the space-separated UCI lists.
//!
//! The ignored tests are developer tools:
//! - `RAROG_GEN_FEN=<fen> cargo test --release sf_order::tests::print_lists -- --ignored --nocapture`
//!   prints the four lists for one position;
//! - `RAROG_SF_LISTS=<dump> cargo test --release sf_order::tests::full_dump -- --ignored --nocapture`
//!   compares every list of a dump (`fen \t 0|1 \t first \t second \t all`);
//! - adding `RAROG_FIXTURE_OUT=<file>` and running `write_fixture` rebuilds
//!   the fixture from such a dump;
//! - `cargo test --release sf_order::tests::generation_speed -- --ignored --nocapture`
//!   times these generators against the older ones.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::super::super::moves::PROMO_QUEEN;
use super::super::{compute_pinned, generate_legal_into};
use super::*;

const FIXTURE: &str = include_str!("../../../../tests/fixtures/sf_move_order.tsv");

fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn uci_list(moves: &[Move]) -> String {
    let mut text = String::new();
    for (index, mv) in moves.iter().enumerate() {
        if index > 0 {
            text.push(' ');
        }
        write!(text, "{mv}").expect("writing to a String");
    }
    text
}

/// The lists the contract defines for `board`: (in check, captures or
/// evasions, quiets or nothing, all).
fn contract_lists(board: &Board) -> (bool, MoveList, MoveList, MoveList) {
    let mut first = MoveList::new();
    let mut second = MoveList::new();
    let mut all = MoveList::new();
    let in_check = board.checkers().any();
    if in_check {
        generate_evasions(board, &mut first);
    } else {
        generate_captures(board, &mut first);
        generate_quiets(board, &mut second);
    }
    generate_all(board, &mut all);
    (in_check, first, second, all)
}

fn fixture_rows() -> impl Iterator<Item = (&'static str, bool, u64, u64)> {
    FIXTURE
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

#[test]
fn stockfish_order_matches_the_fixture() {
    let mut checked = 0;
    let mut in_check = 0;
    let mut failures = Vec::new();
    for (fen, sf_in_check, first_hash, second_hash) in fixture_rows() {
        let board = Board::from_fen(fen).expect("fixture FEN");
        let (check, first, second, all) = contract_lists(&board);
        let mut concatenated = first.as_slice().to_vec();
        concatenated.extend_from_slice(second.as_slice());
        if check != sf_in_check
            || fnv1a(&uci_list(first.as_slice())) != first_hash
            || fnv1a(&uci_list(second.as_slice())) != second_hash
            || all.as_slice() != concatenated.as_slice()
        {
            failures.push(fen);
        }
        checked += 1;
        in_check += usize::from(check);
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} positions differ from Stockfish's order, first: {:?}",
        failures.len(),
        &failures[..failures.len().min(10)]
    );
    assert!(checked >= 2000, "fixture unexpectedly thin: {checked}");
    assert!(in_check >= 200, "fixture has few checks: {in_check}");
}

fn sorted(moves: &[Move]) -> Vec<u16> {
    let mut raw: Vec<u16> = moves.iter().map(|mv| mv.0).collect();
    raw.sort_unstable();
    raw
}

/// The kinds hold the same moves as the older generators, each once.
#[test]
fn kinds_partition_the_legal_moves() {
    let mut checked = 0;
    for (fen, _, _, _) in fixture_rows() {
        let mut board = Board::from_fen(fen).expect("fixture FEN");
        let (in_check, first, second, all) = contract_lists(&board);

        let mut legal = MoveList::new();
        generate_legal_into(&board, &mut legal);
        let all_sorted = sorted(all.as_slice());
        assert_eq!(all_sorted, sorted(legal.as_slice()), "{fen}");
        assert!(
            all_sorted.windows(2).all(|pair| pair[0] != pair[1]),
            "duplicate move in {fen}"
        );

        if in_check {
            assert_eq!(first.as_slice(), all.as_slice(), "{fen}");
            assert!(second.is_empty(), "{fen}");
        } else {
            // Captures: every capture and the queen pushes; quiets: the rest.
            let mut captures = MoveList::new();
            super::super::generate_captures_pinned_into(&mut board, None, &mut captures);
            let mut expected_captures = sorted(captures.as_slice());
            let queen_pushes: Vec<u16> = legal
                .iter()
                .filter(|mv| mv.flags() == PROMO_QUEEN)
                .map(|mv| mv.0)
                .collect();
            expected_captures.extend(&queen_pushes);
            expected_captures.sort_unstable();
            assert_eq!(sorted(first.as_slice()), expected_captures, "{fen}");
            let expected_quiets: Vec<u16> = sorted(legal.as_slice())
                .into_iter()
                .filter(|raw| !expected_captures.contains(raw))
                .collect();
            assert_eq!(sorted(second.as_slice()), expected_quiets, "{fen}");
        }
        checked += 1;
    }
    assert!(checked >= 2000, "fixture unexpectedly thin: {checked}");
}

type Generator = fn(&Board, &mut MoveList);

/// Each generator appends: what the list held before stays in front.
#[test]
fn generators_append_to_the_list() {
    let quiet =
        Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .expect("valid FEN");
    let check = Board::from_fen("4k3/8/8/1b6/8/8/4r3/4K3 w - - 0 1").expect("valid FEN");
    let generators: [(&Board, Generator); 5] = [
        (&quiet, generate_captures),
        (&quiet, generate_quiets),
        (&quiet, generate_all),
        (&check, generate_evasions),
        (&check, generate_all),
    ];
    for (board, generate) in generators {
        let mut alone = MoveList::new();
        generate(board, &mut alone);
        let mut appended = MoveList::new();
        appended.push(Move::NULL);
        appended.push(Move::NULL);
        generate(board, &mut appended);
        assert_eq!(&appended.as_slice()[..2], &[Move::NULL, Move::NULL]);
        assert_eq!(&appended.as_slice()[2..], alone.as_slice());
    }
}

/// Out of check the fast pinned set is the exact blocker set; in check the
/// exact set adds only pieces behind a checking slider.
#[test]
fn blocker_sets_agree_out_of_check() {
    let mut extra_in_check = 0;
    for (fen, _, _, _) in fixture_rows() {
        let board = Board::from_fen(fen).expect("fixture FEN");
        let us = board.side_to_move();
        let fast = compute_pinned(&board, board.king_sq(us), us, !us);
        let exact = evasion_blockers(&board);
        if board.checkers().is_empty() {
            assert_eq!(fast, exact, "{fen}");
        } else {
            assert_eq!(fast & !exact, Bitboard::EMPTY, "{fen}");
            extra_in_check += usize::from(fast != exact);
        }
    }
    assert!(
        extra_in_check > 0,
        "the fixture lacks a piece behind a checking slider"
    );
}

fn perft_contract(board: &mut Board, depth: u32) -> u64 {
    let mut moves = MoveList::new();
    generate_all(board, &mut moves);
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut nodes = 0;
    for &mv in moves.as_slice() {
        board.make_move(mv);
        nodes += perft_contract(board, depth - 1);
        board.unmake_move(mv);
    }
    nodes
}

#[test]
fn perft_through_the_contract_generator() {
    for (fen, depth, expected) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            4,
            197_281,
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            3,
            97_862,
        ),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 4, 43_238),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            3,
            9_467,
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            3,
            62_379,
        ),
    ] {
        let mut board = Board::from_fen(fen).expect("valid FEN");
        assert_eq!(perft_contract(&mut board, depth), expected, "{fen}");
    }
}

// -----------------------------------------------------------------------
// Developer tools (ignored)
// -----------------------------------------------------------------------

#[test]
#[ignore = "developer tool: RAROG_GEN_FEN=<fen>"]
fn print_lists() {
    let fen = std::env::var("RAROG_GEN_FEN").expect("set RAROG_GEN_FEN");
    let board = Board::from_fen(&fen).expect("valid FEN");
    let (in_check, first, second, all) = contract_lists(&board);
    println!("{fen}");
    if in_check {
        println!("EVASIONS ({}): {}", first.len(), uci_list(first.as_slice()));
    } else {
        println!("CAPTURES ({}): {}", first.len(), uci_list(first.as_slice()));
        println!(
            "QUIETS   ({}): {}",
            second.len(),
            uci_list(second.as_slice())
        );
    }
    println!("ALL      ({}): {}", all.len(), uci_list(all.as_slice()));
}

/// One line of a Stockfish dump: fen, in check, first, second, all.
fn dump_rows(text: &str) -> impl Iterator<Item = [&str; 5]> {
    text.lines().filter(|line| !line.is_empty()).map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 5, "malformed dump line {line}");
        [fields[0], fields[1], fields[2], fields[3], fields[4]]
    })
}

#[test]
#[ignore = "developer tool: RAROG_SF_LISTS=<dump>"]
fn full_dump() {
    let path = std::env::var("RAROG_SF_LISTS").expect("set RAROG_SF_LISTS");
    let text = std::fs::read_to_string(path).expect("readable dump");
    let mut positions = 0;
    let mut lists = 0;
    let mut mismatches = 0;
    let mut rejected = Vec::new();
    for [fen, check, sf_first, sf_second, sf_all] in dump_rows(&text) {
        let Ok(board) = Board::from_fen(fen) else {
            rejected.push(fen);
            continue;
        };
        let (in_check, first, second, all) = contract_lists(&board);
        let ours = [
            uci_list(first.as_slice()),
            uci_list(second.as_slice()),
            uci_list(all.as_slice()),
        ];
        let theirs = [sf_first, sf_second, sf_all];
        positions += 1;
        lists += if in_check { 2 } else { 3 };
        let same = (check == "1") == in_check && ours.iter().zip(theirs).all(|(a, b)| a == b);
        if !same {
            mismatches += 1;
            if mismatches <= 10 {
                println!("MISMATCH {fen}\n  ours   {ours:?}\n  theirs {theirs:?}");
            }
        }
    }
    println!(
        "full dump: {positions} positions, {lists} lists, {mismatches} positions differ, \
         {} FENs Rarog refuses: {rejected:?}",
        rejected.len()
    );
    assert_eq!(mismatches, 0);
}

/// The features a fixture position may cover, each named with the side to move.
fn features(board: &Board, all: &[Move]) -> Vec<String> {
    let us = board.side_to_move();
    let side = if us == Color::White { "w" } else { "b" };
    let mut tags = Vec::new();
    let mut tag = |name: &str| tags.push(format!("{side}:{name}"));
    let checkers = board.checkers();
    let fast = compute_pinned(board, board.king_sq(us), us, !us);
    if checkers.any() {
        tag("check");
        if checkers.more_than_one() {
            tag("double_check");
        }
        if evasion_blockers(board) != fast {
            tag("piece_behind_checking_slider");
        }
        if all.iter().any(|mv| mv.is_promo()) {
            tag("promotion_in_check");
        }
        if all.iter().any(|mv| mv.is_en_passant()) {
            tag("en_passant_in_check");
        }
    }
    if all.is_empty() {
        tag("no_moves");
    }
    if let Some(ep_sq) = board.ep_square() {
        tag("ep_square");
        let ep_moves = all.iter().filter(|mv| mv.is_en_passant()).count();
        if ep_moves == 2 {
            tag("two_en_passant");
        }
        let attackers = (ATTACKS.pawn(!us, ep_sq) & board.pieces(us, Piece::Pawn)).count();
        if ep_moves < attackers as usize {
            tag("en_passant_capturer_illegal");
        }
    }
    if all.iter().any(|mv| mv.is_promo() && mv.is_capture()) {
        tag("capture_promotion");
    }
    if all.iter().any(|mv| mv.is_promo() && !mv.is_capture()) {
        tag("push_promotion");
    }
    if all.iter().any(|mv| mv.is_castling()) {
        tag(
            if all
                .iter()
                .any(|mv| mv.is_castling() && mv.to_sq().0 % 8 == 6)
            {
                "castle_kingside"
            } else {
                "castle_queenside"
            },
        );
        if all.iter().filter(|mv| mv.is_castling()).count() == 2 {
            tag("castle_both");
        }
    } else if board.castling().0 != 0 && checkers.is_empty() {
        tag("castling_right_unused");
    }
    for (piece, name) in [
        (Piece::Pawn, "pinned_pawn"),
        (Piece::Knight, "pinned_knight"),
        (Piece::Bishop, "pinned_bishop"),
        (Piece::Rook, "pinned_rook"),
        (Piece::Queen, "pinned_queen"),
    ] {
        let pinned = fast & board.pieces(us, piece);
        if pinned.any() {
            tag(name);
            if all.iter().any(|mv| pinned.contains(mv.from_sq())) {
                tag(&format!("{name}_moves"));
            }
        }
    }
    if (fast & board.pieces(us, Piece::Pawn)).any()
        && all
            .iter()
            .any(|mv| fast.contains(mv.from_sq()) && mv.is_capture())
    {
        tag("pinned_capture");
    }
    if all.len() >= 60 {
        tag("many_moves");
    }
    tags
}

#[test]
#[ignore = "developer tool: RAROG_SF_LISTS=<dump> RAROG_FIXTURE_OUT=<file>"]
fn write_fixture() {
    const PER_FEATURE: usize = 25;
    const TOTAL: usize = 2400;
    let path = std::env::var("RAROG_SF_LISTS").expect("set RAROG_SF_LISTS");
    let out = std::env::var("RAROG_FIXTURE_OUT").expect("set RAROG_FIXTURE_OUT");
    let text = std::fs::read_to_string(path).expect("readable dump");
    let rows: Vec<_> = dump_rows(&text)
        .filter(|[fen, ..]| Board::from_fen(fen).is_ok())
        .collect();

    let mut chosen = vec![false; rows.len()];
    let mut taken: BTreeMap<String, usize> = BTreeMap::new();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for (index, [fen, ..]) in rows.iter().enumerate() {
        let board = Board::from_fen(fen).expect("dump FEN");
        let (_, _, _, all) = contract_lists(&board);
        for feature in features(&board, all.as_slice()) {
            *seen.entry(feature.clone()).or_default() += 1;
            let count = taken.entry(feature).or_default();
            if *count < PER_FEATURE {
                *count += 1;
                chosen[index] = true;
            }
        }
    }
    let rare = chosen.iter().filter(|&&c| c).count();
    let stride = rows.len() / TOTAL.saturating_sub(rare).max(1);
    for index in (0..rows.len()).step_by(stride.max(1)) {
        if chosen.iter().filter(|&&c| c).count() >= TOTAL {
            break;
        }
        chosen[index] = true;
    }

    let mut fixture = String::from(
        "# Stockfish feb944e2 move order: fen, C (captures, quiets) or E (evasions, -),\n\
         # FNV-1a 64 of each space-separated UCI list. Written by\n\
         # sf_order::tests::write_fixture; see src/board/movegen/sf_order/tests.rs.\n",
    );
    for ([fen, check, first, second, _], _) in rows.iter().zip(&chosen).filter(|(_, c)| **c) {
        let kind = if *check == "1" { "E" } else { "C" };
        writeln!(
            fixture,
            "{fen}\t{kind}\t{:016x}\t{:016x}",
            fnv1a(first),
            fnv1a(second)
        )
        .expect("writing to a String");
    }
    std::fs::write(out, fixture).expect("writable fixture");
    println!("features (seen / taken):");
    for (feature, count) in &seen {
        println!("  {feature}: {count} / {}", taken[feature]);
    }
    println!(
        "chosen {} of {} ({rare} for features)",
        chosen.iter().filter(|&&c| c).count(),
        rows.len()
    );
}

/// Best, median and worst of `REPEATS` timed runs, in nanoseconds per `unit`.
fn timed(name: &str, units: usize, run: &mut dyn FnMut()) {
    const REPEATS: usize = 9;
    let mut times = Vec::new();
    for _ in 0..REPEATS {
        let start = std::time::Instant::now();
        run();
        times.push(start.elapsed().as_secs_f64());
    }
    times.sort_by(f64::total_cmp);
    let per = |t: f64| t * 1e9 / units as f64;
    println!(
        "{name:<44} best {:7.1} ns  median {:7.1} ns  worst {:7.1} ns",
        per(times[0]),
        per(times[REPEATS / 2]),
        per(times[REPEATS - 1])
    );
}

/// Old against new generation over one set of positions, per position.
fn time_generation(set: &str, boards: &[Board]) {
    use std::hint::black_box;
    const ROUNDS: usize = 400;
    let quiet: Vec<Board> = boards
        .iter()
        .filter(|board| board.checkers().is_empty())
        .cloned()
        .collect();
    let mut list = MoveList::new();
    let all_units = boards.len() * ROUNDS;
    let quiet_units = quiet.len() * ROUNDS;
    println!(
        "{set}: {} positions, {} not in check",
        boards.len(),
        quiet.len()
    );

    timed("  old full (generate_legal_into)", all_units, &mut || {
        for _ in 0..ROUNDS {
            for board in boards {
                generate_legal_into(black_box(board), &mut list);
                black_box(list.len());
            }
        }
    });
    timed("  new full (generate_all)", all_units, &mut || {
        for _ in 0..ROUNDS {
            for board in boards {
                list.clear();
                generate_all(black_box(board), &mut list);
                black_box(list.len());
            }
        }
    });
    let mut scratch = quiet.clone();
    timed(
        "  old captures + queen pushes (noisy stage)",
        quiet_units,
        &mut || {
            for _ in 0..ROUNDS {
                for board in &mut scratch {
                    super::super::generate_noisy_pinned_into(black_box(board), None, &mut list);
                    black_box(list.len());
                }
            }
        },
    );
    timed("  new captures", quiet_units, &mut || {
        for _ in 0..ROUNDS {
            for board in &quiet {
                list.clear();
                generate_captures(black_box(board), &mut list);
                black_box(list.len());
            }
        }
    });
    timed("  old quiets (pins computed)", quiet_units, &mut || {
        for _ in 0..ROUNDS {
            for board in &quiet {
                let us = board.side_to_move();
                let pinned = compute_pinned(board, board.king_sq(us), us, !us);
                super::super::generate_quiets_pinned_into(
                    black_box(board),
                    pinned,
                    None,
                    &mut list,
                );
                black_box(list.len());
            }
        }
    });
    timed("  new quiets", quiet_units, &mut || {
        for _ in 0..ROUNDS {
            for board in &quiet {
                list.clear();
                generate_quiets(black_box(board), &mut list);
                black_box(list.len());
            }
        }
    });
}

/// Perft that generates a full list at every node, leaves included, so the
/// two generators do the same work.
fn perft_lists(board: &mut Board, depth: u32, new: bool) -> u64 {
    let mut moves = MoveList::new();
    if new {
        generate_all(board, &mut moves);
    } else {
        generate_legal_into(board, &mut moves);
    }
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut nodes = 0;
    for &mv in moves.as_slice() {
        board.make_move(mv);
        nodes += perft_lists(board, depth - 1, new);
        board.unmake_move(mv);
    }
    nodes
}

#[test]
#[ignore = "timing: run with --release"]
fn generation_speed() {
    let fixture: Vec<Board> = fixture_rows()
        .map(|(fen, ..)| Board::from_fen(fen).expect("fixture FEN"))
        .collect();
    let games = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/nps_positions_v1.jsonl"),
    )
    .expect("readable game positions");
    let games: Vec<Board> = games
        .lines()
        .filter_map(|line| line.split("\"fen\": \"").nth(1)?.split('"').next())
        .map(|fen| Board::from_fen(fen).expect("game FEN"))
        .collect();
    assert_eq!(games.len(), 200);
    time_generation("game positions", &games);
    time_generation("fixture positions", &fixture);

    println!("perft, a full list at every node (ns per node):");
    for (fen, depth) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            5,
        ),
        (
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            4,
        ),
        ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 6),
        (
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            5,
        ),
        (
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            4,
        ),
    ] {
        let mut board = Board::from_fen(fen).expect("valid FEN");
        let nodes = perft_lists(&mut board, depth, false);
        assert_eq!(perft_lists(&mut board, depth, true), nodes, "{fen}");
        let units = usize::try_from(nodes).expect("node count fits");
        println!("  {fen} depth {depth}: {nodes} leaves");
        timed("    old", units, &mut || {
            std::hint::black_box(perft_lists(&mut board, depth, false));
        });
        timed("    new", units, &mut || {
            std::hint::black_box(perft_lists(&mut board, depth, true));
        });
    }
}
