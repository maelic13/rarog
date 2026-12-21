//! Rows: reading them, tracing each, and the trace's reconstruction check.

use std::fs;
use std::thread;

use rarog::board::{Board, Color};
use rarog::eval::classical::trace::{CONSTANT, Target, Trace};
use rarog::eval::classical::{ClassicalEvaluator, ClassicalParams, EvalPath};

/// A row as read: the position, its label from White, the field the parity
/// split reads, and the cluster its errors are counted in (its game's
/// start).
pub struct RawRow {
    pub fen: String,
    pub result: f64,
    pub group: Option<i64>,
    pub cluster: u64,
}

/// How the rows of a file were clustered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clusters {
    /// By the `.starts` file beside the rows: each game's start.
    Starts,
    /// By the split's field.
    Field,
    /// Each row alone: nothing names its game.
    Rows,
}

/// A label as an expected result from White, or `None`.
pub fn parse_result(text: &str) -> Option<f64> {
    match text.trim() {
        "1-0" => return Some(1.0),
        "0-1" => return Some(0.0),
        "1/2-1/2" => return Some(0.5),
        _ => {}
    }
    let value: f64 = text.trim().parse().ok()?;
    (0.0..=1.0).contains(&value).then_some(value)
}

/// The rows of `path`, `fen;result[;field...]`, with `group_field` (counted
/// from the FEN as 0) kept for a parity split, and how they are clustered:
/// by the `.starts` file beside them, line for line, when there is one;
/// otherwise by `group_field`; otherwise each row alone. A line that does not
/// parse is an error: a corpus is read whole or not at all.
pub fn read_rows(
    path: &str,
    group_field: Option<usize>,
) -> Result<(Vec<RawRow>, Clusters), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut rows = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split(';').collect();
        let bad = |what: &str| format!("{path}:{}: {what}: {line}", number + 1);
        let result = fields
            .get(1)
            .and_then(|text| parse_result(text))
            .ok_or_else(|| bad("no result"))?;
        let group = match group_field {
            None => None,
            Some(field) => Some(
                fields
                    .get(field)
                    .and_then(|text| text.trim().parse().ok())
                    .ok_or_else(|| bad("no integer in the split's field"))?,
            ),
        };
        rows.push(RawRow {
            fen: fields[0].to_string(),
            result,
            group,
            cluster: rows.len() as u64,
        });
    }
    if rows.is_empty() {
        return Err(format!("{path}: no rows"));
    }
    let starts = std::path::Path::new(path).with_extension("starts");
    let clusters = if starts.exists() {
        let text = fs::read_to_string(&starts)
            .map_err(|e| format!("cannot read {}: {e}", starts.display()))?;
        let labels: Vec<&str> = text.lines().collect();
        if labels.len() != rows.len() {
            return Err(format!(
                "{}: {} starts for {} rows",
                starts.display(),
                labels.len(),
                rows.len()
            ));
        }
        for (row, label) in rows.iter_mut().zip(labels) {
            row.cluster = u64::from_str_radix(label.trim(), 16)
                .map_err(|_| format!("{}: not a start: {label}", starts.display()))?;
        }
        Clusters::Starts
    } else if group_field.is_some() {
        for row in &mut rows {
            row.cluster = row.group.expect("a split field") as u64;
        }
        Clusters::Field
    } else {
        Clusters::Rows
    };
    Ok((rows, clusters))
}

pub fn threads() -> usize {
    thread::available_parallelism().map_or(4, |n| n.get())
}

