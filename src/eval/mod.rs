//! Static evaluation.
//!
//! `evaluate` accumulates every term into running `mg`/`eg` totals and tapers
//! them by phase. Three steps read a partial sum, so the order in which terms
//! are added is part of the evaluation: the lazy gate (the tapered sum after
//! the pawn and passer-advance terms), the mop-up (`(mg + eg) / 2` after piece
//! activity, before imbalance and tempo) and the initiative term (the sign of
//! the running `eg`, last in piece activity).
//!
//! `clippy::too_many_arguments` accepted crate-wide — see Cargo.toml. Here it
//! covers the eval terms whose `&mut mg` / `&mut eg` out-parameters keep the
//! evaluator single-pass and allocation-free.

mod attacks;
pub mod classical;
pub(crate) mod endgame;
mod initiative;
mod king;
mod material;
mod params;
mod passers;
mod pawns;
mod pieces;
mod threats;
mod trace;

#[cfg(feature = "texel")]
use std::cell::RefCell;

use crate::board::geometry::RELATIVE_RANKS;
use crate::board::{ATTACKS, Bitboard, Board, Color, GameResult, Piece, Square};
use attacks::AttackMaps;
use classical::ClassicalEvaluator;
use endgame::scale_endgame;
use material::{IMBALANCE_TABLE_SIZE, ImbalanceEntry, PHASE_W};
#[cfg(not(any(feature = "tune", feature = "texel", test)))]
use params::{CompiledParams, CompiledTables};
#[cfg(any(feature = "tune", feature = "texel", test))]
use params::{EvalTables, build_tables};
use trace::{tr_eg, tr_mg};

pub use king::KS_MAP_SCALE_MAX;
pub use params::{EVAL_PARAM_NAMES, EvalParams};
#[cfg(feature = "texel")]
pub use trace::{EvalCounts, EvalTrace, linear_delta_scale};

/// A foreign evaluation called in place of this one, from the side to
/// move's point of view: the board, and the root's last score this search
/// in this evaluation's units once a root window has returned. The
/// diagnostic bridge's hook (E.4.0.1).
#[cfg(feature = "donor-eval")]
pub type DonorEval = fn(&Board, Option<i32>) -> i32;

#[cfg(feature = "donor-eval")]
static DONOR: std::sync::OnceLock<DonorEval> = std::sync::OnceLock::new();

/// Install the foreign evaluation every evaluator made afterwards calls.
/// False when one is installed already.
#[cfg(feature = "donor-eval")]
pub fn install_donor(donor: DonorEval) -> bool {
    DONOR.set(donor).is_ok()
}

const PAWN_TABLE_SIZE: usize = 16_384;
const TOTAL_PHASE: i32 = 24;
/// The frozen evaluation's lazy-eval threshold: if the tapered material +
/// PST + pawn score already exceeds it, the positional block is skipped.
const FROZEN_LAZY_MARGIN: i32 = 475;
const PIECE_VALUES: [i32; 6] = [100, 320, 330, 500, 900, crate::score::MATE_SCORE];
/// The pieces whose material and squares `evaluate` sums itself. The pawns'
/// depend on the pawns alone, so the pawn entry holds them with the
/// structure, except under `texel`, which bypasses that cache and traces
/// every piece here.
#[cfg(not(feature = "texel"))]
const PSQ_PIECES: [Piece; 5] = [
    Piece::Knight,
    Piece::Bishop,
    Piece::Rook,
    Piece::Queen,
    Piece::King,
];
#[cfg(feature = "texel")]
const PSQ_PIECES: [Piece; 6] = Piece::ALL;

