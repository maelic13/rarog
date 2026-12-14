use super::*;
use crate::board::Board;
use crate::search::history::SharedHistories;
use crate::search::threads::ThreadCounters;
use crate::search::timeman::{LimitsType, now};
use crate::search::tt::TranspositionTable;
use crate::search::worker::{RootMove, Signals, Worker};

/// A main thread with its counters registered, a table and signals: what a
/// search's management reads.
struct Rig {
    worker: Worker,
    tt: TranspositionTable,
    shared: SharedHistories,
    signals: Signals,
}

impl Rig {
    fn new(root_moves: usize) -> Self {
        let mut worker = Worker::new(0, 0, 1, true);
        let counters = PoolCounters::new(vec![ThreadCounters::of(&worker)]);
        worker.manager.as_mut().unwrap().threads = counters;
        let board = Board::starting_position();
        for &m in board.generate_legal_moves().iter().take(root_moves) {
            worker.root_moves.push(RootMove::new(m));
        }
        let mut tt = TranspositionTable::default();
        tt.resize(1, 1).unwrap();
        Self {
            worker,
            tt,
            shared: SharedHistories::new(1),
            signals: Signals::default(),
        }
    }

    /// Sets the limits, with the clock started `elapsed_ms` ago, and the
    /// time manager's bounds from them.
    fn limits(&mut self, mut limits: LimitsType, elapsed_ms: i64) {
        limits.start_time = now() - elapsed_ms;
        let manager = self.worker.manager.as_mut().unwrap();
        let options = manager.time_options;
        manager.tm.init(
            &mut limits,
            crate::board::Color::White,
            0,
            &options,
            &mut manager.original_time_adjust,
        );
        self.worker.limits = limits;
    }

    fn manager(&self) -> &SearchManager {
        self.worker.manager.as_ref().unwrap()
    }

    fn stopped(&self) -> bool {
        self.signals.stop.load(Ordering::Relaxed)
    }

