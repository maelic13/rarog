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
//! Equal scores keep the order of generation, and the quiets below the sort's
//! limit keep a permutation of it, so the generator's order is part of the
//! picker's contract.

use crate::board::{AttackedBy, Bitboard, FixedList, Move, MoveList};

use super::history::{
    ButterflyHistory, CapturePieceToHistory, LOW_PLY_HISTORY_SIZE, LowPlyHistory, PieceToHistory,
    SharedHistories,
};
use super::params::P;
use super::position::{BISHOP, KING, KNIGHT, Position, QUEEN, ROOK, type_of};
#[cfg(feature = "search-record")]
use super::record::Kept;
use super::tt::prefetch;
use super::types::{Depth, MAX_MOVES, PIECE_VALUE};

/// A generated move and its ordering score, in one word: the score in the
/// high half; below it how early the move was generated, so that the words of
/// one list all differ and compare as the list is ordered, best first and
/// equal scores as generated; and the move in the lowest 16 bits.
#[derive(Copy, Clone, Debug)]
#[repr(transparent)]
pub struct ScoredMove(i64);

impl ScoredMove {
    #[inline(always)]
    pub fn new(mv: Move, score: i32, index: u16) -> Self {
        Self(Self::threshold(score) | i64::from(!index) << 16 | i64::from(mv.0))
    }

    /// The word below which every move scores less than `score`, and from
    /// which on none does.
    #[inline(always)]
    const fn threshold(score: i32) -> i64 {
        (score as i64) << 32
    }

    #[inline(always)]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the move is the low 16 bits"
    )]
    pub const fn mv(self) -> Move {
        Move(self.0 as u16)
    }

    #[inline(always)]
    pub const fn score(self) -> i32 {
        (self.0 >> 32) as i32
    }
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

/// Which list one generation pass produces and how it is scored, a constant
/// parameter of [`MovePicker::fill_list`].
type GenType = u8;
const CAPTURES: GenType = 0;
const QUIETS: GenType = 1;
const EVASIONS: GenType = 2;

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
    let to = m.to_sq();
    (
        pos.moved_man(m),
        to.index(),
        usize::from(threats.contains(to)),
        type_of(pos.man_on(to)),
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
    moves: FixedList<ScoredMove, MAX_MOVES>,
    /// The lists as scored, kept for the recorder when a node asks.
    #[cfg(feature = "search-record")]
    kept: Option<Box<Kept>>,
}

/// Sorts the moves of at least `limit` to the front, best first, equal
/// scores in the order generated; the others keep a permutation of their
/// order.
#[inline(always)]
fn partial_sort(moves: &mut [ScoredMove], limit: i32) {
    let mut end = moves.len();
    if limit != i32::MIN {
        // Each move that stays in front changes places with the first one
        // that does not.
        let limit = ScoredMove::threshold(limit);
        end = 0;
        for p in 0..moves.len() {
            let mv = moves[p];
            if mv.0 >= limit {
                moves[p] = moves[end];
                moves[end] = mv;
                end += 1;
            }
        }
    }
    sort(&mut moves[..end]);
}

