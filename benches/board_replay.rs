//! Deterministic board-only replay over established game positions.
//!
//! The position corpus, legal-move ordering and sampled tree shape fix one
//! stream for every build. Preflight fingerprints move lists, query results
//! and board state before timing. Each timed mode plays the same transitions;
//! `none` is the transition/dispatch control for marginal query costs.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use rarog::board::{Board, Color, Move, MoveList, PRODUCTION_SEE_VALUES};

const GEN: u8 = 1 << 0;
const CHECK_FIRST: u8 = 1 << 1;
const CHECK_MORE: u8 = 1 << 2;
const SEE_CAPTURE: u8 = 1 << 3;
const SEE_QUIET: u8 = 1 << 4;
const LEGAL: u8 = 1 << 5;
const STAGED: u8 = 1 << 6;
const ALL: u8 = GEN | CHECK_FIRST | CHECK_MORE | SEE_CAPTURE | SEE_QUIET | LEGAL | STAGED;
const MODES: [(&str, u8); 9] = [
    ("none", 0),
    ("gen", GEN),
    ("staged", STAGED),
    ("check-first", CHECK_FIRST),
    ("check-many", CHECK_FIRST | CHECK_MORE),
    ("see-captures", SEE_CAPTURE),
    ("see-quiets", SEE_QUIET),
    ("legal", LEGAL),
    ("all", ALL),
];

const PAIR_DEPTH: u8 = 2;
const SAMPLES: usize = 7;
const DEFAULT_SAMPLE_MS: u64 = 35;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x100_0000_01b3;

#[derive(Clone, Copy)]
enum Op {
    Make(Move),
    Unmake(Move),
    Generate,
    Staged,
    Check(Move, u8),
    See(Move, i32, u8),
    Legal(Move, bool),
}

impl Op {
    fn mask(self) -> u8 {
        match self {
            Self::Make(_) | Self::Unmake(_) => 0,
            Self::Generate => GEN,
            Self::Staged => STAGED,
            Self::Check(_, bit) | Self::See(_, _, bit) => bit,
            Self::Legal(_, _) => LEGAL,
        }
    }
}

struct Root {
    board: Board,
    ops: Vec<Op>,
}

struct Args {
    positions: PathBuf,
    preflight_only: bool,
    sample_ms: u64,
}

fn args() -> Args {
    let manifest = option_env!("CARGO_MANIFEST_DIR").unwrap_or(".");
    let mut result = Args {
        positions: PathBuf::from(manifest).join("tests/data/board-v2.tsv"),
        preflight_only: false,
        sample_ms: DEFAULT_SAMPLE_MS,
    };
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--positions") => {
                result.positions = args.next().expect("--positions requires a path").into();
            }
            Some("--preflight-only") => result.preflight_only = true,
            Some("--sample-ms") => {
                result.sample_ms = args
                    .next()
                    .and_then(|value| value.to_str()?.parse().ok())
                    .filter(|value| (1..=1_000).contains(value))
                    .expect("--sample-ms requires a number from 1 to 1000");
            }
            _ => panic!("unknown argument {arg:?}"),
        }
    }
    result
}

fn state_key(board: &Board, hash: u64) -> u64 {
    [
        board.hash(),
        board.pawn_key(),
        board.minor_key(),
        board.non_pawn_key(Color::White),
        board.non_pawn_key(Color::Black),
        board.checkers().0,
        u64::from(board.halfmove_clock()),
        u64::from(board.fullmove()),
    ]
    .into_iter()
    .fold(hash, digest)
}

fn digest(hash: u64, value: u64) -> u64 {
    (hash ^ value).wrapping_mul(FNV_PRIME)
}

fn sorted_moves(list: &MoveList) -> Vec<Move> {
    let mut moves = list.as_slice().to_vec();
    moves.sort_unstable_by_key(|mv| mv.0);
    moves
}

