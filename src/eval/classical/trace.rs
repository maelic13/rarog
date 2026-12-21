//! The trace of one evaluation: how every weight enters the value, for the
//! static fit (`texel` builds only).
//!
//! An evaluation run under [`ClassicalEvaluator::trace`] records, beside its
//! value, each weight's coefficient in what it feeds: White's middlegame or
//! endgame half, one king's danger index, or the complexity the initiative
//! reads. A part of the value that no weight scales is recorded as a
//! constant. The two halves are the weights' sum plus the danger penalties,
//! which the index's value gives; the value follows from the halves by the
//! initiative, the scale factor, the taper and the tempo, each recorded as
//! the evaluation computed it. Every division that truncates is counted, so
//! a reconstruction knows how far it may miss.
//!
//! The pawn table is bypassed while tracing, so that every pawn term is seen.

use std::cell::RefCell;

use super::{ClassicalEvaluator, EvalPath};
use crate::board::{Board, Color};

/// What a term feeds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// White's middlegame half, before the initiative.
    Mg,
    /// White's endgame half, before the initiative.
    Eg,
    /// The danger index of this colour's king.
    Danger(Color),
    /// The complexity the initiative reads; the middlegame's cap adds the
    /// offset to it.
    Complexity,
    /// The middlegame cap's own offset.
    InitiativeOffset,
    /// The value after the taper, from White.
    Value,
}

/// The slot of a term no weight scales: its coefficient is its value.
pub const CONSTANT: u16 = u16::MAX;

/// One weight's coefficient in one target, or a constant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    /// The weight's index in the flat list ([`super::ClassicalParams::offset`]),
    /// or [`CONSTANT`].
    pub slot: u16,
    pub target: Target,
    pub coef: f64,
}

/// One evaluation as the fit reads it.
///
/// The terms follow the whole evaluation even where the played one takes the
/// lazy exit: the first `lazy_terms` of them are the score the exit tests,
/// and the trace keeps what the test compared, so a fit can take the exit or
/// not as its own weights decide.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    /// How the played value was reached; `None` until the evaluation
    /// finishes.
    pub path: Option<EvalPath>,
    /// The played value from the side to move, as
    /// [`ClassicalEvaluator::value`] returns it.
    pub value: i32,
    /// The value without the lazy exit, from the side to move.
    pub full_value: i32,
    /// White's halves the lazy exit tests, and its bound: the exit is taken
    /// when their mean, truncated, is further from zero than the bound.
    pub lazy_halves: [i32; 2],
    pub lazy_bound: i32,
    /// The terms and the truncations of each half up to the lazy exit's test.
    pub lazy_terms: usize,
    pub lazy_truncations: [u32; 2],
    /// The lazy exit's threshold the evaluator plays.
    pub lazy_threshold: i32,
    pub white_to_move: bool,
    /// 0 (endgame) to 128 (middlegame).
    pub phase: i32,
    /// White's two halves before the initiative, without the lazy exit.
    pub halves: [i32; 2],
    /// The complexity the initiative read.
    pub complexity: i32,
    /// The middlegame cap's offset.
    pub initiative_offset: i32,
    /// The endgame half's scale factor with White as the side ahead, and with
    /// Black.
    pub scale: [i32; 2],
    /// Each king's danger index, White's first.
    pub danger: [i32; 2],
    /// The penalty each index costs its king, `[mg, eg]`.
    pub penalty: [[i32; 2]; 2],
    pub terms: Vec<Term>,
    /// Truncating divisions in White's halves and in each danger index:
    /// middlegame, endgame, White's king, Black's king.
    pub truncations: [u32; 4],
}

/// A recording in progress: the trace, and the parts of it the danger index
/// reads again.
struct Recorder {
    trace: Trace,
    /// Each side's mobility in the middlegame half, by slot.
    mobility_mg: [Vec<u16>; 2],
    /// Each side's shelter in the middlegame half, from its own side.
    shelter_mg: [Vec<(u16, f64)>; 2],
    /// Whether the relational families' counts are recorded.
    families: bool,
}

