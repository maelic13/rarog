//! `cargo xtask package --binary <file> --out <dir>` and
//! `cargo xtask unpack <archive> <dir>`
//!
//! A release asset is an archive, not a bare executable: one folder named
//! after the binary (`rarog-<name>-<os>-<arch>/`) holding the binary, the
//! engine's licence, Fathom's, the README and the changelog. Windows gets a
//! `.zip`; Linux and macOS a `.tar.gz`, which keeps the executable bit. The
//! release workflow packages each binary on the runner that built it, takes it
//! back out with `unpack` and runs its checks on that copy, so what is
//! checked is what a user extracts.
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

type Result<T> = std::result::Result<T, String>;

/// The files beside the binary: where each is read from (relative to the
/// repository root) and the name it takes in the archive.
const COMPANIONS: [(&str, &str); 4] = [
    ("LICENSE", "LICENSE"),
    ("vendor/fathom/LICENSE", "LICENSE-Fathom"),
    ("README.md", "README.md"),
    ("CHANGELOG.md", "CHANGELOG.md"),
];

const EXECUTABLE: u32 = 0o755;
const PLAIN: u32 = 0o644;

/// One file in an archive, as a reader sees it.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// The full path inside the archive, `/`-separated.
    pub path: String,
    pub executable: bool,
    pub size: u64,
}

/// The archive's kind follows its extension.
fn is_zip(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "zip")
}

/// The folder an asset's archive holds, and the archive's file name:
/// `rarog-2.8.0-windows-x64.exe` is `rarog-2.8.0-windows-x64` in `….zip`,
/// `rarog-2.8.0-linux-x64` is the same in `….tar.gz`.
fn archive_names(binary_name: &str) -> Result<(String, String)> {
    let folder = binary_name.strip_suffix(".exe").unwrap_or(binary_name);
    if !folder.starts_with("rarog-") || folder.len() <= "rarog-".len() {
        return Err(format!(
            "`{binary_name}` is not a release asset name (rarog-<name>-<os>-<arch>[.exe])"
        ));
    }
    let ext = if binary_name.ends_with(".exe") {
        "zip"
    } else {
        "tar.gz"
    };
    Ok((folder.to_string(), format!("{folder}.{ext}")))
}

/// Writes the archive for `binary` into `out`, reads it back and refuses it
/// unless it holds exactly the folder and its five files. Returns its path
/// and listing.
pub fn package(binary: &Path, root: &Path, out: &Path) -> Result<(PathBuf, Vec<Entry>)> {
    let binary_name = binary
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("`{}` has no file name", binary.display()))?;
    let (folder, archive_name) = archive_names(binary_name)?;
    let mut files: Vec<(Vec<u8>, String, u32)> =
        vec![(read(binary)?, binary_name.to_string(), EXECUTABLE)];
    for (source, name) in COMPANIONS {
        files.push((read(&root.join(source))?, name.to_string(), PLAIN));
    }
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let archive = out.join(&archive_name);
    let file = File::create(&archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    let mtime = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    if is_zip(&archive) {
        write_zip(file, &folder, &files)?;
    } else {
        write_tar_gz(file, &folder, &files, mtime)?;
    }
    let entries = list(&archive)?;
    let mut expected: Vec<String> = files
        .iter()
        .map(|(_, name, _)| format!("{folder}/{name}"))
        .collect();
    let mut found: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
    expected.sort();
    found.sort();
    if found != expected {
        return Err(format!(
            "{} holds {found:?}, expected {expected:?}",
            archive.display()
        ));
    }
    Ok((archive, entries))
}

fn read(path: &Path) -> Result<Vec<u8>> {
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write_tar_gz(
    file: File,
    folder: &str,
    files: &[(Vec<u8>, String, u32)],
    mtime: u64,
) -> Result<()> {
    let err = |e: io::Error| format!("tar.gz: {e}");
    let mut builder = tar::Builder::new(GzEncoder::new(file, Compression::best()));
    for (bytes, name, mode) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes.len() as u64);
        header.set_mode(*mode);
        header.set_mtime(mtime);
        builder
            .append_data(&mut header, format!("{folder}/{name}"), bytes.as_slice())
            .map_err(err)?;
    }
    builder
        .into_inner()
        .map_err(err)?
        .finish()
        .map_err(err)?
        .flush()
        .map_err(err)
}