fn freeze_tree(board: &mut Board, depth: u8, path: usize, ops: &mut Vec<Op>) {
    ops.push(Op::Generate);
    let moves = sorted_moves(&board.generate_legal_movelist());
    if moves.is_empty() {
        return;
    }
    if !board.is_in_check() {
        ops.push(Op::Staged);
    }

    let chosen = moves[path % moves.len()];
    ops.push(Op::Legal(chosen, true));
    // A legal move always lands on an empty or opposing square, so the
    // reverse of that move has no friendly source in the current position.
    ops.push(Op::Legal(
        Move::new(chosen.to_sq(), chosen.from_sq(), 0),
        false,
    ));

    // All root moves give the same query coverage as a static corpus bench.
    // Child nodes sample from the full list and preserve an ordered, varying
    // sequence of generation, check, capture/quiet SEE and board transitions.
    let stride = if depth == PAIR_DEPTH { 1 } else { 4 };
    for (index, &mv) in moves.iter().skip(path % stride).step_by(stride).enumerate() {
        let check_class = if index == 0 { CHECK_FIRST } else { CHECK_MORE };
        ops.push(Op::Check(mv, check_class));
        let see_class = if mv.is_capture() || mv.is_promo() {
            SEE_CAPTURE
        } else {
            SEE_QUIET
        };
        let threshold = match (index + path) % 4 {
            0 | 1 => 0,
            2 => -75,
            _ => 40,
        };
        ops.push(Op::See(mv, threshold, see_class));
    }

    if depth > 0 {
        let other = moves[(path + moves.len() / 2) % moves.len()];
        for (index, mv) in [chosen, other]
            .into_iter()
            .take(moves.len().min(2))
            .enumerate()
        {
            ops.push(Op::Make(mv));
            board.make_move(mv);
            freeze_tree(
                board,
                depth - 1,
                path.wrapping_mul(3).wrapping_add(index + 1),
                ops,
            );
            board.unmake_move(mv);
            ops.push(Op::Unmake(mv));
        }
    }
}

fn verify(roots: &mut [Root]) -> u64 {
    let mut hash = FNV_OFFSET;
    let mut list = MoveList::new();
    for root in roots {
        let board = &mut root.board;
        let fen = board.to_fen();
        hash = fen
            .bytes()
            .fold(hash, |value, byte| digest(value, u64::from(byte)));
        let start = state_key(board, FNV_OFFSET);
        for &op in &root.ops {
            hash = digest(hash, u64::from(op.mask()));
            match op {
                Op::Make(mv) => {
                    board.make_move(mv);
                    hash = state_key(board, digest(hash, u64::from(mv.0)));
                }
                Op::Unmake(mv) => {
                    board.unmake_move(mv);
                    hash = state_key(board, digest(hash, u64::from(mv.0)));
                }
                Op::Generate => {
                    board.generate_legal_movelist_into(&mut list);
                    hash = list
                        .as_slice()
                        .iter()
                        .fold(hash, |value, mv| digest(value, u64::from(mv.0)));
                }
                Op::Staged => {
                    let pins = board.generate_legal_captures_pinned_into(&mut list);
                    hash = list
                        .as_slice()
                        .iter()
                        .fold(hash, |value, mv| digest(value, u64::from(mv.0)));
                    board.generate_legal_quiets_pinned_into(pins, &mut list);
                    hash = list
                        .as_slice()
                        .iter()
                        .fold(hash, |value, mv| digest(value, u64::from(mv.0)));
                }
                Op::Check(mv, _) => {
                    let actual = board.gives_check(mv);
                    board.make_move(mv);
                    assert_eq!(
                        actual,
                        board.is_in_check(),
                        "gives-check mismatch: {fen}, {mv:?}"
                    );
                    board.unmake_move(mv);
                    hash = digest(digest(hash, u64::from(mv.0)), u64::from(actual));
                }
                Op::See(mv, threshold, _) => {
                    let result =
                        board.see_ge_exchange_with_values(mv, threshold, PRODUCTION_SEE_VALUES);
                    hash = digest(
                        digest(
                            digest(hash, u64::from(mv.0)),
                            u64::from(u32::from_le_bytes(threshold.to_le_bytes())),
                        ),
                        u64::from(result),
                    );
                }
                Op::Legal(mv, expected) => {
                    assert_eq!(
                        board.is_legal(mv),
                        expected,
                        "legality mismatch: {fen}, {mv:?}"
                    );
                    hash = digest(digest(hash, u64::from(mv.0)), u64::from(expected));
                }
            }
        }
        assert_eq!(board.to_fen(), fen, "preflight board restoration");
        assert_eq!(
            state_key(board, FNV_OFFSET),
            start,
            "preflight keys restored"
        );
    }
    hash
}

