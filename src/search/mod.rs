//! The search. The engine's shell talks to it through [`Searcher`], the
//! options in [`options`] and the reports in [`interface`].
//!
//! **Origin.** Ported to Rust in December 2026 from Stockfish's development
//! tree at commit `feb944e2` (its search, move picker, histories,
//! transposition table, time management, threads and tablebase use),
//! copyright the Stockfish developers, under the GNU General Public License,
//! version 3 or later, as Rarog is. Its arithmetic is kept to the bit, so a
//! change here that is not meant to change the tree must not. Rarog changes
//! it since; `git log` and `docs/HISTORY.md` say how.

pub(crate) mod driver;
// The tests read some items that the search does not (sizes, the kinds of
// statistics), and none reads the fill trait.
#[expect(
    dead_code,
    reason = "items read only by the tests, or by none, kept beside their kind"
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
    reason = "the module of the alpha-beta search itself"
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
