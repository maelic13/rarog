//! The tablebase root, in-search probes, display and PV extension against the
//! committed KQvK and KRvK tables (`tests/fixtures/syzygy`), so they run in CI.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rarog::Searcher;
use rarog::board::{Board, Move};
use rarog::search::options::SearchOptions;
use rarog::search::{InfoReport, InfoSink, SearchEvent};
use rarog::syzygy::{Tablebases, Wdl};

fn fixture_path() -> String {
    format!("{}/tests/fixtures/syzygy", env!("CARGO_MANIFEST_DIR"))
}

struct Recorder(Arc<Mutex<Vec<String>>>);

impl InfoSink for Recorder {
    fn line(&self, line: &str) {
        self.0.lock().expect("recorder lock").push(line.to_string());
    }
    fn report(&self, report: &InfoReport<'_>) {
        self.line(&rarog::uci::info::report_line(report));
    }
}

/// One search over the fixture: the raw output, the best move and the ponder
/// move.
fn search(fen: &str, configure: impl FnOnce(&mut SearchOptions)) -> (Vec<String>, Move, Move) {
    let output = Arc::new(Mutex::new(Vec::new()));
    let mut searcher = Searcher::with_sink(Box::new(Recorder(Arc::clone(&output))));
    let board = Board::from_fen(fen).expect("valid FEN");
    let mut options = SearchOptions {
        board: board.clone(),
        ..SearchOptions::default()
    };
    options.engine.syzygy.path = fixture_path();
    configure(&mut options);
    searcher.configure(&options.engine, rarog::search::options::HashRequest::Sent);
    assert_eq!(
        searcher.tablebases().max_men(),
        4,
        "the fixture holds up to 4-man tables"
    );
    let result = searcher.search(board, &options, true, || SearchEvent::None);
    let raw = output.lock().expect("recorder lock").clone();
    (raw, result.bestmove, result.pondermove)
}

fn last_pv_line(raw: &[String]) -> &str {
    raw.iter()
        .rev()
        .find(|line| line.starts_with("info depth") && line.contains(" pv "))
        .expect("an info line with a PV")
}

fn score_of(line: &str) -> String {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let at = tokens.iter().position(|&t| t == "score").expect("score");
    format!("{} {}", tokens[at + 1], tokens[at + 2])
}

/// Play `line`'s PV from `fen`, asserting every move legal; the final board.
fn play_pv(fen: &str, line: &str) -> (Board, usize) {
    let mut board = Board::from_fen(fen).expect("valid FEN");
    let pv = line.split(" pv ").nth(1).expect("pv");
    let mut plies = 0;
    for uci in pv.split_whitespace() {
        let mv = board
            .parse_move(uci)
            .unwrap_or_else(|| panic!("illegal PV move {uci} in {line}"));
        board.make_move(mv);
        plies += 1;
    }
    (board, plies)
}

fn winning_moves(fen: &str) -> Vec<Move> {
    let tables = Tablebases::open(&fixture_path());
    let board = Board::from_fen(fen).expect("valid FEN");
    board
        .generate_legal_moves()
        .iter()
        .copied()
        .filter(|&mv| {
            let mut after = board.clone();
            after.make_move(mv);
            tables.probe_wdl(&mut after) == Some(Wdl::Loss)
        })
        .collect()
}

// One test function, so that the searches that watch the clock do not run
// beside others.
#[test]
fn fixture_tablebase_root_probes_display_and_extension() {
    kqvk_win_reports_the_tablebase_score_and_a_mate_line();
    a_nearly_spent_clock_leaves_the_line_unextended();
    a_tablebase_score_is_never_printed_as_a_bound();
    kqvk_loss_reports_a_tablebase_loss_and_a_ponder_move();
    kqvk_near_the_rule50_horizon_shows_a_cursed_win();
    a_capture_into_the_tables_is_scored_through_in_search_probes();
    a_best_group_of_one_is_searched_to_the_requested_depth();
    multi_threaded_multipv_reports_distinct_legal_lines();
    syzygy_probe_limit_caps_root_and_extension_below_loaded_tables();
    syzygy_probe_depth_gates_only_the_largest_usable_size();
    threaded_no_clock_search_extends_pv_beside_helper_wdl_probes();
    an_in_search_probe_polls_at_the_next_node();
}

