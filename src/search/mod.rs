//! The search, in Stockfish's form: each module transliterates its donor
//! file, with the same names in Rust case, the same arguments and the same
//! arithmetic. The engine's shell talks to it through [`Searcher`], the
//! options in [`options`] and the reports in [`interface`].

pub(crate) mod driver;
// The history module keeps every item of its donor file; the tests read
// some that the search does not (sizes, the stats kinds), and none reads
// the fill trait.
#[expect(
    dead_code,
    reason = "donor items read only by the tests, or by none, kept in their file"
)]
pub(crate) mod history;
pub mod interface;
pub(crate) mod iterate;
pub(crate) mod manager;
pub(crate) mod movepick;
pub mod options;
pub(crate) mod output;
pub(crate) mod params;
pub(crate) mod position;
#[expect(
    clippy::module_inception,
    reason = "each module is named for its donor file, this one for search.cpp"
)]
pub(crate) mod search;
pub(crate) mod tb;
pub(crate) mod threads;
pub(crate) mod timeman;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the cluster count is read only by the tests")
)]
pub(crate) mod tt;
pub(crate) mod types;
pub(crate) mod worker;

#[cfg(test)]
mod path_perft;
#[cfg(test)]
mod tests;

pub use driver::Searcher;
pub(crate) use interface::score_material;
pub use interface::{
    DRAW_SPREAD, InfoRecord, InfoReport, InfoSink, ScoreBound, SearchEvent, SearchExit,
    SearchResult,
};
