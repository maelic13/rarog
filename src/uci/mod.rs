//! The UCI protocol: the input loop, dispatch, and the text the engine
//! answers with. Parsing is in `position`, `go` and `options`, which return
//! their notices; this module prints them.

pub mod go;
pub mod info;
pub mod options;
pub mod position;

use std::io::{self, BufRead};
use std::sync::{Arc, mpsc};

use crate::engine_command::{EngineCommand, EngineCommandQueue, EngineControl};
use crate::infra::{capitalize_first_letter, flush_stdout};
use crate::search::options::{EvalFileRequest, HashRequest, SearchOptions, SyzygyPathRequest};
use crate::tools::bench::DEFAULT_BENCH_DEPTH;
use crate::tools::wac::DEFAULT_WAC_DEPTH;
use go::GoRequest;
use options::OptionUpdate;

/// What one command line did, so a caller knows whether to keep reading and
/// what to exit with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandOutcome {
    /// Recognised and dispatched.
    Handled,
    /// `quit`: stop reading input.
    Quit,
    /// Not a command. A message has already been printed.
    Unknown,
    /// A command the session cannot continue past, a `position` that does
    /// not parse among them. A message has already been printed; no later
    /// line is read, and the process exits with status 1.
    Fatal,
}

pub struct UciProtocol {
    search_options: SearchOptions,
    commands: EngineCommandQueue,
    control: Arc<EngineControl>,
}

impl UciProtocol {
    pub fn new(commands: EngineCommandQueue, control: Arc<EngineControl>) -> UciProtocol {
        UciProtocol {
            search_options: SearchOptions::default(),
            commands,
            control,
        }
    }

    /// Read and dispatch commands until `quit`, the end of input or a fatal
    /// command; returns `Fatal` for the last, `Handled` otherwise.
    pub fn uci_loop(&mut self) -> CommandOutcome {
        let mut input = Vec::new();
        loop {
            input.clear();
            // Only the end of input, or a read error (the pipe is gone), ends
            // the loop. A line that is not UTF-8 is still a line: read as
            // text it would be an error, and the engine would exit silently.
            let bytes_read = io::stdin()
                .lock()
                .read_until(b'\n', &mut input)
                .unwrap_or(0);
            if bytes_read == 0 {
                self.end_input();
                return CommandOutcome::Handled;
            }
            let line = String::from_utf8_lossy(&input);
            match self.handle_command(line.trim()) {
                CommandOutcome::Quit => return CommandOutcome::Handled,
                CommandOutcome::Fatal => {
                    // As at the end of input, so a search already asked for
                    // still answers its `bestmove` before the process exits.
                    self.end_input();
                    return CommandOutcome::Fatal;
                }
                CommandOutcome::Handled | CommandOutcome::Unknown => {}
            }
            if crate::infra::stdout_closed() {
                // Nobody reads the engine any more.
                self.quit();
                return CommandOutcome::Handled;
            }
        }
    }

    /// No more input: an ordinary FIFO quit, so that a piped `bench`
    /// completes; a search only `stop` can end sees the closed input instead.
    fn end_input(&self) {
        self.control.close_input();
        self.commands.push(EngineCommand::Quit { epoch: 0 });
    }

    /// Run one command line and shut down, as `rarog bench 13` does.
    ///
    /// It ends as the end of stdin does, not as `quit` does: `quit` jumps the
    /// queue and cuts running work short, so `bench` would report nothing.
    pub fn run_once(&mut self, command_line: &str) -> CommandOutcome {
        let outcome = self.handle_command(command_line);
        if outcome != CommandOutcome::Quit {
            self.commands.push(EngineCommand::Quit { epoch: 0 });
        }
        outcome
    }

    /// Dispatch one command line, exactly as the interactive loop does.
    fn handle_command(&mut self, command_line: &str) -> CommandOutcome {
        let input: Vec<String> = command_line
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if input.is_empty() {
            return CommandOutcome::Handled;
        }
        let command: &str = &input[0];
        let args: &[String] = &input[1..];

        match command {
            "uci" => self.uci(),
            "isready" => self.is_ready(),
            "go" => self.go(args),
            "stop" => self.stop(),
            "setoption" => self.set_option(args),
            "ucinewgame" => self.new_game(),
            "position" => match position::parse(args) {
                Ok(Some(board)) => self.search_options.board = board,
                Ok(None) => {}
                Err(message) => {
                    report_critical_error(command_line, &message);
                    return CommandOutcome::Fatal;
                }
            },
            "bench" => self.bench(args),
            "nodes_at_depth" => self.nodes_at_depth(args),
            "check_network" => self.check_network(args),
            "wac" => self.wac(args),
            #[cfg(feature = "tune")]
            "dumpeval" => self.dump_eval(),
            "ponderhit" => self.ponderhit(),
            "help" | "--help" | "-h" | "license" | "--license" => self.help(),
            "quit" => {
                self.quit();
                return CommandOutcome::Quit;
            }
            _ => {
                self.unknown_command(command_line);
                return CommandOutcome::Unknown;
            }
        }
        CommandOutcome::Handled
    }

