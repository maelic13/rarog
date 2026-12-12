//! The search rebuilt in Stockfish's form, growing beside the current one
//! until it replaces it. Each module transliterates its donor file: same
//! names in Rust case, same arguments, same arithmetic.

// Only the `next-search` build calls these modules; without it, and in
// tests, part of them is unused, which depends on the configuration.
#![cfg_attr(
    not(feature = "next-search"),
    allow(
        dead_code,
        reason = "only the next-search build calls the rebuilt search"
    )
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

pub use driver::Searcher;
