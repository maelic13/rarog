//! The positions the tablebase tests and the probe bench ask about: the same
//! ones on every system, from an integer generator with a fixed seed.

use std::path::PathBuf;

use rarog::board::{Bitboard, Board, CastlingRights, Color};

/// The men of a table by its name, as `KRPvKR`: the first side White's.
pub fn men_of(name: &str) -> Vec<(Color, usize)> {
    let mut color = Color::White;
    let mut men = Vec::new();
    for letter in name.chars() {
        match "PNBRQK".find(letter) {
            Some(piece) => men.push((color, piece)),
            None => color = Color::Black,
        }
    }
    men
}

/// The names of the tables with a win-draw-loss file in the folders of `path`,
/// each once, in order.
pub fn table_names(path: &str) -> Vec<String> {
    let mut names = Vec::new();
    for folder in std::env::split_paths(path) {
        let files = std::fs::read_dir(&folder).unwrap_or_else(|e| panic!("{folder:?}: {e}"));
        for file in files {
            let file: PathBuf = file.expect("a folder entry").path();
            if file
                .extension()
                .is_some_and(|extension| extension == "rtbw")
            {
                let stem = file.file_stem().and_then(std::ffi::OsStr::to_str);
                names.push(stem.expect("a table's name").to_string());
            }
        }
    }
    names.sort();
    names.dedup();
    names
}

pub fn fixture_path() -> &'static str {
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/syzygy")
}

/// Random legal positions with the men of one table.
pub struct Sampler {
    men: Vec<(Color, usize)>,
    state: u64,
    drawn: u64,
}

/// One position in this many has an en-passant square, where both sides have
/// pawns.
const EN_PASSANT_EVERY: u64 = 12;

impl Sampler {
    /// The sampler of the table `name`; every table, and every `stream` of one,
    /// has positions of its own.
    pub fn new(name: &str, stream: u8) -> Self {
        // FNV-1a over the name and the stream.
        let seed = name
            .bytes()
            .chain([stream])
            .fold(0xCBF2_9CE4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
            });
        Self {
            men: men_of(name),
            state: seed,
            drawn: 0,
        }
    }

    /// Xorshift, reduced to a number below `bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        ((self.state >> 32) * bound) >> 32
    }

    fn both_sides_have_pawns(&self) -> bool {
        [Color::White, Color::Black]
            .iter()
            .all(|&color| self.men.contains(&(color, 0)))
    }

    /// The next legal position. The table's first side is White or Black, and
    /// either is to move.
    pub fn position(&mut self) -> Board {
        self.drawn += 1;
        if self.drawn.is_multiple_of(EN_PASSANT_EVERY) && self.both_sides_have_pawns() {
            return self.en_passant_position();
        }
        loop {
            let exchanged = self.below(2) == 1;
            let to_move = self.color();
            let mut placed = [Bitboard::EMPTY; 12];
            for (color, piece) in self.men.clone() {
                let color = if exchanged { !color } else { color };
                self.place(&mut placed, color, piece);
            }
            if let Some(board) = self.legal(placed, to_move) {
                return board;
            }
        }
    }

    /// A position after a double push that a pawn can take in passing.
    fn en_passant_position(&mut self) -> Board {
        loop {
            let exchanged = self.below(2) == 1;
            let to_move = self.color();
            let mut men = self.men.clone();
            for man in &mut men {
                if exchanged {
                    man.0 = !man.0;
                }
            }
            for color in [to_move, !to_move] {
                let pawn = men.iter().position(|&man| man == (color, 0));
                men.swap_remove(pawn.expect("a pawn of each side"));
            }
            // The pushed pawn, and beside it the one that can take it.
            let file = self.below(8);
            let beside = if file == 0 || (file < 7 && self.below(2) == 1) {
                file + 1
            } else {
                file - 1
            };
            let (rank, behind) = match to_move {
                Color::White => (4, 5),
                Color::Black => (3, 2),
            };
            let mut placed = [Bitboard::EMPTY; 12];
            placed[!to_move as usize * 6].0 |= 1 << (8 * rank + file);
            placed[to_move as usize * 6].0 |= 1 << (8 * rank + beside);
            for (color, piece) in men {
                self.place(&mut placed, color, piece);
            }
            let Some(board) = self.legal(placed, to_move) else {
                continue;
            };
            // The board keeps the square only when a capture there is legal.
            let fen = board.to_fen();
            let square = char::from(b'a' + u8::try_from(file).expect("a file"));
            let fen = fen.replace(" - - ", &format!(" - {square}{} ", behind + 1));
            if let Ok(board) = Board::from_fen(&fen)
                && board.ep_square().is_some()
            {
                return board;
            }
        }
    }

    fn color(&mut self) -> Color {
        if self.below(2) == 0 {
            Color::White
        } else {
            Color::Black
        }
    }

    fn place(&mut self, placed: &mut [Bitboard; 12], color: Color, piece: usize) {
        let square = if piece == 0 {
            8 + self.below(48)
        } else {
            self.below(64)
        };
        placed[color as usize * 6 + piece].0 |= 1 << square;
    }

    /// The board, if the men stand on squares of their own and legally.
    fn legal(&self, placed: [Bitboard; 12], to_move: Color) -> Option<Board> {
        let men = placed.iter().map(|set| set.count() as usize).sum::<usize>();
        if men != self.men.len() {
            return None;
        }
        Board::from_placement(placed, to_move, CastlingRights::default(), 0).ok()
    }
}

/// The legal positions of a table of three men with White's king on `king`:
/// either colour has the third man, and either is to move.
pub fn every_position(name: &str, king: u8, mut visit: impl FnMut(Board)) {
    let men = men_of(name);
    let &[(_, 5), (_, piece), (_, 5)] = men.as_slice() else {
        panic!("{name} has not three men");
    };
    let squares = if piece == 0 { 8..56 } else { 0..64 };
    for strong in [Color::White, Color::Black] {
        for to_move in [Color::White, Color::Black] {
            for black_king in 0..64 {
                for square in squares.clone() {
                    let mut placed = [Bitboard::EMPTY; 12];
                    placed[5].0 |= 1 << king;
                    placed[11].0 |= 1 << black_king;
                    placed[strong as usize * 6 + piece].0 |= 1 << square;
                    let none = CastlingRights::default();
                    if let Ok(board) = Board::from_placement(placed, to_move, none, 0) {
                        visit(board);
                    }
                }
            }
        }
    }
}
