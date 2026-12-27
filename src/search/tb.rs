//! Tablebases in the search, through the engine's Syzygy layer: the ranking
//! of the root moves (`rank_root_moves`, by DTZ and failing that by WDL), the
//! WDL probe inside the tree, and the walk that extends a tablebase variation
//! for display (`syzygy_extend_pv`).

use std::sync::atomic::Ordering;

use crate::board::{Color, Move, MoveList};
use crate::search::options::SyzygyOptions;
use crate::syzygy::{Tablebases, Wdl};

use super::position::Position;
use super::search::{NON_PV, Search};
use super::timeman::{LimitsType, TimePoint, now};
use super::tt::TTWriter;
use super::types::{
    Bound, Depth, MAX_PLY, PAWN_VALUE, VALUE_DRAW, VALUE_INFINITE, VALUE_MATE, VALUE_NONE,
    VALUE_TB, Value, is_mate, is_mated, value_to_tt,
};
use super::worker::{RootMove, TbConfig};

/// The tablebase options the search reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TbOptions {
    /// `Syzygy50MoveRule`.
    pub use_rule50: bool,
    /// `SyzygyProbeDepth`.
    pub probe_depth: Depth,
    /// `SyzygyProbeLimit`.
    pub probe_limit: i32,
}

impl TbOptions {
    pub fn of(options: &SyzygyOptions) -> Self {
        Self {
            use_rule50: options.fifty_move_rule,
            probe_depth: options.probe_depth,
            probe_limit: i32::try_from(options.probe_limit).unwrap_or(i32::MAX),
        }
    }
}

/// Twice the largest DTZ the tables hold: the root ranking's scale.
const MAX_DTZ: i32 = 1 << 18;

/// A WDL result as a number, from -2 (loss) to 2 (win).
fn wdl_score(wdl: Wdl) -> i32 {
    match wdl {
        Wdl::Loss => -2,
        Wdl::BlessedLoss => -1,
        Wdl::Draw => 0,
        Wdl::CursedWin => 1,
        Wdl::Win => 2,
    }
}

/// The value shown for a root move's WDL, from loss to win.
const WDL_TO_VALUE: [Value; 5] = [
    -VALUE_MATE + MAX_PLY + 1,
    VALUE_DRAW - 2,
    VALUE_DRAW,
    VALUE_DRAW + 2,
    VALUE_MATE - MAX_PLY - 1,
];

fn piece_count(pos: &Position) -> i32 {
    crate::infra::to_i32(pos.occupied().count())
}

fn can_castle(pos: &Position) -> bool {
    pos.board().castling().0 != 0
}

/// Makes `m` on `pos` with its check status.
fn do_move(pos: &mut Position, m: Move) {
    pos.do_move(m, |_| ());
}

/// Every legal move with its distance to zeroing counted from the root, from
/// the root side's view: positive a win, negative a loss, 0 a draw; a mating
/// move 1. `None` when a probe fails. The game history is not read: a move into
/// a repetition keeps its table distance.
fn root_distances(tables: &Tablebases, pos: &mut Position) -> Option<Vec<(Move, i32)>> {
    let mut list = MoveList::new();
    pos.generate_all(&mut list);
    let mut distances = Vec::with_capacity(list.len());
    for &m in &list {
        do_move(pos, m);
        let distance = tables.probe_last_move(pos.board_mut());
        pos.undo_move(m);
        distances.push((m, distance?));
    }
    Some(distances)
}

/// Ranks the root moves by DTZ. False when a probe fails or `time_abort`
/// says so.
fn root_probe(
    tables: &Tablebases,
    pos: &mut Position,
    root_moves: &mut [RootMove],
    rule50: bool,
    rank_dtz: bool,
    time_abort: &dyn Fn() -> bool,
) -> bool {
    let Some(dtzs) = root_distances(tables, pos) else {
        return false;
    };

    let cnt50 = pos.rule50_count();

    let rep = pos.board().has_repetition_since_zeroing();

    let bound = if rule50 { MAX_DTZ / 2 - 100 } else { 1 };

    for m in root_moves.iter_mut() {
        let mv = m.pv[0];
        let Some(&(_, table_dtz)) = dtzs.iter().find(|(probed, _)| *probed == mv) else {
            return false;
        };
        do_move(pos, mv);

        // A move into a draw by repetition or the 50-move rule has dtz zero;
        // a zeroing move's distance is the table's.
        let dtz = if pos.rule50_count() != 0 && ((rule50 && pos.is_draw(1)) || pos.is_repetition(1))
        {
            0
        } else {
            table_dtz
        };

        pos.undo_move(mv);

        if time_abort() {
            return false;
        }

        // Certain wins rank alike, and so do certain losses. Where the
        // fifty-move rule may save the loser, a quicker win ranks higher and so
        // does a slower loss.
        let r = if dtz > 0 {
            if dtz + cnt50 <= 99 && !rep {
                MAX_DTZ - if rank_dtz { dtz } else { 0 }
            } else {
                MAX_DTZ / 2 - (dtz + cnt50)
            }
        } else if dtz < 0 {
            if -dtz * 2 + cnt50 < 100 {
                -MAX_DTZ - if rank_dtz { dtz } else { 0 }
            } else {
                -MAX_DTZ / 2 + (-dtz + cnt50)
            }
        } else {
            0
        };
        m.tb_rank = r;

        // The score shown: a win or a loss when the rule cannot interfere,
        // otherwise a fraction of a pawn that grows as it gets close to one.
        m.tb_score = if r >= bound {
            VALUE_MATE - MAX_PLY - 1
        } else if r > 0 {
            (3.max(r - (MAX_DTZ / 2 - 200)) * PAWN_VALUE) / 200
        } else if r == 0 {
            VALUE_DRAW
        } else if r > -bound {
            ((-3).min(r + (MAX_DTZ / 2 - 200)) * PAWN_VALUE) / 200
        } else {
            -VALUE_MATE + MAX_PLY + 1
        };
    }

    true
}

