//! The static screen of the relational families (RAR-E85): does a table the
//! evaluation does not have predict held-out results better than its control,
//! the existing weights that hold part of what it says?
//!
//! Each family's cells are weights of zero past the evaluation's own
//! (`trace::family`), traced where the engine would add them, so the model is
//! the tuner's: the lazy exit decided at the fitted weights, the queenless
//! mobility feeding the danger index. Two arms are fitted on the train rows,
//! out of fold (five folds by start): the control freed alone, and the
//! control with the family. Both carry a free constant for White and the
//! control's prior at the grid's weakest; the family's cells are pulled
//! toward zero at the strength the out-of-fold loss chooses. The net is the
//! first arm's loss less the second's, in percent of the first; its bound
//! subtracts z standard deviations of a bootstrap over starts.

use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;

use rarog::eval::classical::ClassicalParams;
use rarog::eval::classical::trace::family::{self, Family};

use crate::fit::{Group, newton};
use crate::manifest::{Arm, Manifest, flat_names};
use crate::model::{Link, Map, Model, fit_link};
use crate::rows::{RawRow, TraceSet, par_chunks, trace_rows};

/// The family's prior strengths, the control's being the weakest.
pub const GRID: [f64; 5] = [1e-11, 1e-10, 1e-9, 1e-8, 1e-7];
pub const FOLDS: u64 = 5;
pub const DRAWS: usize = 2000;
pub const BOOTSTRAP_SEED: u64 = 9485;
/// A cell seen in fewer train rows or starts stays at zero.
pub const MIN_ROWS: usize = 2000;
pub const MIN_STARTS: usize = 1000;

/// Each family's control: the existing fields freed with it.
pub fn control(f: Family) -> &'static [&'static str] {
    match f.name {
        "A" => &[
            "pawn_connected",
            "pawn_isolated",
            "pawn_backward",
            "pawn_doubled",
            "psq_pawn_mg",
            "psq_pawn_eg",
        ],
        "B" => &[
            "pawn_weak_lever",
            "pawn_weak_unopposed",
            "pawn_backward",
            "passed_rank_mg",
            "passed_rank_eg",
            "psq_pawn_mg",
            "psq_pawn_eg",
        ],
        "E" => &[
            "mobility_knight_mg",
            "mobility_knight_eg",
            "mobility_bishop_mg",
            "mobility_bishop_eg",
            "mobility_rook_mg",
            "mobility_rook_eg",
            "mobility_queen_mg",
            "mobility_queen_eg",
        ],
        "F" => &[
            "threat_by_minor_mg",
            "threat_by_minor_eg",
            "threat_by_rook_mg",
            "threat_by_rook_eg",
            "hanging",
            "restricted_piece",
            "threat_by_king",
        ],
        "G" => &[
            "flank_attacks",
            "pawnless_flank",
            "king_attack_weight",
            "safe_check",
            "danger_weak_ring",
            "danger_unsafe_checks",
            "danger_blockers",
            "danger_king_attacks",
            "danger_flank_attack_mul",
            "danger_no_queen",
            "danger_knight_defender",
            "danger_flank_defense",
            "danger_constant",
        ],
        "I" => &[
            "passed_rank_mg",
            "passed_rank_eg",
            "passed_free",
            "passed_defended",
            "passed_file",
        ],
        other => panic!("no family {other}"),
    }
}

/// The free slots of `fields`: those the joint arm's manifest holds free.
pub fn control_slots(fields: &[&str]) -> Vec<usize> {
    let manifest = Manifest::new(Arm::Joint, &BTreeSet::new());
    flat_names()
        .into_iter()
        .enumerate()
        .filter(|&(flat, (name, _))| {
            fields.contains(&name) && manifest.status[flat] == crate::manifest::Status::Free
        })
        .map(|(flat, _)| flat)
        .collect()
}

/// A row's fold: its start's hash.
pub fn fold(cluster: u64) -> u64 {
    let mut x = cluster ^ 0x9E37_79B9_7F4A_7C15;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (x ^ (x >> 31)) % FOLDS
}

/// The rows and link a read works on: the surface's, traced with the
/// candidate coordinates.
pub struct Ground<'a> {
    pub train: &'a [RawRow],
    pub validation: &'a [RawRow],
    pub surface: ClassicalParams,
    pub with_endgame: bool,
    pub link: Link,
}

impl<'a> Ground<'a> {
    /// The link fitted once at the surface on the validation rows.
    pub fn new(
        train: &'a [RawRow],
        validation: &'a [RawRow],
        surface: ClassicalParams,
        with_endgame: bool,
    ) -> Self {
        let set = trace_rows(validation, &surface, &[], false);
        let model = Model {
            set: &set,
            map: Map::of(&surface),
            with_endgame,
            labels: None,
            mask: None,
            constant: None,
        };
        let link = fit_link(&model.values(&[]));
        Self {
            train,
            validation,
            surface,
            with_endgame,
            link,
        }
    }
}

/// One arm's out-of-fold losses on the train rows (counted rows only, `None`
/// elsewhere) and its losses on the validation rows after a fit on every
/// train row.
pub struct Arm2 {
    pub oof: Vec<Option<f64>>,
    pub valid: Vec<Option<f64>>,
    pub converged: bool,
    /// The fit on every train row, the constant for White last.
    pub delta: Vec<f64>,
}

