//! The number a table gives a position.
//!
//! A table holds one value for every placement of its men, up to the board's
//! symmetries, and the placement's number is its place in the table. The men
//! are numbered in groups: a leading group, which also settles the symmetry,
//! then the men of one kind at a time, each group on the squares the earlier
//! ones left free. The arithmetic and its constant tables belong to the file
//! format and have to match it exactly.

use crate::board::{Bitboard, Board, Color, Material, Piece};

/// The most men a table has, kings included.
pub(super) const MAX_MEN: usize = 7;

/// Placements of three different men up to symmetry, and of the two kings.
const TRIPLES: u64 = 31_332;
const KING_PAIRS_COUNT: u64 = 462;

// ---- The constant tables ------------------------------------------------

/// The squares of the triangle a1-d1-d4: those below the long diagonal, then
/// those on it.
const TRIANGLE_SQUARES: [u8; 10] = [1, 2, 3, 10, 11, 19, 0, 9, 18, 27];

/// A square's number in [`TRIANGLE_SQUARES`].
static TRIANGLE: [u8; 64] = {
    let mut numbers = [0; 64];
    let mut number = 0;
    while number < 10 {
        numbers[TRIANGLE_SQUARES[number as usize] as usize] = number;
        number += 1;
    }
    numbers
};

/// The 28 squares below the long diagonal, numbered from a1 on.
static BELOW_DIAGONAL: [u8; 64] = {
    let mut numbers = [0; 64];
    let (mut sq, mut number) = (0, 0);
    while sq < 64 {
        if sq >> 3 < sq & 7 {
            numbers[sq] = number;
            number += 1;
        }
        sq += 1;
    }
    numbers
};

/// The numbers of two kings that do not touch: by the first one's place in
/// the triangle and the second one's square. With the first on the long
/// diagonal the second is not above it, and the pairs with both on it come
/// last.
static KING_PAIRS: [[u16; 64]; 10] = {
    let mut numbers = [[0; 64]; 10];
    let mut number = 0;
    let mut both_on_diagonal = 0;
    while both_on_diagonal < 2 {
        let mut place = 0;
        while place < 10 {
            let first = TRIANGLE_SQUARES[place] as usize;
            let first_on = first >> 3 == first & 7;
            let mut second = 0usize;
            while second < 64 {
                let (rank, file) = (second >> 3, second & 7);
                let apart = rank.abs_diff(first >> 3) > 1 || file.abs_diff(first & 7) > 1;
                let last = first_on && rank == file;
                if apart && !(first_on && rank > file) && last == (both_on_diagonal == 1) {
                    numbers[place][second] = number;
                    number += 1;
                }
                second += 1;
            }
            place += 1;
        }
        both_on_diagonal += 1;
    }
    numbers
};

/// `BINOMIAL[k][n]`: the ways to choose `k` of `n` squares.
static BINOMIAL: [[u32; 64]; 8] = {
    let mut ways = [[0; 64]; 8];
    let mut n = 0;
    while n < 64 {
        ways[0][n] = 1;
        let mut k = 1;
        while k < 8 && n > 0 {
            ways[k][n] = ways[k - 1][n - 1] + ways[k][n - 1];
            k += 1;
        }
        n += 1;
    }
    ways
};

/// The pawns' squares from 47 (a2) down to 0: file by file from the edge
/// inwards, each file upwards, and every square just above its mirror image.
/// The pawn with the highest number leads, and so many squares are left to
/// the pawns behind it.
static PAWN_ORDER: [u8; 64] = {
    let mut order = [0; 64];
    let mut sq = 8;
    while sq < 56 {
        let (rank, file) = (sq >> 3, sq & 7);
        let (from_edge, mirrored) = if file < 4 { (file, 0) } else { (7 - file, 1) };
        order[sq as usize] = 47 - (12 * from_edge + 2 * (rank - 1) + mirrored);
        sq += 1;
    }
    order
};

/// By the number of leading pawns: for a leading pawn on the left half, by
/// file and then rank, the placements with it further down its file; and
/// each file's total.
struct LeadingPawns {
    before: [[u32; 24]; 6],
    total: [[u32; 4]; 6],
}

