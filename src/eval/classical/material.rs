//! The material table: for a set of piece counts, the game phase, the
//! imbalance, a specialised endgame value or scaling rule when the material
//! has one, and each side's default scale factor.

use super::endgame::{self, Ending, EndingKind, ScaleKind, ScaleRule};
use super::{ClassicalParams, PHASE_MIDGAME, SCALE_NORMAL, opposite};
use crate::board::{Board, Color, Material, Piece};

/// Entries a table holds. A material signature is rarely new, so a small
/// table is enough.
pub(super) const TABLE_SIZE: usize = 8_192;

/// The scale factor of a draw.
const SCALE_DRAW: i32 = 0;

/// Pawns to queens, by colour.
type Counts = [[i32; 5]; 2];

/// What the material says, for one set of piece counts.
#[derive(Clone, Copy)]
pub(super) struct MaterialEntry {
    /// The men's own number ([`Material::key`]); 0, which no position has,
    /// for an empty slot.
    key: u64,
    /// Both sides' non-pawn material, at its middlegame values.
    pub(super) non_pawn: i32,
    /// From White, added to both halves.
    pub(super) imbalance: i32,
    /// 0 (endgame) to 128 (middlegame), from the non-pawn material.
    pub(super) phase: i32,
    /// The specialised value that replaces the whole evaluation.
    pub(super) value_fn: Option<Ending>,
    /// A scaling rule for each side as the strong side.
    scaling: [Option<ScaleRule>; 2],
    /// Each side's scale factor when no rule answers.
    factor: [i32; 2],
}

impl MaterialEntry {
    pub(super) const EMPTY: Self = Self {
        key: 0,
        non_pawn: 0,
        imbalance: 0,
        phase: 0,
        value_fn: None,
        scaling: [None; 2],
        factor: [SCALE_NORMAL; 2],
    };

    /// The scale factor for `strong` as the side ahead: its rule's, when
    /// the rule applies to the position, and otherwise its default.
    pub(super) fn scale_factor(&self, board: &Board, p: &ClassicalParams, strong: Color) -> i32 {
        self.scaling[strong as usize]
            .and_then(|rule| endgame::scale(rule, board, p))
            .unwrap_or(self.factor[strong as usize])
    }
}

/// The position's material entry, computed when its slot holds another.
pub(super) fn probe<'a>(
    table: &'a mut [MaterialEntry],
    board: &Board,
    p: &ClassicalParams,
) -> &'a MaterialEntry {
    let material = board.material();
    let key = material.key();
    let slot =
        crate::infra::index(key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 51) & (TABLE_SIZE - 1);
    let entry = &mut table[slot];
    if entry.key != key {
        *entry = compute(material, p);
    }
    entry
}

/// A material's own value function, or mating material against a bare king.
fn value_function(counts: &Counts, p: &ClassicalParams) -> Option<Ending> {
    exact_ending(counts).or_else(|| {
        [Color::White, Color::Black]
            .into_iter()
            .find(|&strong| {
                is_lone_king(counts, opposite(strong))
                    && non_pawn(counts, p, strong) >= p.piece_value_mg[Piece::Rook as usize]
            })
            .map(|strong| Ending {
                kind: EndingKind::LoneKing,
                strong,
            })
    })
}

fn counts(material: Material) -> Counts {
    let mut counts = [[0; 5]; 2];
    for color in [Color::White, Color::Black] {
        for piece in [
            Piece::Pawn,
            Piece::Knight,
            Piece::Bishop,
            Piece::Rook,
            Piece::Queen,
        ] {
            counts[color as usize][piece as usize] = material.count(color, piece);
        }
    }
    counts
}

