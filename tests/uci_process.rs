use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use rarog::board::Board;

/// Budget for waiting on engine output, scaled for the build profile.
///
/// A debug build searches roughly an order of magnitude slower than release,
/// and a CI runner is slower again than a dev box — so budgets calibrated
/// against `cargo test --release` locally are not safe in the CI debug matrix.
/// `long_endgame_search_does_not_overflow_engine_thread_stack` shows it:
/// `go movetime 100` with a flat 2 s budget passes in release and fails in a
/// CI debug run with `seen: []`, no output at all inside the window.
///
/// **This never weakens an assertion.** Every call site guarded by this helper
/// asserts that the engine eventually *does* something — emits `bestmove`,
/// reports `info depth` — never that it does so quickly. The two places that
/// genuinely assert timing are deliberately NOT scaled and say so at their call
/// site: `assert_no_line_containing` (where a longer window is stricter), and
/// the two ponderhit budgets that must stay below the ~1 s a restarted
/// `movetime` clock would take, since that is the bug they exist to detect.
fn wait(secs: u64) -> Duration {
    let scale = if cfg!(debug_assertions) { 8 } else { 1 };
    Duration::from_secs(secs * scale)
}

fn run_rarog(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rarog"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Rarog binary should start");

    child
        .stdin
        .as_mut()
        .expect("stdin should be piped")
        .write_all(input.as_bytes())
        .expect("test input should be written");
    drop(child.stdin.take());

    child.wait_with_output().expect("Rarog should exit")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

struct UciSession {
    child: Child,
    /// `None` once the test has closed the engine's input.
    stdin: Option<ChildStdin>,
    stdout_rx: Receiver<String>,
}

impl UciSession {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_rarog"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("Rarog binary should start");

        let stdin = child.stdin.take().expect("stdin should be piped");
        let stdout = child.stdout.take().expect("stdout should be piped");
        let (stdout_tx, stdout_rx) = mpsc::channel();

        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if stdout_tx.send(line).is_err() {
                    break;
                }
            }
        });

        Self {
            child,
            stdin: Some(stdin),
            stdout_rx,
        }
    }

    /// A session past the handshake UCI requires before the first search:
    /// `uciok`, then `isready` answered. The input thread prints `uciok` while
    /// the engine thread may still be building its tables, and a `go` queued
    /// behind that construction has its clock running; with the file's tests
    /// all starting processes at once the construction took about 300 ms
    /// against 8 ms alone, so a budget counted from `uciok` measures it.
    fn ready() -> Self {
        let mut session = Self::start();
        session.send("uci");
        session.expect_line_containing("uciok", wait(15));
        session.send("isready");
        session.expect_line_containing("readyok", wait(15));
        session
    }

    fn input(&mut self) -> &mut ChildStdin {
        self.stdin.as_mut().expect("the engine's input is open")
    }

    fn send(&mut self, command: &str) {
        writeln!(self.input(), "{command}").expect("command should be written");
        self.input().flush().expect("command should be flushed");
    }

    /// Raw bytes, for input that is not text.
    fn send_bytes(&mut self, bytes: &[u8]) {
        self.input()
            .write_all(bytes)
            .expect("bytes should be written");
        self.input().flush().expect("bytes should be flushed");
    }

    /// Close the engine's input, as a GUI that exits does.
    fn close_input(&mut self) {
        drop(self.stdin.take());
    }

    /// The engine's exit status, or a panic if it is still running at the
    /// deadline.
    fn wait_for_exit(&mut self, timeout: Duration) -> ExitStatus {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = self
                .child
                .try_wait()
                .expect("Rarog process should be waitable")
            {
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "Rarog did not exit within {timeout:?}"
            );
            thread::sleep(Duration::from_millis(10));
        }
    }

    /// Write several commands in one `write_all`, so the engine reads them back
    /// to back, as it does when a GUI's opponent replies at once.
    fn send_together(&mut self, commands: &[&str]) {
        let batch: String = commands
            .iter()
            .map(|command| format!("{command}\n"))
            .collect();
        self.input()
            .write_all(batch.as_bytes())
            .expect("commands should be written");
        self.input().flush().expect("commands should be flushed");
    }

    fn expect_line_containing(&self, needle: &str, timeout: Duration) -> String {
        self.collect_until_line_containing(needle, timeout)
            .pop()
            .expect("matching line should be present")
    }

    fn collect_until_line_containing(&self, needle: &str, timeout: Duration) -> Vec<String> {
        self.try_collect_until_line_containing(needle, timeout)
            .unwrap_or_else(|seen| panic!("timed out waiting for `{needle}`; seen: {seen:?}"))
    }

    /// Lines up to and including the first containing `needle`, or every line
    /// seen before the timeout or the end of output.
    fn try_collect_until_line_containing(
        &self,
        needle: &str,
        timeout: Duration,
    ) -> Result<Vec<String>, Vec<String>> {
        let deadline = Instant::now() + timeout;
        let mut seen = Vec::new();
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(seen);
            }
            match self.stdout_rx.recv_timeout(remaining) {
                Ok(line) if line.contains(needle) => {
                    seen.push(line);
                    return Ok(seen);
                }
                Ok(line) => seen.push(line),
                Err(_) => return Err(seen),
            }
        }
    }

    fn assert_no_line_containing(&self, needle: &str, duration: Duration) {
        let deadline = Instant::now() + duration;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return;
            }
            match self
                .stdout_rx
                .recv_timeout(remaining.min(Duration::from_millis(25)))
            {
                Ok(line) if line.contains(needle) => {
                    panic!("unexpected `{needle}` line before release command: {line}");
                }
                Ok(_) => {}
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    panic!("Rarog stdout closed while checking for absence of `{needle}`");
                }
            }
        }
    }

    fn quit(mut self) {
        self.send("quit");
        self.input().flush().expect("quit should be flushed");
        assert!(
            self.child
                .wait()
                .expect("Rarog process should be waitable")
                .success(),
            "Rarog should exit successfully"
        );
    }
}

