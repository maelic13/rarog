//! The classical evaluation.
//!
//! `tests/classical_parity.rs` pins its values.
//!
//! [`ClassicalEvaluator::value`] returns the value in evaluation units (a
//! pawn is 128 in the middlegame and 213 in the endgame) from the side to
//! move; [`ClassicalEvaluator::evaluate`] returns it in search units, the
//! value times `scale_1024` over 1024, truncated toward zero. Nothing reads
//! the halfmove clock: the search stores a raw evaluation in its
//! transposition table, keyed without the clock, and damps by the clock
//! itself.
//!
//! The order is the definition. A specialised endgame value, when the
//! material has one, is the whole answer. Otherwise the material and
//! piece-square sum, the imbalance and the pawn table make a first score,
//! and when that is already far from level it is returned as it stands (the
//! lazy exit). Otherwise the attack maps are built and pieces, mobility,
//! king safety, threats, passed pawns, space and initiative are added, the
//! two halves are tapered by the phase with the endgame half scaled, and the
//! tempo is added for the side to move. Every division truncates toward zero
//! in the order written, and the two halves of a score are added and divided
//! separately.
//!
//! A position in check has no defined value: the search never asks for one,
//! and a tool that does gets a number without a panic.

/// Runs its statements when an evaluation is being traced; nothing outside
/// `texel` builds.
macro_rules! traced {
    ($($body:tt)*) => {
        #[cfg(feature = "texel")]
        {
            if crate::eval::classical::trace::on() {
                $($body)*
            }
        }
    };
}

/// A weight's index in the flat list, as a constant.
#[cfg(feature = "texel")]
macro_rules! slot {
    ($field:ident) => {
        const { crate::eval::classical::ClassicalParams::offset(stringify!($field)) }
    };
}

/// Whether this build adds the relational cells, the last five tables of
/// [`ClassicalParams`]: the `relational` feature.
pub const RELATIONAL: bool = cfg!(feature = "relational");

mod endgame;
mod material;
mod params;
mod pawns;
mod pieces;
#[cfg(feature = "relational")]
mod relational;
#[cfg(all(test, feature = "relational"))]
mod relational_tests;
#[cfg(all(test, feature = "texel"))]
mod sensitivity_tests;
#[cfg(feature = "texel")]
pub mod trace;
#[cfg(feature = "tune")]
pub mod tune_options;

use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

use crate::board::{Bitboard, Board, Color, Piece, Square};
use material::MaterialEntry;
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
use params::CompiledParams;
#[cfg(any(feature = "tune", feature = "texel", test))]
use params::{PsqTables, build_psq};
use pawns::PawnEntry;

pub use params::ClassicalParams;
#[cfg(feature = "texel")]
use trace::{Target, add, scalars, sign};

/// The phase's steps: 128 is the middlegame, 0 the endgame.
const PHASE_MIDGAME: i32 = 128;
/// The scale factor that leaves the endgame half as it is.
const SCALE_NORMAL: i32 = 64;
/// The largest value a specialised ending returns, below the mate scores.
const KNOWN_VALUE_CAP: i32 = 31_507;

/// Which part of the evaluation produced a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalPath {
    /// The whole evaluation.
    Full,
    /// The lazy exit: the first score was far from level.
    Lazy,
    /// A specialised endgame value.
    Endgame,
}

/// A value in evaluation units, from the side to move, and the
/// part of the evaluation that produced it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassicalValue {
    pub value: i32,
    pub path: EvalPath,
}

/// The weights an evaluator reads: compiled in, or changeable in the builds
/// that change them.
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
type Weights = CompiledParams;
#[cfg(any(feature = "tune", feature = "texel", test))]
type Weights = ClassicalParams;

/// One thread's classical evaluator: its pawn and material tables and its
/// weights. The tables are made with the evaluator and an evaluation
/// allocates nothing; an entry is used only when its key, the pawns or the
/// piece counts themselves, is the position's, so a value never depends on
/// what was evaluated before.
#[derive(Clone)]
pub struct ClassicalEvaluator {
    pawns: Vec<PawnEntry>,
    material: Vec<MaterialEntry>,
    params: Weights,
    /// The material and piece-square tables of weights that can change; a
    /// production build reads the sum the board keeps instead.
    #[cfg(any(feature = "tune", feature = "texel", test))]
    psq: Box<PsqTables>,
    /// The lazy exit's threshold, in these units: the weights'
    /// `lazy_threshold` unless a caller set another.
    lazy_threshold: i32,
}

