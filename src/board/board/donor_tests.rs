use super::*;

/// The keys Stockfish's search reads, rebuilt from the squares with
/// Stockfish's definitions over Rarog's tables: the raw key; the pawns'; both
/// sides' knights and bishops (no king); one side's knights, bishops, rooks,
/// queens and king; the three derived ones with the side to move, 0 or 1,
/// XORed in, each starting from 0.
fn keys_from_scratch(board: &Board) -> (u64, u64, u64, [u64; 2]) {
    let stm = board.side_to_move() as u64;
    let mut raw = 0;
    let mut pawn = 0;
    let mut minor = 0;
    let mut non_pawn = [0; 2];
    for index in 0..64 {
        let sq = Square(index);
        let Some((color, piece)) = board.piece_at(sq) else {
            continue;
        };
        let key = ZOBRIST.piece(color, piece, sq);
        raw ^= key;
        match piece {
            Piece::Pawn => pawn ^= key,
            Piece::Knight | Piece::Bishop => {
                minor ^= key;
                non_pawn[color as usize] ^= key;
            }
            Piece::Rook | Piece::Queen | Piece::King => non_pawn[color as usize] ^= key,
        }
    }
    if board.side_to_move() == Color::Black {
        raw ^= ZOBRIST.side();
    }
    raw ^= ZOBRIST.castling(board.castling());
    if let Some(ep) = board.ep_square() {
        raw ^= ZOBRIST.ep(ep.file());
    }
    (
        raw,
        pawn ^ stm,
        minor ^ stm,
        [non_pawn[0] ^ stm, non_pawn[1] ^ stm],
    )
}

/// Stockfish's `adjust_key50`, written out independently.
fn key50_by_formula(key: u64, rule50: i32) -> u64 {
    if rule50 < 14 {
        return key;
    }
    let seed = u64::try_from((rule50 - 14) / 8).unwrap();
    let lcg = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    key ^ (lcg << 1)
}

