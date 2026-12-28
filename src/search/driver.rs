//! The engine's handle on the search: the threads, the tables they share,
//! and the commands the engine sends them (`go`, `ucinewgame`, the options,
//! `bench`'s searches and the diagnostic `nodes_at_depth`), answering with the
//! shell's own result type.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use crate::board::{Board, MoveList};
use crate::eval::Evaluator;
use crate::eval::network::check::CheckFailure;
use crate::eval::network::{self, SharedNetwork};
use crate::search::options::{
    EngineOptions, EvalFileRequest, HashRequest, SearchOptions, SyzygyPathRequest,
};
use crate::search::{InfoSink, SearchEvent, SearchExit, SearchResult};
use crate::syzygy::Tablebases;

use super::history::SharedHistories;
use super::manager::OutputOptions;
use super::position::Position;
use super::search::Search;
use super::tb::{TbOptions, rank_root_moves};
use super::threads::{
    Job, PoolCounters, SharedState, ThreadCounters, ThreadPool, ThreadState, next_power_of_two,
};
use super::timeman::{LimitsType, TimeOptions, now};
use super::tt::TranspositionTable;
use super::types::{MAX_PLY, Value};
use super::worker::{RootMove, Signals, TbConfig, Worker};

/// `Move Overhead` in whole milliseconds; the option is at most 5000.
fn move_overhead_ms(ms: f64) -> i64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the option holds it to 0..=5000"
    )]
    {
        ms as i64
    }
}

pub struct Searcher {
    /// The main thread's worker, searched on the engine's own thread.
    main: Worker,
    shared: Arc<SharedState>,
    pool: ThreadPool,
    sink: Box<dyn InfoSink>,
    hash_mb: usize,
    threads: usize,
    large_pages: bool,
    /// `SyzygyPath` as last given, and the path the tables in use came from:
    /// empty without any, so that a path without tables is looked at again.
    last_syzygy_path: String,
    syzygy_path: String,
    /// `EvalFile` as last given, loaded or refused.
    last_eval_file: String,
    /// The network every thread evaluates with; without one they play the
    /// classical evaluation.
    network: Option<SharedNetwork>,
    /// The trace file now open, so an unchanged option keeps it.
    #[cfg(feature = "search-trace")]
    trace_path: String,
    /// The record file now open, so an unchanged option keeps it.
    #[cfg(feature = "search-record")]
    record_path: String,
    /// The evaluation's weights every thread reads, set by the tune build's
    /// options.
    #[cfg(feature = "tune")]
    eval: crate::eval::classical::ClassicalParams,
}

/// What every helper is given before a search: the root, the limits and
/// the root moves as the tables ranked them.
struct Setup {
    /// Behind a lock because a board keeps what its queries find, so two
    /// threads may not read one at once; each helper takes its copy.
    board: Mutex<Board>,
    limits: LimitsType,
    root_moves: Vec<(crate::board::Move, i32, Value)>,
    tb_config: TbConfig,
    multi_pv: usize,
    hce_scale: i32,
}

impl Setup {
    /// Puts a worker in the state a search starts from
    /// (`ThreadPool::start_thinking`'s per-thread job).
    fn apply(&self, worker: &mut Worker) {
        worker.limits.clone_from(&self.limits);
        worker.nodes.store(0, Ordering::Relaxed);
        worker.tb_hits.store(0, Ordering::Relaxed);
        worker.best_move_changes.store(0, Ordering::Relaxed);
        worker.nmp_min_ply = 0;
        worker.root_depth = 0;
        worker.root_moves.clear();
        worker
            .root_moves
            .extend(self.root_moves.iter().map(|&(m, tb_rank, tb_score)| {
                let mut rm = RootMove::new(m);
                rm.tb_rank = tb_rank;
                rm.tb_score = tb_score;
                rm
            }));
        worker.tb_config = self.tb_config;
        worker.multi_pv = self.multi_pv;
        worker.hce_scale = self.hce_scale;
        worker.reductions = super::worker::reductions_table();
    }
}

/// Discards every line: a searcher made without a sink.
struct SilentSink;