/// What a read found.
pub struct Reading {
    pub family: String,
    pub cells_free: usize,
    pub cells_held: usize,
    pub lambda: f64,
    pub edge: bool,
    pub net: f64,
    pub sd: f64,
    pub valid_net: f64,
    /// The out-of-fold losses summed: the control's arm, the family's.
    pub control_total: f64,
    pub family_total: f64,
    pub converged: bool,
    /// The family arm fitted on every train row at the chosen prior: each
    /// freed coordinate's slot and its move from the surface, the constant
    /// for White left out.
    pub fitted: Vec<(usize, f64)>,
}

/// The traced sets of a read: the coordinates freed, the train and
/// validation rows, and for each train row its fold and its start.
pub struct Traced {
    pub free: Vec<usize>,
    pub train: TraceSet,
    pub valid: TraceSet,
}

/// Traces both sets with `free` (control slots and family slots).
pub fn trace(ground: &Ground, free: &[usize]) -> Traced {
    Traced {
        free: free.to_vec(),
        train: trace_rows(ground.train, &ground.surface, free, true),
        valid: trace_rows(ground.validation, &ground.surface, free, true),
    }
}

/// Of `cells` (family slots), those seen on enough train rows and starts.
pub fn enough(traced: &Traced, ground: &Ground, cells: &[usize]) -> Vec<usize> {
    let position: HashMap<usize, usize> = traced
        .free
        .iter()
        .enumerate()
        .map(|(i, &f)| (f, i))
        .collect();
    let set = &traced.train;
    let mut rows = vec![0usize; traced.free.len()];
    let mut starts: Vec<BTreeSet<u64>> = vec![BTreeSet::new(); traced.free.len()];
    for i in 0..set.len() {
        let mut seen = BTreeSet::new();
        for j in set.offsets[i]..set.offsets[i + 1] {
            if set.coef[j] != 0.0 {
                seen.insert(usize::from(set.slot[j]));
            }
        }
        for s in seen {
            rows[s] += 1;
            starts[s].insert(ground.train[set.source[i]].cluster);
        }
    }
    cells
        .iter()
        .copied()
        .filter(|f| {
            let s = position[f];
            rows[s] >= MIN_ROWS && starts[s].len() >= MIN_STARTS
        })
        .collect()
}

/// The zero-sum groups among `free`: the manifest's tables, and for family E
/// each piece's cells in each half, weighted by their train rows.
fn groups(traced: &Traced, weighted_e: bool) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for &(name, _) in crate::manifest::ZERO_SUM {
        let first = ClassicalParams::offset(name);
        let len = ClassicalParams::NAMES
            .iter()
            .find(|(f, _)| *f == name)
            .map_or(0, |&(_, l)| l);
        let group: Group = traced
            .free
            .iter()
            .enumerate()
            .filter(|&(_, &f)| (first..first + len).contains(&f))
            .map(|(i, _)| (i, 1.0))
            .collect();
        if group.len() > 1 {
            groups.push(group);
        }
    }
    if weighted_e {
        let set = &traced.train;
        let mut rows = vec![0f64; traced.free.len()];
        for i in 0..set.len() {
            for j in set.offsets[i]..set.offsets[i + 1] {
                if set.coef[j] != 0.0 {
                    rows[usize::from(set.slot[j])] += 1.0;
                }
            }
        }
        for (kind, &first) in family::MOBILITY.iter().enumerate() {
            let len = [9, 14, 15][kind];
            for eg in [false, true] {
                let group: Group = traced
                    .free
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &f)| {
                        family::of_slot(f).and_then(|(fam, cell, half)| {
                            (fam == family::E && half == eg && (first..first + len).contains(&cell))
                                .then(|| (i, rows[i]))
                        })
                    })
                    .collect();
                if group.len() > 1 {
                    groups.push(group);
                }
            }
        }
    }
    groups
}

/// Fits on the rows `mask` keeps, with a prior a coordinate; the delta, the
/// constant for White last.
fn fit_on(
    set: &TraceSet,
    ground: &Ground,
    mask: &[bool],
    priors: &[f64],
    groups: &[Group],
) -> (Vec<f64>, bool) {
    let n = priors.len();
    let model = Model {
        set,
        map: Map::of(&ground.surface),
        with_endgame: ground.with_endgame,
        labels: None,
        mask: Some(mask),
        constant: Some(n - 1),
    };
    let (delta, converged, _) = newton(
        &model,
        None,
        ground.link,
        n,
        groups,
        priors,
        &mut String::new(),
    );
    (delta, converged)
}

