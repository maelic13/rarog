//! `position`: the board a `startpos` or `fen` line and its moves describe.

use crate::board::{Board, UciMove};

/// The position `args` describe, `None` when they name none (no arguments, or
/// a first word that is neither `startpos` nor `fen`), or why they cannot be
/// read.
pub fn parse(args: &[String]) -> Result<Option<Board>, String> {
    let (position, moves) = args
        .split_once(|part| part == "moves")
        .unwrap_or((args, &[]));

    let mut board = match position.split_first() {
        Some((kind, _)) if kind == "startpos" => Board::default(),
        Some((kind, fen)) if kind == "fen" => {
            Board::from_fen(&fen.join(" ")).map_err(|_| String::from("Invalid FEN."))?
        }
        _ => return Ok(None),
    };

    for move_text in moves {
        if UciMove::parse(move_text).is_none() {
            return Err(format!("Illegal move: {move_text}"));
        }
        if !board.play_uci(move_text) {
            return Err(format!("Illegal move: {move_text}"));
        }
    }

    Ok(Some(board))
}