impl InfoSink for SilentSink {
    fn line(&self, _line: &str) {}
    fn report(&self, _report: &crate::search::InfoReport<'_>) {}
}

impl Drop for Searcher {
    /// Stops any search still running, as when the main thread's search
    /// panicked, so the helpers finish their jobs and the pool can end.
    fn drop(&mut self) {
        self.shared.signals.stop.store(true, Ordering::Relaxed);
    }
}

impl Default for Searcher {
    fn default() -> Self {
        Self::with_sink(Box::new(SilentSink))
    }
}

/// A helper's search: iterative deepening from the root it was given,
/// until the main thread raises the stop.
pub(super) fn helper_search(shared: Arc<SharedState>) -> Job {
    Box::new(move |state: &mut ThreadState| {
        let ThreadState { worker, pos } = state;
        let Some(pos) = pos.as_mut() else {
            return;
        };
        let mut never = || SearchEvent::None;
        let mut search = Search::new(
            worker,
            &shared.tt,
            &shared.histories,
            &shared.tablebases,
            &shared.signals,
            &mut never,
            None,
        );
        search.iterative_deepening(pos);
    })
}

/// Milliseconds since `issued` on the search's clock: the `go` command's
/// stamp, so the time the hand-over to the engine thread took is spent.
fn start_time(issued: Option<std::time::Instant>) -> i64 {
    let now = now();
    issued.map_or(now, |issued| {
        now - i64::try_from(issued.elapsed().as_millis()).unwrap_or(0)
    })
}

impl Searcher {
    /// A searcher that writes its output to `sink`, with the default
    /// table size and one thread.
    pub fn with_sink(sink: Box<dyn InfoSink>) -> Self {
        let defaults = EngineOptions::default();
        let mut tt = TranspositionTable::default();
        let mut hash_mb = defaults.hash_mb;
        if tt.resize(hash_mb, 1).is_err() {
            hash_mb = 1;
            let _ = tt.resize(hash_mb, 1);
        }
        let network = network::embedded();
        let mut searcher = Self {
            main: Worker::new(0, 0, 1, true, network.clone()),
            shared: Arc::new(SharedState {
                tt,
                histories: SharedHistories::new(1),
                tablebases: Tablebases::empty(),
                signals: Signals::default(),
            }),
            pool: ThreadPool::default(),
            sink,
            hash_mb,
            threads: 1,
            large_pages: defaults.large_pages,
            last_syzygy_path: String::new(),
            syzygy_path: String::new(),
            last_eval_file: String::new(),
            network,
            #[cfg(feature = "search-trace")]
            trace_path: String::new(),
            #[cfg(feature = "search-record")]
            record_path: String::new(),
            #[cfg(feature = "tune")]
            eval: crate::eval::classical::ClassicalParams::load_from_env(),
        };
        searcher.register_counters();
        searcher.new_game();
        searcher
    }

    fn notice(&self, message: std::fmt::Arguments<'_>) {
        self.sink.line(&format!("info string {message}"));
    }

    /// The shared state, which no helper holds between jobs.
    fn shared_mut(&mut self) -> Option<&mut SharedState> {
        self.pool.wait_for_search_finished();
        Arc::get_mut(&mut self.shared)
    }

    /// Gives the main thread every thread's counters.
    fn register_counters(&mut self) {
        let mut counters = vec![ThreadCounters::of(&self.main)];
        self.pool
            .for_each_state(|state| counters.push(ThreadCounters::of(&state.worker)));
        if let Some(manager) = self.main.manager.as_mut() {
            manager.threads = PoolCounters::new(counters);
        }
    }

    pub fn configure(&mut self, options: &EngineOptions, hash: HashRequest) {
        self.configure_with(
            options,
            hash,
            SyzygyPathRequest::NotSent,
            EvalFileRequest::NotSent,
        );
    }