impl Default for ClassicalEvaluator {
    fn default() -> Self {
        #[cfg(feature = "tune")]
        let params = ClassicalParams::load_from_env();
        #[cfg(all(any(feature = "texel", test), not(feature = "tune")))]
        let params = ClassicalParams::DEFAULT;
        #[cfg(not(any(feature = "tune", feature = "texel", test)))]
        let params = CompiledParams;
        Self {
            pawns: vec![PawnEntry::EMPTY; pawns::TABLE_SIZE],
            material: vec![MaterialEntry::EMPTY; material::TABLE_SIZE],
            lazy_threshold: params.lazy_threshold[0],
            #[cfg(any(feature = "tune", feature = "texel", test))]
            psq: Box::new(build_psq(&params)),
            params,
        }
    }
}

#[cfg(any(feature = "tune", feature = "texel", test))]
impl ClassicalEvaluator {
    /// An evaluator on other weights.
    pub fn with_params(params: ClassicalParams) -> Self {
        let mut evaluator = Self::default();
        evaluator.set_params(params);
        evaluator
    }

    /// The weights this evaluator reads.
    pub fn params(&self) -> &ClassicalParams {
        &self.params
    }

    /// Changes the weights; the tables are emptied, since their entries
    /// hold values of the old ones.
    pub fn set_params(&mut self, params: ClassicalParams) {
        *self.psq = build_psq(&params);
        self.lazy_threshold = params.lazy_threshold[0];
        self.params = params;
        self.clear();
    }
}

impl ClassicalEvaluator {
    /// Empties the pawn and material tables.
    pub fn clear(&mut self) {
        self.pawns.fill(PawnEntry::EMPTY);
        self.material.fill(MaterialEntry::EMPTY);
    }

    /// Sets the lazy exit's threshold; whether it changed, and with it the
    /// values of some positions.
    pub fn set_lazy_threshold(&mut self, threshold: i32) -> bool {
        let changed = self.lazy_threshold != threshold;
        self.lazy_threshold = threshold;
        changed
    }

    /// The raw evaluation in search units, from the side to move.
    pub fn evaluate(&mut self, board: &Board) -> i32 {
        let value = self.value(board).value;
        self.to_search_units(value)
    }

    /// A value in evaluation units converted to search units: times
    /// `scale_1024` over 1024, truncated toward zero.
    pub fn to_search_units(&self, value: i32) -> i32 {
        value * self.params.scale_1024[0] / 1024
    }