    fn uci(&self) {
        crate::uci_println!(
            "id name {} {}",
            capitalize_first_letter(env!("CARGO_PKG_NAME")),
            crate::VERSION
        );
        crate::uci_println!("id author {}", env!("CARGO_PKG_AUTHORS").replace(':', ", "));
        for option in options::advertised() {
            crate::uci_println!("{option}");
        }
        crate::uci_println!("uciok");
        flush_stdout();
    }

    fn is_ready(&self) {
        if !self.control.is_searching() {
            let (ready_tx, ready_rx) = mpsc::channel();
            self.commands.push(EngineCommand::Ready(ready_tx));
            let _ = ready_rx.recv();
        }
        crate::uci_println!("readyok");
        flush_stdout();
    }

    fn quit(&self) {
        let epoch = self.control.request_quit();
        self.commands.push_priority(EngineCommand::Quit { epoch });
    }

    fn go(&mut self, args: &[String]) {
        let go = go::parse(args);
        for notice in &go.notices {
            crate::info_string!("{notice}");
        }
        self.search_options.limits = go.limits;
        if let GoRequest::Perft(depth) = go.request {
            self.run_perft(depth);
            return;
        }

        let epoch = self.control.start_replacing_search();
        self.commands.push(EngineCommand::Go {
            options: self.search_options.clone(),
            epoch,
        });
    }

    fn stop(&mut self) {
        let epoch = self.control.request_stop();
        self.commands.push(EngineCommand::Stop { epoch });
    }

    /// Applied when the engine thread reaches it: the queue orders the change
    /// after any search already running, so this thread need not wait, and
    /// must not, since it alone reads the `stop` that ends a `go infinite`.
    /// A rejected value changes nothing, so it queues nothing. Only a `Hash`
    /// the GUI sends asks the engine thread for a table.
    fn set_option(&mut self, args: &[String]) {
        let mut hash = HashRequest::NotSent;
        let mut syzygy_path = SyzygyPathRequest::NotSent;
        let mut eval_file = EvalFileRequest::NotSent;
        match options::apply(&mut self.search_options.engine, args) {
            OptionUpdate::HashApplied => hash = HashRequest::Sent,
            OptionUpdate::SyzygyPathApplied => syzygy_path = SyzygyPathRequest::Sent,
            OptionUpdate::EvalFileApplied => eval_file = EvalFileRequest::Sent,
            OptionUpdate::Applied => {}
            OptionUpdate::ClearHash => {
                self.commands.push(EngineCommand::ClearHash);
                return;
            }
            OptionUpdate::Rejected { notice } => {
                crate::info_string!("{notice}");
                return;
            }
            OptionUpdate::Unknown { name } => {
                crate::info_string!("No such option: {name}");
                return;
            }
        }
        self.commands.push(EngineCommand::Configure {
            options: self.search_options.engine.clone(),
            hash,
            syzygy_path,
            eval_file,
        });
    }

    fn new_game(&mut self) {
        self.search_options.reset();
        self.commands.push(EngineCommand::NewGame);
    }

    fn bench(&mut self, args: &[String]) {
        let depth = args
            .first()
            .and_then(|depth| depth.parse::<u16>().ok())
            .unwrap_or(DEFAULT_BENCH_DEPTH);
        // Optional second arg: repeat the whole suite N times for a best-of-N
        // NPS read (`bench <depth> <repeats>`). The fingerprint is identical
        // every repeat; only NPS varies (machine noise). Default 1.
        let repeats = args
            .get(1)
            .and_then(|r| r.parse::<u16>().ok())
            .unwrap_or(1)
            .max(1);

        let epoch = self.control.start_replacing_search();
        self.commands.push(EngineCommand::Stop { epoch });
        self.commands.push(EngineCommand::Bench {
            depth,
            repeats,
            options: self.search_options.clone(),
            epoch,
        });
    }

