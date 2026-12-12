//! Stockfish's position services on Rarog's board against Stockfish itself.
//!
//! A reference build of Stockfish at `feb944e2` with a dump command prints,
//! for every state of a set of playouts, the services that do not depend on
//! Zobrist values: clocks, the repetition window and rules, the captured
//! piece, checkers, blockers, pinners, check squares, threats, material, and
//! per legal move the moved piece, check, capture, capture stage and
//! `see_ge` at a spread of thresholds, then `legal` over a deterministic set
//! of 16-bit moves. This file prints the same text from Rarog's board.
//!
//! The tracked fixture holds a subset of the playouts with a hash of
//! Stockfish's text per state. The ignored tests generate the playouts,
//! compare a full dump line by line, write the fixture and print one
//! position's text for diagnosis:
//!
//! ```text
//! SVC_GEN_OUT=<file> cargo test --release --test donor_services -- --ignored generate
//! SVC_INPUT=<file> SVC_SF_DUMP=<file> [SVC_FIXTURE_OUT=<file>] \
//!     cargo test --release --test donor_services -- --ignored differential
//! SVC_LINE="<fen>;<moves>" cargo test --test donor_services -- --ignored print_line --nocapture
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};

use rarog::board::{Bitboard, Board, Color, Move, MoveList, Piece};

const FIXTURE: &str = include_str!("data/donor-services-feb944e2.tsv");

/// Where Rarog's own older rules disagree with Stockfish's, counted for the
/// differential's report: `is_draw_at` against `is_draw`, and
/// `has_repeated_position` against `has_repeated`.
static OWN_DIFFERS: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

/// Search plies at which the ply-dependent rules are asked.
const PLIES: [i32; 28] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 50,
    100, 600,
];

/// Exchange thresholds: 0 and its neighbours, the piece values and their
/// differences with neighbours, and the margins the search and picker use.
const THRESHOLDS: [i32; 62] = [
    -5000, -3000, -2538, -2330, -1757, -1500, -1276, -1068, -1000, -825, -781, -617, -573, -500,
    -451, -300, -208, -207, -200, -100, -75, -74, -50, -25, -2, -1, 0, 1, 2, 25, 50, 74, 75, 100,
    200, 207, 208, 209, 300, 451, 500, 573, 617, 780, 781, 782, 824, 825, 826, 1000, 1068, 1275,
    1276, 1277, 1500, 1757, 2330, 2537, 2538, 2539, 3000, 5000,
];

const PIECES: [Piece; 6] = [
    Piece::Pawn,
    Piece::Knight,
    Piece::Bishop,
    Piece::Rook,
    Piece::Queen,
    Piece::King,
];

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

fn bits(values: impl Iterator<Item = bool>) -> String {
    values.map(|bit| if bit { '1' } else { '0' }).collect()
}

fn hex(bb: Bitboard) -> String {
    format!("{:016x}", bb.0)
}

/// The deterministic set of 16-bit moves `legal` is asked about: every type
/// and promotion variant of each legal move's squares, castling to every
/// corner and two-square king steps, 24 pseudo-random well-formed moves, and
/// Stockfish's `none` and `null`.
fn candidates(board: &Board, legal: &[Move], line: usize, state: usize) -> BTreeSet<u16> {
    let mut set = BTreeSet::new();
    for mv in legal {
        let from_to = mv.donor_raw() & 0xFFF;
        for kind in 0..4u16 {
            let promotions = if kind == 1 { 4 } else { 1 };
            for promotion in 0..promotions {
                set.insert(kind << 14 | promotion << 12 | from_to);
            }
        }
    }
    let ksq = u16::from(board.king_sq(board.side_to_move()).0);
    let base = ksq & !7;
    for corner in [0, 7, 56, 63] {
        set.insert(3 << 14 | ksq << 6 | corner);
    }
    for to in [ksq.wrapping_sub(2), ksq + 2] {
        if (base..base + 8).contains(&to) {
            set.insert(ksq << 6 | to);
        }
    }
    let mut seed = u64::try_from(line).unwrap() << 20 ^ u64::try_from(state).unwrap();
    for _ in 0..24 {
        let mut raw = u16::try_from(splitmix(&mut seed) & 0xFFFF).unwrap();
        if raw >> 14 != 1 {
            raw &= !0x3000;
        }
        set.insert(raw);
    }
    set.insert(0);
    set.insert(65);
    set
}

