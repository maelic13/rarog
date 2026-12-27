use super::*;

use crate::board::Board;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/syzygy");

/// A folder of its own for one test, gone when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("rarog-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("create a folder");
        Self(folder)
    }

    fn write(&self, name: &str, contents: &[u8]) {
        std::fs::write(self.0.join(name), contents).expect("write a file");
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(FIXTURE).join(name)).expect("a committed table")
}

fn paths(folders: &[&Folder]) -> String {
    std::env::join_paths(folders.iter().map(|folder| &folder.0))
        .expect("folders to join")
        .into_string()
        .expect("Unicode paths")
}

/// The table of `kind` for a table name, opened.
fn table<'a>(tables: &'a Tablebases, name: &str, kind: Kind) -> Option<&'a OpenTable> {
    let men = Men::parse(name).expect("a table's name");
    let (entry, _) = tables.find(men.material(Color::White).key())?;
    tables.table(entry, kind)
}

#[test]
fn a_mapping_is_the_files_bytes() {
    let path = Path::new(FIXTURE).join("KPvK.rtbw");
    let mapping = Mapping::open(&path).expect("map a committed table");
    assert!(*mapping == fixture("KPvK.rtbw"));
    assert!(Mapping::open(Path::new(FIXTURE)).is_err(), "a folder");
    assert!(Mapping::open(&path.with_extension("none")).is_err());
}

/// Only files that can be tables count, each once and from the first folder
/// that has it; one of a wrong length is named.
#[test]
fn the_folders_of_a_path_are_searched_in_order() {
    let (first, second) = (Folder::new("tables-1"), Folder::new("tables-2"));
    first.write("KQvK.rtbw", &fixture("KQvK.rtbw"));
    first.write("KQvK.rtbz", &fixture("KQvK.rtbz"));
    first.write("KRvK.rtbz", &fixture("KRvK.rtbz")[..100]);
    first.write("README.txt", b"no table");
    first.write("KvKQ.rtbw", &fixture("KQvK.rtbw"));
    second.write("KQvK.rtbw", &[0; 80]);
    second.write("KRvKR.RTBW", &fixture("KRvKR.rtbw"));

    let tables = Tablebases::open(&paths(&[&first, &second]));
    assert_eq!(tables.file_counts(), (2, 1));
    assert_eq!(tables.max_men(), 4);
    let damaged = tables.take_damaged();
    assert_eq!(damaged.len(), 1, "{damaged:?}");
    assert!(damaged[0].contains("KRvK.rtbz"), "{damaged:?}");

    assert!(
        table(&tables, "KQvK", Kind::Wdl).is_some(),
        "the first folder's"
    );
    assert!(table(&tables, "KQvK", Kind::Dtz).is_some());
    assert!(table(&tables, "KRvKR", Kind::Wdl).is_some());
    assert!(table(&tables, "KRvKR", Kind::Dtz).is_none());
    assert!(table(&tables, "KRvK", Kind::Wdl).is_none());
    assert!(
        tables.take_damaged().is_empty(),
        "a missing file is no damage"
    );

    for nothing in ["", "bad\0path", "/no/such/folder"] {
        let none = Tablebases::open(nothing);
        assert_eq!((none.file_counts(), none.max_men()), ((0, 0), 0));
        assert!(table(&none, "KQvK", Kind::Wdl).is_none());
    }
}

/// A damaged file is found out when it is opened, named once and never used.
#[test]
fn a_damaged_file_is_named_once() {
    let folder = Folder::new("tables-damaged");
    let mut damaged = fixture("KQvK.rtbw");
    damaged[0] ^= 1;
    folder.write("KQvK.rtbw", &damaged);
    folder.write("KRvK.rtbw", &fixture("KQvK.rtbw"));
    let tables = Tablebases::open(&paths(&[&folder]));
    assert!(tables.take_damaged().is_empty(), "nothing is opened yet");
    for _ in 0..2 {
        assert!(table(&tables, "KQvK", Kind::Wdl).is_none());
        assert!(table(&tables, "KRvK", Kind::Wdl).is_none());
    }
    let named = tables.take_damaged();
    assert_eq!(named.len(), 2, "{named:?}");
    assert!(named[0].contains("KQvK.rtbw") && named[1].contains("KRvK.rtbw"));
    assert!(tables.take_damaged().is_empty());
}

/// The stored value is the side to move's, whichever colour has the stronger
/// side.
#[test]
fn a_stored_value_is_the_side_to_moves() {
    let tables = Tablebases::open(FIXTURE);
    for (fen, expected) in [
        ("8/8/8/3k4/8/8/4K2R/8 w - - 0 1", 2),
        ("8/8/8/3k4/8/8/4K2R/8 b - - 0 1", -2),
        ("8/4k2r/8/8/3K4/8/8/8 b - - 0 1", 2),
        ("8/4k2r/8/8/3K4/8/8/8 w - - 0 1", -2),
        ("8/8/k7/8/P7/8/8/K7 b - - 0 1", 0),
        ("k7/8/8/8/K7/P7/8/8 w - - 0 1", 0),
        ("8/1P1k4/8/8/8/8/8/K7 w - - 0 1", 2),
    ] {
        let board = Board::from_fen(fen).expect("valid FEN");
        let (entry, black_is_strong) = tables.find(board.material().key()).expect("a table");
        let open = tables.table(entry, Kind::Wdl).expect("a sound table");
        let stored = open.table.wdl(&open.data, &board, black_is_strong);
        assert_eq!(stored, Some(expected), "{fen}");
    }
}

/// No sound file is refused: every file under the path opens. The checks at
/// opening are strict, and only real tables can show one to be too strict.
#[test]
#[ignore = "needs RAROG_SYZYGY_PATH"]
fn every_table_of_a_real_set_opens() {
    let path = std::env::var("RAROG_SYZYGY_PATH").expect("RAROG_SYZYGY_PATH");
    let tables = Tablebases::open(&path);
    let mut opened = (0, 0);
    for entry in &tables.entries {
        opened.0 += usize::from(tables.table(entry, Kind::Wdl).is_some());
        opened.1 += usize::from(tables.table(entry, Kind::Dtz).is_some());
    }
    assert_eq!(tables.take_damaged(), Vec::<String>::new());
    assert_eq!(opened, tables.file_counts());
    assert!(opened.0 > 0, "no tables at {path}");
    println!("{} WDL and {} DTZ files opened", opened.0, opened.1);
}