impl Drop for UciSession {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn uci_advertises_ponder_and_core_options() {
    let output = run_rarog("uci\nquit\n");

    assert!(output.status.success(), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("id name Rarog"));
    assert!(out.contains("option name Ponder type check default false"));
    // The largest Hash is this machine's memory, at most the protocol's 32 TiB.
    let hash_max: u64 = out
        .lines()
        .find_map(|line| line.strip_prefix("option name Hash type spin default 64 min 1 max "))
        .and_then(|max| max.trim().parse().ok())
        .unwrap_or_else(|| panic!("the Hash option line: {out}"));
    assert!((1..=33_554_432).contains(&hash_max), "{hash_max}");
    assert!(out.contains("uciok"));
}

#[test]
fn completed_ponder_search_waits_for_ponderhit_before_bestmove() {
    let mut session = UciSession::ready();
    session.send("position startpos moves e2e4");
    session.send("go ponder depth 1");

    session.expect_line_containing("info depth 1", wait(2));
    session.assert_no_line_containing("bestmove", Duration::from_millis(200));

    session.send("ponderhit");
    session.expect_line_containing("bestmove", wait(2));
    session.quit();
}

#[test]
fn completed_ponder_search_waits_for_stop_before_bestmove() {
    let mut session = UciSession::ready();
    session.send("position startpos moves e2e4");
    session.send("go ponder depth 1");

    session.expect_line_containing("info depth 1", wait(2));
    session.assert_no_line_containing("bestmove", Duration::from_millis(200));

    session.send("stop");
    session.expect_line_containing("bestmove", wait(2));
    session.quit();
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn ponderhit_after_spent_movetime_does_not_restart_search_clock() {
    let mut session = UciSession::ready();
    session.send("position startpos moves e2e4");
    session.send("go ponder movetime 1000");

    thread::sleep(Duration::from_millis(1300));
    session.send("ponderhit");

    session.expect_line_containing("bestmove", Duration::from_millis(750));
    session.quit();
}

/// A zero, negative or unreadable own clock is a clock with no time left,
/// not an absent one: each moves at once instead of searching until `stop`.
#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn a_zero_negative_or_unreadable_clock_moves_at_once() {
    let mut session = UciSession::ready();
    for go in [
        "go wtime 0 btime 0",
        "go wtime -50 btime 1000",
        "go wtime none btime 1000",
    ] {
        session.send("position startpos");
        session.send(go);
        session
            .try_collect_until_line_containing("bestmove", wait(2))
            .unwrap_or_else(|seen| panic!("`{go}` did not move at once; seen: {seen:?}"));
    }
    session.quit();
}

/// `setoption` during `go infinite` must not wedge the input thread: the
/// `stop` after it still ends the search, and the option applies after.
#[test]
fn setoption_during_an_infinite_search_leaves_stop_working() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go infinite");
    session.expect_line_containing("info depth 1", wait(2));
    session.send("setoption name Hash value 32");
    session.send("stop");
    session.expect_line_containing("bestmove", wait(2));
    session.send("isready");
    session.expect_line_containing("readyok", wait(2));
    session.quit();
}

/// End of input ends a `go infinite`: no `stop` can arrive any more, so the
/// search answers and the engine exits instead of searching forever.
#[test]
fn end_of_input_ends_an_infinite_search() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go infinite");
    session.expect_line_containing("info depth 1", wait(2));
    session.close_input();
    session.expect_line_containing("bestmove", wait(2));
    assert!(session.wait_for_exit(wait(5)).success());
}

/// A closed standard output is a GUI that has gone: the engine quits normally
/// rather than dying on a failed write.
#[test]
fn a_closed_output_ends_the_engine_normally() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rarog"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Rarog binary should start");
    drop(child.stdout.take());
    let mut stdin = child.stdin.take().expect("stdin should be piped");
    stdin
        .write_all(b"uci\nisready\nposition startpos\ngo depth 4\n")
        .expect("commands should be written");
    thread::sleep(Duration::from_millis(500));
    drop(stdin);
    let deadline = Instant::now() + wait(5);
    let status = loop {
        if let Some(status) = child.try_wait().expect("Rarog process should be waitable") {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "Rarog did not exit after its output closed"
        );
        thread::sleep(Duration::from_millis(10));
    };
    assert!(status.success(), "status: {status:?}");
}

/// A line that is not UTF-8 is an unknown command, not the end of input.
#[test]
fn a_non_utf8_line_does_not_end_the_session() {
    let mut session = UciSession::ready();
    session.send_bytes(b"\xff\xfe not text\n");
    session.send("isready");
    session.expect_line_containing("readyok", wait(2));
    session.quit();
}

/// `stop` during `bench` says the bench was interrupted and prints no summary
/// that could pass for a result.
#[test]
fn stop_during_bench_reports_an_interruption_not_a_summary() {
    let mut session = UciSession::ready();
    session.send("bench 16");
    session.expect_line_containing("Large pages", wait(5));
    session.send("stop");
    let lines = session.collect_until_line_containing("interrupted by stop", wait(5));
    assert!(
        !lines.iter().any(|line| line.contains("Nodes searched")),
        "an interrupted bench printed a summary: {lines:?}"
    );
    session.quit();
}

