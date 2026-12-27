//! The main thread's `info` lines, written through the shell's report sink, and the conversion of the
//! search's values to the scores the shell displays.

use crate::score::{MATE_BOUND, MATE_SCORE, TB_VALUE, TB_WIN_SCORE};
use crate::search::{InfoRecord, InfoReport, ScoreBound};

use super::position::Position;
use super::search::Search;
use super::tb::syzygy_extend_pv;
use super::types::{
    Depth, VALUE_INFINITE, VALUE_MATE, VALUE_TB, VALUE_ZERO, Value, is_decisive, is_mate_or_mated,
};

/// A value of the search as the shell displays it. A mate keeps its
/// distance, a tablebase result its distance from the tablebase value, each
/// in the shell's band; any other value is Rarog's evaluation scaled by
/// `HceScale / 1024`, so it is scaled back, and held below the shell's
/// tablebase band.
pub fn shell_score(v: Value, hce_scale: i32) -> i32 {
    let sign = if v < 0 { -1 } else { 1 };
    if is_mate_or_mated(v) {
        let plies = (VALUE_MATE - v.abs()).min(MATE_SCORE - MATE_BOUND);
        sign * (MATE_SCORE - plies)
    } else if is_decisive(v) {
        let plies = (VALUE_TB - v.abs()).min(TB_VALUE - TB_WIN_SCORE);
        sign * (TB_VALUE - plies)
    } else {
        let scaled = i64::from(v) * 1024 / i64::from(hce_scale.max(1));
        let limit = i64::from(TB_WIN_SCORE - 1);
        i32::try_from(scaled.clamp(-limit, limit)).unwrap_or(0)
    }
}

impl Search<'_> {
    /// The `info` lines of the MultiPV lines at `depth`: a line not yet
    /// searched at this depth shows its last score and variation one ply
    /// shallower, a root in the tables shows the tables' score, and a
    /// decisive tablebase score's variation is walked through the tables.
    pub fn output_pv(&mut self, pos: &Position, depth: Depth) {
        let Some(sink) = self.sink else {
            return;
        };
        let Some(manager) = self.w.manager.as_ref() else {
            return;
        };
        let nodes = manager.threads.nodes_searched();
        let multi_pv = self.w.multi_pv.min(self.w.root_moves.len());
        let root_in_tb = self.w.tb_config.root_in_tb;
        let tb_hits = manager.threads.tb_hits()
            + if root_in_tb {
                self.w.root_moves.len() as u64
            } else {
                0
            };
        let output = manager.output;
        let move_overhead = manager.time_options.move_overhead;
        let elapsed = manager.tm.elapsed_time().max(1);
        let hashfull = self.tt.hashfull(0);
        let material = crate::search::score_material(pos.board());
        let hce_scale = self.w.hce_scale;

        for i in 0..multi_pv {
            let use_previous_score = self.w.root_moves[i].score == -VALUE_INFINITE;

            if depth == 1 && use_previous_score && i > 0 {
                continue;
            }

            let rm = &self.w.root_moves[i];
            let d = if use_previous_score {
                (depth - 1).max(1)
            } else {
                depth
            };
            let mut v = if use_previous_score {
                rm.previous_score
            } else {
                rm.uci_score
            };

            if v == -VALUE_INFINITE {
                v = VALUE_ZERO;
            }

            let is_tb_score = root_in_tb && !is_mate_or_mated(v);
            if is_tb_score {
                v = rm.tb_score;
            }

            // A tablebase win or loss: the line is checked against the tables
            // and played on to the mate. The last iteration's line already was,
            // and a bound's line is not reliable.
            if is_decisive(v)
                && !is_mate_or_mated(v)
                && !use_previous_score
                && (!rm.is_inexact() || is_tb_score)
            {
                let limits = &self.w.limits;
                let rm = &mut self.w.root_moves[i];
                let tables = self.tablebases;
                if syzygy_extend_pv(
                    &output.tb,
                    tables,
                    move_overhead,
                    limits,
                    pos,
                    rm,
                    &mut v,
                    multi_pv,
                ) {
                    sink.line(
                        "info string Not enough time to show the full tablebase line; a higher \
                         Move Overhead allows more.",
                    );
                }
            }

            let rm = &self.w.root_moves[i];
            // A score is open on one side at most.
            debug_assert!(!(rm.inexact_lower && rm.inexact_upper));
            // The tables' score and the last iteration's are exact, whatever
            // this iteration's flags say.
            let bound = if is_tb_score || use_previous_score {
                ScoreBound::Exact
            } else if rm.inexact_lower {
                ScoreBound::Lower
            } else if rm.inexact_upper {
                ScoreBound::Upper
            } else {
                ScoreBound::Exact
            };
            let pv = if use_previous_score {
                &rm.previous_pv
            } else {
                &rm.pv
            };

            sink.report(&InfoReport::Iteration(InfoRecord {
                depth: crate::infra::to_usize(d),
                seldepth: crate::infra::to_usize(rm.sel_depth),
                multipv: i + 1,
                score: shell_score(v, hce_scale),
                bound,
                nodes,
                hashfull: crate::infra::to_usize(hashfull),
                tb_hits,
                elapsed_ms: u128::try_from(elapsed).unwrap_or(1),
                pv,
                material,
                show_wdl: output.show_wdl,
            }));
        }
    }
}

#[cfg(test)]
mod tests;