fn replay(roots: &mut [Root], mask: u8) {
    let mut list = MoveList::new();
    for root in roots {
        let board = &mut root.board;
        for &op in &root.ops {
            match op {
                Op::Make(mv) => board.make_move(mv),
                Op::Unmake(mv) => board.unmake_move(mv),
                Op::Generate if mask & GEN != 0 => {
                    board.generate_legal_movelist_into(&mut list);
                    black_box(list.as_slice());
                }
                Op::Staged if mask & STAGED != 0 => {
                    let pins = board.generate_legal_captures_pinned_into(&mut list);
                    black_box(list.as_slice());
                    board.generate_legal_quiets_pinned_into(pins, &mut list);
                    black_box(list.as_slice());
                }
                Op::Check(mv, bit) if mask & bit != 0 => {
                    black_box(board.gives_check(mv));
                }
                Op::See(mv, threshold, bit) if mask & bit != 0 => {
                    black_box(board.see_ge_exchange_with_values(
                        mv,
                        threshold,
                        PRODUCTION_SEE_VALUES,
                    ));
                }
                Op::Legal(mv, _) if mask & LEGAL != 0 => {
                    black_box(board.is_legal(mv));
                }
                _ => {}
            }
        }
        black_box(board);
    }
}

fn read_positions(path: &PathBuf) -> Vec<Root> {
    let positions = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    positions
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .enumerate()
        .map(|(index, line)| {
            let fen = line.split('|').nth(2).unwrap_or(line);
            let mut board = Board::from_fen(fen)
                .unwrap_or_else(|error| panic!("position {} ({fen}): {error}", index + 1));
            let mut ops = Vec::new();
            freeze_tree(&mut board, PAIR_DEPTH, index, &mut ops);
            // Recording has already reserved the maximum replay history by
            // playing and unplaying every branch on this same board instance.
            Root { board, ops }
        })
        .collect()
}

fn main() {
    let args = args();
    let mut roots = read_positions(&args.positions);
    assert!(!roots.is_empty(), "the position corpus is empty");
    let ops: Vec<Op> = roots
        .iter()
        .flat_map(|root| root.ops.iter().copied())
        .collect();
    let records = ops.len();
    let transitions = ops.iter().filter(|op| op.mask() == 0).count();
    let checksum = verify(&mut roots);
    println!("profile\trarog-board-replay-v1");
    println!(
        "preflight\t{}\t{records}\t{transitions}\t{checksum:016x}",
        roots.len()
    );
    for (mode, mask) in MODES {
        let queries = ops.iter().filter(|op| op.mask() & mask != 0).count();
        println!("work\t{mode}\t{queries}");
    }
    if args.preflight_only {
        return;
    }

    let duration = Duration::from_millis(args.sample_ms);
    for (_, mask) in MODES {
        replay(&mut roots, mask);
    }
    // Individual samples are retained. The outer driver pairs/interleaves
    // executables. Reversing the mode order helps avoid within-process drift.
    for sample in 0..SAMPLES {
        for index in 0..MODES.len() {
            let slot = if sample % 2 == 0 {
                index
            } else {
                MODES.len() - index - 1
            };
            let (mode, mask) = MODES[slot];
            let start = Instant::now();
            let mut passes = 0u32;
            let elapsed = loop {
                replay(&mut roots, black_box(mask));
                passes += 1;
                let elapsed = start.elapsed();
                if elapsed >= duration {
                    break elapsed;
                }
            };
            let ns_per_pass = elapsed.as_secs_f64() * 1e9 / f64::from(passes);
            println!("sample\t{mode}\t{sample}\t{passes}\t{ns_per_pass:.3}");
        }
    }
    assert_eq!(
        verify(&mut roots),
        checksum,
        "post-timing replay changed board state"
    );
}
