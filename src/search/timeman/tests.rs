use super::*;

/// One `go` of a game: the side to move, the game ply, the clocks
/// `[white, black]`, the increments, `movestogo`, `movetime`, and what
/// the reference computed: optimum, maximum and the `movetime` after `init`.
struct Go {
    us: Color,
    ply: i32,
    time: [TimePoint; 2],
    inc: [TimePoint; 2],
    movestogo: i32,
    movetime: TimePoint,
    optimum: TimePoint,
    maximum: TimePoint,
    movetime_after: TimePoint,
}

const W: Color = Color::White;
const B: Color = Color::Black;

const fn go(
    us: Color,
    ply: i32,
    time: [TimePoint; 2],
    inc: [TimePoint; 2],
    movestogo: i32,
    movetime: TimePoint,
    optimum: TimePoint,
    maximum: TimePoint,
    movetime_after: TimePoint,
) -> Go {
    Go {
        us,
        ply,
        time,
        inc,
        movestogo,
        movetime,
        optimum,
        maximum,
        movetime_after,
    }
}

const fn options(nodestime: TimePoint, move_overhead: TimePoint, ponder: bool) -> TimeOptions {
    TimeOptions {
        nodestime,
        move_overhead,
        ponder,
    }
}

const DEFAULT: TimeOptions = options(0, 10, false);
const NB: TimePoint = TimeManagement::NO_BOUND;

/// The nodes each reference search searched (`go ... depth 1` from the
/// starting position), which nodes-as-time mode charges after each move.
const NODES_SEARCHED: i64 = 22;

/// The reference: every row was produced by the reference search, built for
/// x86-64-bmi2 with MinGW-w64 GCC, with a debug print of `optimum()`,
/// `maximum()` and `limits.movetime` after `tm.init`. Each game began with
/// `ucinewgame` (a fresh `TimeManagement` and `originalTimeAdjust = -1`);
/// the moves of one game followed each other without it. The ply is the
/// position's `game_ply()`, set by the FEN's side to move and move number.
///
/// Those rows were the reference's constants'. Since the clock was fitted on
/// Rarog (RAR-R53) they are the fitted constants', recomputed by a replay of
/// `init` written apart from this one, which reproduces every reference row
/// at the reference's constants; 16 of the 28 rows moved.
fn games() -> Vec<(&'static str, TimeOptions, Vec<Go>)> {
    vec![
        (
            "sudden death, white",
            DEFAULT,
            vec![go(W, 0, [60_000, 60_000], [0, 0], 0, 0, 1248, 8040, 0)],
        ),
        (
            "sudden death, black",
            DEFAULT,
            vec![go(B, 1, [60_000, 60_000], [0, 0], 0, 0, 1346, 8672, 0)],
        ),
        (
            "10+0.1",
            DEFAULT,
            vec![go(W, 20, [10_000, 10_000], [100, 100], 0, 0, 483, 3111, 0)],
        ),
        (
            "180+1.8, black ahead",
            DEFAULT,
            vec![go(
                B,
                41,
                [180_000, 175_000],
                [1800, 1800],
                0,
                0,
                18867,
                121_560,
                0,
            )],
        ),
        (
            "40 moves in 5 minutes",
            DEFAULT,
            vec![go(W, 10, [300_000, 300_000], [0, 0], 40, 0, 7234, 41233, 0)],
        ),
        (
            "last move of a cycle",
            DEFAULT,
            vec![go(W, 30, [5000, 2000], [0, 0], 1, 0, 4400, 4400, 0)],
        ),
        (
            "half a second",
            DEFAULT,
            vec![go(W, 60, [500, 600], [0, 0], 0, 0, 3, 19, 0)],
        ),
        (
            "40 ms, black",
            DEFAULT,
            vec![go(B, 61, [40, 50], [0, 0], 0, 0, 1, 6, 0)],
        ),
        (
            "one millisecond",
            DEFAULT,
            vec![go(W, 0, [1, 1000], [0, 0], 0, 0, 1, 1, 0)],
        ),
        (
            "behind on the clock",
            DEFAULT,
            vec![go(W, 14, [30_000, 60_000], [500, 500], 0, 0, 1366, 8801, 0)],
        ),
        (
            "Move Overhead 100",
            options(0, 100, false),
            vec![go(W, 8, [20_000, 20_000], [200, 200], 0, 0, 672, 4329, 0)],
        ),
        (
            "ponder",
            options(0, 10, true),
            vec![go(
                W,
                6,
                [60_000, 60_000],
                [1000, 1000],
                0,
                0,
                4240,
                21854,
                0,
            )],
        ),
        (
            "ponder, 20 moves",
            options(0, 10, true),
            vec![go(B, 25, [90_000, 90_000], [0, 0], 20, 0, 6142, 17199, 0)],
        ),
        (
            "10 moves in 0.9 s",
            DEFAULT,
            vec![go(W, 50, [900, 900], [0, 0], 10, 0, 102, 244, 0)],
        ),
        (
            "5 moves with increment, black",
            DEFAULT,
            vec![go(
                B,
                71,
                [20_000, 25_000],
                [300, 300],
                5,
                0,
                7786,
                14404,
                0,
            )],
        ),
        (
            "ten hours",
            DEFAULT,
            vec![go(
                W,
                2,
                [36_000_000, 36_000_000],
                [0, 0],
                0,
                0,
                1_762_032,
                11_352_772,
                0,
            )],
        ),
        (
            "ply 200",
            DEFAULT,
            vec![go(W, 200, [3000, 3000], [30, 30], 0, 0, 325, 2093, 0)],
        ),
        (
            "no clock for the side to move",
            DEFAULT,
            vec![go(W, 0, [0, 60_000], [0, 0], 0, 0, NB, NB, 0)],
        ),
        (
            "three moves of one game",
            DEFAULT,
            vec![
                go(W, 0, [60_000, 60_000], [600, 600], 0, 0, 1943, 12518, 0),
                go(W, 2, [59_000, 59_500], [600, 600], 0, 0, 2201, 14181, 0),
                go(W, 4, [58_100, 59_000], [600, 600], 0, 0, 2418, 15579, 0),
            ],
        ),
        (
            "nodestime 600",
            options(600, 10, false),
            vec![
                go(
                    W,
                    0,
                    [10_000, 10_000],
                    [100, 100],
                    0,
                    0,
                    281_826,
                    1_815_804,
                    0,
                ),
                go(W, 2, [9500, 9800], [100, 100], 0, 0, 324_522, 2_090_895, 0),
            ],
        ),
        (
            "nodestime 250, cyclic",
            options(250, 10, false),
            vec![
                go(B, 1, [4000, 4000], [0, 0], 2, 0, 439_852, 668_575, 0),
                go(B, 3, [2000, 3000], [0, 0], 1, 0, 879_980, 879_980, 0),
                go(B, 5, [4500, 4100], [0, 0], 40, 0, 43_723, 249_221, 0),
            ],
        ),
        (
            "nodestime 100, movetime",
            options(100, 10, false),
            vec![go(
                W,
                0,
                [5000, 5000],
                [0, 0],
                0,
                300,
                11_284,
                63_568,
                30_000,
            )],
        ),
        (
            "Move Overhead 1000, 1.5 s",
            options(0, 1000, false),
            vec![go(W, 18, [1500, 1500], [100, 100], 0, 0, 1, 5, 0)],
        ),
    ]
}

