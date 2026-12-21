//! The evaluation's tune options: one UCI spin for each weight a tune by
//! games may move, in the `tune` build only. A name is `Ev` and the weight's
//! name in capitals without underscores, with the index where the weight has
//! more than one entry; the range is half to twice the default.

use super::ClassicalParams;

/// The weights the tune moves, each with the indices it moves.
const COORDINATES: &[(&str, &[usize])] = &[
    ("king_attack_weight", &[0, 1, 2, 3]),
    ("safe_check", &[0, 1, 2, 3]),
    ("danger_weak_ring", &[0]),
    ("danger_unsafe_checks", &[0]),
    ("danger_blockers", &[0]),
    ("danger_king_attacks", &[0]),
    ("danger_no_queen", &[0]),
    ("danger_knight_defender", &[0]),
    ("danger_constant", &[0]),
    ("danger_threshold", &[0]),
    ("danger_map_mg_div", &[0]),
    ("danger_map_eg_div", &[0]),
    ("complexity", &[0, 1, 2, 3, 4, 5, 6, 7]),
    ("initiative_mg_offset", &[0]),
    ("opposite_bishops_scale", &[0]),
    ("scale_base", &[0]),
    ("pawnless_scale", &[1]),
    ("tempo", &[0]),
    ("lazy_threshold", &[0]),
    ("space_threshold", &[0]),
    ("midgame_limit", &[0]),
    ("endgame_limit", &[0]),
    ("pawn_connected_support", &[0]),
    ("passed_weight_offset", &[0]),
    ("passed_their_king_mul", &[0]),
    // The pawn is the unit.
    ("piece_value_mg", &[1, 2, 3, 4]),
    ("piece_value_eg", &[1, 2, 3, 4]),
    // The material and piece-square scale, 0, is the common scale and stays;
    // so does the initiative's, 12, which its terms already move.
    ("family_scale", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
    ("endgame_half_scale", &[0]),
];

/// One option: its name, the weight it sets, and its range.
pub struct EvalOption {
    pub name: String,
    pub field: &'static str,
    pub index: usize,
    pub default: i32,
    pub min: i32,
    pub max: i32,
}

/// `Ev` and the field's name in capitals without underscores.
fn option_name(field: &str, index: usize, len: usize) -> String {
    let mut name = String::from("Ev");
    for word in field.split('_') {
        let mut letters = word.chars();
        if let Some(first) = letters.next() {
            name.push(first.to_ascii_uppercase());
            name.extend(letters);
        }
    }
    if len > 1 {
        name.push_str(&index.to_string());
    }
    name
}

/// Every option, its default the compiled-in weight.
pub fn options() -> Vec<EvalOption> {
    let defaults = ClassicalParams::DEFAULT;
    COORDINATES
        .iter()
        .flat_map(|&(field, indices)| {
            let len = ClassicalParams::NAMES
                .iter()
                .find(|&&(name, _)| name == field)
                .expect("a weight")
                .1;
            let defaults = &defaults;
            indices.iter().map(move |&index| {
                let default = defaults.get(field, index);
                EvalOption {
                    name: option_name(field, index, len),
                    field,
                    index,
                    default,
                    min: default / 2,
                    max: default * 2,
                }
            })
        })
        .collect()
}

/// The `option` lines of the evaluation's tune options.
pub fn uci_option_strings() -> Vec<String> {
    options()
        .iter()
        .map(|o| {
            format!(
                "option name {} type spin default {} min {} max {}",
                o.name, o.default, o.min, o.max
            )
        })
        .collect()
}

/// What `setoption` did to the weights.
pub enum Setting {
    /// No evaluation option has that name.
    NotOurs,
    /// The value, clamped to the range, is set.
    Set,
    /// Nothing changed, for the reason given.
    Refused(String),
}

/// Applies `setoption name <name> value <value>` to `params`, the name
/// matched without regard to case and the value clamped to the range. A
/// value that would put the middlegame's material limit at or below the
/// endgame's is refused: the phase divides by their difference.
pub fn set(params: &mut ClassicalParams, name: &str, value: &str) -> Setting {
    let Some(option) = options()
        .into_iter()
        .find(|o| o.name.eq_ignore_ascii_case(name))
    else {
        return Setting::NotOurs;
    };
    let Ok(value) = value.trim().parse::<i32>() else {
        return Setting::Refused(format!("Invalid {} value.", option.name));
    };
    let mut changed = params.clone();
    changed.set(
        option.field,
        option.index,
        value.clamp(option.min, option.max),
    );
    if changed.midgame_limit[0] <= changed.endgame_limit[0] {
        return Setting::Refused(format!(
            "{} refused: the middlegame's material limit must stay above the endgame's.",
            option.name
        ));
    }
    *params = changed;
    Setting::Set
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::eval::classical::ClassicalEvaluator;

    const FIXTURE: &str = include_str!("../../../tests/data/eval-parity-v1.tsv");

    #[test]
    fn the_names_and_ranges_are_the_cards() {
        let options = options();
        assert_eq!(options.len(), 58);
        let names: Vec<&str> = options.iter().map(|o| o.name.as_str()).collect();
        for name in [
            "EvTempo",
            "EvLazyThreshold",
            "EvFamilyScale8",
            "EvComplexity0",
            "EvPawnlessScale1",
            "EvPieceValueMg4",
            "EvEndgameHalfScale",
        ] {
            assert!(names.contains(&name), "{name}");
        }
        for o in &options {
            assert!(o.default >= 8, "{}: seed {}", o.name, o.default);
            assert_eq!((o.min, o.max), (o.default / 2, o.default * 2), "{}", o.name);
        }
    }

    /// Each option, set to a bound, moves the value of some fixture
    /// position, and set back to its default returns every value: the
    /// option reaches its weight, and the evaluator's tables are rebuilt.
    #[test]
    fn each_option_moves_the_evaluation_and_returns() {
        let boards: Vec<Board> = FIXTURE
            .lines()
            .map(|line| line.trim_end_matches('\r'))
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| Board::from_fen(line.split('\t').next().expect("a FEN")).expect("a FEN"))
            .collect();
        let mut evaluator = ClassicalEvaluator::with_params(ClassicalParams::DEFAULT);
        let values = |evaluator: &mut ClassicalEvaluator| -> Vec<i32> {
            boards.iter().map(|b| evaluator.value(b).value).collect()
        };
        let base = values(&mut evaluator);
        let mut dead = Vec::new();
        for o in options() {
            let mut moved = false;
            for bound in [o.max, o.min] {
                let mut params = evaluator.params().clone();
                assert!(matches!(
                    set(&mut params, &o.name, &bound.to_string()),
                    Setting::Set
                ));
                evaluator.set_params(params);
                moved |= values(&mut evaluator) != base;
            }
            if !moved {
                dead.push(o.name.clone());
            }
            let mut params = evaluator.params().clone();
            assert!(matches!(
                set(&mut params, &o.name, &o.default.to_string()),
                Setting::Set
            ));
            evaluator.set_params(params);
            assert_eq!(values(&mut evaluator), base, "{} set back", o.name);
        }
        assert!(dead.is_empty(), "options that move no value: {dead:?}");
    }

    #[test]
    fn the_phase_limits_cannot_cross() {
        let mut params = ClassicalParams::DEFAULT;
        assert!(matches!(
            set(&mut params, "EvEndgameLimit", "7830"),
            Setting::Set
        ));
        assert!(matches!(
            set(&mut params, "EvMidgameLimit", "7629"),
            Setting::Refused(_)
        ));
        assert_eq!(params.midgame_limit[0], 15_258);
        assert!(matches!(set(&mut params, "evtempo", "1000"), Setting::Set));
        assert_eq!(params.tempo[0], 56);
        assert!(matches!(
            set(&mut params, "EvNothing", "1"),
            Setting::NotOurs
        ));
    }
}
