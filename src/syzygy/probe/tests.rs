use super::*;

use std::path::PathBuf;

use crate::board::{Bitboard, CastlingRights, Color};
use crate::eval::endgame::kpk;
use crate::syzygy::index::{Lead, Men};

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/syzygy");

fn board(fen: &str) -> Board {
    Board::from_fen(fen).expect("valid FEN")
}

/// Every legal position of king and pawn against king, the result against the
/// engine's own bitbase, which no table made.
#[test]
fn king_and_pawn_against_king_is_the_bitbases() {
    let tables = Tablebases::open(FIXTURE);
    let mut won = 0;
    let mut wrong = Vec::new();
    for index in 0..2 * 2 * 64 * 64 * 48 {
        let [strong, to_move] = [index & 1, index >> 1 & 1]
            .map(|bit| if bit == 0 { Color::White } else { Color::Black });
        let (kings, pawn) = ((index >> 2) % 4096, (index >> 14) + 8);
        let (own, other) = (kings & 63, kings >> 6);
        let mut placed = [Bitboard::EMPTY; 12];
        placed[strong as usize * 6 + 5].0 |= 1 << own;
        placed[!strong as usize * 6 + 5].0 |= 1 << other;
        placed[strong as usize * 6].0 |= 1 << pawn;
        let Ok(mut board) = Board::from_placement(placed, to_move, CastlingRights::default(), 0)
        else {
            continue;
        };
        let turn = if strong == Color::White { 0 } else { 56 };
        let wins = kpk::probe(to_move == strong, own ^ turn, other ^ turn, pawn ^ turn);
        let expected = match (wins, to_move == strong) {
            (false, _) => Wdl::Draw,
            (true, true) => Wdl::Win,
            (true, false) => Wdl::Loss,
        };
        won += u32::from(wins);
        if tables.probe_wdl(&mut board) != Some(expected) {
            wrong.push(board.to_fen());
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong, first {:?}",
        wrong.len(),
        &wrong[..1]
    );
    assert!(won > 200_000, "{won}");
}

/// A probe leaves the board as it was, with an answer and without one.
#[test]
fn a_probe_leaves_the_board_as_it_was() {
    let tables = Tablebases::open(FIXTURE);
    for (fen, result, distance) in [
        ("8/8/8/3k4/8/8/4K2R/8 w - - 0 1", true, true),
        ("8/8/8/8/k1Pp4/8/8/K7 b - c3 0 1", true, true),
        // The pawn it can take leaves a table, but there is none before that.
        ("8/8/8/3p4/2k5/8/8/K2R4 w - - 0 1", false, false),
        // The promotions of a won position lead to a table that is not here.
        ("8/1P6/8/8/k7/p7/8/2K5 w - - 0 1", true, false),
    ] {
        let mut position = board(fen);
        assert_eq!(tables.probe_wdl(&mut position).is_some(), result, "{fen}");
        assert_eq!(tables.probe_dtz(&mut position).is_some(), distance, "{fen}");
        assert_eq!(position.to_fen(), fen);
        assert_eq!(position.hash(), board(fen).hash());
        position.check_consistency().expect("a consistent board");
    }
}

#[test]
fn what_no_table_covers_has_no_answer() {
    let tables = Tablebases::open(FIXTURE);
    let ask = |tables: &Tablebases, fen: &str| {
        let mut board = board(fen);
        (tables.probe_wdl(&mut board), tables.probe_dtz(&mut board))
    };
    let bare_kings = "8/8/3k4/8/8/3K4/8/8 w - - 0 1";
    assert_eq!(ask(&tables, bare_kings), (Some(Wdl::Draw), Some(0)));
    assert_eq!(ask(&Tablebases::empty(), bare_kings), (None, None));
    for fen in [
        "8/8/8/3k4/8/8/8/4K2R w K - 0 1",
        "8/8/8/3k4/8/8/4K2R/6B1 w - - 0 1",
        "8/8/8/3kr3/8/8/3PK2R/6B1 w - - 0 1",
    ] {
        assert_eq!(ask(&tables, fen), (None, None), "{fen}");
    }
}

/// Distances with a known mate: the queen mates in one, the lone king is
/// mated, and a pawn that promotes at once has the shortest way.
#[test]
fn distances_end_where_the_game_does() {
    let tables = Tablebases::open(FIXTURE);
    for (fen, distance) in [
        ("k7/8/1K6/8/8/8/8/6Q1 w - - 0 1", 1),
        ("k7/1Q6/1K6/8/8/8/8/8 b - - 0 1", -1),
        ("8/1P6/8/8/8/8/k7/2K5 w - - 0 1", 1),
        ("k7/2Q5/2K5/8/8/8/8/8 b - - 0 1", 0),
    ] {
        assert_eq!(tables.probe_dtz(&mut board(fen)), Some(distance), "{fen}");
    }
    let mut before = board("k7/8/1K6/8/8/8/8/6Q1 w - - 0 1");
    for (mv, distance) in [("g1g8", 1), ("g1h1", 3)] {
        let mv = before.parse_move(mv).expect("a legal move");
        before.make_move(mv);
        assert_eq!(tables.probe_last_move(&mut before), Some(distance), "{mv}");
        before.unmake_move(mv);
    }
}

/// A promotion that mates has its distance although the table of what it
/// leads to is missing; one that does not mate has none.
#[test]
fn a_mating_promotion_needs_no_table() {
    let tables = Tablebases::open(FIXTURE);
    let mut before = board("k7/2P5/1K6/8/8/8/7p/8 w - - 0 1");
    for (mv, distance) in [("c7c8q", Some(1)), ("c7c8r", Some(1)), ("c7c8n", None)] {
        let mv = before.parse_move(mv).expect("a legal move");
        before.make_move(mv);
        assert_eq!(tables.probe_last_move(&mut before), distance, "{mv}");
        before.unmake_move(mv);
    }
}

/// The few positions of the kings' own numbering that are not drawn: two
/// knights that mate in one, and the king they have mated.
#[test]
fn two_knights_win_only_where_they_mate() {
    let tables = Tablebases::open(FIXTURE);
    for (fen, expected) in [
        ("K1n5/2k5/8/8/n7/8/8/8 b - - 0 1", (Wdl::Win, 1)),
        ("6k1/8/7K/4n3/5n2/8/8/8 b - - 0 1", (Wdl::Win, 1)),
        ("K1n5/2k5/1n6/8/8/8/8/8 w - - 0 1", (Wdl::Loss, -1)),
        ("8/8/8/8/1N6/1N6/2K5/k7 b - - 0 1", (Wdl::Loss, -1)),
        ("K1n5/2k5/8/8/n7/8/8/8 w - - 0 1", (Wdl::Draw, 0)),
    ] {
        let mut board = board(fen);
        let answer = (tables.probe_wdl(&mut board), tables.probe_dtz(&mut board));
        assert_eq!(answer, (Some(expected.0), Some(expected.1)), "{fen}");
    }
}

/// A folder of tables in which every position has one value.
struct FlatTables(PathBuf);

impl FlatTables {
    fn new(name: &str, tables: &[(&str, Kind, [u8; 2])]) -> Self {
        let folder = std::env::temp_dir().join(format!("rarog-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("create a folder");
        for (name, kind, values) in tables {
            let file = folder.join(format!("{name}.{}", kind.extension()));
            std::fs::write(file, Self::file(name, *kind, *values)).expect("write a table");
        }
        Self(folder)
    }

    /// The file of the table `name` with one value for each side to move.
    fn file(name: &str, kind: Kind, values: [u8; 2]) -> Vec<u8> {
        let men = Men::parse(name).expect("a table's name");
        let mut codes = men.codes();
        let (files, others) = match men.lead {
            Lead::Pawns { code, others, .. } => {
                codes.sort_by_key(|&other| (other & 7 != 1, other != code));
                (4, others != 0)
            }
            _ => (1, false),
        };
        let mut file = match kind {
            Kind::Wdl => vec![0x71, 0xE8, 0x23, 0x5D],
            Kind::Dtz => vec![0xD7, 0x66, 0x0C, 0xA5],
        };
        file.push(u8::from(!men.symmetric()) | u8::from(files == 4) << 1);
        for _ in 0..files {
            file.push(0x00);
            if others {
                file.push(0x11);
            }
            file.extend(codes.iter().map(|code| code << 4 | code));
        }
        if !file.len().is_multiple_of(2) {
            file.push(0);
        }
        let sides = if kind == Kind::Wdl { 2 } else { 1 };
        for _ in 0..files {
            for value in &values[..sides] {
                file.extend([0x80, *value]);
            }
        }
        file.resize(file.len().next_multiple_of(64) + 16, 0);
        file
    }

    fn open(&self) -> Tablebases {
        Tablebases::open(self.0.to_str().expect("a Unicode path"))
    }
}

impl Drop for FlatTables {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Where the position without the right to take in passing is stalemate, the
/// capture is forced and its result counts, however bad.
#[test]
fn a_forced_capture_in_passing_is_not_stalemate() {
    // Every position with the queen's side to move is won, the others lost;
    // those with a pawn each are drawn, as a stalemate is.
    let folder = FlatTables::new(
        "tables-stalemate",
        &[
            ("KQPvKP", Kind::Wdl, [2, 2]),
            ("KQvKP", Kind::Wdl, [4, 0]),
            ("KQvK", Kind::Wdl, [4, 0]),
        ],
    );
    let tables = folder.open();
    let ask = |fen: &str| {
        let mut board = board(fen);
        (tables.probe_wdl(&mut board), tables.probe_dtz(&mut board))
    };
    // The king on a1 has no move and the pawn is blocked but for the capture.
    let forced = ask("8/8/1k6/pP6/8/8/2q5/K7 w - a6 0 1");
    assert_eq!(forced, (Some(Wdl::Loss), Some(-1)));
    assert_eq!(
        ask("8/8/1k6/pP6/8/8/2q5/K7 w - - 0 1").0,
        Some(Wdl::Draw),
        "stalemate"
    );
    // With a square for the king the draw stands.
    assert_eq!(ask("8/8/1k6/pP6/8/8/3q4/K7 w - a6 0 1").0, Some(Wdl::Draw));
    assert!(tables.take_damaged().is_empty());
}

/// Threads that need a table for the first time all wait for the one that
/// opens it, and get its answers.
#[test]
fn threads_share_a_tables_first_opening() {
    const FENS: [&str; 4] = [
        "8/8/8/3k4/8/8/4K2R/8 w - - 0 1",
        "8/1P1k4/8/8/8/8/8/K7 w - - 0 1",
        "8/2p5/8/1P6/8/8/k7/3K4 b - - 0 1",
        "8/3kr3/8/8/8/8/4RK2/8 w - - 0 1",
    ];
    let answers = |tables: &Tablebases| {
        FENS.map(|fen| {
            let mut board = board(fen);
            (tables.probe_wdl(&mut board), tables.probe_dtz(&mut board))
        })
    };
    let expected = answers(&Tablebases::open(FIXTURE));
    for _ in 0..50 {
        let tables = Tablebases::open(FIXTURE);
        let start = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    start.wait();
                    assert_eq!(answers(&tables), expected);
                });
            }
        });
        assert!(tables.take_damaged().is_empty());
    }
}

