//! The search threads: the engine's own thread runs the main search, and each
//! helper is an OS thread that owns its worker and root position and runs the
//! jobs the pool hands it, one at a time. Between jobs the pool may read a helper's state; during one, only the helper touches it.

use std::any::Any;
use std::ops::Deref;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use crate::board::Move;
use crate::eval::network::SharedNetwork;
use crate::syzygy::Tablebases;

use super::history::SharedHistories;
use super::position::Position;
use super::tt::TranspositionTable;
use super::types::{VALUE_INFINITE, Value, is_decisive, is_loss, is_win};
use super::worker::{RootMove, Signals, Worker};

/// A count one search thread writes and the main thread reads: the nodes
/// it searched, its tablebase hits or how often its best move changed, for
/// the search now running. Relaxed: a reader needs a recent value, not an
/// ordered one. Each sits on its own cache line, so one thread's counting
/// never slows another's.
#[derive(Debug, Default)]
#[repr(align(64))]
pub struct Counter(AtomicU64);

impl Deref for Counter {
    type Target = AtomicU64;

    #[inline(always)]
    fn deref(&self) -> &AtomicU64 {
        &self.0
    }
}

/// One thread's counters, as the main thread holds them.
#[derive(Clone, Debug)]
pub struct ThreadCounters {
    pub nodes: Arc<Counter>,
    pub tb_hits: Arc<Counter>,
    pub best_move_changes: Arc<Counter>,
}

impl ThreadCounters {
    pub fn of(worker: &Worker) -> Self {
        Self {
            nodes: Arc::clone(&worker.nodes),
            tb_hits: Arc::clone(&worker.tb_hits),
            best_move_changes: Arc::clone(&worker.best_move_changes),
        }
    }
}

/// Every thread's counters, the main thread's first, which the pool's totals
/// add up.
#[derive(Clone, Debug, Default)]
pub struct PoolCounters {
    threads: Vec<ThreadCounters>,
}

impl PoolCounters {
    pub fn new(threads: Vec<ThreadCounters>) -> Self {
        Self { threads }
    }

    /// The threads counted, at least one.
    pub fn size(&self) -> usize {
        self.threads.len().max(1)
    }

    pub fn nodes_searched(&self) -> u64 {
        self.threads
            .iter()
            .map(|t| t.nodes.load(Ordering::Relaxed))
            .sum()
    }

    pub fn tb_hits(&self) -> u64 {
        self.threads
            .iter()
            .map(|t| t.tb_hits.load(Ordering::Relaxed))
            .sum()
    }

    /// Adds up every thread's best-move changes and zeroes them, as the
    /// main thread does once per iteration.
    pub fn take_best_move_changes(&self) -> u64 {
        self.threads
            .iter()
            .map(|t| t.best_move_changes.swap(0, Ordering::Relaxed))
            .sum()
    }
}

/// What every thread of the engine shares: the transposition table, the
/// shared histories, the tablebases, and the signals of the search now
/// running.
pub struct SharedState {
    pub tt: TranspositionTable,
    pub histories: SharedHistories,
    pub tablebases: Tablebases,
    pub signals: Signals,
}

/// The least power of two not below `count`: 1 for 0 and 1.
pub fn next_power_of_two(count: usize) -> usize {
    count.max(1).next_power_of_two()
}

/// A helper's own state: its worker and the root position it searches.
pub struct ThreadState {
    pub worker: Box<Worker>,
    pub pos: Option<Position>,
}

/// A job a helper runs on its own state.
pub type Job = Box<dyn FnOnce(&mut ThreadState) + Send>;

/// The hand-over between the pool and one helper: the job, whether one is
/// running, and the order to leave.
#[derive(Default)]
struct Control {
    job: Option<Job>,
    busy: bool,
    exit: bool,
    /// A job's panic, carried to the thread that next waits for the helper,
    /// so it fails there instead of waiting for ever. A release build
    /// aborts at the panic instead.
    panic: Option<Box<dyn Any + Send>>,
}

