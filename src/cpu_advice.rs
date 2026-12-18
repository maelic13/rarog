//! Startup advice about which released build this CPU should run.
//!
//! It speaks up in two cases: the CPU could run a faster build than this one,
//! or it runs the `pext` build but executes `pdep`/`pext` in slow microcode
//! (AMD Excavator, family 15h, and Zen to Zen 2, family 17h), where `avx2` is
//! faster.
//!
//! A runtime check for a feature the build itself requires always folds to
//! `true`, so a build checks only the features above its own level. Whether
//! PEXT is slow is read from `CPUID`, by vendor and family, which cannot be
//! folded away. The tiers are `cpu_tier`'s, shared with `xtask`.
//!
//! It prints and continues: it never refuses to run and never changes the
//! search.

use crate::cpu_tier::{self, Tier};

/// Which tier this binary is, decided entirely at compile time.
///
/// `rarog_pext` is checked first because the PEXT build also enables every
/// `avx2` feature; asking about `target_feature` first would misreport it.
/// Off x86-64 the answer is unused: there is no ladder to advise on.
const fn built_tier() -> Tier {
    if cfg!(all(rarog_pext, target_arch = "x86_64")) {
        Tier::Pext
    } else if cfg!(target_feature = "avx2") {
        Tier::Avx2
    } else if cfg!(all(target_feature = "sse4.2", target_feature = "popcnt")) {
        Tier::Sse42
    } else {
        Tier::Base
    }
}

/// Compile-time guard: `built_tier` must agree with what the compiler enabled.
/// Testing `target_feature = "avx2"` before `rarog_pext`, for one, would make
/// every PEXT build report itself as `avx2`.
///
/// A `const` item, so that a mismatch fails the build, and not a `const` block
/// in a `match` arm, which is evaluated even in the arms not selected.
const _: () = {
    let agrees = match built_tier() {
        Tier::Pext => cfg!(all(rarog_pext, target_arch = "x86_64")),
        Tier::Avx2 => cfg!(target_feature = "avx2") && !cfg!(rarog_pext),
        Tier::Sse42 => {
            cfg!(all(target_feature = "sse4.2", target_feature = "popcnt"))
                && !cfg!(target_feature = "avx2")
        }
        Tier::Base => !cfg!(target_feature = "sse4.2") || !cfg!(target_feature = "popcnt"),
    };
    assert!(
        agrees,
        "built_tier() disagrees with the active target features"
    );
};

/// The advisory line, or `None` when this build is already the right one.
fn advice_for(built: Tier, recommended: Tier, slow_pext: bool) -> Option<String> {
    if built == recommended {
        return None;
    }
    let line = match (built, recommended) {
        // The damaging case: the build that looks fastest is the slowest here.
        (Tier::Pext, _) if slow_pext => format!(
            "CPU advisory: this CPU implements PEXT in microcode, which makes the \
             `pext` build the slowest one for it. Use the `{}` build instead.",
            recommended.name()
        ),
        // Leaving measured speed unclaimed. No figure here on purpose: the
        // gap between builds depends on the CPU, so the advisory names the
        // faster build and the README explains the choice without numbers.
        _ => format!(
            "CPU advisory: this CPU supports the `{}` build, which is faster than \
             the `{}` build you are running.",
            recommended.name(),
            built.name()
        ),
    };
    Some(line)
}

/// One line of advice when this CPU would be better served by another build.
///
/// `None` off x86-64: the ARM64 builds have no tier ladder.
pub fn startup_advice() -> Option<String> {
    let level = cpu_tier::host_level()?;
    let slow_pext = cpu_tier::host_has_slow_pext();
    advice_for(
        built_tier(),
        cpu_tier::best_tier(level, slow_pext),
        slow_pext,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correctly_chosen_build_says_nothing() {
        for tier in Tier::ALL {
            assert_eq!(advice_for(tier, tier, false), None);
            assert_eq!(advice_for(tier, tier, true), None);
        }
    }

    #[test]
    fn the_microcoded_pext_case_names_pext_as_the_problem() {
        let line = advice_for(Tier::Pext, Tier::Avx2, true).expect("advice expected");
        assert!(line.contains("microcode"), "{line}");
        assert!(line.contains("`avx2`"), "{line}");
    }

    #[test]
    fn an_under_tiered_build_names_the_faster_one() {
        let line = advice_for(Tier::Base, Tier::Pext, false).expect("advice expected");
        assert!(line.contains("`pext`"), "{line}");
        assert!(line.contains("`base`"), "{line}");
        // Not the microcode wording: this user's problem is the opposite one.
        assert!(!line.contains("microcode"), "{line}");

        let line = advice_for(Tier::Base, Tier::Sse42, false).expect("advice expected");
        assert!(line.contains("`sse42`"), "{line}");
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn startup_advice_is_silent_or_actionable_but_never_empty() {
        if let Some(line) = startup_advice() {
            assert!(line.starts_with("CPU advisory: "), "{line}");
            assert!(line.contains("build"), "{line}");
        }
    }
}