thread_local! {
    static RECORDER: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

impl ClassicalEvaluator {
    /// The value of `board` and how every weight enters it, the lazy exit
    /// held out of reach while the terms are recorded.
    pub fn trace(&mut self, board: &Board) -> Trace {
        self.trace_with(board, false)
    }

    /// [`Self::trace`], with the relational families' counts as terms of
    /// their cells' slots ([`family`]), each cell a weight of zero.
    pub fn trace_families(&mut self, board: &Board) -> Trace {
        self.trace_with(board, true)
    }

    fn trace_with(&mut self, board: &Board, families: bool) -> Trace {
        let played = self.value(board);
        let threshold = self.lazy_threshold;
        RECORDER.set(Some(Recorder {
            trace: Trace {
                white_to_move: board.side_to_move() == Color::White,
                lazy_threshold: threshold,
                ..Trace::default()
            },
            mobility_mg: [Vec::new(), Vec::new()],
            shelter_mg: [Vec::new(), Vec::new()],
            families,
        }));
        self.lazy_threshold = i32::MAX;
        let full = self.value(board);
        self.lazy_threshold = threshold;
        let mut trace = RECORDER
            .take()
            .expect("the recorder outlives the evaluation")
            .trace;
        trace.path = Some(played.path);
        trace.value = played.value;
        trace.full_value = full.value;
        trace
    }
}

/// Whether an evaluation is being traced.
pub(super) fn on() -> bool {
    RECORDER.with_borrow(Option::is_some)
}

/// Whether an evaluation is being traced with the families' counts.
pub(super) fn families() -> bool {
    RECORDER.with_borrow(|r| r.as_ref().is_some_and(|r| r.families))
}

/// Whether the cells of a family the evaluation adds are traced: in every
/// trace of a build that adds them, else only with the families' counts.
pub(super) fn cells() -> bool {
    if super::RELATIONAL { on() } else { families() }
}

/// The relational families of the static screen, each cell a pair of slots
/// (middlegame, then endgame) counted from each side's own view: the built
/// families' in their weight tables, the others' after the weights.
pub mod family {
    use crate::eval::classical::ClassicalParams;

    /// Where a family's cells are.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Place {
        /// The `[mg, eg]` pairs of the weight table of this name, which a
        /// build with the `relational` feature adds.
        Weights(&'static str),
        /// Past the weights, from this cell on: slots only the screen reads.
        Past(usize),
    }

    /// A family: its name, its cells and where they are.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Family {
        pub name: &'static str,
        pub cells: usize,
        pub place: Place,
    }

    impl Family {
        /// Whether the evaluation has the family's cells as weights.
        pub const fn built(self) -> bool {
            matches!(self.place, Place::Weights(_))
        }
    }

    /// Two own pawns at most two files apart, by both squares in the side's
    /// own view; a pair and its mirror image share a cell.
    pub const A: Family = Family {
        name: "A",
        cells: 297,
        place: Place::Weights("pawn_pair_own"),
    };
    /// An own and an enemy pawn at most two files apart: the own pawn's file
    /// folded to a to d, the enemy pawn's file on it or one or two files
    /// toward the centre or the edge, and both ranks in the side's own view.
    pub const B: Family = Family {
        name: "B",
        cells: 612,
        place: Place::Weights("pawn_pair_enemy"),
    };
    /// The knight's, bishop's and rook's mobility with both queens off.
    pub const E: Family = Family {
        name: "E",
        cells: 38,
        place: Place::Weights("mobility_queenless"),
    };
    /// A minor's and a rook's threat on a piece its side defends, by the
    /// victim: pawn to queen.
    pub const F: Family = Family {
        name: "F",
        cells: 10,
        place: Place::Past(0),
    };
    /// The king's flank: squares attacked, attacked twice, defended,
    /// defended twice.
    pub const G: Family = Family {
        name: "G",
        cells: 4,
        place: Place::Weights("king_flank_counts"),
    };
    /// The man ahead of a passed pawn on its fourth to seventh rank, by the
    /// rank and the man: the enemy's pawn to king, then the own knight to
    /// king.
    pub const I: Family = Family {
        name: "I",
        cells: 44,
        place: Place::Weights("passed_blocker"),
    };

    pub const ALL: [Family; 6] = [A, B, E, F, G, I];

    /// The first slot after the weights.
    pub const BASE: usize = ClassicalParams::FLAT_SIZE;

    /// Every slot, the weights' and the screen's own.
    pub const SLOTS: usize = BASE + 2 * F.cells;

    /// The middlegame slot of `family`'s cell `cell`; the endgame slot
    /// follows it.
    pub const fn slot(family: Family, cell: usize) -> usize {
        match family.place {
            Place::Weights(name) => ClassicalParams::offset(name) + 2 * cell,
            Place::Past(first) => BASE + 2 * (first + cell),
        }
    }

    /// The family and the cell of a slot, and whether it is the endgame
    /// half; `None` for a slot of no family.
    pub fn of_slot(slot: usize) -> Option<(Family, usize, bool)> {
        ALL.into_iter().find_map(|f| {
            let index = slot.checked_sub(self::slot(f, 0))?;
            (index < 2 * f.cells).then_some((f, index / 2, index % 2 == 1))
        })
    }

    /// Whether the plain trace leaves the family out: the screen's own
    /// families, and every family in a build without the cells.
    pub const fn screen_only(family: Family) -> bool {
        !(super::super::RELATIONAL && family.built())
    }

    /// A pawn's square in its side's view: its file 0 to 7 and its rank 1
    /// to 6 (the second rank is 1).
    pub type Square = (usize, usize);

    fn mirror((file, rank): Square) -> Square {
        (7 - file, rank)
    }

    /// The cell of each key, in the keys' order.
    fn index_of<K: Ord + Copy>(
        keys: impl Iterator<Item = K>,
    ) -> std::collections::BTreeMap<K, usize> {
        let set: std::collections::BTreeSet<K> = keys.collect();
        set.into_iter().enumerate().map(|(i, k)| (k, i)).collect()
    }

    fn pawn_squares() -> impl Iterator<Item = Square> {
        (0..8).flat_map(|file| (1..7).map(move |rank| (file, rank)))
    }

    /// Family A's key: the two squares in order, the smaller of the pair's
    /// and its mirror image's.
    fn own_key(a: Square, b: Square) -> (Square, Square) {
        let order = |x: Square, y: Square| if x <= y { (x, y) } else { (y, x) };
        order(a, b).min(order(mirror(a), mirror(b)))
    }

    /// Family B's key: the own pawn's file folded, the enemy pawn's file
    /// offset toward the centre (positive) or the edge, both ranks.
    fn enemy_key(own: Square, enemy: Square) -> (usize, isize, usize, usize) {
        let (own, enemy) = if own.0 < 4 {
            (own, enemy)
        } else {
            (mirror(own), mirror(enemy))
        };
        let offset = enemy.0.cast_signed() - own.0.cast_signed();
        (own.0, offset, own.1, enemy.1)
    }

    fn near(a: Square, b: Square) -> bool {
        a != b && a.0.abs_diff(b.0) <= 2
    }

    fn own_table() -> &'static std::collections::BTreeMap<(Square, Square), usize> {
        static TABLE: std::sync::OnceLock<std::collections::BTreeMap<(Square, Square), usize>> =
            std::sync::OnceLock::new();
        TABLE.get_or_init(|| {
            index_of(
                pawn_squares()
                    .flat_map(|a| pawn_squares().map(move |b| (a, b)))
                    .filter(|&(a, b)| near(a, b))
                    .map(|(a, b)| own_key(a, b)),
            )
        })
    }

    fn enemy_table() -> &'static std::collections::BTreeMap<(usize, isize, usize, usize), usize> {
        static TABLE: std::sync::OnceLock<
            std::collections::BTreeMap<(usize, isize, usize, usize), usize>,
        > = std::sync::OnceLock::new();
        TABLE.get_or_init(|| {
            index_of(
                pawn_squares()
                    .flat_map(|a| pawn_squares().map(move |b| (a, b)))
                    .filter(|&(a, b)| a.0.abs_diff(b.0) <= 2)
                    .map(|(a, b)| enemy_key(a, b)),
            )
        })
    }

    /// Family A's cell of two own pawns, or `None` past two files apart.
    pub fn own_pair(a: Square, b: Square) -> Option<usize> {
        near(a, b).then(|| own_table()[&own_key(a, b)])
    }

    /// Family B's cell of an own pawn and an enemy pawn, or `None` past two
    /// files apart.
    pub fn enemy_pair(own: Square, enemy: Square) -> Option<usize> {
        (own.0.abs_diff(enemy.0) <= 2).then(|| enemy_table()[&enemy_key(own, enemy)])
    }

    /// Family E's first cell of each kind: knight, bishop, rook.
    pub const MOBILITY: [usize; 3] = [0, 9, 23];

    /// Family I's cell of the man ahead of a passer on relative rank 3 to 6
    /// (the fourth to the seventh), the man's kind 0 (pawn) to 5 (king);
    /// `None` for an own pawn, which no passer has ahead.
    pub fn ahead_of_passer(rank: usize, own: bool, kind: usize) -> Option<usize> {
        let man = if own { kind.checked_sub(1)? + 6 } else { kind };
        Some((rank - 3) * 11 + man)
    }
}

