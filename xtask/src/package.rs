//! `cargo xtask package --binary <file> --out <dir>` and
//! `cargo xtask unpack <archive> <dir>`
//!
//! A release asset is an archive, not a bare executable: one folder named
//! after the binary (`rarog-<name>-<os>-<arch>/`) holding the binary, the
//! engine's licence, Fathom's, the README and the changelog. Windows gets a
//! `.zip`; Linux and macOS a `.tar.gz`, which keeps the executable bit. The
//! archive is made by the system's `tar`, so xtask carries no archive code and
//! no dependency; Windows ships bsdtar, which writes zip. The release workflow
//! packages each binary on the runner that built it, takes it back out with
//! `unpack` and runs its checks on that copy, so what is checked is what a
//! user extracts.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

/// The files beside the binary: where each is read from (relative to the
/// repository root) and the name it takes in the archive.
const COMPANIONS: [(&str, &str); 4] = [
    ("LICENSE", "LICENSE"),
    ("vendor/fathom/LICENSE", "LICENSE-Fathom"),
    ("README.md", "README.md"),
    ("CHANGELOG.md", "CHANGELOG.md"),
];

/// One file in an archive, as `tar -tvf` lists it.
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// The full path inside the archive, `/`-separated.
    pub path: String,
    pub executable: bool,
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

/// The tar that handles the archive. A zip on Windows needs the bsdtar Windows
/// ships, by its full path: the first `tar` on a PATH may be GNU tar, which
/// cannot write zip. Everything else is the `tar` on the PATH.
fn tar_for(archive: &Path) -> PathBuf {
    if cfg!(windows) && is_zip(archive) {
        let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
        Path::new(&root).join("System32").join("tar.exe")
    } else {
        PathBuf::from("tar")
    }
}

/// Runs `tar` with `args` in `cwd` and returns its stdout. A tool that is
/// missing or exits non-zero is an error naming the command, never a fallback.
/// Archives are named relative to `cwd`: a GNU tar on Windows reads `C:\x` as
/// a host.
fn run_tar(tar: &Path, cwd: &Path, args: &[&str], env: &[(&str, &str)]) -> Result<String> {
    let shown = format!("{} {}", tar.display(), args.join(" "));
    let output = Command::new(tar)
        .args(args)
        .envs(env.iter().copied())
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("cannot run `{shown}`: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`{shown}` failed in {} ({}): {}",
            cwd.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn file_name(path: &Path) -> Result<&str> {
    path.file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("`{}` has no file name", path.display()))
}

/// The directory holding `path`, absolute, so a child's working directory
/// can be it.
fn parent_of(path: &Path) -> Result<PathBuf> {
    let absolute = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    absolute
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| format!("`{}` has no parent folder", path.display()))
}

