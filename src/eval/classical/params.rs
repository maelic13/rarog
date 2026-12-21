//! Every weight of the classical evaluation, in its own units (a pawn is 128
//! in the middlegame and 213 in the endgame), with the material and
//! piece-square tables built from them.
//!
//! Each constant is named once here with the value it has. A production
//! build reads them through [`CompiledParams`], a handle to a constant the
//! compiler folds into the code; the `tune` and `texel` builds and the unit
//! tests hold a [`ClassicalParams`] that can be changed, and rebuild the
//! tables from it.
//!
//! What is not here: the units of the arithmetic (the phase's 128 steps and
//! the scale factor's 64), the value of a draw, and the geometry of the
//! endgame rules (the ranks, files and distances a rule's conditions name),
//! which say where a rule applies rather than weigh anything.

use super::{PsqSum, Score};
use crate::board::Color;

/// Declares the weight list as a struct of `[i32; N]` fields, so that each
/// can be named by `(name, index)`. A field with a `cfg` exists only in the
/// builds it names, with its name and its place in the flat list.
macro_rules! define_classical_params {
    (
        $(
            $(#[doc = $doc:literal])*
            $(#[cfg($cfg:meta)])?
            $field:ident : $len:literal = $default:expr;
        )*
    ) => {
        /// The classical evaluation's weights; see the module.
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct ClassicalParams {
            $( $(#[doc = $doc])* $(#[cfg($cfg)])? pub $field: [i32; $len], )*
        }

        impl ClassicalParams {
            /// The weights the evaluation is defined with.
            pub const DEFAULT: Self = Self {
                $( $(#[cfg($cfg)])? $field: $default, )*
            };

            /// Every weight's name and length, in declaration order.
            pub const NAMES: &'static [(&'static str, usize)] = &[
                $( $(#[cfg($cfg)])? (stringify!($field), $len), )*
            ];

            /// Every weight's place in the flat list, `NAMES` laid end to end:
            /// the first index of `name`. A name that is not one fails to
            /// compile where the offset is a constant.
            pub const fn offset(name: &str) -> usize {
                let mut offset = 0;
                let mut i = 0;
                while i < Self::NAMES.len() {
                    if same_name(Self::NAMES[i].0, name) {
                        return offset;
                    }
                    offset += Self::NAMES[i].1;
                    i += 1;
                }
                panic!("unknown classical weight")
            }

            /// The number of weights in the flat list.
            pub const FLAT_SIZE: usize = {
                let mut size = 0;
                let mut i = 0;
                while i < Self::NAMES.len() {
                    size += Self::NAMES[i].1;
                    i += 1;
                }
                size
            };

            /// The weight `name[index]`; panics on a name that is not one.
            pub fn get(&self, name: &str, index: usize) -> i32 {
                match name {
                    $( $(#[cfg($cfg)])? stringify!($field) => self.$field[index], )*
                    _ => panic!("unknown classical weight: {name}"),
                }
            }

            /// Sets the weight `name[index]`; panics on a name that is not one.
            pub fn set(&mut self, name: &str, index: usize, value: i32) {
                match name {
                    $( $(#[cfg($cfg)])? stringify!($field) => self.$field[index] = value, )*
                    _ => panic!("unknown classical weight: {name}"),
                }
            }
        }

        impl Default for ClassicalParams {
            fn default() -> Self {
                Self::DEFAULT
            }
        }
    };
}

/// Whether two names are the same, in a constant.
const fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

define_classical_params! {
    // --- Material and the piece-square tables -------------------------------
    /// Pawn, knight, bishop, rook and queen, middlegame. The middlegame values
    /// are also the non-pawn material the phase and the material rules read.
    piece_value_mg: 5 = [128, 781, 825, 1276, 2538];
    /// Pawn, knight, bishop, rook and queen, endgame.
    piece_value_eg: 5 = [213, 854, 915, 1380, 2682];
    /// Piece-square bonuses for White on files a to d, rank by rank from the
    /// first (`rank * 4 + file`); files e to h mirror them and Black's
    /// squares mirror White's.
    psq_knight_mg: 32 = [
        -175, -92, -74, -73, -77, -41, -27, -15, -61, -17, 6, 12, -35, 8, 40, 49,
        -34, 13, 44, 51, -9, 22, 58, 53, -67, -27, 4, 37, -201, -83, -56, -26,
    ];
    psq_knight_eg: 32 = [
        -96, -65, -49, -21, -67, -54, -18, 8, -40, -27, -8, 29, -35, -2, 13, 28,
        -45, -16, 9, 39, -51, -44, -16, 17, -69, -50, -51, 12, -100, -88, -56, -17,
    ];
    psq_bishop_mg: 32 = [
        -53, -5, -8, -23, -15, 8, 19, 4, -7, 21, -5, 17, -5, 11, 25, 39,
        -12, 29, 22, 31, -16, 6, 1, 11, -17, -14, 5, 0, -48, 1, -14, -23,
    ];
    psq_bishop_eg: 32 = [
        -57, -30, -37, -12, -37, -13, -17, 1, -16, -1, -2, 10, -20, -6, 0, 17,
        -17, -1, -14, 15, -30, 6, 4, 6, -31, -20, -1, 1, -46, -42, -37, -24,
    ];
    psq_rook_mg: 32 = [
        -31, -20, -14, -5, -21, -13, -8, 6, -25, -11, -1, 3, -13, -5, -4, -6,
        -27, -15, -4, 3, -22, -2, 6, 12, -2, 12, 16, 18, -17, -19, -1, 9,
    ];
    psq_rook_eg: 32 = [
        -9, -13, -10, -9, -12, -9, -1, -2, 6, -8, -2, -6, -6, 1, -9, 7,
        -5, 8, 7, -6, 6, 1, -7, 10, 4, 5, 20, -5, 18, 0, 19, 13,
    ];
    psq_queen_mg: 32 = [
        3, -5, -5, 4, -3, 5, 8, 12, -3, 6, 13, 7, 4, 5, 9, 8,
        0, 14, 12, 5, -4, 10, 6, 8, -5, 6, 10, 8, -2, -2, 1, -2,
    ];
    psq_queen_eg: 32 = [
        -69, -57, -47, -26, -55, -31, -22, -4, -39, -18, -9, 3, -23, -3, 13, 24,
        -29, -6, 9, 21, -38, -18, -12, 1, -50, -27, -24, -8, -75, -52, -43, -36,
    ];
    psq_king_mg: 32 = [
        271, 327, 271, 198, 278, 303, 234, 179, 195, 258, 169, 120, 164, 190, 138, 98,
        154, 179, 105, 70, 123, 145, 81, 31, 88, 120, 65, 33, 59, 89, 45, -1,
    ];
    psq_king_eg: 32 = [
        1, 45, 85, 76, 53, 100, 133, 135, 88, 130, 169, 175, 103, 156, 172, 172,
        96, 166, 199, 199, 92, 172, 184, 191, 47, 121, 116, 131, 11, 59, 73, 78,
    ];
    /// The pawn's bonuses on every file, ranks 2 to 7 (`(rank - 1) * 8 + file`).
    psq_pawn_mg: 48 = [
        3, 3, 10, 19, 16, 19, 7, -5, -9, -15, 11, 15, 32, 22, 5, -22,
        -8, -23, 6, 20, 40, 17, 4, -12, 13, 0, -13, 1, 11, -2, -13, 5,
        -5, -12, -7, 22, -8, -5, -15, -18, -7, 7, -3, -13, 5, -16, 10, -8,
    ];
    psq_pawn_eg: 48 = [
        -10, -6, 10, 0, 14, 7, -5, -19, -10, -10, -10, 4, 4, 3, -6, -4,
        6, -2, -8, -4, -13, -12, -10, -9, 9, 4, 3, -12, -12, -6, 13, 8,
        28, 20, 21, 28, 30, 7, 6, 13, 0, -11, 12, 21, 25, 19, 4, 7,
    ];

    // --- The material table -------------------------------------------------
    /// Non-pawn material at and above which the phase is the middlegame's.
    midgame_limit: 1 = [15258];
    /// Non-pawn material at and below which the phase is the endgame's.
    endgame_limit: 1 = [3915];
    /// The imbalance's quadratic form over [bishop pair, pawn, knight,
    /// bishop, rook, queen], lower triangle row by row (`a * (a + 1) / 2 + b`
    /// for `b <= a`): our pieces of kind `a` against our pieces of kind `b`.
    imbalance_ours: 21 = [
        1438, 40, 38, 32, 255, -62, 0, 104, 4, 0, -26, -2, 47, 105, -208,
        -189, 24, 117, 133, -134, -6,
    ];
    /// The same, our pieces of kind `a` against theirs of kind `b`.
    imbalance_theirs: 21 = [
        0, 36, 0, 9, 63, 0, 59, 65, 42, 0, 46, 39, 24, -24, 0, 97, 100, -42, 137, 268, 0,
    ];
    /// The imbalance is the form's sum divided by this.
    imbalance_divisor: 1 = [16];
    /// The scale factor of a side without pawns that is not more than a
    /// bishop ahead: against at most a bishop, and against more.
    pawnless_scale: 2 = [4, 14];

    // --- The pawn table -----------------------------------------------------
    /// Penalties, `[mg, eg]`.
    pawn_backward: 2 = [9, 24];
    pawn_doubled: 2 = [11, 56];
    pawn_isolated: 2 = [5, 15];
    pawn_weak_lever: 2 = [0, 56];
    pawn_weak_unopposed: 2 = [13, 27];
    /// A supported or phalanx pawn's base by relative rank, ranks 2 to 7.
    pawn_connected: 6 = [7, 8, 12, 29, 48, 86];
    /// The base's multiplier before the phalanx and opposed adjustments.
    pawn_connected_factor: 1 = [2];
    /// Per supporting pawn.
    pawn_connected_support: 1 = [21];
    /// The endgame part is `v * (rank - offset) / divisor`.
    pawn_connected_eg_rank_offset: 1 = [2];
    pawn_connected_eg_divisor: 1 = [4];
    /// Our pawn shelter by distance from the edge (a to d) and our pawn's
    /// relative rank (`edge * 7 + rank`, rank 0 when there is none).
    shelter_strength: 28 = [
        -6, 81, 93, 58, 39, 18, 25, -43, 61, 35, -49, -29, -11, -63,
        -10, 75, 23, -2, 32, 3, -45, -39, -13, -29, -52, -48, -67, -166,
    ];
    /// Their pawn storm, indexed as the shelter by their pawn's rank.
    unblocked_storm: 28 = [
        85, -289, -166, 97, 50, 45, 50, 46, -25, 122, 45, 37, -10, 20,
        -6, 51, 168, 34, -2, -22, -14, -15, -11, 101, 4, 11, -15, -29,
    ];
    /// A storming pawn on our third rank blocked by ours.
    blocked_storm: 2 = [82, 82];
    /// The shelter's starting score.
    shelter_base: 2 = [5, 5];
    /// Endgame penalty per square from the king to its nearest pawn.
    king_pawn_distance: 1 = [16];

    // --- Pieces and mobility ------------------------------------------------
    /// Mobility by the number of squares reached in the mobility area.
    mobility_knight_mg: 9 = [-62, -53, -12, -4, 3, 13, 22, 28, 33];
    mobility_knight_eg: 9 = [-81, -56, -30, -14, 8, 15, 23, 27, 33];
    mobility_bishop_mg: 14 = [-48, -20, 16, 26, 38, 51, 55, 63, 63, 68, 81, 81, 91, 98];
    mobility_bishop_eg: 14 = [-59, -23, -3, 13, 24, 42, 54, 57, 65, 73, 78, 86, 88, 97];
    mobility_rook_mg: 15 = [-58, -27, -15, -10, -5, -2, 9, 16, 30, 29, 32, 38, 46, 48, 58];
    mobility_rook_eg: 15 = [-76, -18, 28, 55, 69, 82, 112, 118, 132, 142, 155, 165, 166, 169, 171];
    mobility_queen_mg: 28 = [
        -39, -21, 3, 3, 14, 22, 28, 41, 43, 48, 56, 60, 60, 66, 67, 70, 71, 73, 79, 88,
        88, 99, 102, 102, 106, 109, 113, 116,
    ];
    mobility_queen_eg: 28 = [
        -36, -15, 8, 18, 34, 54, 61, 73, 79, 92, 94, 104, 113, 120, 123, 126, 133, 136,
        140, 143, 148, 166, 170, 175, 184, 191, 206, 212,
    ];
    /// A knight or bishop on an outpost square, `[mg, eg]`, and its
    /// multiplier for a knight and for a bishop.
    outpost: 2 = [30, 21];
    outpost_factor: 2 = [2, 1];
    /// A knight that can reach an outpost square.
    reachable_outpost: 2 = [32, 10];
    minor_behind_pawn: 2 = [18, 3];
    /// Per square of distance from the own king, for a knight or bishop.
    king_protector: 2 = [7, 8];
    /// Per own pawn on the bishop's colour, times `base` plus the blocked
    /// pawns on the centre files.
    bishop_pawns: 2 = [3, 7];
    bishop_pawns_base: 1 = [1];
    long_diagonal_bishop: 2 = [45, 0];
    rook_on_queen_file: 2 = [7, 6];
    /// A rook on a file without own pawns: semi-open, then open, mg then eg.
    rook_on_file_mg: 2 = [21, 47];
    rook_on_file_eg: 2 = [4, 25];
    /// A rook with at most `trapped_rook_mobility` squares, shut in by its
    /// king: the penalty times `base` plus one more when the side cannot
    /// castle.
    trapped_rook: 2 = [52, 10];
    trapped_rook_mobility: 1 = [3];
    trapped_rook_factor: 2 = [1, 1];
    /// A queen with a slider pinning or discovering against it.
    weak_queen: 2 = [49, 15];

    // --- King safety --------------------------------------------------------
    /// Attackers of the king ring by kind: knight, bishop, rook, queen.
    king_attack_weight: 4 = [81, 52, 44, 10];
    /// Safe checks by kind: knight, bishop, rook, queen.
    safe_check: 4 = [790, 635, 1080, 780];
    /// The danger index's terms: weak ring squares, unsafe checks, blockers
    /// for the king, attacks next to the king.
    danger_weak_ring: 1 = [185];
    danger_unsafe_checks: 1 = [148];
    danger_blockers: 1 = [98];
    danger_king_attacks: 1 = [69];
    /// Flank attacks enter squared, times `mul / div`.
    danger_flank_attack_mul: 1 = [3];
    danger_flank_attack_div: 1 = [8];
    /// Taken off when the enemy has no queen, and when a knight defends next
    /// to the king.
    danger_no_queen: 1 = [873];
    danger_knight_defender: 1 = [100];
    /// The shelter's middlegame part taken off, times `mul / div`.
    danger_shelter_mul: 1 = [6];
    danger_shelter_div: 1 = [8];
    /// Per defended flank square.
    danger_flank_defense: 1 = [4];
    danger_constant: 1 = [37];
    /// Above this the index costs `index² / mg_div` and `index / eg_div`.
    danger_threshold: 1 = [100];
    danger_map_mg_div: 1 = [4096];
    danger_map_eg_div: 1 = [16];
    /// No pawn on the king's flank.
    pawnless_flank: 2 = [17, 95];
    /// Per attack on the king's flank.
    flank_attacks: 2 = [8, 0];

    // --- Threats ------------------------------------------------------------
    /// A minor's threat by the victim: pawn, knight, bishop, rook, queen.
    threat_by_minor_mg: 5 = [6, 59, 79, 90, 79];
    threat_by_minor_eg: 5 = [32, 41, 56, 119, 161];
    /// A rook's threat by the victim.
    threat_by_rook_mg: 5 = [3, 38, 38, 0, 51];
    threat_by_rook_eg: 5 = [44, 71, 61, 38, 38];
    threat_by_king: 2 = [24, 89];
    hanging: 2 = [69, 36];
    restricted_piece: 2 = [7, 7];
    threat_by_safe_pawn: 2 = [173, 94];
    threat_by_pawn_push: 2 = [48, 39];
    knight_on_queen: 2 = [16, 12];
    slider_on_queen: 2 = [59, 18];

    // --- Passed pawns -------------------------------------------------------
    /// By relative rank, ranks 2 to 7.
    passed_rank_mg: 6 = [10, 17, 15, 62, 168, 276];
    passed_rank_eg: 6 = [28, 33, 41, 72, 177, 260];
    /// The rank weight is `mul * rank - offset`.
    passed_weight_mul: 1 = [5];
    passed_weight_offset: 1 = [13];
    /// King distances to the block square are capped here.
    passed_king_distance_cap: 1 = [5];
    /// Their king's distance counts `mul / div`, ours `ours`.
    passed_their_king_mul: 1 = [19];
    passed_their_king_div: 1 = [4];
    passed_our_king: 1 = [2];
    /// The free-path bonus: the whole span safe, the path to queen safe,
    /// the block square safe, none; and the defended block square's extra.
    passed_free: 4 = [35, 20, 9, 0];
    passed_defended: 1 = [5];
    /// A candidate's bonus is divided by this.
    passed_candidate_div: 1 = [2];
    /// Per file from the edge.
    passed_file: 2 = [11, 8];

    // --- Space, initiative, the scale factor and the total -----------------
    /// Space counts only at and above this non-pawn material.
    space_threshold: 1 = [12222];
    /// The weight is the side's men minus `offset`, squared, over `div`.
    space_weight_offset: 1 = [1];
    space_divisor: 1 = [16];
    /// The complexity's terms: passed pawns, pawns, outflanking,
    /// infiltration, pawns on both flanks, no pieces, almost unwinnable,
    /// constant.
    complexity: 8 = [9, 11, 9, 12, 21, 51, 43, 100];
    /// The middlegame's initiative is capped at the complexity plus this.
    initiative_mg_offset: 1 = [50];
    /// With bishops of opposite colours and no other piece.
    opposite_bishops_scale: 1 = [22];
    /// Otherwise at most `base` plus, per pawn of the strong side, the first
    /// with opposite bishops and the second without.
    scale_base: 1 = [36];
    scale_per_pawn: 2 = [2, 7];
    /// The general scale factor's raise, its rule `-(clock - 12) / 4` at
    /// halfmove clock 0: the evaluation never reads the clock.
    scale_clock_zero: 1 = [3];
    /// The lazy exit's threshold, plus the non-pawn material over the divisor.
    lazy_threshold: 1 = [1400];
    lazy_material_div: 1 = [64];
    /// For the side to move, after the taper.
    tempo: 1 = [28];

    // --- Specialised endgames -----------------------------------------------
    /// The value a known win starts from.
    known_win: 1 = [10_000];
    /// Driving a king to the edge, by its square.
    push_to_edges: 64 = [
        100, 90, 80, 70, 70, 80, 90, 100, 90, 70, 60, 50, 50, 60, 70, 90,
        80, 60, 40, 30, 30, 40, 60, 80, 70, 50, 30, 20, 20, 30, 50, 70,
        70, 50, 30, 20, 20, 30, 50, 70, 80, 60, 40, 30, 30, 40, 60, 80,
        90, 70, 60, 50, 50, 60, 70, 90, 100, 90, 80, 70, 70, 80, 90, 100,
    ];
    /// Driving a king to the corner of the bishop's colour, by its square. The
    /// level keeps the mate below every win with one man more, or the search
    /// gives a pawn away for it and promotes to a knight.
    push_to_corners: 64 = [
        1600, 1280, 960, 640, 320, 0, -320, -640, 1280, 960, 640, 320, 0, -320, -640, -320,
        960, 640, 160, -320, -320, -800, -320, 0, 640, 320, -320, -960, -1280, -320, 0, 320,
        320, 0, -320, -1280, -960, -320, 320, 640, 0, -320, -800, -320, -320, 160, 640, 960,
        -320, -640, -320, 0, 320, 640, 960, 1280, -640, -320, 0, 320, 640, 960, 1280, 1600,
    ];
    /// Bringing two pieces together and apart, by their distance.
    push_close: 8 = [0, 0, 100, 80, 60, 40, 20, 10];
    push_away: 8 = [0, 5, 20, 40, 60, 80, 90, 100];
    /// Rook against pawn: the drawish value and its slope, and the general
    /// value and its slope.
    krkp_drawish: 2 = [80, 8];
    krkp_general: 2 = [200, 8];
    /// Rook and pawn against rook: the seventh-rank win (`base - slope * d`),
    /// the win with the rook behind (`base - pawn * dp - king * dk`), the
    /// king on the pawn's file, and the king beside the path
    /// (`base - slope * d`).
    krpkr_seventh: 2 = [128, 2];
    krpkr_behind: 3 = [128, 8, 2];
    krpkr_in_path: 1 = [10];
    krpkr_beside: 2 = [24, 2];
    /// Rook and rook pawn against bishop: on the fifth with the king near,
    /// on the fifth otherwise, on the sixth.
    krpkb: 3 = [24, 48, 8];
    /// Rook and two pawns against rook and pawn, by the leading pawn's
    /// relative rank.
    krppkrp_scale: 8 = [0, 9, 10, 14, 21, 44, 0, 0];

    // --- The scale to search units ------------------------------------------
    /// The raw evaluation is the value times this over 1024, truncated.
    scale_1024: 1 = [684];

    // --- Rarog's tune coordinates -------------------------------------------
    /// Each family of terms at this scale in 1024ths, applied to the family's
    /// two halves where they are added, White's minus Black's; 1024 is the
    /// evaluation itself. Not weights of the evaluation: the coordinates a
    /// sweep or a tune reads. In `family` order: material and piece-square,
    /// imbalance, pawns, knights, bishops, rooks, queens, mobility, king,
    /// threats, passed pawns, space, initiative.
    family_scale: 13 = [1024; 13];
    /// The endgame half at this scale in 1024ths where the halves are
    /// tapered: a tune coordinate, absent from every build but the `tune`
    /// build and the tests, so a production build has no such step.
    #[cfg(any(feature = "tune", test))]
    endgame_half_scale: 1 = [1024];
    /// The relational cells ([`CellTables`]), weights where weights can
    /// change; a production build reads them from their own table, so its
    /// weights are the same with the `relational` feature or without.
    #[cfg(any(feature = "tune", feature = "texel", test))]
    pawn_pair_own: 594 = CellTables::DEFAULT.pawn_pair_own;
    #[cfg(any(feature = "tune", feature = "texel", test))]
    pawn_pair_enemy: 1224 = CellTables::DEFAULT.pawn_pair_enemy;
    #[cfg(any(feature = "tune", feature = "texel", test))]
    mobility_queenless: 76 = CellTables::DEFAULT.mobility_queenless;
    #[cfg(any(feature = "tune", feature = "texel", test))]
    king_flank_counts: 8 = CellTables::DEFAULT.king_flank_counts;
    #[cfg(any(feature = "tune", feature = "texel", test))]
    passed_blocker: 88 = CellTables::DEFAULT.passed_blocker;
}

/// Declares the relational cells' tables, each `[i32; N]`, in their own
/// struct.
macro_rules! define_cell_tables {
    (
        $(
            $(#[doc = $doc:literal])*
            $field:ident : $len:literal = $default:expr;
        )*
    ) => {
        /// The relational cells' values, read only by a build with the
        /// `relational` feature; each cell an `[mg, eg]` pair, cell `c` at
        /// `[2c]` and `[2c + 1]`.
        #[cfg(any(feature = "relational", feature = "tune", feature = "texel", test))]
        pub(super) struct CellTables {
            $( $(#[doc = $doc])* pub(super) $field: [i32; $len], )*
        }

        #[cfg(any(feature = "relational", feature = "tune", feature = "texel", test))]
        impl CellTables {
            /// The cells the evaluation is defined with.
            pub(super) const DEFAULT: Self = Self {
                $( $field: $default, )*
            };
        }
    };
}

define_cell_tables! {
    /// Two own pawns at most two files apart, by both squares in their
    /// side's view; a pair and its mirror image share a cell.
    pawn_pair_own: 594 = [0; 594];
    /// An own and an enemy pawn at most two files apart: the own pawn's file
    /// folded to a to d, the enemy pawn's file beside it toward the centre or
    /// the edge, and both ranks in the own side's view.
    pawn_pair_enemy: 1224 = [0; 1224];
    /// Added to the knight's, bishop's and rook's mobility when both queens
    /// are off, by squares reached: the knight's 9 cells, the bishop's 14,
    /// the rook's 15.
    mobility_queenless: 76 = [0; 76];
    /// The king's flank in its camp: squares the enemy attacks, attacks
    /// twice, the side defends, defends twice; each by its count.
    king_flank_counts: 8 = [0; 8];
    /// The man ahead of a passed pawn on its fourth to seventh rank, by the
    /// rank and the man: the enemy's pawn to king, then the own knight to
    /// king, eleven cells a rank.
    passed_blocker: 88 = [0; 88];
}

/// The material and piece-square sum of one man, by colour, piece and square,
/// `[mg, eg]` from White's point of view.
#[derive(Clone)]
pub(super) struct PsqTables {
    pub(super) mg: [[[i32; 64]; 6]; 2],
    pub(super) eg: [[[i32; 64]; 6]; 2],
}

/// The bonus table of a piece other than the pawn, by kind (knight to king).
const fn piece_bonus(params: &ClassicalParams, piece: usize, mg: bool) -> &[i32; 32] {
    match (piece, mg) {
        (1, true) => &params.psq_knight_mg,
        (1, false) => &params.psq_knight_eg,
        (2, true) => &params.psq_bishop_mg,
        (2, false) => &params.psq_bishop_eg,
        (3, true) => &params.psq_rook_mg,
        (3, false) => &params.psq_rook_eg,
        (4, true) => &params.psq_queen_mg,
        (4, false) => &params.psq_queen_eg,
        (_, true) => &params.psq_king_mg,
        (_, false) => &params.psq_king_eg,
    }
}

/// One man's value on a White square: the piece's value (none for the king)
/// and its bonus.
const fn white_psq(params: &ClassicalParams, piece: usize, sq: usize, mg: bool) -> i32 {
    let rank = sq / 8;
    let file = sq % 8;
    let value = if piece == 5 {
        0
    } else if mg {
        params.piece_value_mg[piece]
    } else {
        params.piece_value_eg[piece]
    };
    let bonus = if piece == 0 {
        if rank == 0 || rank == 7 {
            0
        } else {
            let index = (rank - 1) * 8 + file;
            if mg {
                params.psq_pawn_mg[index]
            } else {
                params.psq_pawn_eg[index]
            }
        }
    } else {
        let queenside = if file < 4 { file } else { 7 - file };
        piece_bonus(params, piece, mg)[rank * 4 + queenside]
    };
    value + bonus
}

/// The tables of `params`; Black's man on a square is minus White's on the
/// mirrored square.
pub(super) const fn build_psq(params: &ClassicalParams) -> PsqTables {
    let mut mg = [[[0i32; 64]; 6]; 2];
    let mut eg = [[[0i32; 64]; 6]; 2];
    let mut piece = 0;
    while piece < 6 {
        let mut sq = 0;
        while sq < 64 {
            let white_mg = white_psq(params, piece, sq, true);
            let white_eg = white_psq(params, piece, sq, false);
            mg[Color::White as usize][piece][sq] = white_mg;
            eg[Color::White as usize][piece][sq] = white_eg;
            mg[Color::Black as usize][piece][sq ^ 56] = -white_mg;
            eg[Color::Black as usize][piece][sq ^ 56] = -white_eg;
            sq += 1;
        }
        piece += 1;
    }
    PsqTables { mg, eg }
}

/// The `tune` build's loader and dumper, so release builds expose neither
/// the file path nor the `dumpeval` command. A file holds one
/// `name index value` line per weight, in declaration order, the format
/// `dump` writes; a weight a file omits keeps its value, and a name that is
/// not a weight is a hard error.
#[cfg(feature = "tune")]
impl ClassicalParams {
    fn load_from_str(text: &str) -> Self {
        let mut params = Self::DEFAULT;
        for (line_no, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let mut field = |what: &str| {
                parts.next().unwrap_or_else(|| {
                    panic!("RAROG_EVAL_FILE line {}: missing {what}", line_no + 1)
                })
            };
            let name = field("weight name");
            let index: usize = field("index").parse().unwrap_or_else(|err| {
                panic!("RAROG_EVAL_FILE line {}: bad index: {err}", line_no + 1)
            });
            let value: i32 = field("value").parse().unwrap_or_else(|err| {
                panic!("RAROG_EVAL_FILE line {}: bad value: {err}", line_no + 1)
            });
            params.set(name, index, value);
        }
        params
    }

    /// The weights in `RAROG_EVAL_FILE`, or the compiled-in ones without it.
    pub(crate) fn load_from_env() -> Self {
        match std::env::var("RAROG_EVAL_FILE") {
            Ok(path) => {
                let text = std::fs::read_to_string(&path).unwrap_or_else(|err| {
                    panic!("RAROG_EVAL_FILE: failed to read '{path}': {err}")
                });
                Self::load_from_str(&text)
            }
            Err(_) => Self::DEFAULT,
        }
    }

    pub(crate) fn dump(&self) -> String {
        let mut out = String::new();
        for &(name, len) in Self::NAMES {
            for index in 0..len {
                out.push_str(&format!("{name} {index} {}\n", self.get(name, index)));
            }
        }
        out
    }
}

#[cfg(all(test, feature = "tune"))]
mod tune_tests {
    use super::ClassicalParams;

    #[test]
    fn dump_load_dump_round_trip_is_byte_identical() {
        let dumped = ClassicalParams::DEFAULT.dump();
        assert_eq!(dumped, ClassicalParams::load_from_str(&dumped).dump());
    }

    #[test]
    fn a_partial_file_keeps_the_omitted_weights() {
        let reloaded = ClassicalParams::load_from_str("tempo 0 99\n");
        let mut expected = ClassicalParams::DEFAULT;
        expected.tempo[0] = 99;
        assert_eq!(reloaded, expected);
    }

    #[test]
    #[should_panic(expected = "unknown classical weight")]
    fn an_unknown_name_is_a_hard_error() {
        ClassicalParams::load_from_str("not_a_weight 0 1\n");
    }
}

/// The weights a production build evaluates with: a handle to the
/// compiled-in constants, so that each read folds into the code.
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
#[derive(Clone, Copy)]
pub(super) struct CompiledParams;

#[cfg(not(any(feature = "tune", feature = "texel", test)))]
static COMPILED_PARAMS: ClassicalParams = ClassicalParams::DEFAULT;

#[cfg(not(any(feature = "tune", feature = "texel", test)))]
impl std::ops::Deref for CompiledParams {
    type Target = ClassicalParams;

    #[inline(always)]
    fn deref(&self) -> &ClassicalParams {
        &COMPILED_PARAMS
    }
}

/// The compiled-in mobility weights, by the kind of piece from the knight and
/// the squares it reaches, both halves one load apart.
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
pub(super) static MOBILITY: [[Score; 32]; 4] = {
    const fn row(mg: &[i32], eg: &[i32]) -> [Score; 32] {
        let mut row = [Score::ZERO; 32];
        let mut squares = 0;
        while squares < mg.len() {
            row[squares] = Score::new(mg[squares], eg[squares]);
            squares += 1;
        }
        row
    }
    let p = ClassicalParams::DEFAULT;
    [
        row(&p.mobility_knight_mg, &p.mobility_knight_eg),
        row(&p.mobility_bishop_mg, &p.mobility_bishop_eg),
        row(&p.mobility_rook_mg, &p.mobility_rook_eg),
        row(&p.mobility_queen_mg, &p.mobility_queen_eg),
    ]
};

/// The compiled-in weights' material and piece-square value of one man, by
/// its code on the board and its square, from White: the table the board
/// keeps its [`PsqSum`] with, built at compile time. The codes that name no man are worth nothing.
pub(super) static MAN_VALUES: [[PsqSum; 64]; 16] =
    man_values(&build_psq(&ClassicalParams::DEFAULT));

/// `psq` with each man's two halves side by side, one load apart.
const fn man_values(psq: &PsqTables) -> [[PsqSum; 64]; 16] {
    let mut men = [[PsqSum::ZERO; 64]; 16];
    let mut color = 0;
    while color < 2 {
        let mut piece = 0;
        while piece < 6 {
            let mut sq = 0;
            while sq < 64 {
                men[color * 8 + piece + 1][sq] = PsqSum::new(Score::new(
                    psq.mg[color][piece][sq],
                    psq.eg[color][piece][sq],
                ));
                sq += 1;
            }
            piece += 1;
        }
        color += 1;
    }
    men
}