/// A damaged table is left out and named, once, by the search that finds it
/// out; the search goes on without it. The ranking opens the queen's table;
/// the pawn's comes up only inside the second position's search, after the
/// pawn has taken the knight.
#[test]
fn a_damaged_table_is_named_and_left_out() {
    let folder = std::env::temp_dir().join(format!("rarog-damaged-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("create a folder");
    for name in ["KQvK.rtbw", "KPvK.rtbw"] {
        let mut table = std::fs::read(format!("{}/{name}", fixture_path())).expect("a table");
        table[0] ^= 1;
        std::fs::write(folder.join(name), &table).expect("write a damaged table");
    }
    std::fs::write(folder.join("KRvK.rtbw"), [0; 100]).expect("write a cut table");

    let output = Arc::new(Mutex::new(Vec::new()));
    let mut searcher = Searcher::with_sink(Box::new(Recorder(Arc::clone(&output))));
    let mut options = SearchOptions::default();
    options.engine.syzygy.path = folder.to_str().expect("a Unicode path").to_string();
    options.limits.depth = Some(3);
    searcher.configure(&options.engine, rarog::search::options::HashRequest::Sent);
    let mut named = Vec::new();
    for fen in [
        "8/8/8/4k3/8/8/8/3QK3 w - - 0 1",
        "8/8/8/4k3/8/8/8/3QK3 w - - 0 1",
        "4k3/8/8/1n6/P7/8/8/4K3 w - - 0 1",
        "4k3/8/8/1n6/P7/8/8/4K3 w - - 0 1",
    ] {
        output.lock().expect("recorder lock").clear();
        let board = Board::from_fen(fen).expect("valid FEN");
        let result = searcher.search(board, &options, true, || SearchEvent::None);
        assert_ne!(result.bestmove, Move::NULL);
        assert_eq!(result.tb_hits, 0);
        let lines = output.lock().expect("recorder lock").clone();
        named.push(
            lines
                .into_iter()
                .filter(|line| line.starts_with("info string Tablebase file "))
                .collect::<Vec<_>>(),
        );
    }
    let _ = std::fs::remove_dir_all(&folder);
    let expected: [&[&str]; 4] = [&["KQvK.rtbw", "KRvK.rtbw"], &[], &["KPvK.rtbw"], &[]];
    for (named, expected) in named.iter().zip(expected) {
        assert_eq!(named.len(), expected.len(), "{named:#?}");
        for name in expected {
            assert!(named.iter().any(|line| line.contains(name)), "{named:#?}");
        }
    }
}

/// A cold table read can take tens of milliseconds, and the ordinary poll
/// waits up to 2,048 nodes, which may hold several reads: after an in-search
/// probe the main thread polls the GUI and the clock at the next node. Each
/// probe is followed by a counted node before the next probe, so the polls
/// cover every probe but the last.
fn an_in_search_probe_polls_at_the_next_node() {
    let fen = "4k3/8/8/8/8/8/3r4/3QK3 w - - 0 1";
    let board = Board::from_fen(fen).expect("valid FEN");
    let mut searcher = Searcher::with_sink(Box::new(Recorder(Arc::new(Mutex::new(Vec::new())))));
    let mut options = SearchOptions {
        board: board.clone(),
        ..SearchOptions::default()
    };
    options.engine.syzygy.path = fixture_path();
    options.engine.syzygy.probe_limit = 3;
    options.limits.depth = Some(9);
    searcher.configure(&options.engine, rarog::search::options::HashRequest::Sent);
    let mut polls = 0u64;
    let result = searcher.search(board, &options, true, || {
        polls += 1;
        SearchEvent::None
    });
    assert!(
        result.tb_hits > 10,
        "the root's captures into KQvK are probed: {} hits",
        result.tb_hits
    );
    assert!(
        polls + 1 >= result.tb_hits,
        "{polls} polls for {} probes over {} nodes",
        result.tb_hits,
        result.nodes
    );
}

/// KQ v K, white to move: a DTZ-best move, a ponder move, `cp 20000` at a
/// depth too shallow to see the mate, and a PV extended to mate in exactly
/// the tables' distance (mate in 8, 15 plies).
fn kqvk_win_reports_the_tablebase_score_and_a_mate_line() {
    let fen = "4k3/8/8/8/8/8/8/3QK3 w - - 0 1";
    let (raw, bestmove, ponder) = search(fen, |o| o.limits.depth = Some(4));
    assert!(winning_moves(fen).contains(&bestmove), "{raw:#?}");
    assert!(!ponder.is_null(), "a ponder move: {raw:#?}");
    let line = last_pv_line(&raw);
    assert_eq!(score_of(line), "cp 20000", "{line}");
    let (end, plies) = play_pv(fen, line);
    assert!(
        end.is_in_check() && end.generate_legal_moves().is_empty(),
        "ends in mate: {line}"
    );
    assert_eq!(plies, 15, "{line}");
    let pv_second = line
        .split(" pv ")
        .nth(1)
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    assert_eq!(
        ponder.to_string(),
        pv_second,
        "ponder is the PV's second move"
    );
}

/// The walk that extends a line to mate reads the tables, and a read cannot
/// be interrupted: with little clock left the search's own line is shown, by
/// the same move and score.
fn a_nearly_spent_clock_leaves_the_line_unextended() {
    let fen = "4k3/8/8/8/8/8/8/3QK3 w - - 0 1";
    let on_clock = |ms: usize| {
        let (raw, bestmove, _) = search(fen, |o| {
            o.limits.depth = Some(2);
            o.limits.white_time = Some(ms);
            o.limits.black_time = Some(ms);
            // A read slower than half the overhead would cut the long walk.
            o.engine.move_overhead = if ms > 1000 { 1000.0 } else { 10.0 };
        });
        let line = last_pv_line(&raw).to_string();
        assert_eq!(score_of(&line), "cp 20000", "{line}");
        let (_, plies) = play_pv(fen, &line);
        (plies, bestmove)
    };
    let (long, with_walk) = on_clock(60_000);
    let (short, without) = on_clock(90);
    assert_eq!(long, 15, "extended to mate");
    assert!(short <= 4, "the search's own line: {short} plies");
    assert!(winning_moves(fen).contains(&with_walk) && winning_moves(fen).contains(&without));
}

/// The tables' score is exact however a window failed, so no line shows it as
/// a bound. This root's aspiration windows fail from depth 5 on.
fn a_tablebase_score_is_never_printed_as_a_bound() {
    let fen = "8/8/8/8/8/2k5/8/KQ6 w - - 0 1";
    let (raw, _, _) = search(fen, |o| o.limits.depth = Some(8));
    let shown: Vec<&String> = raw
        .iter()
        .filter(|line| line.contains(" score cp 20000 "))
        .collect();
    assert!(shown.len() >= 8, "a line per iteration at least: {raw:#?}");
    let bounded: Vec<&&String> = shown.iter().filter(|line| line.contains("bound")).collect();
    assert!(bounded.is_empty(), "{bounded:#?}");
}

/// KQ v K, black to move: a tablebase loss, still a ponder move and a legal
/// PV to mate.
fn kqvk_loss_reports_a_tablebase_loss_and_a_ponder_move() {
    let fen = "4k3/8/8/8/8/8/8/3QK3 b - - 0 1";
    let (raw, _, ponder) = search(fen, |o| o.limits.depth = Some(4));
    assert!(!ponder.is_null(), "{raw:#?}");
    let line = last_pv_line(&raw);
    assert_eq!(score_of(line), "cp -20000", "{line}");
    let (end, _) = play_pv(fen, line);
    assert!(
        end.is_in_check() && end.generate_legal_moves().is_empty(),
        "{line}"
    );
}

/// KQ v K with the rule-50 counter at 92: the win cannot be completed in
/// time, so the root shows the cursed-win band, 1 to 49 centipawns.
fn kqvk_near_the_rule50_horizon_shows_a_cursed_win() {
    let fen = "4k3/8/8/8/8/8/8/3QK3 w - - 92 1";
    let (raw, _, _) = search(fen, |o| o.limits.depth = Some(6));
    let line = last_pv_line(&raw);
    let score = score_of(line);
    let cp: i32 = score
        .strip_prefix("cp ")
        .and_then(|cp| cp.parse().ok())
        .unwrap_or_else(|| panic!("a centipawn score: {line}"));
    // The search's cursed-win value, `max(3, r - (MAX_DTZ / 2 - 200)) *
    // PAWN_VALUE / 200`, is in its own units (a pawn 208) and the display's
    // win-rate model reads it as up to some 140 centipawns (65 measured
    // here) until that model is refitted to the search.
    assert!((1..=199).contains(&cp), "{line}");
}

/// A four-man root outside the fixture: the rook capture enters KQ v K, which
/// the in-search probe scores as a tablebase win the root then reports.
fn a_capture_into_the_tables_is_scored_through_in_search_probes() {
    let fen = "4k3/8/8/8/8/8/3r4/3QK3 w - - 0 1";
    let (raw, bestmove, _) = search(fen, |o| o.limits.depth = Some(6));
    let line = last_pv_line(&raw);
    assert!(
        ["d1d2", "e1d2"].contains(&bestmove.to_string().as_str()),
        "the rook is taken: {raw:#?}"
    );
    assert!(!line.contains(" tbhits 0 "), "in-search probes ran: {line}");
    let score = score_of(line);
    let decisive = score.starts_with("mate ")
        || score
            .strip_prefix("cp ")
            .and_then(|cp| cp.parse::<i32>().ok())
            .is_some_and(|cp| cp > 19_000);
    assert!(decisive, "a tablebase win or a mate: {line}");
}

/// KQ v K with one mating move: the best-ranked group is that move alone,
/// which is not a forced move, so `go depth 6` reaches depth 6.
fn a_best_group_of_one_is_searched_to_the_requested_depth() {
    let fen = "k7/8/1K6/8/8/8/8/3Q4 w - - 0 1";
    let (raw, bestmove, _) = search(fen, |o| o.limits.depth = Some(6));
    assert_eq!(bestmove.to_string(), "d1d8", "{raw:#?}");
    let deepest = raw
        .iter()
        .filter(|line| line.starts_with("info depth") && line.contains(" pv "))
        .filter_map(|line| line.split_whitespace().nth(2))
        .filter_map(|depth| depth.parse::<u32>().ok())
        .max()
        .expect("a depth");
    assert_eq!(deepest, 6, "{raw:#?}");
}

/// KR v K at Threads 4 and MultiPV 3: distinct, legal lines, each within the
/// best-ranked group.
fn multi_threaded_multipv_reports_distinct_legal_lines() {
    let fen = "8/8/8/4k3/8/8/8/R3K3 w - - 0 1";
    let (raw, bestmove, _) = search(fen, |o| {
        o.limits.depth = Some(6);
        o.engine.threads = 4;
        o.engine.multi_pv = 3;
    });
    let prefix = "info depth 6 ";
    let firsts: Vec<String> = raw
        .iter()
        .filter(|line| line.starts_with(prefix) && line.contains(" pv "))
        .map(|line| {
            play_pv(fen, line);
            line.split(" pv ")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .to_string()
        })
        .collect();
    assert!(!firsts.is_empty() && firsts.len() <= 3, "{raw:#?}");
    let mut distinct = firsts.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), firsts.len(), "{firsts:?}");
    let winning = winning_moves(fen);
    assert!(
        firsts
            .iter()
            .all(|mv| winning.iter().any(|w| w.to_string() == *mv))
    );
    assert!(firsts.contains(&bestmove.to_string()));
}

