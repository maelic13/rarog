//! The KPK bitbase behind the evaluation's pawn endings, and the draw
//! verdict.

pub(crate) mod kpk;

use crate::board::Board;

/// Whether the evaluation's value of `board` is a draw by knowledge rather
/// than an estimate: a specialised value function returned exactly 0 (two
/// knights against a bare king, a drawn king and pawn by the bitbase, a
/// stalemated bare king). The search passes such a value on with no
/// correction and no optimism; it asks only when the raw evaluation is 0.
pub(crate) fn is_draw_verdict(board: &Board) -> bool {
    super::classical::is_draw_verdict(board)
}
