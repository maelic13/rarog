/// Emits a UCI `info string` diagnostic.
///
/// The single choke point for protocol-layer notices (option-parse errors,
/// bench and WAC setup, diagnostics), so their destination can change without
/// touching the call sites. The search writes its notices through `InfoSink`.
///
/// UCI *protocol* output (`bestmove`, `info depth …`) deliberately stays in
/// the protocol layer, and the `bench`/`wac` console reports are plain lines
/// — those are human-facing CLI output, not engine diagnostics. Every one
/// goes through `uci_println!`.
#[macro_export]
macro_rules! info_string {
    ($($arg:tt)*) => {
        $crate::uci_println!("info string {}", format_args!($($arg)*))
    };
}

/// `println!` for everything the engine writes to standard output. A write to
/// a pipe the GUI has closed does not panic: it is recorded, and the engine
/// quits at its next poll (`infra::stdout_closed`).
#[macro_export]
macro_rules! uci_println {
    () => {
        $crate::infra::write_stdout_line(format_args!(""))
    };
    ($($arg:tt)*) => {
        $crate::infra::write_stdout_line(format_args!($($arg)*))
    };
}

// 64-bit only: the `u64 -> usize` hash-indexing conversions in the table and
// the evaluation caches are lossless only there (`infra::index`). The binary
// depends on the library, so this one guard covers both.
#[cfg(not(target_pointer_width = "64"))]
compile_error!("Rarog supports only 64-bit targets (u64 hash -> usize indexing relies on it).");

/// The version `id name` reports: `X.Y.Z` at a release, the commit for a
/// development build (`build.rs`, `src/build_name.rs`).
pub const VERSION: &str = env!("RAROG_VERSION");

/// The tier and kinds of this build, as the start-up line names them
/// (`pext`, `pext, nopgo`, `native`); empty for an arm64 PGO build.
pub const BUILD_LABEL: &str = env!("RAROG_BUILD_LABEL");

pub mod board;
pub mod cpu_advice;
pub mod cpu_tier;
pub mod crash_report;
pub(crate) mod diag;
pub mod engine;
pub mod engine_command;
pub mod eval;
pub mod infra;
pub mod large_pages;
pub(crate) mod physical_memory;
pub mod score;
pub mod search;
mod search_next;
/// The search the engine plays with: the rebuilt one in the `next-search`
/// build, so a test of the engine's search reads the one the build ships.
#[cfg(not(feature = "next-search"))]
pub use search::Searcher;
#[cfg(feature = "next-search")]
pub use search_next::Searcher;
pub mod syzygy;
pub mod tools;
pub mod tt;
pub mod uci;
#[cfg(all(
    unix,
    any(
        target_os = "linux",
        target_os = "android",
        target_os = "macos",
        target_os = "ios"
    )
))]
pub(crate) mod unix;
#[cfg(windows)]
pub mod win32;