/// What the committed tables do not show: results that the fifty-move rule
/// changes, a symmetric table marked for the other side, and a stored distance
/// that says nothing because a capture wins.
#[test]
fn distances_of_flat_tables() {
    let folder = FlatTables::new(
        "tables-distances",
        &[
            ("KQvKR", Kind::Wdl, [3, 1]),
            ("KQvKR", Kind::Dtz, [4, 0]),
            ("KRvKR", Kind::Wdl, [2, 2]),
            ("KRvKR", Kind::Dtz, [6, 0]),
            ("KRvKB", Kind::Wdl, [4, 0]),
            ("KRvKB", Kind::Dtz, [6, 0]),
            ("KBvKN", Kind::Wdl, [2, 2]),
            ("KBvKN", Kind::Dtz, [4, 0]),
            ("KBvK", Kind::Wdl, [3, 1]),
            ("KNvKN", Kind::Wdl, [4, 4]),
            ("KNvKN", Kind::Dtz, [6, 0]),
            ("KQvK", Kind::Wdl, [4, 0]),
            ("KRvK", Kind::Wdl, [4, 0]),
        ],
    );
    // The side to move marked in the symmetric table's one part.
    let marked = folder.0.join("KNvKN.rtbz");
    let mut file = std::fs::read(&marked).expect("the table just written");
    let part = file
        .iter()
        .rposition(|&byte| byte == 0x80)
        .expect("its flags");
    file[part] |= 1;
    std::fs::write(&marked, file).expect("write the table again");

    let tables = folder.open();
    for (what, fen, distance) in [
        (
            "a cursed win, in moves",
            "8/8/8/8/3k3r/8/8/KQ6 w - - 0 1",
            109,
        ),
        (
            "a step to a cursed win",
            "8/8/8/8/3k3r/8/8/KQ6 b - - 0 1",
            -110,
        ),
        ("a win", "8/8/8/8/3k3b/8/8/KR6 w - - 0 1", 13),
        ("a capture that wins", "8/8/8/8/1b5k/8/8/KR6 w - - 0 1", 1),
        (
            "a capture that wins too late",
            "8/8/8/8/3n4/7k/1B6/K7 w - - 0 1",
            101,
        ),
        (
            "the mark of a symmetric table",
            "8/8/8/8/3k3n/8/8/KN6 w - - 0 1",
            13,
        ),
        ("from Black's side", "8/8/8/8/3k3n/8/8/KN6 b - - 0 1", 13),
    ] {
        assert_eq!(tables.probe_dtz(&mut board(fen)), Some(distance), "{what}");
    }
    assert!(tables.take_damaged().is_empty());
}

/// Tables can be missing: a pawn move that keeps the win is found although
/// another pawn's promotion, which comes first, has no table.
#[test]
fn a_missing_promotion_hides_no_winning_pawn_move() {
    let folder = FlatTables::new("tables-promotion", &[("KPPvK", Kind::Wdl, [4, 0])]);
    let tables = folder.open();
    let two_pawns = "8/1P6/8/8/8/k7/6P1/3K4 w - - 0 1";
    assert_eq!(tables.probe_dtz(&mut board(two_pawns)), Some(1));
    // With every pawn on the seventh rank nothing is known.
    let promotions = "8/1P4P1/8/8/8/k7/8/3K4 w - - 0 1";
    assert_eq!(tables.probe_dtz(&mut board(promotions)), None);
}