/// One state's text, exactly as the reference build prints it. Along the
/// way it asserts what the text does not show: the on-demand forms agree
/// with the cached ones, every capture flag of a normal move's squares maps
/// to the same legal move, and a move `legal` accepts is a legal move.
fn state_text(board: &Board, line: usize, state: usize) -> String {
    let donor = board.donor_state();
    let threats = board.threats();
    let mut out = String::new();
    let _ = write!(
        out,
        "S {line} {state} stm={} r50={} rw={} gp={} cap={} chk={}",
        board.side_to_move() as u8,
        board.rule50_count(),
        board.rep_window(),
        board.game_ply(),
        board.donor_captured_piece().index(),
        hex(board.checkers()),
    );
    let colors = [Color::White, Color::Black];
    for color in colors {
        assert_eq!(
            donor.blockers_for_king(color),
            board.blockers_for_king(color)
        );
        assert_eq!(donor.pinners(color), board.pinners(color));
    }
    let _ = write!(
        out,
        " bk={},{} pn={},{} cs=",
        hex(donor.blockers_for_king(Color::White)),
        hex(donor.blockers_for_king(Color::Black)),
        hex(donor.pinners(Color::White)),
        hex(donor.pinners(Color::Black)),
    );
    let check_squares: Vec<String> = PIECES
        .iter()
        .map(|&piece| {
            assert_eq!(donor.check_squares(piece), board.check_squares(piece));
            hex(donor.check_squares(piece))
        })
        .collect();
    out.push_str(&check_squares.join(","));
    let mut threat_sets = vec![hex(threats.all)];
    threat_sets.extend(threats.by_piece.iter().map(|&bb| hex(bb)));
    let _ = write!(
        out,
        " th={} npm={},{} cnt=",
        threat_sets.join(","),
        board.non_pawn_material(Color::White),
        board.non_pawn_material(Color::Black),
    );
    let counts: Vec<String> = colors
        .iter()
        .flat_map(|&color| PIECES.map(|piece| board.count(color, piece).to_string()))
        .collect();
    out.push_str(&counts.join(","));
    let own_draw_differs = PLIES.iter().any(|&ply| {
        let own = board.is_draw_at(usize::try_from(ply).unwrap());
        // Rarog's rule adds dead material and drops nothing of Stockfish's.
        assert!(
            own || !board.is_draw(ply),
            "line {line} state {state} ply {ply}"
        );
        own != board.is_draw(ply)
    });
    OWN_DIFFERS[0].fetch_add(usize::from(own_draw_differs), Ordering::Relaxed);
    OWN_DIFFERS[1].fetch_add(
        usize::from(board.has_repeated_position() != board.has_repeated()),
        Ordering::Relaxed,
    );
    let _ = writeln!(
        out,
        " rep={} draw={} upc={} hr={}",
        bits(PLIES.iter().map(|&ply| board.donor_is_repetition(ply))),
        bits(PLIES.iter().map(|&ply| board.is_draw(ply))),
        bits(
            PLIES
                .iter()
                .map(|&ply| board.donor_upcoming_repetition(ply))
        ),
        u8::from(board.has_repeated()),
    );

    let mut list = MoveList::new();
    board.generate_legal_movelist_into(&mut list);
    let mut legal: Vec<Move> = list.iter().copied().collect();
    legal.sort_by_key(|mv| mv.donor_raw());
    for &mv in &legal {
        let see: Vec<bool> = THRESHOLDS
            .iter()
            .map(|&threshold| {
                let cached = board.donor_see_ge_with(&donor, mv, threshold);
                assert_eq!(
                    cached,
                    board.donor_see_ge(mv, threshold),
                    "{mv} {threshold}"
                );
                cached
            })
            .collect();
        let _ = writeln!(
            out,
            "M {:04x} mp={} gc={} c={} cs={} see={}",
            mv.donor_raw(),
            board.moved_piece(mv).index(),
            u8::from(board.gives_check(mv)),
            u8::from(board.capture(mv)),
            u8::from(board.capture_stage(mv)),
            bits(see.into_iter()),
        );
        assert_eq!(board.legal_canonical(mv), Some(mv), "{mv}");
        assert_eq!(usize::from(mv.donor_raw() & 0xFFF), mv.donor_from_to());
        assert_eq!(u16::from(mv.donor_to_sq().0), mv.donor_raw() & 63);
        if mv.donor_raw() >> 14 == 0 {
            // A stored normal move is the same move whatever capture or
            // push flag it carries.
            for flags in [0, 1, 4] {
                let variant = Move::new(mv.from_sq(), mv.to_sq(), flags);
                assert_eq!(board.legal_canonical(variant), Some(mv), "{variant:?}");
            }
        }
    }

    let candidates = candidates(board, &legal, line, state);
    let accepted: Vec<String> = candidates
        .iter()
        .filter(|&&raw| {
            let canonical = board.donor_legal_raw(raw);
            if let Some(mv) = canonical {
                assert!(legal.contains(&mv), "{raw:04x} accepted as {mv}");
            }
            canonical.is_some()
        })
        .map(|raw| format!("{raw:04x}"))
        .collect();
    let _ = writeln!(out, "L n={} a={}", candidates.len(), accepted.join(","));
    out
}