fn losses(
    set: &TraceSet,
    ground: &Ground,
    delta: &[f64],
    keep: impl Fn(usize) -> bool + Sync,
) -> Vec<Option<f64>> {
    let model = Model {
        set,
        map: Map::of(&ground.surface),
        with_endgame: ground.with_endgame,
        labels: None,
        mask: None,
        constant: Some(delta.len() - 1),
    };
    let rows: Vec<usize> = (0..set.len()).collect();
    par_chunks(&rows, |part| {
        part.iter()
            .map(|&i| (model.counts(i) && keep(i)).then(|| model.row_loss(ground.link, i, delta)))
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect()
}

/// One arm: `priors` by coordinate of `traced.free`, the constant for White
/// appended free.
pub fn arm(traced: &Traced, ground: &Ground, priors: &[f64], groups: &[Group]) -> Arm2 {
    let mut priors = priors.to_vec();
    priors.push(0.0);
    let set = &traced.train;
    let folds: Vec<u64> = (0..set.len())
        .map(|i| fold(ground.train[set.source[i]].cluster))
        .collect();
    let mut oof = vec![None; set.len()];
    let mut converged = true;
    for k in 0..FOLDS {
        let mask: Vec<bool> = folds.iter().map(|&f| f != k).collect();
        let (delta, ok) = fit_on(set, ground, &mask, &priors, groups);
        converged &= ok;
        for (i, loss) in losses(set, ground, &delta, |i| folds[i] == k)
            .into_iter()
            .enumerate()
        {
            if loss.is_some() {
                oof[i] = loss;
            }
        }
    }
    let all = vec![true; set.len()];
    let (delta, ok) = fit_on(set, ground, &all, &priors, groups);
    converged &= ok;
    let valid = losses(&traced.valid, ground, &delta, |_| true);
    Arm2 {
        oof,
        valid,
        converged,
        delta,
    }
}

fn total(losses: &[Option<f64>]) -> f64 {
    losses.iter().flatten().sum()
}

/// The net in percent of the control's loss, and its standard deviation over
/// `DRAWS` resamples of the starts.
pub fn net_and_sd(control: &[Option<f64>], with: &[Option<f64>], clusters: &[u64]) -> (f64, f64) {
    let mut by_start: HashMap<u64, (f64, f64)> = HashMap::new();
    for ((c, w), &cluster) in control.iter().zip(with).zip(clusters) {
        if let (Some(c), Some(w)) = (c, w) {
            let cell = by_start.entry(cluster).or_insert((0.0, 0.0));
            cell.0 += c;
            cell.1 += w;
        }
    }
    let cells: Vec<(f64, f64)> = by_start.into_values().collect();
    let (c, w) = cells
        .iter()
        .fold((0.0, 0.0), |(a, b), &(x, y)| (a + x, b + y));
    let net = 100.0 * (c - w) / c;
    let mut state = BOOTSTRAP_SEED.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let (mut c, mut w) = (0.0, 0.0);
            for _ in 0..cells.len() {
                let (x, y) = cells[(next() % cells.len() as u64) as usize];
                c += x;
                w += y;
            }
            100.0 * (c - w) / c
        })
        .collect();
    let mean = draws.iter().sum::<f64>() / DRAWS as f64;
    let sd = (draws.iter().map(|d| (d - mean).powi(2)).sum::<f64>() / (DRAWS - 1) as f64).sqrt();
    (net, sd)
}

/// A family read over its control: the two arms, the family's prior chosen
/// by the out-of-fold loss, the net, its spread and the validation net. Each
/// arm is traced with the coordinates it frees and no others: the control,
/// then the control and the cells seen often enough.
pub fn read(
    ground: &Ground,
    name: &str,
    control_fields: &[usize],
    cells: &[usize],
    weighted_e: bool,
    log: &mut String,
) -> Reading {
    read_with(ground, name, control_fields, cells, weighted_e, None, log)
}

/// A change made to the family arm's traced rows before it is fitted.
pub type Transform<'t> = &'t (dyn Fn(&mut Traced) + Sync);

/// [`read`], the family arm's rows changed by `transform` first.
pub fn read_with(
    ground: &Ground,
    name: &str,
    control_fields: &[usize],
    cells: &[usize],
    weighted_e: bool,
    transform: Option<Transform>,
    log: &mut String,
) -> Reading {
    let everything: Vec<usize> = control_fields.iter().chain(cells).copied().collect();
    let kept = enough(&trace(ground, &everything), ground, cells);
    let traced_control = trace(ground, control_fields);
    let control = arm(
        &traced_control,
        ground,
        &vec![GRID[0]; control_fields.len()],
        &groups(&traced_control, false),
    );
    let free: Vec<usize> = control_fields.iter().chain(&kept).copied().collect();
    let mut traced = trace(ground, &free);
    if let Some(transform) = transform {
        transform(&mut traced);
    }
    let groups = groups(&traced, weighted_e);
    let mut best: Option<(f64, Arm2)> = None;
    for &lambda in &GRID {
        let priors: Vec<f64> = traced
            .free
            .iter()
            .map(|f| {
                if control_fields.contains(f) {
                    GRID[0]
                } else {
                    lambda
                }
            })
            .collect();
        let with = arm(&traced, ground, &priors, &groups);
        let loss = total(&with.oof);
        let _ = writeln!(
            log,
            "  {name}: family prior {lambda:e}: out-of-fold loss {loss:.4}"
        );
        println!("  {name}: family prior {lambda:e}: out-of-fold loss {loss:.4}");
        if best.as_ref().is_none_or(|(_, b)| loss < total(&b.oof)) {
            best = Some((lambda, with));
        }
    }
    let (lambda, with) = best.expect("a grid of one or more");
    // Both sets hold the same rows in the same order: the rows not in check.
    assert_eq!(traced.train.source, traced_control.train.source);
    let clusters: Vec<u64> = (0..traced.train.len())
        .map(|i| ground.train[traced.train.source[i]].cluster)
        .collect();
    let (net, sd) = net_and_sd(&control.oof, &with.oof, &clusters);
    let (vc, vw) = (total(&control.valid), total(&with.valid));
    Reading {
        family: name.to_string(),
        cells_free: kept.len(),
        cells_held: cells.len() - kept.len(),
        lambda,
        edge: lambda == GRID[0] || lambda == GRID[GRID.len() - 1],
        net,
        sd,
        valid_net: 100.0 * (vc - vw) / vc,
        control_total: total(&control.oof),
        family_total: total(&with.oof),
        converged: control.converged && with.converged,
        fitted: fitted(&traced, &with.delta),
    }
}