// Under `texel` the caches are written but never read (hits are bypassed so
// every position re-emits its trace), so the fields look dead to that build.
#[cfg_attr(
    feature = "texel",
    expect(
        dead_code,
        reason = "the texel build writes no cache entry, so the cache looks dead there"
    )
)]
#[derive(Copy, Clone, Default)]
struct PawnEntry {
    key: u64,
    mg: i32,
    eg: i32,
    passed: [Bitboard; 2],
    attacks: [Bitboard; 2],
    /// Each king's shelter and storm score over this entry's pawns, once
    /// computed. It also depends on the king square and castling rights, so
    /// it is kept with them and recomputed when either differs; a new entry
    /// starts with none.
    shelter: [Option<CachedShelter>; 2],
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
struct CachedShelter {
    king: Square,
    /// The side's own castling rights (the other side's bits cleared).
    castling: u8,
    mg: i32,
    eg: i32,
}

#[derive(Clone)]
pub struct Evaluator {
    pawn_table: Vec<PawnEntry>,
    /// Imbalances by piece counts; see `eval_imbalance`.
    #[cfg_attr(
        feature = "texel",
        expect(
            dead_code,
            reason = "the texel build writes no cache entry, so the cache looks dead there"
        )
    )]
    imbalance_table: Vec<Option<ImbalanceEntry>>,
    #[cfg(any(feature = "tune", feature = "texel", test))]
    params: EvalParams,
    #[cfg(not(any(feature = "tune", feature = "texel", test)))]
    params: CompiledParams,
    #[cfg(any(feature = "tune", feature = "texel", test))]
    tables: Box<EvalTables>,
    #[cfg(not(any(feature = "tune", feature = "texel", test)))]
    tables: CompiledTables,
    /// The frozen evaluation's lazy-eval threshold, seeded from
    /// `FROZEN_LAZY_MARGIN`.
    lazy_margin: i32,
    /// The evaluation the engine plays: Stockfish 11's classical evaluation
    /// at halfmove clock 0 (`classical`).
    classical: ClassicalEvaluator,
    /// The attack maps of the position being evaluated, filled at the start of
    /// piece activity and borrowed by its consumers. Kept across calls so the
    /// per-square slots are not re-zeroed every evaluation (see `AttackMaps`).
    attacks: AttackMaps,
    /// Per-call feature trace, recorded only under `--features texel`. Held in
    /// a `RefCell` so the `&self` eval helpers can append to it; the field does
    /// not exist in production builds.
    #[cfg(feature = "texel")]
    trace: RefCell<EvalTrace>,
    /// The installed foreign evaluation, read once when the evaluator is
    /// made, so a node reads a field and no shared state.
    #[cfg(feature = "donor-eval")]
    donor: Option<DonorEval>,
    #[cfg(feature = "donor-eval")]
    donor_root: Option<i32>,
}

impl Default for Evaluator {
    fn default() -> Self {
        #[cfg(feature = "tune")]
        let params = EvalParams::load_from_env();
        #[cfg(all(any(feature = "texel", test), not(feature = "tune")))]
        let params = EvalParams::default();
        #[cfg(any(feature = "tune", feature = "texel", test))]
        let tables = Box::new(build_tables(&params));
        #[cfg(not(any(feature = "tune", feature = "texel", test)))]
        let (params, tables) = (CompiledParams, CompiledTables);
        Self {
            pawn_table: vec![PawnEntry::default(); PAWN_TABLE_SIZE],
            imbalance_table: vec![None; IMBALANCE_TABLE_SIZE],
            params,
            tables,
            lazy_margin: FROZEN_LAZY_MARGIN,
            classical: ClassicalEvaluator::default(),
            attacks: AttackMaps::new(),
            #[cfg(feature = "texel")]
            trace: RefCell::new(EvalTrace::default()),
            #[cfg(feature = "donor-eval")]
            donor: DONOR.get().copied(),
            #[cfg(feature = "donor-eval")]
            donor_root: None,
        }
    }
}

#[cfg(feature = "texel")]
impl Evaluator {
    /// Read-only view of the evaluation parameters (the tuner's defaults).
    pub fn params(&self) -> &EvalParams {
        &self.params
    }

    /// Swap in new parameters, rebuilding the derived material/PST tables so a
    /// changed weight is fully reflected. Used by the nonlinear king-safety
    /// fit, which re-evaluates the dataset many times with perturbed
    /// danger-index weights (they reach the score only through the capped
    /// map, so the linear trace cannot see them). The pawn cache is never
    /// *read* under `texel` (hits are bypassed), so stale entries from a
    /// previous parameter set are harmless and need no clearing.
    pub fn set_params(&mut self, params: EvalParams) {
        *self.tables = build_tables(&params);
        self.params = params;
    }

    /// A clone of the trace captured by the most recent `evaluate()` call.
    pub fn last_trace(&self) -> EvalTrace {
        self.trace.borrow().clone()
    }
}