/// Ranks the root moves by WDL, when DTZ tables are missing.
fn root_probe_wdl(
    tables: &Tablebases,
    pos: &mut Position,
    root_moves: &mut [RootMove],
    rule50: bool,
) -> bool {
    const WDL_TO_RANK: [i32; 5] = [-MAX_DTZ, -MAX_DTZ + 101, 0, MAX_DTZ - 101, MAX_DTZ];

    for m in root_moves.iter_mut() {
        let mv = m.pv[0];
        do_move(pos, mv);
        let wdl = if pos.is_draw(1) {
            Some(0)
        } else {
            tables.probe_wdl(pos.board_mut()).map(|w| -wdl_score(w))
        };
        pos.undo_move(mv);

        let Some(mut wdl) = wdl else {
            return false;
        };

        let slot = |wdl: i32| usize::try_from(wdl + 2).unwrap_or(2);
        m.tb_rank = WDL_TO_RANK[slot(wdl)];

        if !rule50 {
            wdl = wdl.signum() * 2;
        }
        m.tb_score = WDL_TO_VALUE[slot(wdl)];
    }

    true
}

/// With the root in the tables, ranks the root moves best first, stably, and
/// switches the in-search probes off when DTZ ranked them or the root is not
/// won.
pub fn rank_root_moves(
    options: &TbOptions,
    tables: &Tablebases,
    pos: &mut Position,
    root_moves: &mut [RootMove],
    rank_dtz: bool,
    time_abort: &dyn Fn() -> bool,
) -> TbConfig {
    let mut config = TbConfig::default();

    if root_moves.is_empty() {
        return config;
    }

    config.root_in_tb = false;
    config.use_rule50 = options.use_rule50;
    config.probe_depth = options.probe_depth;
    config.cardinality = options.probe_limit;

    let mut dtz_available = true;

    // With a limit above the largest table loaded, every table is probed at any
    // depth.
    let max_cardinality = i32::try_from(tables.max_men()).unwrap_or(0);
    if config.cardinality > max_cardinality {
        config.cardinality = max_cardinality;
        config.probe_depth = 0;
    }

    if config.cardinality >= piece_count(pos) && !can_castle(pos) {
        // Where DTZ is the distance to mate, it ranks the wins as well.
        let rank_dtz = rank_dtz || pos.board().dtz_is_dtm();

        config.root_in_tb = root_probe(
            tables,
            pos,
            root_moves,
            options.use_rule50,
            rank_dtz,
            time_abort,
        );

        if !config.root_in_tb && !time_abort() {
            // No DTZ: WDL still tells the wins from the draws.
            dtz_available = false;
            config.root_in_tb = root_probe_wdl(tables, pos, root_moves, options.use_rule50);
        }
    }

    if config.root_in_tb {
        root_moves.sort_by_key(|m| std::cmp::Reverse(m.tb_rank));

        // The ranking already plays the ending, except for a win ranked by WDL
        // alone, where the search has to find the way.
        if dtz_available || root_moves[0].tb_score <= VALUE_DRAW {
            config.cardinality = 0;
        }
    } else {
        // A probe that failed may have ranked some of them.
        for m in root_moves.iter_mut() {
            m.tb_rank = 0;
        }
    }

    config
}

/// What the in-search probe decided.
pub enum TbProbe {
    /// The node's value: the probe's result cuts.
    Cutoff(Value),
    /// The search goes on, its bounds perhaps narrowed.
    Continue,
}