/// Every state's text of one playout line, `<fen>;<moves>`.
fn line_texts(text: &str, line: usize) -> Vec<String> {
    let (fen, moves) = text.split_once(';').unwrap_or((text, ""));
    let mut board = Board::from_fen(fen).unwrap_or_else(|error| panic!("{fen}: {error}"));
    let mut texts = vec![state_text(&board, line, 0)];
    for (index, token) in moves.split_whitespace().enumerate() {
        if token == "0000" {
            assert!(!board.is_in_check(), "line {line}: null move in check");
            board.do_null_move();
        } else {
            let mv = board
                .parse_move(token)
                .unwrap_or_else(|| panic!("line {line}: illegal {token}"));
            board.make_move(mv);
        }
        texts.push(state_text(&board, line, index + 1));
    }
    texts
}

#[test]
fn services_match_the_fixture() {
    let mut inputs = BTreeMap::new();
    let mut hashes = Vec::new();
    for row in FIXTURE.lines().filter(|row| !row.starts_with('#')) {
        let mut fields = row.splitn(3, '\t');
        match (fields.next(), fields.next(), fields.next()) {
            (Some("I"), Some(line), Some(text)) => {
                inputs.insert(line.parse::<usize>().unwrap(), text.to_string());
            }
            (Some("H"), Some(at), Some(hash)) => {
                let (line, state) = at.split_once(' ').unwrap();
                hashes.push((
                    line.parse::<usize>().unwrap(),
                    state.parse::<usize>().unwrap(),
                    u64::from_str_radix(hash, 16).unwrap(),
                ));
            }
            _ => panic!("malformed fixture row: {row}"),
        }
    }
    let texts: BTreeMap<usize, Vec<String>> = inputs
        .iter()
        .map(|(&line, text)| (line, line_texts(text, line)))
        .collect();
    let states: usize = texts.values().map(Vec::len).sum();
    assert_eq!(states, hashes.len(), "one hash per state");
    assert!(states >= 2_000, "the fixture covers {states} states");
    let mut rows = 0;
    for (line, state, hash) in hashes {
        let text = &texts[&line][state];
        rows += text.lines().filter(|row| row.starts_with('M')).count();
        assert_eq!(
            fnv1a(text),
            hash,
            "line {line} state {state} differs from Stockfish's; print it with \
             SVC_LINE=\"{}\" and compare with the reference dump:\n{text}",
            inputs[&line]
        );
    }
    assert!(rows >= 50_000, "the fixture covers {rows} move rows");
}

fn env_path(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}"))
}

#[test]
#[ignore = "writes the playout input for the reference dump"]
fn generate_playouts() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let positions = std::fs::read_to_string(format!("{manifest}/tools/nps_positions_v1.jsonl"))
        .expect("nps positions");
    let mut starts: Vec<String> = positions
        .lines()
        .filter_map(|row| {
            let rest = row.split_once("\"fen\": \"")?.1;
            Some(rest.split_once('"')?.0.to_string())
        })
        .collect();
    starts.extend(
        [
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1",
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
            "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
            "8/8/3p4/KPp4r/8/8/8/7k w - c6 0 1",
            "4k3/P6P/8/8/8/8/p6p/4K3 w - - 0 1",
            "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
            "r3k2r/8/8/8/8/5r2/8/R3K2R w KQkq - 0 1",
            "3k4/8/8/8/8/8/8/R3K3 w Q - 0 1",
            "5k2/8/8/8/8/8/8/4K2R w K - 0 1",
            "k7/8/8/8/8/8/8/K6R w - - 90 120",
            "4k3/8/8/2KPp3/8/8/8/8 w - e6 0 1",
        ]
        .map(str::to_string),
    );
    assert!(starts.len() >= 215, "{} starts", starts.len());

    let mut out = String::new();
    for (start, fen) in starts.iter().enumerate() {
        for (playout, length) in [(0u64, 60), (1, 140)] {
            let mut seed = u64::try_from(start).unwrap() * 7919 + playout * 104_729 + 1;
            let mut board = Board::from_fen(fen).expect("start");
            let mut tokens: Vec<String> = Vec::new();
            // Each ply's move when it is a quiet non-pawn move a later move
            // can reverse.
            let mut reversible: Vec<Option<Move>> = Vec::new();
            for _ in 0..length {
                let mut list = MoveList::new();
                board.generate_legal_movelist_into(&mut list);
                if list.is_empty() {
                    break;
                }
                let roll = splitmix(&mut seed) % 100;
                if roll < 6 && !board.is_in_check() {
                    board.do_null_move();
                    tokens.push("0000".to_string());
                    reversible.push(None);
                    continue;
                }
                let back = reversible
                    .len()
                    .checked_sub(2)
                    .and_then(|index| reversible[index])
                    .filter(|_| roll < 55)
                    .and_then(|earlier| {
                        list.iter().copied().find(|mv| {
                            mv.from_sq() == earlier.to_sq()
                                && mv.to_sq() == earlier.from_sq()
                                && mv.is_quiet()
                        })
                    });
                let mv = back.unwrap_or_else(|| {
                    let count = u64::try_from(list.len()).unwrap();
                    list.as_slice()[usize::try_from(splitmix(&mut seed) % count).unwrap()]
                });
                let quiet_piece = mv.is_quiet()
                    && !mv.is_castling()
                    && board.piece_at(mv.from_sq()).map(|(_, piece)| piece) != Some(Piece::Pawn);
                tokens.push(mv.to_string());
                reversible.push(quiet_piece.then_some(mv));
                board.make_move(mv);
            }
            let _ = writeln!(out, "{fen};{}", tokens.join(" "));
        }
    }
    std::fs::write(env_path("SVC_GEN_OUT"), out).expect("write playouts");
}

