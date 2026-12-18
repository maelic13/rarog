use std::process;
use std::sync::Arc;
use std::thread;

use rarog::cpu_advice;
use rarog::crash_report;
use rarog::engine::Engine;
use rarog::engine_command::{EngineCommandQueue, EngineControl};
use rarog::infra::{THREAD_STACK_SIZE, capitalize_first_letter};
use rarog::uci::{CommandOutcome, UciProtocol};

// The big tables in large pages where the system grants them; see
// `large_pages`.
#[cfg(any(windows, target_os = "linux"))]
#[global_allocator]
static ALLOCATOR: rarog::large_pages::PageAllocator = rarog::large_pages::PageAllocator;

// No startup check that the CPU can run this build: in a build that requires a
// feature, `is_x86_feature_detected!` folds to `true` and the check disappears.
// `README` states what each build needs, and `cargo xtask verify-isa` proves
// that the build needs no more.
fn main() {
    // FIRST, before any thread exists. A panic on the engine thread
    // is otherwise reported only on stderr, which the tournament harness
    // drains asynchronously and loses to a fast abort. See `crash_report`.
    crash_report::install_stdout_reporter();
    request_fine_grained_scheduling();

    // The tier and kinds stay out of `id name`, which rating lists key on.
    let label = if rarog::BUILD_LABEL.is_empty() {
        String::new()
    } else {
        format!(" ({})", rarog::BUILD_LABEL)
    };
    rarog::uci_println!(
        "{} {} by {}{label}",
        capitalize_first_letter(env!("CARGO_PKG_NAME")),
        rarog::VERSION,
        env!("CARGO_PKG_AUTHORS").replace(':', ", ")
    );

    // Say so when this CPU would be better served by a different asset.
    // Silent when the choice is already right, which is the common case.
    if let Some(advice) = cpu_advice::startup_advice() {
        rarog::uci_println!("{advice}");
    }

    let commands = EngineCommandQueue::default();
    let control = Arc::new(EngineControl::default());
    let engine_commands = commands.clone();
    let engine_control = Arc::clone(&control);
    let engine_thread = thread::Builder::new()
        .name("rarog-engine".to_string())
        .stack_size(THREAD_STACK_SIZE)
        // Construct the Engine (which owns the large inline-array Searcher)
        // *inside* this 16 MB thread, not on the caller's stack. In debug builds
        // the default 1 MB Windows main-thread stack overflows while building the
        // Searcher (no copy elision); doing it here keeps the big frames on the
        // large stack the search already runs on. Zero search impact.
        .spawn(move || {
            let mut engine = Engine::new(engine_commands, engine_control);
            engine.start();
        })
        .expect("Engine thread failed to start.");

    // Arguments are commands, run through the very same dispatch stdin
    // uses, so `rarog.exe bench 13` runs the bench instead of reading EOF and
    // exiting 0 having done nothing.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut protocol = UciProtocol::new(commands, control);
    let outcome = if args.is_empty() {
        // No arguments: a GUI's path.
        protocol.uci_loop()
    } else {
        protocol.run_once(&args.join(" "))
    };
    engine_thread.join().expect("Engine thread failed.");

    match outcome {
        // Non-zero so a script can tell a typo from a result. The message came
        // from `unknown_command`, which has already printed and flushed.
        CommandOutcome::Unknown => process::exit(2),
        // The critical error is printed; the engine thread has answered any
        // search it was given.
        CommandOutcome::Fatal => process::exit(1),
        CommandOutcome::Handled | CommandOutcome::Quit => {}
    }
}

/// Ask Windows for 1 ms timer ticks instead of 15.6 ms, so that the short
/// sleeps of the ponder and infinite loops end on time and `ponderhit` and
/// `stop` are answered promptly.
///
/// It lasts for the life of the process and Windows reverts it at exit, so no
/// `timeEndPeriod` is needed.
#[cfg(windows)]
fn request_fine_grained_scheduling() {
    rarog::win32::timeBeginPeriod(1);
}

#[cfg(not(windows))]
fn request_fine_grained_scheduling() {}