#[test]
fn the_bounds_equal_the_reference() {
    let mut rows = 0;
    for (name, options, moves) in games() {
        let mut tm = TimeManagement::default();
        let mut original_time_adjust = -1.0;
        for (i, m) in moves.iter().enumerate() {
            let mut limits = LimitsType {
                time: m.time,
                inc: m.inc,
                movestogo: m.movestogo,
                movetime: m.movetime,
                depth: 1,
                ..LimitsType::default()
            };
            tm.init(
                &mut limits,
                m.us,
                m.ply,
                &options,
                &mut original_time_adjust,
            );
            assert_eq!(
                (tm.optimum(), tm.maximum(), limits.movetime),
                (m.optimum, m.maximum, m.movetime_after),
                "{name}, move {i}"
            );
            if limits.npmsec != 0 {
                tm.advance_nodes_time(NODES_SEARCHED - limits.inc[m.us as usize]);
            }
            rows += 1;
        }
    }
    assert!(rows >= 12);
}

#[test]
fn the_game_adjustment_is_set_once() {
    let mut tm = TimeManagement::default();
    let mut adjust = -1.0;
    let mut limits = LimitsType {
        time: [60_000, 60_000],
        inc: [600, 600],
        ..LimitsType::default()
    };
    tm.init(&mut limits, W, 0, &DEFAULT, &mut adjust);
    // time_left = 60000 + 600 * (mtg - 1) - 10 * (overhead moves + mtg),
    // 88880 at a horizon of 50 moves.
    let mtg = P.tm_mtg_cap();
    let time_left = 60_000 + 600 * (mtg - 1) - 10 * (P.tm_overhead_moves() + mtg);
    let expected = 0.3272 * f64::from(time_left).log10() - 0.4141;
    assert_eq!(adjust.to_bits(), expected.to_bits());
    limits.time = [1000, 1000];
    tm.init(&mut limits, W, 2, &DEFAULT, &mut adjust);
    assert_eq!(adjust.to_bits(), expected.to_bits());
}

#[test]
fn nodes_time_charges_the_budget_and_never_below_zero() {
    let mut tm = TimeManagement::default();
    let mut adjust = -1.0;
    let mut limits = LimitsType {
        time: [1000, 1000],
        ..LimitsType::default()
    };
    tm.init(&mut limits, W, 0, &options(10, 10, false), &mut adjust);
    assert_eq!(limits.time[0], 10_000);
    assert_eq!(limits.npmsec, 10);
    assert_eq!(tm.elapsed(|| 1234), 1234);
    tm.advance_nodes_time(4000);
    assert_eq!(tm.available_nodes, 6000);
    tm.advance_nodes_time(1_000_000);
    assert_eq!(tm.available_nodes, 0);
    tm.clear();
    assert_eq!((tm.available_nodes, tm.previous_moves_to_go), (-1, 0));
}

#[test]
fn elapsed_reads_the_clock_outside_nodes_time() {
    let mut tm = TimeManagement::default();
    let mut limits = LimitsType {
        start_time: now(),
        ..LimitsType::default()
    };
    tm.init(&mut limits, B, 0, &DEFAULT, &mut -1.0);
    let elapsed = tm.elapsed(|| unreachable!("the clock mode does not count nodes"));
    assert!((0..10_000).contains(&elapsed));
    assert!(!limits.use_time_management());
    limits.time[1] = 5;
    assert!(limits.use_time_management());
}