impl Search<'_> {
    /// The MultiPV lines searched so far at a root in the tables: ordered
    /// by the tables' rank, and among equal ranks by score. A proven mate
    /// or mated-in score lifts or sinks its line's rank to the best or
    /// worst of the lines, so mate scores stay in order.
    pub(super) fn sort_tb_lines(&mut self, pv_idx: usize, multi_pv: usize) {
        let root_moves = &mut self.w.root_moves;
        if !root_moves[pv_idx].is_inexact() {
            let searched = &root_moves[pv_idx];
            // A proven score agrees with the tables; a line a stop reached before its first move was scored still
            // holds -VALUE_INFINITE, which proves nothing, so it is left out.
            debug_assert!(
                searched.score == -VALUE_INFINITE
                    || !((searched.tb_rank >= 0 && is_mated(searched.score))
                        || (searched.tb_rank <= 0 && is_mate(searched.score)))
            );
            if searched.tb_rank > 0 && is_mate(searched.score) {
                root_moves[pv_idx].tb_rank = root_moves[pv_idx].tb_rank.max(root_moves[0].tb_rank);
            } else if searched.tb_rank < 0 && is_mated(searched.score) {
                for i in 0..multi_pv {
                    root_moves[pv_idx].tb_rank =
                        root_moves[pv_idx].tb_rank.min(root_moves[i].tb_rank);
                }
            }
        }
        root_moves[..=pv_idx].sort_by(|a, b| {
            if a.tb_rank != b.tb_rank {
                b.tb_rank.cmp(&a.tb_rank)
            } else if a.sorts_before(b) {
                std::cmp::Ordering::Less
            } else if b.sorts_before(a) {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        });
    }

    /// The WDL probe of a node inside the tables. A result that is exact or
    /// cuts is stored and returned; at a PV node a win raises `best_value` and
    /// `alpha`, a loss lowers `max_value`.
    #[expect(
        clippy::too_many_arguments,
        reason = "the node's bounds, which the step reads and writes"
    )]
    pub(super) fn probe_tb<const NT: u8>(
        &mut self,
        pos: &mut Position,
        ss: usize,
        depth: Depth,
        alpha: &mut Value,
        beta: Value,
        best_value: &mut Value,
        max_value: &mut Value,
        pos_key: u64,
        tt_writer: &TTWriter<'_>,
    ) -> TbProbe {
        let config = self.w.tb_config;
        let pieces_count = piece_count(pos);

        if !(pieces_count <= config.cardinality
            && (pieces_count < config.cardinality || depth >= config.probe_depth)
            && pos.rule50_count() == 0
            && !can_castle(pos))
        {
            return TbProbe::Continue;
        }

        let wdl = self.tablebases.probe_wdl(pos.board_mut());

        // The probe may have read the disk, so the clock is looked at next.
        if let Some(manager) = self.w.manager.as_mut() {
            manager.calls_cnt = 0;
        }

        let Some(wdl) = wdl else {
            return TbProbe::Continue;
        };
        let wdl = wdl_score(wdl);

        let hits = self.w.tb_hits.load(Ordering::Relaxed);
        self.w.tb_hits.store(hits + 1, Ordering::Relaxed);

        let draw_score = i32::from(config.use_rule50);
        let ply = self.st[ss].ply;
        let tb_value = VALUE_TB - ply;

        // A tablebase win lies below every mate, the nearer ones higher.
        let (value, b) = if wdl < -draw_score {
            (-tb_value, Bound::Upper)
        } else if wdl > draw_score {
            (tb_value, Bound::Lower)
        } else {
            (VALUE_DRAW + 2 * wdl * draw_score, Bound::Exact)
        };

        if b == Bound::Exact
            || (if b == Bound::Lower {
                value >= beta
            } else {
                value <= *alpha
            })
        {
            tt_writer.write(
                pos_key,
                value_to_tt(value, ply),
                self.st[ss].tt_pv,
                b,
                (MAX_PLY - 1).min(depth + 6),
                Move::NULL,
                VALUE_NONE,
                self.tt.generation(),
            );
            return TbProbe::Cutoff(value);
        }

        if NT != NON_PV {
            if b == Bound::Lower {
                *best_value = value;
                *alpha = (*alpha).max(*best_value);
            } else {
                *max_value = value;
            }
        }
        TbProbe::Continue
    }
}

/// The clock a walk through the tables needs before it starts, in units of
/// `Move Overhead`.
const WALK_RESERVE: TimePoint = 10;

