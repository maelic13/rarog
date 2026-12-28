//! From packs of games to files of training rows. Every rule that drops or
//! changes a row is here, and the manifests count what each removed.
//!
//! A corpus is written once: the validation and test rows, under the skip rule
//! alone, without any position the training games contain. Training files are
//! then made from the corpus, one for each recipe.

use std::{
    collections::{BTreeMap, HashSet},
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use bullet::game::formats::{
    bulletformat::ChessBoard,
    viriformat::{
        chess::{board::Board, chessmove::Move, piece::Colour, piece::PieceType},
        dataformat::{Game, WDL},
    },
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    evaluate::output_of,
    network::OUTPUTS,
    pack::{Constants, GameId, Labels, MenValues, PackIdentity, PackSet, Split},
    random::{Random, mix},
    row_file::{RowFile, file_name, read_json, write_json},
    scale::{self, ScaleFits},
    sha256::hex_digest,
};

const CORPUS_SCHEMA: &str = "rarog-corpus-v2";
const TRAINING_SCHEMA: &str = "rarog-stream-v2";
const CORPUS_MANIFEST: &str = "corpus.manifest.json";
/// The seed of the one order that a recipe's games are taken in.
const GAMES_ORDER: u64 = 1;
/// Exists once the test rows have been read.
const TEST_MARKER: &str = "test.opened";

/// The rules in words, for the manifests.
const RULES: [&str; 8] = [
    "dropped rows are counted under the first rule that drops them, in the order of `drop_order`",
    "target = cp * a(m) / 100 / (1 + material / material_divisor), at the row's own position, rounded once to \
     the nearest integer, halves away from zero; the fifty-move term stays in",
    "a target that leaves 16 bits counts as beyond ordinary scores",
    "a position is its placement and its side to move, compared by a 64-bit hash",
    "a position that recurs in a game keeps its first row that no other rule drops",
    "a recipe's games are the first of the training games in one fixed random order, so a smaller file's \
     games are all in a larger one's",
    "own output scales: a finished target is multiplied by unit_scale / its output's scale, both from the \
     corpus, rounded again and held to 16 bits",
    "a row's first spare byte holds the fifty-move counter; training does not read it",
];

/// Why a ply gives no row, in the order the reasons are tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drop {
    NoExactLabel,
    BeyondOrdinaryScores,
    InCheck,
    CaptureOrPromotion,
    BeforeFirstPly,
    OutsideScoreBand,
    ClockTooHigh,
    RepeatInGame,
    /// Validation and test: the position occurs in a training game.
    InTraining,
    /// Training, on request: another game had the position first.
    RepeatAcrossGames,
}

const DROPS: [(Drop, &str); 10] = [
    (Drop::NoExactLabel, "no_exact_label"),
    (Drop::BeyondOrdinaryScores, "beyond_ordinary_scores"),
    (Drop::InCheck, "in_check"),
    (Drop::CaptureOrPromotion, "capture_or_promotion"),
    (Drop::BeforeFirstPly, "before_first_ply"),
    (Drop::OutsideScoreBand, "outside_score_band"),
    (Drop::ClockTooHigh, "clock_too_high"),
    (Drop::RepeatInGame, "repeat_in_game"),
    (Drop::InTraining, "in_training"),
    (Drop::RepeatAcrossGames, "repeat_across_games"),
];

/// What a training file drops beyond the skip rule, and how much it takes.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Recipe {
    /// Only so many training games.
    pub games: Option<usize>,
    /// Drops rows with fewer plies played since the game's start position.
    pub first_ply: usize,
    /// Drops rows whose printed score is further from zero.
    pub max_cp: Option<u16>,
    /// Drops rows whose fifty-move counter is higher.
    pub max_clock: Option<u8>,
    /// Keeps a position once in the whole file.
    pub drop_repeats: bool,
    /// Puts each output's targets at that output's own scale, so that one `K`
    /// in training fits them all.
    pub own_output_scales: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Counts {
    pub games: usize,
    pub plies: usize,
    pub dropped: BTreeMap<String, usize>,
    pub rows: usize,
    pub unique_positions: usize,
    /// Rows by the result for their side to move: loss, draw, win.
    pub results: [usize; 3],
}