/// The largest `Hash` is what this machine can hold, and one MiB more is
/// refused at once with a notice, on every platform, the setting kept: no
/// allocation is attempted. Another option says nothing about it; the same
/// `Hash` sent again is refused again. (A platform that reserves lazily, as
/// macOS does, would otherwise grant the table and spend the session filling
/// it.)
#[test]
fn a_hash_above_this_machine_s_memory_is_refused_at_once() {
    let mut session = UciSession::start();
    session.send("uci");
    let advertised = session.collect_until_line_containing("uciok", wait(15));
    let max: u64 = advertised
        .iter()
        .find(|line| line.starts_with("option name Hash type spin"))
        .and_then(|line| line.rsplit(' ').next())
        .and_then(|max| max.parse().ok())
        .unwrap_or_else(|| panic!("the Hash option advertises a maximum: {advertised:?}"));
    session.send("isready");
    session.expect_line_containing("readyok", wait(15));

    session.send(&format!("setoption name Hash value {}", max + 1));
    session.send("isready");
    let first = session.collect_until_line_containing("readyok", wait(15));
    let notice = format!(
        "info string Hash value {} is above the {max} MiB this machine can hold; the setting is unchanged.",
        max + 1
    );
    assert_eq!(
        first.iter().filter(|line| **line == notice).count(),
        1,
        "{first:?}"
    );
    assert!(
        !first.iter().any(|line| line.contains("Unable to allocate")),
        "{first:?}"
    );
    session.send("setoption name Threads value 2");
    session.send("isready");
    let second = session.collect_until_line_containing("readyok", wait(15));
    assert!(
        !second.iter().any(|line| line.contains("Hash")),
        "{second:?}"
    );
    session.send(&format!("setoption name Hash value {}", max + 1));
    session.send("isready");
    let third = session.collect_until_line_containing("readyok", wait(15));
    assert_eq!(
        third.iter().filter(|line| **line == notice).count(),
        1,
        "{third:?}"
    );
    session.quit();
}

/// `searchmoves` with one move is the caller's line: the search reaches its
/// depth instead of stopping at the forced-move shortcut.
#[test]
fn a_one_move_searchmoves_searches_to_its_depth() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go depth 6 searchmoves e2e4");
    let lines = session.collect_until_line_containing("bestmove", wait(5));
    assert!(
        lines.iter().any(|line| line.starts_with("info depth 6 ")),
        "the search stopped short of depth 6: {lines:?}"
    );
    session.quit();
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn movetime_100_completes_at_least_one_depth() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go movetime 100");

    let lines = session.collect_until_line_containing("bestmove", wait(2));

    assert!(
        lines.iter().any(|line| line.starts_with("info depth 1 ")),
        "short movetime search should complete depth 1 before bestmove: {lines:?}"
    );
    assert!(
        lines
            .last()
            .is_some_and(|line| line.starts_with("bestmove ")),
        "search should finish with bestmove: {lines:?}"
    );
    session.quit();
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn long_endgame_search_does_not_overflow_engine_thread_stack() {
    let mut session = UciSession::ready();
    session.send("position fen 8/2Pq4/5K2/7k/8/6Q1/8/8 b - - 0 80");
    session.send("go movetime 100");

    let lines = session.collect_until_line_containing("bestmove", wait(2));

    assert!(
        lines.iter().any(|line| line.starts_with("info depth ")),
        "long queen endgame should search and return normally: {lines:?}"
    );
    session.quit();
}

#[test]
fn threaded_go_nodes_returns_bestmove_and_reports_nodes() {
    let mut session = UciSession::ready();
    session.send("setoption name Threads value 4");
    session.send("isready");
    session.expect_line_containing("readyok", wait(5));
    session.send("position startpos");
    // Budget deliberately far above one iteration's cost. `info depth` is only
    // emitted when an iteration COMPLETES, and the node limit is shared across
    // threads — so at Threads=4 a 4096-node budget is about 1024 nodes per
    // thread, around what depth 1 costs from the start position. Whether the
    // iteration finished first would then be a scheduling race, and the search
    // could return `bestmove` having emitted no `info` line at all. The
    // assertion below is about node-limited search WORKING under threads, not
    // about the budget being tight, so the test must not race.
    session.send("go nodes 200000");

    let lines = session.collect_until_line_containing("bestmove", wait(5));
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("info depth")
                && parse_uci_u64_field(line, "nodes").is_some()),
        "threaded node search should emit at least one info line with nodes: {lines:?}"
    );
    assert!(
        lines
            .last()
            .is_some_and(|line| line.starts_with("bestmove ")),
        "search should finish with bestmove: {lines:?}"
    );
    session.quit();
}