/// `us`'s count `n` of a family's cell, in both halves: a built family's
/// when [`cells`] holds, the screen's own only with the families' counts.
pub(super) fn family_count(us: Color, slot: usize, n: f64) {
    let traced = if slot < family::BASE {
        cells()
    } else {
        families()
    };
    if traced {
        half(us, Target::Mg, slot, n);
        half(us, Target::Eg, slot + 1, n);
    }
}

fn with<R>(f: impl FnOnce(&mut Recorder) -> R) -> R {
    RECORDER.with_borrow_mut(|recorder| f(recorder.as_mut().expect("tracing")))
}

/// The sign of `us`'s terms in White's halves.
pub(super) fn sign(us: Color) -> f64 {
    match us {
        Color::White => 1.0,
        Color::Black => -1.0,
    }
}

fn slot(slot: usize) -> u16 {
    u16::try_from(slot).expect("the flat list fits a slot")
}

/// A weight's coefficient in a target.
pub(super) fn add(target: Target, flat: usize, coef: f64) {
    if coef != 0.0 {
        with(|r| {
            r.trace.terms.push(Term {
                slot: slot(flat),
                target,
                coef,
            });
        });
    }
}

/// `us`'s weight in one half, `n` times.
pub(super) fn half(us: Color, target: Target, flat: usize, n: f64) {
    add(target, flat, sign(us) * n);
}