    /// `nodes_at_depth <depth> <fen-file>`: the search's node counts,
    /// position by position.
    fn nodes_at_depth(&mut self, args: &[String]) {
        let depth = args.first().and_then(|d| d.parse::<u32>().ok());
        let (Some(depth), Some(path)) = (depth, args.get(1)) else {
            crate::info_string!("usage: nodes_at_depth <depth> <fen-file>");
            return;
        };
        self.commands.push(EngineCommand::NodesAtDepth {
            depth: depth.max(1),
            path: path.clone(),
            options: self.search_options.clone(),
        });
    }

    /// `check_network [depth]`: hold the network in use to its evaluation from
    /// nothing, at every position of a few trees `depth` moves deep.
    fn check_network(&mut self, args: &[String]) {
        const DEFAULT_DEPTH: u32 = 3;
        let depth = args
            .first()
            .and_then(|depth| depth.parse().ok())
            .unwrap_or(DEFAULT_DEPTH);
        self.commands.push(EngineCommand::CheckNetwork { depth });
    }

    /// `wac [depth]` — run the WAC tactical suite at a fixed depth (default
    /// 10) and report the solved count. A diagnostic like `bench`, not a gate.
    fn wac(&mut self, args: &[String]) {
        let depth = args
            .first()
            .and_then(|depth| depth.parse::<u16>().ok())
            .unwrap_or(DEFAULT_WAC_DEPTH);

        let epoch = self.control.start_replacing_search();
        self.commands.push(EngineCommand::Stop { epoch });
        self.commands.push(EngineCommand::Wac {
            depth,
            options: self.search_options.clone(),
            epoch,
        });
    }

    #[cfg(feature = "tune")]
    fn dump_eval(&self) {
        let params = crate::eval::classical::ClassicalParams::load_from_env();
        print!("{}", params.dump());
        flush_stdout();
    }

    /// Only the flag: the running search polls it, and nothing waits in the
    /// queue behind a search for it.
    fn ponderhit(&self) {
        self.control.request_ponderhit();
    }

    fn run_perft(&self, depth: u32) {
        let mut board = self.search_options.board.clone();
        let nodes = board.perft(depth);
        crate::uci_println!("\nNodes searched: {nodes}\n");
        flush_stdout();
    }

    /// `help` — orientation, not a manual.
    ///
    /// Deliberately short: what the engine is, its licence, that it is normally
    /// driven by a GUI, and where to read more. A full command reference here
    /// would be a second copy of the UCI specification, going stale against
    /// `README` and the protocol both.
    ///
    /// What it does list is the handful of commands a person types by hand,
    /// and the fact that they work as arguments — someone who reached this text
    /// by typing `rarog help` at a shell is exactly who needs telling.
    fn help(&self) {
        crate::uci_println!("{}", help_text());
        flush_stdout();
    }

    fn unknown_command(&self, command_line: &str) {
        if command_line.is_empty() || command_line.starts_with('#') {
            return;
        }
        crate::uci_println!("Unknown command '{command_line}'; type help for an introduction.");
        flush_stdout();
    }
}

/// The text `help` prints.
///
/// Separated from the printing so its content is testable without capturing
/// stdout, and `const` so it costs nothing when unused.
const fn help_text() -> &'static str {
    concat!(
        "\n",
        "Rarog is a chess engine for playing and analysing chess.\n",
        "It is free software, licensed under the GNU General Public License v3 or later.\n",
        "\n",
        "Rarog speaks the Universal Chess Interface (UCI) protocol and is normally used\n",
        "from a chess GUI rather than typed at directly. Any UCI-compatible GUI will do.\n",
        "\n",
        "Beyond the UCI commands a GUI sends, these are useful by hand:\n",
        "\n",
        "  bench [depth] [repeats]   Search a fixed suite of positions. The node count is\n",
        "                            identical on every platform, so it tells you a build\n",
        "                            is correct; the speed tells you how fast this machine\n",
        "                            is. Defaults to depth 13.\n",
        "  wac [depth]               Run the WAC tactical suite and report how many it\n",
        "                            solved. A diagnostic, not a rating.\n",
        "  help                      This text.\n",
        "  quit                      Exit.\n",
        "\n",
        "These work as command-line arguments too, so `rarog bench 13` runs one command\n",
        "and exits. An unrecognised argument exits with status 2.\n",
        "\n",
        "For more, see ",
        env!("CARGO_PKG_REPOSITORY"),
        "#readme\n",
    )
}

fn report_critical_error(full_command: &str, message: &str) {
    crate::info_string!("CRITICAL ERROR: Command `{full_command}` failed. Reason: {message}");
    flush_stdout();
}

#[cfg(test)]
mod tests;