#[derive(Deserialize, Serialize)]
pub struct Corpus {
    schema: String,
    packs: Vec<PackIdentity>,
    engine_sha256: String,
    limits: Value,
    constants: Constants,
    labels: Labels,
    /// Whether every label is a finished iteration's score.
    pub labels_exact: bool,
    rules: Vec<String>,
    drop_order: Vec<String>,
    training_games: usize,
    training_positions: usize,
    /// The output scales of the training games' rows under the skip rule
    /// alone. Every recipe and every loss of the corpus is measured by them.
    pub scales: ScaleFits,
    pub validation: RowFile,
    validation_counts: Counts,
    pub test: RowFile,
    test_counts: Counts,
    tool_sha256: String,
}

#[derive(Deserialize, Serialize)]
pub struct TrainingFile {
    schema: String,
    pub rows: RowFile,
    pub counts: Counts,
    pub recipe: Recipe,
    pub order_seed: u64,
    pub corpus_manifest_sha256: String,
    pub labels_exact: bool,
    /// The corpus's `K`, which `train` uses unless told otherwise.
    pub unit_scale: Option<u16>,
    /// The scale each output's targets were put at, when they were.
    pub target_scales: Option<[f64; OUTPUTS]>,
    /// The output scale the rows ask for, overall and by output, before any
    /// target was put at its output's scale.
    pub scales: ScaleFits,
    rules: Vec<String>,
    drop_order: Vec<String>,
    tool_sha256: String,
}

/// Writes the corpus: its validation and test rows and its manifest.
pub fn write_corpus(
    packs: &[PathBuf],
    folder: &Path,
    allow_inexact_labels: bool,
) -> Result<Corpus, String> {
    let manifest_path = folder.join(CORPUS_MANIFEST);
    if manifest_path.exists() {
        return Err(format!(
            "{}: a corpus is written once",
            manifest_path.display()
        ));
    }
    std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let set = PackSet::open(packs)?;
    if !set.labels.are_exact() && !allow_inexact_labels {
        return Err(
            "the packs hold labels as printed, exact or not; --allow-inexact-labels takes them"
                .to_string(),
        );
    }

    let training_games = set.games(Split::Train);
    let training_positions = positions_of(&set, &training_games)?;
    let holdout = |split: Split, name: &str| -> Result<(RowFile, Counts), String> {
        let mut rows = collect(&set, &set.games(split), &Recipe::default())?;
        rows.drop_where(Drop::InTraining, |position| {
            training_positions.binary_search(&position).is_ok()
        });
        let counts = rows.counts();
        Ok((RowFile::write(&folder.join(name), &rows.rows)?, counts))
    };
    let (validation, validation_counts) = holdout(Split::Validation, "validation.rows")?;
    let (test, test_counts) = holdout(Split::Test, "test.rows")?;

    let corpus = Corpus {
        schema: CORPUS_SCHEMA.to_string(),
        packs: set.identities(),
        engine_sha256: set.engine_sha256.clone(),
        limits: set.limits.clone(),
        constants: set.constants.clone(),
        labels_exact: set.labels.are_exact(),
        labels: set.labels.clone(),
        rules: RULES.map(str::to_string).to_vec(),
        drop_order: drop_order(),
        training_games: training_games.len(),
        training_positions: training_positions.len(),
        scales: scale::fit(&collect(&set, &training_games, &Recipe::default())?.rows),
        validation,
        validation_counts,
        test,
        test_counts,
        tool_sha256: tool_sha256()?,
    };
    write_json(&manifest_path, &corpus)?;
    Ok(corpus)
}