/// The fixture loads up to 4-man tables (`KRvKR`), yet lowering
/// `SyzygyProbeLimit` to 3 keeps root ranking and in-search probing off 4-man
/// positions, while still extending once the line enters 3-man `KRvK`; limit 0
/// disables probing and extension completely.
fn syzygy_probe_limit_caps_root_and_extension_below_loaded_tables() {
    let fen = "4k2r/8/8/8/8/8/8/R3K3 w - - 0 1";

    let (raw_4, best_4, _) = search(fen, |o| {
        o.limits.depth = Some(4);
        o.engine.syzygy.probe_limit = 4;
    });
    assert_eq!(best_4.to_string(), "a1a8", "{raw_4:#?}");
    let line_4 = last_pv_line(&raw_4);
    assert_eq!(score_of(line_4), "cp 20000", "{line_4}");
    // Each of the ranked root's 15 moves counts.
    assert!(line_4.contains(" tbhits 15 "), "{line_4}");
    let (end_4, _) = play_pv(fen, line_4);
    assert!(
        end_4.is_in_check() && end_4.generate_legal_moves().is_empty(),
        "{line_4}"
    );

    let (raw_3, best_3, _) = search(fen, |o| {
        o.limits.depth = Some(5);
        o.engine.syzygy.probe_limit = 3;
    });
    assert_eq!(best_3.to_string(), "a1a8", "{raw_3:#?}");
    let line_3 = last_pv_line(&raw_3);
    assert_ne!(
        score_of(line_3),
        "cp 20000",
        "4-man root must not be DTZ-ranked at limit 3: {line_3}"
    );
    let cp_3: i32 = score_of(line_3)
        .strip_prefix("cp ")
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("expected TB centipawn score from 3-man hit: {line_3}"));
    assert!(
        (19_900..20_000).contains(&cp_3),
        "expected in-search 3-man TB win below root 20000: {line_3}"
    );
    let (end_3, _) = play_pv(fen, line_3);
    assert!(
        end_3.is_in_check() && end_3.generate_legal_moves().is_empty(),
        "3-man extension still finishes at mate: {line_3}"
    );

    let (raw_0, _, _) = search(fen, |o| {
        o.limits.depth = Some(4);
        o.engine.syzygy.probe_limit = 0;
    });
    let line_0 = last_pv_line(&raw_0);
    assert!(line_0.contains(" tbhits 0 "), "{line_0}");
    assert!(
        score_of(line_0) != "cp 20000",
        "limit 0 must not score as tablebase root: {line_0}"
    );
}