fn compute(material: Material, p: &ClassicalParams) -> MaterialEntry {
    let counts = &counts(material);
    let mut entry = MaterialEntry {
        key: material.key(),
        ..MaterialEntry::EMPTY
    };
    let npm = [
        non_pawn(counts, p, Color::White),
        non_pawn(counts, p, Color::Black),
    ];
    let total = npm[0] + npm[1];
    entry.non_pawn = total;
    let clamped = if total < p.endgame_limit[0] {
        p.endgame_limit[0]
    } else if total > p.midgame_limit[0] {
        p.midgame_limit[0]
    } else {
        total
    };
    entry.phase =
        (clamped - p.endgame_limit[0]) * PHASE_MIDGAME / (p.midgame_limit[0] - p.endgame_limit[0]);

    // A material with its own value function is valued by it alone.
    if let Some(ending) = value_function(counts, p) {
        entry.value_fn = Some(ending);
        return entry;
    }

    // A material with its own scaling rule keeps no other knowledge.
    if let Some(rule) = exact_scaling(counts) {
        entry.scaling[rule.strong as usize] = Some(rule);
        return entry;
    }

    // Rules shared by many materials.
    for strong in [Color::White, Color::Black] {
        let us = &counts[strong as usize];
        let them = &counts[opposite(strong) as usize];
        if npm[strong as usize] == p.piece_value_mg[Piece::Bishop as usize] && us[0] >= 1 {
            entry.scaling[strong as usize] = Some(ScaleRule {
                kind: ScaleKind::BishopPawns,
                strong,
            });
        } else if us[0] == 0
            && npm[strong as usize] == p.piece_value_mg[Piece::Queen as usize]
            && them[Piece::Rook as usize] == 1
            && them[0] >= 1
        {
            entry.scaling[strong as usize] = Some(ScaleRule {
                kind: ScaleKind::QueenVsRookPawns,
                strong,
            });
        }
    }

    let white_pawns = counts[0][0];
    let black_pawns = counts[1][0];
    if total == 0 && white_pawns + black_pawns > 0 {
        if black_pawns == 0 {
            entry.scaling[0] = Some(ScaleRule {
                kind: ScaleKind::PawnsVsKing,
                strong: Color::White,
            });
        } else if white_pawns == 0 {
            entry.scaling[1] = Some(ScaleRule {
                kind: ScaleKind::PawnsVsKing,
                strong: Color::Black,
            });
        } else if white_pawns == 1 && black_pawns == 1 {
            entry.scaling[0] = Some(ScaleRule {
                kind: ScaleKind::PawnVsPawn,
                strong: Color::White,
            });
            entry.scaling[1] = Some(ScaleRule {
                kind: ScaleKind::PawnVsPawn,
                strong: Color::Black,
            });
        }
    }

    // Without pawns, a side not more than a bishop ahead wins with difficulty.
    let bishop = p.piece_value_mg[Piece::Bishop as usize];
    let rook = p.piece_value_mg[Piece::Rook as usize];
    for strong in [Color::White, Color::Black] {
        let us = npm[strong as usize];
        let them = npm[opposite(strong) as usize];
        if counts[strong as usize][0] == 0 && us - them <= bishop {
            entry.factor[strong as usize] = if us < rook {
                SCALE_DRAW
            } else if them <= bishop {
                p.pawnless_scale[0]
            } else {
                p.pawnless_scale[1]
            };
        }
    }

    entry.imbalance = (imbalance(counts, p, Color::White) - imbalance(counts, p, Color::Black))
        / p.imbalance_divisor[0];
    entry
}

fn non_pawn(counts: &Counts, p: &ClassicalParams, color: Color) -> i32 {
    (1..5)
        .map(|piece| counts[color as usize][piece] * p.piece_value_mg[piece])
        .sum()
}

/// No man but the king.
fn is_lone_king(counts: &Counts, color: Color) -> bool {
    counts[color as usize].iter().all(|&n| n == 0)
}

/// Whether the strong side has exactly `us` and the other exactly `them`,
/// as pawns to queens.
fn is_material(counts: &Counts, strong: Color, us: [i32; 5], them: [i32; 5]) -> bool {
    counts[strong as usize] == us && counts[opposite(strong) as usize] == them
}

const NONE: [i32; 5] = [0, 0, 0, 0, 0];
const P: [i32; 5] = [1, 0, 0, 0, 0];
const N: [i32; 5] = [0, 1, 0, 0, 0];
const B: [i32; 5] = [0, 0, 1, 0, 0];
const R: [i32; 5] = [0, 0, 0, 1, 0];
const Q: [i32; 5] = [0, 0, 0, 0, 1];

/// The materials that have a value function of their own: strong side's
/// men, weak side's men, the function.
const EXACT_ENDINGS: [([i32; 5], [i32; 5], EndingKind); 9] = [
    (P, NONE, EndingKind::KingPawn),
    ([0, 2, 0, 0, 0], NONE, EndingKind::KnightsVsKing),
    ([0, 1, 1, 0, 0], NONE, EndingKind::BishopKnightMate),
    (R, P, EndingKind::RookVsPawn),
    (R, B, EndingKind::RookVsBishop),
    (R, N, EndingKind::RookVsKnight),
    (Q, P, EndingKind::QueenVsPawn),
    (Q, R, EndingKind::QueenVsRook),
    ([0, 2, 0, 0, 0], P, EndingKind::KnightsVsPawn),
];