static LEADING_PAWNS: LeadingPawns = {
    let mut table = LeadingPawns {
        before: [[0; 24]; 6],
        total: [[0; 4]; 6],
    };
    let mut pawns = 1;
    while pawns < 6 {
        let mut file = 0;
        while file < 4 {
            let mut placements = 0;
            let mut step = 0;
            while step < 6 {
                table.before[pawns][6 * file + step] = placements;
                placements += BINOMIAL[pawns - 1][47 - 12 * file - 2 * step];
                step += 1;
            }
            table.total[pawns][file] = placements;
            file += 1;
        }
        pawns += 1;
    }
    table
};

// ---- What men a table is about --------------------------------------------

/// Which men lead the numbering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lead {
    /// One side's pawns, `count` of the code `code`; the other side has
    /// `others`.
    Pawns {
        code: u8,
        count: usize,
        others: usize,
    },
    /// Three men that each are the only one of their kind.
    Three,
    /// The kings, where no other man is alone in its kind.
    Kings,
}

/// The men a table's name lists, White's first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Men {
    sides: [Vec<Piece>; 2],
    pub(super) lead: Lead,
}

impl Men {
    /// Reads a name such as `KRPvKR`: the men of each side from the king
    /// down, the stronger side first. Any other form names no table.
    pub(super) fn parse(name: &str) -> Option<Self> {
        const STRONGEST_FIRST: &str = "KQRBNP";
        let name = name.to_ascii_uppercase();
        let (white, black) = name.split_once('V')?;
        // Each side's men as their places in that list.
        let places = |side: &str| -> Option<Vec<usize>> {
            side.chars().map(|c| STRONGEST_FIRST.find(c)).collect()
        };
        let sides = [places(white)?, places(black)?];
        let well_formed = sides
            .iter()
            .all(|side| side.is_sorted() && side.iter().filter(|&&place| place == 0).count() == 1);
        let men = sides[0].len() + sides[1].len();
        let [strong, weak] = &sides;
        let ordered = strong.len() > weak.len() || (strong.len() == weak.len() && strong <= weak);
        if !well_formed || !ordered || !(3..=MAX_MEN).contains(&men) {
            return None;
        }
        let sides = sides.map(|side| side.iter().map(|&place| Piece::ALL[5 - place]).collect());
        Some(Self {
            lead: Self::lead(&sides),
            sides,
        })
    }

    fn lead(sides: &[Vec<Piece>; 2]) -> Lead {
        let count = |color: Color, piece: Piece| {
            let side = &sides[color as usize];
            side.iter().filter(|&&p| p == piece).count()
        };
        let pawns = [Color::White, Color::Black].map(|color| count(color, Piece::Pawn));
        if pawns != [0, 0] {
            // The side with fewer pawns leads, if it has any.
            let white_leads = pawns[1] == 0 || (pawns[0] != 0 && pawns[1] >= pawns[0]);
            let leader = if white_leads {
                Color::White
            } else {
                Color::Black
            };
            return Lead::Pawns {
                code: Piece::Pawn.code(leader),
                count: pawns[leader as usize],
                others: pawns[!leader as usize],
            };
        }
        let alone = [Color::White, Color::Black].into_iter().any(|color| {
            Piece::ALL[..5]
                .iter()
                .any(|&piece| count(color, piece) == 1)
        });
        if alone { Lead::Three } else { Lead::Kings }
    }

    pub(super) fn count(&self) -> usize {
        self.sides[0].len() + self.sides[1].len()
    }

    /// Whether both sides have the same men.
    pub(super) fn symmetric(&self) -> bool {
        self.sides[0] == self.sides[1]
    }

    /// The men as the board counts them, with the name's first side as
    /// `strong`.
    pub(super) fn material(&self, strong: Color) -> Material {
        let side = |men: &[Piece], color| men.iter().map(move |&p| (color, p)).collect::<Vec<_>>();
        let mut men = side(&self.sides[0], strong);
        men.extend(side(&self.sides[1], !strong));
        Material::of(men)
    }

