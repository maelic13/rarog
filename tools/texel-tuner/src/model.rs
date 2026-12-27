//! The value as a function of the free coordinates, the link from value to
//! expected result, and the loss with its gradient.
//!
//! A row's value at the seeds is the evaluation's own. Away from them the
//! model moves it by the trace: the halves by their coefficients, each danger
//! index by its coefficients with the index's penalty recomputed exactly from
//! the index (so the derivative through the square is exact), the initiative
//! and the scale factor from the moved halves, then the taper. The model
//! keeps each row's path, the lazy exit's choice included.

use crate::rows::{DANGER_BLACK, DANGER_WHITE, EG, MG, Path, TraceSet, VALUE, par_chunks};

/// The search units' scale: the link reads the value in search units.
pub const UNITS: f64 = 684.0 / 1024.0;

/// The link: `sigmoid(slope × search value / 400)`, the slope
/// `k0 + k1 × (1 − phase / 128)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Link {
    pub k0: f64,
    pub k1: f64,
}

impl Link {
    pub fn slope(self, phase: f64) -> f64 {
        self.k0 + self.k1 * (1.0 - phase / 128.0)
    }

    /// The slope at the middlegame's end and at the endgame's.
    pub fn ends(self) -> [f64; 2] {
        [self.k0, self.k0 + self.k1]
    }
}

/// The danger map, fixed in every arm.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    pub threshold: f64,
    pub mg_div: f64,
    pub eg_div: f64,
}

impl Map {
    pub fn of(p: &rarog::eval::classical::ClassicalParams) -> Self {
        Self {
            threshold: f64::from(p.danger_threshold[0]),
            mg_div: f64::from(p.danger_map_mg_div[0]),
            eg_div: f64::from(p.danger_map_eg_div[0]),
        }
    }

    /// The middlegame penalty's second derivative by the index; the
    /// endgame's is zero.
    fn curvature(self, danger: f64) -> f64 {
        if danger > self.threshold {
            2.0 / self.mg_div
        } else {
            0.0
        }
    }

    /// The penalty of an index and its derivative, `[mg, eg]` each.
    fn penalty(self, danger: f64) -> ([f64; 2], [f64; 2]) {
        if danger > self.threshold {
            (
                [danger * danger / self.mg_div, danger / self.eg_div],
                [2.0 * danger / self.mg_div, 1.0 / self.eg_div],
            )
        } else {
            ([0.0; 2], [0.0; 2])
        }
    }
}

/// The value from White's halves before the initiative: the initiative, the
/// scale factor of the side ahead and the taper, without truncation; with the
/// derivatives by the two halves.
pub fn value_from_halves(
    mg: f64,
    eg: f64,
    cap: f64,
    complexity: f64,
    phase: f64,
    scale: [f64; 2],
) -> (f64, [f64; 2]) {
    // The middlegame half is moved toward zero by the cap's negative part,
    // never past it; the endgame half by the complexity, never past it.
    let cut = -cap.min(0.0);
    let (tmg, dmg) = if mg.abs() <= cut {
        (0.0, 0.0)
    } else {
        (mg - mg.signum() * cut, 1.0)
    };
    let (teg, deg) = if eg == 0.0 || complexity < -eg.abs() {
        (0.0, 0.0)
    } else {
        (eg + eg.signum() * complexity, 1.0)
    };
    let sf = if teg > 0.0 { scale[0] } else { scale[1] };
    let value = (tmg * phase + teg * (128.0 - phase) * sf / 64.0) / 128.0;
    (
        value,
        [
            dmg * phase / 128.0,
            deg * (128.0 - phase) * sf / 64.0 / 128.0,
        ],
    )
}

/// What the loss reads.
pub struct Model<'a> {
    pub set: &'a TraceSet,
    pub map: Map,
    /// Whether rows in a specialised ending count.
    pub with_endgame: bool,
    /// Labels in place of the rows' own, for the null refit.
    pub labels: Option<&'a [f32]>,
    /// The rows counted, when not all: a fold, or the rows left out of one.
    pub mask: Option<&'a [bool]>,
    /// A coordinate added to White's value on every row the evaluation
    /// scores (the full path and the lazy exit): a constant for White, which
    /// games have and a colour-symmetric evaluation cannot.
    pub constant: Option<usize>,
}

/// A loss over rows: its sum and the rows counted.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loss {
    pub sum: f64,
    pub rows: usize,
}

impl Loss {
    pub fn mean(self) -> f64 {
        self.sum / self.rows as f64
    }
}

