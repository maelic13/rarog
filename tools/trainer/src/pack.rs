//! Packs of self-play games, as `tools/pack_games.py` writes them: the games in
//! viriformat, one byte a game that names its split, and a manifest.

use std::{
    ops::Range,
    path::{Path, PathBuf},
};

use bullet::game::formats::viriformat::dataformat::Game;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::sha256::hex_digest;

const SCHEMA: &str = "rarog-pack-v1";
const EXACT_LABELS: &str = "exact: a ply at the cap is reserved";
const LABELS_AS_PRINTED: &str = "as printed, exact or not";
const PRINTED_RULE: &str =
    "cp = 100 * x * 1024 / (HceScale * a(m)), rounded; a a cubic in m / anchor, from the cube down";
const SCALING_RULE: &str = "v += material * v / material_divisor; v -= v * rule50 / rule50_divisor";

const START_BYTES: usize = 32;
const PLY_BYTES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    Train,
    Validation,
    Test,
}

/// A number for each kind of man but the king.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct MenValues {
    pub pawn: i32,
    pub knight: i32,
    pub bishop: i32,
    pub rook: i32,
    pub queen: i32,
}

/// What turned the search's value into the printed centipawns.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PrintedScore {
    pub rule: String,
    /// The cubic's coefficients, from the cube down.
    pub a: [f64; 4],
    pub material: MenValues,
    pub material_range: [i32; 2],
    pub anchor: f64,
    pub largest_ordinary_cp: i32,
}

/// What the search did to the evaluator's value.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SearchScaling {
    pub rule: String,
    #[serde(flatten)]
    pub men: MenValues,
    pub material_divisor: i32,
    pub hce_scale: i32,
    pub rule50_divisor: i32,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Constants {
    pub printed_score: PrintedScore,
    pub search_scaling: SearchScaling,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Labels {
    pub rule: String,
    /// The score of a ply that has no exact label.
    pub reserved: i16,
}

impl Labels {
    pub fn are_exact(&self) -> bool {
        self.rule == EXACT_LABELS
    }
}

#[derive(Deserialize)]
struct Manifest {
    schema: String,
    pack: FileHash,
    splits: SplitsEntry,
    counts: Counts,
    labels: Labels,
    engine: EngineEntry,
    limits: Value,
    constants: Constants,
}

#[derive(Deserialize)]
struct FileHash {
    sha256: String,
}

#[derive(Deserialize)]
struct SplitsEntry {
    sha256: String,
    codes: SplitCodes,
}

#[derive(Deserialize)]
struct SplitCodes {
    train: u8,
    validation: u8,
    test: u8,
}

#[derive(Deserialize)]
struct Counts {
    games: usize,
    plies: usize,
}

#[derive(Deserialize)]
struct EngineEntry {
    sha256: String,
}

/// What names a pack in a manifest made from it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PackIdentity {
    pub path: PathBuf,
    pub sha256: String,
    pub splits_sha256: String,
    pub games: usize,
    pub plies: usize,
}

struct Pack {
    identity: PackIdentity,
    bytes: Vec<u8>,
    games: Vec<Range<usize>>,
    splits: Vec<Split>,
}

/// Packs whose labels share one scale: one engine, one limit, one set of
/// constants.
pub struct PackSet {
    pub constants: Constants,
    pub labels: Labels,
    pub engine_sha256: String,
    pub limits: Value,
    packs: Vec<Pack>,
}

/// The packs a path names: itself, or every pack of a folder by name. Where a
/// folder marks its proved packs with `<name>.verified.json`, the unmarked ones
/// are left out, and come back second.
pub fn packs_at(path: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), String> {
    if !path.is_dir() {
        return Ok((vec![path.to_path_buf()], Vec::new()));
    }
    let entries = std::fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut packs: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.extension().is_some_and(|ending| ending == "vf"))
        .collect();
    packs.sort_unstable();
    let is_proved = |pack: &PathBuf| pack.with_extension("verified.json").exists();
    let (proved, unproved): (Vec<_>, Vec<_>) = packs.into_iter().partition(is_proved);
    match (proved.is_empty(), unproved.is_empty()) {
        (true, true) => Err(format!("{}: no pack in it", path.display())),
        (true, false) => Ok((unproved, Vec::new())),
        _ => Ok((proved, unproved)),
    }
}

/// A game's place in a set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GameId {
    pack: usize,
    game: usize,
}

