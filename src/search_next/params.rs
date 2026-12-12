//! Every tunable number of the search, declared once.
//!
//! The search reads a parameter as `P.name()`. In a normal build `P` is a
//! `const` and each accessor returns a literal, so the optimiser folds the
//! read into the code that uses it. In a `tune` build `P` is a `static` of
//! relaxed atomics that `setoption` writes, so the same read returns the value
//! a tuner set.
//!
//! A parameter is stored as an integer. One declared with a divisor reads as
//! `f64::from(value) / divisor`: the quotient of two exactly representable
//! numbers is correctly rounded, so `3272 / 10000.0` is the same `f64` as the
//! literal `0.3272`, and the default reproduces the donor's constant bit for
//! bit.

#[cfg(feature = "tune")]
use std::sync::atomic::{AtomicI32, Ordering};

/// One parameter's storage: the value itself, or an atomic a tuner writes.
#[cfg(not(feature = "tune"))]
type Slot = i32;
#[cfg(feature = "tune")]
type Slot = AtomicI32;

#[cfg(not(feature = "tune"))]
#[inline(always)]
const fn slot(value: i32) -> Slot {
    value
}

#[cfg(feature = "tune")]
#[inline(always)]
const fn slot(value: i32) -> Slot {
    AtomicI32::new(value)
}

#[cfg(not(feature = "tune"))]
#[inline(always)]
const fn read(slot: &Slot) -> i32 {
    *slot
}

#[cfg(feature = "tune")]
#[inline(always)]
fn read(slot: &Slot) -> i32 {
    slot.load(Ordering::Relaxed)
}

