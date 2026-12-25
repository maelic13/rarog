//! The fitting manifest: every weight of the classical evaluation, free,
//! frozen or excluded, with the reason.
//!
//! *Free*: the value is linear in it on every row the fit reads, or the
//! trace carries its exact derivative (the danger index's penalty). *Frozen*:
//! it scales a term on those rows and stays at its seed, for the reason given.
//! *Excluded*: it scales nothing the fit reads, or it is not a weight (a
//! gauge, a tune coordinate, a bound, a threshold or a divisor of the
//! arithmetic). One table decides every weight, so the counts always sum to
//! the flat list's size.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use rarog::eval::classical::ClassicalParams;

/// Which weights the fit moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    /// The linear weights; king danger frozen.
    Linear,
    /// The linear weights and king danger's weights and constant, in one pass.
    Joint,
    /// King danger's weights and constant alone; every linear weight held.
    King,
    /// The joint arm's weights and the imbalance, from the neutral start; the
    /// weights of [`COORDINATES`] are held for their own step.
    Whole,
}

impl Arm {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "linear" => Some(Self::Linear),
            "joint" => Some(Self::Joint),
            "king" => Some(Self::King),
            "whole" => Some(Self::Whole),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Joint => "joint",
            Self::King => "king",
            Self::Whole => "whole",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Free,
    Frozen(&'static str),
    Excluded(&'static str),
}

impl Status {
    pub fn word(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Frozen(_) => "frozen",
            Self::Excluded(_) => "excluded",
        }
    }

    pub fn reason(self) -> &'static str {
        match self {
            Self::Free => "",
            Self::Frozen(reason) | Self::Excluded(reason) => reason,
        }
    }
}