impl PackSet {
    /// Reads the packs and holds them to their manifests' hashes and counts.
    pub fn open(paths: &[PathBuf]) -> Result<Self, String> {
        let mut set: Option<Self> = None;
        for path in paths {
            let (manifest, pack) = Pack::open(path)?;
            match &mut set {
                None => {
                    set = Some(Self {
                        constants: manifest.constants,
                        labels: manifest.labels,
                        engine_sha256: manifest.engine.sha256,
                        limits: manifest.limits,
                        packs: vec![pack],
                    });
                }
                Some(set) => {
                    if set.constants != manifest.constants
                        || set.labels != manifest.labels
                        || set.engine_sha256 != manifest.engine.sha256
                        || set.limits != manifest.limits
                    {
                        return Err(format!(
                            "{}: labelled otherwise than the first pack",
                            path.display()
                        ));
                    }
                    if set
                        .packs
                        .iter()
                        .any(|other| other.identity.sha256 == pack.identity.sha256)
                    {
                        return Err(format!("{}: given twice", path.display()));
                    }
                    set.packs.push(pack);
                }
            }
        }
        set.ok_or_else(|| "no pack given".to_string())
    }

    pub fn identities(&self) -> Vec<PackIdentity> {
        self.packs
            .iter()
            .map(|pack| pack.identity.clone())
            .collect()
    }

    /// The games of one split, in the packs' order.
    pub fn games(&self, split: Split) -> Vec<GameId> {
        let of_pack = |(pack, held): (usize, &Pack)| {
            let games = held.splits.iter().enumerate();
            games
                .filter(|&(_, &game_split)| game_split == split)
                .map(|(game, _)| GameId { pack, game })
                .collect::<Vec<_>>()
        };
        self.packs.iter().enumerate().flat_map(of_pack).collect()
    }

    pub fn read(&self, id: GameId) -> Result<Game, String> {
        let pack = &self.packs[id.pack];
        let mut bytes = &pack.bytes[pack.games[id.game].clone()];
        Game::deserialise_from(&mut bytes, Vec::new())
            .map_err(|e| format!("{}, game {}: {e}", pack.identity.path.display(), id.game))
    }
}

impl Pack {
    fn open(path: &Path) -> Result<(Manifest, Self), String> {
        let fault = |message: String| format!("{}: {message}", path.display());
        let read =
            |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));

        let manifest: Manifest =
            serde_json::from_slice(&read(&path.with_extension("manifest.json"))?)
                .map_err(|e| fault(format!("its manifest: {e}")))?;
        if manifest.schema != SCHEMA {
            return Err(fault(format!("schema {}, not {SCHEMA}", manifest.schema)));
        }
        if manifest.constants.printed_score.rule != PRINTED_RULE
            || manifest.constants.search_scaling.rule != SCALING_RULE
        {
            return Err(fault(
                "its scores follow a formula this tool does not know".to_string(),
            ));
        }
        if ![EXACT_LABELS, LABELS_AS_PRINTED].contains(&manifest.labels.rule.as_str()) {
            return Err(fault(format!(
                "labels of an unknown rule: {}",
                manifest.labels.rule
            )));
        }

        let bytes = read(path)?;
        let split_codes = read(&path.with_extension("splits"))?;
        let (sha256, splits_sha256) = (hex_digest(&bytes), hex_digest(&split_codes));
        if !sha256.eq_ignore_ascii_case(&manifest.pack.sha256)
            || !splits_sha256.eq_ignore_ascii_case(&manifest.splits.sha256)
        {
            return Err(fault(
                "the pack or its splits are not the manifest's".to_string(),
            ));
        }

        let codes = &manifest.splits.codes;
        let split = |&code: &u8| match code {
            _ if code == codes.train => Ok(Split::Train),
            _ if code == codes.validation => Ok(Split::Validation),
            _ if code == codes.test => Ok(Split::Test),
            _ => Err(fault(format!("split code {code}"))),
        };
        let splits = split_codes
            .iter()
            .map(split)
            .collect::<Result<Vec<_>, _>>()?;

        let games = game_ranges(&bytes).ok_or_else(|| fault("ends inside a game".to_string()))?;
        let plies = games
            .iter()
            .map(|game| (game.len() - START_BYTES) / PLY_BYTES - 1)
            .sum();
        let counts = &manifest.counts;
        if (games.len(), splits.len(), plies) != (counts.games, counts.games, counts.plies) {
            return Err(fault(format!(
                "{} games and {plies} plies, not the manifest's",
                games.len()
            )));
        }

        let identity = PackIdentity {
            path: path.to_path_buf(),
            sha256,
            splits_sha256,
            games: counts.games,
            plies,
        };
        Ok((
            manifest,
            Self {
                identity,
                bytes,
                games,
                splits,
            },
        ))
    }
}

/// Each game's bytes, its end mark included; `None` for a file cut short.
fn game_ranges(bytes: &[u8]) -> Option<Vec<Range<usize>>> {
    let mut games = Vec::new();
    let mut start = 0;
    while start < bytes.len() {
        let plies = bytes.get(start + START_BYTES..)?.as_chunks::<PLY_BYTES>().0;
        let end =
            START_BYTES + PLY_BYTES * (plies.iter().position(|ply| ply == &[0; PLY_BYTES])? + 1);
        games.push(start..start + end);
        start += end;
    }
    Some(games)
}