    /// Applies the options the search reads: the threads, large pages, the
    /// table's size, the tablebases, the network and, in a traced build, the
    /// trace file.
    pub(crate) fn configure_with(
        &mut self,
        options: &EngineOptions,
        hash: HashRequest,
        syzygy_path: SyzygyPathRequest,
        eval_file: EvalFileRequest,
    ) {
        // The large-pages option decides each big table's backing when it
        // is allocated, so a change allocates them all again, as a change
        // of threads does.
        let backing_changed = options.large_pages != self.large_pages;
        if backing_changed {
            crate::large_pages::set_enabled(options.large_pages);
            self.large_pages = options.large_pages;
        }
        let rebuilt = backing_changed || options.threads.max(1) != self.threads;
        if rebuilt {
            self.set_threads(options.threads.max(1));
        }
        // New weights reach every thread; a rebuilt thread starts from the
        // weights file, so it is given them too.
        #[cfg(feature = "tune")]
        if rebuilt || options.eval != self.eval {
            self.eval.clone_from(&options.eval);
            self.pool.wait_for_search_finished();
            let eval = &self.eval;
            self.pool
                .for_each_state(|state| state.worker.evaluator.set_classical_params(eval.clone()));
            self.main.evaluator.set_classical_params(eval.clone());
        }
        #[cfg(not(feature = "tune"))]
        let _ = rebuilt;

        if hash == HashRequest::Sent && options.hash_mb != self.hash_mb {
            let threads = self.threads;
            let wanted = options.hash_mb;
            let in_use = self.hash_mb;
            let resized = self.shared_mut().map(|state| {
                if state.tt.resize(wanted, threads).is_ok() {
                    true
                } else {
                    let _ = state.tt.resize(in_use, threads);
                    false
                }
            });
            if resized == Some(true) {
                self.hash_mb = wanted;
            } else {
                self.notice(format_args!(
                    "Unable to allocate Hash value {wanted}; keeping {in_use} MiB."
                ));
            }
        }

        if syzygy_path == SyzygyPathRequest::Sent || options.syzygy.path != self.last_syzygy_path {
            self.last_syzygy_path.clone_from(&options.syzygy.path);
            self.load_tablebases(&options.syzygy.path);
        }

        if eval_file == EvalFileRequest::Sent || options.eval_file != self.last_eval_file {
            self.last_eval_file.clone_from(&options.eval_file);
            self.load_network(&options.eval_file);
        }

        if backing_changed {
            self.notice(format_args!(
                "Large pages: {}",
                crate::large_pages::large_pages()
            ));
        }

        #[cfg(feature = "search-trace")]
        if options.trace_file != self.trace_path {
            self.trace_path.clone_from(&options.trace_file);
            self.main.trace = None;
            if !self.trace_path.is_empty() {
                match std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&self.trace_path)
                {
                    Ok(file) => {
                        self.main.trace = Some(std::io::BufWriter::with_capacity(1 << 20, file));
                    }
                    Err(err) => self.notice(format_args!("Cannot open TraceFile: {err}")),
                }
            }
        }

        #[cfg(feature = "search-record")]
        {
            if options.record_file != self.record_path {
                self.record_path.clone_from(&options.record_file);
                self.main.record = None;
                if !self.record_path.is_empty() {
                    match super::record::Recorder::create(&self.record_path) {
                        Ok(record) => self.main.record = Some(Box::new(record)),
                        Err(err) => self.notice(format_args!("Cannot open RecordFile: {err}")),
                    }
                }
            }
            if let Some(record) = self.main.record.as_mut() {
                record.stride = options.record_stride.max(1);
                record.all = options.record_all;
                record.corr = options.record_corr;
                record.price = options.record_price;
                record.fen = options.record_fen;
                record.tag.clone_from(&options.record_tag);
            }
        }
    }

    /// Opens the tables of `path` in place of the ones in use, and says what was
    /// found. The path in use is not read again, unless it held no tables. If
    /// the shared state cannot be had, the old tables stay until `SyzygyPath`
    /// is sent again.
    fn load_tablebases(&mut self, path: &str) {
        if path == self.syzygy_path {
            return;
        }
        let tables = Tablebases::open(path);
        let (men, (wdl, dtz)) = (tables.max_men(), tables.file_counts());
        self.syzygy_path = if men > 0 {
            path.to_string()
        } else {
            String::new()
        };
        let Some(shared) = self.shared_mut() else {
            self.syzygy_path.clear();
            self.notice(format_args!("Unable to change the tablebases."));
            return;
        };
        shared.tablebases = tables;
        if path.is_empty() {
            return;
        }
        if men == 0 {
            self.notice(format_args!("SyzygyPath loaded no usable tablebases."));
        } else {
            self.notice(format_args!(
                "Syzygy tables loaded: {wdl} WDL and {dtz} DTZ files, up to {men} men."
            ));
        }
    }