/// `us`'s `[mg, eg]` weight at `flat`, `n` times.
pub(super) fn pair(us: Color, flat: usize, n: f64) {
    half(us, Target::Mg, flat, n);
    half(us, Target::Eg, flat + 1, n);
}

/// `us`'s single weight at `flat`, `n` times in each half.
pub(super) fn pair_both(us: Color, flat: usize, n: f64) {
    half(us, Target::Mg, flat, n);
    half(us, Target::Eg, flat, n);
}

/// A part of `us`'s score that no weight scales.
pub(super) fn constant(us: Color, mg: i32, eg: i32) {
    with(|r| {
        for (target, value) in [(Target::Mg, mg), (Target::Eg, eg)] {
            if value != 0 {
                r.trace.terms.push(Term {
                    slot: CONSTANT,
                    target,
                    coef: sign(us) * f64::from(value),
                });
            }
        }
    });
}

/// A division that truncated in a target.
pub(super) fn truncated(target: Target) {
    with(|r| {
        let index = match target {
            Target::Mg => 0,
            Target::Eg => 1,
            Target::Danger(Color::White) => 2,
            Target::Danger(Color::Black) => 3,
            _ => return,
        };
        r.trace.truncations[index] += 1;
    });
}

/// The number of terms so far.
pub(super) fn mark() -> usize {
    with(|r| r.trace.terms.len())
}

/// The terms recorded since `mark`, divided by `divisor`, with the
/// truncation of each half they feed counted.
pub(super) fn divide_since(mark: usize, divisor: i32) {
    with(|r| {
        let mut halves = [false; 2];
        for term in &mut r.trace.terms[mark..] {
            term.coef /= f64::from(divisor);
            match term.target {
                Target::Mg => halves[0] = true,
                Target::Eg => halves[1] = true,
                _ => {}
            }
        }
        for (index, fed) in halves.into_iter().enumerate() {
            if fed {
                r.trace.truncations[index] += 1;
            }
        }
    });
}

/// The terms recorded since `mark`, taken out.
pub(super) fn take_since(mark: usize) -> Vec<Term> {
    with(|r| r.trace.terms.split_off(mark))
}

