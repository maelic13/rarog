//! The search rebuilt in Stockfish's form, growing beside the current one
//! until it replaces it. Each module transliterates its donor file: same
//! names in Rust case, same arguments, same arithmetic.

// Nothing outside the tests calls these modules yet. In a test build the
// tests reach part of them, so whether `dead_code` fires depends on the
// configuration.
#![cfg_attr(
    not(test),
    expect(dead_code, reason = "the rebuilt search has no caller yet")
)]
#![cfg_attr(
    test,
    allow(
        dead_code,
        reason = "the tests reach only part of the rebuilt search, which has no caller yet"
    )
)]

pub mod history;
pub mod params;
pub mod timeman;
pub mod tt;
pub mod types;