#[test]
#[ignore = "compares a full reference dump"]
fn differential() {
    let input = std::fs::read_to_string(env_path("SVC_INPUT")).expect("input");
    let dump = std::fs::read_to_string(env_path("SVC_SF_DUMP")).expect("reference dump");
    let lines: Vec<&str> = input
        .lines()
        .filter(|row| !row.is_empty() && !row.starts_with('#'))
        .collect();

    // The reference dump, one block of text per state.
    let mut reference: Vec<Vec<String>> = vec![Vec::new(); lines.len()];
    let mut current: Option<(usize, usize)> = None;
    for row in dump.lines() {
        if let Some(rest) = row.strip_prefix("S ") {
            let mut fields = rest.split(' ');
            let line: usize = fields.next().unwrap().parse().unwrap();
            let state: usize = fields.next().unwrap().parse().unwrap();
            assert_eq!(reference[line].len(), state, "dump order");
            reference[line].push(String::new());
            current = Some((line, state));
        }
        let (line, state) = current.expect("dump starts with a state");
        reference[line][state].push_str(row);
        reference[line][state].push('\n');
    }

    let (mut states, mut move_rows, mut legal_rows, mut mismatches) = (0, 0, 0, 0);
    let mut fixture = String::from(
        "# Stockfish feb944e2 position services: playout lines (I) and, per state,\n\
         # the FNV-1a 64 hash of the reference build's text (H). tests/donor_services.rs\n",
    );
    for (index, text) in lines.iter().enumerate() {
        let ours = line_texts(text, index);
        assert_eq!(
            ours.len(),
            reference[index].len(),
            "line {index}: state count"
        );
        let sampled = index % 5 == 0 && index < 200;
        if sampled {
            let _ = writeln!(fixture, "I\t{index}\t{text}");
        }
        for (state, (mine, theirs)) in ours.iter().zip(&reference[index]).enumerate() {
            states += 1;
            move_rows += theirs.lines().filter(|row| row.starts_with('M')).count();
            legal_rows += theirs
                .lines()
                .find_map(|row| row.strip_prefix("L n="))
                .and_then(|row| row.split(' ').next())
                .map_or(0, |count| count.parse::<usize>().unwrap());
            if sampled {
                let _ = writeln!(fixture, "H\t{index} {state}\t{:016x}", fnv1a(theirs));
            }
            if mine != theirs {
                mismatches += 1;
                if mismatches <= 10 {
                    for (a, b) in mine.lines().zip(theirs.lines()) {
                        if a != b {
                            eprintln!(
                                "line {index} state {state}\n rarog:     {a}\n stockfish: {b}"
                            );
                        }
                    }
                    if mine.lines().count() != theirs.lines().count() {
                        eprintln!("line {index} state {state}: row counts differ");
                    }
                }
            }
        }
    }
    eprintln!(
        "differential: {} lines, {states} states, {move_rows} move rows, \
         {legal_rows} legal() rows, {mismatches} states differ",
        lines.len()
    );
    let own = OWN_DIFFERS
        .each_ref()
        .map(|count| count.load(Ordering::Relaxed));
    eprintln!(
        "Rarog's own rules differ: is_draw_at on {} states, has_repeated_position on {} states",
        own[0], own[1]
    );
    if let Ok(path) = std::env::var("SVC_FIXTURE_OUT") {
        std::fs::write(path, fixture).expect("write fixture");
    }
    assert_eq!(mismatches, 0);
}

#[test]
#[ignore = "prints one playout line's text for diagnosis"]
fn print_line() {
    let line = env_path("SVC_LINE");
    for text in line_texts(&line, 0) {
        print!("{text}");
    }
}
