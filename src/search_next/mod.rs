//! The search rebuilt in Stockfish's form, growing beside the current one
//! until it replaces it. Each module transliterates its donor file: same
//! names in Rust case, same arguments, same arithmetic.

// Only the `next-search` build calls these modules, and even it reads only
// the one-thread search: the clock, the thread pool and the tablebase layer
// built on top read the rest. What is unused depends on the configuration.
#![allow(
    dead_code,
    reason = "the clock, thread and tablebase layer that reads the rest is built on top"
)]

pub mod driver;
pub mod history;
pub mod iterate;
pub mod manager;
pub mod movepick;
pub mod output;
pub mod params;
pub mod position;
pub mod search;
pub mod tb;
pub mod threads;
pub mod timeman;
pub mod tt;
pub mod types;
pub mod worker;

#[cfg(test)]
mod path_perft;
#[cfg(test)]
mod tests;

#[cfg(feature = "next-search")]
pub use driver::Searcher;