/// Writes one recipe's training file, and its manifest beside it.
pub fn write_training_file(
    corpus_folder: &Path,
    recipe: Recipe,
    order_seed: u64,
    path: &Path,
) -> Result<TrainingFile, String> {
    let manifest_path = path.with_extension("manifest.json");
    if manifest_path.exists() || file_name(&manifest_path)? == CORPUS_MANIFEST {
        return Err(format!("{}: taken", manifest_path.display()));
    }
    let corpus = Corpus::open(corpus_folder)?;
    let paths: Vec<PathBuf> = corpus.packs.iter().map(|pack| pack.path.clone()).collect();
    let set = PackSet::open(&paths)?;
    if set.identities() != corpus.packs || set.constants != corpus.constants {
        return Err("the packs are not the ones the corpus was made from".to_string());
    }

    let mut games = set.games(Split::Train);
    if let Some(wanted) = recipe.games {
        if wanted > games.len() {
            return Err(format!(
                "{wanted} games wanted, the corpus has {}",
                games.len()
            ));
        }
        Random::new(GAMES_ORDER).shuffle(&mut games);
        games.truncate(wanted);
        games.sort_unstable();
    }
    let mut rows = collect(&set, &games, &recipe)?;
    if recipe.drop_repeats {
        let mut seen = HashSet::with_capacity(rows.positions.len());
        rows.drop_where(Drop::RepeatAcrossGames, |position| !seen.insert(position));
    }
    let counts = rows.counts();
    let mut rows = rows.rows;
    let scales = scale::fit(&rows);
    let target_scales = if recipe.own_output_scales {
        let (unit, own) = (corpus.scales.unit()?, corpus.scales.of_outputs()?);
        for row in &mut rows {
            row.score = at_own_scale(row.score, unit, own[output_of(row)]);
        }
        Some(own)
    } else {
        None
    };
    Random::new(order_seed).shuffle(&mut rows);

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let training = TrainingFile {
        schema: TRAINING_SCHEMA.to_string(),
        rows: RowFile::write(path, &rows)?,
        counts,
        recipe,
        order_seed,
        corpus_manifest_sha256: Corpus::manifest_sha256(corpus_folder)?,
        labels_exact: corpus.labels_exact,
        unit_scale: corpus.scales.unit().ok(),
        target_scales,
        scales,
        rules: RULES.map(str::to_string).to_vec(),
        drop_order: drop_order(),
        tool_sha256: tool_sha256()?,
    };
    write_json(&manifest_path, &training)?;
    Ok(training)
}

impl Corpus {
    pub fn open(folder: &Path) -> Result<Self, String> {
        let corpus: Self = read_json(&folder.join(CORPUS_MANIFEST))?;
        if corpus.schema != CORPUS_SCHEMA {
            return Err(format!("{}: schema {}", folder.display(), corpus.schema));
        }
        Ok(corpus)
    }

    /// What names a corpus in the files made from it.
    pub fn manifest_sha256(folder: &Path) -> Result<String, String> {
        let path = folder.join(CORPUS_MANIFEST);
        let manifest = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(hex_digest(&manifest))
    }

    pub fn validation_rows(&self, folder: &Path) -> Result<Vec<ChessBoard>, String> {
        self.validation.read(folder)
    }

    /// The test rows, once: a marker is left first, and refuses a second read.
    pub fn open_test_rows(&self, folder: &Path) -> Result<Vec<ChessBoard>, String> {
        let marker = folder.join(TEST_MARKER);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker)
            .map_err(|e| format!("{}: the test rows are read once: {e}", marker.display()))?;
        let command: Vec<String> = std::env::args().collect();
        writeln!(file, "{}", command.join(" ")).map_err(|e| e.to_string())?;
        self.test.read(folder)
    }
}

impl TrainingFile {
    /// Opens a training file by its rows' path; no other row file has the
    /// manifest this asks for.
    pub fn open(path: &Path) -> Result<(Self, Vec<ChessBoard>), String> {
        let training: Self = read_json(&path.with_extension("manifest.json"))?;
        if training.schema != TRAINING_SCHEMA || training.rows.file != file_name(path)? {
            return Err(format!("{}: not a training file", path.display()));
        }
        let rows = training.rows.read(path.parent().unwrap_or(Path::new("")))?;
        Ok((training, rows))
    }
}

/// Rows with the identity of each one's position, and the count so far.
#[derive(Default)]
struct Collected {
    rows: Vec<ChessBoard>,
    positions: Vec<u64>,
    games: usize,
    plies: usize,
    dropped: [usize; DROPS.len()],
}

impl Collected {
    fn append(&mut self, mut other: Self) {
        self.rows.append(&mut other.rows);
        self.positions.append(&mut other.positions);
        self.games += other.games;
        self.plies += other.plies;
        for (total, count) in self.dropped.iter_mut().zip(other.dropped) {
            *total += count;
        }
    }

    fn drop_where(&mut self, reason: Drop, mut is_dropped: impl FnMut(u64) -> bool) {
        let mut kept = Self {
            games: self.games,
            plies: self.plies,
            dropped: self.dropped,
            ..Self::default()
        };
        for (&row, &position) in self.rows.iter().zip(&self.positions) {
            if is_dropped(position) {
                kept.dropped[reason as usize] += 1;
            } else {
                kept.rows.push(row);
                kept.positions.push(position);
            }
        }
        *self = kept;
    }