/// Whether the clock leaves room for a walk through the tables: one read that
/// misses the disk cache can block for tens of milliseconds, and nothing
/// interrupts it, while the walk is for display alone. Always, without a
/// clock or on nodes as time.
fn clock_allows_walk(
    limits: &LimitsType,
    us: Color,
    move_overhead: TimePoint,
    now: TimePoint,
) -> bool {
    if !limits.use_time_management() || limits.npmsec != 0 {
        return true;
    }
    // The own clock stands still while pondering.
    let used = if limits.ponder_mode {
        0
    } else {
        now - limits.start_time
    };
    limits.time[us as usize] - used >= WALK_RESERVE * move_overhead
}

/// Keeps a tablebase score's variation for as long as the tables confirm
/// it, then extends it to mate by the tables' best moves, for display only.
/// `v` becomes a draw if the walk
/// ends in one. Bounded by `Move Overhead` when the clock runs, and left out
/// when that clock is nearly spent. Returns whether the walk ran out of time.
pub fn syzygy_extend_pv(
    options: &TbOptions,
    tables: &Tablebases,
    move_overhead: i64,
    limits: &LimitsType,
    root: &Position,
    root_move: &mut RootMove,
    v: &mut Value,
    multi_pv: usize,
) -> bool {
    if !clock_allows_walk(limits, root.side_to_move(), move_overhead, now()) {
        return false;
    }

    let t_start = std::time::Instant::now();
    let rule50 = options.use_rule50;

    // All the lines together may take half of `Move Overhead`. Without a clock,
    // or on nodes as time, the walk is free.
    let time_abort = || -> bool {
        limits.npmsec == 0
            && limits.use_time_management()
            && 2.0
                * f64::from(u32::try_from(multi_pv).unwrap_or(u32::MAX))
                * t_start.elapsed().as_secs_f64()
                * 1000.0
                >= f64::from(i32::try_from(move_overhead).unwrap_or(i32::MAX))
    };

    if time_abort() {
        return true;
    }

    // Play the line out on a copy of the position.
    let mut pos = root.clone();

    // The line keeps its first move, good or bad: it is the one being shown.
    do_move(&mut pos, root_move.pv[0]);
    let mut ply: usize = 1;

    let legal_root_moves = |pos: &Position| -> Vec<RootMove> {
        let mut list = MoveList::new();
        pos.generate_all(&mut list);
        list.iter().map(|&m| RootMove::new(m)).collect()
    };

    // The line stays for as long as each move ranks with the tables' best.
    while ply < root_move.pv.len() {
        let pv_move = root_move.pv[ply];

        let mut legal_moves = legal_root_moves(&pos);
        let config = rank_root_moves(
            options,
            tables,
            &mut pos,
            &mut legal_moves,
            false,
            &time_abort,
        );
        let Some(rm) = legal_moves.iter().find(|m| m.pv[0] == pv_move) else {
            break;
        };

        if legal_moves[0].tb_rank != rm.tb_rank {
            break;
        }

        ply += 1;

        do_move(&mut pos, pv_move);

        // A move into a draw ends it.
        let ply_i = crate::infra::to_i32(ply);
        if config.root_in_tb && ((rule50 && pos.is_draw(ply_i)) || pos.is_repetition(ply_i)) {
            pos.undo_move(pv_move);
            ply -= 1;
            break;
        }

        // Out of time: what has been checked is shown.
        if config.root_in_tb && time_abort() {
            break;
        }
    }

    root_move.pv.truncate(ply);

    // From there the tables' best moves, the lowest DTZ first, lead to the
    // mate. It is the quickest mate only in simple endings.
    while !(rule50 && pos.is_draw(0)) {
        if time_abort() {
            break;
        }

        let mut legal_moves = legal_root_moves(&pos);
        for rm in &mut legal_moves {
            let m = rm.pv[0];
            do_move(&mut pos, m);
            // Among equal DTZ, the move that leaves the fewest replies, and
            // captures above all.
            let mut replies = MoveList::new();
            pos.generate_all(&mut replies);
            for &reply in replies.iter() {
                rm.tb_rank -= if pos.capture(reply) { 100 } else { 1 };
            }
            pos.undo_move(m);
        }

        // No legal move is left: the line is complete.
        if legal_moves.is_empty() {
            break;
        }

        // The ranking by DTZ sorts stably, so this order decides its ties.
        legal_moves.sort_by_key(|m| std::cmp::Reverse(m.tb_rank));

        let config = rank_root_moves(
            options,
            tables,
            &mut pos,
            &mut legal_moves,
            true,
            &time_abort,
        );

        // WDL alone does not lead to the mate.
        if !config.root_in_tb || config.cardinality > 0 {
            break;
        }

        let pv_move = legal_moves[0].pv[0];
        root_move.pv.push(pv_move);
        do_move(&mut pos, pv_move);
    }

    // The line can run into the fifty-move rule; the score shown is then the
    // draw.
    if pos.is_draw(0) {
        *v = VALUE_DRAW;
    }

    time_abort()
}

#[cfg(test)]
mod tests;