/// Stages the folder in `out`, archives it with tar, reads the archive back
/// with the same tar and refuses it unless it holds exactly the folder's five
/// files. Returns its path and listing.
pub fn package(binary: &Path, root: &Path, out: &Path) -> Result<(PathBuf, Vec<Entry>)> {
    let binary_name = file_name(binary)?;
    let (folder, archive_name) = archive_names(binary_name)?;
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let out = std::path::absolute(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let stage = out.join(&folder);
    if stage.exists() {
        return Err(format!("{} already exists", stage.display()));
    }
    let archive = out.join(&archive_name);
    let result = stage_and_archive(binary, binary_name, root, &stage, &out, &folder, &archive);
    let cleanup = fs::remove_dir_all(&stage);
    if let Err(err) = result {
        // Best effort: the original error is the one to report.
        let _ = fs::remove_file(&archive);
        return Err(err);
    }
    // The workflow uploads everything in `out`, so a stage left behind would
    // ship.
    cleanup.map_err(|e| format!("cannot remove the staging folder {}: {e}", stage.display()))?;
    let entries = list(&archive)?;
    let mut expected: Vec<String> = COMPANIONS
        .iter()
        .map(|(_, name)| format!("{folder}/{name}"))
        .chain([format!("{folder}/{binary_name}")])
        .collect();
    let mut found: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
    expected.sort();
    found.sort();
    if found != expected {
        let _ = fs::remove_file(&archive);
        return Err(format!(
            "{} holds {found:?}, expected {expected:?}",
            archive.display()
        ));
    }
    // A tar keeps the mode the stage gave it; Windows has no mode to give, and
    // only a zip is made there.
    if cfg!(unix) && !is_zip(&archive) {
        let binary_path = format!("{folder}/{binary_name}");
        let runnable = entries
            .iter()
            .any(|e| e.path == binary_path && e.executable);
        if !runnable {
            let _ = fs::remove_file(&archive);
            return Err(format!(
                "the binary in {} is not executable",
                archive.display()
            ));
        }
    }
    Ok((archive, entries))
}

fn stage_and_archive(
    binary: &Path,
    binary_name: &str,
    root: &Path,
    stage: &Path,
    out: &Path,
    folder: &str,
    archive: &Path,
) -> Result<()> {
    fs::create_dir(stage).map_err(|e| format!("{}: {e}", stage.display()))?;
    let copy = |from: &Path, name: &str| {
        let to = stage.join(name);
        fs::copy(from, &to).map_err(|e| format!("{} to {}: {e}", from.display(), to.display()))
    };
    copy(binary, binary_name)?;
    for (source, name) in COMPANIONS {
        copy(&root.join(source), name)?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let path = stage.join(binary_name);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let name = file_name(archive)?;
    let args: &[&str] = if is_zip(archive) {
        &["-a", "-c", "-f", name, folder]
    } else {
        &["-czf", name, folder]
    };
    // Apple's tar adds `._name` entries for files with extended attributes
    // unless told not to; the archive must hold exactly the five files.
    run_tar(&tar_for(archive), out, args, &[("COPYFILE_DISABLE", "1")])?;
    Ok(())
}

/// Every file an archive holds, as the tar that reads it lists it; a
/// directory entry is not listed.
pub fn list(archive: &Path) -> Result<Vec<Entry>> {
    let name = file_name(archive)?;
    let listing = run_tar(
        &tar_for(archive),
        &parent_of(archive)?,
        &["-tvf", name],
        &[],
    )?;
    let mut entries = Vec::new();
    for line in listing.lines().filter(|l| !l.trim().is_empty()) {
        let mode = line.split_whitespace().next().unwrap_or("");
        let path = line.split_whitespace().last().unwrap_or("");
        if mode.starts_with('d') || path.ends_with('/') {
            continue;
        }
        entries.push(Entry {
            path: path.to_string(),
            executable: mode.as_bytes().get(3) == Some(&b'x'),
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
    let name = file_name(archive)?;
    let dest = std::path::absolute(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let dest = dest.to_string_lossy();
    let args: &[&str] = if is_zip(archive) {
        &["-x", "-f", name, "-C", &dest]
    } else {
        &["-xzf", name, "-C", &dest]
    };
    run_tar(&tar_for(archive), &parent_of(archive)?, args, &[]).map(|_| ())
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
    fn a_linux_asset_is_a_tar_gz_with_one_folder_and_the_binary() {
        let (scratch, binary) = tree("rarog-2.8.0-linux-x64");
        let out = scratch.0.join("out");
        let (archive, entries) = package(&binary, &scratch.0, &out).unwrap();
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
        // The stage is gone: the folder holds only the archive.
        assert_eq!(fs::read_dir(&out).unwrap().count(), 1);
        // Windows has no mode to stage, so the bit is checked where there is one.
        #[cfg(unix)]
        for entry in &entries {
            assert_eq!(entry.executable, entry.path == format!("{dir}/{dir}"));
        }
    }

    #[test]
    fn a_windows_asset_is_a_zip_with_one_folder_and_the_exe_inside() {
        let (scratch, binary) = tree("rarog-2.8.0-windows-arm64.exe");
        let (archive, entries) = package(&binary, &scratch.0, &scratch.0.join("out")).unwrap();
        assert_eq!(
            archive.file_name().unwrap(),
            "rarog-2.8.0-windows-arm64.zip"
        );
        assert_eq!(
            sorted_paths(&entries),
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
    fn the_unpacked_tar_binary_is_executable() {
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
        let out = scratch.0.join("out");
        let err = package(&binary, &scratch.0, &out).unwrap_err();
        assert!(err.contains("LICENSE"), "{err}");
        // Nothing half-made is left behind.
        assert_eq!(fs::read_dir(&out).unwrap().count(), 0);

        let (scratch, binary) = tree("basilisk-1.0.0-linux-x64");
        assert!(package(&binary, &scratch.0, &scratch.0.join("out")).is_err());
        let (scratch, binary) = tree("rarog-");
        assert!(package(&binary, &scratch.0, &scratch.0.join("out")).is_err());
    }

    #[test]
    fn a_file_that_is_not_an_archive_names_the_command_that_refused_it() {
        let scratch = Scratch::new();
        for name in [
            "rarog-2.8.0-linux-x64.tar.gz",
            "rarog-2.8.0-windows-x64.zip",
        ] {
            let fake = scratch.0.join(name);
            fs::write(&fake, b"plain text").unwrap();
            let err = unpack(&fake, &scratch.0.join(format!("unpacked-{name}"))).unwrap_err();
            assert!(err.contains("tar") && err.contains(name), "{err}");
        }
    }
}
