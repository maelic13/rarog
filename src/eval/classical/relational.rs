//! The relational cells: tables that price two things together, added by a
//! build with the `relational` feature. Each cell is an `[mg, eg]` pair of
//! its weight table, counted from each side's own view.

use super::{ClassicalParams, Score, file_of, relative_square};
use crate::board::{Bitboard, Color, Piece};

/// Squares, in a side's view, indexed `rank * 8 + file`.
type PairTable = [[u16; 64]; 64];

/// A table hole: no pair of pawns reaches it, and reading it would index
/// past every weight table.
const HOLE: u16 = u16::MAX;

/// Two own pawns at most two files apart, by both squares: a pair, either
/// way round, and its mirror image share a cell, numbered in the order of
/// their smaller form, the squares compared by file and then rank.
static OWN_PAIR: PairTable = own_pairs();

/// An own pawn and an enemy pawn at most two files apart: the own pawn's
/// file folded to a to d, the enemy pawn's file offset from it, both ranks;
/// numbered in that order.
static ENEMY_PAIR: PairTable = enemy_pairs();

/// The files at most two away from each file.
static NEAR_FILES: [Bitboard; 8] = {
    let mut near = [Bitboard::EMPTY; 8];
    let mut file: usize = 0;
    while file < 8 {
        let mut other = 0;
        while other < 8 {
            if file.abs_diff(other) <= 2 {
                near[file].0 |= super::FILE_A.0 << other;
            }
            other += 1;
        }
        file += 1;
    }
    near
};

/// A square as `(file, rank)`.
type FileRank = (usize, usize);

const fn before(x: FileRank, y: FileRank) -> bool {
    x.0 < y.0 || (x.0 == y.0 && x.1 < y.1)
}

const fn pair_before(x: (FileRank, FileRank), y: (FileRank, FileRank)) -> bool {
    before(x.0, y.0) || (x.0.0 == y.0.0 && x.0.1 == y.0.1 && before(x.1, y.1))
}

const fn ordered(x: FileRank, y: FileRank) -> (FileRank, FileRank) {
    if before(y, x) { (y, x) } else { (x, y) }
}

const fn mirror(x: FileRank) -> FileRank {
    (7 - x.0, x.1)
}

const fn index(x: FileRank) -> usize {
    x.1 * 8 + x.0
}

const fn own_pairs() -> PairTable {
    let mut table = [[HOLE; 64]; 64];
    let mut cell = 0;
    // Every pair (a, b) with a before b, in order: a cell for each one that
    // is the smaller of itself and its mirror image.
    let mut i = 0;
    while i < 48 {
        let a = (i / 6, 1 + i % 6);
        let mut j = i + 1;
        while j < 48 {
            let b = (j / 6, 1 + j % 6);
            let reflected = ordered(mirror(a), mirror(b));
            if a.0.abs_diff(b.0) <= 2 && !pair_before(reflected, (a, b)) {
                let (ma, mb) = (mirror(a), mirror(b));
                table[index(a)][index(b)] = cell;
                table[index(b)][index(a)] = cell;
                table[index(ma)][index(mb)] = cell;
                table[index(mb)][index(ma)] = cell;
                cell += 1;
            }
            j += 1;
        }
        i += 1;
    }
    assert!(cell == 297);
    table
}

const fn enemy_pairs() -> PairTable {
    let mut table = [[HOLE; 64]; 64];
    let mut cell = 0;
    let mut file: usize = 0;
    while file < 4 {
        let mut offset: isize = -2;
        while offset <= 2 {
            let enemy_file = file.cast_signed() + offset;
            if enemy_file >= 0 {
                let enemy_file = enemy_file.cast_unsigned();
                let mut own_rank = 1;
                while own_rank < 7 {
                    let mut enemy_rank = 1;
                    while enemy_rank < 7 {
                        let own = (file, own_rank);
                        let enemy = (enemy_file, enemy_rank);
                        table[index(own)][index(enemy)] = cell;
                        table[index(mirror(own))][index(mirror(enemy))] = cell;
                        cell += 1;
                        enemy_rank += 1;
                    }
                    own_rank += 1;
                }
            }
            offset += 1;
        }
        file += 1;
    }
    assert!(cell == 612);
    table
}

/// Where the cells are read. A production build reads each cell's score in
/// one load from a table made at compile time, padded to a power of two so
/// that a masked cell needs no bounds check, and it knows at compile time
/// which families have a cell that is not zero: a family with every cell
/// zero is no code at all.
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
mod source {
    use super::super::params::CellTables;
    use super::super::{ClassicalParams, Score};

    const fn any(table: &[i32]) -> bool {
        let mut i = 0;
        while i < table.len() {
            if table[i] != 0 {
                return true;
            }
            i += 1;
        }
        false
    }

    /// A table of `[mg, eg]` pairs as scores, the rest of `N` zero.
    const fn scores<const N: usize>(table: &[i32]) -> [Score; N] {
        let mut scores = [Score::ZERO; N];
        let mut cell = 0;
        while 2 * cell < table.len() {
            scores[cell] = Score::new(table[2 * cell], table[2 * cell + 1]);
            cell += 1;
        }
        scores
    }

    const CELLS: CellTables = CellTables::DEFAULT;

    pub(super) const OWN_PAIRS: bool = any(&CELLS.pawn_pair_own);
    pub(super) const ENEMY_PAIRS: bool = any(&CELLS.pawn_pair_enemy);
    pub(super) const QUEENLESS: bool = any(&CELLS.mobility_queenless);
    pub(super) const FLANK: bool = any(&CELLS.king_flank_counts);
    pub(super) const BLOCKER: bool = any(&CELLS.passed_blocker);