    /// Evaluates with the network of the file at `path`, or for an empty path
    /// as the engine started: with the network inside the build, else with the
    /// classical evaluation. A file that gives no network changes nothing.
    fn load_network(&mut self, path: &str) {
        if path.is_empty() {
            let embedded = network::embedded();
            if self.network.as_ref().map(Arc::as_ptr) == embedded.as_ref().map(Arc::as_ptr) {
                return;
            }
            let evaluation = match embedded {
                Some(_) => "the embedded network",
                None => "the classical evaluation",
            };
            self.use_network(embedded);
            self.notice(format_args!("Evaluating with {evaluation}."));
            return;
        }
        match network::load(path) {
            Ok(network) => {
                self.use_network(Some(network));
                self.notice(format_args!("Evaluating with the network {path}."));
            }
            Err(err) => self.notice(format_args!(
                "EvalFile {path} refused: {err}. The evaluation is unchanged."
            )),
        }
    }

    /// Gives every thread `network` and starts a new game: the table, the
    /// histories and the evaluation's own tables hold what the evaluation
    /// before it said.
    pub(super) fn use_network(&mut self, network: Option<SharedNetwork>) {
        self.pool
            .for_each_state(|state| state.worker.evaluator.set_network(network.clone()));
        self.main.evaluator.set_network(network.clone());
        self.network = network;
        self.new_game();
    }

    /// Names each table file found damaged since the last time.
    fn name_damaged_tables(&self) {
        for damaged in self.shared.tablebases.take_damaged() {
            self.notice(format_args!("Tablebase file {damaged}"));
        }
    }

    /// The tablebases in use.
    pub fn tablebases(&self) -> &Tablebases {
        &self.shared.tablebases
    }

    /// `setoption name Threads`: every thread built again, the shared
    /// histories sized for the new count rounded up to a power of two, the
    /// table allocated again, and all of it cleared (`ThreadPool::set`,
    /// `Engine::resize_threads`).
    fn set_threads(&mut self, requested: usize) {
        self.pool.set(0, None);
        let mut threads = requested;
        let helpers = self.pool.set(threads, self.network.as_ref());
        if helpers + 1 < threads {
            self.notice(format_args!(
                "Unable to create helper search thread {}; using {} search threads.",
                helpers + 1,
                helpers + 1
            ));
            threads = helpers + 1;
            self.pool.set(threads, self.network.as_ref());
        }
        self.threads = threads;

        #[cfg(feature = "search-trace")]
        let trace = self.main.trace.take();
        #[cfg(feature = "search-record")]
        let record = self.main.record.take();
        self.main = Worker::new(0, 0, threads, true, self.network.clone());
        #[cfg(feature = "search-trace")]
        {
            self.main.trace = trace;
        }
        #[cfg(feature = "search-record")]
        {
            self.main.record = record;
        }

        let hash_mb = self.hash_mb;
        let resized = self.shared_mut().map(|state| {
            state.histories = SharedHistories::new(next_power_of_two(threads));
            state.tt.resize(hash_mb, threads).is_ok()
        });
        if resized != Some(true) {
            self.notice(format_args!(
                "Unable to allocate Hash value {hash_mb}; keeping 1 MiB."
            ));
            self.hash_mb = 1;
            if let Some(state) = self.shared_mut() {
                let _ = state.tt.resize(1, threads);
            }
        }

        self.register_counters();
        self.clear_threads();
    }

    pub(crate) fn clear_hash(&mut self) {
        self.shared.tt.clear(self.threads);
    }

