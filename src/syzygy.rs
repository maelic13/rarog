//! Syzygy endgame tablebases: which files a path holds, and what they say
//! about a position.
//!
//! [`Tablebases`] is a value like any other: the search borrows it, and
//! nothing about it is global. A file is mapped and checked by the first probe
//! that needs it. One that is damaged is left out and named
//! ([`Tablebases::take_damaged`]), and its positions have no answer.

mod ffi;
mod index;
mod map;
mod probe;
mod table;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::board::Color;
use crate::infra;

pub(crate) use ffi::{current_path, tablebase_file_counts};
pub use ffi::{initialize, largest, probe_wdl, root_move_dtz};
use index::Men;
use map::Mapping;
use table::{Kind, Table};

/// A position's result for the side to move, best play assumed.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Wdl {
    Loss,
    /// Lost, but the fifty-move rule makes it a draw.
    BlessedLoss,
    Draw,
    /// Won, but the fifty-move rule makes it a draw.
    CursedWin,
    Win,
}

impl Wdl {
    const fn from_number(number: i32) -> Option<Self> {
        Some(match number {
            -2 => Self::Loss,
            -1 => Self::BlessedLoss,
            0 => Self::Draw,
            1 => Self::CursedWin,
            2 => Self::Win,
            _ => return None,
        })
    }
}

/// The tables of one `SyzygyPath`.
pub struct Tablebases {
    entries: Vec<Entry>,
    /// Open addressing by the material's key; at least half the slots are
    /// empty.
    slots: Box<[Slot]>,
    max_men: usize,
    /// What is wrong with the files that could not be used, until somebody
    /// asks.
    damaged: Mutex<Vec<String>>,
}

/// One set of men and its two files.
struct Entry {
    men: Men,
    wdl: TableFile,
    dtz: TableFile,
}

/// A file that was found, opened when it is first probed.
#[derive(Default)]
struct TableFile {
    path: Option<PathBuf>,
    opened: OnceLock<Option<OpenTable>>,
}

struct OpenTable {
    data: Mapping,
    table: Table,
}

/// A material key and its entry. No set of men has the key 0.
#[derive(Clone, Copy, Default)]
struct Slot {
    key: u64,
    entry: usize,
    /// Black has the men of the table's first side.
    black_is_strong: bool,
}

impl Default for Tablebases {
    fn default() -> Self {
        Self::empty()
    }
}

impl Tablebases {
    /// No tables: every probe is without an answer.
    pub fn empty() -> Self {
        Self::of_entries(Vec::new(), Vec::new())
    }

    /// The tables in the folders of `paths`, which the system's path separator
    /// divides. A file is taken from the first folder that has it. Nothing is
    /// opened yet.
    pub fn open(paths: &str) -> Self {
        let mut found: BTreeMap<u64, Entry> = BTreeMap::new();
        let mut damaged = Vec::new();
        for folder in std::env::split_paths(paths) {
            if folder.as_os_str().is_empty() {
                continue;
            }
            let Ok(files) = std::fs::read_dir(folder) else {
                continue;
            };
            for file in files.flatten() {
                let path = file.path();
                let Some((men, kind)) = named_table(&path) else {
                    continue;
                };
                // Through a link, unlike the folder entry's own metadata.
                let Ok(metadata) = std::fs::metadata(&path) else {
                    continue;
                };
                if !table::is_table_length(metadata.len()) {
                    damaged.push(complaint(&path, "its length is not a table's"));
                    continue;
                }
                let key = men.material(Color::White).key();
                let entry = found.entry(key).or_insert_with(|| Entry {
                    men,
                    wdl: TableFile::default(),
                    dtz: TableFile::default(),
                });
                entry.file_mut(kind).path.get_or_insert(path);
            }
        }
        Self::of_entries(found.into_values().collect(), damaged)
    }