    fn counts(&self) -> Counts {
        let mut unique = self.positions.clone();
        unique.sort_unstable();
        unique.dedup();
        let mut results = [0; 3];
        for row in &self.rows {
            results[usize::from(row.result)] += 1;
        }
        let dropped = DROPS
            .iter()
            .map(|&(drop, name)| (name.to_string(), self.dropped[drop as usize]));
        Counts {
            games: self.games,
            plies: self.plies,
            dropped: dropped.collect(),
            rows: self.rows.len(),
            unique_positions: unique.len(),
            results,
        }
    }
}

fn collect(set: &PackSet, games: &[GameId], recipe: &Recipe) -> Result<Collected, String> {
    let mut all = Collected::default();
    for part in in_parallel(games, |games| {
        let mut part = Collected::default();
        for &id in games {
            add_game(&mut part, &set.read(id)?, set, recipe)?;
        }
        Ok(part)
    })? {
        all.append(part);
    }
    Ok(all)
}

fn add_game(to: &mut Collected, game: &Game, set: &PackSet, recipe: &Recipe) -> Result<(), String> {
    let result = white_result(game);
    let mut board = game.initial_position();
    let first_row = to.rows.len();
    to.games += 1;
    to.plies += game.len();
    for (ply, &(played, score)) in game.moves.iter().enumerate() {
        match row_of(&board, played, score.get(), ply, set, recipe) {
            Err(drop) => to.dropped[drop as usize] += 1,
            Ok(target) => {
                let row = labelled_row(&board, result, target)?;
                let position = identity(&row, board.turn());
                if to.positions[first_row..].contains(&position) {
                    to.dropped[Drop::RepeatInGame as usize] += 1;
                } else {
                    to.rows.push(row);
                    to.positions.push(position);
                }
            }
        }
        play(&mut board, played)?;
    }
    Ok(())
}

/// The target of the position a move was played from, from White's side, or
/// the rule that drops it.
fn row_of(
    board: &Board,
    played: Move,
    white_cp: i16,
    ply: usize,
    set: &PackSet,
    recipe: &Recipe,
) -> Result<i16, Drop> {
    let constants = &set.constants;
    // The reserved mark first: it has no negative in 16 bits.
    if white_cp == set.labels.reserved {
        return Err(Drop::NoExactLabel);
    }
    let size = i32::from(white_cp).abs();
    if size >= constants.printed_score.largest_ordinary_cp {
        return Err(Drop::BeyondOrdinaryScores);
    }
    let target = target(white_cp, &men(board), constants).ok_or(Drop::BeyondOrdinaryScores)?;
    if board.in_check() {
        return Err(Drop::InCheck);
    }
    if board.is_tactical(played) {
        return Err(Drop::CaptureOrPromotion);
    }
    if ply < recipe.first_ply {
        return Err(Drop::BeforeFirstPly);
    }
    if recipe.max_cp.is_some_and(|most| size > i32::from(most)) {
        return Err(Drop::OutsideScoreBand);
    }
    if recipe
        .max_clock
        .is_some_and(|most| board.fifty_move_counter() > most)
    {
        return Err(Drop::ClockTooHigh);
    }
    Ok(target)
}

/// Both sides' pawns, knights, bishops, rooks and queens.
fn men(board: &Board) -> [i32; 5] {
    [
        PieceType::Pawn,
        PieceType::Knight,
        PieceType::Bishop,
        PieceType::Rook,
        PieceType::Queen,
    ]
    .map(|kind| board.pieces.of_type(kind).inner().count_ones() as i32)
}

fn material(men: &[i32; 5], values: &MenValues) -> i32 {
    let values = [
        values.pawn,
        values.knight,
        values.bishop,
        values.rook,
        values.queen,
    ];
    men.iter()
        .zip(values)
        .map(|(count, value)| count * value)
        .sum()
}