    /// Every thread's histories cleared, each thread its own and its share
    /// of the shared ones, in parallel; then the main thread's memory of
    /// the last search (`ThreadPool::clear`).
    fn clear_threads(&mut self) {
        let shared = Arc::clone(&self.shared);
        self.pool.run_on_helpers(|_| {
            let shared = Arc::clone(&shared);
            Box::new(move |state: &mut ThreadState| state.worker.clear(&shared.histories))
        });
        self.main.clear(&shared.histories);
        drop(shared);
        self.pool.wait_for_search_finished();
        if let Some(manager) = self.main.manager.as_mut() {
            manager.clear();
        }
    }

    /// `ucinewgame`: the table, every history and the main thread's memory
    /// of the last search, cleared (`Engine::search_clear`).
    pub fn new_game(&mut self) {
        self.pool.wait_for_search_finished();
        self.shared.tt.clear(self.threads);
        self.clear_threads();
    }

    pub fn hashfull(&self) -> usize {
        crate::infra::to_usize(self.shared.tt.hashfull(0))
    }

    /// The search's limits from the shell's request.
    fn limits(options: &SearchOptions) -> LimitsType {
        let request = &options.limits;
        let ms = |t: usize| i64::try_from(t).unwrap_or(i64::MAX);
        LimitsType {
            start_time: start_time(request.issued),
            depth: request
                .depth
                .map_or(0, |d| i32::try_from(d).unwrap_or(MAX_PLY)),
            mate: request.mate.map_or(0, |m| i32::try_from(m).unwrap_or(0)),
            nodes: request.nodes,
            soft_nodes: options.engine.soft_nodes,
            movetime: ms(request.move_time),
            movestogo: i32::try_from(request.movestogo).unwrap_or(0),
            infinite: i32::from(request.infinite),
            ponder_mode: request.ponder,
            searchmoves: request.search_moves.clone(),
            time: [
                request.white_time.map_or(0, ms),
                request.black_time.map_or(0, ms),
            ],
            inc: [ms(request.white_increment), ms(request.black_increment)],
            ..LimitsType::default()
        }
    }

    /// One search of `root` to the options' limits; `poll` is asked every
    /// few hundred nodes for the engine's commands.
    pub fn search(
        &mut self,
        root: Board,
        options: &SearchOptions,
        emit_info: bool,
        poll: impl FnMut() -> SearchEvent,
    ) -> SearchResult {
        // The diagnostic counters cover one search, every thread's share:
        // zeroed before the helpers start, dumped after they are joined.
        crate::diag::reset();
        let result = self.run(root, options, emit_info, poll).0;
        crate::diag::dump();
        result
    }