fn write_zip(file: File, folder: &str, files: &[(Vec<u8>, String, u32)]) -> Result<()> {
    let err = |e: zip::result::ZipError| format!("zip: {e}");
    let mut writer = zip::ZipWriter::new(file);
    for (bytes, name, mode) in files {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .unix_permissions(*mode);
        writer
            .start_file(format!("{folder}/{name}"), options)
            .map_err(err)?;
        writer.write_all(bytes).map_err(|e| format!("zip: {e}"))?;
    }
    writer.finish().map_err(err)?;
    Ok(())
}

/// Every file an archive holds, in archive order. A directory entry is not
/// listed.
pub fn list(archive: &Path) -> Result<Vec<Entry>> {
    let file = File::open(archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    if is_zip(archive) {
        let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("zip: {e}"))?;
        let mut entries = Vec::new();
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| format!("zip: {e}"))?;
            if entry.is_dir() {
                continue;
            }
            entries.push(Entry {
                path: entry.name().to_string(),
                executable: entry.unix_mode().is_some_and(|m| m & 0o111 != 0),
                size: entry.size(),
            });
        }
        return Ok(entries);
    }
    let mut tar = tar::Archive::new(GzDecoder::new(file));
    let mut entries = Vec::new();
    for entry in tar.entries().map_err(|e| format!("tar.gz: {e}"))? {
        let mut entry = entry.map_err(|e| format!("tar.gz: {e}"))?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry
            .path()
            .map_err(|e| format!("tar.gz: {e}"))?
            .to_string_lossy()
            .replace('\\', "/");
        let mode = entry.header().mode().map_err(|e| format!("tar.gz: {e}"))?;
        // Drain the entry so the stream's own size and checksum checks run.
        io::copy(&mut entry, &mut io::sink()).map_err(|e| format!("tar.gz: {e}"))?;
        entries.push(Entry {
            path,
            executable: mode & 0o111 != 0,
            size: entry.header().size().unwrap_or(0),
        });
    }
    Ok(entries)
}

