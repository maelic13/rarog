use std::ffi::CString;
use std::fs;
use std::os::raw::{c_char, c_uint};
use std::sync::{
    LazyLock, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use crate::board::{Board, Color, Move, Piece};

const TB_LOSS: u32 = 0;
const TB_BLESSED_LOSS: u32 = 1;
const TB_DRAW: u32 = 2;
const TB_CURSED_WIN: u32 = 3;
const TB_WIN: u32 = 4;
const TB_RESULT_FAILED: u32 = 0xFFFF_FFFF;
const TB_RESULT_WDL_MASK: u32 = 0x0000_000F;
const TB_RESULT_TO_MASK: u32 = 0x0000_03F0;
const TB_RESULT_FROM_MASK: u32 = 0x0000_FC00;
const TB_RESULT_PROMOTES_MASK: u32 = 0x0007_0000;
const TB_RESULT_DTZ_MASK: u32 = 0xFFF0_0000;
const TB_RESULT_DTZ_SHIFT: u32 = 20;
const TB_RESULT_WDL_SHIFT: u32 = 0;
const TB_RESULT_TO_SHIFT: u32 = 4;
const TB_RESULT_FROM_SHIFT: u32 = 10;
const TB_RESULT_PROMOTES_SHIFT: u32 = 16;
const TB_MAX_MOVES: usize = 193;

static SYZYGY_PATH: LazyLock<Mutex<String>> = LazyLock::new(|| Mutex::new(String::new()));
static LARGEST: AtomicUsize = AtomicUsize::new(0);

unsafe extern "C" {
    static mut TB_LARGEST: c_uint;

    fn tb_init(path: *const c_char) -> bool;
    fn tb_probe_wdl_impl(
        white: u64,
        black: u64,
        kings: u64,
        queens: u64,
        rooks: u64,
        bishops: u64,
        knights: u64,
        pawns: u64,
        ep: c_uint,
        turn: bool,
    ) -> c_uint;
    fn tb_probe_root_impl(
        white: u64,
        black: u64,
        kings: u64,
        queens: u64,
        rooks: u64,
        bishops: u64,
        knights: u64,
        pawns: u64,
        rule50: c_uint,
        ep: c_uint,
        turn: bool,
        results: *mut c_uint,
    ) -> c_uint;
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Wdl {
    Loss,
    BlessedLoss,
    Draw,
    CursedWin,
    Win,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct RootMove {
    pub from: u8,
    pub to: u8,
    promotes: Option<Piece>,
}

#[derive(Copy, Clone)]
struct TbPosition {
    white: u64,
    black: u64,
    kings: u64,
    queens: u64,
    rooks: u64,
    bishops: u64,
    knights: u64,
    pawns: u64,
    rule50: u32,
    ep: u32,
    turn: bool,
}

impl TbPosition {
    /// The position's Fathom form: one bitboard per colour and per piece
    /// kind, the rule-50 counter, the en passant square (0 for none) and the
    /// side to move.
    fn of(board: &Board) -> Self {
        TbPosition {
            white: board.color_occ(Color::White).0,
            black: board.color_occ(Color::Black).0,
            kings: (board.pieces(Color::White, Piece::King)
                | board.pieces(Color::Black, Piece::King))
            .0,
            queens: (board.pieces(Color::White, Piece::Queen)
                | board.pieces(Color::Black, Piece::Queen))
            .0,
            rooks: (board.pieces(Color::White, Piece::Rook)
                | board.pieces(Color::Black, Piece::Rook))
            .0,
            bishops: (board.pieces(Color::White, Piece::Bishop)
                | board.pieces(Color::Black, Piece::Bishop))
            .0,
            knights: (board.pieces(Color::White, Piece::Knight)
                | board.pieces(Color::Black, Piece::Knight))
            .0,
            pawns: (board.pieces(Color::White, Piece::Pawn)
                | board.pieces(Color::Black, Piece::Pawn))
            .0,
            rule50: u32::from(board.halfmove_clock()),
            ep: board.ep_square().map_or(0, |sq| u32::from(sq.0)),
            turn: board.side_to_move() == Color::White,
        }
    }

    /// Fathom's WDL probe.
    fn probe_wdl(self) -> u32 {
        // SAFETY: FFI into Fathom with by-value bitboards; no pointers are
        // passed and the tables were initialised by `tb_init`.
        unsafe {
            tb_probe_wdl_impl(
                self.white,
                self.black,
                self.kings,
                self.queens,
                self.rooks,
                self.bishops,
                self.knights,
                self.pawns,
                self.ep,
                self.turn,
            )
        }
    }

    /// Fathom's DTZ root probe: each legal move's result into `results`,
    /// with the terminator after them.
    fn probe_root(self, results: &mut [u32; TB_MAX_MOVES + 1]) -> u32 {
        // SAFETY: FFI into Fathom. `results` holds TB_MAX_MOVES + 1 entries, enough
        // for every legal move and the terminator Fathom writes after them.
        unsafe {
            tb_probe_root_impl(
                self.white,
                self.black,
                self.kings,
                self.queens,
                self.rooks,
                self.bishops,
                self.knights,
                self.pawns,
                self.rule50,
                self.ep,
                self.turn,
                results.as_mut_ptr(),
            )
        }
    }
}

pub fn initialize(path: &str) -> usize {
    let mut current_path = SYZYGY_PATH.lock().expect("syzygy path mutex poisoned");
    if *current_path == path {
        return largest();
    }

    let Ok(c_path) = CString::new(path) else {
        *current_path = String::new();
        LARGEST.store(0, Ordering::Relaxed);
        return 0;
    };

    // `tb_init` returns `true` at both of its exits, so `TB_LARGEST` is its
    // only result: zero for an empty path or when no table loaded.
    // SAFETY: FFI into Fathom. `c_path` is a live NUL-terminated CString that
    // outlives the call, and `tb_init` does not retain the pointer. The
    // `extern "C"` global it sets is read while this function holds the path
    // mutex, so no other `initialize` runs.
    let largest = unsafe {
        tb_init(c_path.as_ptr());
        TB_LARGEST as usize
    };
    if largest > 0 {
        *current_path = path.to_string();
    } else {
        current_path.clear();
    }
    LARGEST.store(largest, Ordering::Relaxed);
    largest
}

pub(crate) fn current_path() -> String {
    SYZYGY_PATH
        .lock()
        .expect("syzygy path mutex poisoned")
        .clone()
}

#[inline(always)]
pub fn largest() -> usize {
    LARGEST.load(Ordering::Relaxed)
}

pub(crate) fn tablebase_file_counts(path: &str) -> (usize, usize) {
    let mut wdl = 0usize;
    let mut dtz = 0usize;
    for part in std::env::split_paths(path) {
        if part.as_os_str().is_empty() {
            continue;
        }
        let Ok(entries) = fs::read_dir(part) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(extension) = path.extension().and_then(|ext| ext.to_str()) else {
                continue;
            };
            match extension.to_ascii_lowercase().as_str() {
                "rtbw" => wdl += 1,
                "rtbz" => dtz += 1,
                _ => {}
            }
        }
    }
    (wdl, dtz)
}

pub fn probe_wdl(board: &Board, use_rule50: bool) -> Option<Wdl> {
    if !can_probe_wdl(board, use_rule50) {
        return None;
    }

    wdl_from_raw(TbPosition::of(board).probe_wdl())
}

/// Every legal root move with its distance to zeroing counted from the
/// root, from the root side's view: positive a win, negative a loss, 0 a
/// draw; a mating move 1. `None` when the root is not in the tables or a
/// probe fails. The game history is not read: a move into a repetition
/// keeps its table distance.
pub(crate) fn root_move_dtz(board: &Board) -> Option<Vec<(Move, i32)>> {
    let mut results = [TB_RESULT_FAILED; TB_MAX_MOVES + 1];
    let root = TbPosition::of(board).probe_root(&mut results);
    if root == TB_RESULT_FAILED {
        return None;
    }
    let mut moves = Vec::new();
    for &result in results
        .iter()
        .take_while(|&&result| result != TB_RESULT_FAILED)
    {
        let mv = legal_move_from_root_probe(board, root_move_from_result(result)?)?;
        let distance = i32::try_from((result & TB_RESULT_DTZ_MASK) >> TB_RESULT_DTZ_SHIFT).ok()?;
        // Fathom reports the move's result from the root side's view and
        // the absolute distance; the sign follows the result.
        let dtz = match wdl_from_raw((result & TB_RESULT_WDL_MASK) >> TB_RESULT_WDL_SHIFT)? {
            Wdl::Win | Wdl::CursedWin => distance,
            Wdl::Loss | Wdl::BlessedLoss => -distance,
            Wdl::Draw => 0,
        };
        moves.push((mv, dtz));
    }
    Some(moves)
}

pub(crate) fn legal_move_from_root_probe(board: &Board, root_move: RootMove) -> Option<Move> {
    board.generate_legal_movelist().iter().copied().find(|mv| {
        mv.from_sq().0 == root_move.from
            && mv.to_sq().0 == root_move.to
            && mv.promotion() == root_move.promotes
    })
}

fn can_probe_wdl(board: &Board, use_rule50: bool) -> bool {
    if largest() == 0 || board.castling().0 != 0 {
        return false;
    }
    if use_rule50 && board.halfmove_clock() != 0 {
        return false;
    }
    board.occupied_count() as usize <= largest()
}

fn root_move_from_result(result: u32) -> Option<RootMove> {
    root_move(
        ((result & TB_RESULT_FROM_MASK) >> TB_RESULT_FROM_SHIFT) as u8,
        ((result & TB_RESULT_TO_MASK) >> TB_RESULT_TO_SHIFT) as u8,
        (result & TB_RESULT_PROMOTES_MASK) >> TB_RESULT_PROMOTES_SHIFT,
    )
}

/// Fathom's promotion code (0 none, 1 queen … 4 knight) is shared by both of
/// its move encodings. An unknown code or a null move decodes to `None`.
fn root_move(from: u8, to: u8, promotion_code: u32) -> Option<RootMove> {
    let promotes = match promotion_code {
        0 => None,
        1 => Some(Piece::Queen),
        2 => Some(Piece::Rook),
        3 => Some(Piece::Bishop),
        4 => Some(Piece::Knight),
        _ => return None,
    };
    (from != to).then_some(RootMove { from, to, promotes })
}

fn wdl_from_raw(value: u32) -> Option<Wdl> {
    match value {
        TB_LOSS => Some(Wdl::Loss),
        TB_BLESSED_LOSS => Some(Wdl::BlessedLoss),
        TB_DRAW => Some(Wdl::Draw),
        TB_CURSED_WIN => Some(Wdl::CursedWin),
        TB_WIN => Some(Wdl::Win),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