    /// [`Self::search`], with the best move's score as the search found it.
    fn run(
        &mut self,
        root: Board,
        options: &SearchOptions,
        emit_info: bool,
        mut poll: impl FnMut() -> SearchEvent,
    ) -> (SearchResult, Value) {
        let started = std::time::Instant::now();
        let limits = Self::limits(options);
        let engine = &options.engine;
        let tb_options = TbOptions::of(&engine.syzygy);
        let shared = Arc::clone(&self.shared);

        // `ThreadPool::start_thinking`.
        shared.signals.stop.store(false, Ordering::Relaxed);
        shared.signals.increase_depth.store(true, Ordering::Relaxed);

        let mut pos = Position::new(root.clone());
        let mut legal = MoveList::new();
        pos.generate_all(&mut legal);
        let mut root_moves: Vec<RootMove> = Vec::new();
        for requested in &limits.searchmoves {
            if let Some(&m) = legal.iter().find(|&&m| requested.names(m)) {
                root_moves.push(RootMove::new(m));
            }
        }
        if root_moves.is_empty() {
            root_moves.extend(legal.iter().map(|&m| RootMove::new(m)));
        }
        let tb_config = rank_root_moves(
            &tb_options,
            &shared.tablebases,
            &mut pos,
            &mut root_moves,
            false,
            &|| false,
        );
        if emit_info {
            self.name_damaged_tables();
        }

        let setup = Arc::new(Setup {
            board: Mutex::new(root),
            limits,
            root_moves: root_moves
                .iter()
                .map(|rm| (rm.pv[0], rm.tb_rank, rm.tb_score))
                .collect(),
            tb_config,
            multi_pv: engine.multi_pv.max(1),
            hce_scale: super::params::P.hce_scale(),
        });
        self.pool.run_on_helpers(|_| {
            let setup = Arc::clone(&setup);
            Box::new(move |state: &mut ThreadState| {
                setup.apply(&mut state.worker);
                let root = setup.board.lock().unwrap_or_else(PoisonError::into_inner);
                state.pos = Some(Position::new(root.clone()));
            })
        });
        setup.apply(&mut self.main);
        if let Some(manager) = self.main.manager.as_mut() {
            manager.stop_on_ponderhit = false;
            manager
                .ponder
                .store(setup.limits.ponder_mode, Ordering::Relaxed);
            manager.time_options = TimeOptions {
                nodestime: engine_nodestime(engine),
                move_overhead: move_overhead_ms(engine.move_overhead),
                ponder: engine.ponder,
            };
            manager.output = OutputOptions {
                show_wdl: engine.show_wdl,
                tb: tb_options,
            };
        }
        drop(setup);
        self.pool.wait_for_search_finished();

        #[cfg(feature = "search-record")]
        if let Some(record) = self.main.record.as_mut() {
            record.go(&pos.board().to_fen(), &self.main.limits);
        }

        let mut exit = SearchExit::Stop;
        let mut ponderhit = false;
        let mut events = || {
            let event = poll();
            match event {
                SearchEvent::Quit => exit = SearchExit::Quit,
                SearchEvent::PonderHit => ponderhit = true,
                SearchEvent::None | SearchEvent::Stop => {}
            }
            event
        };
        let sink: Option<&dyn InfoSink> = emit_info.then_some(&*self.sink);
        let mut search = Search::new(
            &mut self.main,
            &shared.tt,
            &shared.histories,
            &shared.tablebases,
            &shared.signals,
            &mut events,
            sink,
        );
        let outcome = search.start_searching(&mut pos, &self.pool, &shared);
        drop(shared);
        if emit_info {
            self.name_damaged_tables();
        }

        let (nodes, tb_hits) = self.main.manager.as_ref().map_or((0, 0), |manager| {
            (manager.threads.nodes_searched(), manager.threads.tb_hits())
        });
        (
            SearchResult {
                bestmove: outcome.best_move,
                pondermove: outcome.ponder_move,
                // The search's own value; the `info` lines carry the shell's.
                score: outcome.score,
                depth: crate::infra::to_usize(outcome.depth),
                pv: outcome.pv,
                seldepth: crate::infra::to_usize(outcome.sel_depth),
                nodes,
                tb_hits,
                elapsed_ms: started.elapsed().as_millis(),
                exit,
                ponderhit,
            },
            outcome.score,
        )
    }

    /// `check_network [depth]`: compares the evaluations of the network in use
    /// with the ones from nothing, over trees `depth` moves deep, and says
    /// what that proved. False when it is less than a pass.
    pub fn check_network(&mut self, depth: u32) -> bool {
        let result = self.main.evaluator.check_network(depth);
        if let Ok(checked) | Err(CheckFailure::Unreached(checked)) = &result {
            crate::uci_println!(
                "Positions       : {}\n\
                 By perspective, sums made\n\
                 after a move    : {}\n\
                 after a capture : {}\n\
                 after castling  : {}\n\
                 from a refresh  : {}\n\
                 from the biases : {}",
                checked.positions,
                checked.moves,
                checked.captures,
                checked.castlings,
                checked.refreshed,
                checked.from_biases
            );
        }
        if let Some(network) = &self.network {
            crate::uci_println!(
                "Output summed   : {:?}\n\
                 Bytes a thread  : {}",
                network.output_sum(),
                Evaluator::NETWORK_BYTES
            );
        }
        let failure = match result {
            Ok(_) => {
                crate::uci_println!(
                    "Network check passed: every position evaluates as it does from nothing."
                );
                return true;
            }
            Err(CheckFailure::NoNetwork) => "no network is in use".to_string(),
            Err(CheckFailure::Differs { fen, what }) => format!("the {what} of {fen} differ"),
            Err(CheckFailure::Unreached(_)) => "a count is zero: go deeper".to_string(),
        };
        crate::uci_println!("Network check FAILED: {failure}.");
        false
    }