/// `log(1 + e^t)` without overflow.
fn softplus(t: f64) -> f64 {
    if t > 0.0 {
        t + (-t).exp().ln_1p()
    } else {
        t.exp().ln_1p()
    }
}

fn sigmoid(t: f64) -> f64 {
    1.0 / (1.0 + (-t).exp())
}

/// The cross-entropy of a value in evaluation units against a result.
pub fn cross_entropy(link: Link, value: f64, phase: f64, result: f64) -> f64 {
    let t = link.slope(phase) * value * UNITS / 400.0;
    softplus(t) - result * t
}

impl Model<'_> {
    pub fn counts(&self, i: usize) -> bool {
        (self.with_endgame || self.set.path[i] != Path::Endgame)
            && self.mask.is_none_or(|mask| mask[i])
    }

    fn result(&self, i: usize) -> f64 {
        f64::from(self.labels.map_or(self.set.result[i], |labels| labels[i]))
    }

    /// Row `i`'s value at `delta` (the free coordinates less their seeds),
    /// its derivatives by the five targets, the end of the terms they apply
    /// to (on the lazy exit, the terms its test reads), and the path.
    pub fn value(&self, i: usize, delta: &[f64]) -> (f64, [f64; 5], usize, Path) {
        let (value, dv, end, path, _) = self.value_and_curvature(i, delta);
        (value, dv, end, path)
    }

    /// [`Self::value`], and the value's second derivative by each danger
    /// index: the square of the index's penalty, through the middlegame half.
    pub fn value_and_curvature(
        &self,
        i: usize,
        delta: &[f64],
    ) -> (f64, [f64; 5], usize, Path, [f64; 2]) {
        let (value, dv, end, path, second) = self.traced_value(i, delta);
        let constant = match (self.constant, path) {
            (Some(c), Path::Full | Path::Lazy) => delta[c],
            _ => 0.0,
        };
        (value + constant, dv, end, path, second)
    }

    /// The value the trace's terms give, without the constant for White.
    fn traced_value(&self, i: usize, delta: &[f64]) -> (f64, [f64; 5], usize, Path, [f64; 2]) {
        let set = self.set;
        let (start, mark, end) = (set.offsets[i], set.mark[i], set.offsets[i + 1]);
        if set.path[i] == Path::Endgame {
            return (set.played[i], [0.0; 5], start, Path::Endgame, [0.0; 2]);
        }
        let mut moved = [0.0f64; 5];
        for j in start..end {
            if j == mark {
                // The lazy exit's test reads the halves so far.
                let [score, bound] = set.lazy[i];
                let lazy = score + (moved[usize::from(MG)] + moved[usize::from(EG)]) / 2.0;
                if lazy.abs() > bound {
                    return (lazy, [0.5, 0.5, 0.0, 0.0, 0.0], mark, Path::Lazy, [0.0; 2]);
                }
            }
            moved[usize::from(set.target[j])] +=
                f64::from(set.coef[j]) * delta[usize::from(set.slot[j])];
        }
        if mark == end {
            let [score, bound] = set.lazy[i];
            let lazy = score + (moved[usize::from(MG)] + moved[usize::from(EG)]) / 2.0;
            if lazy.abs() > bound {
                return (lazy, [0.5, 0.5, 0.0, 0.0, 0.0], mark, Path::Lazy, [0.0; 2]);
            }
        }
        let [mg0, eg0] = set.halves[i];
        let [d0w, d0b] = set.danger[i];
        let (pw0, _) = self.map.penalty(d0w);
        let (pb0, _) = self.map.penalty(d0b);
        let (dw, db) = (
            d0w + moved[usize::from(DANGER_WHITE)],
            d0b + moved[usize::from(DANGER_BLACK)],
        );
        let (pw, gw) = self.map.penalty(dw);
        let (pb, gb) = self.map.penalty(db);
        let mg = mg0 + moved[usize::from(MG)] - (pw[0] - pw0[0]) + (pb[0] - pb0[0]);
        let eg = eg0 + moved[usize::from(EG)] - (pw[1] - pw0[1]) + (pb[1] - pb0[1]);
        let [cap, complexity] = set.complexity[i];
        let phase = f64::from(set.phase[i]);
        let scale = set.scale[i];
        let (at_seeds, _) = value_from_halves(mg0, eg0, cap, complexity, phase, scale);
        let (now, [dmg, deg]) = value_from_halves(mg, eg, cap, complexity, phase, scale);
        (
            set.value[i] + now - at_seeds + moved[usize::from(VALUE)],
            [
                dmg,
                deg,
                -(gw[0] * dmg + gw[1] * deg),
                gb[0] * dmg + gb[1] * deg,
                1.0,
            ],
            end,
            Path::Full,
            [-self.map.curvature(dw) * dmg, self.map.curvature(db) * dmg],
        )
    }

    /// The loss at `delta` under `link`, and with `gradient` its gradient by
    /// the free coordinates, both summed over the rows counted.
    pub fn loss(&self, link: Link, delta: &[f64], gradient: Option<&mut [f64]>) -> Loss {
        let set = self.set;
        let rows: Vec<usize> = (0..set.len()).collect();
        let want_gradient = gradient.is_some();
        let parts = par_chunks(&rows, |part| {
            let mut loss = Loss::default();
            let mut grad = if want_gradient {
                vec![0.0f64; delta.len()]
            } else {
                Vec::new()
            };
            for &i in part {
                if !self.counts(i) {
                    continue;
                }
                let phase = f64::from(set.phase[i]);
                let (value, dv, last, path) = self.value(i, delta);
                let r = self.result(i);
                let scale = link.slope(phase) * UNITS / 400.0;
                let t = scale * value;
                loss.sum += softplus(t) - r * t;
                loss.rows += 1;
                if want_gradient {
                    let by_value = (sigmoid(t) - r) * scale;
                    if let Some(c) = self.constant
                        && path != Path::Endgame
                    {
                        grad[c] += by_value;
                    }
                    for j in set.offsets[i]..last {
                        grad[usize::from(set.slot[j])] +=
                            by_value * dv[usize::from(set.target[j])] * f64::from(set.coef[j]);
                    }
                }
            }
            (loss, grad)
        });
        let mut total = Loss::default();
        let mut gradient = gradient;
        for (loss, grad) in parts {
            total.sum += loss.sum;
            total.rows += loss.rows;
            if let Some(gradient) = gradient.as_deref_mut() {
                for (g, part) in gradient.iter_mut().zip(grad) {
                    *g += part;
                }
            }
        }
        total
    }

    /// The loss at `delta`, its gradient, and its Hessian in two parts: the
    /// link's curvature (Gauss-Newton, positive semi-definite), and the
    /// value's own through the square of each danger index's penalty, which
    /// may be indefinite; all summed over the rows counted. Other second
    /// derivatives of the value are zero or a jump. Both are dense,
    /// row-major.
    pub fn curvature(&self, link: Link, delta: &[f64]) -> (Loss, Vec<f64>, Vec<f64>, Vec<f64>) {
        let set = self.set;
        let n = delta.len();
        let rows: Vec<usize> = (0..set.len()).collect();
        let parts = par_chunks(&rows, |part| {
            let mut loss = Loss::default();
            let mut grad = vec![0.0f64; n];
            let mut hess = vec![0.0f64; n * n];
            let mut second_hess = vec![0.0f64; n * n];
            let mut row = Vec::new();
            let mut danger: [Vec<(usize, f64)>; 2] = [Vec::new(), Vec::new()];
            for &i in part {
                if !self.counts(i) {
                    continue;
                }
                let phase = f64::from(set.phase[i]);
                let (value, dv, last, path, second) = self.value_and_curvature(i, delta);
                let r = self.result(i);
                let scale = link.slope(phase) * UNITS / 400.0;
                let t = scale * value;
                loss.sum += softplus(t) - r * t;
                loss.rows += 1;
                let p = sigmoid(t);
                row.clear();
                if let Some(c) = self.constant
                    && path != Path::Endgame
                {
                    row.push((c, 1.0));
                }
                for j in set.offsets[i]..last {
                    let d = dv[usize::from(set.target[j])] * f64::from(set.coef[j]);
                    if d != 0.0 {
                        row.push((usize::from(set.slot[j]), d));
                    }
                }
                let by_value = (p - r) * scale;
                let weight = p * (1.0 - p) * scale * scale;
                for &(a, da) in &row {
                    grad[a] += by_value * da;
                    let wa = weight * da;
                    let line = &mut hess[a * n..(a + 1) * n];
                    for &(b, db) in &row {
                        line[b] += wa * db;
                    }
                }
                if second != [0.0; 2] {
                    danger[0].clear();
                    danger[1].clear();
                    for j in set.offsets[i]..last {
                        let side = match set.target[j] {
                            DANGER_WHITE => 0,
                            DANGER_BLACK => 1,
                            _ => continue,
                        };
                        danger[side].push((usize::from(set.slot[j]), f64::from(set.coef[j])));
                    }
                    for side in 0..2 {
                        let w = by_value * second[side];
                        if w == 0.0 {
                            continue;
                        }
                        for &(a, ca) in &danger[side] {
                            let line = &mut second_hess[a * n..(a + 1) * n];
                            for &(b, cb) in &danger[side] {
                                line[b] += w * ca * cb;
                            }
                        }
                    }
                }
            }
            (loss, grad, hess, second_hess)
        });
        let mut total = Loss::default();
        let mut grad = vec![0.0f64; n];
        let mut hess = vec![0.0f64; n * n];
        let mut second = vec![0.0f64; n * n];
        for (loss, g, h, s) in parts {
            total.sum += loss.sum;
            total.rows += loss.rows;
            for (a, b) in grad.iter_mut().zip(g) {
                *a += b;
            }
            for (a, b) in hess.iter_mut().zip(h) {
                *a += b;
            }
            for (a, b) in second.iter_mut().zip(s) {
                *a += b;
            }
        }
        (total, grad, hess, second)
    }

    /// The rows counted, and the diagonal of [`Self::curvature`]'s first part
    /// summed over them, in memory that grows with the coordinates alone.
    pub fn diagonal(&self, link: Link, delta: &[f64]) -> (usize, Vec<f64>) {
        let set = self.set;
        let n = delta.len();
        let rows: Vec<usize> = (0..set.len()).collect();
        let parts = par_chunks(&rows, |part| {
            let mut counted = 0usize;
            let mut diagonal = vec![0.0f64; n];
            // One row's derivative by each coordinate: a coordinate can have
            // several terms in a row, which add before they are squared.
            let mut row = vec![0.0f64; n];
            for &i in part {
                if !self.counts(i) {
                    continue;
                }
                counted += 1;
                let (value, dv, last, path) = self.value(i, delta);
                let scale = link.slope(f64::from(set.phase[i])) * UNITS / 400.0;
                let p = sigmoid(scale * value);
                let weight = p * (1.0 - p) * scale * scale;
                if let Some(c) = self.constant
                    && path != Path::Endgame
                {
                    diagonal[c] += weight;
                }
                let terms = set.offsets[i]..last;
                for j in terms.clone() {
                    row[usize::from(set.slot[j])] +=
                        dv[usize::from(set.target[j])] * f64::from(set.coef[j]);
                }
                for j in terms {
                    let d = std::mem::take(&mut row[usize::from(set.slot[j])]);
                    diagonal[usize::from(set.slot[j])] += weight * d * d;
                }
            }
            (counted, diagonal)
        });
        let mut counted = 0;
        let mut diagonal = vec![0.0f64; n];
        for (count, part) in parts {
            counted += count;
            for (a, b) in diagonal.iter_mut().zip(part) {
                *a += b;
            }
        }
        (counted, diagonal)
    }

    /// Row `i`'s cross-entropy at `delta` under `link`.
    pub fn row_loss(&self, link: Link, i: usize, delta: &[f64]) -> f64 {
        let (value, _, _, _) = self.value(i, delta);
        cross_entropy(link, value, f64::from(self.set.phase[i]), self.result(i))
    }

    /// Each counted row's value at `delta`, with its phase and result.
    pub fn values(&self, delta: &[f64]) -> Vec<(f64, f64, f64)> {
        (0..self.set.len())
            .filter(|&i| self.counts(i))
            .map(|i| {
                (
                    self.value(i, delta).0,
                    f64::from(self.set.phase[i]),
                    self.result(i),
                )
            })
            .collect()
    }
}