    /// The value in evaluation units, from the side to move, and
    /// how it was reached.
    pub fn value(&mut self, board: &Board) -> ClassicalValue {
        let lazy_threshold = self.lazy_threshold;
        let p: &ClassicalParams = &self.params;
        let material = material::probe(&mut self.material, board, p);
        traced! {
            let phase = material.phase;
            scalars(|t| t.phase = phase);
        }
        if let Some(ending) = material.value_fn {
            crate::diag_count!(eval_endgame);
            return ClassicalValue {
                value: endgame::value(ending, board, p),
                path: EvalPath::Endgame,
            };
        }

        // The board keeps the compiled-in weights' sum; weights that can
        // change are summed over every man.
        #[cfg(not(any(feature = "tune", feature = "texel", test)))]
        let psq = board.psq_sum().score();
        #[cfg(any(feature = "tune", feature = "texel", test))]
        let psq = psq_score(board, &self.psq);
        let mut score = at_scale(p, family::MATERIAL, psq)
            + at_scale(
                p,
                family::IMBALANCE,
                Score::new(material.imbalance, material.imbalance),
            );
        traced! {
            trace_psq(board);
            material::trace_imbalance(board, p);
        }
        let pawn_entry = pawns::probe(&mut self.pawns, board, p);
        score += at_scale(
            p,
            family::PAWNS,
            pawn_entry.score[Color::White as usize] - pawn_entry.score[Color::Black as usize],
        );

        traced! {
            let npm = material.non_pawn / p.lazy_material_div[0];
            scalars(|t| {
                t.lazy_halves = [score.mg(), score.eg()];
                t.lazy_bound = t.lazy_threshold.saturating_add(npm);
                t.lazy_terms = t.terms.len();
                t.lazy_truncations = [t.truncations[0], t.truncations[1]];
            });
        }
        let lazy = (score.mg() + score.eg()) / 2;
        if lazy.abs() > lazy_threshold.saturating_add(material.non_pawn / p.lazy_material_div[0]) {
            crate::diag_count!(eval_lazy);
            return ClassicalValue {
                value: from_side_to_move(board, lazy),
                path: EvalPath::Lazy,
            };
        }

        let shelter = [
            pawn_entry.king_safety(board, p, Color::White),
            pawn_entry.king_safety(board, p, Color::Black),
        ];
        let pawn_entry: &PawnEntry = pawn_entry;
        score += pieces::evaluate(board, p, pawn_entry, shelter);
        traced! {
            scalars(|t| t.halves = [score.mg(), score.eg()]);
        }
        score += at_scale(
            p,
            family::INITIATIVE,
            initiative(board, p, pawn_entry, material, score),
        );

        let sf = scale_factor(board, p, material, score.eg());
        traced! {
            let scale = [
                scale_factor(board, p, material, 1),
                scale_factor(board, p, material, -1),
            ];
            scalars(|t| t.scale = scale);
            add(Target::Value, slot!(tempo), sign(board.side_to_move()));
        }
        #[cfg(any(feature = "tune", test))]
        let eg = score.eg() * p.endgame_half_scale[0] / 1024;
        #[cfg(not(any(feature = "tune", test)))]
        let eg = score.eg();
        let tapered =
            score.mg() * material.phase + eg * (PHASE_MIDGAME - material.phase) * sf / SCALE_NORMAL;
        let value = tapered / PHASE_MIDGAME;
        crate::diag_count!(eval_full);
        ClassicalValue {
            value: from_side_to_move(board, value) + p.tempo[0],
            path: EvalPath::Full,
        }
    }
}

/// The families of terms the tune build scales, as `family_scale` indexes
/// them.
mod family {
    pub(super) const MATERIAL: usize = 0;
    pub(super) const IMBALANCE: usize = 1;
    pub(super) const PAWNS: usize = 2;
    /// Knights; bishops, rooks and queens follow in piece order.
    pub(super) const KNIGHTS: usize = 3;
    pub(super) const MOBILITY: usize = 7;
    pub(super) const KING: usize = 8;
    pub(super) const THREATS: usize = 9;
    pub(super) const PASSED: usize = 10;
    pub(super) const SPACE: usize = 11;
    pub(super) const INITIATIVE: usize = 12;
}

/// A family's contribution at its scale. At 1024 it is the contribution
/// itself, which a production build folds away.
fn at_scale(p: &ClassicalParams, family: usize, score: Score) -> Score {
    let scale = p.family_scale[family];
    if scale == 1024 {
        score
    } else {
        Score::new(score.mg() * scale / 1024, score.eg() * scale / 1024)
    }
}

/// White's value from the side to move.
fn from_side_to_move(board: &Board, value: i32) -> i32 {
    if board.side_to_move() == Color::White {
        value
    } else {
        -value
    }
}

/// The material and piece-square sum over every man, from White.
#[cfg(any(feature = "tune", feature = "texel", test))]
fn psq_score(board: &Board, psq: &PsqTables) -> Score {
    let mut score = Score::ZERO;
    for color in [Color::White, Color::Black] {
        for piece in Piece::ALL {
            for sq in board.pieces(color, piece) {
                score += Score::new(
                    psq.mg[color as usize][piece as usize][sq.index()],
                    psq.eg[color as usize][piece as usize][sq.index()],
                );
            }
        }
    }
    score
}