/// `us`'s shelter, chosen among its candidates: its terms enter the halves,
/// and its middlegame part is kept for the danger index.
pub(super) fn record_shelter(us: Color, terms: Vec<Term>) {
    with(|r| {
        r.shelter_mg[us as usize] = terms
            .iter()
            .filter(|term| term.target == Target::Mg)
            .map(|term| (term.slot, term.coef * sign(us)))
            .collect();
        r.trace.terms.extend(terms);
    });
}

/// `us`'s piece reaching the mobility entries at `mg` and `eg`.
pub(super) fn record_mobility(us: Color, mg: usize, eg: usize) {
    half(us, Target::Mg, mg, 1.0);
    half(us, Target::Eg, eg, 1.0);
    with(|r| r.mobility_mg[us as usize].push(slot(mg)));
}

/// The danger index of `us`'s king reads the two sides' mobility in the
/// middlegame half, theirs less ours, and less its own shelter's
/// middlegame part times `mul / div`.
pub(super) fn danger_reads(us: Color, mul: i32, div: i32) {
    let target = Target::Danger(us);
    let them = super::opposite(us);
    with(|r| {
        let mobility = r.mobility_mg[them as usize]
            .iter()
            .map(|&slot| (slot, 1.0))
            .chain(r.mobility_mg[us as usize].iter().map(|&slot| (slot, -1.0)));
        let shelter = r.shelter_mg[us as usize]
            .iter()
            .map(|&(slot, coef)| (slot, -coef * f64::from(mul) / f64::from(div)));
        let terms: Vec<Term> = mobility
            .chain(shelter)
            .map(|(slot, coef)| Term { slot, target, coef })
            .collect();
        r.trace.terms.extend(terms);
    });
    truncated(target);
}

/// The danger index of `us`'s king and the penalty it cost.
pub(super) fn record_danger(us: Color, index: i32, penalty: [i32; 2]) {
    with(|r| {
        r.trace.danger[us as usize] = index;
        r.trace.penalty[us as usize] = penalty;
    });
}