/// Each coordinate of `traced` with its value in `delta`.
fn fitted(traced: &Traced, delta: &[f64]) -> Vec<(usize, f64)> {
    traced
        .free
        .iter()
        .copied()
        .zip(delta.iter().copied())
        .collect()
}

/// The families fitted together over the union of their controls (rule 3 of
/// RAR-E85): every cell at its own family's prior, the least count, folds,
/// constant and control prior of a single read; the joint net and its
/// spread, and the cluster fitted on every train row. With `held`, no
/// control: every present weight stays at the surface and only the cells
/// and the constant for White move.
pub fn read_cluster(
    ground: &Ground,
    families: &[(Family, f64)],
    held: bool,
    log: &mut String,
) -> Reading {
    let mut control_fields: Vec<usize> = Vec::new();
    let mut cells: Vec<usize> = Vec::new();
    for &(f, _) in families {
        if !held {
            for slot in control_slots(control(f)) {
                if !control_fields.contains(&slot) {
                    control_fields.push(slot);
                }
            }
        }
        cells.extend(family_slots(f));
    }
    let everything: Vec<usize> = control_fields.iter().chain(&cells).copied().collect();
    let kept = enough(&trace(ground, &everything), ground, &cells);
    let traced_control = trace(ground, &control_fields);
    let control = arm(
        &traced_control,
        ground,
        &vec![GRID[0]; control_fields.len()],
        &groups(&traced_control, false),
    );
    let free: Vec<usize> = control_fields.iter().chain(&kept).copied().collect();
    let traced = trace(ground, &free);
    let with_e = families.iter().any(|&(f, _)| f == family::E);
    let groups = groups(&traced, with_e);
    let priors: Vec<f64> = traced
        .free
        .iter()
        .map(|&slot| match family::of_slot(slot) {
            Some((f, _, _)) => {
                families
                    .iter()
                    .find(|&&(g, _)| g == f)
                    .expect("a family of the cluster")
                    .1
            }
            None => GRID[0],
        })
        .collect();
    let with = arm(&traced, ground, &priors, &groups);
    assert_eq!(traced.train.source, traced_control.train.source);
    let clusters: Vec<u64> = (0..traced.train.len())
        .map(|i| ground.train[traced.train.source[i]].cluster)
        .collect();
    let (net, sd) = net_and_sd(&control.oof, &with.oof, &clusters);
    let (vc, vw) = (total(&control.valid), total(&with.valid));
    let names: Vec<&str> = families.iter().map(|(f, _)| f.name).collect();
    let _ = writeln!(
        log,
        "  cluster {}: {} control slots, {} cell slots free",
        names.join("+"),
        control_fields.len(),
        kept.len()
    );
    Reading {
        family: format!("cluster {}", names.join("+")),
        cells_free: kept.len(),
        cells_held: cells.len() - kept.len(),
        lambda: f64::NAN,
        edge: false,
        net,
        sd,
        valid_net: 100.0 * (vc - vw) / vc,
        control_total: total(&control.oof),
        family_total: total(&with.oof),
        converged: control.converged && with.converged,
        fitted: fitted(&traced, &with.delta),
    }
}

/// Each family's prior chosen again with no control, every present weight
/// held at the surface: its read alone over the grid.
pub fn priors_alone(ground: &Ground, families: &[Family], log: &mut String) -> Vec<(Family, f64)> {
    families
        .iter()
        .map(|&f| {
            let reading = read(ground, f.name, &[], &family_slots(f), f == family::E, log);
            let _ = writeln!(log, "{}", reading.line(2.64));
            println!("{}", reading.line(2.64));
            (f, reading.lambda)
        })
        .collect()
}

/// A family's fitted cells as a table: `family cell half value rows`, the
/// value its move from zero.
pub fn table_text(fitted: &[(usize, f64)]) -> String {
    let mut out = String::from("family\tcell\thalf\tvalue\n");
    for &(slot, value) in fitted {
        if let Some((f, cell, eg)) = family::of_slot(slot) {
            let _ = writeln!(
                out,
                "{}\t{cell}\t{}\t{value:.4}",
                f.name,
                if eg { "eg" } else { "mg" }
            );
        }
    }
    out
}

/// The cells of a table file, by slot.
pub fn load_table(path: &str) -> Result<Vec<(usize, f64)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut cells = Vec::new();
    for line in text.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.split('\t').collect();
        let [name, cell, half, value] = parts[..] else {
            return Err(format!("{path}: expected four fields: {line}"));
        };
        let f = family::ALL
            .into_iter()
            .find(|f| f.name == name)
            .ok_or_else(|| format!("{path}: no family {name}"))?;
        let cell: usize = cell
            .parse()
            .map_err(|_| format!("{path}: bad cell: {line}"))?;
        if cell >= f.cells {
            return Err(format!(
                "{path}: cell {cell} past family {name}'s {}",
                f.cells
            ));
        }
        let eg = match half {
            "mg" => 0,
            "eg" => 1,
            _ => return Err(format!("{path}: bad half: {line}")),
        };
        let value: f64 = value
            .parse()
            .map_err(|_| format!("{path}: bad value: {line}"))?;
        cells.push((family::slot(f, cell) + eg, value));
    }
    Ok(cells)
}

