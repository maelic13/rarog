//! The move picker: hands the search one legal move at a time, the ones
//! most likely to cut first.
//!
//! The picker generates lazily, by stage: the transposition move; captures,
//! scored by their history and victim and fully sorted, emitted while their
//! exchange holds and set aside otherwise; quiets, scored by the histories
//! and sorted down to a depth-dependent limit, emitted while their score is
//! good and set aside otherwise; then everything set aside. In check one
//! list of evasions; in quiescence the captures only (or the evasions); in
//! ProbCut the captures whose exchange clears a threshold.
//!
//! The sort is a stable insertion sort of the part above its limit; the rest
//! keeps a permutation of the generation order, so the generator's order is
//! part of the picker's contract.

use crate::board::{Bitboard, FixedList, Move, MoveList};

use super::history::{
    ButterflyHistory, CapturePieceToHistory, LOW_PLY_HISTORY_SIZE, LowPlyHistory, PieceToHistory,
    SharedHistories,
};
use super::params::P;
use super::position::{
    ALL_PIECES, BISHOP, KING, KNIGHT, PAWN, Position, QUEEN, ROOK, sf_raw, sf_to, type_of,
};
use super::types::{Depth, MAX_MOVES, PIECE_VALUE};

/// A generated move and its ordering score.
#[derive(Copy, Clone, Debug, Default)]
pub struct ExtMove {
    pub mv: Move,
    pub value: i32,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Stage {
    Tt,
    InitFirst,
    GoodCapture,
    GoodQuiet,
    BadMoves,
    QSearch,
    Evasion,
    ProbCut,
}

/// Which list one generation pass produces and how it is scored.
#[derive(Copy, Clone, PartialEq, Eq)]
enum GenType {
    Captures,
    Quiets,
    Evasions,
}

/// The thread's own tables the picker reads, borrowed for one call: the
/// search updates them between calls, and a later stage scores with their
/// state at that moment.
pub struct PickerTables<'a> {
    pub main_history: &'a ButterflyHistory,
    pub low_ply_history: &'a LowPlyHistory,
    pub capture_history: &'a CapturePieceToHistory,
    pub shared: &'a SharedHistories,
}

/// The capture history entry of a move: `[moved piece][to][to is
/// threatened][captured type]`, read in the position before the move.
#[inline(always)]
pub fn capture_index(pos: &Position, m: Move, threats: Bitboard) -> (usize, usize, usize, usize) {
    let to = sf_to(m);
    (
        pos.moved_piece(m),
        to.index(),
        usize::from(threats.contains(to)),
        type_of(pos.piece_on(to)),
    )
}

pub struct MovePicker<'h> {
    tt_move: Move,
    cur: usize,
    end_cur: usize,
    end_bad_captures: usize,
    end_bad_moves: usize,
    stage: Stage,
    first_stage: Stage,
    threshold: i32,
    depth: Depth,
    ply: i32,
    skip_quiets: bool,
    /// The continuation histories of the six plies before, nearest first.
    continuation_history: [&'h PieceToHistory; 6],
    /// The generated moves; nothing is written before generation, so a
    /// picker costs no clearing of its buffer.
    moves: FixedList<ExtMove, MAX_MOVES>,
}

/// Indexed access to a run of scored moves: a slice, or a window of the
/// picker's buffer.
trait Slots {
    fn get(&self, i: usize) -> ExtMove;
    fn set(&mut self, i: usize, e: ExtMove);
}

#[cfg(test)]
impl Slots for [ExtMove] {
    #[inline(always)]
    fn get(&self, i: usize) -> ExtMove {
        self[i]
    }

    #[inline(always)]
    fn set(&mut self, i: usize, e: ExtMove) {
        self[i] = e;
    }
}

/// The picker's moves from `start` on.
struct Window<'a> {
    moves: &'a mut FixedList<ExtMove, MAX_MOVES>,
    start: usize,
}

impl Slots for Window<'_> {
    #[inline(always)]
    fn get(&self, i: usize) -> ExtMove {
        self.moves.as_slice()[self.start + i]
    }

    #[inline(always)]
    fn set(&mut self, i: usize, e: ExtMove) {
        self.moves.set(self.start + i, e);
    }
}

/// Sorts the moves of at least `limit` to the front, best first, equal
/// values in the order met; the others keep a permutation of their order.
#[cfg(test)]
pub fn partial_insertion_sort(moves: &mut [ExtMove], limit: i32) {
    let len = moves.len();
    sort_slots(moves, len, limit);
}

/// Sorts the first `len` moves of `moves` with at least `limit` to the
/// front, best first, equal values in the order met; the others keep a
/// permutation of their order.
#[inline(always)]
fn sort_slots<S: Slots + ?Sized>(moves: &mut S, len: usize, limit: i32) {
    if len <= 1 {
        return;
    }
    let mut sorted_end = 0;
    for p in 0..len {
        let tmp = moves.get(p);
        if tmp.value >= limit {
            moves.set(p, moves.get(sorted_end));
            let mut q = sorted_end;
            sorted_end += 1;
            while q != 0 && moves.get(q - 1).value < tmp.value {
                moves.set(q, moves.get(q - 1));
                q -= 1;
            }
            moves.set(q, tmp);
        }
    }
}

