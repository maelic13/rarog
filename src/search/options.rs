//! What a search is asked to do: the engine's settings, one search's limits
//! and the position. The protocol fills these (`crate::uci`); the search
//! reads them.

use crate::board::{Board, UciMove};

pub(crate) const MAX_THREADS: usize = 1024;
/// Most principal variations `MultiPV` can ask for.
pub(crate) const MAX_MULTI_PV: usize = 256;

#[derive(Clone, PartialEq, Eq)]
pub struct SyzygyOptions {
    pub path: String,
    pub probe_depth: i32,
    pub probe_limit: usize,
    pub fifty_move_rule: bool,
}

impl Default for SyzygyOptions {
    fn default() -> Self {
        Self {
            path: String::new(),
            probe_depth: 1,
            probe_limit: 7,
            fifty_move_rule: true,
        }
    }
}

#[derive(Clone)]
pub struct EngineOptions {
    pub move_overhead: f64,
    pub hash_mb: usize,
    pub ponder: bool,
    pub threads: usize,
    /// Principal variations reported per depth; 1 is the ordinary search.
    pub multi_pv: usize,
    /// `info` lines carry the win, draw and loss rates (`UCI_ShowWDL`).
    pub show_wdl: bool,
    /// Back the big tables with large pages where Windows grants them.
    pub large_pages: bool,
    pub syzygy: SyzygyOptions,
    /// The network file to evaluate with (`EvalFile`); empty for the
    /// evaluation the engine starts with.
    pub eval_file: String,
    /// Where the search writes its trace (`TraceFile`); empty for none.
    #[cfg(feature = "search-trace")]
    pub trace_file: String,
    /// Where the search writes its record (`RecordFile`); empty for none.
    #[cfg(feature = "search-record")]
    pub record_file: String,
    /// A node is sampled when its key is divisible by this (`RecordStride`).
    #[cfg(feature = "search-record")]
    pub record_stride: u64,
    /// Every node's history line, not only a sampled one's (`RecordAll`).
    #[cfg(feature = "search-record")]
    pub record_all: bool,
    /// Correction updates write their lines (`RecordCorr`).
    #[cfg(feature = "search-record")]
    pub record_corr: bool,
    /// Sampled nodes are priced (`RecordPrice`).
    #[cfg(feature = "search-record")]
    pub record_price: bool,
    /// Sampled nodes not in check write their position (`RecordFen`): every
    /// main-search node, and a quiescence node that stands pat.
    #[cfg(feature = "search-record")]
    pub record_fen: bool,
    /// The caller's mark on the `G` lines (`RecordTag`).
    #[cfg(feature = "search-record")]
    pub record_tag: String,
    /// Nodes per millisecond the clock counts in place of time
    /// (`nodestime`); 0 plays on the clock.
    pub nodestime: u64,
    /// The search ends with the first finished iteration at or past this many
    /// nodes (`SoftNodeLimit`), so that its last score is exact.
    pub soft_nodes: Option<u64>,
    /// The classical evaluation's weights, which the tune build's `Ev`
    /// options set and every thread's evaluator reads.
    #[cfg(feature = "tune")]
    pub eval: crate::eval::classical::ClassicalParams,
}

impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            move_overhead: 10.0,
            hash_mb: 64,
            ponder: false,
            threads: 1,
            multi_pv: 1,
            show_wdl: false,
            large_pages: true,
            syzygy: SyzygyOptions::default(),
            eval_file: String::new(),
            #[cfg(feature = "search-trace")]
            trace_file: String::new(),
            #[cfg(feature = "search-record")]
            record_file: String::new(),
            #[cfg(feature = "search-record")]
            record_stride: 64,
            #[cfg(feature = "search-record")]
            record_all: false,
            #[cfg(feature = "search-record")]
            record_corr: false,
            #[cfg(feature = "search-record")]
            record_price: false,
            #[cfg(feature = "search-record")]
            record_fen: false,
            #[cfg(feature = "search-record")]
            record_tag: String::new(),
            nodestime: 0,
            soft_nodes: None,
            #[cfg(feature = "tune")]
            eval: crate::eval::classical::ClassicalParams::load_from_env(),
        }
    }
}

#[derive(Clone, Default)]
pub struct SearchLimits {
    pub move_time: usize,
    /// Each side's clock in milliseconds when `go` sent one. A present clock
    /// is at least 1 ms, so a zero, negative or unreadable one moves at once
    /// rather than reading as no clock.
    pub white_time: Option<usize>,
    pub white_increment: usize,
    pub black_time: Option<usize>,
    pub black_increment: usize,
    /// Fixed-depth limit from `go depth N`. `None` = no depth limit.
    pub depth: Option<u32>,
    /// `go mate N`: the search ends once it proves a mate within N moves.
    pub mate: Option<u32>,
    pub movestogo: usize,
    pub nodes: u64,
    pub infinite: bool,
    pub ponder: bool,
    pub search_moves: Vec<UciMove>,
    /// The instant the `go` command was parsed on the UCI thread.
    ///
    /// The harness charges the clock from the moment it writes `go`, so the
    /// search budget starts there too. Stamping on the engine thread instead
    /// would take any hand-off latency under a loaded host straight
    /// off the harness margin. `None` (tests, bench) means the search stamps
    /// its own start.
    pub(crate) issued: Option<std::time::Instant>,
}

/// Whether a reconfiguration carries a `Hash` the GUI has just sent. Such a
/// value is tried whenever it differs from the table in use, and a refusal
/// is reported every time; any other change keeps the table at the size in
/// use and reports nothing about `Hash`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashRequest {
    Sent,
    NotSent,
}

/// Whether a reconfiguration carries a `SyzygyPath` the GUI has just sent.
/// Re-sending an unchanged path still retries loading when no tables are
/// currently loaded, while unrelated options skip tablebase initialisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyzygyPathRequest {
    Sent,
    NotSent,
}

/// Whether a reconfiguration carries an `EvalFile` the GUI has just sent. The
/// same path sent again is read again, since the file may have changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalFileRequest {
    Sent,
    NotSent,
}

#[derive(Clone, Default)]
pub struct SearchOptions {
    pub board: Board,
    pub engine: EngineOptions,
    pub limits: SearchLimits,
}

impl SearchOptions {
    /// A new game: the starting position and no limits; the engine's settings
    /// stay.
    pub fn reset(&mut self) {
        self.board = Board::default();
        self.limits = SearchLimits::default();
    }
}