/// The control's fitted moves applied to `surface`, rounded: the integer
/// vector the cluster's weights are. The cells stay the surface's: they go
/// to the cell table.
pub fn moved_surface(surface: &ClassicalParams, fitted: &[(usize, f64)]) -> ClassicalParams {
    let mut params = surface.clone();
    let names = flat_names();
    for &(slot, value) in fitted {
        if slot < ClassicalParams::FLAT_SIZE && family::of_slot(slot).is_none() {
            let (name, index) = names[slot];
            params.set(
                name,
                index,
                (f64::from(params.get(name, index)) + value).round() as i32,
            );
        }
    }
    params
}

/// The played value of every row of `rows` at `params` with the cells of
/// `cells` at their values, White's, in search units: the tuner's model at
/// those cells over the trace at `params`, which is the evaluator's own
/// value when every cell is zero. `None` for a row in check.
pub fn values_with_cells(
    rows: &[RawRow],
    params: &ClassicalParams,
    cells: &[(usize, f64)],
) -> Vec<Option<f64>> {
    let free: Vec<usize> = cells.iter().map(|&(slot, _)| slot).collect();
    let delta: Vec<f64> = cells.iter().map(|&(_, value)| value).collect();
    let set = trace_rows(rows, params, &free, true);
    let model = Model {
        set: &set,
        map: Map::of(params),
        with_endgame: true,
        labels: None,
        mask: None,
        constant: None,
    };
    let mut out = vec![None; rows.len()];
    for i in 0..set.len() {
        out[set.source[i]] = Some(model.value(i, &delta).0 * crate::model::UNITS);
    }
    out
}

/// Every slot of a family's cells, both halves.
pub fn family_slots(f: Family) -> Vec<usize> {
    (0..f.cells)
        .flat_map(|cell| [family::slot(f, cell), family::slot(f, cell) + 1])
        .collect()
}

impl Reading {
    pub fn line(&self, z: f64) -> String {
        format!(
            "{}: net {:+.4}% sd {:.4} bound {:+.4} (z {z}); validation net {:+.4}%; family prior {:e}{}; {} cell slots free, {} held by the least count{}",
            self.family,
            self.net,
            self.sd,
            self.net - z * self.sd,
            self.valid_net,
            self.lambda,
            if self.edge {
                " (at the grid's edge)"
            } else {
                ""
            },
            self.cells_free,
            self.cells_held,
            if self.converged {
                ""
            } else {
                "; a fit did not converge"
            }
        )
    }
}

// --- The method gates --------------------------------------------------------

/// A term as the traced set stores it: slot (index into `free`), target,
/// coefficient.
type Stored = (u16, u8, f32);

/// `set` with each row's terms replaced by `terms(i)`: those the lazy exit's
/// test reads, then the rest.
fn rebuild(set: &TraceSet, terms: impl Fn(usize) -> (Vec<Stored>, Vec<Stored>)) -> TraceSet {
    let mut out = TraceSet {
        result: set.result.clone(),
        path: set.path.clone(),
        phase: set.phase.clone(),
        played: set.played.clone(),
        value: set.value.clone(),
        halves: set.halves.clone(),
        lazy: set.lazy.clone(),
        complexity: set.complexity.clone(),
        scale: set.scale.clone(),
        danger: set.danger.clone(),
        in_check: set.in_check,
        source: set.source.clone(),
        offsets: vec![0],
        ..TraceSet::default()
    };
    for i in 0..set.len() {
        let (before, after) = terms(i);
        for (slot, target, coef) in before {
            out.slot.push(slot);
            out.target.push(target);
            out.coef.push(coef);
        }
        out.mark.push(out.slot.len());
        for (slot, target, coef) in after {
            out.slot.push(slot);
            out.target.push(target);
            out.coef.push(coef);
        }
        out.offsets.push(out.slot.len());
    }
    out
}

/// Row `i`'s terms, before and after the lazy exit's test.
fn row_terms(set: &TraceSet, i: usize) -> (Vec<Stored>, Vec<Stored>) {
    let take = |range: std::ops::Range<usize>| -> Vec<Stored> {
        range
            .map(|j| (set.slot[j], set.target[j], set.coef[j]))
            .collect()
    };
    (
        take(set.offsets[i]..set.mark[i]),
        take(set.mark[i]..set.offsets[i + 1]),
    )
}

/// A seeded permutation of `0..n`.
fn permutation(n: usize, seed: u64) -> Vec<usize> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut order: Vec<usize> = (0..n).collect();
    for i in (1..n).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        order.swap(i, (state % (i as u64 + 1)) as usize);
    }
    order
}

/// The family terms of `set` (those on a slot `is_family` names) moved from
/// row `perm[i]` to row `i`, ahead of the lazy exit's test as A's and B's are.
fn permute_family(set: &TraceSet, is_family: &(dyn Fn(u16) -> bool + Sync), seed: u64) -> TraceSet {
    let perm = permutation(set.len(), seed);
    rebuild(set, |i| {
        let (before, after) = row_terms(set, i);
        let (donor, _) = row_terms(set, perm[i]);
        let mut first: Vec<Stored> = donor.into_iter().filter(|t| is_family(t.0)).collect();
        first.extend(before.into_iter().filter(|t| !is_family(t.0)));
        (
            first,
            after.into_iter().filter(|t| !is_family(t.0)).collect(),
        )
    })
}