/// The material and piece-square terms of every man, traced.
#[cfg(feature = "texel")]
fn trace_psq(board: &Board) {
    use trace::{Target, half};
    for color in [Color::White, Color::Black] {
        for piece in Piece::ALL {
            let (mg, eg) = match piece {
                Piece::Pawn => (slot!(psq_pawn_mg), slot!(psq_pawn_eg)),
                Piece::Knight => (slot!(psq_knight_mg), slot!(psq_knight_eg)),
                Piece::Bishop => (slot!(psq_bishop_mg), slot!(psq_bishop_eg)),
                Piece::Rook => (slot!(psq_rook_mg), slot!(psq_rook_eg)),
                Piece::Queen => (slot!(psq_queen_mg), slot!(psq_queen_eg)),
                Piece::King => (slot!(psq_king_mg), slot!(psq_king_eg)),
            };
            for sq in board.pieces(color, piece) {
                let white = relative_square(color, sq);
                let (rank, file) = (usize::from(rank_of(white)), usize::from(file_of(white)));
                let bonus = if piece == Piece::Pawn {
                    (rank - 1) * 8 + file
                } else {
                    rank * 4 + usize::from(edge_file(file_of(white)))
                };
                half(color, Target::Mg, mg + bonus, 1.0);
                half(color, Target::Eg, eg + bonus, 1.0);
                if piece != Piece::King {
                    half(
                        color,
                        Target::Mg,
                        slot!(piece_value_mg) + piece as usize,
                        1.0,
                    );
                    half(
                        color,
                        Target::Eg,
                        slot!(piece_value_eg) + piece as usize,
                        1.0,
                    );
                }
            }
        }
    }
}

/// The initiative: a correction toward the side ahead, from how complex the
/// position is, which never changes the sign of either half.
fn initiative(
    board: &Board,
    p: &ClassicalParams,
    pawn_entry: &PawnEntry,
    material: &MaterialEntry,
    score: Score,
) -> Score {
    let white_king = board.king_sq(Color::White);
    let black_king = board.king_sq(Color::Black);
    let outflanking = file_distance(white_king, black_king) - rank_distance(white_king, black_king);
    let infiltration = rank_of(white_king) > 3 || rank_of(black_king) < 4;
    let pawns = pieces_of(board, Piece::Pawn);
    let both_flanks = (pawns & QUEEN_SIDE).any() && (pawns & KING_SIDE).any();
    let passed = pawn_entry.passed_count();
    let almost_unwinnable = passed == 0 && outflanking < 0 && !both_flanks;
    let npm_none = material.non_pawn == 0;

    let c = &p.complexity;
    let complexity = c[0] * passed
        + c[1] * pawns.count_i32()
        + c[2] * outflanking
        + c[3] * i32::from(infiltration)
        + c[4] * i32::from(both_flanks)
        + c[5] * i32::from(npm_none)
        - c[6] * i32::from(almost_unwinnable)
        - c[7];

    traced! {
        let factors = [
            passed,
            pawns.count_i32(),
            outflanking,
            i32::from(infiltration),
            i32::from(both_flanks),
            i32::from(npm_none),
            -i32::from(almost_unwinnable),
            -1,
        ];
        for (index, factor) in factors.into_iter().enumerate() {
            add(Target::Complexity, slot!(complexity) + index, f64::from(factor));
        }
        add(Target::InitiativeOffset, slot!(initiative_mg_offset), 1.0);
        let offset = p.initiative_mg_offset[0];
        scalars(|t| {
            t.complexity = complexity;
            t.initiative_offset = offset;
        });
    }
    let (mg, eg) = (score.mg(), score.eg());
    Score::new(
        mg.signum()
            * (complexity + p.initiative_mg_offset[0])
                .min(0)
                .max(-mg.abs()),
        eg.signum() * complexity.max(-eg.abs()),
    )
}