#[test]
fn threaded_infinite_search_stops_cleanly() {
    let mut session = UciSession::ready();
    session.send("setoption name Threads value 4");
    session.send("isready");
    session.expect_line_containing("readyok", wait(5));
    session.send("position startpos");
    session.send("go infinite");

    session.expect_line_containing("info depth 1", wait(5));
    session.send("stop");
    session.expect_line_containing("bestmove", wait(5));
    session.quit();
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn threaded_ponderhit_after_spent_movetime_does_not_restart_search_clock() {
    let mut session = UciSession::ready();
    session.send("setoption name Threads value 4");
    session.send("isready");
    session.expect_line_containing("readyok", wait(5));
    session.send("position startpos moves e2e4");
    session.send("go ponder movetime 1000");

    thread::sleep(Duration::from_millis(1300));
    session.send("ponderhit");

    session.expect_line_containing("bestmove", Duration::from_millis(750));
    session.quit();
}

/// The ponder-race report's positions: a middlegame mate, a tablebase ending
/// and an opening, so the race cannot hang on the position.
const PONDER_RACE_SCENARIOS: [(&str, &str, &str); 3] = [
    (
        "A",
        "position fen 6k1/8/4p1P1/2p2p1P/P2p1q2/Q7/1r2n1K1/6R1 b - - 4 55",
        "go ponder wtime 13537 btime 6905 winc 1000 binc 1000",
    ),
    (
        "B",
        "position fen 5B2/P7/2k5/8/8/3B2K1/8/8 b - - 0 82",
        "go ponder wtime 6493 btime 7249 winc 1000 binc 1000",
    ),
    (
        "C",
        "position startpos moves e2e4 e7e5 g1f3 b8c6 f1b5 a7a6",
        "go ponder wtime 10000 btime 10000 winc 1000 binc 1000",
    ),
];

/// `go ponder` with its `ponderhit` or `stop` in the same write must still end
/// in exactly one `bestmove`, and leave the engine answering. A `ponderhit` the
/// engine loses ponders without a clock and a `go` it drops prints nothing, so
/// either fault times out at any budget. Every scenario runs, and the failure
/// names each one that went unanswered with what the engine printed instead.
fn assert_ponder_race_answers(threads: usize, release: &str, budget: Duration) {
    let mut unanswered = Vec::new();
    for (scenario, position, go) in PONDER_RACE_SCENARIOS {
        let mut session = UciSession::ready();
        session.send(&format!("setoption name Threads value {threads}"));
        session.send("setoption name Ponder value true");
        session.send("isready");
        session.expect_line_containing("readyok", wait(5));
        session.send(position);
        session.send_together(&[go, release]);

        match session.try_collect_until_line_containing("bestmove", budget) {
            Ok(_) => {
                session.assert_no_line_containing("bestmove", Duration::from_millis(300));
                session.send("isready");
                session.expect_line_containing("readyok", wait(5));
                session.quit();
            }
            Err(seen) => {
                let info_lines = seen.iter().filter(|line| line.starts_with("info")).count();
                unanswered.push(format!(
                    "scenario {scenario}: no bestmove in {budget:?} after `{release}`; \
                     {info_lines} info lines, last {:?}",
                    seen.last()
                ));
            }
        }
    }
    assert!(
        unanswered.is_empty(),
        "Threads {threads}, `go ponder` then `{release}` in one write:\n{}",
        unanswered.join("\n")
    );
}

/// After `ponderhit` the search runs on the mover's clock, and may use most of
/// it: at Threads 4 scenario B reaches its 5.9 s hard limit in most runs. The
/// budget is above every scenario's clock, so only an engine that never answers
/// fails, and a slower build needs no more.
const PONDERHIT_RACE_BUDGET: Duration = Duration::from_secs(12);

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn ponderhit_written_with_go_ponder_starts_the_clock() {
    assert_ponder_race_answers(1, "ponderhit", PONDERHIT_RACE_BUDGET);
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn threaded_ponderhit_written_with_go_ponder_starts_the_clock() {
    assert_ponder_race_answers(4, "ponderhit", PONDERHIT_RACE_BUDGET);
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn stop_written_with_go_ponder_still_answers_the_go() {
    assert_ponder_race_answers(1, "stop", wait(2));
}

#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn threaded_stop_written_with_go_ponder_still_answers_the_go() {
    assert_ponder_race_answers(4, "stop", wait(2));
}

/// A `ponderhit` belongs to the `go ponder` it follows: one already spent, or
/// one that arrives with no search, must not release the next ponder search.
#[test]
fn ponderhit_never_converts_a_later_ponder_search() {
    let mut session = UciSession::ready();
    session.send("position startpos moves e2e4");
    session.send("go ponder depth 1");
    session.expect_line_containing("info depth 1", wait(2));
    session.send("ponderhit");
    session.expect_line_containing("bestmove", wait(2));

    session.send("ponderhit");
    session.send("position startpos moves e2e4 e7e5");
    session.send("go ponder depth 1");
    session.expect_line_containing("info depth 1", wait(2));
    session.assert_no_line_containing("bestmove", Duration::from_millis(200));

    session.send("stop");
    session.expect_line_containing("bestmove", wait(2));
    session.quit();
}

/// A `stop` with no search running belongs to no `go`, so the next one searches
/// to its limit.
#[test]
fn stop_with_no_search_does_not_stop_the_next_go() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send_together(&["stop", "go depth 4"]);

    let lines = session.collect_until_line_containing("bestmove", wait(5));
    assert!(
        lines.iter().any(|line| line.starts_with("info depth 4 ")),
        "the go after a stray stop should reach its depth: {lines:?}"
    );
    session.quit();
}

#[test]
fn emitted_pvs_are_legal_for_tournament_positions_with_threads() {
    let fens = [
        "2k5/pp3pp1/5n2/2P5/bPP2P2/P3K3/6Pp/3Q1B1R w - - 0 23",
        "2k5/pp3pp1/5n2/2P5/1PP2P2/P2BK1p1/2b3PP/7R w - - 2 24",
        "2k5/pp3pp1/5n2/2P5/1PP2P2/P2BK1p1/6PP/3b3R b - - 1 23",
    ];
    let mut session = UciSession::ready();

    for threads in [1, 8] {
        session.send(&format!("setoption name Threads value {threads}"));
        session.send("isready");
        session.expect_line_containing("readyok", wait(5));

        for fen in fens {
            session.send(&format!("position fen {fen}"));
            session.send("go depth 4");

            let lines = session.collect_until_line_containing("bestmove", wait(10));
            assert_uci_pv_lines_are_legal(fen, &lines);
        }
    }

    session.quit();
}

#[test]
fn unknown_command_and_option_print_explicit_diagnostics() {
    let output = run_rarog("setoption name Not A Real Option value 1\nunknownthing\nquit\n");

    assert!(output.status.success(), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("No such option: Not A Real Option"));
    assert!(out.contains("Unknown command: 'unknownthing'. Type help for more information."));
}

#[test]
fn go_perft_runs_synchronously_before_following_quit() {
    let output = run_rarog("go perft 1\nquit\n");

    assert!(output.status.success(), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("Nodes searched: 20"));
    assert!(!out.contains("bestmove"), "{out}");
}

#[test]
fn repeated_spaces_and_a_trailing_cr_read_as_the_command() {
    let output = run_rarog("position   startpos  moves   e2e4   e7e5 \r\ngo  perft  1\r\nquit\r\n");

    assert!(output.status.success(), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("Nodes searched: 29"), "{out}");
}

/// A `position` line past 64 KB is read whole: only its last two moves give
/// White 29 replies, where any cut through the knight shuffle leaves 20.
#[test]
fn a_position_line_past_64_kb_is_read_whole() {
    let shuffle = "g1f3 g8f6 f3g1 f6g8 ".repeat(3_300);
    let line = format!("position startpos moves {shuffle}e2e4 e7e5");
    assert!(line.len() > 65_536, "{} bytes", line.len());
    let output = run_rarog(&format!("{line}\ngo perft 1\nquit\n"));

    assert!(output.status.success(), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("Nodes searched: 29"), "{out}");
}

#[test]
fn position_accepts_uppercase_move_text_before_perft() {
    let output = run_rarog("position startpos moves E2E4\ngo perft 2\nquit\n");

    assert!(output.status.success(), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("Nodes searched: 600"), "{out}");
}

#[test]
fn invalid_position_fen_is_a_critical_exit() {
    let output = run_rarog("position fen invalid\n");

    assert_eq!(output.status.code(), Some(1), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains(
        "info string CRITICAL ERROR: Command `position fen invalid` failed. Reason: Invalid FEN."
    ));
}

#[test]
fn a_bad_position_during_a_search_answers_the_search_then_exits() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go infinite");
    session.expect_line_containing("info depth 1", wait(2));
    session.send("position fen invalid");
    let lines = session.collect_until_line_containing("bestmove", wait(2));
    assert!(
        lines.iter().any(|line| line.contains("CRITICAL ERROR")),
        "{lines:?}"
    );
    assert_eq!(session.wait_for_exit(wait(5)).code(), Some(1));
}