    static OWN: [Score; 512] = scores(&CELLS.pawn_pair_own);
    static ENEMY: [Score; 1024] = scores(&CELLS.pawn_pair_enemy);
    static MOBILITY: [Score; 64] = scores(&CELLS.mobility_queenless);
    static KING_FLANK: [Score; 4] = scores(&CELLS.king_flank_counts);
    static AHEAD: [Score; 64] = scores(&CELLS.passed_blocker);

    #[inline(always)]
    pub(super) fn own_pair(_: &ClassicalParams, cell: u16) -> Score {
        OWN[usize::from(cell) & 511]
    }
    #[inline(always)]
    pub(super) fn enemy_pair(_: &ClassicalParams, cell: u16) -> Score {
        ENEMY[usize::from(cell) & 1023]
    }
    #[inline(always)]
    pub(super) fn queenless(_: &ClassicalParams, cell: usize) -> Score {
        MOBILITY[cell & 63]
    }
    #[inline(always)]
    pub(super) fn flank(_: &ClassicalParams, cell: usize) -> Score {
        KING_FLANK[cell & 3]
    }
    #[inline(always)]
    pub(super) fn blocker(_: &ClassicalParams, cell: usize) -> Score {
        AHEAD[cell & 63]
    }
}

/// Where the cells are read: the weights, which can change in these builds,
/// so every family is read, and a cell past its table panics.
#[cfg(any(feature = "tune", feature = "texel", test))]
mod source {
    use super::super::{ClassicalParams, Score};

    pub(super) const OWN_PAIRS: bool = true;
    pub(super) const ENEMY_PAIRS: bool = true;
    pub(super) const QUEENLESS: bool = true;
    pub(super) const FLANK: bool = true;
    pub(super) const BLOCKER: bool = true;

    /// Cell `cell` of a table of `[mg, eg]` pairs.
    fn cell_of(table: &[i32], cell: usize) -> Score {
        Score::new(table[2 * cell], table[2 * cell + 1])
    }

    pub(super) fn own_pair(p: &ClassicalParams, cell: u16) -> Score {
        cell_of(&p.pawn_pair_own, usize::from(cell))
    }
    pub(super) fn enemy_pair(p: &ClassicalParams, cell: u16) -> Score {
        cell_of(&p.pawn_pair_enemy, usize::from(cell))
    }
    pub(super) fn queenless(p: &ClassicalParams, cell: usize) -> Score {
        cell_of(&p.mobility_queenless, cell)
    }
    pub(super) fn flank(p: &ClassicalParams, cell: usize) -> Score {
        cell_of(&p.king_flank_counts, cell)
    }
    pub(super) fn blocker(p: &ClassicalParams, cell: usize) -> Score {
        cell_of(&p.passed_blocker, cell)
    }
}

/// Whether each family is read: always where the weights can change, and in
/// a production build only when its table has a cell that is not zero.
pub(super) const PAWN_PAIRS: bool = source::OWN_PAIRS || source::ENEMY_PAIRS;
pub(super) const QUEENLESS: bool = source::QUEENLESS;
pub(super) const FLANK: bool = source::FLANK;
pub(super) const BLOCKER: bool = source::BLOCKER;

/// `us`'s pawn pairs: two own pawns, and an own pawn with an enemy one.
pub(super) fn pawn_pairs(
    p: &ClassicalParams,
    us: Color,
    ours: Bitboard,
    theirs: Bitboard,
) -> Score {
    let mut score = Score::ZERO;
    for a in ours {
        let near = NEAR_FILES[usize::from(file_of(a))];
        let own = usize::from(relative_square(us, a).0) & 63;
        // Each pair once: the second pawn on a higher square.
        let higher = Bitboard((u64::MAX << a.0) << 1);
        if source::OWN_PAIRS {
            for b in ours & near & higher {
                let cell = OWN_PAIR[own][usize::from(relative_square(us, b).0) & 63];
                score += source::own_pair(p, cell);
            }
        }
        if source::ENEMY_PAIRS {
            for b in theirs & near {
                let cell = ENEMY_PAIR[own][usize::from(relative_square(us, b).0) & 63];
                score += source::enemy_pair(p, cell);
            }
        }
    }
    score
}

/// The first cell of the knight's, bishop's and rook's queenless mobility.
const MOBILITY_FIRST: [usize; 3] = [0, 9, 23];

/// What a knight, bishop or rook reaching `squares` adds to its mobility
/// when both queens are off.
pub(super) fn queenless_mobility(p: &ClassicalParams, piece: Piece, squares: usize) -> Score {
    source::queenless(p, MOBILITY_FIRST[piece as usize - 1] + squares)
}

/// The king's flank by its counts: attacked, attacked twice, defended,
/// defended twice.
pub(super) fn flank_counts(p: &ClassicalParams, counts: [i32; 4]) -> Score {
    let mut score = Score::ZERO;
    for (cell, count) in counts.into_iter().enumerate() {
        score += source::flank(p, cell) * count;
    }
    score
}

/// The man on `ahead`, in front of a passed pawn of `us` on relative rank
/// `rank`, 3 to 6: nothing for an own pawn.
pub(super) fn passed_blocker(
    p: &ClassicalParams,
    us: Color,
    rank: u8,
    ahead: (Color, Piece),
) -> Score {
    let (color, piece) = ahead;
    let man = if color == us {
        match piece {
            Piece::Pawn => return Score::ZERO,
            _ => piece as usize - 1 + 6,
        }
    } else {
        piece as usize
    };
    source::blocker(p, usize::from(rank - 3) * 11 + man)
}
