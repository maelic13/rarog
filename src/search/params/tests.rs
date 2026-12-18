use super::*;

#[test]
fn defaults_are_within_declared_ranges() {
    for (name, min, max, value) in Params::defaults().fields() {
        assert!(min < max, "{name} has min >= max");
        assert!(
            (min..=max).contains(&value),
            "{name} default {value} is outside [{min}, {max}]"
        );
    }
}

#[test]
fn uci_names_are_unique() {
    let fields = Params::defaults().fields();
    for (i, (name, ..)) in fields.iter().enumerate() {
        for (other, ..) in &fields[i + 1..] {
            assert!(
                !name.eq_ignore_ascii_case(other),
                "{name} is declared twice"
            );
        }
    }
}

/// Each scaled default reads back as exactly the literal it stands for.
#[test]
fn scaled_defaults_equal_their_literals() {
    let p = Params::defaults();
    let pairs: [(f64, f64); 44] = [
        (p.tm_short_mtg_rate(), 0.0526),
        (p.tm_adjust_log_mul(), 0.3272),
        (p.tm_adjust_offset(), 0.4141),
        (p.tm_opt_const_base(), 0.0027882),
        (p.tm_opt_const_log(), 0.00033554),
        (p.tm_opt_const_max(), 0.004905),
        (p.tm_max_const_base(), 3.4941),
        (p.tm_max_const_log(), 3.0608),
        (p.tm_max_const_min(), 3.1441),
        (p.tm_opt_scale_base(), 0.011062),
        (p.tm_opt_scale_ply_offset(), 3.15984),
        (p.tm_opt_scale_ply_exp(), 0.65843),
        (p.tm_opt_scale_time_cap(), 0.19404),
        (p.tm_max_scale_cap(), 6.443),
        (p.tm_max_scale_ply_div(), 12.352),
        (p.tm_mtg_opt_base(), 0.88),
        (p.tm_mtg_opt_ply_div(), 116.4),
        (p.tm_mtg_opt_time_cap(), 0.88),
        (p.tm_mtg_max_base(), 1.3),
        (p.tm_mtg_max_per_move(), 0.11),
        (p.tm_time_advantage_mul(), 0.912),
        (p.tm_max_time_share(), 0.8097),
        (p.tm_falling_eval_base(), 11.48),
        (p.tm_falling_eval_prev(), 2.37),
        (p.tm_falling_eval_iter(), 1.12),
        (p.tm_falling_eval_min(), 0.558),
        (p.tm_falling_eval_max(), 1.68),
        (p.tm_stable_plies_low(), 4.96),
        (p.tm_stable_plies_high(), 18.79),
        (p.tm_stable_at_low(), 0.616),
        (p.tm_stable_at_high(), 1.713),
        (p.tm_stable_min(), 0.629),
        (p.tm_stable_max(), 1.519),
        (p.tm_stable_start(), 0.85),
        (p.tm_reduction_base(), 1.468),
        (p.tm_reduction_div(), 2.276),
        (p.tm_changes_keep(), 0.491),
        (p.tm_instability_base(), 1.077),
        (p.tm_instability_per_change(), 2.207),
        (p.tm_effort_at_low(), 0.969),
        (p.tm_effort_at_high(), 0.701),
        (p.tm_effort_min(), 0.693),
        (p.tm_effort_max(), 0.847),
        (p.tm_increase_depth_share(), 0.479),
    ];
    assert_eq!(
        f64::from(p.tm_effort_low()).to_bits(),
        75800.0_f64.to_bits()
    );
    assert_eq!(
        f64::from(p.tm_effort_high()).to_bits(),
        104_510.0_f64.to_bits()
    );
    for (i, (read, literal)) in pairs.into_iter().enumerate() {
        assert_eq!(
            read.to_bits(),
            literal.to_bits(),
            "pair {i}: {read} != {literal}"
        );
    }
}

#[test]
fn the_global_reads_the_defaults() {
    let defaults = Params::defaults().fields();
    let global = P.fields();
    // A tune build's tests may run beside one that sets a value; none here does.
    assert_eq!(defaults, global);
}

#[cfg(feature = "tune")]
#[test]
fn setoption_sets_and_clamps_a_local_copy() {
    let p = Params::defaults();
    assert!(p.set_uci_option("ttreplaceageweight", "12"));
    assert_eq!(p.tt_replace_age_weight(), 12);
    assert!(p.set_uci_option("TtReplaceAgeWeight", "1000"));
    assert_eq!(p.tt_replace_age_weight(), 32);
    assert!(p.set_uci_option("TtReplaceAgeWeight", "nonsense"));
    assert_eq!(p.tt_replace_age_weight(), 32);
    assert!(p.set_uci_option("TmAdjustLogMul", "4000"));
    assert_eq!(p.tm_adjust_log_mul().to_bits(), 0.4_f64.to_bits());
    assert!(!p.set_uci_option("Hash", "16"));
    assert_eq!(
        Params::uci_option_strings().len(),
        Params::defaults().fields().len()
    );
}