/// Castling rights the rooks do not support and a halfmove clock beyond the
/// board's counter are refused like any malformed FEN: the session ends
/// rather than playing a position other than the one the GUI sent.
#[test]
fn an_unsupported_fen_field_is_a_critical_exit() {
    for fen in [
        "4k3/8/8/8/8/8/8/R3K3 w KQkq - 0 1",
        "4k3/8/8/8/8/8/8/R3K3 w - - 300 1",
    ] {
        let output = run_rarog(&format!("position fen {fen}\n"));
        assert_eq!(output.status.code(), Some(1), "{fen}: {:?}", output.status);
        assert!(
            stdout(&output).contains("info string CRITICAL ERROR"),
            "{fen}"
        );
    }
}

#[test]
fn a_triple_check_fen_is_a_critical_exit_before_any_search() {
    let output = run_rarog("position fen 4k3/8/3N4/8/B7/8/8/K3R3 b - - 0 1\ngo depth 1\n");

    assert_eq!(output.status.code(), Some(1), "status: {:?}", output.status);
    let out = stdout(&output);
    assert!(out.contains("info string CRITICAL ERROR"), "stdout: {out}");
    assert!(!out.contains("bestmove"), "stdout: {out}");
}

/// The `<empty>` placeholder a GUI echoes back means no path, so the engine
/// says nothing about tablebases; a genuine path that holds none still does.
#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search does not load tablebases yet"
)]
fn the_empty_syzygy_path_placeholder_says_nothing() {
    let mut session = UciSession::ready();
    session.send("setoption name SyzygyPath value <empty>");
    session.send("isready");
    session.expect_line_containing("readyok", wait(5));
    session.assert_no_line_containing("tablebases", Duration::from_millis(200));

    session.send("setoption name SyzygyPath value D:/no/such/folder");
    session.send("isready");
    let lines = session.collect_until_line_containing("readyok", wait(5));
    assert!(
        lines
            .iter()
            .any(|line| line.contains("no usable tablebases")),
        "a path that holds no tablebases is still worth reporting: {lines:?}"
    );
    session.quit();
}