impl Evaluator {
    /// Override the lazy-eval margin (the search's `LazyMargin` parameter),
    /// the played evaluation's lazy threshold in its own units, and the
    /// frozen evaluation's. Returns whether the played evaluation changed,
    /// so the search owner can invalidate the raw evaluations it caches.
    /// The search's default equals the played evaluation's own threshold,
    /// so a fresh process's first search clears nothing.
    pub fn set_lazy_margin(&mut self, margin: i32) -> bool {
        self.lazy_margin = margin;
        self.classical.set_lazy_threshold(margin)
    }

    /// The root's last score this search, for a foreign evaluation whose
    /// lazy cut reads it; `None` until the search's first window returns.
    #[cfg(feature = "donor-eval")]
    pub(crate) fn set_donor_root(&mut self, score: Option<i32>) {
        self.donor_root = score;
    }

    pub(crate) fn clear_pawn_table(&mut self) {
        self.pawn_table.fill(PawnEntry::default());
        self.classical.clear();
    }

    /// The pawn caches allocated again, empty; the old ones are released
    /// first.
    pub(crate) fn reallocate_pawn_table(&mut self) {
        self.pawn_table = Vec::new();
        self.pawn_table = vec![PawnEntry::default(); PAWN_TABLE_SIZE];
        self.classical.reallocate();
    }

    pub fn evaluate_result(&self, result: GameResult, color: Color, ply: usize) -> i32 {
        let mate = crate::score::mate_in(ply);
        match (result, color) {
            (GameResult::WhiteCheckmates, Color::White)
            | (GameResult::BlackCheckmates, Color::Black) => mate,
            (GameResult::WhiteCheckmates, Color::Black)
            | (GameResult::BlackCheckmates, Color::White) => -mate,
            (GameResult::Stalemate, _) | (GameResult::Draw, _) => 0,
        }
    }

    pub fn evaluate(&mut self, board: &Board) -> i32 {
        #[cfg(feature = "donor-eval")]
        if let Some(donor) = self.donor {
            return donor(board, self.donor_root);
        }
        // Endgame-family occurrence in the search tree, counted on every call.
        // Compiled out entirely without `--features diag`.
        #[cfg(feature = "diag")]
        {
            let counts = |c: Color| {
                [
                    board.pieces(c, Piece::Pawn).count(),
                    board.pieces(c, Piece::Knight).count(),
                    board.pieces(c, Piece::Bishop).count(),
                    board.pieces(c, Piece::Rook).count(),
                    board.pieces(c, Piece::Queen).count(),
                ]
            };
            crate::diag::record_endgame_family(counts(Color::White), counts(Color::Black));
        }
        self.classical.evaluate(board)
    }