fn assert_keys(board: &Board, context: &str) {
    let (raw, pawn, minor, non_pawn) = keys_from_scratch(board);
    assert_eq!(board.hash(), raw, "raw key, {context}");
    assert_eq!(board.donor_pawn_key(), pawn, "pawn key, {context}");
    assert_eq!(board.minor_piece_key(), minor, "minor-piece key, {context}");
    for color in [Color::White, Color::Black] {
        assert_eq!(
            board.donor_non_pawn_key(color),
            non_pawn[color as usize],
            "non-pawn key of {color:?}, {context}"
        );
    }
    assert_eq!(
        board.key(),
        key50_by_formula(raw, i32::from(board.halfmove_clock())),
        "adjusted key, {context}"
    );
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Move(Move),
    RarogNull,
    DonorNull,
}

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn derived_keys_equal_their_definition_after_moves_unmoves_and_null_moves() {
    let fens = [
        STARTING_FEN,
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "4k3/1P6/8/2pP4/8/8/6p1/4K2R w K c6 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    ];
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut checked = 0;
    for fen in fens {
        for _ in 0..20 {
            let mut board = Board::from_fen(fen).expect("FEN");
            let initial = (board.hash(), board.to_fen());
            let mut steps: Vec<Step> = Vec::new();
            for ply in 0..120 {
                let roll = next(&mut seed) % 100;
                if roll < 15 && !steps.is_empty() {
                    match steps.pop().expect("a step") {
                        Step::Move(mv) => board.unmake_move(mv),
                        Step::RarogNull => board.unmake_null_move(),
                        Step::DonorNull => board.undo_null_move(),
                    }
                } else if roll < 22 && !board.is_in_check() {
                    if roll < 18 {
                        board.make_null_move();
                        steps.push(Step::RarogNull);
                    } else {
                        board.do_null_move();
                        steps.push(Step::DonorNull);
                    }
                } else {
                    let moves = board.generate_legal_moves();
                    if moves.is_empty() {
                        break;
                    }
                    let mv = moves[usize::try_from(next(&mut seed) % moves.len() as u64).unwrap()];
                    board.make_move(mv);
                    steps.push(Step::Move(mv));
                }
                assert_keys(&board, &format!("{fen}, ply {ply}, {steps:?}"));
                checked += 1;
            }
            while let Some(step) = steps.pop() {
                match step {
                    Step::Move(mv) => board.unmake_move(mv),
                    Step::RarogNull => board.unmake_null_move(),
                    Step::DonorNull => board.undo_null_move(),
                }
                assert_keys(&board, "unwinding");
            }
            assert_eq!((board.hash(), board.to_fen()), initial);
        }
    }
    assert!(checked > 5_000, "{checked} states");
}

#[test]
fn the_rule50_adjustment_follows_stockfish_formula() {
    let keys = [0, 1, 0x0123_4567_89AB_CDEF, u64::MAX, 0xD11F_BEA0_AB4C_AB79];
    for key in keys {
        for rule50 in 0..=255 {
            assert_eq!(adjust_key50(key, rule50), key50_by_formula(key, rule50));
        }
        for rule50 in 0..14 {
            assert_eq!(adjust_key50(key, rule50), key);
        }
    }
    // The first adjusted band, 14 to 21, XORs make_key(0) shifted once.
    assert_eq!(make_key(0), 1_442_695_040_888_963_407);
    assert_eq!(adjust_key50(0, 14), 2_885_390_081_777_926_814);
    assert_eq!(adjust_key50(0, 21), 2_885_390_081_777_926_814);
    assert_ne!(adjust_key50(0, 22), adjust_key50(0, 21));
    // The board's key is the raw key adjusted at its own clock.
    let board = Board::from_fen("k7/8/8/8/8/8/8/K6R w - - 37 80").expect("FEN");
    assert_eq!(board.key(), key50_by_formula(board.hash(), 37));
    assert_ne!(board.key(), board.hash());
}

#[test]
fn stockfish_null_move_keeps_the_clock_and_restarts_the_window() {
    // White's d2-d4 leaves an en-passant capture for the pawn on e4.
    let mut board = Board::from_fen("4k3/8/8/8/4p3/8/3P4/4K1N1 w - - 7 30").expect("FEN");
    assert!(board.play_uci("d2d4"));
    assert!(board.play_uci("e8d7"));
    assert!(board.play_uci("g1f3"));
    let before = (board.hash(), board.to_fen(), board.game_ply());
    assert_eq!(board.rule50_count(), 2);
    assert_eq!(board.rep_window(), 2);
    assert_eq!(board.ep_square(), None);

    board.do_null_move();
    assert_eq!(board.rule50_count(), 2, "the clock stays");
    assert_eq!(board.rep_window(), 0);
    assert_eq!(board.donor_captured_piece(), DonorPiece::NONE);
    assert_eq!(board.game_ply(), before.2, "a null move is no game ply");
    assert_eq!(board.hash(), before.0 ^ ZOBRIST.side());
    let mv = board.parse_move("f3g1").expect("legal");
    board.make_move(mv);
    assert_eq!(board.rule50_count(), 3);
    assert_eq!(board.rep_window(), 1);
    assert_eq!(board.game_ply(), before.2 + 1);
    board.unmake_move(mv);
    board.undo_null_move();
    assert_eq!((board.hash(), board.to_fen(), board.game_ply()), before);

    // Rarog's own null move advances the clock.
    board.make_null_move();
    assert_eq!(board.rule50_count(), 3);
    board.unmake_null_move();
    assert_eq!((board.hash(), board.to_fen(), board.game_ply()), before);

    // The en-passant square and its key go.
    let mut ep = Board::from_fen("4k3/8/8/8/4p3/8/3P4/4K3 w - - 0 1").expect("FEN");
    assert!(ep.play_uci("d2d4"));
    let square = ep.ep_square().expect("e4 can take on d3");
    let with_ep = ep.hash();
    ep.do_null_move();
    assert_eq!(ep.ep_square(), None);
    assert_eq!(
        ep.hash(),
        with_ep ^ ZOBRIST.ep(square.file()) ^ ZOBRIST.side()
    );
    ep.undo_null_move();
    assert_eq!((ep.hash(), ep.ep_square()), (with_ep, Some(square)));
}

#[test]
fn stockfish_view_of_a_move() {
    let raw = |from: Square, to: Square, kind: u16, promotion: u16| {
        kind << 14 | promotion << 12 | u16::from(from.0) << 6 | u16::from(to.0)
    };
    let cases = [
        (
            Move::new(Square::E1, Square::G1, CASTLE_KINGSIDE),
            raw(Square::E1, Square::H1, 3, 0),
        ),
        (
            Move::new(Square::E1, Square::C1, CASTLE_QUEENSIDE),
            raw(Square::E1, Square::A1, 3, 0),
        ),
        (
            Move::new(Square::E8, Square::G8, CASTLE_KINGSIDE),
            raw(Square::E8, Square::H8, 3, 0),
        ),
        (
            Move::new(Square::E8, Square::C8, CASTLE_QUEENSIDE),
            raw(Square::E8, Square::A8, 3, 0),
        ),
        (
            Move::new(Square::E5, Square::D6, EN_PASSANT),
            raw(Square::E5, Square::D6, 2, 0),
        ),
        (
            Move::new(Square::A7, Square::A8, PROMO_KNIGHT),
            raw(Square::A7, Square::A8, 1, 0),
        ),
        (
            Move::new(Square::A7, Square::B8, PROMO_CAPTURE_QUEEN),
            raw(Square::A7, Square::B8, 1, 3),
        ),
        (
            Move::new(Square::B7, Square::B8, PROMO_ROOK),
            raw(Square::B7, Square::B8, 1, 2),
        ),
        (
            Move::new(Square::E2, Square::E4, DOUBLE_PUSH),
            raw(Square::E2, Square::E4, 0, 0),
        ),
        (
            Move::new(Square::G1, Square::F3, QUIET),
            raw(Square::G1, Square::F3, 0, 0),
        ),
        (
            Move::new(Square::G1, Square::F3, CAPTURE),
            raw(Square::G1, Square::F3, 0, 0),
        ),
        (Move::NULL, 0),
    ];
    for (mv, expected) in cases {
        assert_eq!(mv.donor_raw(), expected, "{mv:?}");
        assert_eq!(mv.donor_from_to(), usize::from(expected & 0xFFF), "{mv:?}");
        assert_eq!(u16::from(mv.donor_to_sq().0), expected & 63, "{mv:?}");
    }
}
