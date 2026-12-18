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
//! literal `0.3272`.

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
    /// The evaluator's value is multiplied by this over 1024 before it is
    /// scaled by the material and the fifty-move counter.
    hce_scale = 1024, "HceScale", 1..=65536;
    // ── The evaluation's scaling ──────────────────────────────────────────────
    /// A pawn's weight in the material the evaluation grows with.
    eval_material_pawn = 521, "EvalMaterialPawn", 260..=1042;
    /// The evaluation grows by `material / this` of itself.
    eval_material_div = 92840, "EvalMaterialDiv", 45324..=181298;
    /// The evaluation shrinks by `rule50 / this` of itself.
    eval_rule50_div = 189, "EvalRule50Div", 94..=378;

    // ── Correction history ────────────────────────────────────────────────────
    /// The pawn structure's correction, in the correction value.
    corr_pawn_weight = 13866, "CorrPawnWeight", 7060..=28240;
    corr_minor_weight = 9318, "CorrMinorWeight", 4825..=19300;
    corr_non_pawn_weight = 13144, "CorrNonPawnWeight", 6200..=24802;
    /// The continuation corrections two, four and six plies back.
    corr_cont2_weight = 8461, "CorrCont2Weight", 4167..=16670;
    corr_cont4_weight = 9031, "CorrCont4Weight", 4168..=16674;
    corr_cont6_weight = 6893, "CorrCont6Weight", 3118..=12474;
    /// The continuation term when the previous move was none or null.
    corr_cont_none = 76511, "CorrContNone", 38255..=153022;
    /// The correction value over this is added to the static evaluation.
    corr_eval_div = 131072, "CorrEvalDiv", 65536..=262144;
    /// Each table's share of a correction update, in 128ths.
    corr_update_minor = 145, "CorrUpdateMinor", 72..=288;
    corr_update_non_pawn = 187, "CorrUpdateNonPawn", 89..=358;
    corr_update_cont2 = 128, "CorrUpdateCont2", 62..=248;
    corr_update_cont4 = 72, "CorrUpdateCont4", 35..=140;
    corr_update_cont6 = 33, "CorrUpdateCont6", 16..=64;
    /// A node's correction update: the error times depth times this over 128, with or without a best move.
    corr_update_best_move = 13, "CorrUpdateBestMove", 6..=24;
    corr_update_no_best_move = 20, "CorrUpdateNoBestMove", 9..=38;
    /// The node's update's scale, in 1024ths.
    corr_update_scale = 1057, "CorrUpdateScale", 528..=2114;

    // ── Late-move reductions ──────────────────────────────────────────────────
    /// The reduction table: `scale / 128 * ln(i)`.
    lmr_table_scale = 3010, "LmrTableScale", 1436..=5744;
    /// Not improving adds this over 512 of the table's product.
    lmr_not_improving = 189, "LmrNotImproving", 96..=386;
    lmr_base = 992, "LmrBase", 480..=1922;
    lmr_pv_node = 513, "LmrPvNode", 266..=1064;
    lmr_tt_pv = 939, "LmrTtPv", 479..=1916;
    /// A ttPv node's later reduction cut: base, PV node, TT value above alpha, deep TT entry (more at cut nodes).
    lmr_tt_pv_base = 3580, "LmrTtPvBase", 1594..=6376;
    lmr_tt_pv_pv_node = 999, "LmrTtPvPvNode", 493..=1972;
    lmr_tt_pv_above_alpha = 834, "LmrTtPvAboveAlpha", 444..=1778;
    lmr_tt_pv_deep_tt = 847, "LmrTtPvDeepTt", 417..=1668;
    lmr_tt_pv_deep_tt_cut = 970, "LmrTtPvDeepTtCut", 466..=1866;
    lmr_offset = 640, "LmrOffset", 348..=1392;
    lmr_move_count = 72, "LmrMoveCount", 35..=140;
    lmr_corr_div = 25928, "LmrCorrDiv", 12811..=51244;
    lmr_cut_node = 3904, "LmrCutNode", 2133..=8534;
    lmr_cut_node_no_tt_move = 1028, "LmrCutNodeNoTtMove", 515..=2062;
    lmr_tt_capture = 1003, "LmrTtCapture", 528..=2114;
    /// The child's fail highs: more than one, more than two, at an all node.
    lmr_cutoff_cnt = 256, "LmrCutoffCnt", 128..=514;
    lmr_cutoff_cnt_many = 1065, "LmrCutoffCntMany", 530..=2122;
    lmr_cutoff_cnt_all_node = 1164, "LmrCutoffCntAllNode", 577..=2308;
    lmr_tt_move = 1952, "LmrTtMove", 954..=3818;
    /// A capture's history score: its victim's value and its capture history, over 128.
    stat_score_capture_value = 993, "StatScoreCaptureValue", 486..=1946;
    stat_score_capture_hist = 121, "StatScoreCaptureHist", 62..=248;
    /// A quiet's history score, over 1024.
    stat_score_main = 2236, "StatScoreMain", 1118..=4472;
    stat_score_cont0 = 1100, "StatScoreCont0", 580..=2320;
    stat_score_cont1 = 1013, "StatScoreCont1", 541..=2164;
    /// The history score's share of the reduction, over 4096.
    lmr_stat_score = 438, "LmrStatScore", 214..=858;
    /// A quiet's reduction grows with `alpha - eval`, clamped.
    lmr_alpha_eval_mul = 3, "LmrAlphaEvalMul", 1..=6;
    lmr_alpha_eval_min = -66, "LmrAlphaEvalMin", -128..=-32;
    lmr_alpha_eval_max = 95, "LmrAlphaEvalMax", 48..=192;
    /// An all node scales its reduction up by `mul / (depth_mul * depth + base)`.
    lmr_all_node_mul = 268, "LmrAllNodeMul", 134..=536;
    lmr_all_node_depth_mul = 256, "LmrAllNodeDepthMul", 128..=512;
    lmr_all_node_base = 286, "LmrAllNodeBase", 143..=572;
    /// After a reduced search fails high: search deeper above this margin, shallower below the other.
    lmr_deeper_margin = 57, "LmrDeeperMargin", 29..=116;
    lmr_shallower_margin = 8, "LmrShallowerMargin", 4..=16;
    lmr_cont_bonus = 1260, "LmrContBonus", 652..=2610;
    /// The divisor of a quiet's history in its reduced depth: `base + mul * (d - a) * (d - b)`, depth capped.
    lmr_hist_div_base = 2882, "LmrHistDivBase", 1494..=5978;
    lmr_hist_div_mul = 6, "LmrHistDivMul", 3..=12;
    lmr_hist_div_depth_cap = 16, "LmrHistDivDepthCap", 8..=32;
    lmr_hist_div_a = 9, "LmrHistDivA", 4..=18;
    lmr_hist_div_b = 8, "LmrHistDivB", 4..=16;
    /// The most plies a negative reduction may extend, near the root.
    lmr_max_extension = 2, "LmrMaxExtension", 1..=4;
    /// Without LMR: the reduction without a TT move, and the thresholds that cut one or two plies.
    full_no_tt_move = 1256, "FullNoTtMove", 622..=2488;
    full_reduce_one = 5463, "FullReduceOne", 2557..=10228;
    full_reduce_two = 5694, "FullReduceTwo", 2654..=10618;

    // ── Node-level pruning ────────────────────────────────────────────────────
    /// A child of a move reduced this much whose opponent did not worsen is searched a ply deeper.
    hindsight_extend_reduction = 3, "HindsightExtendReduction", 1..=6;
    hindsight_cut_reduction = 2, "HindsightCutReduction", 1..=4;
    /// Both plies' static evaluations summing above this cut a reduced node's depth.
    hindsight_eval_sum = 179, "HindsightEvalSum", 83..=332;
    /// Above this depth a TT bound cuts at any non-PV node, not only the expected kind.
    tt_cutoff_any_node_depth = 4, "TtCutoffAnyNodeDepth", 2..=8;
    tt_penalize_min_depth = 5, "TtPenalizeMinDepth", 2..=10;
    tt_cutoff_prev_move_count = 5, "TtCutoffPrevMoveCount", 2..=10;
    tt_cutoff_quiet_bonus = 150, "TtCutoffQuietBonus", 71..=284;
    tt_cutoff_prev_malus = -2313, "TtCutoffPrevMalus", -4480..=-1120;
    tt_cutoff_max_rule50 = 96, "TtCutoffMaxRule50", 48..=192;
    tt_cutoff_verify_depth = 7, "TtCutoffVerifyDepth", 3..=14;
    /// The static evaluation's change since the previous ply, clamped and offset, feeds quiet ordering.
    eval_diff_min = -178, "EvalDiffMin", -382..=-95;
    eval_diff_max = 177, "EvalDiffMax", 88..=354;
    eval_diff_offset = 51, "EvalDiffOffset", 30..=120;
    eval_diff_main = 10, "EvalDiffMain", 5..=20;
    eval_diff_pawn = 14, "EvalDiffPawn", 7..=28;
    razor_margin = 346, "RazorMargin", 169..=678;
    /// Child-node futility: the margin per depth and its parts.
    fut_mult_base = 47, "FutMultBase", 22..=90;
    fut_mult_depth = 4, "FutMultDepth", 2..=8;
    fut_mult_max = 90, "FutMultMax", 43..=174;
    fut_mult_no_tt_hit = 20, "FutMultNoTtHit", 10..=40;
    fut_improving = 2438, "FutImproving", 1395..=5580;
    fut_opp_worsening = 312, "FutOppWorsening", 158..=632;
    fut_corr_div = 180408, "FutCorrDiv", 93630..=374520;
    /// The value returned: beta and eval blended, over 1024.
    fut_return_beta = 702, "FutReturnBeta", 351..=1404;
    fut_return_eval = 322, "FutReturnEval", 161..=644;
    /// Null move: the static evaluation's margin over beta.
    nmp_fail_high_bonus = 51, "NmpFailHighBonus", 25..=100;
    nmp_depth_mul = 14, "NmpDepthMul", 7..=28;
    nmp_improving = 46, "NmpImproving", 23..=92;
    nmp_base = 383, "NmpBase", 184..=736;
    nmp_min_beta = -2028, "NmpMinBeta", -4056..=-1014;
    /// The null move's reduction: base, depth divisor and the evaluation's excess over beta's divisor.
    nmp_r_base = 7, "NmpRBase", 3..=14;
    nmp_r_depth_div = 3, "NmpRDepthDiv", 1..=6;
    nmp_r_eval_div = 278, "NmpREvalDiv", 130..=522;
    nmp_verify_depth = 16, "NmpVerifyDepth", 8..=32;
    nmp_near_miss = 58, "NmpNearMiss", 28..=114;
    iir_min_depth = 6, "IirMinDepth", 3..=12;
    probcut_margin = 233, "ProbcutMargin", 121..=484;
    probcut_improving = 68, "ProbcutImproving", 33..=132;
    probcut_min_depth = 3, "ProbcutMinDepth", 1..=6;
    probcut_depth_improving = 5, "ProbcutDepthImproving", 2..=10;
    probcut_depth = 3, "ProbcutDepth", 1..=6;
    small_probcut_margin = 408, "SmallProbcutMargin", 202..=808;
    small_probcut_depth = 4, "SmallProbcutDepth", 2..=8;

    // ── Move-level pruning ────────────────────────────────────────────────────
    /// Quiets are skipped after `(base + depth^2) / (divisor - improving)` moves.
    mcp_base = 3, "McpBase", 1..=6;
    mcp_divisor = 2, "McpDivisor", 1..=4;
    cap_fut_max_lmr_depth = 8, "CapFutMaxLmrDepth", 4..=16;
    cap_fut_base = 222, "CapFutBase", 117..=468;
    cap_fut_lmr_depth = 247, "CapFutLmrDepth", 119..=476;
    cap_fut_hist = 118, "CapFutHist", 58..=234;
    cap_see_depth = 171, "CapSeeDepth", 86..=346;
    cap_see_hist = 32, "CapSeeHist", 16..=66;
    /// A quiet's pruning history, over 1024.
    quiet_hist_cont0 = 963, "QuietHistCont0", 480..=1922;
    quiet_hist_cont1 = 1002, "QuietHistCont1", 461..=1846;
    quiet_hist_pawn = 969, "QuietHistPawn", 506..=2024;
    quiet_cont_prune = -4250, "QuietContPrune", -8692..=-2173;
    /// The main history's share, over 32.
    quiet_hist_main = 67, "QuietHistMain", 34..=138;
    quiet_fut_base = 149, "QuietFutBase", 76..=304;
    quiet_fut_lmr_depth = 118, "QuietFutLmrDepth", 56..=224;
    quiet_fut_above_alpha = 82, "QuietFutAboveAlpha", 43..=172;
    quiet_fut_max_lmr_depth = 12, "QuietFutMaxLmrDepth", 6..=24;
    quiet_see = 25, "QuietSee", 12..=50;

    // ── Singular extensions ───────────────────────────────────────────────────
    se_min_depth = 6, "SeMinDepth", 3..=12;
    se_tt_depth_margin = 3, "SeTtDepthMargin", 1..=6;
    /// The singular beta's margin per depth, over 1024, and more at a ttPv non-PV node.
    se_beta_depth = 880, "SeBetaDepth", 473..=1894;
    se_beta_tt_pv = 1006, "SeBetaTtPv", 485..=1940;
    se_corr_div = 207230, "SeCorrDiv", 100723..=402894;
    /// The double extension's margin and its parts.
    se_double_base = -2, "SeDoubleBase", -4..=-1;
    se_double_pv = 188, "SeDoublePv", 95..=382;
    se_double_quiet_tt = 156, "SeDoubleQuietTt", 80..=322;
    se_double_tt_move_hist = 374, "SeDoubleTtMoveHist", 191..=766;
    se_double_deep = 35, "SeDoubleDeep", 18..=74;
    /// The triple extension's margin and its parts.
    se_triple_base = 71, "SeTripleBase", 35..=140;
    se_triple_pv = 260, "SeTriplePv", 133..=534;
    se_triple_quiet_tt = 201, "SeTripleQuietTt", 99..=396;
    se_triple_tt_pv = 83, "SeTripleTtPv", 39..=158;
    se_triple_deep = 42, "SeTripleDeep", 21..=84;
    multicut_tt_move_hist = -393, "MulticutTtMoveHist", -792..=-198;
    multicut_tt_move_hist_depth = 110, "MulticutTtMoveHistDepth", 51..=204;
    multicut_corr = 711, "MulticutCorr", 352..=1408;
    multicut_corr_scale = 1098, "MulticutCorrScale", 549..=2196;
    se_negative_extension = -3, "SeNegativeExtension", -6..=-1;

    // ── After the move loop ───────────────────────────────────────────────────
    /// A raised alpha cuts the depth of the remaining moves between these depths.
    alpha_raise_min_depth = 3, "AlphaRaiseMinDepth", 1..=6;
    alpha_raise_max_depth = 12, "AlphaRaiseMaxDepth", 6..=24;
    alpha_raise_reduction = 3, "AlphaRaiseReduction", 1..=6;
    no_move_depth_bonus = 6, "NoMoveDepthBonus", 3..=12;
    tt_move_hist_bonus = 927, "TtMoveHistBonus", 474..=1896;
    tt_move_hist_malus = -806, "TtMoveHistMalus", -1572..=-393;
    /// The bonus scale of a prior quiet that caused the fail low, and its parts.
    fl_base = -233, "FlBase", -470..=-117;
    fl_stat_div = 112, "FlStatDiv", 54..=218;
    fl_depth = 60, "FlDepth", 29..=118;
    fl_depth_max = 433, "FlDepthMax", 215..=862;
    fl_late_move = 201, "FlLateMove", 100..=400;
    fl_late_move_count = 8, "FlLateMoveCount", 4..=16;
    fl_eval_below = 158, "FlEvalBelow", 76..=304;
    fl_eval_margin = 110, "FlEvalMargin", 55..=222;
    fl_parent_eval_below = 155, "FlParentEvalBelow", 76..=306;
    fl_parent_eval_margin = 61, "FlParentEvalMargin", 32..=128;
    fl_bonus_depth = 146, "FlBonusDepth", 74..=296;
    fl_bonus_offset = 85, "FlBonusOffset", 41..=166;
    fl_bonus_max = 1217, "FlBonusMax", 608..=2434;
    /// The scaled bonus's shares: continuation (over 16384), main (over 32768), pawn (over 8192).
    fl_cont = 284, "FlCont", 143..=572;
    fl_main = 212, "FlMain", 106..=424;
    fl_pawn = 331, "FlPawn", 164..=658;
    fl_capture_bonus = 837, "FlCaptureBonus", 423..=1694;

    // ── Quiescence ────────────────────────────────────────────────────────────
    /// A stand-pat cut returns the value and beta blended, over 1024.
    qs_stand_pat_value = 478, "QsStandPatValue", 239..=956;
    qs_stand_pat_beta = 546, "QsStandPatBeta", 273..=1092;
    qs_futility_margin = 298, "QsFutilityMargin", 158..=632;
    qs_move_count = 2, "QsMoveCount", 1..=4;
    qs_see = -73, "QsSee", -148..=-37;
    qs_fail_high_value = 482, "QsFailHighValue", 241..=964;
    qs_fail_high_beta = 542, "QsFailHighBeta", 271..=1084;

    // ── History updates ───────────────────────────────────────────────────────
    /// The best move's bonus: `min(depth_mul * depth - offset, max)`, more for the TT move and by the previous ply's history score.
    stats_bonus_depth = 130, "StatsBonusDepth", 66..=266;
    stats_bonus_offset = 81, "StatsBonusOffset", 42..=170;
    stats_bonus_max = 1307, "StatsBonusMax", 689..=2758;
    stats_bonus_tt_move = 385, "StatsBonusTtMove", 189..=756;
    stats_bonus_prev_stat = 37, "StatsBonusPrevStat", 19..=76;
    stats_malus_depth = 993, "StatsMalusDepth", 484..=1936;
    stats_malus_offset = 235, "StatsMalusOffset", 117..=470;
    stats_malus_max = 2409, "StatsMalusMax", 1122..=4488;
    /// The bonus grows by the moves searched over this.
    stats_bonus_count_div = 256, "StatsBonusCountDiv", 128..=512;
    /// The shares, over 1024, of the quiet bonus, the quiet malus and its decay per move, the capture bonus, the previous ply's malus and the capture malus.
    stats_quiet_bonus = 903, "StatsQuietBonus", 451..=1806;
    stats_quiet_malus = 1168, "StatsQuietMalus", 584..=2336;
    stats_quiet_malus_decay = 1050, "StatsQuietMalusDecay", 461..=1844;
    stats_capture_bonus = 1431, "StatsCaptureBonus", 711..=2846;
    stats_prev_malus = 791, "StatsPrevMalus", 352..=1408;
    stats_capture_malus = 1388, "StatsCaptureMalus", 690..=2760;
    /// The continuation update's weights one, two, three, four and six plies back.
    cont_weight1 = 483, "ContWeight1", 255..=1022;
    cont_weight2 = 360, "ContWeight2", 172..=690;
    cont_weight3 = 154, "ContWeight3", 75..=302;
    cont_weight4 = 265, "ContWeight4", 128..=514;
    cont_weight6 = 208, "ContWeight6", 101..=406;
    /// The update's multiplier by the number of positive entries met so far.
    cmhc0 = 95, "Cmhc0", 47..=190;
    cmhc1 = 103, "Cmhc1", 49..=196;
    cmhc2 = 114, "Cmhc2", 56..=226;
    cmhc3 = 115, "Cmhc3", 54..=216;
    cmhc4 = 117, "Cmhc4", 61..=246;
    cmhc5 = 124, "Cmhc5", 59..=238;
    cont_near_bonus = 74, "ContNearBonus", 36..=146;
    /// A quiet update's shares, over 1024: near-root, continuation, pawn (bonus and malus).
    quiet_low_ply = 696, "QuietLowPly", 367..=1468;
    quiet_cont = 800, "QuietCont", 397..=1590;
    quiet_pawn_bonus = 1042, "QuietPawnBonus", 528..=2112;
    quiet_pawn_malus = 459, "QuietPawnMalus", 211..=846;

    // ── The move picker ───────────────────────────────────────────────────────
    mp_capture_mvv = 7, "MpCaptureMvv", 3..=14;
    mp_main_hist = 2, "MpMainHist", 1..=4;
    mp_pawn_hist = 2, "MpPawnHist", 1..=4;
    mp_threat = 21, "MpThreat", 10..=40;
    mp_low_ply = 8, "MpLowPly", 4..=16;
    mp_check_see = -75, "MpCheckSee", -150..=-37;
    mp_check_bonus = 16775, "MpCheckBonus", 8192..=32768;
    mp_good_capture_see_div = 18, "MpGoodCaptureSeeDiv", 9..=36;
    mp_quiet_sort_limit = -3327, "MpQuietSortLimit", -7120..=-1780;
    mp_good_quiet_threshold = -14690, "MpGoodQuietThreshold", -28000..=-7000;

    // ── The root ──────────────────────────────────────────────────────────────
    /// The aspiration window's half-width: base plus the mean squared score over the divisor; it grows by this over 128.
    asp_delta = 5, "AspDelta", 2..=10;
    asp_delta_mss_div = 11149, "AspDeltaMssDiv", 5586..=22344;
    asp_growth = 49, "AspGrowth", 24..=98;
    /// The root averages' weights, over 32.
    avg_min_weight = 12, "AvgMinWeight", 6..=24;
    avg_max_weight = 24, "AvgMaxWeight", 12..=48;
    avg_mss_max_weight = 16, "AvgMssMaxWeight", 8..=32;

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
    main_history_decay = 712, "MainHistoryDecay", 512..=1024;

    // ── Time management ─────────────────────────────────────────────────────
    /// The most moves ahead the clock is shared over.
    tm_mtg_cap = 49, "TmMtgCap", 10..=100;
    /// Below this many milliseconds a sudden-death clock shortens the horizon.
    tm_short_clock_ms = 1000, "TmShortClockMs", 100..=5000;
    /// The horizon a short clock gives, per millisecond left.
    tm_short_mtg_rate = 526 / 10000.0, "TmShortMtgRate", 250..=1000;
    /// The moves' overheads reserved beyond the horizon's own.
    tm_overhead_moves = 2, "TmOverheadMoves", 0..=10;
    /// The game's time adjustment: `mul * log10(time left) - offset`.
    tm_adjust_log_mul = 3272 / 10000.0, "TmAdjustLogMul", 1500..=6500;
    tm_adjust_offset = 4141 / 10000.0, "TmAdjustOffset", 2000..=8000;
    /// The optimum's constant: `base + log * log10(seconds)`, at most `max`.
    tm_opt_const_base = 27882 / 10000000.0, "TmOptConstBase", 15000..=60000;
    tm_opt_const_log = 33554 / 100000000.0, "TmOptConstLog", 15000..=70000;
    tm_opt_const_max = 4905 / 1000000.0, "TmOptConstMax", 2500..=10000;
    /// The maximum's constant: `base + log * log10(seconds)`, at least `min`.
    tm_max_const_base = 34941 / 10000.0, "TmMaxConstBase", 15000..=70000;
    tm_max_const_log = 30608 / 10000.0, "TmMaxConstLog", 15000..=60000;
    tm_max_const_min = 31441 / 10000.0, "TmMaxConstMin", 15000..=60000;
    /// The optimum's share of the time left:
    /// `base + (ply + offset)^exp * constant`, at most `cap` of the clock.
    tm_opt_scale_base = 11062 / 1000000.0, "TmOptScaleBase", 6000..=24000;
    tm_opt_scale_ply_offset = 315984 / 100000.0, "TmOptScalePlyOffset", 100000..=600000;
    tm_opt_scale_ply_exp = 65843 / 100000.0, "TmOptScalePlyExp", 25000..=90000;
    tm_opt_scale_time_cap = 19404 / 100000.0, "TmOptScaleTimeCap", 10000..=40000;
    /// The maximum's multiple of the optimum: `constant + ply / div`, at
    /// most `cap`.
    tm_max_scale_cap = 6443 / 1000.0, "TmMaxScaleCap", 3500..=14000;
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
    tm_time_advantage_mul = 912 / 1000.0, "TmTimeAdvantageMul", 450..=1800;
    /// The share of the clock the maximum never exceeds.
    tm_max_time_share = 8097 / 10000.0, "TmMaxTimeShare", 5000..=9500;
    /// Pondering adds the optimum divided by this.
    tm_ponder_divisor = 4, "TmPonderDivisor", 2..=16;

    // ── The time an iteration may end at ────────────────────────────────────
    // After each iteration the optimum is multiplied by the four factors
    // below. A range never lets a factor's lower end pass its upper one, or
    // a line's first point its second.
    /// A falling score lengthens the move: `(base + prev * (the last move's
    /// average score - the score) + iter * (the score four iterations back -
    /// the score)) / 100`, held between `min` and `max`.
    tm_falling_eval_base = 1148 / 100.0, "TmFallingEvalBase", 574..=2296;
    tm_falling_eval_prev = 237 / 100.0, "TmFallingEvalPrev", 115..=460;
    tm_falling_eval_iter = 112 / 100.0, "TmFallingEvalIter", 55..=220;
    tm_falling_eval_min = 558 / 1000.0, "TmFallingEvalMin", 288..=1000;
    tm_falling_eval_max = 1680 / 1000.0, "TmFallingEvalMax", 1000..=3456;
    /// A best move unchanged for some iterations shortens the move. Its
    /// stability is the line through `at_low` at `plies_low` iterations
    /// unchanged and `at_high` at `plies_high`, held between `min` and `max`.
    tm_stable_plies_low = 496 / 100.0, "TmStablePliesLow", 248..=992;
    tm_stable_plies_high = 1879 / 100.0, "TmStablePliesHigh", 1000..=3758;
    tm_stable_at_low = 616 / 1000.0, "TmStableAtLow", 320..=1278;
    tm_stable_at_high = 1713 / 1000.0, "TmStableAtHigh", 856..=3424;
    tm_stable_min = 629 / 1000.0, "TmStableMin", 314..=1000;
    tm_stable_max = 1519 / 1000.0, "TmStableMax", 1000..=3088;
    /// The stability a game's first move takes as the move before it.
    tm_stable_start = 85 / 100.0, "TmStableStart", 42..=170;
    /// The factor: `(base + the last move's stability) / (div * this move's)`.
    tm_reduction_base = 1468 / 1000.0, "TmReductionBase", 734..=2936;
    tm_reduction_div = 2276 / 1000.0, "TmReductionDiv", 1142..=4568;
    /// A best move that keeps changing lengthens the move:
    /// `base + per_change * changes / threads`. An iteration keeps `keep` of
    /// the changes counted before it.
    tm_changes_keep = 491 / 1000.0, "TmChangesKeep", 250..=1000;
    tm_instability_base = 1077 / 1000.0, "TmInstabilityBase", 538..=2154;
    tm_instability_per_change = 2207 / 1000.0, "TmInstabilityPerChange", 1114..=4458;
    /// A best move that took most of the nodes shortens the move: the line
    /// through `at_low` at a share of `low` and `at_high` at `high`, the
    /// share in 100,000ths, held between `min` and `max`.
    tm_effort_low = 75800, "TmEffortLow", 37900..=90000;
    tm_effort_high = 104_510, "TmEffortHigh", 90001..=209_020;
    tm_effort_at_low = 969 / 1000.0, "TmEffortAtLow", 484..=1938;
    tm_effort_at_high = 701 / 1000.0, "TmEffortAtHigh", 357..=1428;
    tm_effort_min = 693 / 1000.0, "TmEffortMin", 346..=765;
    tm_effort_max = 847 / 1000.0, "TmEffortMax", 766..=1200;
    /// Past this share of the iteration's time the next iteration repeats
    /// the depth.
    tm_increase_depth_share = 479 / 1000.0, "TmIncreaseDepthShare", 250..=1000;
}

#[cfg(test)]
mod tests;
