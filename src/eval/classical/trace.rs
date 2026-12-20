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
}

thread_local! {
    static RECORDER: RefCell<Option<Recorder>> = const { RefCell::new(None) };
}

impl ClassicalEvaluator {
    /// The value of `board` and how every weight enters it, the lazy exit
    /// held out of reach while the terms are recorded.
    pub fn trace(&mut self, board: &Board) -> Trace {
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
        let weights = flat(&ClassicalParams::DEFAULT);
        assert_eq!(weights.len(), ClassicalParams::FLAT_SIZE);
        let mut evaluator = ClassicalEvaluator::default();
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
}