    fn of_entries(entries: Vec<Entry>, damaged: Vec<String>) -> Self {
        let mut slots = vec![Slot::default(); (4 * entries.len()).next_power_of_two()];
        let mut max_men = 0;
        for (number, entry) in entries.iter().enumerate() {
            if entry.wdl.path.is_some() {
                max_men = max_men.max(entry.men.count());
            }
            for strong in [Color::White, Color::Black] {
                let key = entry.men.material(strong).key();
                let mut at = home_slot(key, slots.len());
                while slots[at].key != 0 && slots[at].key != key {
                    at = (at + 1) & (slots.len() - 1);
                }
                // The second colouring of a symmetric table is the first.
                if slots[at].key == 0 {
                    slots[at] = Slot {
                        key,
                        entry: number,
                        black_is_strong: strong == Color::Black,
                    };
                }
            }
        }
        Self {
            entries,
            slots: slots.into_boxed_slice(),
            max_men,
            damaged: Mutex::new(damaged),
        }
    }

    /// The men of the largest win-draw-loss table found, 0 without tables.
    #[inline(always)]
    pub fn max_men(&self) -> usize {
        self.max_men
    }

    /// How many win-draw-loss files and how many distance files were found.
    pub fn file_counts(&self) -> (usize, usize) {
        let count = |kind| {
            let files = self.entries.iter().map(|entry| entry.file(kind));
            files.filter(|file| file.path.is_some()).count()
        };
        (count(Kind::Wdl), count(Kind::Dtz))
    }

    /// Names every damaged file met since the last call, with what is wrong
    /// with it.
    pub fn take_damaged(&self) -> Vec<String> {
        let mut damaged = self.damaged.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::take(&mut damaged)
    }

    /// The entry for a material key, and whether Black has the men of its
    /// first side.
    #[inline]
    fn find(&self, key: u64) -> Option<(&Entry, bool)> {
        let mut at = home_slot(key, self.slots.len());
        loop {
            let slot = &self.slots[at];
            if slot.key == key {
                return Some((&self.entries[slot.entry], slot.black_is_strong));
            }
            if slot.key == 0 {
                return None;
            }
            at = (at + 1) & (self.slots.len() - 1);
        }
    }

    /// The entry's table of `kind`, opened if no probe has needed it yet.
    #[inline]
    fn table<'a>(&self, entry: &'a Entry, kind: Kind) -> Option<&'a OpenTable> {
        let file = entry.file(kind);
        let opened = file.opened.get_or_init(|| self.open_table(entry, kind));
        opened.as_ref()
    }

    #[cold]
    fn open_table(&self, entry: &Entry, kind: Kind) -> Option<OpenTable> {
        let path = entry.file(kind).path.as_deref()?;
        let opened = Mapping::open(path)
            .map_err(|error| error.to_string())
            .and_then(|data| {
                let table = Table::parse(&data, &entry.men, kind).map_err(|e| e.to_string())?;
                Ok(OpenTable { data, table })
            });
        match opened {
            Ok(table) => Some(table),
            Err(reason) => {
                let mut damaged = self.damaged.lock().unwrap_or_else(PoisonError::into_inner);
                damaged.push(complaint(path, &reason));
                None
            }
        }
    }
}

impl Entry {
    #[inline(always)]
    const fn file(&self, kind: Kind) -> &TableFile {
        match kind {
            Kind::Wdl => &self.wdl,
            Kind::Dtz => &self.dtz,
        }
    }

    const fn file_mut(&mut self, kind: Kind) -> &mut TableFile {
        match kind {
            Kind::Wdl => &mut self.wdl,
            Kind::Dtz => &mut self.dtz,
        }
    }
}

/// Where the search for `key` begins among `slots` slots, a power of two.
#[inline(always)]
const fn home_slot(key: u64, slots: usize) -> usize {
    // The counts sit in a few bits of the key, which the product spreads.
    let spread = key.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
    infra::index(spread) & (slots - 1)
}

/// The men and the kind of table a file's name announces.
fn named_table(path: &Path) -> Option<(Men, Kind)> {
    let extension = path.extension().and_then(OsStr::to_str)?;
    let kind = [Kind::Wdl, Kind::Dtz]
        .into_iter()
        .find(|kind| extension.eq_ignore_ascii_case(kind.extension()))?;
    let men = Men::parse(path.file_stem().and_then(OsStr::to_str)?)?;
    Some((men, kind))
}

fn complaint(path: &Path, reason: &str) -> String {
    format!("{} cannot be used: {reason}", path.display())
}

#[cfg(test)]
mod tests;