/// What the value read beyond the halves.
pub(super) fn scalars(f: impl FnOnce(&mut Trace)) {
    with(|r| f(&mut r.trace));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::classical::ClassicalParams;

    const FIXTURE: &str = include_str!("../../../tests/data/eval-parity-v1.tsv");

    /// Every weight by its index in the flat list.
    fn flat(params: &ClassicalParams) -> Vec<f64> {
        ClassicalParams::NAMES
            .iter()
            .flat_map(|&(name, len)| (0..len).map(move |index| f64::from(params.get(name, index))))
            .collect()
    }

    /// On every fixture row the trace leaves the value as it is, and its terms
    /// rebuild White's two halves and both danger indices, and the halves the
    /// lazy exit tests, each within the truncations it counted: a weight used
    /// and not traced misses. The exit's test on the traced halves takes the
    /// played path.
    #[test]
    fn the_terms_rebuild_the_halves_and_the_danger_indices() {
        // A build with the relational cells reads them drawn, not zero.
        #[cfg(feature = "relational")]
        let params =
            super::super::relational_tests::with_cells(&super::super::relational_tests::TABLES, 7);
        #[cfg(not(feature = "relational"))]
        let params = ClassicalParams::DEFAULT;
        let weights = flat(&params);
        assert_eq!(weights.len(), ClassicalParams::FLAT_SIZE);
        let mut evaluator = ClassicalEvaluator::with_params(params);
        let (mut rebuilt, mut lazy) = (0, 0);
        for line in FIXTURE.lines().map(|line| line.trim_end_matches('\r')) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fen = line.split('\t').next().expect("a FEN");
            let board = Board::from_fen(fen).expect("a fixture FEN");
            if board.is_in_check() {
                continue;
            }
            let trace = evaluator.trace(&board);
            let played = evaluator.value(&board);
            assert_eq!(
                (trace.value, trace.path),
                (played.value, Some(played.path)),
                "{fen}"
            );
            if played.path == EvalPath::Endgame {
                continue;
            }
            let mut sums = [0.0f64; 6];
            for (n, term) in trace.terms.iter().enumerate() {
                let index = match term.target {
                    Target::Mg => 0,
                    Target::Eg => 1,
                    Target::Danger(Color::White) => 2,
                    Target::Danger(Color::Black) => 3,
                    _ => continue,
                };
                let weight = if term.slot == CONSTANT {
                    1.0
                } else {
                    weights[usize::from(term.slot)]
                };
                sums[index] += term.coef * weight;
                if n < trace.lazy_terms && index < 2 {
                    sums[4 + index] += term.coef * weight;
                }
            }
            for half in 0..2 {
                sums[half] -= f64::from(trace.penalty[0][half] - trace.penalty[1][half]);
            }
            let expected = [
                trace.halves[0],
                trace.halves[1],
                trace.danger[0],
                trace.danger[1],
                trace.lazy_halves[0],
                trace.lazy_halves[1],
            ];
            let truncations = [
                trace.truncations[0],
                trace.truncations[1],
                trace.truncations[2],
                trace.truncations[3],
                trace.lazy_truncations[0],
                trace.lazy_truncations[1],
            ];
            for index in 0..6 {
                let miss = (sums[index] - f64::from(expected[index])).abs();
                let bound = f64::from(truncations[index]) + 1e-9;
                assert!(
                    miss <= bound,
                    "{fen}: target {index} misses by {miss} over {bound}"
                );
            }
            let exit = (trace.lazy_halves[0] + trace.lazy_halves[1]) / 2;
            assert_eq!(
                exit.abs() > trace.lazy_bound,
                played.path == EvalPath::Lazy,
                "{fen}"
            );
            lazy += usize::from(played.path == EvalPath::Lazy);
            rebuilt += 1;
        }
        assert!(
            rebuilt > 5_000 && lazy > 100,
            "{rebuilt} rows rebuilt, {lazy} lazy"
        );
    }

    /// Every cell of the pawn-pair families is reached by some pair of
    /// squares, and none lies past its family.
    #[test]
    fn the_pair_families_fill_their_cells() {
        use super::family::{A, B, enemy_pair, own_pair};
        let squares: Vec<(usize, usize)> =
            (0..8).flat_map(|f| (1..7).map(move |r| (f, r))).collect();
        let mirror = |(f, r): (usize, usize)| (7 - f, r);
        let mut own = vec![false; A.cells];
        let mut enemy = vec![false; B.cells];
        for &a in &squares {
            for &b in &squares {
                if a != b
                    && let Some(cell) = own_pair(a, b)
                {
                    own[cell] = true;
                    assert_eq!(own_pair(b, a), Some(cell), "the pair is unordered");
                    assert_eq!(
                        own_pair(mirror(a), mirror(b)),
                        Some(cell),
                        "the mirror's cell"
                    );
                }
                if let Some(cell) = enemy_pair(a, b) {
                    enemy[cell] = true;
                    assert_eq!(
                        enemy_pair(mirror(a), mirror(b)),
                        Some(cell),
                        "the mirror's cell"
                    );
                }
            }
        }
        assert!(own.iter().all(|&hit| hit) && enemy.iter().all(|&hit| hit));
    }

    /// With the families the trace's value and its other terms are the plain
    /// trace's; the families' terms fall on their own slots.
    #[test]
    fn the_families_add_terms_and_change_nothing_else() {
        use super::family::{SLOTS, of_slot, screen_only};
        let mut evaluator = ClassicalEvaluator::default();
        let mut cells = 0;
        for line in FIXTURE
            .lines()
            .map(|line| line.trim_end_matches('\r'))
            .take(2000)
        {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let board = Board::from_fen(line.split('\t').next().expect("a FEN")).expect("a FEN");
            if board.is_in_check() {
                continue;
            }
            let plain = evaluator.trace(&board);
            let with = evaluator.trace_families(&board);
            assert_eq!(
                (plain.value, plain.full_value),
                (with.value, with.full_value)
            );
            let (family, rest): (Vec<Term>, Vec<Term>) = with.terms.iter().partition(|term| {
                term.slot != CONSTANT
                    && of_slot(usize::from(term.slot)).is_some_and(|(f, _, _)| screen_only(f))
            });
            assert_eq!(rest, plain.terms);
            assert!(family.iter().all(|term| usize::from(term.slot) < SLOTS));
            cells += family.len();
        }
        // A build with the cells traces only the screen's own family apart.
        let least = if super::super::RELATIONAL {
            1_000
        } else {
            10_000
        };
        assert!(cells > least, "{cells} family terms");
    }
}