/// `seldepth` is the deepest ply reached in the CURRENT iteration, counted as
/// Stockfish counts it (`ss->ply + 1`), not a high-water mark for the whole
/// search. Carried across a search it only ever rises, which is not what a GUI
/// plots against depth. One thread at fixed depth is deterministic. A bound
/// line reports an iteration still searching, whose deepest ply so far can lie
/// short of its depth when a stored score ends the first moves early, so only
/// an iteration's completed line is held to its depth.
#[test]
fn seldepth_resets_each_iteration_and_counts_plies_from_one() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go depth 12");
    let lines = session.collect_until_line_containing("bestmove", wait(60));

    let reported: Vec<(u64, u64)> = lines
        .iter()
        .filter(|line| line.starts_with("info depth") && line.contains(" pv "))
        .filter_map(|line| {
            Some((
                parse_uci_u64_field(line, "depth")?,
                parse_uci_u64_field(line, "seldepth")?,
            ))
        })
        .collect();
    assert!(reported.len() >= 10, "a depth-12 search reports: {lines:?}");
    let completed = lines
        .iter()
        .filter(|line| line.starts_with("info depth") && line.contains(" pv "))
        .filter(|line| !line.contains("lowerbound") && !line.contains("upperbound"))
        .filter_map(|line| {
            Some((
                parse_uci_u64_field(line, "depth")?,
                parse_uci_u64_field(line, "seldepth")?,
            ))
        });
    for (depth, seldepth) in completed {
        assert!(
            seldepth >= depth,
            "an iteration reaches at least its own depth: depth {depth}, seldepth {seldepth}"
        );
    }
    // The root is ply 0 and the count starts at one, so a search that reaches
    // the first quiescence ply reports 2 at depth 1.
    assert!(
        reported
            .first()
            .is_some_and(|(depth, seldepth)| *depth == 1 && *seldepth >= 2),
        "depth 1 counts the plies it reached: {reported:?}"
    );
    assert!(
        reported.windows(2).any(|pair| pair[1].1 < pair[0].1),
        "a reset iteration may report less than an earlier one: {reported:?}"
    );
    session.quit();
}

/// A failed aspiration window prints its bound line only once the search has
/// counted 10,000,000 nodes, so a short search prints exact lines alone: one
/// an iteration. One-thread fixed-depth searches are deterministic.
#[test]
fn a_short_search_prints_no_bound_lines() {
    let mut session = UciSession::ready();
    session.send("position startpos");
    session.send("go depth 12");
    let lines = session.collect_until_line_containing("bestmove", wait(60));

    let depths: Vec<u64> = lines
        .iter()
        .filter(|line| line.starts_with("info depth"))
        .map(|line| {
            assert!(
                !line.contains("lowerbound") && !line.contains("upperbound"),
                "a short search prints no bound line: {line}"
            );
            assert!(
                line.contains(" multipv 1 score ") && line.contains(" pv "),
                "{line}"
            );
            parse_uci_u64_field(line, "nodes")
                .filter(|&nodes| nodes < 10_000_000)
                .expect("the search is short of the floor");
            parse_uci_u64_field(line, "depth").expect("a depth")
        })
        .collect();
    assert_eq!(
        depths,
        (1..=12).collect::<Vec<_>>(),
        "one line an iteration"
    );
    session.quit();
}

/// A root with no legal move still reports what the position is worth: a GUI
/// otherwise receives `bestmove` with no score at all.
#[test]
fn a_root_with_no_legal_move_reports_a_score_before_bestmove() {
    for (fen, expected) in [
        // Fool's mate: Black has delivered mate, White is to move.
        (
            "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3",
            "info depth 0 score mate 0",
        ),
        // Stalemate: Black to move, no legal move, not in check.
        ("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", "info depth 0 score cp 0"),
    ] {
        let mut session = UciSession::ready();
        session.send(&format!("position fen {fen}"));
        session.send("go depth 5");
        let lines = session.collect_until_line_containing("bestmove", wait(5));
        assert!(
            lines.iter().any(|line| line == expected),
            "expected `{expected}` for {fen}: {lines:?}"
        );
        assert_eq!(
            lines.last().map(String::as_str),
            Some("bestmove 0000"),
            "a position with no legal move still answers with bestmove: {lines:?}"
        );
        session.quit();
    }
}

/// Under `go infinite` a root with no legal move reports once and waits for
/// `stop`: an infinite search owes `bestmove` only on `stop`, whatever it
/// found, and a repeated report would read as a search still running.
#[test]
fn a_root_with_no_legal_move_under_go_infinite_reports_once_and_waits_for_stop() {
    for threads in [1, 2] {
        for (fen, expected) in [
            (
                "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3",
                "info depth 0 score mate 0",
            ),
            ("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1", "info depth 0 score cp 0"),
        ] {
            let mut session = UciSession::ready();
            session.send(&format!("setoption name Threads value {threads}"));
            session.send("isready");
            session.expect_line_containing("readyok", wait(5));
            session.send(&format!("position fen {fen}"));
            session.send("go infinite");
            // Not scaled: a longer window is a stricter check.
            let before_stop = session
                .try_collect_until_line_containing("bestmove", Duration::from_millis(300))
                .expect_err("an infinite search must not answer before stop");
            assert_eq!(
                before_stop,
                vec![expected.to_string()],
                "Threads {threads}, {fen}"
            );
            session.send("stop");
            let after_stop = session.collect_until_line_containing("bestmove", wait(2));
            assert_eq!(
                after_stop,
                vec!["bestmove 0000".to_string()],
                "Threads {threads}, {fen}"
            );
            session.quit();
        }
    }
}