/// A printed score in the unit the evaluator speaks: the printing undone,
/// which leaves the search's value without its overall factor, then the
/// search's material term divided out. `None` when it leaves 16 bits.
fn target(cp: i16, men: &[i32; 5], constants: &Constants) -> Option<i16> {
    let printed = &constants.printed_score;
    let [least, most] = printed.material_range;
    let m = f64::from(material(men, &printed.material).clamp(least, most)) / printed.anchor;
    let [cube, square, linear, constant] = printed.a;
    let a = ((cube * m + square) * m + linear) * m + constant;

    let scaling = &constants.search_scaling;
    let growth = 1.0 + f64::from(material(men, &scaling.men)) / f64::from(scaling.material_divisor);
    let value = (f64::from(cp) * a / 100.0 / growth).round();
    (value.abs() <= f64::from(i16::MAX)).then_some(value as i16)
}

/// A target at its output's own scale: `target / unit_scale` afterwards is what
/// `target / scale` was. Where it leaves 16 bits the chance is 0 or 1 anyway.
fn at_own_scale(target: i16, unit_scale: u16, scale: f64) -> i16 {
    let value = (f64::from(target) * f64::from(unit_scale) / scale).round();
    value.clamp(-f64::from(i16::MAX), f64::from(i16::MAX)) as i16
}

fn labelled_row(board: &Board, white_result: u8, white_target: i16) -> Result<ChessBoard, String> {
    let mut row = board
        .to_bulletformat(white_result, white_target)
        .map_err(|e| e.to_string())?;
    row.extra[0] = board.fifty_move_counter();
    Ok(row)
}

/// The placement and the side to move in 64 bits. A row is written from its
/// side to move, so the side itself is mixed in.
fn identity(row: &ChessBoard, turn: Colour) -> u64 {
    let men = u128::from_le_bytes(row.pcs);
    [
        men as u64,
        (men >> 64) as u64,
        u64::from(turn == Colour::Black),
    ]
    .into_iter()
    .fold(mix(row.occ), |hash, part| {
        mix(hash ^ part).wrapping_add(0x9e37_79b9_7f4a_7c15)
    })
}

fn white_result(game: &Game) -> u8 {
    match game.outcome() {
        WDL::Loss => 0,
        WDL::Draw => 1,
        WDL::Win => 2,
    }
}

fn play(board: &mut Board, played: Move) -> Result<(), String> {
    if board.make_move_simple(played) {
        Ok(())
    } else {
        Err(format!("a move that cannot be played: {played:?}"))
    }
}

/// Every position of the games, the last ones included, ascending.
fn positions_of(set: &PackSet, games: &[GameId]) -> Result<Vec<u64>, String> {
    let parts = in_parallel(games, |games| {
        let mut positions = Vec::new();
        for &id in games {
            let game = set.read(id)?;
            let mut board = game.initial_position();
            let mut add = |board: &Board| -> Result<(), String> {
                positions.push(identity(&labelled_row(board, 1, 0)?, board.turn()));
                Ok(())
            };
            add(&board)?;
            for played in game.moves() {
                play(&mut board, played)?;
                add(&board)?;
            }
        }
        positions.sort_unstable();
        positions.dedup();
        Ok(positions)
    })?;
    let mut all: Vec<u64> = parts.concat();
    all.sort_unstable();
    all.dedup();
    Ok(all)
}

/// Works on runs of the items with every core; the parts come back in the
/// items' order, whatever the count of cores.
pub fn in_parallel<I: Sync, T: Send>(
    items: &[I],
    work: impl Fn(&[I]) -> Result<T, String> + Sync,
) -> Result<Vec<T>, String> {
    let runs: Vec<&[I]> = items.chunks(2048).collect();
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(runs.len().max(1));
    let mut parts: Vec<(usize, Result<T, String>)> = std::thread::scope(|scope| {
        let worker = || {
            let mut done = Vec::new();
            loop {
                let run = next.fetch_add(1, Ordering::Relaxed);
                let Some(items) = runs.get(run) else {
                    return done;
                };
                done.push((run, work(items)));
            }
        };
        let handles: Vec<_> = (0..workers).map(|_| scope.spawn(worker)).collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("a worker panicked"))
            .collect()
    });
    parts.sort_unstable_by_key(|&(run, _)| run);
    parts.into_iter().map(|(_, part)| part).collect()
}

fn drop_order() -> Vec<String> {
    DROPS.iter().map(|&(_, name)| name.to_string()).collect()
}

/// This program's own hash, for the manifests.
pub fn tool_sha256() -> Result<String, String> {
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(hex_digest(
        &std::fs::read(program).map_err(|e| e.to_string())?,
    ))
}

#[cfg(test)]
#[path = "stream_tests.rs"]
mod tests;
