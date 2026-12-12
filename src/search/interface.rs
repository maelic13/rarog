//! What the search reports to the engine's shell: its `info` lines, the
//! events the shell sends it while it runs, and its result.

use crate::board::{Board, Color, Move, Piece};
use crate::infra;

/// The most a draw's score lies from zero: the search scores a draw a unit
/// either side of it by the node count (`worker::value_draw`), so a line
/// that can draw is not scored level with every other draw.
pub const DRAW_SPREAD: i32 = 1;

/// Where a searcher writes its protocol output: a report for each `info`
/// line, which the protocol layer writes (`crate::uci::info`), and `info
/// string` notices as text. The search never touches stdout itself; the
/// engine layer decides where its output goes.
pub trait InfoSink: Send {
    /// One complete line of text, without the trailing newline.
    fn line(&self, line: &str);
    /// One report of the search's state.
    fn report(&self, report: &InfoReport<'_>);
}

/// What a search reports on an `info` line.
pub enum InfoReport<'a> {
    /// A line of an iteration.
    Iteration(InfoRecord<'a>),
    /// The root has no legal move: mated in check, stalemated otherwise.
    NoLegalMove { in_check: bool },
}

/// One iteration's line, as the search knows it.
pub struct InfoRecord<'a> {
    pub depth: usize,
    pub seldepth: usize,
    /// The line's rank, from 1; only MultiPV reports more than one.
    pub multipv: usize,
    /// The score as shown: a tablebase result already placed in its
    /// display band.
    pub score: i32,
    pub bound: ScoreBound,
    pub nodes: u64,
    /// The table's fill, in permille.
    pub hashfull: usize,
    pub tb_hits: u64,
    pub elapsed_ms: u128,
    pub pv: &'a [Move],
    /// The root's material (`score_material`), which sets the scale an
    /// ordinary score prints at.
    pub material: i32,
    /// The line carries the win, draw and loss rates (`UCI_ShowWDL`).
    pub show_wdl: bool,
}

/// The material a reported score's scale is read at: pawn 1, knight and
/// bishop 3, rook 5, queen 9, both sides; 78 at the start.
pub(crate) fn score_material(board: &Board) -> i32 {
    [
        (Piece::Pawn, 1),
        (Piece::Knight, 3),
        (Piece::Bishop, 3),
        (Piece::Rook, 5),
        (Piece::Queen, 9),
    ]
    .into_iter()
    .map(|(piece, value)| {
        let both = board.pieces(Color::White, piece) | board.pieces(Color::Black, piece);
        infra::to_i32(both.count()) * value
    })
    .sum()
}

/// What a reported score is: exact, or the bound of a window that failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreBound {
    Exact,
    /// The window failed high: the score is at least this.
    Lower,
    /// The window failed low: the score is at most this.
    Upper,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SearchEvent {
    None,
    Stop,
    Quit,
    PonderHit,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SearchExit {
    Stop,
    Quit,
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub bestmove: Move,
    pub pondermove: Move,
    pub score: i32,
    pub depth: usize,
    /// The principal variation of the thread whose move is played, and the
    /// selective depth beside it.
    pub pv: Vec<Move>,
    pub seldepth: usize,
    pub nodes: u64,
    pub tb_hits: u64,
    pub(crate) elapsed_ms: u128,
    pub exit: SearchExit,
    pub ponderhit: bool,
}
