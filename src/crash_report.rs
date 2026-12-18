//! Reports a panic on stdout, as an `info string`.
//!
//! Release builds abort on a panic, and a tournament harness often loses what
//! was on stderr, but it keeps every line of the UCI output. After the report
//! the previous hook runs, so stderr and `RUST_BACKTRACE` work as usual.
//!
//! Only panics are seen. An access violation, an illegal instruction or a kill
//! from outside never reaches the hook, so a crash without a report is one of
//! those.
//!
//! Two rules for the writer:
//!
//! - No `println!` and no `info_string!`: both panic when the write fails, and
//!   a panic inside the hook aborts with nothing printed. Every write here
//!   discards its `Result`.
//! - One line after a leading newline: the panic can land in the middle of an
//!   `info` line. Newlines inside the message are folded, so that no part of it
//!   reads as a command.

use std::io::{self, Write};
use std::panic::{self, PanicHookInfo};

/// Where a formatted report goes. A plain `fn` pointer, not a closure: the
/// hook must not own captured state that a panicking thread might already be
/// borrowing.
type ReportSink = fn(&str);

/// The `info string` a panic is reported as.
///
/// Pure, so it is tested directly rather than by inspecting process output.
/// Newlines and carriage returns in `message` fold to ` | ` — a payload
/// formatted over several lines (an `assert_eq!`, typically) would otherwise
/// emit fragments that a UCI parser reads as separate commands.
fn panic_line(thread: &str, message: &str, location: &str) -> String {
    format!(
        "info string PANIC thread={} at {}: {}",
        one_line(thread),
        one_line(location),
        one_line(message)
    )
}

fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " | ")
}

/// Pull the reportable parts out of a hook's `PanicHookInfo`.
///
/// `payload` carries `&str` for a literal `panic!` and `String` for a
/// formatted one; anything else is a `panic_any` this crate never issues, and
/// is named rather than dropped so the report still says a panic happened.
fn describe(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();
    let message = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "<non-string panic payload>".to_string());
    let location = info
        .location()
        .map_or_else(|| "<unknown location>".to_string(), ToString::to_string);
    let thread = std::thread::current()
        .name()
        .unwrap_or("<unnamed>")
        .to_string();
    panic_line(&thread, &message, &location)
}

/// Write one report to stdout, terminating any line already in flight.
fn stdout_sink(line: &str) {
    let mut out = io::stdout().lock();
    // Errors are dropped deliberately: the GUI having closed the pipe is a
    // normal way for a session to end, and this is the one place where a
    // failed write must never become a second panic.
    let _ = out.write_all(b"\n");
    let _ = out.write_all(line.as_bytes());
    let _ = out.write_all(b"\n");
    let _ = out.flush();
}

/// Install the reporter: every panic goes to `sink`, then to the hook that was
/// installed before. The tests pass a sink of their own; the binary calls
/// [`install_stdout_reporter`].
fn install_with(sink: ReportSink) {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        sink(&describe(info));
        previous(info);
    }));
}

/// Install the reporter used by the shipped binary.
pub fn install_stdout_reporter() {
    install_with(stdout_sink);
}

#[cfg(test)]
mod tests;