/// The terms of `source` copied onto `carrier` (both indices into `free`),
/// each where its source stands; every other family term dropped.
fn duplicate(
    set: &TraceSet,
    is_family: &(dyn Fn(u16) -> bool + Sync),
    copies: &[(u16, u16)],
) -> TraceSet {
    rebuild(set, |i| {
        let (before, after) = row_terms(set, i);
        let copy = |terms: Vec<Stored>| -> Vec<Stored> {
            let mut out: Vec<Stored> = terms.iter().copied().filter(|t| !is_family(t.0)).collect();
            for t in &terms {
                if let Some(&(_, carrier)) = copies.iter().find(|(s, _)| *s == t.0) {
                    out.push((carrier, t.1, t.2));
                }
            }
            out
        };
        (copy(before), copy(after))
    })
}

/// The outcome of one gate.
pub struct Gate {
    pub name: String,
    pub passed: bool,
    pub lines: Vec<String>,
}

/// Whether each coordinate of `traced` is a cell of `f` (any family when
/// `None`), by its index.
fn cells_of(traced: &Traced, f: Option<Family>) -> Vec<bool> {
    traced
        .free
        .iter()
        .map(|&flat| family::of_slot(flat).is_some_and(|(g, _, _)| f.is_none_or(|f| f == g)))
        .collect()
}

/// Gate 1: with a control fitted on every train row and rounded, each
/// validation row's model value against the real evaluator's. On a row both
/// take the same path, the model must lie within the row's counted
/// truncations of the evaluator: the model moves the surface's value by an
/// untruncated amount, so the two differ by the surface's truncation error
/// less the moved vector's, each within the bound `--verify` carries for its
/// own trace. At most 1% of rows may take another path. The mean difference
/// is printed and decides nothing.
pub fn gate_model(ground: &Ground, fields: &[usize]) -> Gate {
    let traced = trace(ground, fields);
    let control = arm(
        &traced,
        ground,
        &vec![GRID[0]; fields.len()],
        &groups(&traced, false),
    );
    let n = fields.len();
    let mut params = ground.surface.clone();
    let names = flat_names();
    let mut rounded = vec![0.0; n];
    for (j, &flat) in fields.iter().enumerate() {
        let (name, index) = names[flat];
        let seed = params.get(name, index);
        let moved = (f64::from(seed) + control.delta[j]).round() as i32;
        params.set(name, index, moved);
        rounded[j] = f64::from(moved - seed);
    }
    let model = Model {
        set: &traced.valid,
        map: Map::of(&ground.surface),
        with_endgame: true,
        labels: None,
        mask: None,
        constant: None,
    };
    let flat_of = |p: &ClassicalParams| -> Vec<f64> {
        crate::manifest::flat_values(p)
            .into_iter()
            .map(f64::from)
            .collect()
    };
    let (flat_surface, flat_moved) = (flat_of(&ground.surface), flat_of(&params));
    let rows: Vec<usize> = (0..traced.valid.len()).collect();
    let parts = par_chunks(&rows, |part| {
        use rarog::eval::classical::ClassicalEvaluator;
        let mut at_surface = ClassicalEvaluator::with_params(ground.surface.clone());
        let mut at_moved = ClassicalEvaluator::with_params(params.clone());
        let mut seen = vec![false; ClassicalParams::FLAT_SIZE];
        let mut tally = Tally::default();
        for &i in part {
            let row = &ground.validation[traced.valid.source[i]];
            let board = rarog::board::Board::from_fen(&row.fen).expect("a position");
            let moved = at_moved.trace(&board);
            let real = f64::from(crate::rows::white_value(&moved));
            let (modelled, _, _, path) = model.value(i, &rounded);
            tally.rows += 1;
            if path != crate::rows::Path::from(moved.path.expect("a finished trace")) {
                tally.paths += 1;
                continue;
            }
            let surface = at_surface.trace(&board);
            let bound =
                crate::rows::value_bound(&surface, &ground.surface, &flat_surface, &mut seen)
                    + crate::rows::value_bound(&moved, &params, &flat_moved, &mut seen);
            let diff = (modelled - real).abs();
            tally.sum += diff;
            tally.largest = tally.largest.max(diff);
            tally.bound = tally.bound.max(bound);
            if diff > bound + 1e-9 {
                tally.outside += 1;
                if tally.examples.len() < 5 {
                    tally.examples.push(format!(
                        "{} model {modelled:.2} evaluator {real} bound {bound:.2}",
                        row.fen
                    ));
                }
            }
        }
        tally
    });
    let mut tally = Tally::default();
    for part in parts {
        tally.rows += part.rows;
        tally.paths += part.paths;
        tally.outside += part.outside;
        tally.sum += part.sum;
        tally.largest = tally.largest.max(part.largest);
        tally.bound = tally.bound.max(part.bound);
        tally.examples.extend(part.examples);
    }
    let compared = tally.rows - tally.paths;
    let share = 100.0 * tally.paths as f64 / tally.rows as f64;
    let moved = rounded.iter().filter(|&&d| d != 0.0).count();
    let mut lines = vec![format!(
        "{moved} of {n} control slots moved; {} validation rows: {} ({share:.3}%, line 1%) on another path; of the other {compared}, {} outside their bound (largest bound {:.1}); mean |model - evaluator| {:.3}, largest {:.1}, deciding nothing",
        tally.rows,
        tally.paths,
        tally.outside,
        tally.bound,
        tally.sum / compared as f64,
        tally.largest
    )];
    lines.extend(tally.examples.iter().take(5).cloned());
    Gate {
        name: "1, the model within each row's truncations".into(),
        passed: tally.outside == 0 && share <= 1.0,
        lines,
    }
}

