//! The engine's handle on the rebuilt search: one thread, the tables it
//! owns, and the commands the engine sends it (`go`, `ucinewgame`, the
//! options, `bench`'s searches and the diagnostic `nodes_at_depth`).
//!
//! It answers with the shell's own result type, so the engine switches
//! between the two searches in one place.

use std::sync::atomic::Ordering;

use crate::board::{Board, Color};
use crate::search::options::{EngineOptions, HashRequest, SearchOptions, SyzygyPathRequest};
use crate::search::{InfoSink, SearchEvent, SearchExit, SearchResult};

use super::history::SharedHistories;
use super::position::Position;
use super::search::Search;
use super::timeman::{LimitsType, TimeOptions, now};
use super::tt::TranspositionTable;
use super::types::MAX_PLY;
use super::worker::{RootMove, Signals, Worker};

/// `Move Overhead` in whole milliseconds, as Stockfish's integer option
/// holds it; the option is at most 5000.
fn move_overhead_ms(ms: f64) -> i64 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a value the option holds to 0..=5000, truncated as C++ converts it"
    )]
    {
        ms as i64
    }
}

pub struct Searcher {
    worker: Worker,
    tt: TranspositionTable,
    shared: SharedHistories,
    signals: Signals,
    sink: Box<dyn InfoSink>,
    hash_mb: usize,
    /// The trace file now open, so an unchanged option keeps it.
    #[cfg(feature = "search-trace")]
    trace_path: String,
}

impl Searcher {
    /// A searcher that writes its output to `sink`, with the default
    /// table size.
    pub fn with_sink(sink: Box<dyn InfoSink>) -> Self {
        let hash_mb = EngineOptions::default().hash_mb;
        let mut tt = TranspositionTable::default();
        if tt.resize(hash_mb, 1).is_err() {
            let _ = tt.resize(1, 1);
        }
        let mut searcher = Self {
            worker: Worker::new(0, 0, 1, true),
            tt,
            shared: SharedHistories::new(1),
            signals: Signals::default(),
            sink,
            hash_mb,
            #[cfg(feature = "search-trace")]
            trace_path: String::new(),
        };
        searcher.new_game();
        searcher
    }

    fn notice(&self, message: std::fmt::Arguments<'_>) {
        self.sink.line(&format!("info string {message}"));
    }

    pub fn configure(&mut self, options: &EngineOptions, hash: HashRequest) {
        self.configure_with(options, hash, SyzygyPathRequest::NotSent);
    }