    /// The men's codes in ascending order.
    pub(super) fn codes(&self) -> Vec<u8> {
        let mut codes = Vec::new();
        for (side, color) in self.sides.iter().zip([Color::White, Color::Black]) {
            codes.extend(side.iter().map(|piece| piece.code(color)));
        }
        codes.sort_unstable();
        codes
    }
}

// ---- The position as a table sees it ----------------------------------------

/// The board with the table's stronger side as White: as it stands, or with
/// the colours exchanged and the ranks turned over.
#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    pub(super) board: &'a Board,
    pub(super) flipped: bool,
}

impl View<'_> {
    /// The men of `code`.
    #[inline(always)]
    fn men(self, code: u8) -> u64 {
        if self.flipped {
            self.board.men_of_code(code ^ 8).0.swap_bytes()
        } else {
            self.board.men_of_code(code).0
        }
    }
}

/// The leading pawns, mirrored if need be so that the first of them stands on
/// the left half.
#[derive(Clone, Copy)]
pub(super) struct PawnLead {
    /// Bit `n` for a pawn on the square with number `n` in [`PAWN_ORDER`].
    order: u64,
    mirrored: bool,
    /// The leading pawn's file, 0 to 3: a table has a part for each.
    pub(super) file: usize,
}

impl PawnLead {
    #[inline(always)]
    pub(super) fn of(view: View<'_>, code: u8) -> Self {
        let mut order = 0u64;
        for sq in Bitboard(view.men(code)) {
            order |= 1 << PAWN_ORDER[sq.index()];
        }
        let mirrored = first_of(order) & 1 == 0;
        if mirrored {
            // A square and its mirror image are neighbours in the order.
            const EVEN: u64 = 0x5555_5555_5555_5555;
            order = (order & EVEN) << 1 | (order >> 1) & EVEN;
        }
        Self {
            order,
            mirrored,
            file: (47 - first_of(order)) / 12,
        }
    }
}

/// The highest number in a set of pawn squares, which is not empty.
#[inline(always)]
fn first_of(order: u64) -> usize {
    (63 - (order | 1).leading_zeros()) as usize
}

/// The symmetry that brings the leading men to where the table has them.
#[derive(Clone, Copy, Default)]
struct Symmetry {
    files: bool,
    ranks: bool,
    diagonal: bool,
}

impl Symmetry {
    #[inline(always)]
    fn apply(self, mut men: u64) -> u64 {
        if self.files {
            men = men.reverse_bits().swap_bytes();
        }
        if self.ranks {
            men = men.swap_bytes();
        }
        if self.diagonal {
            men = across_diagonal(men);
        }
        men
    }
}

/// The squares mirrored on the long diagonal: files become ranks.
#[inline(always)]
fn across_diagonal(mut men: u64) -> u64 {
    for (mask, shift) in [
        (0x0F0F_0F0F_0000_0000, 28),
        (0x3333_0000_3333_0000, 14),
        (0x5500_5500_5500_5500, 7),
    ] {
        let swapped = (men ^ men << shift) & mask;
        men ^= swapped ^ swapped >> shift;
    }
    men
}

// ---- The numbering --------------------------------------------------------

/// Men of one kind that are numbered together.
#[derive(Clone, Copy, Default, Debug)]
struct Group {
    code: u8,
    /// What one step in this group's number is worth in the position's.
    factor: u64,
}

/// How one part of a table numbers its positions.
#[derive(Debug)]
pub(super) struct Numbering {
    /// The first men of the table's own order: three, or the two kings.
    leaders: [u8; 3],
    lead: Lead,
    lead_factor: u64,
    groups: [Group; MAX_MEN],
    group_count: usize,
    /// The positions numbered.
    pub(super) size: u64,
}

