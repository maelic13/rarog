//! Positions as training rows, and the inputs a row switches on.

use bullet::game::{
    formats::{bulletformat::ChessBoard, viriformat::chess::board::Board},
    inputs::{ChessBucketsMirrored, SparseInputType},
};

/// One line of a position file: a FEN or an EPD record. What follows the four
/// position fields (clocks, opcodes) is not read.
pub struct Position {
    fields: String,
}

impl Position {
    pub fn parse(line: &str) -> Result<Self, String> {
        let fields: Vec<&str> = line.split_whitespace().take(4).collect();
        if fields.len() != 4 {
            return Err(format!("not a FEN or an EPD record: {line}"));
        }
        Ok(Self {
            fields: fields.join(" "),
        })
    }

    /// The four fields that make the position.
    pub fn fields(&self) -> &str {
        &self.fields
    }

    pub fn fen(&self) -> String {
        format!("{} 0 1", self.fields)
    }

    /// The 32-byte row, made the way a row of a packed game is: a board, then
    /// the board's own conversion. The label is a drawn result and a score of
    /// zero, which no input depends on.
    pub fn row(&self) -> Result<ChessBoard, String> {
        const DRAWN: u8 = 1;
        let placement = self.fields.split(' ').next().unwrap_or_default();
        let count =
            |is_counted: fn(char) -> bool| placement.chars().filter(|&c| is_counted(c)).count();
        if count(|c| c == 'K') != 1
            || count(|c| c == 'k') != 1
            || count(|c| c.is_ascii_alphabetic()) > 32
        {
            return Err(format!(
                "{}: not one king a side and at most 32 men",
                self.fields
            ));
        }

        let mut board = Board::new();
        board
            .set_from_fen(&self.fen())
            .map_err(|e| format!("{}: {e}", self.fields))?;
        board
            .to_bulletformat(DRAWN, 0)
            .map_err(|e| format!("{}: {e}", self.fields))
    }
}

/// Reads a position file; blank lines are skipped.
pub fn read_positions(path: &str) -> Result<Vec<Position>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(Position::parse)
        .collect()
}

/// A row as the four fields of a FEN. A row is written from its side to move,
/// which therefore plays White here; the clock and castling are not in it.
pub fn fields_of(row: &ChessBoard) -> String {
    let mut men = [None; 64];
    for (piece, square) in *row {
        let letter = char::from(b"PNBRQK"[usize::from(piece & 7)]);
        men[usize::from(square)] = Some(if piece & 8 == 0 {
            letter
        } else {
            letter.to_ascii_lowercase()
        });
    }
    let mut placement = String::new();
    for rank in men.rchunks(8) {
        let mut empty = 0;
        for man in rank.iter().chain([&Some('/')]) {
            match man {
                None => empty += 1,
                Some(letter) => {
                    if empty > 0 {
                        placement.push_str(&empty.to_string());
                        empty = 0;
                    }
                    placement.push(*letter);
                }
            }
        }
    }
    placement.pop();
    placement + " w - -"
}

/// At most `count` rows, evenly spaced over the file.
pub fn sample(rows: &[ChessBoard], count: usize) -> Vec<ChessBoard> {
    let step = rows.len().div_ceil(count.max(1)).max(1);
    rows.iter().step_by(step).copied().collect()
}

/// The active inputs of a row for each perspective, ascending.
pub struct ActiveInputs {
    pub side_to_move: Vec<usize>,
    pub other_side: Vec<usize>,
}

impl ActiveInputs {
    /// Asks Bullet's own mapping, the one training uses.
    pub fn of(row: &ChessBoard) -> Self {
        let (mut side_to_move, mut other_side) = (Vec::new(), Vec::new());
        ChessBucketsMirrored::default().map_features(row, |ours, theirs| {
            side_to_move.push(ours);
            other_side.push(theirs);
        });
        side_to_move.sort_unstable();
        other_side.sort_unstable();
        Self {
            side_to_move,
            other_side,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(line: &str) -> (Vec<usize>, Vec<usize>) {
        let active = ActiveInputs::of(&Position::parse(line).unwrap().row().unwrap());
        (active.side_to_move, active.other_side)
    }

    /// Expected values worked out by hand from the index's definition.
    #[test]
    fn inputs_follow_the_index_and_mirror_by_the_own_king() {
        // White: Kg1 (files e to h, so mirrored), Pa2. Black: Kb8 (not
        // mirrored), Rh8.
        let white = vec![8 + 7, 320 + 1, 384 + 192 + 56, 384 + 320 + 62];
        let black = vec![192 + 7, 320 + 1, 384 + 48, 384 + 320 + 62];
        assert_eq!(
            inputs("1k5r/8/8/8/8/8/P7/6K1 w - -"),
            (white.clone(), black.clone())
        );
        assert_eq!(inputs("1k5r/8/8/8/8/8/P7/6K1 b - - 12 40"), (black, white));
    }

    #[test]
    fn a_row_decodes_to_the_position_seen_by_its_side_to_move() {
        let fields = |line: &str| fields_of(&Position::parse(line).unwrap().row().unwrap());
        assert_eq!(
            fields("1k5r/8/3p4/8/8/8/P7/6K1 w - -"),
            "1k5r/8/3p4/8/8/8/P7/6K1 w - -"
        );
        assert_eq!(
            fields("1k5r/8/3p4/8/8/8/P7/6K1 b - -"),
            "6k1/p7/8/8/8/3P4/8/1K5R w - -"
        );
    }

    #[test]
    fn what_is_not_a_position_is_refused() {
        let no_white_king = "1k6/8/8/8/8/8/P7/8 w - -";
        let no_black_king = "8/8/8/8/8/8/P7/6K1 w - -";
        let too_many_men = "1k6/8/pppppppp/pppppppp/PPPPPPPP/PPPPPPPP/8/6K1 w - -";
        for line in [no_white_king, no_black_king, too_many_men] {
            assert!(Position::parse(line).unwrap().row().is_err(), "{line}");
        }
        assert!(Position::parse("1k6/8/8/8/8/8/P7/6K1 w").is_err());
    }
}