    /// `nodes_at_depth <depth> <fen-file>`: each position searched to
    /// `depth` from cleared tables, one line `index nodes bestmove score`
    /// each, then the total.
    pub fn nodes_at_depth(&mut self, depth: u32, path: &str, engine: &EngineOptions) {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) => {
                crate::info_string!("nodes_at_depth: cannot read {path}: {err}");
                return;
            }
        };
        let mut total = 0u64;
        let mut index = 0usize;
        for line in text.lines() {
            let fen = line.split(';').next().unwrap_or("").trim();
            if fen.is_empty() || fen.starts_with('#') {
                continue;
            }
            self.new_game();
            let board = match Board::from_fen(fen) {
                Ok(board) => board,
                Err(err) => {
                    crate::uci_println!("{index} error {err}");
                    index += 1;
                    continue;
                }
            };
            #[cfg(feature = "search-trace")]
            if let Some(out) = self.main.trace.as_mut() {
                use std::io::Write;
                let _ = writeln!(out, "P {index} {fen}");
            }
            #[cfg(feature = "search-record")]
            if let Some(record) = self.main.record.as_mut() {
                record.position = Some(index);
            }
            let mut options = SearchOptions {
                board: board.clone(),
                ..SearchOptions::default()
            };
            options.engine = engine.clone();
            options.limits.depth = Some(depth);
            let (result, score) = self.run(board, &options, false, || SearchEvent::None);
            total += result.nodes;
            crate::uci_println!("{index} {} {} {}", result.nodes, result.bestmove, score);
            index += 1;
        }
        crate::uci_println!("nodes_at_depth positions {index} total {total} filtered 0");
        crate::infra::flush_stdout();
    }
}

/// `nodestime`: nodes per millisecond for nodes-as-time play, 0 for the
/// clock.
fn engine_nodestime(engine: &EngineOptions) -> i64 {
    i64::try_from(engine.nodestime).unwrap_or(0)
}

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "tune"))]
mod tune_tests {
    use super::*;
    use crate::search::interface::InfoReport;

    struct Silent;

    impl InfoSink for Silent {
        fn line(&self, _line: &str) {}
        fn report(&self, _report: &InfoReport<'_>) {}
    }

    fn setoption(engine: &mut EngineOptions, name: &str, value: i32) {
        let args: Vec<String> = format!("name {name} value {value}")
            .split(' ')
            .map(str::to_string)
            .collect();
        assert!(matches!(
            crate::uci::options::apply(engine, &args),
            crate::uci::options::OptionUpdate::Applied
        ));
    }

    /// Every thread's weights after `configure`: the main thread's first.
    fn weights(searcher: &Searcher) -> Vec<crate::eval::classical::ClassicalParams> {
        let mut all = vec![searcher.main.evaluator.classical_params().clone()];
        searcher
            .pool
            .for_each_state(|state| all.push(state.worker.evaluator.classical_params().clone()));
        all
    }

    /// An evaluation option reaches every thread, and a thread built again
    /// for a new count keeps it.
    #[test]
    fn an_evaluation_option_reaches_every_thread() {
        let mut engine = EngineOptions {
            hash_mb: 1,
            threads: 3,
            ..EngineOptions::default()
        };
        let mut searcher = Searcher::with_sink(Box::new(Silent));
        searcher.configure(&engine, HashRequest::NotSent);
        setoption(&mut engine, "EvTempo", 40);
        setoption(&mut engine, "EvLazyThreshold", 1500);
        searcher.configure(&engine, HashRequest::NotSent);
        let all = weights(&searcher);
        assert_eq!(all.len(), 3);
        assert!(
            all.iter()
                .all(|w| w.tempo[0] == 40 && w.lazy_threshold[0] == 1500)
        );
        engine.threads = 2;
        searcher.configure(&engine, HashRequest::NotSent);
        let all = weights(&searcher);
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|w| *w == engine.eval));
    }
}