impl Numbering {
    /// The numbering a file's header gives: `codes`, the men in its order, and
    /// `order`, the place of the leading group and of the other side's pawns
    /// among the factors. `file` is the leading pawn's. `None` if the header
    /// contradicts the table's name.
    pub(super) fn new(men: &Men, codes: &[u8], order: [usize; 2], file: usize) -> Option<Self> {
        let expected = men.codes();
        let mut sorted = codes.to_vec();
        sorted.sort_unstable();
        if sorted != expected {
            return None;
        }
        let count_of = |code: u8| expected.iter().filter(|&&c| c == code).count();

        let (lead_len, lead_size) = match men.lead {
            Lead::Pawns { count, .. } => {
                let placements = LEADING_PAWNS.total.get(count)?.get(file)?;
                (count, u64::from(*placements))
            }
            Lead::Three => (3, TRIPLES),
            Lead::Kings => (2, KING_PAIRS_COUNT),
        };
        let (leaders, rest) = codes.split_at_checked(lead_len)?;
        let leaders_fit = match men.lead {
            Lead::Pawns { code, .. } => leaders.iter().all(|&c| c == code),
            Lead::Three => leaders.iter().all(|&c| count_of(c) == 1),
            Lead::Kings => leaders
                .iter()
                .all(|&c| c & 7 == Piece::King.code(Color::White)),
        };
        if !leaders_fit {
            return None;
        }

        // Every other kind stands together in the header's order.
        let kinds: Vec<&[u8]> = rest.chunk_by(|a, b| a == b).collect();
        if kinds.iter().any(|kind| kind.len() != count_of(kind[0])) {
            return None;
        }
        let other_pawns = match men.lead {
            Lead::Pawns { others, .. } => others,
            _ => 0,
        };
        if other_pawns != 0 && kinds.first()?[0] & 7 != Piece::Pawn.code(Color::White) {
            return None;
        }

        let mut numbering = Self {
            leaders: [0; 3],
            lead: men.lead,
            lead_factor: 0,
            groups: [Group::default(); MAX_MEN],
            group_count: kinds.len(),
            size: 1,
        };
        if !matches!(men.lead, Lead::Pawns { .. }) {
            numbering.leaders[..lead_len].copy_from_slice(leaders);
        }
        let mut free = 64 - lead_len - other_pawns;
        let mut next = usize::from(other_pawns != 0);
        for place in 0..=kinds.len() {
            if place == order[0] {
                numbering.lead_factor = numbering.size;
                numbering.size *= lead_size;
                continue;
            }
            // The other side's pawns have the squares of ranks 2 to 7 that the
            // leading ones left.
            let (group, squares) = if other_pawns != 0 && place == order[1] {
                (0, 48 - lead_len)
            } else {
                next += 1;
                (next - 1, free)
            };
            let kind = kinds.get(group)?;
            if group != 0 || other_pawns == 0 {
                free -= kind.len();
            }
            numbering.groups[group] = Group {
                code: kind[0],
                factor: numbering.size,
            };
            numbering.size *= u64::from(BINOMIAL[kind.len()][squares]);
        }
        // Each group has its place, the leading one included.
        let placed = numbering.groups[..kinds.len()].iter().all(|g| g.factor > 0);
        (numbering.lead_factor > 0 && placed).then_some(numbering)
    }

    /// The position's number. `pawns` are the leading pawns, which a table
    /// with pawns needs first to choose the part.
    #[inline(always)]
    pub(super) fn number(&self, view: View<'_>, pawns: Option<&PawnLead>) -> u64 {
        let (lead, mut used, symmetry) = match (self.lead, pawns) {
            (Lead::Pawns { code, count, .. }, Some(pawns)) => {
                let symmetry = Symmetry {
                    files: pawns.mirrored,
                    ..Symmetry::default()
                };
                let used = symmetry.apply(view.men(code));
                (number_of_pawns(pawns.order, count), used, symmetry)
            }
            _ => self.number_of_leaders(view),
        };
        let mut number = lead * self.lead_factor;

        // The other side's pawns count from a2, every later group from a1.
        let mut first_square = match self.lead {
            Lead::Pawns { others, .. } if others != 0 => 8,
            _ => 0,
        };
        for group in &self.groups[..self.group_count] {
            let men = symmetry.apply(view.men(group.code));
            let mut placement = 0;
            for (ways, sq) in BINOMIAL[1..].iter().zip(Bitboard(men)) {
                // The square's place among those the earlier groups left.
                let taken = (used & ((1 << sq.0) - 1)).count_ones() as usize;
                let place = sq.index().wrapping_sub(taken + first_square) & 63;
                placement += u64::from(ways[place]);
            }
            number += placement * group.factor;
            used |= men;
            first_square = 0;
        }
        number
    }