/// Gate 1's counts over a part of the rows.
#[derive(Default)]
struct Tally {
    rows: usize,
    paths: usize,
    outside: usize,
    sum: f64,
    largest: f64,
    bound: f64,
    examples: Vec<String>,
}

/// Gate 2: a term zeroed in the surface and offered as a family over the
/// constant alone, recovered at 90% or more of what zeroing it cost.
pub fn gate_recovery(ground: &Ground, field: &str) -> Gate {
    let slots = control_slots(&[field]);
    let mut surface = ground.surface.clone();
    for &flat in &slots {
        let (name, index) = flat_names()[flat];
        surface.set(name, index, 0);
    }
    let zeroed = Ground {
        train: ground.train,
        validation: ground.validation,
        surface,
        with_endgame: ground.with_endgame,
        link: ground.link,
    };
    let reading = read(&zeroed, field, &[], &slots, false, &mut String::new());
    let traced = trace(ground, &[]);
    let intact = total(&arm(&traced, ground, &[], &[]).oof);
    let cost = reading.control_total - intact;
    let recovered = (reading.control_total - reading.family_total) / cost;
    Gate {
        name: format!("2, {field} recovered"),
        passed: recovered >= 0.9,
        lines: vec![format!(
            "zeroing cost {cost:.2} of out-of-fold loss; the family recovers {:.2} ({:.1}%, line 90%), prior {:e}",
            reading.control_total - reading.family_total,
            100.0 * recovered,
            reading.lambda
        )],
    }
}

/// Gate 3: family A with its counts moved to other rows reads nothing:
/// alone and over its control, a net under 0.002% in size, its bound not
/// above zero.
pub fn gate_permuted(ground: &Ground) -> Gate {
    let cells = family_slots(family::A);
    let mut lines = Vec::new();
    let mut passed = true;
    for (label, control) in [
        ("alone", Vec::new()),
        ("over its control", control_slots(control(family::A))),
    ] {
        let transform = |traced: &mut Traced| {
            let cells = cells_of(traced, Some(family::A));
            let is_a = |slot: u16| cells[usize::from(slot)];
            let train = permute_family(&traced.train, &is_a, 31);
            let valid = permute_family(&traced.valid, &is_a, 37);
            traced.train = train;
            traced.valid = valid;
        };
        let reading = read_with(
            ground,
            "A permuted",
            &control,
            &cells,
            false,
            Some(&transform),
            &mut String::new(),
        );
        let bound = reading.net - 2.64 * reading.sd;
        let ok = reading.net.abs() < 0.002 && bound <= 0.0;
        passed &= ok;
        lines.push(format!("{label}: {}", reading.line(2.64)));
    }
    Gate {
        name: "3, family A permuted".into(),
        passed,
        lines,
    }
}

/// Gate 4: a control term offered again as a family reads a net under
/// 0.001% in size.
pub fn gate_duplicate(ground: &Ground) -> Gate {
    let control = control_slots(control(family::A));
    let source = control_slots(&["pawn_isolated"]);
    let carriers = [family::slot(family::G, 0), family::slot(family::G, 0) + 1];
    let transform = |traced: &mut Traced| {
        let index = |flat: usize| {
            u16::try_from(traced.free.iter().position(|&f| f == flat).expect("freed"))
                .expect("a slot")
        };
        let copies: Vec<(u16, u16)> = source
            .iter()
            .zip(carriers)
            .map(|(&s, c)| (index(s), index(c)))
            .collect();
        let cells = cells_of(traced, None);
        let is_family = |slot: u16| cells[usize::from(slot)];
        let train = duplicate(&traced.train, &is_family, &copies);
        let valid = duplicate(&traced.valid, &is_family, &copies);
        traced.train = train;
        traced.valid = valid;
    };
    let reading = read_with(
        ground,
        "pawn_isolated again",
        &control,
        &carriers,
        false,
        Some(&transform),
        &mut String::new(),
    );
    Gate {
        name: "4, a control term duplicated".into(),
        passed: reading.net.abs() < 0.001,
        lines: vec![reading.line(2.64)],
    }
}