/// Declares the parameters: one line gives the field, its accessor, its
/// default, the tune build's UCI option and the setter's clamp, so they
/// cannot disagree.
///
/// Syntax: `name = default [/ divisor], "UciName", min..=max;`. Without a
/// divisor the accessor returns the `i32`; with one it returns the `f64`
/// quotient. The range bounds the stored integer.
macro_rules! search_params {
    (@get $(#[$meta:meta])* $field:ident) => {
        $(#[$meta])*
        #[inline(always)]
        pub fn $field(&self) -> i32 {
            read(&self.$field)
        }
    };
    (@get $(#[$meta:meta])* $field:ident / $divisor:literal) => {
        $(#[$meta])*
        #[inline(always)]
        pub fn $field(&self) -> f64 {
            f64::from(read(&self.$field)) / $divisor
        }
    };
    (
        $(
            $(#[$meta:meta])*
            $field:ident = $default:literal $(/ $divisor:literal)?, $uci:literal, $min:literal ..= $max:literal;
        )+
    ) => {
        /// The search's tunable numbers. Read them through [`P`].
        pub struct Params {
            $( $field: Slot, )+
        }

        impl Params {
            /// The compiled-in values.
            pub const fn defaults() -> Self {
                Self { $( $field: slot($default), )+ }
            }

            $( search_params!(@get $(#[$meta])* $field $(/ $divisor)?); )+

            /// UCI `spin` declarations for every parameter, from the same
            /// literals as the defaults and clamps.
            #[cfg(feature = "tune")]
            pub fn uci_option_strings() -> Vec<String> {
                vec![$(
                    format!(
                        "option name {} type spin default {} min {} max {}",
                        $uci, $default, $min, $max
                    ),
                )+]
            }

            /// Applies `setoption name <UciName> value <v>` (the name matched
            /// without regard to case), clamped to the declared range. False
            /// when the name is no parameter, so the caller can try the
            /// engine's own options.
            #[cfg(feature = "tune")]
            pub fn set_uci_option(&self, name: &str, value: &str) -> bool {
                $(
                    if name.eq_ignore_ascii_case($uci) {
                        if let Ok(v) = value.parse::<i32>() {
                            self.$field.store(v.clamp($min, $max), Ordering::Relaxed);
                        }
                        return true;
                    }
                )+
                false
            }

            /// Every parameter's UCI name, range and stored value, for the
            /// tests that visit each one.
            #[cfg(test)]
            pub(crate) fn fields(&self) -> Vec<(&'static str, i32, i32, i32)> {
                vec![$( ($uci, $min, $max, read(&self.$field)), )+]
            }
        }
    };
}

/// The parameters the search reads: compiled-in constants.
#[cfg(not(feature = "tune"))]
pub const P: Params = Params::defaults();

/// The parameters the search reads: set at run time by `setoption`.
#[cfg(feature = "tune")]
pub static P: Params = Params::defaults();

search_params! {
    // ── The evaluation ──────────────────────────────────────────────────────
    /// Rarog's evaluation is multiplied by this over 1024 before Stockfish's
    /// own scaling, in place of the network's output.
    hce_scale = 1024, "HceScale", 1..=65536;

    // ── The transposition table ─────────────────────────────────────────────
    /// A probe that misses replaces the entry of least `depth - weight * age`.
    tt_replace_age_weight = 8, "TtReplaceAgeWeight", 1..=32;
    /// A write for another bound than exact, to the same position, of the
    /// current generation, overwrites only a result shallower than its own
    /// depth plus this margin.
    tt_write_depth_margin = 4, "TtWriteDepthMargin", 0..=16;
    /// The plies a PV node's write adds to its depth in that comparison.
    tt_write_pv_bonus = 2, "TtWritePvBonus", 0..=8;
    /// A write that keeps the entry ages a decisive non-exact entry by a ply
    /// once its depth reaches this.
    tt_aging_min_depth = 5, "TtAgingMinDepth", 0..=16;

    // ── The histories' starting values ──────────────────────────────────────
    main_history_fill = -5, "MainHistoryFill", -100..=100;
    capture_history_fill = -731, "CaptureHistoryFill", -1500..=0;
    correction_history_fill = -5, "CorrectionHistoryFill", -100..=100;
    pawn_history_fill = -1292, "PawnHistoryFill", -2600..=0;
    continuation_history_fill = -553, "ContinuationHistoryFill", -1200..=0;
    tt_move_history_fill = -40, "TtMoveHistoryFill", -200..=200;
    continuation_correction_history_fill = 5, "ContCorrHistoryFill", -100..=100;
    /// The near-root history's value at each new search.
    low_ply_history_fill = 105, "LowPlyHistoryFill", 0..=300;
    /// The share of the main history a new search keeps, in 1024ths.
    main_history_decay = 720, "MainHistoryDecay", 512..=1024;

    // ── Time management ─────────────────────────────────────────────────────
    /// The most moves ahead the clock is shared over.
    tm_mtg_cap = 50, "TmMtgCap", 10..=100;
    /// Below this many milliseconds a sudden-death clock shortens the horizon.
    tm_short_clock_ms = 1000, "TmShortClockMs", 100..=5000;
    /// The horizon a short clock gives, per millisecond left.
    tm_short_mtg_rate = 5 / 100.0, "TmShortMtgRate", 1..=20;
    /// The moves' overheads reserved beyond the horizon's own.
    tm_overhead_moves = 2, "TmOverheadMoves", 0..=10;
    /// The game's time adjustment: `mul * log10(time left) - offset`.
    tm_adjust_log_mul = 3272 / 10000.0, "TmAdjustLogMul", 1500..=6500;
    tm_adjust_offset = 4141 / 10000.0, "TmAdjustOffset", 2000..=8000;
    /// The optimum's constant: `base + log * log10(seconds)`, at most `max`.
    tm_opt_const_base = 29869 / 10000000.0, "TmOptConstBase", 15000..=60000;
    tm_opt_const_log = 33554 / 100000000.0, "TmOptConstLog", 15000..=70000;
    tm_opt_const_max = 4905 / 1000000.0, "TmOptConstMax", 2500..=10000;
    /// The maximum's constant: `base + log * log10(seconds)`, at least `min`.
    tm_max_const_base = 33744 / 10000.0, "TmMaxConstBase", 15000..=70000;
    tm_max_const_log = 30608 / 10000.0, "TmMaxConstLog", 15000..=60000;
    tm_max_const_min = 31441 / 10000.0, "TmMaxConstMin", 15000..=60000;
    /// The optimum's share of the time left:
    /// `base + (ply + offset)^exp * constant`, at most `cap` of the clock.
    tm_opt_scale_base = 12112 / 1000000.0, "TmOptScaleBase", 6000..=24000;
    tm_opt_scale_ply_offset = 322713 / 100000.0, "TmOptScalePlyOffset", 100000..=600000;
    tm_opt_scale_ply_exp = 46866 / 100000.0, "TmOptScalePlyExp", 25000..=90000;
    tm_opt_scale_time_cap = 19404 / 100000.0, "TmOptScaleTimeCap", 10000..=40000;
    /// The maximum's multiple of the optimum: `constant + ply / div`, at
    /// most `cap`.
    tm_max_scale_cap = 6873 / 1000.0, "TmMaxScaleCap", 3500..=14000;
    tm_max_scale_ply_div = 12352 / 1000.0, "TmMaxScalePlyDiv", 6000..=25000;
    /// Under `movestogo`: the optimum's share `(base + ply / div) / moves`,
    /// at most `cap` of the clock, and the maximum's multiple
    /// `base + per_move * moves`.
    tm_mtg_opt_base = 88 / 100.0, "TmMtgOptBase", 40..=150;
    tm_mtg_opt_ply_div = 1164 / 10.0, "TmMtgOptPlyDiv", 500..=2500;
    tm_mtg_opt_time_cap = 88 / 100.0, "TmMtgOptTimeCap", 40..=100;
    tm_mtg_max_base = 13 / 10.0, "TmMtgMaxBase", 5..=30;
    tm_mtg_max_per_move = 11 / 100.0, "TmMtgMaxPerMove", 0..=40;
    /// How much of a clock deficit's share the optimum gives up.
    tm_time_advantage_mul = 9 / 10.0, "TmTimeAdvantageMul", 0..=20;
    /// The share of the clock the maximum never exceeds.
    tm_max_time_share = 8097 / 10000.0, "TmMaxTimeShare", 5000..=9500;
    /// Pondering adds the optimum divided by this.
    tm_ponder_divisor = 4, "TmPonderDivisor", 2..=16;
}

#[cfg(test)]
mod tests;