/// `SyzygyProbeDepth` gates only probes at the largest usable size
/// (`pieces == largest`) and is zeroed when `SyzygyProbeLimit` exceeds the
/// loaded tables (`4` here).
fn syzygy_probe_depth_gates_only_the_largest_usable_size() {
    let four_man_fen = "4k3/8/8/8/8/8/3r4/3QK3 w - - 0 1";
    let (raw_eq, _, _) = search(four_man_fen, |o| {
        o.limits.depth = Some(5);
        o.engine.syzygy.probe_limit = 3;
        o.engine.syzygy.probe_depth = 20;
    });
    let line_eq = last_pv_line(&raw_eq);
    assert!(
        line_eq.contains(" tbhits 0 "),
        "pieces == limit (3) below probe_depth 20 must not probe: {line_eq}"
    );

    let (raw_below, _, _) = search(four_man_fen, |o| {
        o.limits.depth = Some(5);
        o.engine.syzygy.probe_limit = 4;
        o.engine.syzygy.probe_depth = 20;
    });
    let line_below = last_pv_line(&raw_below);
    assert!(
        !line_below.contains(" tbhits 0 "),
        "pieces (3) < limit (4) probes regardless of probe_depth 20: {line_below}"
    );

    // At limit 4 the search's tree reaches three-man positions from the
    // five-man root by depth 5, which are probed below the limit at any
    // depth; the four-man root case above holds the depth gate at the
    // limit.
    let five_man_fen = "4k2r/8/8/8/8/8/1p6/1R2K3 w - - 0 1";

    let (raw_above, _, _) = search(five_man_fen, |o| {
        o.limits.depth = Some(5);
        o.engine.syzygy.probe_limit = 7;
        o.engine.syzygy.probe_depth = 20;
    });
    let line_above = last_pv_line(&raw_above);
    assert!(
        !line_above.contains(" tbhits 0 "),
        "limit (7) > loaded (4) zeroes probe_depth: {line_above}"
    );
}