    /// Rarog's own evaluation, the one Phase C fitted and froze, from the
    /// side to move. Its own tests name it, so that they keep testing it
    /// whatever `evaluate` returns.
    pub fn evaluate_frozen(&mut self, board: &Board) -> i32 {
        // No whole-evaluation cache: the search stores every raw evaluation
        // in its transposition table, and a cache behind it met one call in
        // four thousand while its lookup missed the processor's caches on
        // every call.
        #[cfg(feature = "texel")]
        self.trace.borrow_mut().reset();

        let atk = &ATTACKS;
        let mut mg = 0;
        let mut eg = 0;
        let mut phase = 0;

        for color in [Color::White, Color::Black] {
            let sign = color_sign(color);
            for piece in PSQ_PIECES {
                let mut bb = board.pieces(color, piece);
                let phase_weight = PHASE_W[piece as usize];
                while bb.any() {
                    let sq = bb.pop_lsb();
                    phase += phase_weight;
                    mg += sign * self.tables.mg[color as usize][piece as usize][sq.index()];
                    eg += sign * self.tables.eg[color as usize][piece as usize][sq.index()];
                    // Material and PST are separate tunable params; the cooked
                    // table folds them, so trace each separately. The PST index
                    // mirrors build_tables: sq for white, sq^56 for black.
                    #[cfg_attr(
                        not(feature = "texel"),
                        expect(unused_variables, reason = "the square feeds only the texel trace")
                    )]
                    let pst_sq = if color == Color::White {
                        sq.index()
                    } else {
                        sq.index() ^ 56
                    };
                    tr_mg!(self, mg_val, piece as usize, sign);
                    tr_eg!(self, eg_val, piece as usize, sign);
                    tr_mg!(self, pst_mg, piece as usize * 64 + pst_sq, sign);
                    tr_eg!(self, pst_eg, piece as usize * 64 + pst_sq, sign);
                }
            }
        }
        phase = phase.min(TOTAL_PHASE);
        #[cfg(feature = "texel")]
        {
            self.trace.borrow_mut().phase = phase;
        }

        let mut passed = [Bitboard::EMPTY; 2];
        let mut pawn_attacks = [Bitboard::EMPTY; 2];
        let (pawn_mg, pawn_eg) = self.eval_pawns(board, atk, &mut passed, &mut pawn_attacks);
        mg += pawn_mg;
        eg += pawn_eg;
        // Passed-pawn free-stop / safe-stop bonuses: occupancy- and
        // attack-dependent, so they run every evaluation rather than living in
        // the pawn-structure cache. Applied here — immediately after `eval_pawns`
        // and before `eval_piece_activity` — because downstream nonlinear terms
        // (e.g. the mop-up's `(mg+eg)/2` test) read the running totals.
        self.eval_passed_pawn_advance(board, &passed, &mut mg, &mut eg);

        // Lazy eval: once the cheap material + PST + pawn score passes the
        // margin, skip the expensive block (piece activity = mobility / threats /
        // king-safety / hanging / small-terms, plus imbalance). The block can
        // still move the score further than the margin — the king-danger map
        // alone by up to 637 cp — so this is no bound: it stays because
        // evaluating the block above the margin lost about 105 Elo in games,
        // at equal nodes as at equal time. The mop-up still
        // runs, so mating technique (KBNK, KXK) survives a lazy skip. The gate
        // applies in every build, `texel` included, so the tuner traces and
        // fits the function the engine plays: above the gate a position's
        // trace holds only the terms evaluated before it, plus mop-up and
        // tempo. The eval stays a pure function of the position, so the pawn
        // cache and `tests/eval_cache.rs` remain exact.
        let lazy =
            ((mg * phase + eg * (TOTAL_PHASE - phase)) / TOTAL_PHASE).abs() > self.lazy_margin;

        if lazy {
            self.apply_mop_up(board, &mut mg, &mut eg);
        } else {
            self.eval_piece_activity(board, atk, &mut mg, &mut eg, &passed, &pawn_attacks, phase);
            // Mop-up runs after activity and before imbalance here too: its
            // trigger reads the running totals.
            self.apply_mop_up(board, &mut mg, &mut eg);
            self.eval_imbalance(board, &mut mg, &mut eg);
        }

        let tempo_sign = if board.side_to_move() == Color::White {
            1
        } else {
            -1
        };
        mg += tempo_sign * self.params.tempo[0];
        tr_mg!(self, tempo, 0, tempo_sign);

        let mut score = (mg * phase + eg * (TOTAL_PHASE - phase)) / TOTAL_PHASE;
        #[cfg(feature = "texel")]
        {
            // Reconstruct the *linear* tapered score (frozen mop-up / passer
            // proximity constants removed) so it matches `reconstruct()` exactly.
            let (fmg, feg) = {
                let t = self.trace.borrow();
                (t.frozen_mg, t.frozen_eg)
            };
            let lin = ((mg - fmg) * phase + (eg - feg) * (TOTAL_PHASE - phase)) / TOTAL_PHASE;
            self.trace.borrow_mut().raw = lin;
        }
        score = scale_endgame(board, score);
        // No rule-50 damping here: the transposition table stores this eval
        // keyed without the clock, so the search damps it with the current
        // clock instead.
        if board.side_to_move() == Color::White {
            score
        } else {
            -score
        }
    }
}
#[inline(always)]
pub fn piece_value(piece: Piece) -> i32 {
    // Safe indexing — `piece as usize` from a 6-variant enum is provably
    // 0..=5, so LLVM elides the bounds check; identical codegen, no unsafe.
    PIECE_VALUES[piece as usize]
}

#[inline(always)]
fn color_sign(color: Color) -> i32 {
    if color == Color::White { 1 } else { -1 }
}

#[inline(always)]
fn relative_rank(color: Color, sq: Square) -> u8 {
    RELATIVE_RANKS[color as usize][sq.index()]
}

fn forward_square(color: Color, sq: Square) -> Option<Square> {
    match color {
        Color::White => sq.0.checked_add(8).filter(|to| *to < 64).map(Square),
        Color::Black => sq.0.checked_sub(8).map(Square),
    }
}