    /// The number of the leading men of a table without pawns, their squares
    /// and the symmetry: the first man comes into the triangle a1-d1-d4, and
    /// the first one off the long diagonal comes below it.
    #[inline(always)]
    fn number_of_leaders(&self, view: View<'_>) -> (u64, u64, Symmetry) {
        let three = self.lead == Lead::Three;
        let count = if three { 3 } else { 2 };
        let mut squares = [0usize; 3];
        for (sq, &code) in squares.iter_mut().zip(&self.leaders[..count]) {
            *sq = (view.men(code).trailing_zeros() & 63) as usize;
        }
        let files = squares[0] & 7 > 3;
        let ranks = squares[0] >> 3 > 3;
        let turn = (usize::from(files) * 7) | (usize::from(ranks) * 56);
        for sq in &mut squares {
            *sq ^= turn;
        }
        let diagonal = squares[..count]
            .iter()
            .find(|&&sq| off_diagonal(sq))
            .is_some_and(|&sq| sq >> 3 > sq & 7);
        if diagonal {
            for sq in &mut squares {
                *sq = *sq >> 3 | (*sq & 7) << 3;
            }
        }
        let used = squares[..count].iter().fold(0, |set, &sq| set | 1 << sq);
        let number = if three {
            number_of_three(squares)
        } else {
            let place = usize::from(TRIANGLE[squares[0]]);
            u64::from(KING_PAIRS[place][squares[1]])
        };
        let symmetry = Symmetry {
            files,
            ranks,
            diagonal,
        };
        (number, used, symmetry)
    }
}

#[inline(always)]
const fn off_diagonal(sq: usize) -> bool {
    sq >> 3 != sq & 7
}

/// The number of `count` leading pawns, the first on the left half.
#[inline(always)]
fn number_of_pawns(order: u64, count: usize) -> u64 {
    let first = first_of(order);
    let mut number = LEADING_PAWNS.before[count][(47 - first) >> 1];
    let others = Bitboard(order ^ 1 << first);
    for (ways, place) in BINOMIAL[1..].iter().zip(others) {
        number += ways[place.index()];
    }
    u64::from(number)
}

/// The number of three different men, the first in the triangle a1-d1-d4 and
/// the first one off the long diagonal below it.
#[inline(always)]
fn number_of_three([a, b, c]: [usize; 3]) -> u64 {
    // The placements by the first man that is off the diagonal; when no man
    // is, those with all three on it come last.
    const SECOND_OFF: usize = 6 * 63 * 62;
    const THIRD_OFF: usize = SECOND_OFF + 4 * 28 * 62;
    const NONE_OFF: usize = THIRD_OFF + 4 * 7 * 28;
    // The second and third man's places on what the earlier ones left.
    let b_taken = usize::from(b > a);
    let c_taken = usize::from(c > a) + usize::from(c > b);
    let below = |sq: usize| usize::from(BELOW_DIAGONAL[sq]);
    let number = if off_diagonal(a) {
        (usize::from(TRIANGLE[a]) * 63 + b - b_taken) * 62 + c - c_taken
    } else if off_diagonal(b) {
        SECOND_OFF + ((a >> 3) * 28 + below(b)) * 62 + c - c_taken
    } else if off_diagonal(c) {
        THIRD_OFF + (a >> 3) * 7 * 28 + ((b >> 3) - b_taken) * 28 + below(c)
    } else {
        NONE_OFF + (a >> 3) * 7 * 6 + ((b >> 3) - b_taken) * 6 + (c >> 3) - c_taken
    };
    number as u64
}

#[cfg(test)]
mod tests;