    /// Applies the options the search reads: the table's size and, in a
    /// traced build, the trace file. Threads and tablebases are not yet
    /// read: the search runs one thread without tables.
    pub(crate) fn configure_with(
        &mut self,
        options: &EngineOptions,
        hash: HashRequest,
        _syzygy_path: SyzygyPathRequest,
    ) {
        if hash == HashRequest::Sent && options.hash_mb != self.hash_mb {
            if self.tt.resize(options.hash_mb, 1).is_ok() {
                self.hash_mb = options.hash_mb;
            } else {
                self.notice(format_args!(
                    "Unable to allocate Hash value {}; keeping {} MiB.",
                    options.hash_mb, self.hash_mb
                ));
                let _ = self.tt.resize(self.hash_mb, 1);
            }
        }
        #[cfg(feature = "search-trace")]
        if options.trace_file != self.trace_path {
            self.trace_path.clone_from(&options.trace_file);
            self.worker.trace = None;
            if !self.trace_path.is_empty() {
                match std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&self.trace_path)
                {
                    Ok(file) => {
                        self.worker.trace = Some(std::io::BufWriter::with_capacity(1 << 20, file));
                    }
                    Err(err) => self.notice(format_args!("Cannot open TraceFile: {err}")),
                }
            }
        }
    }

    pub(crate) fn clear_hash(&mut self) {
        self.tt.clear(1);
    }

    /// `ucinewgame`: the table, every history and the main thread's
    /// memory of the last search, cleared.
    pub fn new_game(&mut self) {
        self.tt.clear(1);
        self.worker.clear(&self.shared);
        if let Some(manager) = self.worker.manager.as_mut() {
            manager.clear();
        }
    }

    pub fn hashfull(&self) -> usize {
        crate::infra::to_usize(self.tt.hashfull(0))
    }

    /// One search of `root` to the options' limits; `poll` is asked every
    /// few hundred nodes whether the engine wants it stopped.
    pub fn search(
        &mut self,
        root: Board,
        options: &SearchOptions,
        emit_info: bool,
        mut poll: impl FnMut() -> SearchEvent,
    ) -> SearchResult {
        let start = now();
        let started = std::time::Instant::now();
        let request = &options.limits;
        let us = root.side_to_move();

        let mut limits = LimitsType {
            start_time: start,
            depth: request
                .depth
                .map_or(0, |d| i32::try_from(d).unwrap_or(MAX_PLY)),
            mate: request.mate.map_or(0, |m| i32::try_from(m).unwrap_or(0)),
            nodes: request.nodes,
            movetime: i64::try_from(request.move_time).unwrap_or(i64::MAX),
            movestogo: i32::try_from(request.movestogo).unwrap_or(0),
            infinite: i32::from(request.infinite),
            ponder_mode: request.ponder,
            searchmoves: request.search_moves.clone(),
            ..LimitsType::default()
        };
        let clock = |t: Option<usize>| t.map_or(0, |t| i64::try_from(t).unwrap_or(i64::MAX));
        limits.time = [clock(request.white_time), clock(request.black_time)];
        limits.inc = [
            i64::try_from(request.white_increment).unwrap_or(0),
            i64::try_from(request.black_increment).unwrap_or(0),
        ];

        // Each go starts these afresh (`ThreadPool::start_thinking`).
        self.signals.stop.store(false, Ordering::Relaxed);
        self.signals.increase_depth.store(true, Ordering::Relaxed);
        let worker = &mut self.worker;
        worker.nodes.store(0, Ordering::Relaxed);
        worker.tb_hits.store(0, Ordering::Relaxed);
        worker.best_move_changes.store(0, Ordering::Relaxed);
        worker.nmp_min_ply = 0;
        worker.root_depth = 0;
        worker.multi_pv = options.engine.multi_pv.max(1);
        worker.hce_scale = super::params::P.hce_scale();
        worker.reductions = super::worker::reductions_table();

        let mut pos = Position::new(root);
        pos.board_mut().reserve_history(MAX_PLY as usize + 16);
        let mut legal = crate::board::MoveList::new();
        pos.generate_all(&mut legal);
        worker.root_moves.clear();
        for &m in legal.iter() {
            if limits.searchmoves.is_empty()
                || limits
                    .searchmoves
                    .iter()
                    .any(|requested| requested.names(m))
            {
                worker.root_moves.push(RootMove::new(m));
            }
        }

        if let Some(manager) = worker.manager.as_mut() {
            manager.ponder.store(request.ponder, Ordering::Relaxed);
            manager.stop_on_ponderhit = false;
            manager.time_options = TimeOptions {
                nodestime: 0,
                move_overhead: move_overhead_ms(options.engine.move_overhead),
                ponder: options.engine.ponder,
            };
            let game_ply = 2 * i32::from(pos.board().fullmove().saturating_sub(1))
                + i32::from(us == Color::Black);
            let time_options = manager.time_options;
            manager.tm.init(
                &mut limits,
                us,
                game_ply,
                &time_options,
                &mut manager.original_time_adjust,
            );
        }
        worker.limits = limits;

        let mut exit = SearchExit::Stop;
        let mut ponderhit = false;
        let mut stop_poll = || match poll() {
            SearchEvent::None => false,
            SearchEvent::Stop => true,
            SearchEvent::Quit => {
                exit = SearchExit::Quit;
                true
            }
            SearchEvent::PonderHit => {
                ponderhit = true;
                false
            }
        };
        let sink: Option<&dyn InfoSink> = emit_info.then_some(&*self.sink);
        let outcome = Search::new(
            &mut self.worker,
            &self.tt,
            &self.shared,
            &self.signals,
            &mut stop_poll,
            sink,
        )
        .start_searching(&mut pos);

        SearchResult {
            bestmove: outcome.best_move,
            pondermove: outcome.ponder_move,
            score: outcome.score,
            depth: crate::infra::to_usize(outcome.depth),
            pv: outcome.pv,
            seldepth: crate::infra::to_usize(outcome.sel_depth),
            nodes: self.worker.nodes(),
            tb_hits: self.worker.tb_hits.load(Ordering::Relaxed),
            elapsed_ms: started.elapsed().as_millis(),
            exit,
            ponderhit,
        }
    }

    /// `nodes_at_depth <depth> <fen-file>`: each position searched to
    /// `depth` from cleared tables, one line `index nodes bestmove score`
    /// each, then the total; the oracle's command, so the two outputs diff.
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
            if let Some(out) = self.worker.trace.as_mut() {
                use std::io::Write;
                let _ = writeln!(out, "P {index} {fen}");
            }
            let mut options = SearchOptions {
                board: board.clone(),
                ..SearchOptions::default()
            };
            options.engine = engine.clone();
            options.limits.depth = Some(depth);
            let result = self.search(board, &options, false, || SearchEvent::None);
            total += result.nodes;
            crate::uci_println!(
                "{index} {} {} {}",
                result.nodes,
                result.bestmove,
                result.score
            );
            index += 1;
        }
        crate::uci_println!("nodes_at_depth positions {index} total {total} filtered 0");
        crate::infra::flush_stdout();
    }
}