/// The last `info` line that carries a PV, and the `bestmove` after it.
fn last_pv_and_bestmove(lines: &[String]) -> (String, String) {
    let pv_move = lines
        .iter()
        .rev()
        .filter(|line| line.starts_with("info depth") && line.contains(" pv "))
        .find_map(|line| {
            line.split(" pv ")
                .nth(1)
                .and_then(|pv| pv.split_whitespace().next())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| panic!("a search should report at least one PV: {lines:?}"));
    let best = lines
        .iter()
        .rev()
        .find(|line| line.starts_with("bestmove "))
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or_else(|| panic!("a search should end with bestmove: {lines:?}"))
        .to_owned();
    (pv_move, best)
}

/// A parallel search picks its move by vote across threads, but only the main
/// thread prints `info`. When the vote chose a helper's move, `bestmove` named
/// a move no printed line mentioned. The pool prints the winner's own line.
///
/// **A guard, not a proof.** Whether a given search's vote disagrees with the
/// main thread is a scheduling matter, so this cannot fail deterministically
/// on a broken build; it runs at the thread count and time control where
/// disagreement was most frequent. The decision itself is pinned
/// deterministically by `only_a_helpers_line_is_reported_after_the_vote`.
#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search has no clock or pondering yet"
)]
fn threaded_bestmove_is_the_move_the_last_info_line_reports() {
    let mut session = UciSession::ready();
    session.send("setoption name Threads value 8");
    session.send("isready");
    session.expect_line_containing("readyok", wait(5));
    for fen in [
        "position startpos",
        "position fen r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3",
        "position fen r2q1rk1/pp1bbppp/2np1n2/4p3/2B1P3/2NP1N2/PPP2PPP/R1BQ1RK1 w - - 0 9",
        "position fen 2rq1rk1/pb1nbppp/1p2pn2/2pp4/2PP4/1PN1PN2/PB2BPPP/R2Q1RK1 w - - 0 11",
        "position fen r1b1k2r/ppppqppp/2n2n2/2b5/2B1P3/2N2N2/PPPP1PPP/R1BQ1RK1 w kq - 6 6",
        "position fen rnbq1rk1/ppp1ppbp/3p1np1/8/2PPP3/2N2N2/PP2BPPP/R1BQK2R b KQ - 0 6",
    ] {
        session.send("ucinewgame");
        session.send(fen);
        session.send("isready");
        session.expect_line_containing("readyok", wait(5));
        session.send("go movetime 300");
        let lines = session.collect_until_line_containing("bestmove", wait(20));
        let (pv_move, best) = last_pv_and_bestmove(&lines);
        assert_eq!(
            pv_move, best,
            "the last info line must describe the move played ({fen}): {lines:?}"
        );
    }
    session.quit();
}

/// The same contract without threads or a clock, where it is deterministic: a
/// node budget that stops an iteration just after a window failed high on a
/// new move left that move's `lowerbound` line last while `bestmove` named the
/// previous depth's move (`go nodes 9770` to `12467` here). The search
/// prints its result's own line before `bestmove` whenever they differ.
#[test]
fn a_stopped_fail_high_line_is_followed_by_the_line_of_the_move_played() {
    let mut session = UciSession::ready();
    let fen = "position fen r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3";
    for nodes in (9_000..=13_000).step_by(500) {
        session.send("ucinewgame");
        session.send(fen);
        session.send("isready");
        session.expect_line_containing("readyok", wait(5));
        session.send(&format!("go nodes {nodes}"));
        let lines = session.collect_until_line_containing("bestmove", wait(20));
        let (pv_move, best) = last_pv_and_bestmove(&lines);
        assert_eq!(
            pv_move, best,
            "the last info line must describe the move played (go nodes {nodes}): {lines:?}"
        );
    }
    session.quit();
}

/// The engine's own `time` for a `go depth 4` from a lone-pawn KPK position,
/// read from the last `info depth` line.
fn kpk_search_ms(session: &mut UciSession) -> u64 {
    session.send("ucinewgame");
    session.send("position fen 8/8/8/4k3/8/3PK3/8/8 w - - 0 1");
    session.send("isready");
    session.expect_line_containing("readyok", wait(5));
    session.send("go depth 4");
    let lines = session.collect_until_line_containing("bestmove", wait(5));
    lines
        .iter()
        .rev()
        .filter(|line| line.starts_with("info depth"))
        .find_map(|line| parse_uci_u64_field(line, "time"))
        .unwrap_or_else(|| panic!("KPK search should report its time: {lines:?}"))
}

/// A fresh process's first search that reaches KPK must cost what the same
/// search costs warm. A bitbase built on first probe would run inside that
/// search and on its clock (about 20 ms in release, 670 in debug), which loses
/// games on time late in fast games whenever a harness starts a fresh engine
/// for every game.
///
/// A genuine timing assertion, deliberately NOT scaled by `wait`: the margin
/// sits far above a depth-4 KPK search's noise in either profile and below
/// the cost of building the table in either profile.
///
/// A table built inside the search costs every fresh process's first search;
/// a delay from the scheduler costs one search, and on a loaded host one
/// such delay put a single cold search past the margin as often as it put a
/// warm one past another warm one. So the fastest cold search of several
/// fresh processes is compared with the fastest warm search.
#[test]
fn first_kpk_search_in_a_fresh_process_costs_what_a_warm_one_does() {
    const PROCESSES: usize = 3;
    let mut cold = Vec::new();
    let mut warm = Vec::new();
    for _ in 0..PROCESSES {
        let mut session = UciSession::ready();
        cold.push(kpk_search_ms(&mut session));
        warm.push(kpk_search_ms(&mut session));
        warm.push(kpk_search_ms(&mut session));
        session.quit();
    }
    let fastest_cold = *cold.iter().min().expect("a cold search ran");
    let fastest_warm = *warm.iter().min().expect("a warm search ran");
    assert!(
        fastest_cold <= fastest_warm + 15,
        "the fastest first KPK search of {PROCESSES} fresh processes took {fastest_cold} ms against \
         {fastest_warm} ms warm (cold {cold:?}, warm {warm:?}): a table is being built inside the search"
    );
}

