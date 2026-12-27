//! What the tables say about a position: its result, and its distance to the
//! next capture or pawn move.
//!
//! A stored result is right only together with the position's captures: where
//! a capture is as good, the generator may have stored anything lower. So a
//! probe searches the captures first, on the caller's board, and reads the
//! table last. Results are numbers from -2 (loss) to 2 (win), 1 and -1 being
//! those that the fifty-move rule turns into draws.
//!
//! The board goes at most seven plies deeper: for a distance a quiet step and
//! then a pawn move, and from there five captures from seven men down to the
//! kings. The board's ring of states has room for that at any ply of a search.

use crate::board::{Board, Move, MoveList, Piece};

use super::table::{Distance, Kind};
use super::{Tablebases, Wdl};

const LOSS: i32 = -2;
const WIN: i32 = 2;

/// A position's result, and what the distance needs to know of how it comes
/// about.
#[derive(Clone, Copy)]
struct Resolved {
    wdl: i32,
    /// A capture that wins is best, or only an en-passant capture is: the
    /// distance is one ply, and the distance table does not know it.
    by_capture: bool,
}

/// The distance of a position whose best move is a capture or a pawn move.
/// Beyond the fifty-move rule's reach it starts from 100.
pub(crate) const fn zeroing_distance(wdl: i32) -> i32 {
    match wdl {
        2 => 1,
        1 => 101,
        -1 => -101,
        -2 => -1,
        _ => 0,
    }
}

impl Tablebases {
    /// The position's result with the fifty-move counter at zero, for the side
    /// to move. `None` without a table for it, and with castling rights.
    pub fn probe_wdl(&self, board: &mut Board) -> Option<Wdl> {
        if !self.covers(board) {
            return None;
        }
        Wdl::from_number(self.result(board)?)
    }

    /// The plies to the next capture or pawn move with best play, for the side
    /// to move: 0 a draw; 1 to 100 a win with the counter at zero, more than
    /// 100 a win that the fifty-move rule takes away; negative the same for a
    /// loss, and -1 also mated. It can be one ply short, since a table may
    /// count in moves.
    pub fn probe_dtz(&self, board: &mut Board) -> Option<i32> {
        if !self.covers(board) {
            return None;
        }
        self.distance(board, true)
    }

    #[inline(always)]
    fn covers(&self, board: &Board) -> bool {
        board.occupied_count() as usize <= self.max_men() && board.castling().0 == 0
    }

    #[inline(always)]
    fn result(&self, board: &mut Board) -> Option<i32> {
        if board.ep_square().is_some() {
            self.resolve(board).map(|resolved| resolved.wdl)
        } else {
            self.search_captures(board, LOSS, WIN)
        }
    }

    /// The result of a position without en passant, by alpha-beta over the
    /// captures and then the table: exact between `alpha` and `beta`, else a
    /// bound.
    fn search_captures(&self, board: &mut Board, mut alpha: i32, beta: i32) -> Option<i32> {
        let mut moves = MoveList::new();
        add_captures(board, &mut moves);
        for &mv in &moves {
            if !board.is_capture(mv) {
                continue;
            }
            board.make_move(mv);
            let reply = self.search_captures(board, -beta, -alpha);
            board.unmake_move(mv);
            let value = -reply?;
            if value > alpha {
                if value >= beta {
                    return Some(value);
                }
                alpha = value;
            }
        }
        self.stored_wdl(board).map(|stored| stored.max(alpha))
    }

    /// The exact result, en passant included, and whether a capture makes it.
    ///
    /// The tables know nothing of the right to take in passing, so those
    /// captures are kept apart from the position without the right. The best
    /// of the two counts, except where the position without the right would
    /// be stalemate: there the capture is forced.
    fn resolve(&self, board: &mut Board) -> Option<Resolved> {
        let mut moves = MoveList::new();
        add_captures(board, &mut moves);
        let mut best_capture = LOSS;
        let mut in_passing = None;
        for &mv in &moves {
            if !board.is_capture(mv) {
                continue;
            }
            let alpha = if mv.is_en_passant() {
                LOSS
            } else {
                best_capture
            };
            board.make_move(mv);
            let reply = self.search_captures(board, -WIN, -alpha);
            board.unmake_move(mv);
            let value = -reply?;
            if value == WIN {
                return Some(Resolved {
                    wdl: WIN,
                    by_capture: true,
                });
            }
            if mv.is_en_passant() {
                in_passing = in_passing.max(Some(value));
            } else {
                best_capture = best_capture.max(value);
            }
        }

        let without = self.stored_wdl(board)?.max(best_capture);
        if let Some(in_passing) = in_passing {
            let forced =
                || without == 0 && !board.is_in_check() && only_moves_are_in_passing(board);
            if in_passing > without || forced() {
                return Some(Resolved {
                    wdl: in_passing,
                    by_capture: true,
                });
            }
            best_capture = best_capture.max(in_passing);
        }
        Some(Resolved {
            wdl: without,
            by_capture: without > 0 && best_capture == without,
        })
    }