struct Slot {
    control: Mutex<Control>,
    cv: Condvar,
    /// Locked by the helper for each job, and by the pool between jobs.
    state: Mutex<Option<ThreadState>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Slot {
    /// Waits until the helper has finished its job; a panic of that job
    /// panics here.
    fn wait_idle(&self) {
        if let Some(panic) = self.wait_quietly() {
            std::panic::resume_unwind(panic);
        }
    }

    /// Waits until the helper has finished its job, and returns its panic.
    fn wait_quietly(&self) -> Option<Box<dyn Any + Send>> {
        let mut control = lock(&self.control);
        while control.busy {
            control = self
                .cv
                .wait(control)
                .unwrap_or_else(PoisonError::into_inner);
        }
        control.panic.take()
    }

    /// Hands the helper a job, once it has finished the last one.
    fn run(&self, job: Job) {
        let mut control = lock(&self.control);
        while control.busy {
            control = self
                .cv
                .wait(control)
                .unwrap_or_else(PoisonError::into_inner);
        }
        control.job = Some(job);
        control.busy = true;
        drop(control);
        self.cv.notify_all();
    }

    /// The helper's loop: park until a job comes, run it, report it done.
    fn idle_loop(&self) {
        loop {
            let job = {
                let mut control = lock(&self.control);
                control.busy = false;
                self.cv.notify_all();
                while !control.busy {
                    control = self
                        .cv
                        .wait(control)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                if control.exit {
                    return;
                }
                control.job.take()
            };
            if let Some(job) = job {
                let mut state = lock(&self.state);
                if let Some(state) = state.as_mut() {
                    let ran = std::panic::catch_unwind(AssertUnwindSafe(|| job(state)));
                    if let Err(panic) = ran {
                        lock(&self.control).panic = Some(panic);
                    }
                }
            }
        }
    }
}

struct Helper {
    slot: Arc<Slot>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for Helper {
    fn drop(&mut self) {
        let _ = self.slot.wait_quietly();
        {
            let mut control = lock(&self.slot.control);
            control.exit = true;
            control.busy = true;
        }
        self.slot.cv.notify_all();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// The helper threads, numbered from 1; the main thread is the engine's.
#[derive(Default)]
pub struct ThreadPool {
    helpers: Vec<Helper>,
}

impl ThreadPool {
    /// Ends every helper, then starts `total - 1` new ones, each building
    /// its worker on its own thread for a pool of `total` threads that
    /// evaluate with `network`. Returns the helpers started, fewer when the
    /// system refuses a thread.
    pub fn set(&mut self, total: usize, network: Option<&SharedNetwork>) -> usize {
        self.helpers.clear();
        for idx in 1..total {
            let slot = Arc::new(Slot {
                control: Mutex::new(Control {
                    busy: true,
                    ..Control::default()
                }),
                cv: Condvar::new(),
                state: Mutex::new(None),
            });
            let thread_slot = Arc::clone(&slot);
            let network = network.cloned();
            let spawned = std::thread::Builder::new()
                .name(format!("rarog-search-{idx}"))
                .stack_size(crate::infra::THREAD_STACK_SIZE)
                .spawn(move || {
                    // The worker's tables are allocated and first touched on
                    // the thread that searches them.
                    let worker = Box::new(Worker::new(idx, idx, total, false, network));
                    *lock(&thread_slot.state) = Some(ThreadState { worker, pos: None });
                    thread_slot.idle_loop();
                });
            let Ok(handle) = spawned else {
                break;
            };
            slot.wait_idle();
            self.helpers.push(Helper {
                slot,
                handle: Some(handle),
            });
        }
        self.helpers.len()
    }

    /// The helpers' number.
    pub fn len(&self) -> usize {
        self.helpers.len()
    }

    /// Hands each helper the job `make` builds for its index (from 1).
    pub fn run_on_helpers(&self, mut make: impl FnMut(usize) -> Job) {
        for (i, helper) in self.helpers.iter().enumerate() {
            helper.slot.run(make(i + 1));
        }
    }

    /// Waits until every helper has finished its job.
    pub fn wait_for_search_finished(&self) {
        for helper in &self.helpers {
            helper.slot.wait_idle();
        }
    }

    /// Calls `f` on each helper's state in turn, between jobs.
    pub fn for_each_state(&self, mut f: impl FnMut(&mut ThreadState)) {
        for helper in &self.helpers {
            helper.slot.wait_idle();
            if let Some(state) = lock(&helper.slot.state).as_mut() {
                f(state);
            }
        }
    }

    /// Calls `f` on helper `idx`'s state (from 1), between jobs.
    pub fn with_state<R>(&self, idx: usize, f: impl FnOnce(&mut ThreadState) -> R) -> Option<R> {
        let helper = self.helpers.get(idx.checked_sub(1)?)?;
        helper.slot.wait_idle();
        lock(&helper.slot.state).as_mut().map(f)
    }
}

/// What the vote reads of one thread's best root move.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub score: Value,
    pub best_move: Move,
    pub pv_len: usize,
    pub inexact: bool,
}

impl Candidate {
    pub fn of(rm: &RootMove) -> Self {
        Self {
            score: rm.score,
            best_move: rm.pv[0],
            pv_len: rm.pv.len(),
            inexact: rm.is_inexact(),
        }
    }

    /// A proven win or loss: decisive, from a completed search.
    fn decisive(&self) -> bool {
        self.score != -VALUE_INFINITE && is_decisive(self.score) && !self.inexact
    }
}

/// The thread whose move is played: each thread votes for its best move with
/// its score above the lowest one plus 14; the thread whose move has the
/// most votes answers, the longer variation breaking a tie, except that a
/// proven result beats any vote and among proven results the shortest mate
/// or conversion wins. Returns the index into `threads`, the main thread
/// first.
pub fn get_best_thread(threads: &[Candidate]) -> usize {
    let min_score = threads
        .iter()
        .map(|t| t.score)
        .min()
        .unwrap_or(VALUE_INFINITE)
        .min(VALUE_INFINITE);

    let mut votes: Vec<(Move, i64)> = Vec::with_capacity(threads.len());
    for t in threads {
        let vote = i64::from(t.score) - i64::from(min_score) + 14;
        match votes.iter_mut().find(|(m, _)| *m == t.best_move) {
            Some((_, total)) => *total += vote,
            None => votes.push((t.best_move, vote)),
        }
    }
    let vote_of = |m: Move| {
        votes
            .iter()
            .find(|(v, _)| *v == m)
            .map_or(0, |(_, total)| *total)
    };

    let mut best = 0;
    for (i, new) in threads.iter().enumerate() {
        let current = &threads[best];
        let best_vote = vote_of(current.best_move);
        let new_vote = vote_of(new.best_move);

        if current.decisive() {
            // Between two decided scores, the quicker one.
            if new.decisive() && new.score.abs() > current.score.abs() {
                debug_assert!(
                    (is_win(current.score) && is_win(new.score))
                        || (is_loss(current.score) && is_loss(new.score))
                );
                best = i;
            }
        } else if new.decisive()
            || (!is_loss(new.score)
                && (new_vote > best_vote || (new_vote == best_vote && new.pv_len > current.pv_len)))
        {
            best = i;
        }
    }
    best
}

#[cfg(test)]
mod tests;