/// The solution of `a x = b` for a symmetric positive definite `a`
/// (row-major, `n` by `n`) by Cholesky's method, or `None` if `a` is not.
pub fn solve(a: &[f64], b: &[f64]) -> Option<Vec<f64>> {
    let n = b.len();
    let mut l = vec![0.0f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i * n + j];
            for k in 0..j {
                sum -= l[i * n + k] * l[j * n + k];
            }
            if i == j {
                if sum <= 0.0 {
                    return None;
                }
                l[i * n + i] = sum.sqrt();
            } else {
                l[i * n + j] = sum / l[j * n + j];
            }
        }
    }
    let mut y = vec![0.0f64; n];
    for i in 0..n {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i * n + k] * y[k];
        }
        y[i] = sum / l[i * n + i];
    }
    let mut x = vec![0.0f64; n];
    for i in (0..n).rev() {
        let mut sum = y[i];
        for k in i + 1..n {
            sum -= l[k * n + i] * x[k];
        }
        x[i] = sum / l[i * n + i];
    }
    Some(x)
}

/// The link fitted to `(value, phase, result)` rows: Newton's method on the
/// mean cross-entropy, which is convex in `(k0, k1)`.
pub fn fit_link(rows: &[(f64, f64, f64)]) -> Link {
    let mut k = [1.5f64, 0.5f64];
    for _ in 0..100 {
        let mut grad = [0.0f64; 2];
        let mut hess = [[0.0f64; 2]; 2];
        for &(value, phase, result) in rows {
            let x = [
                value * UNITS / 400.0,
                (1.0 - phase / 128.0) * value * UNITS / 400.0,
            ];
            let t = k[0] * x[0] + k[1] * x[1];
            let p = sigmoid(t);
            let w = p * (1.0 - p);
            for a in 0..2 {
                grad[a] += (p - result) * x[a];
                for b in 0..2 {
                    hess[a][b] += w * x[a] * x[b];
                }
            }
        }
        let det = hess[0][0] * hess[1][1] - hess[0][1] * hess[1][0];
        let step = [
            (hess[1][1] * grad[0] - hess[0][1] * grad[1]) / det,
            (hess[0][0] * grad[1] - hess[1][0] * grad[0]) / det,
        ];
        k[0] -= step[0];
        k[1] -= step[1];
        if step[0].abs() + step[1].abs() < 1e-12 {
            break;
        }
    }
    Link { k0: k[0], k1: k[1] }
}