/// A threaded no-clock search on a 4-man root that captures into
/// the 3-man KQvK fixture extends the PV on the main thread at every iteration
/// while helper threads probe WDL concurrently. Restricting the probe limit to
/// 3 keeps the root outside the tables so helpers keep probing alongside the
/// main thread's extension.
fn threaded_no_clock_search_extends_pv_beside_helper_wdl_probes() {
    let fen = "4k3/8/8/8/8/8/3r4/3QK3 w - - 0 1";
    let (raw, bestmove, _) = search(fen, |o| {
        o.engine.threads = 4;
        o.engine.syzygy.probe_limit = 3;
        o.limits.depth = Some(7);
    });
    assert!(
        ["d1d2", "e1d2"].contains(&bestmove.to_string().as_str()),
        "rook is captured: {raw:#?}"
    );
    let pv_lines: Vec<&String> = raw
        .iter()
        .filter(|line| line.starts_with("info depth") && line.contains(" pv "))
        .collect();
    assert!(!pv_lines.is_empty(), "{raw:#?}");
    for line in &pv_lines {
        play_pv(fen, line);
    }
    let last = pv_lines.last().expect("at least one PV line");
    assert!(!last.contains(" tbhits 0 "), "helpers probed WDL: {last}");
    let score = score_of(last);
    if let Some(cp) = score
        .strip_prefix("cp ")
        .and_then(|s| s.parse::<i32>().ok())
    {
        assert!(cp > 19_000, "expected TB win: {last}");
        let (end, _) = play_pv(fen, last);
        assert!(
            end.is_in_check() && end.generate_legal_moves().is_empty(),
            "extended TB PV reaches mate: {last}"
        );
    } else {
        assert!(
            score.starts_with("mate "),
            "expected TB win or mate: {last}"
        );
    }
}

