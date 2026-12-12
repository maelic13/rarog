use super::*;

fn played(fen: &str, moves: &[&str]) -> Board {
    let mut board = Board::from_fen(fen).expect("a legal FEN");
    for mv in moves {
        assert!(board.play_uci(mv), "{mv} is legal");
    }
    board
}

fn start(moves: &[&str]) -> Board {
    played(STARTING_FEN, moves)
}

#[test]
fn the_non_pawn_key_is_its_pieces_keys_king_included_xored() {
    fn from_scratch(board: &Board, color: Color) -> u64 {
        let mut key = 0;
        for piece in [
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
            Piece::King,
        ] {
            for sq in board.pieces(color, piece) {
                key ^= ZOBRIST.piece(color, piece, sq);
            }
        }
        key
    }
    fn check(board: &Board) {
        for color in [Color::White, Color::Black] {
            assert_eq!(
                board.non_pawn_key(color),
                from_scratch(board, color),
                "{color:?} in {}",
                board.to_fen()
            );
        }
    }
    for fen in [
        STARTING_FEN,
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r1bq1rk1/pP3ppp/2n2n2/2b5/8/2N2N2/PPP2PPP/R1BQKB1R w KQ - 0 9",
        "4k3/8/8/8/8/8/8/4K3 b - - 0 1",
    ] {
        let mut board = Board::from_fen(fen).expect("a legal FEN");
        check(&board);
        // Every move, its key after it and after unmaking it: captures,
        // castling, promotions and king moves change the key.
        for mv in board.generate_legal_moves() {
            let before = [Color::White, Color::Black].map(|c| board.non_pawn_key(c));
            board.make_move(mv);
            check(&board);
            board.unmake_move(mv);
            let after = [Color::White, Color::Black].map(|c| board.non_pawn_key(c));
            assert_eq!(before, after, "{mv:?} in {fen}");
        }
    }
}

#[test]
fn a_null_move_ends_the_window_and_unmaking_restores_it() {
    let mut board = start(&["g1f3", "g8f6", "f3g1"]);
    assert_eq!(board.plies_from_null, 3);
    board.make_null_move();
    assert_eq!(board.plies_from_null, 0);
    board.unmake_null_move();
    assert_eq!(board.plies_from_null, 3);
    let mv = board.parse_move("f6g8").expect("legal");
    board.make_move(mv);
    assert_eq!(board.plies_from_null, 4);
    board.unmake_move(mv);
    assert_eq!(board.plies_from_null, 3);
}

#[test]
fn the_board_draw_needs_a_repetition_inside_the_search_or_two() {
    let once = start(&["g1f3", "g8f6", "f3g1", "f6g8"]);
    assert!(
        once.is_draw_at(5),
        "four plies back, inside a search five deep"
    );
    assert!(!once.is_draw_at(4), "four plies back is the root");
    let twice = start(&[
        "g1f3", "g8f6", "f3g1", "f6g8", "g1f3", "g8f6", "f3g1", "f6g8",
    ]);
    assert!(twice.is_draw_at(1), "a third occurrence");
    assert!(!Board::starting_position().is_draw_at(1));
}

#[test]
fn dead_material_is_the_board_rule() {
    let dead = |fen: &str| {
        Board::from_fen(fen)
            .expect("a legal FEN")
            .is_dead_material()
    };
    assert!(dead("8/8/4k3/8/8/4K3/8/8 w - - 0 1"), "bare kings");
    assert!(dead("8/8/4k3/8/8/4K3/4N3/8 w - - 0 1"), "a knight");
    assert!(dead("8/8/4k3/8/8/4K3/4B3/8 b - - 0 1"), "a bishop");
    assert!(dead("8/4n3/4k3/8/8/4K3/4B3/8 w - - 0 1"), "a minor each");
    assert!(
        !dead("k7/4n3/8/8/8/4K3/4B3/8 w - - 0 1"),
        "a king in a corner"
    );
    assert!(
        !dead("8/8/4k3/8/8/4K3/3BN3/8 w - - 0 1"),
        "bishop and knight"
    );
    assert!(
        dead("8/8/4k3/8/8/4K3/2B1B3/8 w - - 0 1"),
        "bishops on one colour"
    );
    assert!(
        !dead("8/8/4k3/8/8/4K3/3BB3/8 w - - 0 1"),
        "bishops on both colours"
    );
    assert!(!dead("8/8/4k3/8/8/4K3/4P3/8 w - - 0 1"), "a pawn");
}
