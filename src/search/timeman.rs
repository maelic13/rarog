//! Time management: how long the current move may think, from the clock,
//! the increment, the moves to the next time control and the game ply.
//!
//! The order of the operations fixes the rounding, and with it the limits:
//! integer milliseconds, `f64` for the factors, and conversions back that
//! truncate toward zero.

use std::sync::OnceLock;
use std::time::Instant;

use super::params::P;
use crate::board::{Color, UciMove};

/// A time in milliseconds, or a node count in nodes-as-time mode.
pub type TimePoint = i64;

/// Milliseconds on a steady clock since the first call in the process.
pub fn now() -> TimePoint {
    static EPOCH: OnceLock<Instant> = OnceLock::new();
    let epoch = *EPOCH.get_or_init(Instant::now);
    TimePoint::try_from(epoch.elapsed().as_millis()).unwrap_or(TimePoint::MAX)
}

/// What the caller asked one search to do.
#[derive(Clone, Debug, Default)]
pub struct LimitsType {
    pub searchmoves: Vec<UciMove>,
    /// Each side's clock, indexed by `Color as usize`.
    pub time: [TimePoint; 2],
    pub inc: [TimePoint; 2],
    /// Nodes per millisecond in nodes-as-time mode, else 0.
    pub npmsec: TimePoint,
    pub movetime: TimePoint,
    pub start_time: TimePoint,
    pub movestogo: i32,
    pub depth: i32,
    pub mate: i32,
    pub infinite: i32,
    pub nodes: u64,
    /// Where a finished iteration ends the search; `nodes` ends it anywhere.
    pub soft_nodes: Option<u64>,
    pub ponder_mode: bool,
}

impl LimitsType {
    pub fn use_time_management(&self) -> bool {
        self.time[Color::White as usize] != 0 || self.time[Color::Black as usize] != 0
    }
}

/// The three engine options time management reads.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TimeOptions {
    /// `nodestime`: nodes per millisecond; 0 plays on the real clock.
    pub nodestime: TimePoint,
    /// `Move Overhead`, in milliseconds.
    pub move_overhead: TimePoint,
    /// `Ponder`.
    pub ponder: bool,
}

impl Default for TimeOptions {
    fn default() -> Self {
        Self {
            nodestime: 0,
            move_overhead: 10,
            ponder: false,
        }
    }
}

/// The optimum and maximum time of the current move, and the node budget of
/// nodes-as-time mode, which lasts the game.
#[derive(Clone, Debug)]
pub struct TimeManagement {
    start_time: TimePoint,
    optimum_time: TimePoint,
    maximum_time: TimePoint,

    use_nodes_time: bool,
    available_nodes: i64,
    previous_moves_to_go: i32,
    cyclic_budget: i64,
}

impl Default for TimeManagement {
    fn default() -> Self {
        Self {
            start_time: 0,
            optimum_time: Self::NO_BOUND,
            maximum_time: Self::NO_BOUND,
            use_nodes_time: false,
            available_nodes: -1,
            previous_moves_to_go: 0,
            cyclic_budget: 0,
        }
    }
}

impl TimeManagement {
    /// The bound of a search without a clock.
    pub const NO_BOUND: TimePoint = TimePoint::MAX / 2;

    pub fn optimum(&self) -> TimePoint {
        self.optimum_time
    }

    pub fn maximum(&self) -> TimePoint {
        self.maximum_time
    }

    /// The time spent: the nodes searched in nodes-as-time mode, else the
    /// milliseconds since the search started.
    pub fn elapsed(&self, nodes: impl FnOnce() -> u64) -> TimePoint {
        if self.use_nodes_time {
            TimePoint::try_from(nodes()).unwrap_or(TimePoint::MAX)
        } else {
            self.elapsed_time()
        }
    }

    pub fn elapsed_time(&self) -> TimePoint {
        now() - self.start_time
    }

    /// Forgets the game's node budget: called at a new game.
    pub fn clear(&mut self) {
        self.available_nodes = -1;
        self.previous_moves_to_go = 0;
    }

    /// Charges `nodes` to the game's node budget, never below zero.
    pub fn advance_nodes_time(&mut self, nodes: i64) {
        debug_assert!(self.use_nodes_time);
        self.available_nodes = (self.available_nodes - nodes).max(0);
    }