    /// Runs `f` on a search over the rig, answering the engine's poll with
    /// `event` once and nothing after.
    fn with_search<R>(&mut self, event: SearchEvent, f: impl FnOnce(&mut Search<'_>) -> R) -> R {
        let mut pending = Some(event);
        let mut poll = move || pending.take().unwrap_or(SearchEvent::None);
        let mut search = Search::new(
            &mut self.worker,
            &self.tt,
            &self.shared,
            &self.signals,
            &mut poll,
            None,
        );
        f(&mut search)
    }
}

fn clock(ms: i64, inc: i64) -> LimitsType {
    LimitsType {
        time: [ms, ms],
        inc: [inc, inc],
        ..LimitsType::default()
    }
}

#[test]
fn check_time_waits_its_call_count_before_reading_anything() {
    let mut rig = Rig::new(20);
    rig.limits(
        LimitsType {
            movetime: 10,
            ..LimitsType::default()
        },
        1000,
    );
    rig.worker.manager.as_mut().unwrap().calls_cnt = 3;
    rig.with_search(SearchEvent::Stop, |s| {
        s.check_time_manager();
        s.check_time_manager();
    });
    assert!(
        !rig.stopped(),
        "two calls of three read neither clock nor poll"
    );
    assert_eq!(rig.manager().calls_cnt, 1);
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(rig.stopped(), "the third call stops a spent movetime");
    assert_eq!(rig.manager().calls_cnt, 512, "the cadence restarts at 512");
}

#[test]
fn a_node_limit_checks_at_least_every_thousandth_of_its_nodes() {
    let mut rig = Rig::new(20);
    rig.limits(
        LimitsType {
            nodes: 50_000,
            ..LimitsType::default()
        },
        0,
    );
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(!rig.stopped());
    assert_eq!(rig.manager().calls_cnt, 48, "min(512, 50000 / 1024)");

    rig.worker.nodes.store(50_000, Ordering::Relaxed);
    rig.worker.manager.as_mut().unwrap().calls_cnt = 1;
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(rig.stopped(), "the node limit reached stops the search");
}

#[test]
fn movetime_stops_at_its_time_and_not_before() {
    let mut rig = Rig::new(20);
    rig.limits(
        LimitsType {
            movetime: 5000,
            ..LimitsType::default()
        },
        100,
    );
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(!rig.stopped());

    let mut rig = Rig::new(20);
    rig.limits(
        LimitsType {
            movetime: 100,
            ..LimitsType::default()
        },
        100,
    );
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(rig.stopped(), "elapsed >= movetime stops");
}

#[test]
fn the_clock_stops_past_the_maximum_and_never_while_pondering() {
    let mut rig = Rig::new(20);
    rig.limits(clock(1000, 0), 2000);
    assert!(rig.manager().tm.maximum() < 2000);
    rig.worker
        .manager
        .as_mut()
        .unwrap()
        .ponder
        .store(true, Ordering::Relaxed);
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(!rig.stopped(), "pondering ignores the clock");

    // `ponderhit` ends pondering at the next check, which then stops.
    rig.worker.manager.as_mut().unwrap().calls_cnt = 0;
    rig.with_search(SearchEvent::PonderHit, |s| s.check_time_manager());
    assert!(!rig.manager().ponder.load(Ordering::Relaxed));
    assert!(rig.stopped(), "past the maximum after ponderhit");
}

#[test]
fn stop_on_ponderhit_stops_at_the_first_check_after_ponderhit() {
    let mut rig = Rig::new(20);
    rig.limits(clock(60_000, 0), 10);
    {
        let manager = rig.worker.manager.as_mut().unwrap();
        manager.ponder.store(true, Ordering::Relaxed);
        manager.stop_on_ponderhit = true;
    }
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(!rig.stopped());
    rig.worker.manager.as_mut().unwrap().calls_cnt = 0;
    rig.with_search(SearchEvent::PonderHit, |s| s.check_time_manager());
    assert!(rig.stopped(), "well inside the maximum, yet stopped");
}

#[test]
fn stop_and_quit_from_the_engine_stop_the_search() {
    for event in [SearchEvent::Stop, SearchEvent::Quit] {
        let mut rig = Rig::new(20);
        rig.limits(LimitsType::default(), 0);
        rig.with_search(event, |s| s.check_time_manager());
        assert!(rig.stopped(), "{event:?}");
    }
}

#[test]
fn a_depth_limit_alone_never_stops_on_the_clock() {
    let mut rig = Rig::new(20);
    rig.limits(
        LimitsType {
            depth: 5,
            ..LimitsType::default()
        },
        1_000_000,
    );
    rig.with_search(SearchEvent::None, |s| s.check_time_manager());
    assert!(!rig.stopped());
}

/// Runs the iteration-end decision with the root's best score `score`.
fn decide(rig: &mut Rig, score: Value, depth: i32) -> (f64, f64) {
    rig.worker.root_moves[0].score = score;
    rig.worker.root_depth = depth;
    let mut time_reduction = 1.0;
    let mut changes = 0.0;
    rig.with_search(SearchEvent::None, |s| {
        s.check_iteration_time(1000, 1, 0, 1, &mut time_reduction, &mut changes);
    });
    (time_reduction, changes)
}

#[test]
fn without_a_clock_the_iteration_decides_nothing() {
    let mut rig = Rig::new(20);
    rig.limits(
        LimitsType {
            movetime: 10,
            ..LimitsType::default()
        },
        1_000_000,
    );
    let (reduction, _) = decide(&mut rig, 0, 10);
    assert!(!rig.stopped());
    assert!(
        (reduction - 1.0).abs() < f64::EPSILON,
        "time reduction untouched"
    );
}

#[test]
fn an_iteration_past_its_time_stops_or_waits_for_ponderhit() {
    let mut rig = Rig::new(20);
    rig.limits(clock(10_000, 0), 9_000);
    let (reduction, _) = decide(&mut rig, 0, 10);
    assert!(rig.stopped());
    // interpolate(10 - 1, 4.96, 18.79, 0.639, 1.712), inside the clamp.
    let expected = 0.639 + (1.712 - 0.639) * (9.0 - 4.96) / (18.79 - 4.96);
    assert!((reduction - expected).abs() < 1e-12);

    let mut rig = Rig::new(20);
    rig.limits(clock(10_000, 0), 9_000);
    rig.worker
        .manager
        .as_mut()
        .unwrap()
        .ponder
        .store(true, Ordering::Relaxed);
    decide(&mut rig, 0, 10);
    assert!(!rig.stopped(), "pondering does not stop");
    assert!(rig.manager().stop_on_ponderhit, "it stops at ponderhit");
}

#[test]
fn a_short_mate_stops_at_once_and_a_long_one_does_not() {
    let mut rig = Rig::new(20);
    rig.limits(clock(600_000, 0), 0);
    decide(&mut rig, mate_in(3), 4);
    assert!(rig.stopped(), "mate in 3 plies or less is final");

    let mut rig = Rig::new(20);
    rig.limits(clock(600_000, 0), 0);
    decide(&mut rig, mate_in(5), 4);
    assert!(!rig.stopped());

    let mut rig = Rig::new(20);
    rig.limits(clock(600_000, 0), 0);
    decide(&mut rig, mated_in(2), 4);
    assert!(rig.stopped(), "mated in 2 plies is final");
}

#[test]
fn a_single_legal_move_thinks_half_a_second_at_most() {
    let mut rig = Rig::new(1);
    rig.limits(clock(600_000, 0), 600);
    assert!(rig.manager().tm.optimum() > 600);
    decide(&mut rig, 0, 3);
    assert!(rig.stopped(), "600 ms past the 500 ms cap");

    let mut rig = Rig::new(1);
    rig.limits(clock(600_000, 0), 300);
    decide(&mut rig, 0, 3);
    assert!(!rig.stopped(), "300 ms is inside the cap");
    assert!(
        !rig.signals.increase_depth.load(Ordering::Relaxed),
        "but past half of it the next iteration repeats the depth"
    );
}

#[test]
fn best_move_changes_age_by_half_and_are_taken_from_every_thread() {
    let mut rig = Rig::new(20);
    rig.limits(clock(600_000, 0), 0);
    rig.worker.best_move_changes.store(3, Ordering::Relaxed);
    let mut time_reduction = 1.0;
    let mut changes = 4.0;
    rig.with_search(SearchEvent::None, |s| {
        s.check_iteration_time(1000, 1, 0, 1, &mut time_reduction, &mut changes);
    });
    assert!((changes - 5.0).abs() < f64::EPSILON, "4 / 2 + 3");
    assert_eq!(rig.worker.best_move_changes.load(Ordering::Relaxed), 0);
}

#[test]
fn interpolate_is_the_line_through_its_points() {
    assert!((interpolate(4.96, 4.96, 18.79, 0.639, 1.712) - 0.639).abs() < 1e-15);
    assert!((interpolate(18.79, 4.96, 18.79, 0.639, 1.712) - 1.712).abs() < 1e-12);
    assert!((interpolate(75800.0, 75800.0, 104_510.0, 0.969, 0.714) - 0.969).abs() < 1e-15);
}

#[test]
fn a_new_game_resets_what_one_search_tells_the_next() {
    let mut manager = SearchManager {
        calls_cnt: 7,
        best_previous_score: 12,
        best_previous_average_score: 13,
        previous_time_reduction: 1.4,
        original_time_adjust: 0.9,
        ..SearchManager::default()
    };
    manager.clear();
    assert_eq!(manager.calls_cnt, 0);
    assert_eq!(manager.best_previous_score, VALUE_INFINITE);
    assert_eq!(manager.best_previous_average_score, VALUE_INFINITE);
    assert!((manager.previous_time_reduction - 0.85).abs() < f64::EPSILON);
    assert!((manager.original_time_adjust + 1.0).abs() < f64::EPSILON);
}

#[test]
fn a_move_that_keeps_failing_high_stops_at_twice_its_target() {
    // Nine seconds into a search whose maximum is far off.
    let stops = |target: Option<f64>, failing_high: bool, ponder: bool| {
        let mut rig = Rig::new(20);
        rig.limits(clock(600_000, 0), 9_000);
        assert!(rig.manager().tm.maximum() > 20_000);
        let manager = rig.worker.manager.as_mut().unwrap();
        manager.target = target;
        manager.failing_high = failing_high;
        manager.ponder.store(ponder, Ordering::Relaxed);
        manager.calls_cnt = 0;
        rig.with_search(SearchEvent::None, |s| s.check_time_manager());
        rig.stopped()
    };
    assert!(stops(Some(4_000.0), true, false), "past twice 4 s");
    assert!(!stops(Some(5_000.0), true, false), "short of twice 5 s");
    assert!(!stops(Some(4_000.0), false, false), "no fail high open");
    assert!(!stops(None, true, false), "no iteration has set a target");
    assert!(!stops(Some(4_000.0), true, true), "pondering does not stop");
}

#[test]
fn an_iteration_sets_the_target_the_next_one_is_held_to() {
    let mut rig = Rig::new(20);
    rig.limits(clock(600_000, 0), 0);
    assert!(rig.manager().target.is_none());
    decide(&mut rig, 0, 10);
    let target = rig.manager().target.unwrap();
    assert!(target > 0.0 && target < rig.manager().tm.maximum() as f64);
}