/// The mean cross-entropy of `(value, phase, result)` rows under `link`.
pub fn mean_loss(link: Link, rows: &[(f64, f64, f64)]) -> f64 {
    rows.iter()
        .map(|&(value, phase, result)| cross_entropy(link, value, phase, result))
        .sum::<f64>()
        / rows.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_fit_recovers_the_slopes_that_drew_the_results() {
        // Results drawn from a known link over values and phases spread
        // evenly; a fixed generator keeps the test exact.
        let truth = Link { k0: 1.3, k1: 1.2 };
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut uniform = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let rows: Vec<(f64, f64, f64)> = (0..200_000)
            .map(|_| {
                let value = (uniform() - 0.5) * 1200.0;
                let phase = (uniform() * 129.0).floor();
                let p = sigmoid(truth.slope(phase) * value * UNITS / 400.0);
                (value, phase, f64::from(u8::from(uniform() < p)))
            })
            .collect();
        let fitted = fit_link(&rows);
        assert!((fitted.k0 - truth.k0).abs() < 0.05, "{fitted:?}");
        assert!((fitted.k1 - truth.k1).abs() < 0.08, "{fitted:?}");
    }

    #[test]
    fn cholesky_solves_a_symmetric_system() {
        let a = [4.0, 2.0, 0.6, 2.0, 5.0, 1.0, 0.6, 1.0, 3.0];
        let x = [1.0, -2.0, 0.5];
        let b: Vec<f64> = (0..3)
            .map(|i| (0..3).map(|j| a[i * 3 + j] * x[j]).sum())
            .collect();
        let solved = solve(&a, &b).expect("positive definite");
        for (s, e) in solved.iter().zip(x) {
            assert!((s - e).abs() < 1e-12, "{solved:?}");
        }
        assert!(solve(&[1.0, 2.0, 2.0, 1.0], &[1.0, 1.0]).is_none());
    }

    #[test]
    fn the_initiative_never_carries_a_half_past_zero() {
        // A negative cap larger than the half sets it to zero, and the half
        // no longer moves the value.
        let (value, [dmg, _]) = value_from_halves(30.0, 0.0, -50.0, 0.0, 128.0, [64.0, 64.0]);
        assert_eq!((value, dmg), (0.0, 0.0));
        let (value, [dmg, _]) = value_from_halves(-80.0, 0.0, -50.0, 0.0, 128.0, [64.0, 64.0]);
        assert_eq!((value, dmg), (-30.0, 1.0));
        // The endgame half reads the scale factor of the side ahead.
        let (white, _) = value_from_halves(0.0, 100.0, 0.0, 0.0, 0.0, [32.0, 64.0]);
        let (black, _) = value_from_halves(0.0, -100.0, 0.0, 0.0, 0.0, [32.0, 64.0]);
        assert_eq!((white, black), (50.0, -100.0));
    }
}
