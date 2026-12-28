#[path = "src/build_name.rs"]
mod build_name;
#[path = "src/eval/endgame/kpk_generate.rs"]
mod kpk_generate;
#[path = "src/eval/network/file.rs"]
#[expect(dead_code, reason = "the engine's loader reads the rest")]
mod network_file;

use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(rarog_pext)");
    write_kpk_bitbase();
    write_network();

    let rustflags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    let pgo = rustflags.contains("profile-generate") || rustflags.contains("profile-use");
    name_the_build(&rustflags, pgo);
}

/// The KPK bitbase, for `kpk.rs` to include: generated here, the engine
/// neither builds it at run time nor carries the generator.
fn write_kpk_bitbase() {
    write_generated("kpk.bin", &kpk_generate::bitbase());
}

/// The variable that names the network file a build embeds.
const NETWORK_VARIABLE: &str = "RAROG_EVALFILE";
/// The width of the networks a build without one can load.
const DEFAULT_WIDTH: usize = 1024;

/// The width of this build's networks and the network it embeds, for
/// `network.rs` to include. The build has the width of the network inside it,
/// and a file the engine would refuse at its start fails the build.
fn write_network() {
    println!("cargo:rerun-if-env-changed={NETWORK_VARIABLE}");
    let path = std::env::var_os(NETWORK_VARIABLE).filter(|path| !path.is_empty());
    let (width, file, layers) = match &path {
        Some(path) => {
            let path = Path::new(path);
            println!("cargo:rerun-if-changed={}", path.display());
            let refused = |err: &dyn std::fmt::Display| -> ! {
                panic!("{NETWORK_VARIABLE}={}: {err}", path.display())
            };
            let file = std::fs::read(path).unwrap_or_else(|err| refused(&err));
            let header = network_file::Header::read(&file).unwrap_or_else(|err| refused(&err));
            let width = usize::try_from(header.width).expect("a 64-bit host");
            network_file::weights(&file, width).unwrap_or_else(|err| refused(&err));
            write_generated("embedded.net", &file);
            let file = r#"Some(include_bytes!(concat!(env!("OUT_DIR"), "/embedded.net")))"#;
            (width, file, embedded_layers())
        }
        None => (DEFAULT_WIDTH, "None", "None".to_string()),
    };
    let source = format!(
        "/// The neurons of each perspective in this build's networks.\n\
         pub const WIDTH: usize = {width};\n\
         const EMBEDDED_FILE: Option<&[u8]> = {file};\n\
         static EMBEDDED_LAYERS: Option<&[Layer<WIDTH>; ROWS]> = {layers};\n"
    );
    write_generated("network_build.rs", source.as_bytes());
}

/// The source of the embedded network's layers, a constant for each: the
/// compiler refuses one that takes it as long as the whole network would.
fn embedded_layers() -> String {
    let layers: String = (0..network_file::ROWS)
        .map(|row| {
            format!("    const {{ Layer::read(file::values(EMBEDDED_FILE.unwrap()), {row}) }},\n")
        })
        .collect();
    format!("Some(&[\n{layers}])")
}

fn write_generated(name: &str, contents: &[u8]) {
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(Path::new(&out).join(name), contents)
        .unwrap_or_else(|err| panic!("write {name}: {err}"));
}

/// Bake the build's name into the engine: `RAROG_VERSION`, which `id name`
/// reports, and `RAROG_BUILD_LABEL`, the tier and kinds the start-up line
/// names. `xtask` names the file from the same rules and checks the built
/// engine reports what the file name says.
fn name_the_build(rustflags: &str, pgo: bool) {
    let package = std::env::var("CARGO_PKG_VERSION").expect("cargo sets CARGO_PKG_VERSION");
    println!("cargo:rerun-if-env-changed={}", build_name::DEV_ID_VARIABLE);
    if build_name::is_development(&package) {
        watch_development_inputs();
    }
    let version =
        build_name::display_version(&package, Path::new(".")).unwrap_or_else(|err| panic!("{err}"));
    println!("cargo:rustc-env=RAROG_VERSION={version}");

    // Every enabled feature, as cargo names it here (`CARGO_FEATURE_<NAME>`).
    let features: Vec<String> = std::env::vars_os()
        .filter_map(|(key, _)| {
            key.to_str()?
                .strip_prefix("CARGO_FEATURE_")
                .map(str::to_lowercase)
        })
        .collect();
    let features: Vec<&str> = features.iter().map(String::as_str).collect();
    let debug = std::env::var("PROFILE").is_ok_and(|profile| profile == "debug");
    let kinds = build_name::kinds(pgo, debug, &features);
    let label = build_name::label(build_tier(rustflags), &kinds);
    println!("cargo:rustc-env=RAROG_BUILD_LABEL={label}");
}

/// The tier these codegen flags build, by `xtask`'s names: `native` in its
/// place for a host-tuned build, and `None` for a portable build on a target
/// without tiers (arm64).
fn build_tier(rustflags: &str) -> Option<&'static str> {
    if rustflags.contains("target-cpu=native") {
        return Some("native");
    }
    if std::env::var("CARGO_CFG_TARGET_ARCH").ok().as_deref() != Some("x86_64") {
        return None;
    }
    // `rarog_pext` first: the PEXT build enables every `avx2` feature too.
    Some(if std::env::var_os("CARGO_CFG_RAROG_PEXT").is_some() {
        "pext"
    } else if target_has_feature("avx2") {
        "avx2"
    } else if target_has_feature("sse4.2") && target_has_feature("popcnt") {
        "sse42"
    } else {
        "base"
    })
}

/// A development build names its commit and whether the tree differs from
/// it, so the build script reruns when either can change: on a new commit or
/// checkout (the HEAD file and its reflog) and on an edit to anything the
/// engine is built from. Naming any path replaces cargo's default of
/// rerunning on every file in the package, so the inputs are all named.
fn watch_development_inputs() {
    for input in ["src", "build.rs", "Cargo.toml", "Cargo.lock"] {
        println!("cargo:rerun-if-changed={input}");
    }
    for git_file in ["HEAD", "logs/HEAD"] {
        let Ok(output) = Command::new("git")
            .args(["rev-parse", "--git-path", git_file])
            .output()
        else {
            return;
        };
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if output.status.success() && Path::new(&path).is_file() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

/// Is `feature` enabled for the target this build is compiling for?
///
/// Cargo computes `CARGO_CFG_TARGET_FEATURE` from the fully resolved codegen
/// flags, so it reflects `-C target-cpu=x86-64-v3` and `-C target-feature=+bmi2`
/// exactly as the engine's own code sees them.
fn target_has_feature(feature: &str) -> bool {
    std::env::var("CARGO_CFG_TARGET_FEATURE")
        .unwrap_or_default()
        .split(',')
        .any(|enabled| enabled == feature)
}