/// Extracts an archive into `dest`, which must not hold files already: the
/// caller then runs the binary the archive carried, not a stale copy.
pub fn unpack(archive: &Path, dest: &Path) -> Result<()> {
    if dest.exists() && fs::read_dir(dest).is_ok_and(|mut d| d.next().is_some()) {
        return Err(format!("{} is not empty", dest.display()));
    }
    fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let mut file = File::open(archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    if is_zip(archive) {
        let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("zip: {e}"))?;
        return zip.extract(dest).map_err(|e| format!("zip: {e}"));
    }
    // A short read of the magic number would otherwise surface as a gzip error
    // on the first entry; name the likely mistake.
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic)
        .map_err(|e| format!("{}: {e}", archive.display()))?;
    if magic != [0x1f, 0x8b] {
        return Err(format!("{} is not a gzip file", archive.display()));
    }
    let file = File::open(archive).map_err(|e| format!("{}: {e}", archive.display()))?;
    tar::Archive::new(GzDecoder::new(file))
        .unpack(dest)
        .map_err(|e| format!("tar.gz: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A scratch directory, removed on drop.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "xtask-package-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// A repository root holding the four companion files, each with its own
    /// content, and a dummy binary beside it.
    fn tree(binary_name: &str) -> (Scratch, PathBuf) {
        let scratch = Scratch::new();
        for (source, _) in COMPANIONS {
            let path = scratch.0.join(source);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, format!("contents of {source}\n")).unwrap();
        }
        let binary = scratch.0.join(binary_name);
        fs::write(&binary, b"not an engine, but a binary").unwrap();
        (scratch, binary)
    }

    fn sorted_paths(entries: &[Entry]) -> Vec<&str> {
        let mut paths: Vec<&str> = entries.iter().map(|e| e.path.as_str()).collect();
        paths.sort_unstable();
        paths
    }

    #[test]
    fn a_linux_asset_is_a_tar_gz_with_one_folder_and_an_executable_binary() {
        let (scratch, binary) = tree("rarog-2.8.0-linux-x64");
        let (archive, entries) = package(&binary, &scratch.0, &scratch.0.join("out")).unwrap();
        assert_eq!(archive.file_name().unwrap(), "rarog-2.8.0-linux-x64.tar.gz");
        let dir = "rarog-2.8.0-linux-x64";
        assert_eq!(
            sorted_paths(&entries),
            [
                format!("{dir}/CHANGELOG.md"),
                format!("{dir}/LICENSE"),
                format!("{dir}/LICENSE-Fathom"),
                format!("{dir}/README.md"),
                format!("{dir}/{dir}"),
            ]
        );
        for entry in &entries {
            assert_eq!(
                entry.executable,
                entry.path == format!("{dir}/{dir}"),
                "{}",
                entry.path
            );
        }
        // An independent reader sees the same: the bit is in the tar header.
        let mut tar = tar::Archive::new(GzDecoder::new(File::open(&archive).unwrap()));
        let binary_mode = tar
            .entries()
            .unwrap()
            .map(|e| e.unwrap())
            .find(|e| e.path().unwrap().ends_with(dir))
            .map(|e| e.header().mode().unwrap())
            .unwrap();
        assert_eq!(binary_mode & 0o777, 0o755);
    }

    #[test]
    fn a_windows_asset_is_a_zip_with_one_folder_and_the_exe_inside() {
        let (scratch, binary) = tree("rarog-2.8.0-windows-arm64.exe");
        let (archive, entries) = package(&binary, &scratch.0, &scratch.0.join("out")).unwrap();
        assert_eq!(
            archive.file_name().unwrap(),
            "rarog-2.8.0-windows-arm64.zip"
        );
        let dir = "rarog-2.8.0-windows-arm64";
        assert_eq!(entries.len(), 5);
        assert!(
            entries
                .iter()
                .all(|e| e.path.starts_with(&format!("{dir}/")))
        );
        assert!(
            entries
                .iter()
                .any(|e| e.path == format!("{dir}/{dir}.exe") && e.size == 27)
        );
        let zip = zip::ZipArchive::new(File::open(&archive).unwrap()).unwrap();
        let mut names: Vec<&str> = zip.file_names().collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "rarog-2.8.0-windows-arm64/CHANGELOG.md",
                "rarog-2.8.0-windows-arm64/LICENSE",
                "rarog-2.8.0-windows-arm64/LICENSE-Fathom",
                "rarog-2.8.0-windows-arm64/README.md",
                "rarog-2.8.0-windows-arm64/rarog-2.8.0-windows-arm64.exe",
            ]
        );
    }

    #[test]
    fn unpacking_returns_every_file_byte_for_byte() {
        for name in ["rarog-2.8.0-macos-arm64", "rarog-2.8.0-windows-x64.exe"] {
            let (scratch, binary) = tree(name);
            let (archive, _) = package(&binary, &scratch.0, &scratch.0.join("out")).unwrap();
            let dest = scratch.0.join("unpacked");
            unpack(&archive, &dest).unwrap();
            let dir = dest.join(name.strip_suffix(".exe").unwrap_or(name));
            assert_eq!(
                fs::read(dir.join(name)).unwrap(),
                fs::read(&binary).unwrap()
            );
            for (source, shipped) in COMPANIONS {
                assert_eq!(
                    fs::read(dir.join(shipped)).unwrap(),
                    fs::read(scratch.0.join(source)).unwrap(),
                    "{name}: {shipped}"
                );
            }
            // A second unpack into the same folder would mix two builds.
            assert!(unpack(&archive, &dest).is_err());
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_unpacked_tar_binary_runs() {
        use std::os::unix::fs::PermissionsExt;
        let (scratch, binary) = tree("rarog-2.8.0-linux-arm64");
        let (archive, _) = package(&binary, &scratch.0, &scratch.0.join("out")).unwrap();
        let dest = scratch.0.join("unpacked");
        unpack(&archive, &dest).unwrap();
        let mode = fs::metadata(dest.join("rarog-2.8.0-linux-arm64/rarog-2.8.0-linux-arm64"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o111, 0o111);
    }

    #[test]
    fn a_missing_companion_or_a_foreign_name_is_refused() {
        let (scratch, binary) = tree("rarog-2.8.0-linux-x64");
        fs::remove_file(scratch.0.join("vendor/fathom/LICENSE")).unwrap();
        let err = package(&binary, &scratch.0, &scratch.0.join("out")).unwrap_err();
        assert!(err.contains("LICENSE"), "{err}");

        let (scratch, binary) = tree("basilisk-1.0.0-linux-x64");
        assert!(package(&binary, &scratch.0, &scratch.0.join("out")).is_err());
        let (scratch, binary) = tree("rarog-");
        assert!(package(&binary, &scratch.0, &scratch.0.join("out")).is_err());
    }

    #[test]
    fn a_file_that_is_not_gzip_is_not_unpacked() {
        let scratch = Scratch::new();
        let fake = scratch.0.join("rarog-2.8.0-linux-x64.tar.gz");
        fs::write(&fake, b"plain text").unwrap();
        assert!(unpack(&fake, &scratch.0.join("unpacked")).is_err());
    }
}