/// Gate 5: where the engine counts the same thing, the families' counts are
/// its: E's against the mobility entries with both queens off, G's attacked
/// and twice-attacked squares against the flank attacks, its defended ones
/// against the flank defence.
pub fn gate_counts(ground: &Ground) -> Gate {
    use rarog::eval::classical::trace::{CONSTANT, Target};
    let mobility = [
        "mobility_knight_mg",
        "mobility_bishop_mg",
        "mobility_rook_mg",
    ]
    .map(ClassicalParams::offset);
    let flank_attacks = ClassicalParams::offset("flank_attacks");
    let flank_defense = ClassicalParams::offset("danger_flank_defense");
    let parts = par_chunks(ground.train, |part| {
        let mut evaluator =
            rarog::eval::classical::ClassicalEvaluator::with_params(ground.surface.clone());
        let (mut rows, mut queenless, mut wrong) = (0usize, 0usize, Vec::new());
        for row in part {
            let board = rarog::board::Board::from_fen(&row.fen).expect("a position");
            if board.is_in_check() {
                continue;
            }
            let trace = evaluator.trace_families(&board);
            if trace.path == Some(rarog::eval::classical::EvalPath::Endgame) {
                continue;
            }
            rows += 1;
            let mut sums: HashMap<(usize, u8), f64> = HashMap::new();
            for term in trace.terms.iter().filter(|t| t.slot != CONSTANT) {
                let code = match term.target {
                    Target::Mg => 0,
                    Target::Danger(rarog::board::Color::White) => 2,
                    Target::Danger(rarog::board::Color::Black) => 3,
                    _ => continue,
                };
                *sums.entry((usize::from(term.slot), code)).or_default() += term.coef;
            }
            let get = |slot: usize, code: u8| sums.get(&(slot, code)).copied().unwrap_or(0.0);
            let no_queens = board.pieces_of(rarog::board::Piece::Queen).is_empty();
            let mut ok = true;
            if no_queens {
                queenless += 1;
                for (kind, &first) in mobility.iter().enumerate() {
                    for n in 0..[9, 14, 15][kind] {
                        let cell = family::slot(family::E, family::MOBILITY[kind] + n);
                        ok &= (get(first + n, 0) - get(cell, 0)).abs() < 1e-9;
                    }
                }
            }
            let g = |cell: usize| get(family::slot(family::G, cell), 0);
            ok &= (g(0) + g(1) + get(flank_attacks, 0)).abs() < 1e-9;
            ok &= (g(2) + get(flank_defense, 2) - get(flank_defense, 3)).abs() < 1e-9;
            if !ok && wrong.len() < 5 {
                wrong.push(row.fen.clone());
            } else if !ok {
                wrong.push(String::new());
            }
        }
        (rows, queenless, wrong)
    });
    let (mut rows, mut queenless, mut wrong) = (0, 0, Vec::new());
    for (r, q, w) in parts {
        rows += r;
        queenless += q;
        wrong.extend(w);
    }
    let examples: Vec<&String> = wrong.iter().filter(|w| !w.is_empty()).take(5).collect();
    Gate {
        name: "5, the counts are the engine's".into(),
        passed: wrong.is_empty(),
        lines: vec![format!(
            "{rows} train rows ({queenless} without queens): {} differ {examples:?}",
            wrong.len()
        )],
    }
}

/// A fingerprint of the rows and the surface, so that a screen reads only
/// over gates passed on the same inputs.
pub fn fingerprint(ground: &Ground) -> String {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01B3);
        }
    };
    for row in ground.train.iter().chain(ground.validation) {
        eat(row.fen.as_bytes());
        eat(&row.result.to_le_bytes());
        eat(&row.cluster.to_le_bytes());
    }
    eat(&[u8::from(ground.with_endgame)]);
    // A cell at zero is left out, so a surface reads as it did before the
    // cells were weights; any other cell goes in with its place.
    for (flat, value) in crate::manifest::flat_values(&ground.surface)
        .into_iter()
        .enumerate()
    {
        if family::of_slot(flat).is_none() {
            eat(&value.to_le_bytes());
        } else if value != 0 {
            eat(&flat.to_le_bytes());
            eat(&value.to_le_bytes());
        }
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fit::project;

    #[test]
    fn a_weighted_group_keeps_its_weighted_sum() {
        let groups = vec![vec![(0, 3.0), (1, 1.0), (2, 2.0)]];
        let mut x = vec![1.0, -2.0, 4.0, 9.0];
        project(&groups, &mut x);
        assert!((3.0 * x[0] + x[1] + 2.0 * x[2]).abs() < 1e-12, "{x:?}");
        assert_eq!(x[3], 9.0);
    }

    #[test]
    fn a_written_table_loads_as_its_cells() {
        let cells = vec![
            (family::slot(family::G, 2), 1.5),
            (family::slot(family::B, 611) + 1, -0.25),
            (ClassicalParams::offset("tempo"), 9.0),
        ];
        let dir = std::env::temp_dir().join(format!("rarog-table-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        let path = dir.join("cells.tsv");
        std::fs::write(&path, table_text(&cells)).expect("written");
        let loaded = load_table(&path.to_string_lossy()).expect("loaded");
        std::fs::remove_dir_all(&dir).expect("removed");
        // The weight is no cell: a table holds the families' cells alone.
        assert_eq!(loaded, cells[..2].to_vec());
    }

    #[test]
    fn the_net_is_the_control_less_the_family_in_percent() {
        // Two starts, the family lowering each row's loss by a tenth.
        let control = vec![Some(1.0), Some(1.0), Some(2.0), None];
        let with = vec![Some(0.9), Some(0.9), Some(1.8), Some(5.0)];
        let (net, sd) = net_and_sd(&control, &with, &[1, 1, 2, 2]);
        assert!((net - 10.0).abs() < 1e-9, "{net}");
        // Every start gains the same share, so no resample moves the net.
        assert!(sd < 1e-9, "{sd}");
        let uneven = vec![Some(0.5), Some(0.5), Some(2.0), None];
        assert!(net_and_sd(&control, &uneven, &[1, 1, 2, 2]).1 > 1.0);
    }
}