/// How a whole field is decided.
#[derive(Clone, Copy)]
enum Rule {
    Free,
    Frozen(&'static str),
    Excluded(&'static str),
    /// King danger's weights: free in the joint arm, frozen in the linear.
    KingDanger,
    /// The imbalance's weights: free in the whole arm alone.
    Imbalance,
}

const KING_DANGER_FROZEN: &str =
    "king danger's index: frozen in the linear arm, fitted in the joint and the king arms";
const LINEAR_HELD: &str = "the king arm holds every linear weight at its seed";
const COLLINEAR: &str = "collinear with its piece-square table, whose common shift is the piece's value; the middlegame values also set the phase, the space gate and the material rules";
const IMBALANCE: &str = "the imbalance: linear in its weights up to the divisor's truncation, not read for cycle 1 (RAR-E83), E.9.5's";
const INITIATIVE: &str = "the initiative: linear in the complexity, which it caps by the halves, and its endgame correction jumps by twice the complexity where the endgame half changes sign; not read for cycle 1 (RAR-E83), E.9.5's";
const SCALE_FACTOR: &str = "a scale factor of the endgame half, which multiplies the halves: not linear, not read for cycle 1 (RAR-E83), E.9.5's";
const MULTIPLIER: &str = "a multiplier or offset of other weights (the value is bilinear in the pair); held so its partners are linear";
const DIVISOR: &str = "a divisor of the arithmetic: the value is not linear in it";
const THRESHOLD: &str = "a threshold, cap or bound: it moves a branch, not a term";
const LAZY_GATE: &str = "the lazy exit's gate: it chooses a path, not a term; the fit takes the exit or not as its weights decide";
const ENDGAME: &str = "a specialised ending's constant: its value replaces the evaluation on rows out of the fit, or it is a scaling rule, frozen with the scale factor";

/// Each field, in declaration order. A field missing here, or named here and
/// not a field, fails the manifest's test.
const RULES: &[(&str, Rule)] = &[
    ("piece_value_mg", Rule::Frozen(COLLINEAR)),
    ("piece_value_eg", Rule::Frozen(COLLINEAR)),
    ("psq_knight_mg", Rule::Free),
    ("psq_knight_eg", Rule::Free),
    ("psq_bishop_mg", Rule::Free),
    ("psq_bishop_eg", Rule::Free),
    ("psq_rook_mg", Rule::Free),
    ("psq_rook_eg", Rule::Free),
    ("psq_queen_mg", Rule::Free),
    ("psq_queen_eg", Rule::Free),
    ("psq_king_mg", Rule::Free),
    ("psq_king_eg", Rule::Free),
    ("psq_pawn_mg", Rule::Free),
    ("psq_pawn_eg", Rule::Free),
    (
        "midgame_limit",
        Rule::Excluded("a bound of the phase, which tapers the halves: not a weight"),
    ),
    (
        "endgame_limit",
        Rule::Excluded("a bound of the phase, which tapers the halves: not a weight"),
    ),
    ("imbalance_ours", Rule::Imbalance),
    ("imbalance_theirs", Rule::Imbalance),
    ("imbalance_divisor", Rule::Excluded(DIVISOR)),
    ("pawnless_scale", Rule::Frozen(SCALE_FACTOR)),
    ("pawn_backward", Rule::Free),
    ("pawn_doubled", Rule::Free),
    ("pawn_isolated", Rule::Free),
    ("pawn_weak_lever", Rule::Free),
    ("pawn_weak_unopposed", Rule::Free),
    ("pawn_connected", Rule::Free),
    ("pawn_connected_factor", Rule::Frozen(MULTIPLIER)),
    ("pawn_connected_support", Rule::Free),
    ("pawn_connected_eg_rank_offset", Rule::Frozen(MULTIPLIER)),
    ("pawn_connected_eg_divisor", Rule::Excluded(DIVISOR)),
    ("shelter_strength", Rule::Free),
    ("unblocked_storm", Rule::Free),
    ("blocked_storm", Rule::Free),
    ("shelter_base", Rule::Free),
    ("king_pawn_distance", Rule::Free),
    ("mobility_knight_mg", Rule::Free),
    ("mobility_knight_eg", Rule::Free),
    ("mobility_bishop_mg", Rule::Free),
    ("mobility_bishop_eg", Rule::Free),
    ("mobility_rook_mg", Rule::Free),
    ("mobility_rook_eg", Rule::Free),
    ("mobility_queen_mg", Rule::Free),
    ("mobility_queen_eg", Rule::Free),
    ("outpost", Rule::Free),
    ("outpost_factor", Rule::Frozen(MULTIPLIER)),
    ("reachable_outpost", Rule::Free),
    ("minor_behind_pawn", Rule::Free),
    ("king_protector", Rule::Free),
    ("bishop_pawns", Rule::Free),
    ("bishop_pawns_base", Rule::Frozen(MULTIPLIER)),
    ("long_diagonal_bishop", Rule::Free),
    ("rook_on_queen_file", Rule::Free),
    ("rook_on_file_mg", Rule::Free),
    ("rook_on_file_eg", Rule::Free),
    ("trapped_rook", Rule::Free),
    ("trapped_rook_mobility", Rule::Excluded(THRESHOLD)),
    ("trapped_rook_factor", Rule::Frozen(MULTIPLIER)),
    ("weak_queen", Rule::Free),
    ("king_attack_weight", Rule::KingDanger),
    ("safe_check", Rule::KingDanger),
    ("danger_weak_ring", Rule::KingDanger),
    ("danger_unsafe_checks", Rule::KingDanger),
    ("danger_blockers", Rule::KingDanger),
    ("danger_king_attacks", Rule::KingDanger),
    ("danger_flank_attack_mul", Rule::KingDanger),
    ("danger_flank_attack_div", Rule::Excluded(DIVISOR)),
    ("danger_no_queen", Rule::KingDanger),
    ("danger_knight_defender", Rule::KingDanger),
    (
        "danger_shelter_mul",
        Rule::Frozen(
            "the shelter's part of the danger index is bilinear in this multiplier and the shelter's weights, which the fit moves",
        ),
    ),
    ("danger_shelter_div", Rule::Excluded(DIVISOR)),
    ("danger_flank_defense", Rule::KingDanger),
    ("danger_constant", Rule::KingDanger),
    ("danger_threshold", Rule::Excluded(THRESHOLD)),
    (
        "danger_map_mg_div",
        Rule::Excluded(
            "the danger map's middlegame divisor: an integer step of the curve, held as its scale",
        ),
    ),
    (
        "danger_map_eg_div",
        Rule::Excluded(
            "the danger map's endgame divisor: its integer grid (16 against 15 or 17) is too coarse to carry a fitted slope",
        ),
    ),
    ("pawnless_flank", Rule::Free),
    ("flank_attacks", Rule::Free),
    ("threat_by_minor_mg", Rule::Free),
    ("threat_by_minor_eg", Rule::Free),
    ("threat_by_rook_mg", Rule::Free),
    ("threat_by_rook_eg", Rule::Free),
    ("threat_by_king", Rule::Free),
    ("hanging", Rule::Free),
    ("restricted_piece", Rule::Free),
    ("threat_by_safe_pawn", Rule::Free),
    ("threat_by_pawn_push", Rule::Free),
    ("knight_on_queen", Rule::Free),
    ("slider_on_queen", Rule::Free),
    ("passed_rank_mg", Rule::Free),
    ("passed_rank_eg", Rule::Free),
    ("passed_weight_mul", Rule::Frozen(MULTIPLIER)),
    ("passed_weight_offset", Rule::Frozen(MULTIPLIER)),
    ("passed_king_distance_cap", Rule::Excluded(THRESHOLD)),
    (
        "passed_their_king_mul",
        Rule::Frozen(
            "inside a truncating division whose quotient the rank weight multiplies: not linear",
        ),
    ),
    ("passed_their_king_div", Rule::Excluded(DIVISOR)),
    ("passed_our_king", Rule::Free),
    ("passed_free", Rule::Free),
    ("passed_defended", Rule::Free),
    ("passed_candidate_div", Rule::Excluded(DIVISOR)),
    ("passed_file", Rule::Free),
    ("space_threshold", Rule::Excluded(THRESHOLD)),
    (
        "space_weight_offset",
        Rule::Frozen("space has no linear weight: its weight is squared"),
    ),
    ("space_divisor", Rule::Excluded(DIVISOR)),
    ("complexity", Rule::Frozen(INITIATIVE)),
    ("initiative_mg_offset", Rule::Frozen(INITIATIVE)),
    ("opposite_bishops_scale", Rule::Frozen(SCALE_FACTOR)),
    ("scale_base", Rule::Frozen(SCALE_FACTOR)),
    ("scale_per_pawn", Rule::Frozen(SCALE_FACTOR)),
    ("scale_clock_zero", Rule::Frozen(SCALE_FACTOR)),
    ("lazy_threshold", Rule::Excluded(LAZY_GATE)),
    ("lazy_material_div", Rule::Excluded(LAZY_GATE)),
    ("tempo", Rule::Free),
    ("known_win", Rule::Excluded(ENDGAME)),
    ("push_to_edges", Rule::Excluded(ENDGAME)),
    ("push_to_corners", Rule::Excluded(ENDGAME)),
    ("push_close", Rule::Excluded(ENDGAME)),
    ("push_away", Rule::Excluded(ENDGAME)),
    ("krkp_drawish", Rule::Excluded(ENDGAME)),
    ("krkp_general", Rule::Excluded(ENDGAME)),
    ("krpkr_seventh", Rule::Excluded(ENDGAME)),
    ("krpkr_behind", Rule::Excluded(ENDGAME)),
    ("krpkr_in_path", Rule::Excluded(ENDGAME)),
    ("krpkr_beside", Rule::Excluded(ENDGAME)),
    ("krpkb", Rule::Excluded(ENDGAME)),
    ("krppkrp_scale", Rule::Excluded(ENDGAME)),
    (
        "scale_1024",
        Rule::Excluded(
            "the conversion to search units: the gauge, one degree of freedom with the link's scale, held fixed",
        ),
    ),
];

/// Weights inside a free field that the fit holds: no position moves them,
/// or another weight moves every row they move.
const UNREACHABLE: &[(&str, usize, &str)] = &[
    (
        "shelter_base",
        0,
        "collinear with the shelter strengths: each shelter adds one strength on each of three files, so their common shift is three times this",
    ),
    (
        "shelter_base",
        1,
        "both kings' shelters carry it, which cancels; the danger index reads only the middlegame part",
    ),
];

/// Tables whose free entries move together only so that their sum stays:
/// a common shift of the table is another weight's, or nothing.
pub const ZERO_SUM: &[(&str, &str)] = &[
    (
        "psq_king_mg",
        "both kings stand on the board: a common shift cancels",
    ),
    (
        "psq_king_eg",
        "both kings stand on the board: a common shift cancels",
    ),
    ("mobility_knight_mg", MOBILITY_SHIFT),
    ("mobility_knight_eg", MOBILITY_SHIFT),
    ("mobility_bishop_mg", MOBILITY_SHIFT),
    ("mobility_bishop_eg", MOBILITY_SHIFT),
    ("mobility_rook_mg", MOBILITY_SHIFT),
    ("mobility_rook_eg", MOBILITY_SHIFT),
    ("mobility_queen_mg", MOBILITY_SHIFT),
    ("mobility_queen_eg", MOBILITY_SHIFT),
];

const MOBILITY_SHIFT: &str = "each piece adds one entry, so a common shift is its square table's shift on every row the full evaluation scores (the danger index excepted), and the square table, which the lazy exit reads too, carries it";

/// The integer pairs the joint arm sets on a finer grid before it fits: the
/// same rational, so every value is unchanged, and the multiplier moves in
/// steps of 1/64 instead of 1/8.
pub const JOINT_REGRID: &[(&str, &str, i32)] =
    &[("danger_flank_attack_mul", "danger_flank_attack_div", 64)];

/// The arm's seeds: `seeds`, with the regrid of the arms that fit king
/// danger.
pub fn arm_seeds(arm: Arm, seeds: &ClassicalParams) -> ClassicalParams {
    let mut params = seeds.clone();
    if arm != Arm::Linear {
        for &(mul, div, grid) in JOINT_REGRID {
            let (m, d) = (params.get(mul, 0), params.get(div, 0));
            assert!(grid % d == 0, "{div} = {d} does not divide {grid}");
            params.set(mul, 0, m * (grid / d));
            params.set(div, 0, grid);
        }
    }
    params
}

/// The manifest of one arm: each weight's status, and the coordinates the
/// null-refit walk froze.
pub struct Manifest {
    pub arm: Arm,
    /// By flat index.
    pub status: Vec<Status>,
}

/// The reason a walked coordinate is frozen.
pub const WALKED: &str = "the null-refit walk: it moved on results the seeds already fit";

/// The reason a cell the fit rows reach too seldom is frozen.
pub const THIN: &str = "the cell floor: too few fit rows or too few games reach it; held at zero";

impl Manifest {
    pub fn new(arm: Arm, walked: &BTreeSet<usize>) -> Self {
        let mut status = Vec::with_capacity(ClassicalParams::FLAT_SIZE);
        for &(name, len) in ClassicalParams::NAMES {
            let rule = RULES
                .iter()
                .find(|(field, _)| *field == name)
                .unwrap_or_else(|| panic!("the manifest has no rule for {name}"))
                .1;
            for index in 0..len {
                let unreachable = UNREACHABLE
                    .iter()
                    .find(|(field, i, _)| *field == name && *i == index);
                let st = match (rule, unreachable) {
                    (Rule::Free, Some(&(_, _, reason))) => Status::Frozen(reason),
                    (Rule::Free, None) if arm == Arm::King => Status::Frozen(LINEAR_HELD),
                    (Rule::Free, None) => Status::Free,
                    (Rule::Frozen(reason), _) => Status::Frozen(reason),
                    (Rule::Excluded(reason), _) => Status::Excluded(reason),
                    (Rule::Imbalance, _) => match arm {
                        Arm::Whole => Status::Free,
                        _ => Status::Frozen(IMBALANCE),
                    },
                    (Rule::KingDanger, _) => match arm {
                        Arm::Joint | Arm::King | Arm::Whole => Status::Free,
                        Arm::Linear => Status::Frozen(KING_DANGER_FROZEN),
                    },
                };
                status.push(if arm == Arm::Whole && is_coordinate(name) {
                    Status::Frozen(COORDINATE)
                } else {
                    st
                });
            }
        }
        for &flat in walked {
            if status[flat] == Status::Free {
                status[flat] = Status::Frozen(WALKED);
            }
        }
        Self { arm, status }
    }

    /// The manifest with the free weights among `thin` held.
    pub fn without_thin(mut self, thin: &BTreeSet<usize>) -> Self {
        for &flat in thin {
            if self.status[flat] == Status::Free {
                self.status[flat] = Status::Frozen(THIN);
            }
        }
        self
    }

    /// The free coordinates' flat indices.
    pub fn free(&self) -> Vec<usize> {
        (0..self.status.len())
            .filter(|&flat| self.status[flat] == Status::Free)
            .collect()
    }

    /// Free, frozen and excluded.
    pub fn counts(&self) -> [usize; 3] {
        let mut counts = [0; 3];
        for st in &self.status {
            counts[match st {
                Status::Free => 0,
                Status::Frozen(_) => 1,
                Status::Excluded(_) => 2,
            }] += 1;
        }
        counts
    }

    /// The free coordinates of each zero-sum table, as indices into
    /// `free()`.
    pub fn zero_sum_groups(&self) -> Vec<Vec<usize>> {
        let free = self.free();
        ZERO_SUM
            .iter()
            .map(|&(name, _)| {
                let first = ClassicalParams::offset(name);
                let len = ClassicalParams::NAMES
                    .iter()
                    .find(|(field, _)| *field == name)
                    .map_or(0, |&(_, len)| len);
                free.iter()
                    .enumerate()
                    .filter(|&(_, &flat)| (first..first + len).contains(&flat))
                    .map(|(index, _)| index)
                    .collect::<Vec<usize>>()
            })
            .filter(|group| group.len() > 1)
            .collect()
    }

    /// The manifest as a table: `flat name index seed status reason`.
    pub fn table(&self, seeds: &ClassicalParams) -> String {
        let [free, frozen, excluded] = self.counts();
        let mut out = String::new();
        let _ = writeln!(
            out,
            "# arm={} free={free} frozen={frozen} excluded={excluded} total={}",
            self.arm.name(),
            ClassicalParams::FLAT_SIZE
        );
        let mut reasons: Vec<(Status, usize)> = Vec::new();
        for &st in &self.status {
            if st == Status::Free {
                continue;
            }
            match reasons.iter_mut().find(|(seen, _)| *seen == st) {
                Some((_, count)) => *count += 1,
                None => reasons.push((st, 1)),
            }
        }
        for (st, count) in reasons {
            let _ = writeln!(out, "# {} {count}: {}", st.word(), st.reason());
        }
        let _ = writeln!(out, "# clamps and sign priors: none");
        for &(name, reason) in ZERO_SUM {
            let _ = writeln!(
                out,
                "# zero-sum: the free entries of {name} keep their sum: {reason}"
            );
        }
        let _ = writeln!(out, "# flat\tname\tindex\tseed\tstatus\treason");
        for (flat, (name, index)) in flat_names().into_iter().enumerate() {
            let st = self.status[flat];
            let _ = writeln!(
                out,
                "{flat}\t{name}\t{index}\t{}\t{}\t{}",
                seeds.get(name, index),
                st.word(),
                st.reason()
            );
        }
        out
    }
}

/// Whether the weight at `flat` is one of king danger's, which the joint and
/// king arms fit.
pub fn is_king_danger(flat: usize) -> bool {
    let (name, _) = flat_names()[flat];
    RULES
        .iter()
        .any(|&(field, rule)| field == name && matches!(rule, Rule::KingDanger))
}

/// Whether the weight at `flat` is one of the imbalance's.
pub fn is_imbalance(flat: usize) -> bool {
    let (name, _) = flat_names()[flat];
    RULES
        .iter()
        .any(|&(field, rule)| field == name && matches!(rule, Rule::Imbalance))
}

const COORDINATE: &str =
    "fitted one at a time on the real evaluator's loss: it multiplies, divides or caps other terms";

/// A field fitted one number at a time: its name, its neutral start by index
/// and the range it may take.
pub type Coordinate = (&'static str, &'static [i32], [i32; 2]);

/// The fields fitted one number at a time in the whole arm.
pub const COORDINATES: &[Coordinate] = &[
    ("complexity", &[0; 8], [-400, 400]),
    ("initiative_mg_offset", &[0], [-400, 400]),
    ("pawnless_scale", &[64; 2], [0, 64]),
    ("opposite_bishops_scale", &[64], [0, 64]),
    ("scale_base", &[64], [0, 64]),
    ("scale_per_pawn", &[0; 2], [0, 64]),
    ("scale_clock_zero", &[0], [-16, 16]),
    ("pawn_connected_factor", &[1], [0, 16]),
    ("pawn_connected_eg_rank_offset", &[0], [-8, 8]),
    ("pawn_connected_eg_divisor", &[8], [1, 64]),
    ("outpost_factor", &[1; 2], [0, 16]),
    ("bishop_pawns_base", &[1], [0, 16]),
    ("trapped_rook_factor", &[1, 0], [0, 16]),
    ("danger_shelter_mul", &[1], [0, 32]),
    ("passed_weight_mul", &[1], [0, 16]),
    ("passed_weight_offset", &[0], [-32, 64]),
    ("passed_their_king_mul", &[4], [0, 64]),
    ("passed_candidate_div", &[1], [1, 8]),
    ("space_weight_offset", &[0], [0, 16]),
    ("space_divisor", &[256], [1, 1024]),
    ("danger_map_eg_div", &[64], [1, 256]),
];

fn is_coordinate(name: &str) -> bool {
    COORDINATES.iter().any(|&(field, ..)| field == name)
}

/// The piece values of the neutral start in both halves: 1, 3, 3 1/4, 5 and 9
/// pawns of 256. The material rules tell a bishop from a knight by its value.
const NEUTRAL_PIECES: [i32; 5] = [256, 768, 832, 1280, 2304];

/// The neutral start of a weight, or `None` for a number of the form (a unit,
/// a bound, a threshold, a specialised ending's), which every arm keeps.
fn neutral_value(name: &str, index: usize) -> Option<i32> {
    if let Some(&(_, start, _)) = COORDINATES.iter().find(|&&(field, ..)| field == name) {
        return Some(start[index]);
    }
    let rule = RULES.iter().find(|(field, _)| *field == name)?.1;
    match (name, rule) {
        ("piece_value_mg" | "piece_value_eg", _) => Some(NEUTRAL_PIECES[index]),
        // Just past the danger map's threshold, where each weight has a slope.
        ("danger_constant", _) => Some(100),
        ("danger_flank_attack_mul", _) => Some(8),
        (_, Rule::KingDanger) => Some(16),
        (_, Rule::Free | Rule::Imbalance) => Some(0),
        (_, Rule::Frozen(_) | Rule::Excluded(_)) => None,
    }
}

/// The whole arm's start: no weight holds a value of the present evaluation
/// but where the neutral rule gives the same number.
pub fn neutral_start() -> ClassicalParams {
    let mut params = ClassicalParams::DEFAULT;
    for (name, index) in flat_names() {
        if let Some(value) = neutral_value(name, index) {
            params.set(name, index, value);
        }
    }
    // The flank attacks' multiplier above is in the regrid's units.
    for &(_, div, grid) in JOINT_REGRID {
        params.set(div, 0, grid);
    }
    params
}

/// The flat indices of the field `name`, or `None` if there is no such field.
pub fn field_slots(name: &str) -> Option<std::ops::Range<usize>> {
    let &(_, len) = ClassicalParams::NAMES.iter().find(|(f, _)| *f == name)?;
    let first = ClassicalParams::offset(name);
    Some(first..first + len)
}

/// Every weight's `(name, index)`, by flat index.
pub fn flat_names() -> Vec<(&'static str, usize)> {
    ClassicalParams::NAMES
        .iter()
        .flat_map(|&(name, len)| (0..len).map(move |index| (name, index)))
        .collect()
}

/// The flat vector of `params`.
pub fn flat_values(params: &ClassicalParams) -> Vec<i32> {
    flat_names()
        .into_iter()
        .map(|(name, index)| params.get(name, index))
        .collect()
}

/// `params` with the flat vector `values`.
pub fn from_flat(values: &[i32]) -> ClassicalParams {
    let mut params = ClassicalParams::DEFAULT;
    for (flat, (name, index)) in flat_names().into_iter().enumerate() {
        params.set(name, index, values[flat]);
    }
    params
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_has_one_rule_and_the_counts_sum_to_the_list() {
        let fields: Vec<&str> = ClassicalParams::NAMES
            .iter()
            .map(|&(name, _)| name)
            .collect();
        let ruled: Vec<&str> = RULES.iter().map(|&(name, _)| name).collect();
        assert_eq!(fields, ruled, "the rules follow the fields, one each");
        for arm in [Arm::Linear, Arm::Joint, Arm::King, Arm::Whole] {
            let manifest = Manifest::new(arm, &BTreeSet::new());
            let counts = manifest.counts();
            assert_eq!(counts.iter().sum::<usize>(), ClassicalParams::FLAT_SIZE);
        }
    }

    #[test]
    fn the_joint_arm_frees_king_dangers_seventeen_and_nothing_else() {
        let linear = Manifest::new(Arm::Linear, &BTreeSet::new());
        let joint = Manifest::new(Arm::Joint, &BTreeSet::new());
        let gained: Vec<(&str, usize)> = flat_names()
            .into_iter()
            .enumerate()
            .filter(|&(flat, _)| {
                joint.status[flat] == Status::Free && linear.status[flat] != Status::Free
            })
            .map(|(_, name)| name)
            .collect();
        assert_eq!(gained.len(), 17, "{gained:?}");
        assert!(gained.contains(&("danger_constant", 0)));
        assert_eq!(linear.free().len() + 17, joint.free().len());
    }

    #[test]
    fn the_king_arm_frees_the_joint_arms_seventeen_alone() {
        let linear = Manifest::new(Arm::Linear, &BTreeSet::new());
        let joint = Manifest::new(Arm::Joint, &BTreeSet::new());
        let king = Manifest::new(Arm::King, &BTreeSet::new());
        let expected: Vec<usize> = joint
            .free()
            .into_iter()
            .filter(|flat| !linear.free().contains(flat))
            .collect();
        assert_eq!(king.free(), expected);
        assert_eq!(king.free().len(), 17);
        assert!(king.zero_sum_groups().is_empty());
    }

    /// The king danger's prior falls on exactly the king arm's coordinates.
    #[test]
    fn king_dangers_prior_takes_the_king_arms_coordinates() {
        let king = Manifest::new(Arm::King, &BTreeSet::new()).free();
        let marked: Vec<usize> = (0..ClassicalParams::FLAT_SIZE)
            .filter(|&flat| is_king_danger(flat))
            .collect();
        assert_eq!(marked, king);
    }

    #[test]
    fn a_walked_coordinate_is_frozen_with_its_reason() {
        let tempo = ClassicalParams::offset("tempo");
        let manifest = Manifest::new(Arm::Linear, &BTreeSet::from([tempo]));
        assert_eq!(manifest.status[tempo], Status::Frozen(WALKED));
    }

    /// The whole arm frees the joint arm's weights and the imbalance; every
    /// number it neither fits nor sets is one the manifest excludes.
    #[test]
    fn the_whole_arm_starts_every_weight_neutral_and_keeps_only_the_form() {
        let joint = Manifest::new(Arm::Joint, &BTreeSet::new());
        let whole = Manifest::new(Arm::Whole, &BTreeSet::new());
        assert_eq!(whole.counts(), [764, 44, 182]);
        for (flat, (name, index)) in flat_names().into_iter().enumerate() {
            assert_eq!(
                whole.status[flat] == Status::Free,
                joint.status[flat] == Status::Free || is_imbalance(flat),
                "{name}[{index}]"
            );
            assert_eq!(
                neutral_value(name, index).is_none(),
                matches!(whole.status[flat], Status::Excluded(_)),
                "{name}[{index}]"
            );
        }
        for &(name, start, [lo, hi]) in COORDINATES {
            let len = ClassicalParams::NAMES
                .iter()
                .find(|(field, _)| *field == name)
                .expect("a field")
                .1;
            assert_eq!(start.len(), len, "{name}");
            assert!(start.iter().all(|v| (lo..=hi).contains(v)), "{name}");
        }
        // The regrid leaves the start as it is.
        let start = neutral_start();
        assert_eq!(arm_seeds(Arm::Whole, &start), start);
    }

    /// The tracked manifests are the table the code writes.
    #[test]
    fn the_tracked_manifests_are_the_codes() {
        let tracked = [
            (
                Arm::Linear,
                include_str!("../../texel/port_fit_manifest_linear.tsv"),
            ),
            (
                Arm::Joint,
                include_str!("../../texel/port_fit_manifest_joint.tsv"),
            ),
            (
                Arm::King,
                include_str!("../../texel/port_fit_manifest_king.tsv"),
            ),
            (
                Arm::Whole,
                include_str!("../../texel/port_fit_manifest_whole.tsv"),
            ),
        ];
        for (arm, text) in tracked {
            let seeds = if arm == Arm::Whole {
                neutral_start()
            } else {
                arm_seeds(arm, &ClassicalParams::DEFAULT)
            };
            let table = Manifest::new(arm, &BTreeSet::new()).table(&seeds);
            assert_eq!(
                text.replace("\r\n", "\n"),
                table,
                "regenerate with --manifest tools/texel/port_fit_manifest_{}.tsv --arm {}",
                arm.name(),
                arm.name()
            );
        }
    }

    #[test]
    fn the_regrid_keeps_each_ratio() {
        let seeds = arm_seeds(Arm::Joint, &ClassicalParams::DEFAULT);
        for &(mul, div, grid) in JOINT_REGRID {
            let before = ClassicalParams::DEFAULT.get(mul, 0) * grid;
            assert_eq!(seeds.get(div, 0), grid);
            assert_eq!(
                seeds.get(mul, 0) * ClassicalParams::DEFAULT.get(div, 0),
                before
            );
        }
        assert_eq!(
            arm_seeds(Arm::Linear, &ClassicalParams::DEFAULT),
            ClassicalParams::DEFAULT
        );
    }
}
