//! What the last move changed about where the men stand.

use std::iter;
use std::num::NonZeroU8;

use super::make::taken_square;
use super::moves::Move;
use super::piece::{Color, Piece};
use super::square::Square;
use super::state::Board;
use crate::infra;

/// A man's colour and type in one byte: its code (see [`Piece`]), which is
/// never zero.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Man(NonZeroU8);

impl Man {
    #[inline(always)]
    pub const fn new(color: Color, piece: Piece) -> Self {
        match NonZeroU8::new(piece.code(color)) {
            Some(code) => Self(code),
            None => unreachable!(),
        }
    }

    /// The man a square's code names, `None` for an empty square.
    #[inline(always)]
    fn from_code(code: u8) -> Option<Self> {
        debug_assert_eq!(Piece::decode(code).is_some(), code != 0);
        NonZeroU8::new(code).map(Self)
    }

    #[inline(always)]
    pub const fn color(self) -> Color {
        if self.0.get() & 8 == 0 {
            Color::White
        } else {
            Color::Black
        }
    }

    #[inline(always)]
    pub fn piece(self) -> Piece {
        let (_, piece) = Piece::decode(self.0.get()).expect("a man's code names a man");
        piece
    }
}

/// A man and the square it left or appeared on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub man: Man,
    pub on: Square,
}

/// The men one move took off their squares and put on others.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PlacementChange {
    /// A quiet move. A promotion's man appears as another type.
    Moved { left: Placed, appeared: Placed },
    /// A capture, in passing or with a promotion too. The taken man stood on
    /// the destination, or beside it when taken in passing.
    Took {
        left: Placed,
        taken: Placed,
        appeared: Placed,
    },
    Castled {
        color: Color,
        king_from: Square,
        king_to: Square,
        rook_from: Square,
        rook_to: Square,
    },
}

impl PlacementChange {
    /// The men that left a square, one or two.
    #[inline(always)]
    pub fn left(self) -> impl Iterator<Item = Placed> {
        let (first, second) = match self {
            Self::Moved { left, .. } => (left, None),
            Self::Took { left, taken, .. } => (left, Some(taken)),
            Self::Castled {
                color,
                king_from,
                rook_from,
                ..
            } => king_and_rook(color, king_from, rook_from),
        };
        iter::once(first).chain(second)
    }

    /// The men that appeared on a square, one or, for castling, two.
    #[inline(always)]
    pub fn appeared(self) -> impl Iterator<Item = Placed> {
        let (first, second) = match self {
            Self::Moved { appeared, .. } | Self::Took { appeared, .. } => (appeared, None),
            Self::Castled {
                color,
                king_to,
                rook_to,
                ..
            } => king_and_rook(color, king_to, rook_to),
        };
        iter::once(first).chain(second)
    }
}

#[inline(always)]
const fn king_and_rook(color: Color, king: Square, rook: Square) -> (Placed, Option<Placed>) {
    let king = Placed {
        man: Man::new(color, Piece::King),
        on: king,
    };
    let rook = Placed {
        man: Man::new(color, Piece::Rook),
        on: rook,
    };
    (king, Some(rook))
}

/// A made move with the men it moved and took, from which all it changed
/// follows. Small, as every searched make stores one.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MadeMove {
    mv: Move,
    /// The man that stood on the origin: the pawn of a promotion, the king of
    /// a castling.
    moved: Man,
    taken: Option<Man>,
}

impl MadeMove {
    /// The men the move took off their squares and put on others.
    #[inline(always)]
    pub fn change(self) -> PlacementChange {
        let Self { mv, moved, taken } = self;
        let (from, to) = (mv.from_sq(), mv.to_sq());
        if mv.is_castling() {
            let (king_to, rook_to) = mv.castled_squares();
            return PlacementChange::Castled {
                color: moved.color(),
                king_from: from,
                king_to,
                rook_from: to,
                rook_to,
            };
        }
        let left = Placed {
            man: moved,
            on: from,
        };
        let appeared = Placed {
            man: match mv.promotion() {
                Some(piece) => Man::new(moved.color(), piece),
                None => moved,
            },
            on: to,
        };
        match taken {
            None => PlacementChange::Moved { left, appeared },
            Some(man) => PlacementChange::Took {
                left,
                taken: Placed {
                    man,
                    on: taken_square(mv),
                },
                appeared,
            },
        }
    }
}

impl Board {
    /// `mv`, the move just made, with the man it took. `moved` is the code of
    /// the man that stood on its origin. Valid until the next move is made or
    /// taken back.
    #[inline(always)]
    pub fn made_move(&self, mv: Move, moved: usize) -> MadeMove {
        let made = MadeMove {
            mv,
            moved: Man::from_code(infra::to_u8(moved)).expect("a move moves a man"),
            taken: Man::from_code(self.state().captured),
        };
        debug_assert!(
            made.change()
                .appeared()
                .all(|Placed { man, on }| self.mailbox.0[on.index()] == man.0.get()),
            "{made:?} was not the last move"
        );
        made
    }
}