/// The endgame half's scale for the side ahead in it: the material entry's,
/// or when that is the normal one, the general rules.
fn scale_factor(board: &Board, p: &ClassicalParams, material: &MaterialEntry, eg: i32) -> i32 {
    let strong = if eg > 0 { Color::White } else { Color::Black };
    let mut sf = material.scale_factor(board, p, strong);
    if sf == SCALE_NORMAL {
        let opposite_bishops = opposite_bishops(board);
        if opposite_bishops && material.non_pawn == 2 * p.piece_value_mg[Piece::Bishop as usize] {
            sf = p.opposite_bishops_scale[0];
        } else {
            let per_pawn = p.scale_per_pawn[usize::from(!opposite_bishops)];
            sf = sf.min(p.scale_base[0] + per_pawn * count(board, strong, Piece::Pawn));
        }
        sf = (sf + p.scale_clock_zero[0]).max(0);
    }
    sf
}

/// One bishop each, on squares of opposite colours.
fn opposite_bishops(board: &Board) -> bool {
    let white = board.pieces(Color::White, Piece::Bishop);
    let black = board.pieces(Color::Black, Piece::Bishop);
    white.count() == 1 && black.count() == 1 && opposite_colors(white.lsb(), black.lsb())
}

// --- Scores -------------------------------------------------------------------

/// A middlegame and an endgame value, added and divided separately.
///
/// Both halves in one word, the endgame's in the high 32 bits, so one
/// operation adds, subtracts or multiplies both: the middlegame half borrows
/// from the high one when it is negative, which reading them gives back.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Score(i64);

impl Score {
    pub(super) const ZERO: Self = Self(0);

    #[inline(always)]
    pub(super) const fn new(mg: i32, eg: i32) -> Self {
        Self(((eg as i64) << 32) + mg as i64)
    }

    /// A `[mg, eg]` weight.
    #[inline(always)]
    pub(super) const fn pair(weight: [i32; 2]) -> Self {
        Self::new(weight[0], weight[1])
    }

    #[inline(always)]
    pub(super) const fn mg(self) -> i32 {
        crate::infra::split_i64(self.0).0
    }

    #[inline(always)]
    pub(super) const fn eg(self) -> i32 {
        crate::infra::split_i64(self.0).1
    }
}

impl std::fmt::Debug for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Score({}, {})", self.mg(), self.eg())
    }
}

impl Add for Score {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Score {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl Neg for Score {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl AddAssign for Score {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl SubAssign for Score {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul<i32> for Score {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self {
        Self(self.0 * i64::from(rhs))
    }
}

impl Div<i32> for Score {
    type Output = Self;
    fn div(self, rhs: i32) -> Self {
        Self::new(self.mg() / rhs, self.eg() / rhs)
    }
}

/// The material and piece-square sum of the compiled-in weights, from White,
/// which the board keeps as men are placed, lifted and moved: a move changes
/// two to four of its terms, and the evaluation reads it at every call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PsqSum(Score);

impl PsqSum {
    /// No men.
    pub(crate) const ZERO: Self = Self(Score::ZERO);

    pub(super) const fn new(score: Score) -> Self {
        Self(score)
    }

    #[cfg(any(not(any(feature = "tune", feature = "texel")), test))]
    #[inline(always)]
    pub(super) fn score(self) -> Score {
        self.0
    }

    /// The man of this code placed on `sq`.
    #[inline(always)]
    pub(crate) fn add(&mut self, code: usize, sq: Square) {
        self.0 += params::MAN_VALUES[code & 15][sq.index()].0;
    }

    /// The man of this code lifted from `sq`.
    #[inline(always)]
    pub(crate) fn remove(&mut self, code: usize, sq: Square) {
        self.0 -= params::MAN_VALUES[code & 15][sq.index()].0;
    }