    /// Sets the bounds of the move at game ply `ply` for side `us`, for a
    /// clock with or without increment and with or without moves to a time
    /// control. In nodes-as-time mode the clock is converted to nodes in
    /// `limits` itself. `original_time_adjust` is the game's adjustment: a
    /// negative value is set from the first sudden-death clock of the game.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "milliseconds, truncated toward zero as `as` does"
    )]
    pub fn init(
        &mut self,
        limits: &mut LimitsType,
        us: Color,
        ply: i32,
        options: &TimeOptions,
        original_time_adjust: &mut f64,
    ) {
        let npmsec = options.nodestime;
        let us_i = us as usize;
        let them_i = (!us) as usize;

        // Without a clock only the start (for `movetime`) and the mode (for
        // `elapsed`) are needed.
        self.start_time = limits.start_time;
        self.use_nodes_time = npmsec != 0;

        if self.use_nodes_time {
            limits.movetime *= npmsec;
        }

        if limits.time[us_i] == 0 {
            self.optimum_time = Self::NO_BOUND;
            self.maximum_time = Self::NO_BOUND;
            return;
        }

        let mut move_overhead = options.move_overhead;

        // In nodes-as-time mode the clock becomes a node budget for the
        // game, its first value including the increment, and the formulas
        // below run on nodes. The nodes per millisecond must be well below
        // the engine's real speed, or the game is lost on time.
        if self.use_nodes_time {
            if self.available_nodes == -1 {
                self.available_nodes = npmsec * limits.time[us_i];
                self.cyclic_budget = npmsec * (limits.time[us_i] - limits.inc[us_i]);
            } else if limits.movestogo > 0
                && limits.movestogo > self.previous_moves_to_go
                && self.cyclic_budget > 0
            {
                self.available_nodes += self.cyclic_budget;
            }

            self.previous_moves_to_go = limits.movestogo;

            limits.time[us_i] = self.available_nodes;
            limits.inc[us_i] *= npmsec;
            limits.npmsec = npmsec;
            move_overhead *= npmsec;
        }

        // The clock in milliseconds wherever a formula compares it with a
        // constant.
        let scale_factor = if self.use_nodes_time { npmsec } else { 1 };
        let scaled_time = (limits.time[us_i] / scale_factor).max(1);

        // The moves the clock is shared over; under a second of sudden death
        // fewer, so the last moves keep some time. A cyclic control keeps
        // its own horizon.
        let mut mtg = if limits.movestogo != 0 {
            limits.movestogo.min(P.tm_mtg_cap())
        } else {
            P.tm_mtg_cap()
        };

        if scaled_time < TimePoint::from(P.tm_short_clock_ms()) && limits.movestogo == 0 {
            mtg = (scaled_time as f64 * P.tm_short_mtg_rate()) as i32;
        }

        // Positive: it divides below.
        let time_left = (limits.time[us_i] + limits.inc[us_i] * TimePoint::from(mtg - 1)
            - move_overhead * TimePoint::from(P.tm_overhead_moves() + mtg))
        .max(1);

        let (mut opt_scale, max_scale) = if limits.movestogo == 0 {
            // Sudden death, with or without increment. A large increment can
            // make the time left exceed the clock, so the share is also
            // capped by the clock.
            if *original_time_adjust < 0.0 {
                *original_time_adjust =
                    P.tm_adjust_log_mul() * (time_left as f64).log10() - P.tm_adjust_offset();
            }

            let log_time_in_sec = (scaled_time as f64 / 1000.0).log10();
            let opt_constant = (P.tm_opt_const_base() + P.tm_opt_const_log() * log_time_in_sec)
                .min(P.tm_opt_const_max());
            let max_constant = (P.tm_max_const_base() + P.tm_max_const_log() * log_time_in_sec)
                .max(P.tm_max_const_min());

            let opt_scale = (P.tm_opt_scale_base()
                + (f64::from(ply) + P.tm_opt_scale_ply_offset()).powf(P.tm_opt_scale_ply_exp())
                    * opt_constant)
                .min(P.tm_opt_scale_time_cap() * limits.time[us_i] as f64 / time_left as f64)
                * *original_time_adjust;

            let max_scale = P
                .tm_max_scale_cap()
                .min(max_constant + f64::from(ply) / P.tm_max_scale_ply_div());
            (opt_scale, max_scale)
        } else {
            // A number of moves in a time, with or without increment.
            let opt_scale = ((P.tm_mtg_opt_base() + f64::from(ply) / P.tm_mtg_opt_ply_div())
                / f64::from(mtg))
            .min(P.tm_mtg_opt_time_cap() * limits.time[us_i] as f64 / time_left as f64);
            let max_scale = P.tm_mtg_max_base() + P.tm_mtg_max_per_move() * f64::from(mtg);
            (opt_scale, max_scale)
        };

        // Behind on the clock, use less. Not in nodes-as-time mode, where the
        // opponent's budget is unknown, and not on the last move of a cycle,
        // where the opponent's clock may already hold the next cycle's time.
        if !self.use_nodes_time && limits.movestogo != 1 {
            let time_advantage = (limits.time[us_i] - limits.time[them_i]) as f64
                / (1.0 + limits.time[us_i] as f64 + limits.time[them_i] as f64);
            opt_scale *= 1.0 + P.tm_time_advantage_mul() * time_advantage.min(0.0);
        }

        self.optimum_time = (opt_scale * time_left as f64).max(1.0) as TimePoint;
        self.maximum_time = (self.optimum_time as f64).max(
            (P.tm_max_time_share() * limits.time[us_i] as f64 - move_overhead as f64)
                .min(max_scale * self.optimum_time as f64),
        ) as TimePoint;

        if options.ponder {
            self.optimum_time += self.optimum_time / TimePoint::from(P.tm_ponder_divisor());
        }
    }
}

#[cfg(test)]
mod tests;