    /// The distance of [`Tablebases::probe_dtz`]. `may_step` lets it look one
    /// ply ahead for a table that holds the other side to move only.
    fn distance(&self, board: &mut Board, may_step: bool) -> Option<i32> {
        let Resolved { wdl, by_capture } = self.resolve(board)?;
        let zeroing = zeroing_distance(wdl);
        if wdl == 0 || by_capture {
            return Some(zeroing);
        }

        let mut moves = MoveList::new();
        board.generate_all(&mut moves);
        if wdl > 0 {
            // A pawn move that keeps the result is the shortest way, and the
            // table does not hold it either. One without an answer, a
            // promotion whose table is missing, matters only if no other does.
            let mut unanswered = false;
            for &mv in &moves {
                if board.is_capture(mv) || board.moving_piece(mv) != Piece::Pawn {
                    continue;
                }
                board.make_move(mv);
                let reply = self.result(board);
                board.unmake_move(mv);
                match reply {
                    Some(reply) if -reply == wdl => return Some(zeroing),
                    Some(_) => {}
                    None => unanswered = true,
                }
            }
            if unanswered {
                return None;
            }
        }

        match self.stored_distance(board, wdl)? {
            Distance::Plies(plies) => {
                // The table counts from the zeroing distance on.
                let beyond = zeroing.abs() - 1 + plies;
                Some(beyond * wdl.signum())
            }
            Distance::OtherSide if may_step => self.distance_by_step(board, wdl, &moves),
            Distance::OtherSide => None,
        }
    }

    /// The distance from the replies' distances: the shortest way for the
    /// winning side, the longest for the losing one. Only the moves that do not
    /// zero count: for a win the others were looked at before, and for a loss
    /// they are the shortest, as is being mated.
    fn distance_by_step(&self, board: &mut Board, wdl: i32, moves: &MoveList) -> Option<i32> {
        let mut best = if wdl > 0 {
            None
        } else {
            Some(zeroing_distance(wdl))
        };
        for &mv in moves {
            if board.is_capture(mv) || board.moving_piece(mv) == Piece::Pawn {
                continue;
            }
            board.make_move(mv);
            let after = self.distance_after_quiet(board, false);
            board.unmake_move(mv);
            let after = after?;
            if after.signum() == wdl.signum() {
                best = Some(best.map_or(after, |best| best.min(after)));
            }
        }
        best
    }

    /// The distance from the position before the last move, `board` being the
    /// one after it, for the side that made it. That move did not zero.
    #[inline]
    fn distance_after_quiet(&self, board: &mut Board, may_step: bool) -> Option<i32> {
        if is_mate(board) {
            return Some(1);
        }
        let after = -self.distance(board, may_step)?;
        Some(after + after.signum())
    }

    /// The distance of the move that led to `board`, as [`Tablebases::probe_dtz`]
    /// counts it for the side that made it, from the position before: 1 or 101
    /// for a winning capture or pawn move, and 1 for mate.
    pub fn probe_last_move(&self, board: &mut Board) -> Option<i32> {
        if !self.covers(board) {
            return None;
        }
        if board.halfmove_clock() == 0 {
            // Mate needs no table, and a promotion's can be missing.
            self.result(board)
                .map(|reply| zeroing_distance(-reply))
                .or_else(|| is_mate(board).then_some(1))
        } else {
            self.distance_after_quiet(board, true)
        }
    }

    #[inline]
    fn stored_wdl(&self, board: &Board) -> Option<i32> {
        if board.occupied_count() == 2 {
            return Some(0);
        }
        let (entry, black_is_strong) = self.find(board.material().key())?;
        let open = self.table(entry, Kind::Wdl)?;
        open.table.wdl(&open.data, board, black_is_strong)
    }

    fn stored_distance(&self, board: &Board, wdl: i32) -> Option<Distance> {
        let (entry, black_is_strong) = self.find(board.material().key())?;
        let open = self.table(entry, Kind::Dtz)?;
        open.table.distance(&open.data, board, black_is_strong, wdl)
    }
}

/// Appends the legal captures, among a few other moves.
#[inline(always)]
fn add_captures(board: &Board, moves: &mut MoveList) {
    if board.is_in_check() {
        board.generate_evasions(moves);
    } else {
        board.generate_captures(moves);
    }
}

#[inline(always)]
fn is_mate(board: &Board) -> bool {
    board.is_in_check() && !board.has_legal_move()
}

/// Whether every legal move takes in passing.
fn only_moves_are_in_passing(board: &Board) -> bool {
    let mut moves = MoveList::new();
    board.generate_all(&mut moves);
    moves.iter().copied().all(Move::is_en_passant)
}

#[cfg(test)]
mod tests;