    /// The sum after `moving` goes from `from` to `to`, taking `taken`
    /// there; an empty square's code counts nothing.
    #[inline(always)]
    pub(crate) fn after(self, moving: usize, taken: usize, from: Square, to: Square) -> Self {
        let men = &params::MAN_VALUES[moving & 15];
        Self(
            self.0 + men[to.index()].0
                - men[from.index()].0
                - params::MAN_VALUES[taken & 15][to.index()].0,
        )
    }
}

// --- Geometry -----------------------------------------------------------------

const FILE_A: Bitboard = Bitboard(0x0101_0101_0101_0101);
const FILE_H: Bitboard = Bitboard(0x8080_8080_8080_8080);
const RANK_1: Bitboard = Bitboard(0xFF);
const RANK_8: Bitboard = Bitboard(0xFF << 56);
const QUEEN_SIDE: Bitboard = Bitboard(0x0F0F_0F0F_0F0F_0F0F);
const KING_SIDE: Bitboard = Bitboard(0xF0F0_F0F0_F0F0_F0F0);
const CENTER_FILES: Bitboard = Bitboard(0x3C3C_3C3C_3C3C_3C3C);
/// d4, e4, d5 and e5.
const CENTER: Bitboard = Bitboard(0x0000_0018_1800_0000);
const DARK_SQUARES: Bitboard = Bitboard(0xAA55_AA55_AA55_AA55);

/// The files of the king's flank, by the king's file.
const KING_FLANK: [Bitboard; 8] = [
    Bitboard(QUEEN_SIDE.0 ^ file_mask(3).0),
    QUEEN_SIDE,
    QUEEN_SIDE,
    CENTER_FILES,
    CENTER_FILES,
    KING_SIDE,
    KING_SIDE,
    Bitboard(KING_SIDE.0 ^ file_mask(4).0),
];

const fn file_mask(file: u8) -> Bitboard {
    Bitboard(FILE_A.0 << file)
}

const fn rank_mask(rank: u8) -> Bitboard {
    Bitboard(RANK_1.0 << (8 * rank))
}

const fn file_of(sq: Square) -> u8 {
    sq.0 & 7
}

const fn rank_of(sq: Square) -> u8 {
    sq.0 >> 3
}

const fn make_square(file: u8, rank: u8) -> Square {
    Square(rank * 8 + file)
}

/// The rank from `color`'s side, 0 to 7.
const fn relative_rank(color: Color, sq: Square) -> u8 {
    match color {
        Color::White => rank_of(sq),
        Color::Black => 7 - rank_of(sq),
    }
}

/// The square seen from `color`'s side: Black's mirrored to White's.
const fn relative_square(color: Color, sq: Square) -> Square {
    match color {
        Color::White => sq,
        Color::Black => Square(sq.0 ^ 56),
    }
}

/// The square vertically mirrored.
const fn flip_rank(sq: Square) -> Square {
    Square(sq.0 ^ 56)
}

/// The square one step toward `color`'s promotion rank. The caller knows
/// the square is not on that rank.
const fn forward(color: Color, sq: Square) -> Square {
    match color {
        Color::White => Square(sq.0 + 8),
        Color::Black => Square(sq.0 - 8),
    }
}

/// The square one step back from `color`'s promotion rank.
const fn backward(color: Color, sq: Square) -> Square {
    forward(opposite(color), sq)
}

const fn opposite(color: Color) -> Color {
    match color {
        Color::White => Color::Black,
        Color::Black => Color::White,
    }
}

fn file_distance(a: Square, b: Square) -> i32 {
    (i32::from(file_of(a)) - i32::from(file_of(b))).abs()
}

fn rank_distance(a: Square, b: Square) -> i32 {
    (i32::from(rank_of(a)) - i32::from(rank_of(b))).abs()
}

/// The king's distance.
fn distance(a: Square, b: Square) -> i32 {
    file_distance(a, b).max(rank_distance(a, b))
}

/// The file mapped onto files a to d.
const fn edge_file(file: u8) -> u8 {
    if file < 4 { file } else { 7 - file }
}

fn opposite_colors(a: Square, b: Square) -> bool {
    DARK_SQUARES.contains(a) != DARK_SQUARES.contains(b)
}

/// The ranks strictly ahead of `sq` for `color`.
const fn forward_ranks(color: Color, sq: Square) -> Bitboard {
    match color {
        Color::White => Bitboard(!RANK_1.0 << (8 * rank_of(sq))),
        Color::Black => Bitboard(!RANK_8.0 >> (8 * (7 - rank_of(sq)))),
    }
}

/// The squares ahead of `sq` on its file, for `color`.
const fn forward_file(color: Color, sq: Square) -> Bitboard {
    Bitboard(forward_ranks(color, sq).0 & file_mask(file_of(sq)).0)
}

/// The files beside `sq`'s.
const fn adjacent_files(sq: Square) -> Bitboard {
    let file = file_mask(file_of(sq));
    Bitboard(file.east().0 | file.west().0)
}

/// The squares ahead of `sq` on the files beside it.
const fn pawn_attack_span(color: Color, sq: Square) -> Bitboard {
    Bitboard(forward_ranks(color, sq).0 & adjacent_files(sq).0)
}

/// The squares ahead of `sq` on its file and the files beside it.
const fn passed_pawn_span(color: Color, sq: Square) -> Bitboard {
    Bitboard(forward_ranks(color, sq).0 & (adjacent_files(sq).0 | file_mask(file_of(sq)).0))
}

/// The set moved one rank toward `color`'s promotion rank.
const fn up(color: Color, bb: Bitboard) -> Bitboard {
    match color {
        Color::White => bb.north(),
        Color::Black => bb.south(),
    }
}

/// The set moved one rank toward `color`'s first rank.
const fn down(color: Color, bb: Bitboard) -> Bitboard {
    up(opposite(color), bb)
}

/// The squares `color`'s pawns on `pawns` attack.
const fn pawn_attacks(color: Color, pawns: Bitboard) -> Bitboard {
    match color {
        Color::White => Bitboard(pawns.north_west().0 | pawns.north_east().0),
        Color::Black => Bitboard(pawns.south_west().0 | pawns.south_east().0),
    }
}

/// The squares two of `color`'s pawns on `pawns` attack.
const fn pawn_double_attacks(color: Color, pawns: Bitboard) -> Bitboard {
    match color {
        Color::White => Bitboard(pawns.north_west().0 & pawns.north_east().0),
        Color::Black => Bitboard(pawns.south_west().0 & pawns.south_east().0),
    }
}

/// The most advanced square of `bb` for `color`.
fn frontmost(color: Color, bb: Bitboard) -> Square {
    match color {
        Color::White => bb.msb(),
        Color::Black => bb.lsb(),
    }
}

/// Both colours' men of a kind.
fn pieces_of(board: &Board, piece: Piece) -> Bitboard {
    board.pieces_of(piece)
}

fn count(board: &Board, color: Color, piece: Piece) -> i32 {
    board.pieces(color, piece).count_i32()
}

/// A count as the evaluation's integer.
trait CountI32 {
    fn count_i32(self) -> i32;
}

impl CountI32 for Bitboard {
    fn count_i32(self) -> i32 {
        crate::infra::to_i32(self.count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Move;

    /// The sum the board keeps is the sum over every man of the compiled-in
    /// weights, after every move made and unmade to depth 3 from positions
    /// with castling, en passant, promotions and captures of every kind.
    #[test]
    fn the_kept_piece_square_sum_is_the_full_sum() {
        let tables = build_psq(&ClassicalParams::DEFAULT);
        let fens = [
            crate::board::STARTING_FEN,
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P1q1/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
            "rnbqkb1r/pp1p1ppp/5n2/2pPp3/8/8/PPP1PPPP/RNBQKBNR w KQkq e6 0 4",
        ];
        let mut positions = 0;
        for fen in fens {
            let mut board = Board::from_fen(fen).expect("a test position");
            positions += walk(&mut board, &tables, 3);
        }
        assert!(
            positions > 100_000,
            "the walk reached {positions} positions"
        );
    }

    /// Checks the sum at every position below `board` to `depth`, and again
    /// after each unmake; the number of positions checked.
    fn walk(board: &mut Board, tables: &PsqTables, depth: u32) -> u64 {
        assert_eq!(
            board.psq_sum().score(),
            psq_score(board, tables),
            "{}",
            board.to_fen()
        );
        if depth == 0 {
            return 1;
        }
        let moves: Vec<Move> = board.generate_legal_moves();
        let mut positions = 1;
        for mv in moves {
            board.make_move(mv);
            positions += walk(board, tables, depth - 1);
            board.unmake_move(mv);
            assert_eq!(
                board.psq_sum().score(),
                psq_score(board, tables),
                "after {mv}"
            );
        }
        positions
    }
}