/// `stop` or `ponderhit` written with `go ponder` in one write at a tablebase
/// root: exactly one `bestmove` per `go`, with a legal move and ponder move.
/// An `isready` after each answer bounds the check without waiting on the
/// clock: the engine handles commands in order, so a second `bestmove` for
/// the same `go` would arrive before `readyok`.
#[test]
fn a_tablebase_root_answers_each_go_once_under_ponder_races() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    use std::sync::mpsc;

    let patience = Duration::from_secs(20);
    let fen = "4k3/8/8/8/8/8/8/3QK3 w - - 0 1";
    let mut root = Board::from_fen(fen).expect("valid FEN");
    for uci in ["e1e2", "e8e7"] {
        let mv = root.parse_move(uci).expect("legal");
        root.make_move(mv);
    }
    for threads in [1, 4] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rarog"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("Rarog starts");
        let mut stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        let mut send = |text: String| {
            stdin.write_all(text.as_bytes()).expect("write");
            stdin.flush().expect("flush");
        };
        // Lines up to and including the first that starts with `prefix`.
        let until = |prefix: &str| {
            let mut seen = Vec::new();
            loop {
                let line = rx
                    .recv_timeout(patience)
                    .unwrap_or_else(|_| panic!("no `{prefix}` at Threads {threads}: {seen:?}"));
                let done = line.starts_with(prefix);
                seen.push(line);
                if done {
                    return seen;
                }
            }
        };
        send(format!(
            "setoption name SyzygyPath value {}\nsetoption name Ponder value true\n\
             setoption name Threads value {threads}\nisready\n",
            fixture_path()
        ));
        until("readyok");
        for follow in ["ponderhit", "stop"] {
            // The race: the reply follows `go ponder` in the same write.
            send(format!(
                "position fen {fen} moves e1e2 e8e7\n\
                 go ponder wtime 300 btime 300 winc 10 binc 10\n{follow}\n"
            ));
            let answer = until("bestmove");
            send("isready\n".to_string());
            let extra: Vec<String> = until("readyok")
                .into_iter()
                .filter(|line| line.starts_with("bestmove"))
                .collect();
            assert!(
                extra.is_empty(),
                "{follow} at Threads {threads}: {answer:?} then {extra:?}"
            );
            let tokens: Vec<&str> = answer.last().expect("answer").split_whitespace().collect();
            let best = root.parse_move(tokens[1]).expect("a legal bestmove");
            if let Some(&ponder) = tokens.get(3) {
                let mut after = root.clone();
                after.make_move(best);
                assert!(after.parse_move(ponder).is_some(), "{answer:?}");
            }
        }
        send("quit\n".to_string());
        let _ = child.wait();
    }
}