/// `f` over `items` in parallel chunks, the results in order.
pub fn par_chunks<T: Sync, R: Send>(items: &[T], f: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let chunk = items.len().div_ceil(threads()).max(1);
    thread::scope(|s| {
        let handles: Vec<_> = items
            .chunks(chunk)
            .map(|part| s.spawn(|| f(part)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a worker"))
            .collect()
    })
}

/// The path as a number: 0 full, 1 lazy, 2 a specialised ending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Path {
    Full = 0,
    Lazy = 1,
    Endgame = 2,
}

impl From<EvalPath> for Path {
    fn from(path: EvalPath) -> Self {
        match path {
            EvalPath::Full => Self::Full,
            EvalPath::Lazy => Self::Lazy,
            EvalPath::Endgame => Self::Endgame,
        }
    }
}

/// A term's target as the model indexes it.
pub const MG: u8 = 0;
pub const EG: u8 = 1;
pub const DANGER_WHITE: u8 = 2;
pub const DANGER_BLACK: u8 = 3;
pub const VALUE: u8 = 4;

fn target_code(target: Target) -> Option<u8> {
    match target {
        Target::Mg => Some(MG),
        Target::Eg => Some(EG),
        Target::Danger(Color::White) => Some(DANGER_WHITE),
        Target::Danger(Color::Black) => Some(DANGER_BLACK),
        Target::Value => Some(VALUE),
        Target::Complexity | Target::InitiativeOffset => None,
    }
}

/// White's value as the trace gives it.
pub fn white_value(trace: &Trace) -> i32 {
    if trace.white_to_move {
        trace.value
    } else {
        -trace.value
    }
}

/// The traced rows the fit reads: what each row's value was at the seeds, and
/// the free coordinates' coefficients, row by row.
#[derive(Default)]
pub struct TraceSet {
    pub result: Vec<f32>,
    /// The path the seeds play.
    pub path: Vec<Path>,
    pub phase: Vec<f32>,
    /// White's played value at the seeds, evaluation units.
    pub played: Vec<f64>,
    /// White's value at the seeds without the lazy exit.
    pub value: Vec<f64>,
    /// White's halves before the initiative at the seeds, without the exit.
    pub halves: Vec<[f64; 2]>,
    /// The lazy exit's score at the seeds, White's, truncated as the exit
    /// computes it, and its bound.
    pub lazy: Vec<[f64; 2]>,
    /// Where each row's terms past the lazy exit's test begin.
    pub mark: Vec<usize>,
    /// The initiative's middlegame cap (complexity plus offset) and the
    /// complexity.
    pub complexity: Vec<[f64; 2]>,
    pub scale: Vec<[f64; 2]>,
    pub danger: Vec<[f64; 2]>,
    pub offsets: Vec<usize>,
    /// Index into the free list.
    pub slot: Vec<u16>,
    pub target: Vec<u8>,
    pub coef: Vec<f32>,
    /// Rows dropped because the side to move is in check.
    pub in_check: usize,
    /// Each row's index among the rows read.
    pub source: Vec<usize>,
}

impl TraceSet {
    pub fn len(&self) -> usize {
        self.result.len()
    }

    fn append(&mut self, mut other: Self) {
        let base = self.slot.len();
        self.result.append(&mut other.result);
        self.path.append(&mut other.path);
        self.phase.append(&mut other.phase);
        self.played.append(&mut other.played);
        self.value.append(&mut other.value);
        self.halves.append(&mut other.halves);
        self.lazy.append(&mut other.lazy);
        self.mark.extend(other.mark.iter().map(|&mark| base + mark));
        self.complexity.append(&mut other.complexity);
        self.scale.append(&mut other.scale);
        self.danger.append(&mut other.danger);
        if self.offsets.is_empty() {
            self.offsets.push(0);
        }
        self.offsets
            .extend(other.offsets.iter().skip(1).map(|&offset| base + offset));
        self.slot.append(&mut other.slot);
        self.target.append(&mut other.target);
        self.coef.append(&mut other.coef);
        self.in_check += other.in_check;
        self.source.append(&mut other.source);
    }

    pub fn count(&self, path: Path) -> usize {
        self.path.iter().filter(|&&p| p == path).count()
    }
}

/// Traces `rows` at `seeds`, keeping the coefficients of `free` (flat
/// indices, the relational families' cells past the weights when `families`).
/// A free coordinate may feed the halves, the danger indices and the value;
/// one that feeds the initiative's complexity is refused.
pub fn trace_rows(
    rows: &[RawRow],
    seeds: &ClassicalParams,
    free: &[usize],
    families: bool,
) -> TraceSet {
    let mut free_index = vec![u16::MAX; rarog::eval::classical::trace::family::SLOTS];
    for (index, &flat) in free.iter().enumerate() {
        free_index[flat] = u16::try_from(index).expect("fewer than 65,535 free coordinates");
    }
    let indexed: Vec<(usize, &RawRow)> = rows.iter().enumerate().collect();
    let parts = par_chunks(&indexed, |part| {
        let mut evaluator = ClassicalEvaluator::with_params(seeds.clone());
        let mut set = TraceSet {
            offsets: vec![0],
            ..TraceSet::default()
        };
        for &(source, row) in part {
            let board = Board::from_fen(&row.fen)
                .unwrap_or_else(|e| panic!("not a position: {}: {e:?}", row.fen));
            if board.is_in_check() {
                set.in_check += 1;
                continue;
            }
            let trace = if families {
                evaluator.trace_families(&board)
            } else {
                evaluator.trace(&board)
            };
            let path = Path::from(trace.path.expect("a finished trace"));
            set.source.push(source);
            set.result.push(row.result as f32);
            set.path.push(path);
            set.phase.push(trace.phase as f32);
            set.played.push(f64::from(white_value(&trace)));
            let full = if trace.white_to_move {
                trace.full_value
            } else {
                -trace.full_value
            };
            set.value.push(f64::from(full));
            set.halves
                .push([f64::from(trace.halves[0]), f64::from(trace.halves[1])]);
            set.lazy.push([
                f64::from((trace.lazy_halves[0] + trace.lazy_halves[1]) / 2),
                f64::from(trace.lazy_bound),
            ]);
            set.complexity.push([
                f64::from(trace.complexity + trace.initiative_offset),
                f64::from(trace.complexity),
            ]);
            set.scale
                .push([f64::from(trace.scale[0]), f64::from(trace.scale[1])]);
            set.danger
                .push([f64::from(trace.danger[0]), f64::from(trace.danger[1])]);
            let mut mark = set.slot.len();
            if path != Path::Endgame {
                for (n, term) in trace.terms.iter().enumerate() {
                    if n == trace.lazy_terms {
                        mark = set.slot.len();
                    }
                    if term.slot == CONSTANT || free_index[usize::from(term.slot)] == u16::MAX {
                        continue;
                    }
                    let Some(code) = target_code(term.target) else {
                        panic!("free coordinate {} feeds the initiative", term.slot);
                    };
                    set.slot.push(free_index[usize::from(term.slot)]);
                    set.target.push(code);
                    set.coef.push(term.coef as f32);
                }
                if trace.lazy_terms == trace.terms.len() {
                    mark = set.slot.len();
                }
            }
            set.mark.push(mark);
            set.offsets.push(set.slot.len());
        }
        set
    });
    let mut set = TraceSet::default();
    for part in parts {
        set.append(part);
    }
    set
}

// --- The reconstruction check ------------------------------------------------

/// The initiative's two corrections, as the evaluation computes them.
pub fn initiative(mg: i32, eg: i32, complexity: i32, offset: i32) -> (i32, i32) {
    (
        mg.signum() * (complexity + offset).min(0).max(-mg.abs()),
        eg.signum() * complexity.max(-eg.abs()),
    )
}

/// The taper of the corrected halves with the scale factor of the side
/// ahead in the endgame half, as the evaluation computes it.
pub fn taper(mg: i32, eg: i32, phase: i32, scale: [i32; 2]) -> i32 {
    let sf = if eg > 0 { scale[0] } else { scale[1] };
    (mg * phase + eg * (128 - phase) * sf / 64) / 128
}

/// The danger index's penalty, `[mg, eg]`, as the evaluation computes it.
pub fn penalty(p: &ClassicalParams, danger: i32) -> [i32; 2] {
    if danger > p.danger_threshold[0] {
        [
            danger * danger / p.danger_map_mg_div[0],
            danger / p.danger_map_eg_div[0],
        ]
    } else {
        [0, 0]
    }
}

/// What the reconstruction found over a corpus.
#[derive(Default, Debug)]
pub struct Verify {
    pub rows: usize,
    pub by_path: [usize; 3],
    pub in_check: usize,
    /// Rows whose reconstruction missed by more than its bound, with the
    /// first few described.
    pub failures: usize,
    pub examples: Vec<String>,
    /// The largest miss over its bound, for each check: the danger indices,
    /// the halves, the value.
    pub worst: [f64; 3],
    /// The largest miss in units, for each check.
    pub largest: [f64; 3],
    /// The bound's largest value, for each check.
    pub bound: [f64; 3],
    /// Every flat index with a coefficient on some row of the fit's paths.
    pub seen: Vec<bool>,
}

impl Verify {
    fn merge(&mut self, other: Self) {
        self.rows += other.rows;
        for i in 0..3 {
            self.by_path[i] += other.by_path[i];
            self.worst[i] = self.worst[i].max(other.worst[i]);
            self.largest[i] = self.largest[i].max(other.largest[i]);
            self.bound[i] = self.bound[i].max(other.bound[i]);
        }
        self.in_check += other.in_check;
        self.failures += other.failures;
        for example in other.examples {
            if self.examples.len() < 10 {
                self.examples.push(example);
            }
        }
        if self.seen.is_empty() {
            self.seen = other.seen;
        } else {
            for (a, b) in self.seen.iter_mut().zip(other.seen) {
                *a |= b;
            }
        }
    }
}

/// Rebuilds every row's value from its trace and `params`, and checks it
/// against the evaluation's, each within its truncations:
///
/// - each danger index from its terms, within its truncations;
/// - White's halves from their terms and the indices' penalties, within
///   theirs;
/// - the complexity and the initiative's offset exactly;
/// - the value from the evaluation's own halves exactly, by the initiative,
///   the scale factor, the taper and the tempo;
/// - the value from the rebuilt halves within the halves' bound carried
///   through the taper, plus the taper's two truncations (on the lazy exit,
///   half the halves' bounds plus one).
pub fn verify(rows: &[RawRow], params: &ClassicalParams) -> Verify {
    let flat: Vec<f64> = crate::manifest::flat_values(params)
        .into_iter()
        .map(f64::from)
        .collect();
    let parts = par_chunks(rows, |part| {
        let mut evaluator = ClassicalEvaluator::with_params(params.clone());
        let mut check = Verify {
            seen: vec![false; ClassicalParams::FLAT_SIZE],
            ..Verify::default()
        };
        for row in part {
            let board = Board::from_fen(&row.fen)
                .unwrap_or_else(|e| panic!("not a position: {}: {e:?}", row.fen));
            if board.is_in_check() {
                check.in_check += 1;
                continue;
            }
            let trace = evaluator.trace(&board);
            // The trace must not change the value.
            assert_eq!(trace.value, evaluator.value(&board).value, "{}", row.fen);
            check.rows += 1;
            let path = Path::from(trace.path.expect("a finished trace"));
            check.by_path[path as usize] += 1;
            if path == Path::Endgame {
                continue;
            }
            let misses = reconstruct(&trace, params, &flat, &mut check.seen);
            let mut failed = false;
            for (i, (miss, bound)) in misses.into_iter().enumerate() {
                check.largest[i] = check.largest[i].max(miss);
                check.bound[i] = check.bound[i].max(bound);
                check.worst[i] = check.worst[i].max(miss - bound);
                failed |= miss > bound + 1e-6;
            }
            if failed {
                check.failures += 1;
                if check.examples.len() < 10 {
                    check.examples.push(format!("{} {misses:?}", row.fen));
                }
            }
        }
        check
    });
    let mut check = Verify::default();
    for part in parts {
        check.merge(part);
    }
    check
}

/// Of two misses and their bounds, the one furthest past its bound, as a miss
/// and a bound.
fn worse(miss: [f64; 2], bound: [f64; 2]) -> (f64, f64) {
    let side = usize::from(miss[1] - bound[1] > miss[0] - bound[0]);
    (miss[side], bound[side])
}

/// How far the evaluator's value of a row may lie from the value rebuilt
/// without truncation from its trace: the truncations the trace counted,
/// carried to the value, as `--verify` bounds it. Zero for a specialised
/// ending, which no weight the fit moves reaches. `flat` is `params` by flat
/// index; `seen` a scratch list of the flat list's length.
pub fn value_bound(
    trace: &Trace,
    params: &ClassicalParams,
    flat: &[f64],
    seen: &mut [bool],
) -> f64 {
    if trace.path == Some(EvalPath::Endgame) {
        return 0.0;
    }
    reconstruct(trace, params, flat, seen)[2].1
}

/// The three misses and their bounds: danger indices, halves (those the lazy
/// exit tests too), value.
fn reconstruct(
    trace: &Trace,
    params: &ClassicalParams,
    flat: &[f64],
    seen: &mut [bool],
) -> [(f64, f64); 3] {
    let mut sums = [0.0f64; 6];
    let mut lazy_sums = [0.0f64; 2];
    for (n, term) in trace.terms.iter().enumerate() {
        let weight = if term.slot == CONSTANT {
            1.0
        } else {
            seen[usize::from(term.slot)] = true;
            flat[usize::from(term.slot)]
        };
        let index = match term.target {
            Target::Mg => 0,
            Target::Eg => 1,
            Target::Danger(Color::White) => 2,
            Target::Danger(Color::Black) => 3,
            Target::Complexity => 4,
            Target::InitiativeOffset => 5,
            Target::Value => continue,
        };
        sums[index] += term.coef * weight;
        if term.target == Target::Complexity {
            sums[5] += term.coef * weight;
        }
        if n < trace.lazy_terms && index < 2 {
            lazy_sums[index] += term.coef * weight;
        }
    }
    let truncations = trace.truncations.map(f64::from);
    let white = white_value(trace);
    let full_white = if trace.white_to_move {
        trace.full_value
    } else {
        -trace.full_value
    };

    // The lazy exit's halves, its test, and its value when taken.
    let lazy_miss = [
        (lazy_sums[0] - f64::from(trace.lazy_halves[0])).abs(),
        (lazy_sums[1] - f64::from(trace.lazy_halves[1])).abs(),
    ];
    let lazy_bounds = trace.lazy_truncations.map(f64::from);
    let exit = (trace.lazy_halves[0] + trace.lazy_halves[1]) / 2;
    let taken = trace.path == Some(EvalPath::Lazy);
    assert_eq!(exit.abs() > trace.lazy_bound, taken, "the lazy exit's test");
    if taken {
        assert_eq!(exit, white, "the lazy exit's value");
    } else {
        assert_eq!(full_white, white, "the played value is the full one");
    }

    // The danger indices, and the penalties the evaluation took for them.
    let mut danger_miss = [0.0f64; 2];
    for side in 0..2 {
        danger_miss[side] = (sums[2 + side] - f64::from(trace.danger[side])).abs();
        assert_eq!(
            penalty(params, trace.danger[side]),
            trace.penalty[side],
            "the penalty of index {}",
            trace.danger[side]
        );
    }
    let mg = sums[0] - f64::from(trace.penalty[0][0]) + f64::from(trace.penalty[1][0]);
    let eg = sums[1] - f64::from(trace.penalty[0][1]) + f64::from(trace.penalty[1][1]);
    let miss = [
        (mg - f64::from(trace.halves[0])).abs(),
        (eg - f64::from(trace.halves[1])).abs(),
    ];
    let (halves_miss, halves_bound) = worse(miss, [truncations[0], truncations[1]]);
    let (lazy_miss, lazy_bound) = worse(lazy_miss, lazy_bounds);
    let (halves_miss, halves_bound) = if lazy_miss - lazy_bound > halves_miss - halves_bound {
        (lazy_miss, lazy_bound)
    } else {
        (halves_miss, halves_bound)
    };
    let (danger_miss, danger_bound) = worse(danger_miss, [truncations[2], truncations[3]]);

    // The complexity and the offset are integers times integers.
    let complexity_miss = (sums[4] - f64::from(trace.complexity))
        .abs()
        .max((sums[5] - f64::from(trace.complexity + trace.initiative_offset)).abs());
    assert!(
        complexity_miss < 1e-6,
        "complexity {} against {}",
        sums[4],
        trace.complexity
    );
    assert_eq!(
        trace.initiative_offset, params.initiative_mg_offset[0],
        "the offset"
    );

    // From the evaluation's own halves the value is exact.
    let tempo = if trace.white_to_move { 1 } else { -1 } * params.tempo[0];
    let (im, ie) = initiative(
        trace.halves[0],
        trace.halves[1],
        trace.complexity,
        trace.initiative_offset,
    );
    let exact = taper(
        trace.halves[0] + im,
        trace.halves[1] + ie,
        trace.phase,
        trace.scale,
    ) + tempo;
    assert_eq!(
        exact, full_white,
        "the value from the evaluation's own halves"
    );

    // From the rebuilt halves, within the halves' misses carried through.
    let rebuilt = crate::model::value_from_halves(
        mg,
        eg,
        f64::from(trace.complexity + trace.initiative_offset),
        f64::from(trace.complexity),
        f64::from(trace.phase),
        [f64::from(trace.scale[0]), f64::from(trace.scale[1])],
    )
    .0 + f64::from(tempo);
    let phase = f64::from(trace.phase);
    let sf = f64::from(trace.scale[0].max(trace.scale[1]));
    // The initiative moves the endgame half away from zero by the
    // complexity: where the truncations leave the half's sign open, the
    // rebuilt value may sit across that jump.
    let jump = if f64::from(trace.halves[1].abs()) <= truncations[1] {
        2.0 * f64::from(trace.complexity.max(0))
    } else {
        0.0
    };
    let value_bound = (truncations[0] * phase
        + (2.0 * truncations[1] + jump) * (128.0 - phase) * sf / 64.0)
        / 128.0
        + 2.0;
    [
        (danger_miss, danger_bound),
        (halves_miss, halves_bound),
        ((rebuilt - f64::from(full_white)).abs(), value_bound),
    ]
}