/// The materials that have a scaling rule of their own.
const EXACT_SCALINGS: [([i32; 5], [i32; 5], ScaleKind); 8] = [
    ([1, 1, 0, 0, 0], NONE, ScaleKind::KnightPawn),
    ([1, 1, 0, 0, 0], B, ScaleKind::KnightPawnVsBishop),
    ([1, 0, 0, 1, 0], R, ScaleKind::RookPawnVsRook),
    ([1, 0, 0, 1, 0], B, ScaleKind::RookPawnVsBishop),
    ([1, 0, 1, 0, 0], B, ScaleKind::BishopPawnVsBishop),
    ([1, 0, 1, 0, 0], N, ScaleKind::BishopPawnVsKnight),
    ([2, 0, 1, 0, 0], B, ScaleKind::BishopPawnsVsBishop),
    (
        [2, 0, 0, 1, 0],
        [1, 0, 0, 1, 0],
        ScaleKind::RookPawnsVsRookPawn,
    ),
];

fn exact_ending(counts: &Counts) -> Option<Ending> {
    EXACT_ENDINGS.iter().find_map(|&(us, them, kind)| {
        [Color::White, Color::Black]
            .into_iter()
            .find(|&strong| is_material(counts, strong, us, them))
            .map(|strong| Ending { kind, strong })
    })
}

fn exact_scaling(counts: &Counts) -> Option<ScaleRule> {
    EXACT_SCALINGS.iter().find_map(|&(us, them, kind)| {
        [Color::White, Color::Black]
            .into_iter()
            .find(|&strong| is_material(counts, strong, us, them))
            .map(|strong| ScaleRule { kind, strong })
    })
}

/// The imbalance's weights, traced: each one's coefficient is White's
/// products less Black's, over the divisor, in both halves. A material with
/// a value function or a scaling rule of its own has no imbalance.
#[cfg(feature = "texel")]
pub(super) fn trace_imbalance(board: &Board, p: &ClassicalParams) {
    use super::trace::{Target, add, truncated};
    let counts = &counts(board.material());
    if value_function(counts, p).is_some() || exact_scaling(counts).is_some() {
        return;
    }
    let mut ours_coef = [0.0; 21];
    let mut theirs_coef = [0.0; 21];
    for us in [Color::White, Color::Black] {
        let extended = |color: Color| {
            let c = &counts[color as usize];
            [i32::from(c[2] > 1), c[0], c[1], c[2], c[3], c[4]]
        };
        let ours = extended(us);
        let theirs = extended(opposite(us));
        let sign = super::trace::sign(us);
        for a in 0..6 {
            for b in 0..=a {
                let index = a * (a + 1) / 2 + b;
                ours_coef[index] += sign * f64::from(ours[a] * ours[b]);
                theirs_coef[index] += sign * f64::from(ours[a] * theirs[b]);
            }
        }
    }
    let divisor = f64::from(p.imbalance_divisor[0]);
    for (first, coefs) in [
        (slot!(imbalance_ours), ours_coef),
        (slot!(imbalance_theirs), theirs_coef),
    ] {
        for (index, coef) in coefs.into_iter().enumerate() {
            add(Target::Mg, first + index, coef / divisor);
            add(Target::Eg, first + index, coef / divisor);
        }
    }
    truncated(Target::Mg);
    truncated(Target::Eg);
}

/// One side's half of the imbalance: the quadratic form over the bishop
/// pair and the counts, ours against ours and ours against theirs.
fn imbalance(counts: &Counts, p: &ClassicalParams, us: Color) -> i32 {
    let extended = |color: Color| {
        let c = &counts[color as usize];
        [i32::from(c[2] > 1), c[0], c[1], c[2], c[3], c[4]]
    };
    let ours = extended(us);
    let theirs = extended(opposite(us));
    let mut bonus = 0;
    for a in 0..6 {
        if ours[a] == 0 {
            continue;
        }
        let mut v = 0;
        for b in 0..=a {
            let index = a * (a + 1) / 2 + b;
            v += p.imbalance_ours[index] * ours[b] + p.imbalance_theirs[index] * theirs[b];
        }
        bonus += ours[a] * v;
    }
    bonus
}