/// Sorts moves of one generation, best first.
#[inline(always)]
fn sort(moves: &mut [ScoredMove]) {
    const FEW: usize = 6;
    const MANY: usize = 64;
    let n = moves.len();
    if n > FEW && n <= MANY {
        // Each move's place is the number of better ones, counted four at a
        // time. An insertion sort does less work and loses more to branches
        // no predictor learns.
        let mut words = [i64::MIN; MANY];
        for (word, mv) in words.iter_mut().zip(&*moves) {
            *word = mv.0;
        }
        let (fours, _) = words[..n.next_multiple_of(4)].as_chunks::<4>();
        for &word in &words[..n] {
            let mut better = [0; 4];
            for four in fours {
                for (count, &other) in better.iter_mut().zip(four) {
                    *count += i64::from(other > word);
                }
            }
            moves[crate::infra::index(better.iter().sum::<i64>().cast_unsigned())] =
                ScoredMove(word);
        }
        return;
    }
    for p in 1..n {
        let mv = moves[p];
        let mut q = p;
        while q != 0 && moves[q - 1].0 < mv.0 {
            moves[q] = moves[q - 1];
            q -= 1;
        }
        moves[q] = mv;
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
            #[cfg(feature = "search-record")]
            kept: None,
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
            #[cfg(feature = "search-record")]
            kept: None,
        }
    }

    /// Generates one list at `self.cur`, over the moves from there on, scores
    /// it and sorts it down to `limit`.
    ///
    /// Out of line, one copy a list, so that handing out a move already
    /// sorted, which most calls do, saves no registers for this.
    #[inline(never)]
    fn fill_list<const KIND: GenType>(&mut self, limit: i32, pos: &Position, t: &PickerTables<'_>) {
        self.end_cur = self.generate_and_score::<KIND>(pos, t);
        partial_sort(
            &mut self.moves.as_mut_slice()[self.cur..self.end_cur],
            limit,
        );
        #[cfg(feature = "search-record")]
        if let Some(kept) = self.kept.as_deref_mut() {
            let list = self.moves.as_slice()[self.cur..self.end_cur]
                .iter()
                .map(|e| (e.mv(), e.score()));
            match KIND {
                QUIETS => {
                    kept.quiets.extend(list);
                    kept.quiets_made = true;
                }
                CAPTURES => {
                    kept.captures.extend(list);
                    kept.captures_made = true;
                }
                _ => {
                    let (captures, quiets): (Vec<_>, Vec<_>) =
                        list.partition(|e| pos.capture_stage(e.0));
                    kept.captures.extend(captures);
                    kept.quiets.extend(quiets);
                    kept.captures_made = true;
                    kept.quiets_made = true;
                }
            }
        }
    }

    /// Keeps the lists scored from here on.
    #[cfg(feature = "search-record")]
    pub fn record_lists(&mut self) {
        self.kept = Some(Box::default());
    }

    #[cfg(feature = "search-record")]
    pub fn record_kept(&self) -> Option<&Kept> {
        self.kept.as_deref()
    }

    #[cfg(feature = "search-record")]
    pub fn record_table_move(&self) -> Move {
        self.tt_move
    }

    /// The score `m` was handed out with; none for the table's move.
    #[cfg(feature = "search-record")]
    pub fn record_score(&self, m: Move) -> Option<i32> {
        let e = self.moves.as_slice().get(self.cur.checked_sub(1)?)?;
        (e.mv() == m).then(|| e.score())
    }

    /// The quiets as a picker here would score them now, without touching
    /// this one.
    #[cfg(feature = "search-record")]
    pub fn record_quiets(&self, pos: &Position, t: &PickerTables<'_>) -> Vec<(Move, i32)> {
        if pos.checkers().any() {
            return self.record_list::<EVASIONS>(i32::MIN, pos, t, |m| !pos.capture_stage(m));
        }
        let limit = P.mp_quiet_sort_limit() * self.depth;
        self.record_list::<QUIETS>(limit, pos, t, |_| true)
    }

    /// The captures, the same way.
    #[cfg(feature = "search-record")]
    pub fn record_captures(&self, pos: &Position, t: &PickerTables<'_>) -> Vec<(Move, i32)> {
        if pos.checkers().any() {
            return self.record_list::<EVASIONS>(i32::MIN, pos, t, |m| pos.capture_stage(m));
        }
        self.record_list::<CAPTURES>(i32::MIN, pos, t, |_| true)
    }

    #[cfg(feature = "search-record")]
    fn record_list<const KIND: GenType>(
        &self,
        limit: i32,
        pos: &Position,
        t: &PickerTables<'_>,
        wanted: impl Fn(Move) -> bool,
    ) -> Vec<(Move, i32)> {
        let mut other = Self::new(
            pos,
            Move::NULL,
            false,
            self.depth,
            self.continuation_history,
            self.ply,
        );
        let end = other.generate_and_score::<KIND>(pos, t);
        partial_sort(&mut other.moves.as_mut_slice()[..end], limit);
        other.moves.as_slice()[..end]
            .iter()
            .filter(|e| wanted(e.mv()))
            .map(|e| (e.mv(), e.score()))
            .collect()
    }

    /// Generates and scores [`Self::fill_list`]'s list, and returns its end.
    #[inline(always)]
    fn generate_and_score<const KIND: GenType>(
        &mut self,
        pos: &Position,
        t: &PickerTables<'_>,
    ) -> usize {
        let us = pos.side_to_move();

        let mut threat_by_lesser = [Bitboard::EMPTY; KING + 1];
        if KIND == QUIETS {
            threat_by_lesser[KNIGHT] = pos.attacked(AttackedBy::Pawns);
            threat_by_lesser[BISHOP] = threat_by_lesser[KNIGHT];
            threat_by_lesser[ROOK] = pos.attacked(AttackedBy::MinorsOrLess);
            threat_by_lesser[QUEEN] = pos.attacked(AttackedBy::RooksOrLess);
        }

        let pawn_hist = if KIND == QUIETS {
            let pawn_hist = t.shared.pawn_entry(pos.pawn_key());
            // The table is far larger than the cache, and our men's rows are
            // sure to be read: they load while the moves are generated.
            for row in &pawn_hist[us as usize * 8 + 1..][..KING] {
                prefetch(&row[0]);
                prefetch(&row[32]);
            }
            Some(pawn_hist)
        } else {
            None
        };

        let mut ml = MoveList::new();
        match KIND {
            CAPTURES => pos.generate_captures(&mut ml),
            QUIETS => pos.generate_quiets(&mut ml),
            _ => pos.generate_evasions(&mut ml),
        }

        let threats = if KIND == CAPTURES && !ml.is_empty() {
            pos.attacked(AttackedBy::Anything)
        } else {
            Bitboard::EMPTY
        };

        let check_squares = (KIND == QUIETS).then(|| pos.board().check_squares());
        let main_hist = &t.main_history[us as usize];
        let ch = &self.continuation_history;
        let ply = crate::infra::to_usize(self.ply);
        let lph = if KIND == QUIETS && ply < LOW_PLY_HISTORY_SIZE {
            Some(&t.low_ply_history[ply])
        } else {
            None
        };

        self.moves.truncate(self.cur);
        let mut index = 0;
        self.moves.extend_from(ml.as_slice(), |m| {
            let from = m.from_sq();
            let to = m.to_sq();
            let pc = pos.moved_man(m);
            let pt = type_of(pc);
            let captured_piece = pos.man_on(to);

            let value = match KIND {
                CAPTURES => {
                    let (a, b, c, d) = capture_index(pos, m, threats);
                    t.capture_history[a][b][c][d].get()
                        + P.mp_capture_mvv() * PIECE_VALUE[captured_piece]
                }
                QUIETS => {
                    let raw = m.index();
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

                    if check_squares.is_some_and(|from| from[pt].get().contains(to))
                        && pos.see_ge(m, P.mp_check_see())
                    {
                        value += P.mp_check_bonus();
                    }
                    value
                }
                _ => {
                    if pos.capture_stage(m) {
                        PIECE_VALUE[captured_piece] + (1 << 28)
                    } else {
                        main_hist[m.index()].get() + ch[0][pc][to.index()].get()
                    }
                }
            };
            index += 1;
            ScoredMove::new(m, value, index)
        });
        self.moves.len()
    }

    /// The next move of `[cur, end_cur)` other than the transposition move
    /// that `filter` accepts; `filter` may set the move aside.
    #[inline(always)]
    fn select(&mut self, mut filter: impl FnMut(&mut Self) -> bool) -> Move {
        while self.cur < self.end_cur {
            if self.moves.as_slice()[self.cur].mv() != self.tt_move && filter(self) {
                let m = self.moves.as_slice()[self.cur].mv();
                self.cur += 1;
                return m;
            }
            self.cur += 1;
        }
        Move::NULL
    }

    /// The next move, or `Move::NULL` when none is left. Small, since
    /// [`Self::fill_list`] is out of line, so the search takes it in.
    #[inline(always)]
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
                    if self.first_stage == Stage::Evasion {
                        self.fill_list::<EVASIONS>(i32::MIN, pos, t);
                    } else {
                        self.fill_list::<CAPTURES>(i32::MIN, pos, t);
                    }
                    self.stage = self.first_stage;
                }
                Stage::GoodCapture => {
                    let m = self.select(|mp| {
                        let e = mp.moves.as_slice()[mp.cur];
                        if pos.see_ge(e.mv(), -e.score() / P.mp_good_capture_see_div()) {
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
                        self.fill_list::<QUIETS>(P.mp_quiet_sort_limit() * self.depth, pos, t);
                        self.stage = Stage::GoodQuiet;
                    }
                }
                Stage::GoodQuiet => {
                    let m = self.select(|mp| {
                        let e = mp.moves.as_slice()[mp.cur];
                        if e.score() > good_quiet_threshold {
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
                    return self
                        .select(|mp| pos.see_ge(mp.moves.as_slice()[mp.cur].mv(), threshold));
                }
            }
        }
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