impl<'h> MovePicker<'h> {
    /// The picker of the main search (`depth > 0`) and of quiescence;
    /// `tt_legal` says whether `ttm` is legal here.
    pub fn new(
        pos: &Position,
        ttm: Move,
        tt_legal: bool,
        depth: Depth,
        continuation_history: [&'h PieceToHistory; 6],
        ply: i32,
    ) -> Self {
        let first_stage = if pos.checkers().any() {
            Stage::Evasion
        } else if depth > 0 {
            Stage::GoodCapture
        } else {
            Stage::QSearch
        };
        let stage = if !ttm.is_null() && tt_legal {
            Stage::Tt
        } else {
            Stage::InitFirst
        };
        Self {
            tt_move: ttm,
            cur: 0,
            end_cur: 0,
            end_bad_captures: 0,
            end_bad_moves: 0,
            stage,
            first_stage,
            threshold: 0,
            depth,
            ply,
            skip_quiets: false,
            continuation_history,
            moves: FixedList::new(),
        }
    }

    /// The ProbCut picker: captures whose exchange is at least `threshold`;
    /// `tt_legal` says whether `ttm` is legal here.
    pub fn new_probcut(
        pos: &Position,
        ttm: Move,
        tt_legal: bool,
        threshold: i32,
        continuation_history: [&'h PieceToHistory; 6],
    ) -> Self {
        debug_assert!(pos.checkers().is_empty());
        let stage = if !ttm.is_null() && pos.capture_stage(ttm) && tt_legal {
            Stage::Tt
        } else {
            Stage::InitFirst
        };
        Self {
            tt_move: ttm,
            cur: 0,
            end_cur: 0,
            end_bad_captures: 0,
            end_bad_moves: 0,
            stage,
            first_stage: Stage::ProbCut,
            threshold,
            depth: 0,
            ply: 0,
            skip_quiets: false,
            continuation_history,
            moves: FixedList::new(),
        }
    }

    /// Generates one list at `self.cur`, over the moves from there on,
    /// scores it, and returns its end.
    fn generate_and_score(&mut self, kind: GenType, pos: &Position, t: &PickerTables<'_>) -> usize {
        let us = pos.side_to_move();

        let mut threat_by_lesser = [Bitboard::EMPTY; KING + 1];
        if kind == GenType::Quiets {
            threat_by_lesser[PAWN] = Bitboard::EMPTY;
            threat_by_lesser[KNIGHT] = pos.threats_by(PAWN);
            threat_by_lesser[BISHOP] = threat_by_lesser[KNIGHT];
            threat_by_lesser[ROOK] =
                pos.threats_by(KNIGHT) | pos.threats_by(BISHOP) | threat_by_lesser[KNIGHT];
            threat_by_lesser[QUEEN] = pos.threats_by(ROOK) | threat_by_lesser[ROOK];
            threat_by_lesser[KING] = Bitboard::EMPTY;
        }

        let mut ml = MoveList::new();
        match kind {
            GenType::Captures => pos.generate_captures(&mut ml),
            GenType::Quiets => pos.generate_quiets(&mut ml),
            GenType::Evasions => pos.generate_evasions(&mut ml),
        }

        let threats = if kind == GenType::Captures && !ml.is_empty() {
            pos.threats_by(ALL_PIECES)
        } else {
            Bitboard::EMPTY
        };

        let main_hist = &t.main_history[us as usize];
        let pawn_hist = if kind == GenType::Quiets {
            Some(t.shared.pawn_entry(pos.pawn_key()))
        } else {
            None
        };
        let ch = &self.continuation_history;
        let ply = crate::infra::to_usize(self.ply);
        let lph = if kind == GenType::Quiets && ply < LOW_PLY_HISTORY_SIZE {
            Some(&t.low_ply_history[ply])
        } else {
            None
        };

        self.moves.truncate(self.cur);
        for &m in ml.iter() {
            let from = m.from_sq();
            let to = sf_to(m);
            let pc = pos.moved_piece(m);
            let pt = type_of(pc);
            let captured_piece = pos.piece_on(to);

            let value = match kind {
                GenType::Captures => {
                    let (a, b, c, d) = capture_index(pos, m, threats);
                    t.capture_history[a][b][c][d].get()
                        + P.mp_capture_mvv() * PIECE_VALUE[captured_piece]
                }
                GenType::Quiets => {
                    let raw = sf_raw(m);
                    let toi = to.index();
                    let mut value = P.mp_main_hist() * main_hist[raw].get();
                    if let Some(pawn_hist) = pawn_hist {
                        value += P.mp_pawn_hist() * pawn_hist[pc][toi].get();
                    }
                    value += ch[0][pc][toi].get();
                    value += ch[1][pc][toi].get();
                    value += ch[2][pc][toi].get();
                    value += ch[3][pc][toi].get();
                    value += ch[5][pc][toi].get();

                    let v = P.mp_threat()
                        * (i32::from(threat_by_lesser[pt].contains(from))
                            - i32::from(threat_by_lesser[pt].contains(to)));
                    value += PIECE_VALUE[pt] * v;

                    if let Some(lph) = lph {
                        value += P.mp_low_ply() * lph[raw].get() / (1 + self.ply);
                    }

                    if pos.check_squares(pt).contains(to) && pos.see_ge(m, P.mp_check_see()) {
                        value += P.mp_check_bonus();
                    }
                    value
                }
                GenType::Evasions => {
                    if pos.capture_stage(m) {
                        PIECE_VALUE[captured_piece] + (1 << 28)
                    } else {
                        main_hist[sf_raw(m)].get() + ch[0][pc][to.index()].get()
                    }
                }
            };
            self.moves.push(ExtMove { mv: m, value });
        }
        self.moves.len()
    }

    /// The next move of `[cur, end_cur)` other than the transposition move
    /// that `filter` accepts; `filter` may set the move aside.
    #[inline(always)]
    fn select(&mut self, mut filter: impl FnMut(&mut Self) -> bool) -> Move {
        while self.cur < self.end_cur {
            if self.moves.as_slice()[self.cur].mv != self.tt_move && filter(self) {
                let m = self.moves.as_slice()[self.cur].mv;
                self.cur += 1;
                return m;
            }
            self.cur += 1;
        }
        Move::NULL
    }

    /// The next move, or `Move::NULL` when none is left.
    pub fn next_move(&mut self, pos: &Position, t: &PickerTables<'_>) -> Move {
        let good_quiet_threshold = P.mp_good_quiet_threshold();
        loop {
            match self.stage {
                Stage::Tt => {
                    self.stage = Stage::InitFirst;
                    return self.tt_move;
                }
                Stage::InitFirst => {
                    self.cur = 0;
                    self.end_bad_moves = 0;
                    self.end_cur = if self.first_stage == Stage::Evasion {
                        self.generate_and_score(GenType::Evasions, pos, t)
                    } else {
                        self.generate_and_score(GenType::Captures, pos, t)
                    };
                    self.sort_from_cur(i32::MIN);
                    self.stage = self.first_stage;
                }
                Stage::GoodCapture => {
                    let m = self.select(|mp| {
                        let e = mp.moves.as_slice()[mp.cur];
                        if pos.see_ge(e.mv, -e.value / P.mp_good_capture_see_div()) {
                            return true;
                        }
                        mp.moves.set(mp.end_bad_moves, e);
                        mp.end_bad_moves += 1;
                        false
                    });
                    if !m.is_null() {
                        return m;
                    }
                    self.end_bad_captures = self.end_bad_moves;
                    if self.skip_quiets {
                        self.start_bad_moves();
                    } else {
                        self.cur = self.end_bad_moves;
                        self.end_cur = self.generate_and_score(GenType::Quiets, pos, t);
                        self.sort_from_cur(P.mp_quiet_sort_limit() * self.depth);
                        self.stage = Stage::GoodQuiet;
                    }
                }
                Stage::GoodQuiet => {
                    let m = self.select(|mp| {
                        let e = mp.moves.as_slice()[mp.cur];
                        if e.value > good_quiet_threshold {
                            return true;
                        }
                        mp.moves.set(mp.end_bad_moves, e);
                        mp.end_bad_moves += 1;
                        false
                    });
                    if !m.is_null() {
                        return m;
                    }
                    self.start_bad_moves();
                }
                Stage::BadMoves | Stage::QSearch | Stage::Evasion => {
                    return self.select(|_| true);
                }
                Stage::ProbCut => {
                    let threshold = self.threshold;
                    return self.select(|mp| pos.see_ge(mp.moves.as_slice()[mp.cur].mv, threshold));
                }
            }
        }
    }

    /// Sorts `[cur, end_cur)` by [`sort_slots`].
    fn sort_from_cur(&mut self, limit: i32) {
        let len = self.end_cur - self.cur;
        let mut window = Window {
            moves: &mut self.moves,
            start: self.cur,
        };
        sort_slots(&mut window, len, limit);
    }

    /// Points the picker at the moves set aside: bad captures, then bad
    /// quiets.
    fn start_bad_moves(&mut self) {
        self.cur = 0;
        self.end_cur = self.end_bad_moves;
        self.stage = Stage::BadMoves;
    }

    /// Emits no more quiet moves: the remaining good ones and every bad one
    /// are dropped.
    pub fn skip_quiet_moves(&mut self) {
        self.skip_quiets = true;
        if self.stage == Stage::BadMoves || self.stage == Stage::GoodQuiet {
            self.end_bad_moves = self.end_bad_captures;
            self.end_cur = self.end_bad_captures;
        }
    }
}

#[cfg(test)]
mod tests;