fn parse_uci_u64_field(line: &str, field: &str) -> Option<u64> {
    let mut parts = line.split_whitespace();
    while let Some(part) = parts.next() {
        if part == field {
            return parts.next().and_then(|value| value.parse().ok());
        }
    }
    None
}

fn assert_uci_pv_lines_are_legal(root_fen: &str, lines: &[String]) {
    let mut saw_pv = false;
    for line in lines {
        let parts = line.split_whitespace().collect::<Vec<_>>();
        let Some(pv_index) = parts.iter().position(|part| *part == "pv") else {
            continue;
        };
        saw_pv = true;
        let mut board = Board::from_fen(root_fen).unwrap_or_else(|err| panic!("{root_fen}: {err}"));
        for mv_text in &parts[pv_index + 1..] {
            let mv = board.parse_move(mv_text).unwrap_or_else(|| {
                panic!(
                    "illegal PV move `{mv_text}` in `{}` from line `{line}`",
                    board.to_fen()
                )
            });
            board.make_move(mv);
        }
    }
    assert!(saw_pv, "search should emit at least one PV line: {lines:?}");
}

/// A4: a `SyzygyPath` that loads zero tables must not be cached, so re-sending
/// the same path once tablebase files exist loads them, while an unrelated
/// option (`Hash`) does not re-probe or repeat the notice.
#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search does not load tablebases yet"
)]
fn empty_syzygy_path_is_not_cached_and_reloads_when_files_appear() {
    let dir = std::env::temp_dir().join(format!("rarog-a4-syzygy-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp syzygy dir");
    let path = dir.to_str().expect("UTF-8 temp path").to_string();

    let mut session = UciSession::ready();
    session.send(&format!("setoption name SyzygyPath value {path}"));
    session.send("isready");
    let first = session.collect_until_line_containing("readyok", wait(5));
    assert!(
        first
            .iter()
            .any(|line| line.contains("SyzygyPath loaded no usable tablebases.")),
        "empty dir notice missing: {first:?}"
    );

    session.send("setoption name Hash value 32");
    session.send("isready");
    let unrelated = session.collect_until_line_containing("readyok", wait(5));
    assert!(
        !unrelated
            .iter()
            .any(|line| line.contains("SyzygyPath") || line.contains("Found ")),
        "unrelated option must not re-run SyzygyPath: {unrelated:?}"
    );

    let fixture = format!("{}/tests/fixtures/syzygy", env!("CARGO_MANIFEST_DIR"));
    for file in ["KQvK.rtbw", "KQvK.rtbz"] {
        std::fs::copy(format!("{fixture}/{file}"), dir.join(file)).expect("copy fixture file");
    }

    session.send(&format!("setoption name SyzygyPath value {path}"));
    session.send("isready");
    let second = session.collect_until_line_containing("readyok", wait(5));
    assert!(
        second
            .iter()
            .any(|line| line.contains("Found 1 WDL and 1 DTZ tablebase files (up to 3-man).")),
        "retry after copying tables must load them: {second:?}"
    );

    session.send("position fen 4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
    session.send("go depth 4");
    let search = session.collect_until_line_containing("bestmove", wait(10));
    assert!(
        search
            .iter()
            .any(|line| line.contains(" score cp 20000 ") && line.contains(" tbhits 1 ")),
        "reloaded tables must rank the KQvK root: {search:?}"
    );

    session.quit();
    let _ = std::fs::remove_dir_all(&dir);
}

/// PROTO-24: Windows must open `SyzygyPath` directories containing non-ASCII
/// characters that cannot round-trip through the process ANSI code page.
#[test]
#[cfg_attr(
    feature = "next-search",
    ignore = "the rebuilt search does not load tablebases yet"
)]
fn non_ascii_syzygy_path_loads_tablebases() {
    let dir = std::env::temp_dir().join(format!(
        "rarog-syzygy-\u{017e}lu\u{0165}ou\u{010d}k\u{00fd}-\u{68cb}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create non-ASCII temp syzygy dir");
    let fixture = format!("{}/tests/fixtures/syzygy", env!("CARGO_MANIFEST_DIR"));
    for file in ["KQvK.rtbw", "KQvK.rtbz"] {
        std::fs::copy(format!("{fixture}/{file}"), dir.join(file)).expect("copy fixture file");
    }
    let path = dir.to_str().expect("UTF-8 temp path").to_string();

    let mut session = UciSession::ready();
    session.send(&format!("setoption name SyzygyPath value {path}"));
    session.send("isready");
    let loaded = session.collect_until_line_containing("readyok", wait(5));
    assert!(
        loaded
            .iter()
            .any(|line| line.contains("Found 1 WDL and 1 DTZ tablebase files (up to 3-man).")),
        "non-ASCII SyzygyPath must load fixture tables: {loaded:?}"
    );

    session.send("position fen 4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
    session.send("go depth 4");
    let search = session.collect_until_line_containing("bestmove", wait(10));
    assert!(
        search
            .iter()
            .any(|line| line.contains(" score cp 20000 ") && line.contains(" tbhits 1 ")),
        "non-ASCII tables must rank the KQvK root: {search:?}"
    );

    session.quit();
    let _ = std::fs::remove_dir_all(&dir);
}
