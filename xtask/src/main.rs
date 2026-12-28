mod package;
mod release;
mod universal;

// The naming rules and the tier ladder are the engine's, compiled here too so
// the file name and the CPU detection cannot drift from what the engine says.
#[path = "../../src/build_name.rs"]
mod build_name;
#[path = "../../src/cpu_tier.rs"]
mod cpu_tier;

use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const RUSTFLAGS_SEPARATOR: &str = "\x1f";
const PGO_TRAINING_TIMEOUT: Duration = Duration::from_secs(20 * 60);

type Result<T> = std::result::Result<T, String>;

/// What a build targets: one x86-64 tier, the universal x86-64 binary that
/// holds every tier, or arm64, which has none.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Arch {
    Base,
    Sse42,
    Avx2,
    Pext,
    Universal,
    Arm64,
}

impl Arch {
    const fn from_tier(tier: cpu_tier::Tier) -> Arch {
        match tier {
            cpu_tier::Tier::Base => Arch::Base,
            cpu_tier::Tier::Sse42 => Arch::Sse42,
            cpu_tier::Tier::Avx2 => Arch::Avx2,
            cpu_tier::Tier::Pext => Arch::Pext,
        }
    }

    const fn tier(self) -> Option<cpu_tier::Tier> {
        match self {
            Arch::Base => Some(cpu_tier::Tier::Base),
            Arch::Sse42 => Some(cpu_tier::Tier::Sse42),
            Arch::Avx2 => Some(cpu_tier::Tier::Avx2),
            Arch::Pext => Some(cpu_tier::Tier::Pext),
            Arch::Universal | Arch::Arm64 => None,
        }
    }
}

/// What a PGO build is for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Purpose {
    /// The binary is the product.
    Binary,
    /// One tier of the universal binary: every function aligned to 64 bytes,
    /// and the post-LTO object and the link line kept for the universal link.
    UniversalTier,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum CommandKind {
    Build,
    VerifyIsa,
}

#[derive(Debug, Clone)]
struct Config {
    command: CommandKind,
    /// Artifact to verify, when `command` is `VerifyIsa`. Defaults to the
    /// dist file for the requested build, PGO or not.
    exe: Option<PathBuf>,
    /// The artifact was built with the TARGET's default `target-cpu` rather
    /// than the tier's — i.e. a plain `cargo build --release`. See
    /// [`tier_features`] for why this cannot be inferred.
    default_cpu: bool,
    arch: Arch,
    /// Tune codegen for the exact host CPU instead of the tier's portable
    /// baseline. It keeps the host's best tier's source path (PEXT or not)
    /// and swaps `-C target-cpu=<baseline>` for `-C target-cpu=native`; the
    /// file names `native` in the tier's place.
    native: bool,
    target: String,
    /// Profile-guided: the default, and what every published build is.
    pgo: bool,
    bench_depth: u16,
    /// Cargo features, each a build kind the file and start-up line name
    /// (`build_name::kinds`). A candidate arm behind a feature is PGO-built
    /// like any other, since a non-PGO arm runs shallower.
    features: Vec<String>,
}

impl Config {
    fn feature_list(&self) -> Vec<&str> {
        self.features.iter().map(String::as_str).collect()
    }

    /// The tier word of the file name and start-up line: the tier, `native`
    /// in its place, or nothing for a portable arm64 build.
    fn tier_word(&self) -> Option<&'static str> {
        if self.native {
            Some("native")
        } else {
            self.arch.tier().map(cpu_tier::Tier::name)
        }
    }

    /// The kinds the build carries: `nopgo`, then its features.
    fn kinds(&self) -> Vec<String> {
        build_name::kinds(self.pgo, false, &self.feature_list())
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let config = parse_args()?;
    ensure_arch_target_pair(config.arch, &config.target)?;
    if config.command == CommandKind::VerifyIsa {
        return verify_isa(&config);
    }
    ensure_rust_target(&config.target)?;
    let version = build_name::display_version(&package_version()?, Path::new("."))?;

    let binary = if config.arch == Arch::Universal {
        universal::build(&config, &version)?
    } else if config.pgo {
        build_with_pgo(&config, Purpose::Binary)?
    } else {
        let target_dir = target_dir("release", config.arch, config.native, &config.target);
        cargo_build(&config, &target_dir, &[], None)?;
        let binary = binary_path(&target_dir, &config.target);
        let map = link_map_path(&config.target, &target_dir);
        check_network_loops(&binary, config.arch, map.as_deref())?;
        binary
    };
    let asset = copy_dist_binary(&binary, &config, &version)?;
    if let Err(err) = check_static_runtime(&asset, &config.target) {
        let _ = fs::remove_file(&asset);
        return Err(err);
    }
    if config.arch == Arch::Universal {
        if let Err(err) = universal::check(&asset, &version) {
            let _ = fs::remove_file(&asset);
            return Err(err);
        }
    } else if host_runs(&config)? {
        let label = build_name::label(config.tier_word(), &config.kinds());
        if let Err(err) = check_reported_name(&asset, &version, &label, None) {
            // A file whose name the engine contradicts must not be picked up.
            let _ = fs::remove_file(&asset);
            return Err(err);
        }
    } else {
        println_flush(format_args!(
            "  note: this host cannot run the build, so the name it reports is unchecked"
        ));
    }
    Ok(())
}

fn parse_args() -> Result<Config> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "build".to_string());
    if command == "help" || command == "--help" || command == "-h" {
        print_usage();
        std::process::exit(0);
    }
    if command == "release-check" {
        let check = parse_release_check(args)?;
        release::run(&check)?;
        std::process::exit(0);
    }
    if command == "package" {
        let (binary, out) = parse_package(args)?;
        let (archive, entries) = package::package(&binary, Path::new("."), &out)?;
        println!("{}", archive.display());
        for entry in entries {
            println!(
                "  {}{}",
                entry.path,
                if entry.executable {
                    "  (executable)"
                } else {
                    ""
                }
            );
        }
        std::process::exit(0);
    }
    if command == "unpack" {
        let archive = args
            .next()
            .ok_or_else(|| "`unpack` needs an archive and a folder".to_string())?;
        let dest = args
            .next()
            .ok_or_else(|| "`unpack` needs an archive and a folder".to_string())?;
        if let Some(extra) = args.next() {
            return Err(format!("`unpack` takes two arguments, got `{extra}` too"));
        }
        package::unpack(Path::new(&archive), Path::new(&dest))?;
        println!("unpacked {archive} into {dest}");
        std::process::exit(0);
    }
    if command == "declared-fingerprint" {
        if let Some(extra) = args.next() {
            return Err(format!(
                "`declared-fingerprint` takes no arguments, got `{extra}`"
            ));
        }
        let plan = std::fs::read_to_string(release::CHECKPOINT_DOC)
            .map_err(|e| format!("{}: {e}", release::CHECKPOINT_DOC))?;
        println!("{}", release::declared_fingerprint(&plan)?);
        std::process::exit(0);
    }
    if command == "version" {
        if let Some(extra) = args.next() {
            return Err(format!("`version` takes no arguments, got `{extra}`"));
        }
        println!(
            "{}",
            build_name::display_version(&package_version()?, Path::new("."))?
        );
        std::process::exit(0);
    }
    let command = match command.as_str() {
        "build" => CommandKind::Build,
        "verify-isa" => CommandKind::VerifyIsa,
        other => {
            return Err(format!(
                "unknown command `{other}`; expected `build`, `verify-isa`, `version`, \
                 `release-check`, `declared-fingerprint`, `package` or `unpack`. \
                 Run `cargo xtask help`."
            ));
        }
    };

    let mut request: Option<Request> = None;
    let mut target: Option<String> = None;
    let mut exe: Option<PathBuf> = None;
    let mut pgo = true;
    let mut default_cpu = false;
    let mut bench_depth = 13u16;
    let mut features = Vec::new();

    while let Some(arg) = args.next() {
        let mut value = |name: &str| -> Result<String> {
            args.next()
                .ok_or_else(|| format!("`{name}` requires a value"))
        };
        let mut ask = |wanted: Request| -> Result<()> {
            if request.replace(wanted).is_some() {
                return Err(
                    "`--tier`, `--native` and `--universal` exclude one another".to_string()
                );
            }
            Ok(())
        };
        match arg.as_str() {
            // The default; spelled out for symmetry with `--universal`.
            "--release" => {}
            "--tier" => ask(Request::Tier(parse_tier(&value("--tier")?)?))?,
            "--universal" => ask(Request::Universal)?,
            "--native" => ask(Request::Native)?,
            "--features" => features = parse_features(&value("--features")?)?,
            "--target" | "-t" => target = Some(value("--target")?),
            "--exe" => exe = Some(PathBuf::from(value("--exe")?)),
            "--default-cpu" => default_cpu = true,
            "--nopgo" => pgo = false,
            "--bench-depth" => {
                let depth = value("--bench-depth")?;
                bench_depth = depth
                    .parse::<u16>()
                    .map_err(|_| format!("invalid bench depth `{depth}`"))?;
            }
            "--arch" | "-a" => {
                return Err(
                    "`--arch` is gone: `--tier base|sse42|avx2|pext` picks an x86-64 tier, \
                     the default is this host's best, and an arm64 build follows its `--target`"
                        .to_string(),
                );
            }
            "--pgo" => {
                return Err("PGO is the default now; `--nopgo` turns it off".to_string());
            }
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }

    let host = host_triple()?;
    let target = target.unwrap_or_else(|| host.clone());
    let request = request.unwrap_or(Request::Best);
    let arch = resolve_arch(request, &target, &host)?;
    if arch == Arch::Universal && command == CommandKind::Build && (!pgo || !features.is_empty()) {
        return Err(
            "the universal binary is the release build: PGO, with the default features".to_string(),
        );
    }
    let config = Config {
        command,
        exe,
        default_cpu,
        arch,
        native: request == Request::Native,
        target,
        pgo,
        bench_depth,
        features,
    };
    if config.command == CommandKind::Build && config.pgo {
        ensure_host_trains(&config, &host)?;
    }
    Ok(config)
}

/// What the command line asks for.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Request {
    /// The host's best tier, or arm64 on an aarch64 target.
    Best,
    /// One x86-64 tier.
    Tier(cpu_tier::Tier),
    /// The host's best tier, tuned for this exact CPU.
    Native,
    /// The universal x86-64 binary.
    Universal,
}

/// The build a request names on `target`.
fn resolve_arch(request: Request, target: &str, host: &str) -> Result<Arch> {
    if request == Request::Native && target != host {
        return Err(format!(
            "`--native` builds for this host, so it cannot target `{target}` from `{host}`"
        ));
    }
    if target.starts_with("aarch64-") {
        return match request {
            Request::Tier(tier) => Err(format!(
                "`--tier {}` is an x86-64 tier; an aarch64 target has none",
                tier.name()
            )),
            Request::Universal => {
                Err("the universal binary is x86-64; an aarch64 target has no tiers".to_string())
            }
            Request::Best | Request::Native => Ok(Arch::Arm64),
        };
    }
    if !target.starts_with("x86_64-") {
        return Err(format!("unsupported target `{target}`"));
    }
    match request {
        Request::Tier(tier) => Ok(Arch::from_tier(tier)),
        Request::Universal => Ok(Arch::Universal),
        Request::Best | Request::Native if target != host => Err(format!(
            "a build for `{target}` from `{host}` names its `--tier`: this host's CPU says \
             nothing about the target's"
        )),
        Request::Best | Request::Native => Ok(Arch::from_tier(host_best_tier()?)),
    }
}

/// The fastest tier this host runs.
fn host_best_tier() -> Result<cpu_tier::Tier> {
    let level = cpu_tier::host_level()
        .ok_or("this host is not x86-64, so it has no best x86-64 tier; name a `--tier`")?;
    Ok(cpu_tier::best_tier(level, cpu_tier::host_has_slow_pext()))
}

/// Refuse a PGO build this host cannot train: PGO runs the instrumented
/// build, so the host must run the target and the CPU the tier.
fn ensure_host_trains(config: &Config, host: &str) -> Result<()> {
    if !host_runs_target(&config.target, host) {
        return Err(format!(
            "a PGO build trains by running the engine, so it cannot target `{}` from `{host}`; \
             `--nopgo` builds it without training",
            config.target
        ));
    }
    if host_runs(config)? {
        Ok(())
    } else {
        Err(format!(
            "this CPU cannot run the `{}` tier, and a PGO build trains by running it; \
             `--nopgo` builds it without training",
            arch_arg_name(config.arch)
        ))
    }
}

/// Does `host` run what is built for `target`? Its own target, and on Linux
/// the other C library's too: a static binary brings its own.
fn host_runs_target(target: &str, host: &str) -> bool {
    let linux_arch = |triple: &str| {
        ["-unknown-linux-gnu", "-unknown-linux-musl"]
            .iter()
            .find_map(|system| triple.strip_suffix(system).map(str::to_string))
    };
    target == host || linux_arch(target).is_some_and(|arch| linux_arch(host) == Some(arch))
}

/// Can this host run the build?
fn host_runs(config: &Config) -> Result<bool> {
    if !host_runs_target(&config.target, &host_triple()?) {
        return Ok(false);
    }
    Ok(match config.arch.tier() {
        Some(tier) => cpu_tier::host_level().is_some_and(|level| tier.level() <= level),
        None => true,
    })
}

/// `package --binary <file> --out <dir>`.
fn parse_package(mut args: impl Iterator<Item = String>) -> Result<(PathBuf, PathBuf)> {
    let (mut binary, mut out) = (None, None);
    while let Some(arg) = args.next() {
        let slot = match arg.as_str() {
            "--binary" => &mut binary,
            "--out" => &mut out,
            other => return Err(format!("`package` does not take `{other}`")),
        };
        let value = args
            .next()
            .ok_or_else(|| format!("`{arg}` requires a path"))?;
        if slot.replace(PathBuf::from(value)).is_some() {
            return Err(format!("`{arg}` given twice"));
        }
    }
    match (binary, out) {
        (Some(binary), Some(out)) => Ok((binary, out)),
        _ => Err("`package` needs --binary <file> and --out <dir>".to_string()),
    }
}

/// `release-check vX.Y.Z [--notes <path>] [--base <ref>]`.
fn parse_release_check(mut args: impl Iterator<Item = String>) -> Result<release::ReleaseCheck> {
    let tag = args.next().ok_or_else(|| {
        "`release-check` needs the tag: cargo xtask release-check vX.Y.Z".to_string()
    })?;
    let mut notes = None;
    let mut base = "origin/master".to_string();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--notes" => {
                let path = PathBuf::from(
                    args.next()
                        .ok_or_else(|| "`--notes` requires a path".to_string())?,
                );
                release::ensure_parent(&path)?;
                notes = Some(path);
            }
            "--base" => {
                base = args
                    .next()
                    .ok_or_else(|| "`--base` requires a git ref".to_string())?;
            }
            other => return Err(format!("unknown argument `{other}`")),
        }
    }
    Ok(release::ReleaseCheck { tag, notes, base })
}

fn print_usage() {
    println!(
        "Usage:
  cargo xtask build [--release] [--tier base|sse42|avx2|pext] [--native] [--nopgo]
                    [--features tune|diag|texel] [--target <triple>] [--bench-depth <n>]
  cargo xtask verify-isa [--tier <same>] [--target <triple>] [--exe <path>] [--native]
                         [--nopgo] [--features <same>] [--default-cpu]
  cargo xtask version
  cargo xtask release-check vX.Y.Z [--notes <path>] [--base <ref>]
  cargo xtask declared-fingerprint
  cargo xtask package --binary <rarog-<name>-<os>-<arch>[.exe]> --out <dir>
  cargo xtask unpack <archive> <dir>

`build` makes the best build this host runs: its fastest x86-64 tier (or
arm64), profile-guided, with that tier's portable code generation. `--release`
is the same. It writes target/dist/rarog-<version>-<os>-<x64|arm64>[-<tier>][-<kind>],
the version being what `id name` reports (`2.7.0`, or `dev-<date>-<hash>`
for a development build, `-m` before the hash when the tree differs from it),
and checks the built engine reports that name.
`--tier` picks another x86-64 tier; a PGO build trains by running the engine,
so it must be one this CPU runs. `--nopgo` skips the training and names the
file `-nopgo`; `--native` tunes for this exact CPU (LOCAL ONLY, named
`-native`, not faster on a Zen 3); `--features` builds a kind named in the file.
An aarch64 `--target` builds arm64; a cross build needs `--nopgo`, and an
x86-64 one its `--tier`.
`verify-isa` disassembles a finished artifact and holds it to its tier's
contract: no instruction the tier's `target-cpu` does not enable, and every
instruction class the tier exists to emit. Needs `rustup component add llvm-tools`.
On x86-64 Windows a finished `base` or `sse42` program cannot be judged, for the C runtime
linked into it; `build --universal` checks the code of every tier.
`version` prints the version a build of this tree reports.
`release-check` refuses a tag that does not name Cargo.toml's version, a HEAD
not reachable from `--base` (default origin/master) unless it is a patch
descending from its line's `vX.Y.0` on `--base`, a CHANGELOG without a
dated section for the version, or a PLAN whose Released baseline row does not
name the version at the Development head row's fingerprint; `--notes` writes
that section's summary and `### Highlights`, each paragraph on one line, with
a link to the full changelog, as the notes (a section with neither is refused).
`package` wraps a release binary in its archive (a .zip for .exe, else a
.tar.gz with the executable bit), a folder holding the binary, LICENSE,
README.md and CHANGELOG.md read from the current directory, and lists it; `unpack` extracts one into an empty folder.
`declared-fingerprint` prints the `bench 13` node
count PLAN's Development head row declares, which every asset must reproduce.

Examples:
  cargo xtask build                               # this host's best tier, PGO
  cargo xtask build --tier avx2                   # another tier
  cargo xtask build --nopgo                       # no profile: rarog-...-x64-pext-nopgo
  cargo xtask build --features tune               # the SPSA build: rarog-...-x64-pext-tune
  cargo xtask build --native                      # tuned for this CPU
  cargo xtask build --target aarch64-apple-darwin --nopgo
  cargo xtask verify-isa --tier base              # prove the baseline build is baseline
  cargo xtask release-check v2.7.0 --notes notes.md   # what the release workflow checks first"
    );
}

fn parse_tier(value: &str) -> Result<cpu_tier::Tier> {
    cpu_tier::Tier::ALL
        .into_iter()
        .find(|tier| tier.name() == value)
        .ok_or_else(|| format!("unknown tier `{value}`; expected base, sse42, avx2 or pext"))
}

/// The features of a build, each one a kind its name carries. A feature is
/// lower-case letters, digits, `_` and `-`, which the kind writes as `_`
/// (`probe-arm` is named `probe_arm`, as the engine's start-up line would
/// name it); cargo itself refuses an unknown one.
fn parse_features(value: &str) -> Result<Vec<String>> {
    value
        .split(',')
        .map(str::trim)
        .filter(|feature| !feature.is_empty())
        .map(|feature| {
            let plain = feature.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
            });
            if plain && feature != "default" {
                Ok(feature.to_string())
            } else {
                Err(format!(
                    "feature `{feature}` cannot be named in a file: a build's features \
                     are lower-case letters, digits, `_` and `-`, and not `default`"
                ))
            }
        })
        .collect()
}

fn ensure_arch_target_pair(arch: Arch, target: &str) -> Result<()> {
    match arch {
        Arch::Arm64 if !target.starts_with("aarch64-") => Err(format!(
            "an arm64 build requires an aarch64 target, got `{target}`"
        )),
        Arch::Arm64 => Ok(()),
        _ if !target.starts_with("x86_64-") => Err(format!(
            "the `{}` build requires an x86_64 target, got `{target}`",
            arch_arg_name(arch)
        )),
        _ => Ok(()),
    }
}

fn arch_arg_name(arch: Arch) -> &'static str {
    match arch {
        Arch::Universal => "universal",
        Arch::Arm64 => "arm64",
        tier => tier.tier().map_or("arm64", cpu_tier::Tier::name),
    }
}

/// Directory tag for an (arch, native) pair.
///
/// Native and portable builds of the same arch are DIFFERENT binaries, so they
/// must not share a PGO profile directory or an intermediate target dir —
/// otherwise switching flavours silently reuses the other's layout. Cargo
/// fingerprints RUSTFLAGS so it would rebuild rather than emit a stale binary,
/// but keying the paths keeps the artifact tree unambiguous and stops the two
/// flavours thrashing each other's incremental state.
fn flavour_name(arch: Arch, native: bool) -> String {
    if native {
        format!("{}-native", arch_arg_name(arch))
    } else {
        arch_arg_name(arch).to_string()
    }
}

/// Codegen flags for an (arch, native) pair.
///
/// `arch` selects the ISA contract — which source path is compiled
/// (`--cfg rarog_pext`) and which features are required. `native` only swaps
/// the portable `target-cpu` baseline for the host's own CPU. They are
/// independent, so every combination is meaningful: `--arch base --native`
/// tunes for this machine while emitting nothing above the x86-64 baseline,
/// and `--arch pext` stays portable across every BMI2-capable CPU.
///
/// `target-cpu=native` is LOCAL ONLY — the resulting binary is not guaranteed
/// to run on any other machine, so distributed assets never set it.
fn rustflags(arch: Arch, native: bool) -> Vec<String> {
    let cpu = |portable: &str| -> Vec<String> {
        vec![
            "-C".into(),
            if native {
                "target-cpu=native".to_string()
            } else {
                format!("target-cpu={portable}")
            },
        ]
    };
    match arch {
        // The universal binary's own code is its dispatcher, at the baseline.
        Arch::Base | Arch::Universal => cpu("x86-64"),
        Arch::Sse42 => cpu("x86-64-v2"),
        Arch::Avx2 => cpu("x86-64-v3"),
        Arch::Pext => {
            let mut flags = vec!["--cfg".into(), "rarog_pext".into()];
            flags.extend(cpu("x86-64-v3"));
            // Required even under `native`: the PEXT source path calls
            // `_pext_u64`, so the feature must be on regardless of how the
            // baseline was chosen.
            flags.extend(["-C".into(), "target-feature=+bmi2".into()]);
            flags
        }
        Arch::Arm64 => cpu("generic"),
    }
}

// ─── The ISA contract, as something that EXECUTES ────────────────────────────
//
// A tier is a promise about which instructions an asset may contain, and
// `rustflags` above state it but do not check it. Node agreement
// across CI cells does not test it: a binary that emits POPCNT on the baseline
// tier computes exactly the right node count on every machine that can run it
// at all, and crashes with `#UD` on the machines the tier exists for.
//
// `-C target-cpu` does not bind everything in a binary: code that asks for an
// instruction by name, the standard library and the C runtime come with choices
// of their own. This command catches that class of drift.
//
// SCOPE, stated honestly: this proves the CLASSES named below and nothing
// wider. It is a lower bound on conformance, not a proof of it.

/// One named instruction class, and the rustc `target_feature` that permits it.
///
/// The feature name is the load-bearing field. What a tier may emit is decided
/// by asking RUSTC what its `target-cpu` enables, never by a list maintained
/// here from memory — that list would be folklore, and folklore is exactly what
/// this command exists to replace (the pinned rustc's `x86-64` model enables
/// `sse3`, so `movddup` is baseline).
struct InstructionClass {
    name: &'static str,
    feature: &'static str,
    /// Bare mnemonics, matched with or without an operand-size suffix.
    mnemonics: &'static [&'static str],
    /// Matched as a prefix instead, for families too large to list (`v...`).
    prefixes: &'static [&'static str],
}

const X86_CLASSES: &[InstructionClass] = &[
    InstructionClass {
        name: "popcnt",
        feature: "popcnt",
        mnemonics: &["popcnt"],
        prefixes: &[],
    },
    // `tzcnt` is deliberately NOT here — see `TZCNT_IS_BASELINE_SAFE`. `lzcnt`
    // is, and gets its own class because rustc reports it as its own feature.
    InstructionClass {
        name: "lzcnt",
        feature: "lzcnt",
        mnemonics: &["lzcnt"],
        prefixes: &[],
    },
    InstructionClass {
        name: "bmi1",
        feature: "bmi1",
        mnemonics: &["andn", "blsi", "blsmsk", "blsr", "bextr"],
        prefixes: &[],
    },
    // `pext`/`pdep` are split out from the rest of BMI2 so the avx2 tier can
    // forbid the PEXT SOURCE PATH while still permitting the BMI2 instructions
    // `x86-64-v3` grants it. That distinction is what separates the two assets.
    InstructionClass {
        name: "bmi2",
        feature: "bmi2",
        mnemonics: &["shlx", "shrx", "sarx", "bzhi", "mulx", "rorx"],
        prefixes: &[],
    },
    InstructionClass {
        name: "pext",
        feature: "bmi2",
        mnemonics: &["pext", "pdep"],
        prefixes: &[],
    },
    InstructionClass {
        name: "avx",
        feature: "avx",
        mnemonics: &[],
        prefixes: &["v"],
    },
    InstructionClass {
        name: "sse3",
        feature: "sse3",
        mnemonics: &[
            "movddup", "lddqu", "haddpd", "haddps", "hsubpd", "hsubps", "movshdup",
        ],
        prefixes: &[],
    },
    InstructionClass {
        name: "ssse3",
        feature: "ssse3",
        mnemonics: &[
            "pshufb",
            "palignr",
            "phaddd",
            "phaddw",
            "pabsd",
            "pabsb",
            "pabsw",
            "pmaddubsw",
            "psignb",
            "psignd",
        ],
        prefixes: &[],
    },
    InstructionClass {
        name: "sse4.1",
        feature: "sse4.1",
        mnemonics: &[
            "ptest",
            "pblendvb",
            "blendvps",
            "blendvpd",
            "roundss",
            "roundsd",
            "roundps",
            "roundpd",
            "pmulld",
            "pminsd",
            "pmaxsd",
            "pminud",
            "pmaxud",
            "packusdw",
            "extractps",
            "insertps",
            "phminposuw",
            "mpsadbw",
            "dpps",
            "dppd",
            "pcmpeqq",
        ],
        prefixes: &["pmovzx", "pmovsx"],
    },
    InstructionClass {
        name: "sse4.2",
        feature: "sse4.2",
        mnemonics: &[
            "crc32",
            "pcmpgtq",
            "pcmpistri",
            "pcmpestri",
            "pcmpistrm",
            "pcmpestrm",
        ],
        prefixes: &[],
    },
];

/// AArch64 classes above the `generic` baseline.
///
/// SVE is matched only on mnemonics that cannot be anything else — `st1`/`ld1r`
/// look like SVE but are ordinary NEON, and a class that fires on every NEON
/// store would be worse than no class at all.
const ARM_CLASSES: &[InstructionClass] = &[
    InstructionClass {
        name: "sve",
        feature: "sve",
        mnemonics: &[
            "ptrue", "whilelo", "rdvl", "setffr", "addvl", "cntb", "cntd",
        ],
        prefixes: &[],
    },
    InstructionClass {
        name: "aes",
        feature: "aes",
        mnemonics: &["aese", "aesd", "aesmc", "aesimc"],
        prefixes: &[],
    },
    InstructionClass {
        name: "sha2",
        feature: "sha2",
        mnemonics: &[
            "sha1c",
            "sha1h",
            "sha1m",
            "sha1p",
            "sha256h",
            "sha256h2",
            "sha256su0",
        ],
        prefixes: &[],
    },
    InstructionClass {
        name: "dotprod",
        feature: "dotprod",
        mnemonics: &["sdot", "udot"],
        prefixes: &[],
    },
    // The TT prefetch. `prfm` is ARMv8 BASELINE, so it can never be a
    // forbidden class; it is listed so the arm64 tier can REQUIRE it. A
    // `prefetch_ptr` compiled to nothing is invisible to every test,
    // fingerprint and node count — the engine plays
    // identically with and without a cache hint, it just plays slower. A
    // required class is the only instrument that catches that class of silent
    // loss, and it is why `neon` is the feature named here: `prfm` needs no
    // feature at all, and `neon` is what `target-cpu=generic` guarantees.
    InstructionClass {
        name: "prefetch",
        feature: "neon",
        mnemonics: &["prfm"],
        prefixes: &[],
    },
];

/// A loop the network runs at every evaluated node, by the name of its
/// function, and the instructions of which a tier with 256-bit registers has
/// at least one in it. Losing them changes no result and no count of nodes:
/// the engine only gets slower, by several times in such a loop.
struct NetworkLoop {
    /// As a mangled name spells it: the length, then the name.
    function: &'static str,
    instructions: &'static [&'static str],
    /// Whether they must work on a whole 256-bit register. The output's sum
    /// is 32 bits wide, and the compiler may take its products by halves.
    whole_register: bool,
}

const NETWORK_LOOPS: [NetworkLoop; 6] = {
    const fn sums(function: &'static str) -> NetworkLoop {
        NetworkLoop {
            function,
            instructions: &["vpaddw", "vpsubw"],
            whole_register: true,
        }
    }
    [
        sums("10after_move"),
        sums("13after_capture"),
        sums("14after_castling"),
        sums("7add_man"),
        sums("8take_man"),
        NetworkLoop {
            function: "13sum_in_blocks",
            instructions: &["vpmullw", "vpmulhw", "vpmulhuw", "vpmaddwd"],
            whole_register: false,
        },
    ]
};

/// Hold the network's loops in `binary`, a program or an object of the tier
/// `arch`, to their instructions. `link_map` names the functions of a program
/// that has no symbols of its own.
fn check_network_loops(binary: &Path, arch: Arch, link_map: Option<&Path>) -> Result<()> {
    if !matches!(arch, Arch::Avx2 | Arch::Pext) {
        return Ok(());
    }
    let mut listing = disassemble(binary)?;
    if let Some(path) = link_map {
        let map = fs::read_to_string(path).map_err(|err| {
            format!(
                "no link map `{}` ({err}); remove its folder, so that the program is linked again",
                path.display()
            )
        })?;
        listing = name_functions(&listing, &map)?;
    }
    for line in judge_network_loops(&listing)? {
        println_flush(format_args!("{line}"));
    }
    Ok(())
}

/// The verdict on a listing whose functions are named: a line for each loop,
/// or every loop that is absent or without its instructions.
fn judge_network_loops(listing: &str) -> Result<Vec<String>> {
    // By loop, the instructions counted in each copy of its function.
    let mut copies: [Vec<u64>; NETWORK_LOOPS.len()] = Default::default();
    let mut inside: Option<usize> = None;
    for line in listing.lines() {
        if let Some(label) = function_label(line) {
            inside = NETWORK_LOOPS
                .iter()
                .position(|network_loop| label.contains(network_loop.function));
            if let Some(index) = inside {
                copies[index].push(0);
            }
        } else if let Some(index) = inside
            && let Some(mnemonic) = disassembled_mnemonic(line)
            && NETWORK_LOOPS[index].instructions.contains(&mnemonic)
            && (!NETWORK_LOOPS[index].whole_register || line.contains("ymm"))
            && let Some(count) = copies[index].last_mut()
        {
            *count += 1;
        }
    }
    let mut lines = Vec::new();
    let mut failures = Vec::new();
    for (network_loop, copies) in NETWORK_LOOPS.iter().zip(&copies) {
        let function = network_loop.function;
        let register = if network_loop.whole_register {
            " on 256-bit registers"
        } else {
            ""
        };
        let wanted = network_loop.instructions.join("/");
        match copies.iter().min() {
            None => failures.push(format!("the program has no function `{function}`")),
            Some(0) => failures.push(format!(
                "`{function}` has no {wanted}{register}: the compiler no longer uses \
                 vector instructions for it"
            )),
            Some(fewest) => lines.push(format!(
                "  network loop {function}: {fewest} {wanted}{register}"
            )),
        }
    }
    if failures.is_empty() {
        Ok(lines)
    } else {
        Err(failures.join("\n       "))
    }
}

/// `listing`, of a program without symbols, with the functions its link map
/// places in it named where they start.
fn name_functions(listing: &str, map: &str) -> Result<String> {
    // `0001:00000420  <name>  0000000140001420 f  <object>`
    let names: HashMap<u64, &str> = map
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let (section, _) = fields.next()?.split_once(':')?;
            let name = fields.next()?;
            let address = u64::from_str_radix(fields.next()?, 16).ok()?;
            (section.len() == 4 && address != 0).then_some((address, name))
        })
        .collect();
    let mut named = String::with_capacity(listing.len());
    let mut found = 0usize;
    for line in listing.lines() {
        let address = line
            .trim_start()
            .split_once(':')
            .and_then(|(address, _)| u64::from_str_radix(address, 16).ok());
        if let Some(name) = address.and_then(|address| names.get(&address)) {
            found += 1;
            named.push_str(&format!("{:016x} <{name}>:\n", address.unwrap_or(0)));
        }
        named.push_str(line);
        named.push('\n');
    }
    if found == 0 {
        return Err("the link map names nothing in the program: it is another link's".to_string());
    }
    Ok(named)
}

/// Where a Windows program's link writes the map of its functions, since the
/// program itself has no symbols.
fn link_map_path(target: &str, target_dir: &Path) -> Option<PathBuf> {
    target
        .ends_with("windows-msvc")
        .then(|| target_dir.join("rarog.map"))
}

/// Why `tzcnt` is permitted on a tier that forbids the rest of BMI1.
///
/// Its encoding is `F3 0F BC` — `rep bsf` — and the `rep` prefix is ignored by
/// a CPU without BMI1, so the instruction decodes and runs as `bsf` there. LLVM
/// emits it at `target-cpu=x86-64` deliberately for that reason. The two differ
/// only for a ZERO operand, where `bsf` leaves the destination unchanged while
/// `tzcnt` writes the operand width, and LLVM covers exactly that: measured over
/// the 212 baseline sites, each is either guarded by a `test`/`je` that makes
/// zero unreachable or preceded by a `mov $0x40, dst` whose preserved value IS
/// the answer `tzcnt` would have written.
const TZCNT_IS_BASELINE_SAFE: &str =
    "tzcnt is encoded as `rep bsf` and runs correctly on a pre-BMI1 CPU";

/// What each tier promises, beyond what its `target-cpu` already decides.
struct IsaContract {
    classes: &'static [InstructionClass],
    /// Forbidden even though the tier's `target-cpu` permits it. Only one entry
    /// exists: the avx2 asset must not contain the PEXT source path, which is a
    /// choice about which asset is which, not about what the CPU can execute.
    also_forbidden: &'static [&'static str],
    /// Classes that must be PRESENT. An optimized tier that quietly lost its
    /// optimized path is as broken as a baseline that gained one — and far
    /// harder to notice, because it still produces the right answer.
    required: &'static [&'static str],
}

fn isa_contract(arch: Arch) -> IsaContract {
    match arch {
        Arch::Base => IsaContract {
            classes: X86_CLASSES,
            also_forbidden: &[],
            required: &[],
        },
        // The whole image holds every tier, so it is held to their union:
        // the pext tier's contract. Each tier and the dispatcher are held to
        // their own before the link (`universal::build`).
        Arch::Universal => IsaContract {
            classes: X86_CLASSES,
            also_forbidden: &[],
            required: &["avx", "popcnt", "bmi2", "pext"],
        },
        // The hardware popcount is most of what this tier is for.
        Arch::Sse42 => IsaContract {
            classes: X86_CLASSES,
            also_forbidden: &[],
            required: &["popcnt"],
        },
        Arch::Avx2 => IsaContract {
            classes: X86_CLASSES,
            also_forbidden: &["pext"],
            required: &["avx", "popcnt", "bmi2"],
        },
        Arch::Pext => IsaContract {
            classes: X86_CLASSES,
            also_forbidden: &[],
            required: &["avx", "popcnt", "bmi2", "pext"],
        },
        Arch::Arm64 => IsaContract {
            classes: ARM_CLASSES,
            also_forbidden: &[],
            required: &["prefetch"],
        },
    }
}

/// The target features this tier's codegen flags actually enable, straight from
/// the compiler that will emit the code.
///
/// This is the single source of truth for the whole command. The
/// `target-cpu`/`target-feature` contract is inspected in generated artifacts
/// rather than assumed, and asking rustc is how the inspection stays
/// correct across a pinned-toolchain bump instead of decaying into folklore.
fn tier_features(arch: Arch, target: &str, default_cpu: bool) -> Result<Vec<String>> {
    let mut args: Vec<String> = vec![
        "--print".into(),
        "cfg".into(),
        "--target".into(),
        target.into(),
    ];
    // `default_cpu` describes the ARTIFACT's provenance, and getting it wrong
    // makes the whole check meaningless in one direction or the other.
    //
    // A tier asset is built by `cargo xtask build --arch T`, so its permitted
    // set is T's flags. A plain `cargo build --release` binary — which is what
    // the CI bench cells produce — is built with the TARGET's own default
    // `target-cpu`, and on `aarch64-apple-darwin` that is emphatically not
    // `generic`: it enables aes, sha2, dotprod and a dozen more. Holding such a
    // binary to the `generic` set would forbid instructions it is entitled to
    // emit, so the checker would be reporting a defect that is really a
    // mismatch between what was built and what was asserted. Every other
    // shipped triple happens to agree (both x86-64 defaults equal the base
    // tier; both non-Apple aarch64 defaults equal `generic`).
    if !default_cpu {
        // Reuse the very flags the build uses, minus `--cfg`, which selects a
        // source path rather than an instruction set.
        let flags = rustflags(
            if arch == Arch::Universal {
                Arch::Pext
            } else {
                arch
            },
            false,
        );
        let mut index = 0;
        while index < flags.len() {
            if flags[index] == "--cfg" {
                index += 2;
                continue;
            }
            args.push(flags[index].clone());
            index += 1;
        }
    }
    let borrowed: Vec<&str> = args.iter().map(String::as_str).collect();
    let cfg = command_output("rustc", &borrowed)?;
    Ok(cfg
        .lines()
        .filter_map(|line| {
            line.strip_prefix("target_feature=\"")
                .and_then(|rest| rest.strip_suffix('"'))
                .map(str::to_string)
        })
        .collect())
}

/// Find the tier's artifact in `target/dist`, accepting either PGO flavour.
///
/// `--pgo` is a BUILD flag; it says nothing about which instructions an
/// artifact contains, so the caller need not repeat it here. Try the requested
/// flavour, then the other, and only then fail, listing what is in the
/// directory.
fn resolve_dist_artifact(config: &Config) -> Result<PathBuf> {
    let dist = PathBuf::from("target").join("dist");
    let version = build_name::display_version(&package_version()?, Path::new("."))?;
    for pgo in [config.pgo, !config.pgo] {
        let candidate = dist.join(asset_name(config, pgo, &version));
        if candidate.is_file() {
            if pgo != config.pgo {
                println_flush(format_args!(
                    "  note: using the {} artifact ({})",
                    if pgo { "PGO" } else { "non-PGO" },
                    candidate.display()
                ));
            }
            return Ok(candidate);
        }
    }
    let mut found: Vec<String> = fs::read_dir(&dist)
        .map(|entries| {
            entries
                .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    let listing = if found.is_empty() {
        "  (nothing in target/dist)".to_string()
    } else {
        found
            .iter()
            .map(|name| format!("  {name}"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    Err(format!(
        "no `{}` artifact for {version} in {}. Build it first, e.g. `cargo xtask build`.\n\
         Present:\n{listing}",
        arch_arg_name(config.arch),
        dist.display(),
    ))
}

/// Disassemble one artifact and hold it to its tier's contract.
fn verify_isa(config: &Config) -> Result<()> {
    let exe = match &config.exe {
        Some(path) => {
            if !path.is_file() {
                return Err(format!("artifact not found: {}", path.display()));
            }
            path.clone()
        }
        None => resolve_dist_artifact(config)?,
    };
    check_isa(&exe, config.arch, &config.target, config.default_cpu)
}

/// Hold `exe` (an executable, an object or an archive of objects) to the
/// contract of `arch`.
fn check_isa(exe: &Path, arch: Arch, target: &str, default_cpu: bool) -> Result<()> {
    let features = tier_features(arch, target, default_cpu)?;
    println_flush(format_args!(
        "Verifying {} against the `{}` ISA contract",
        exe.display(),
        arch_arg_name(arch)
    ));
    println_flush(format_args!(
        "  rustc enables ({}): {}",
        if default_cpu {
            "target default cpu"
        } else {
            "tier baseline"
        },
        features.join(" ")
    ));
    if can_hide_runtime_variants(exe, target, &features)
        && imported_windows_runtimes(exe)?.is_empty()
    {
        return Err(format!(
            "`{}` cannot be judged: the Windows C runtime linked into it carries AVX \
             code that runs only on a CPU with AVX, and the program has no symbols to \
             tell that code from the engine's. `cargo xtask build --universal` holds \
             each tier's own code to this contract before the runtime is linked in.",
            exe.display()
        ));
    }
    let disassembly = disassemble(exe)?;

    let runtime = static_runtime_functions(exe, target)?;
    let judgement = judge_disassembly(&disassembly, arch, &features, &runtime);
    if judgement.instructions == 0 {
        return Err(format!(
            "llvm-objdump produced no instructions for {} — it is probably not an \
             object file for this host's disassembler",
            exe.display()
        ));
    }
    println_flush(format_args!(
        "  {} instructions disassembled",
        judgement.instructions
    ));
    for (class, count) in &judgement.counts {
        println_flush(format_args!("    {class:<10} {count}"));
    }
    if judgement.tzcnt > 0 {
        println_flush(format_args!(
            "    {:<10} {} (permitted: {})",
            "tzcnt", judgement.tzcnt, TZCNT_IS_BASELINE_SAFE
        ));
    }
    if judgement.runtime_instructions > 0 {
        println_flush(format_args!(
            "  {} instructions of run-time-picked variants left out (the static C \
             runtime's SSE, AVX and SVE ones, `compiler_builtins`' FMA): each runs \
             only on a CPU with its instructions",
            judgement.runtime_instructions
        ));
    }
    if !judgement.failures.is_empty() {
        return Err(judgement.failures.join("\n       "));
    }
    if exe.extension().is_some_and(|extension| extension == "exe") {
        println_flush(format_args!(
            "  the network's loops are not judged here: a finished Windows program \
             names no function, and `build` has checked them by its link map"
        ));
    } else {
        check_network_loops(exe, arch, None)?;
    }
    println_flush(format_args!("  contract holds"));
    Ok(())
}

/// `llvm-objdump -d` of a program, an object or an archive.
fn disassemble(binary: &Path) -> Result<String> {
    let objdump = find_llvm_tool("llvm-objdump").ok_or_else(|| {
        "llvm-objdump not found. Install it with `rustup component add llvm-tools`.".to_string()
    })?;
    command_output(
        objdump.to_str().ok_or("llvm-objdump path is not UTF-8")?,
        &[
            "-d",
            "--no-show-raw-insn",
            binary.to_str().ok_or("artifact path is not UTF-8")?,
        ],
    )
}

/// The functions of a statically linked Linux executable that the C runtime
/// (`libc.a`, `libm.a`, `libgcc.a`, `libgcc_eh.a`) runs only on a CPU that
/// has their instructions, to be left out of its ISA check.
///
/// glibc carries variants of its string and math functions for newer
/// instruction sets (`__memmove_avx_unaligned`, SVE `memcpy` on arm64) and
/// picks one for the CPU at run time; a dynamic build loads the same code
/// from the system. musl has no such variants; only the unwinder Rust links
/// beside it has guarded functions. Only those variants and guarded functions
/// [`is_dispatched_runtime_function`] names are left out: the rest of the
/// runtime is checked like the engine, because a runtime built for a newer
/// CPU (Ubuntu 26.04's `libc.a` runs AVX in `init_cpu_features`) breaks the
/// tier's promise. Only an executable is affected: objects and archives are
/// checked whole. A Windows one has no symbols to go by, see
/// [`can_hide_runtime_variants`].
fn static_runtime_functions(exe: &Path, target: &str) -> Result<HashSet<String>> {
    let is_object = exe
        .extension()
        .is_some_and(|ext| ext == "o" || ext == "a" || ext == "rlib");
    if is_object {
        return Ok(HashSet::new());
    }
    let archives = runtime_archives(target)?;
    if archives.is_empty() {
        return Ok(HashSet::new());
    }
    let nm = find_llvm_tool("llvm-nm").ok_or_else(|| {
        "llvm-nm not found. Install it with `rustup component add llvm-tools`.".to_string()
    })?;
    let mut functions = HashSet::new();
    for path in archives {
        if !path.is_file() {
            return Err(format!(
                "no runtime archive at `{}`, so the static C runtime's functions \
                 cannot be told apart",
                path.display()
            ));
        }
        for member in archive_members(&path)? {
            let names = command_output(
                nm.to_str().ok_or("llvm-nm path is not UTF-8")?,
                &[
                    "--defined-only",
                    "--format=just-symbols",
                    member.to_str().ok_or("archive path is not UTF-8")?,
                ],
            )?;
            functions.extend(
                names
                    .lines()
                    .map(str::trim)
                    .filter(|name| !name.is_empty() && !name.ends_with(':'))
                    .filter(|name| is_dispatched_runtime_function(name))
                    .map(str::to_string),
            );
        }
    }
    Ok(functions)
}

/// Would a static C runtime break the contract of this Windows program without
/// any fault of the engine? `pow`, `memcpy` and a few others have AVX variants
/// behind a CPU check, which matter where the tier has no AVX. Only the
/// x86-64 runtime has them: an ARM program is judged as before.
fn can_hide_runtime_variants(exe: &Path, target: &str, features: &[String]) -> bool {
    target.starts_with("x86_64-")
        && target.ends_with("-windows-msvc")
        && exe.extension().is_some_and(|ext| ext == "exe")
        && !features.iter().any(|feature| feature == "avx")
}

/// The archives a static Linux build of `target` may link functions from that
/// its ISA check leaves out; none on another system.
fn runtime_archives(target: &str) -> Result<Vec<PathBuf>> {
    if target.ends_with("-linux-gnu") {
        // libc and libm, and GCC's support libraries, which a static link also
        // carries: its aarch64 unwinder reads the SVE vector length.
        ["libc.a", "libm.a", "libgcc.a", "libgcc_eh.a"]
            .iter()
            .map(|archive| {
                command_output("cc", &[&format!("-print-file-name={archive}")]).map(PathBuf::from)
            })
            .collect()
    } else if target.ends_with("-linux-musl") {
        // Rust brings its own musl and LLVM's unwinder.
        let sysroot = command_output("rustc", &["--print", "sysroot"])?;
        Ok(vec![
            PathBuf::from(sysroot)
                .join("lib/rustlib")
                .join(target)
                .join("lib/self-contained/libunwind.a"),
        ])
    } else {
        Ok(Vec::new())
    }
}

/// Does the C runtime run `name` only on a CPU that has its instructions?
///
/// glibc names a run-time-picked variant by its instruction set
/// (`__memset_avx2_unaligned_erms`, `__strchr_sse4_2`, `__memcpy_a64fx`).
/// The named non-variants touch SVE or SME state only when the data says the
/// CPU has it: GCC's and LLVM's aarch64 unwinders read the vector length for
/// the `VG` register, which only an SVE frame's unwind information names, and
/// `__libc_arm_za_disable` acts only when an SME ZA state is live.
fn is_dispatched_runtime_function(name: &str) -> bool {
    const VARIANT_TAGS: [&str; 8] = [
        "_avx", "_evex", "_sse4", "_ssse3", "_fma", "_rtm", "_sve", "_a64fx",
    ];
    const GUARDED: [&str; 11] = [
        "_Unwind_GetGR",
        "uw_update_context",
        "uw_update_context_1",
        "execute_stack_op",
        "__libc_arm_za_disable",
        "unw_get_reg",
        "__unw_get_reg",
        "_ZN9libunwind12UnwindCursorINS_17LocalAddressSpaceENS_15Registers_arm64EE6getRegEi",
        "_ZN9libunwind17DwarfInstructionsINS_17LocalAddressSpaceENS_15Registers_arm64EE\
         18evaluateExpressionEmRS1_RKS2_m",
        "_ZN9libunwind17DwarfInstructionsINS_17LocalAddressSpaceENS_15Registers_arm64EE\
         16getSavedRegisterERS1_RKS2_mRKNS_10CFI_ParserIS1_E16RegisterLocationE",
        "_ZN9libunwind17DwarfInstructionsINS_17LocalAddressSpaceENS_15Registers_arm64EE\
         13stepWithDwarfERS1_RKmmRS2_Rbb",
    ];
    VARIANT_TAGS.iter().any(|tag| name.contains(tag)) || GUARDED.contains(&name)
}

/// Is `label` one of the Rust sysroot's functions that run only on a CPU with
/// their instructions?
///
/// `compiler_builtins`' `fmaf` and `fma`, which `f32::mul_add` calls where the
/// tier has no FMA, pick a variant once from the CPU's features: `*_with_fma`
/// (`vfmadd`) only when it has FMA, `*_with_fma4` only with FMA4, a software
/// fallback otherwise (`libm/src/math/arch/x86/fma.rs` at Rust 1.100.0). Only
/// those four variants are left out; the dispatcher and the fallback are
/// checked like the engine.
fn is_dispatched_sysroot_function(label: &str) -> bool {
    const FMA_VARIANTS: [&str; 4] = [
        "12fma_with_fma",
        "13fmaf_with_fma",
        "13fma_with_fma4",
        "14fmaf_with_fma4",
    ];
    label.starts_with("_RNv")
        && label.contains("17compiler_builtins")
        && label.contains("4arch3x863fma")
        && FMA_VARIANTS.iter().any(|variant| label.ends_with(variant))
}

/// The archives `path` stands for: itself, or the ones a GNU ld script
/// names (Ubuntu's `libm.a` is `GROUP ( …/libm-2.39.a …/libmvec.a )`).
fn archive_members(path: &Path) -> Result<Vec<PathBuf>> {
    let bytes =
        fs::read(path).map_err(|err| format!("failed to read `{}`: {err}", path.display()))?;
    if bytes.starts_with(b"!<arch>") {
        return Ok(vec![path.to_path_buf()]);
    }
    let script = String::from_utf8_lossy(&bytes);
    let dir = path.parent().unwrap_or(Path::new("."));
    let members = linker_script_archives(&script)
        .into_iter()
        .map(|name| {
            let named = PathBuf::from(&name);
            if named.is_absolute() {
                named
            } else {
                dir.join(named)
            }
        })
        .collect::<Vec<_>>();
    if members.is_empty() {
        return Err(format!(
            "`{}` is neither an archive nor a linker script naming one",
            path.display()
        ));
    }
    Ok(members)
}

/// The `.a` files a GNU ld script's `GROUP`/`INPUT` names.
fn linker_script_archives(script: &str) -> Vec<String> {
    script
        .split(|c: char| c.is_whitespace() || c == '(' || c == ')')
        .filter(|token| token.ends_with(".a"))
        .map(str::to_string)
        .collect()
}

/// The function a `llvm-objdump -d` label line opens: `0000000000401000 <name>:`.
fn function_label(line: &str) -> Option<&str> {
    let line = line.trim();
    let (address, rest) = line.split_once(" <")?;
    if address.is_empty() || !address.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    rest.strip_suffix(">:")
}

/// What a disassembly holds against a tier's contract.
struct IsaJudgement {
    instructions: u64,
    counts: Vec<(&'static str, u64)>,
    tzcnt: u64,
    /// Instructions of `runtime` functions and of the sysroot's run-time-picked
    /// variants ([`is_dispatched_sysroot_function`]), left out of the contract.
    runtime_instructions: u64,
    failures: Vec<String>,
}

/// Hold `disassembly` (`llvm-objdump -d` output) to the contract of `arch`,
/// whose code generation enables `features`, leaving out the functions in
/// `runtime` (see [`static_runtime_functions`]) and the sysroot's
/// run-time-picked variants ([`is_dispatched_sysroot_function`]). Pure, so a planted
/// instruction can be shown to fail.
fn judge_disassembly(
    disassembly: &str,
    arch: Arch,
    features: &[String],
    runtime: &HashSet<String>,
) -> IsaJudgement {
    let contract = isa_contract(arch);
    let mut counts: Vec<(&'static str, u64)> = contract
        .classes
        .iter()
        .map(|class| (class.name, 0u64))
        .collect();
    let mut instructions = 0u64;
    let mut tzcnt = 0u64;
    let mut runtime_instructions = 0u64;
    let mut in_runtime = false;
    let mut function = "";
    // Per class, the first few functions it appears in, to name in a failure.
    let mut seen_in: Vec<Vec<&str>> = vec![Vec::new(); contract.classes.len()];
    for line in disassembly.lines() {
        if let Some(label) = function_label(line) {
            in_runtime = runtime.contains(label) || is_dispatched_sysroot_function(label);
            function = label;
            continue;
        }
        let Some(mnemonic) = disassembled_mnemonic(line) else {
            continue;
        };
        instructions += 1;
        if in_runtime {
            runtime_instructions += 1;
            continue;
        }
        if strip_operand_suffix(mnemonic) == "tzcnt" {
            tzcnt += 1;
            continue;
        }
        for (index, class) in contract.classes.iter().enumerate() {
            if class.matches(mnemonic) {
                counts[index].1 += 1;
                if seen_in[index].len() < 3 && !seen_in[index].contains(&function) {
                    seen_in[index].push(function);
                }
            }
        }
    }
    let named = |name: &str| -> String {
        contract
            .classes
            .iter()
            .position(|class| class.name == name)
            .map(|index| &seen_in[index])
            .filter(|functions| !functions.is_empty())
            .map(|functions| format!(" (in {})", functions.join(", ")))
            .unwrap_or_default()
    };

    let count_of = |name: &str| -> u64 {
        counts
            .iter()
            .find_map(|(class, count)| (*class == name).then_some(*count))
            .unwrap_or(0)
    };
    let mut failures = Vec::new();
    for class in contract.classes {
        let count = count_of(class.name);
        if count == 0 {
            continue;
        }
        let permitted_by_cpu = features.iter().any(|feature| feature == class.feature);
        let banned_by_tier = contract.also_forbidden.contains(&class.name);
        if !permitted_by_cpu {
            failures.push(format!(
                "FORBIDDEN `{}` appears {count} times{}, but the `{}` tier does not enable \
                 `{}` — this artifact cannot run on every CPU the tier promises",
                class.name,
                named(class.name),
                arch_arg_name(arch),
                class.feature
            ));
        } else if banned_by_tier {
            failures.push(format!(
                "FORBIDDEN `{}` appears {count} times{} — the `{}` asset must not carry \
                 that source path, or the two assets are the same binary",
                class.name,
                named(class.name),
                arch_arg_name(arch)
            ));
        }
    }
    for class in contract.required {
        if count_of(class) == 0 {
            failures.push(format!(
                "REQUIRED `{class}` never appears — the `{}` tier is not actually \
                 emitting the path it is built for",
                arch_arg_name(arch)
            ));
        }
    }
    IsaJudgement {
        instructions,
        counts,
        tzcnt,
        runtime_instructions,
        failures,
    }
}

impl InstructionClass {
    fn matches(&self, mnemonic: &str) -> bool {
        let bare = strip_operand_suffix(mnemonic);
        self.mnemonics.contains(&bare)
            || self.mnemonics.contains(&mnemonic)
            || self
                .prefixes
                .iter()
                .any(|prefix| mnemonic.starts_with(prefix))
    }
}

/// AT&T syntax carries an operand-size suffix (`popcntq`), Intel and AArch64 do
/// not. Strip one so a class list can name the bare instruction.
fn strip_operand_suffix(mnemonic: &str) -> &str {
    let candidate = mnemonic
        .strip_suffix('q')
        .or_else(|| mnemonic.strip_suffix('l'))
        .or_else(|| mnemonic.strip_suffix('w'))
        .or_else(|| mnemonic.strip_suffix('b'));
    // Only strip when something is left that could be an instruction name.
    candidate.filter(|bare| bare.len() >= 3).unwrap_or(mnemonic)
}

/// Pull the mnemonic out of one `llvm-objdump -d --no-show-raw-insn` line.
///
/// The shape is `<hex address>:\t<mnemonic>\t<operands>`, which holds for both
/// the x86 (AT&T) and AArch64 printers. Anything else — headers, section
/// banners, symbol lines, blank lines — is not an instruction.
fn disassembled_mnemonic(line: &str) -> Option<&str> {
    let (address, rest) = line.trim_start().split_once(':')?;
    if address.is_empty() || !address.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mnemonic = rest
        .split(|c: char| c.is_ascii_whitespace())
        .find(|token| !token.is_empty())?;
    mnemonic
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.')
        .then_some(mnemonic)
}

/// The toolchain's own copy first: the raw profile format `llvm-profdata`
/// reads follows the LLVM that rustc was built with, so the sysroot copy
/// matches by construction and a PATH copy (an MSYS2 or system LLVM) only by
/// coincidence. An LLVM 22 `llvm-profdata` on PATH rejected rustc 1.99's
/// version-11 raw profiles outright.
fn find_llvm_tool(name: &str) -> Option<PathBuf> {
    find_rustup_llvm_tool(name).or_else(|| find_on_path(name))
}

fn find_rustup_llvm_tool(name: &str) -> Option<PathBuf> {
    let sysroot = command_output("rustc", &["--print", "sysroot"]).ok()?;
    let host = host_triple().ok()?;
    let candidate = PathBuf::from(sysroot)
        .join("lib")
        .join("rustlib")
        .join(host)
        .join("bin")
        .join(tool_name(name));
    candidate.exists().then_some(candidate)
}

/// The C runtime linked into the binary where the platform allows it, so a
/// user needs nothing installed: the Visual C++ runtime and the UCRT on
/// Windows, musl or glibc on Linux (a static PIE, no glibc floor). macOS cannot:
/// Apple supports no static `libSystem`, which every Mac has.
fn runtime_flags(target: &str) -> Vec<String> {
    if links_runtime_statically(target) {
        vec!["-C".to_string(), "target-feature=+crt-static".to_string()]
    } else {
        Vec::new()
    }
}

fn links_runtime_statically(target: &str) -> bool {
    ["-windows-msvc", "-linux-gnu", "-linux-musl"]
        .iter()
        .any(|system| target.ends_with(system))
}

/// Refuse a binary that still depends on a C runtime the system must
/// provide: on Windows an import of the Visual C++ runtime or the UCRT, on
/// Linux a dynamic loader or any needed library.
fn check_static_runtime(binary: &Path, target: &str) -> Result<()> {
    if !links_runtime_statically(target) {
        println_flush(format_args!(
            "  runtime: the system's own (no static runtime on this platform)"
        ));
        return Ok(());
    }
    let problems = if target.ends_with("-windows-msvc") {
        imported_windows_runtimes(binary)?
    } else {
        elf_runtime_dependencies(&read_object(
            binary,
            &["--program-headers", "--dynamic-table"],
        )?)
    };
    if problems.is_empty() {
        println_flush(format_args!("  runtime: linked in, nothing to install"));
        Ok(())
    } else {
        Err(format!(
            "`{}` depends on a runtime the system must provide: {}",
            binary.display(),
            problems.join(", ")
        ))
    }
}

/// What `llvm-readobj` prints about `binary`.
fn read_object(binary: &Path, options: &[&str]) -> Result<String> {
    let readobj = find_llvm_tool("llvm-readobj").ok_or_else(|| {
        "llvm-readobj not found. Install it with `rustup component add llvm-tools`.".to_string()
    })?;
    let mut args = options.to_vec();
    args.push(binary.to_str().ok_or("binary path is not UTF-8")?);
    command_output(
        readobj.to_str().ok_or("llvm-readobj path is not UTF-8")?,
        &args,
    )
}

/// The C runtime DLLs a Windows program needs; none where it is linked in.
fn imported_windows_runtimes(binary: &Path) -> Result<Vec<String>> {
    Ok(runtime_imports(&read_object(binary, &["--coff-imports"])?))
}

/// The C runtime DLLs among a PE file's imports (`llvm-readobj --coff-imports`).
fn runtime_imports(imports: &str) -> Vec<String> {
    imports
        .lines()
        .filter_map(|line| line.trim().strip_prefix("Name:"))
        .map(str::trim)
        .filter(|dll| {
            let dll = dll.to_ascii_lowercase();
            ["vcruntime", "msvcp", "ucrtbase", "api-ms-win-crt-"]
                .iter()
                .any(|runtime| dll.starts_with(runtime))
        })
        .map(str::to_string)
        .collect()
}

/// A dynamic loader or a needed library in an ELF file
/// (`llvm-readobj --program-headers --dynamic-table`).
fn elf_runtime_dependencies(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter_map(|line| {
            if line.starts_with("Type: PT_INTERP") {
                Some("a dynamic loader (PT_INTERP)".to_string())
            } else if line.contains("NEEDED") {
                line.split("Shared library:")
                    .nth(1)
                    .map(|lib| format!("needed {}", lib.trim()))
            } else {
                None
            }
        })
        .collect()
}

/// Linker overrides a target needs on top of its codegen flags.
///
/// WORKAROUND — REMOVE WHEN FIXED UPSTREAM. The empty-name symptom below was
/// last reproduced on rustc 1.97.1 / LLVM 22.1.6; a related report on this
/// target, rust-lang/rust#156675 (an instrumented binary that segfaults), was
/// still open on 2026-11-22.
///
/// `aarch64-pc-windows-msvc` only. Linked with MSVC's `link.exe`, the
/// instrumented binary runs correctly but writes a `.profraw` whose
/// symbol-name table is empty, so `llvm-profdata merge` rejects every input
/// with "malformed instrumentation profile data: symbol name is empty" and
/// then "no profile can be merged" — PGO cannot complete at all. Linking the
/// same objects with LLD fixes it outright: the merged profile carries real
/// mangled Rust symbols and `-C profile-use` consumes it.
///
/// `/OPT:NOREF /OPT:NOICF` does NOT help, so this is not link.exe dead-stripping
/// `__llvm_prf_names` — the names section is present and non-empty in the
/// failing binary. The two linkers disagree about something else in the
/// `__llvm_prf` layout; the precise mechanism is unknown here.
///
/// On every toolchain bump: delete this function and run
/// `cargo xtask build --arch arm64 --pgo` on Windows ARM64. If the merge
/// succeeds, link.exe is fixed and the override is dead weight.
///
/// Applied to EVERY build of the target, not just `--pgo` ones, so the PGO and
/// non-PGO binaries differ in exactly one variable — the profile — and a
/// performance bisect never has to ask "which linker was that one?".
fn linker_flags(target: &str) -> Result<Vec<String>> {
    if target != "aarch64-pc-windows-msvc" {
        return Ok(Vec::new());
    }
    let lld = find_rust_lld().ok_or_else(|| {
        "rust-lld was not found in the toolchain sysroot. PGO on \
         `aarch64-pc-windows-msvc` requires it: MSVC link.exe produces \
         profiles that llvm-profdata cannot merge (rust-lang/rust#156675). \
         Reinstall the pinned toolchain and retry."
            .to_string()
    })?;
    Ok(vec![
        "-C".into(),
        format!("linker={}", lld.display()),
        "-C".into(),
        "linker-flavor=lld-link".into(),
    ])
}

/// `rust-lld` ships inside the sysroot, so the workaround above adds no
/// external dependency — in particular it does NOT require a separately
/// installed LLVM on the CI runner, which `windows-11-arm` does not guarantee.
/// It is a host executable, so it lives under the HOST triple like the other
/// bundled LLVM tools, even when linking for a different target.
fn find_rust_lld() -> Option<PathBuf> {
    let sysroot = command_output("rustc", &["--print", "sysroot"]).ok()?;
    let host = host_triple().ok()?;
    let candidate = PathBuf::from(sysroot)
        .join("lib")
        .join("rustlib")
        .join(host)
        .join("bin")
        .join(tool_name("rust-lld"));
    candidate.exists().then_some(candidate)
}

/// Instrument, train on the bench suite, merge, and build with the profile;
/// returns the built binary. A universal tier also keeps its post-LTO object
/// and the link line, in [`link_line_path`] of its use build's directory.
fn build_with_pgo(config: &Config, purpose: Purpose) -> Result<PathBuf> {
    let host = host_triple()?;
    if !host_runs_target(&config.target, &host) {
        return Err(format!(
            "PGO training must run the instrumented binary locally, and host `{host}` does not run target `{}`",
            config.target
        ));
    }

    let llvm_profdata = ensure_llvm_profdata()?;
    let pgo_dir = PathBuf::from("target")
        .join("pgo")
        .join(sanitize(&config.target))
        .join(format!(
            "{}{}",
            flavour_name(config.arch, config.native),
            purpose_tag(purpose)
        ));
    let raw_dir = pgo_dir.join("raw");
    if raw_dir.exists() {
        fs::remove_dir_all(&raw_dir)
            .map_err(|err| format!("failed to remove `{}`: {err}", raw_dir.display()))?;
    }
    fs::create_dir_all(&raw_dir)
        .map_err(|err| format!("failed to create `{}`: {err}", raw_dir.display()))?;

    let mut generate_flags = vec![
        "-C".to_string(),
        format!("profile-generate={}", raw_dir.display()),
    ];
    generate_flags.extend(rustflags(config.arch, config.native));
    generate_flags.extend(purpose_flags(purpose));

    let gen_target_dir = target_dir(
        &format!("pgo-gen{}", purpose_tag(purpose)),
        config.arch,
        config.native,
        &config.target,
    );
    cargo_build(config, &gen_target_dir, &generate_flags, None)?;

    let instrumented = binary_path(&gen_target_dir, &config.target);
    run_training_bench(&instrumented, &raw_dir, config.bench_depth)?;

    let profdata = pgo_dir.join("rarog.profdata");
    merge_profiles(&llvm_profdata, &raw_dir, &profdata, &config.target)?;
    check_kernel_trained(&llvm_profdata, &profdata, &trained_functions())?;

    let mut use_flags = vec![
        "-C".to_string(),
        format!("profile-use={}", profdata.display()),
    ];
    use_flags.extend(rustflags(config.arch, config.native));
    use_flags.extend(purpose_flags(purpose));

    let use_target_dir = target_dir(
        &format!("pgo-use{}", purpose_tag(purpose)),
        config.arch,
        config.native,
        &config.target,
    );
    let keep = (purpose == Purpose::UniversalTier).then(|| link_line_path(&use_target_dir));
    cargo_build(config, &use_target_dir, &use_flags, keep.as_deref())?;
    let binary = binary_path(&use_target_dir, &config.target);
    // A universal tier's object, which has symbols, is checked on its own.
    if purpose == Purpose::Binary {
        let map = link_map_path(&config.target, &use_target_dir);
        check_network_loops(&binary, config.arch, map.as_deref())?;
    }
    Ok(binary)
}

/// Keeps a universal tier's profile and build directories apart from the
/// ordinary build of the same tier, whose code is not aligned the same way.
fn purpose_tag(purpose: Purpose) -> &'static str {
    match purpose {
        Purpose::Binary => "",
        Purpose::UniversalTier => "-universal",
    }
}

/// Codegen flags a purpose adds to both PGO phases.
fn purpose_flags(purpose: Purpose) -> Vec<String> {
    match purpose {
        Purpose::Binary => Vec::new(),
        // Every function on a cache line, so the universal link's placement
        // cannot move a hot function off one (an unaligned relink
        // has read -0.58%). Applied to the training build too, so the profile is
        // of the same code.
        Purpose::UniversalTier => vec![
            "-C".to_string(),
            format!("llvm-args=-align-all-functions={}", universal::ALIGN_LOG2),
        ],
    }
}

/// Where a universal tier's use build writes rustc's printed link line.
fn link_line_path(use_target_dir: &Path) -> PathBuf {
    use_target_dir.join("link-line.txt")
}

/// `keep_link_line`: build the engine binary with `cargo rustc`, keeping
/// rustc's temporary files (the post-LTO object among them) and writing the
/// link line it prints to that path.
fn cargo_build(
    config: &Config,
    target_dir: &Path,
    override_flags: &[String],
    keep_link_line: Option<&Path>,
) -> Result<()> {
    let target = config.target.as_str();
    let mut flags = if override_flags.is_empty() {
        rustflags(config.arch, config.native)
    } else {
        override_flags.to_vec()
    };
    // Appended here rather than folded into `rustflags` so it reaches the
    // `override_flags` path too — the PGO generate and use builds both go
    // through that branch, and the generate build is precisely the one that
    // must be LLD-linked for the profile to be mergeable.
    flags.extend(linker_flags(target)?);
    flags.extend(runtime_flags(target));

    println_flush(format_args!(
        "Building Rarog {} for {}{}",
        flavour_name(config.arch, config.native),
        target,
        if override_flags.is_empty() {
            ""
        } else {
            " with PGO flags"
        }
    ));

    let mut command = Command::new("cargo");
    command.arg(if keep_link_line.is_some() {
        "rustc"
    } else {
        "build"
    });
    command
        .arg("--release")
        .arg("--target")
        .arg(target)
        .arg("--target-dir")
        .arg(target_dir);
    if !config.features.is_empty() {
        command.arg("--features").arg(config.features.join(","));
    }
    if let Some(path) = keep_link_line {
        // Only the engine binary's own rustc links, so only it prints a line.
        command
            .args(["--bin", "rarog", "--", "-C", "save-temps", "--print"])
            .arg(format!("link-args={}", path.display()));
    }
    if let Some(map) = link_map_path(target, target_dir) {
        // The linker's own variable, and not a flag of rustc's, which could
        // change the names and with them the order of the functions.
        let map = std::path::absolute(&map)
            .map_err(|err| format!("no path for `{}`: {err}", map.display()))?;
        command.env("LINK", format!("/MAP:\"{}\"", map.display()));
    }
    let status = command
        .env("CARGO_ENCODED_RUSTFLAGS", flags.join(RUSTFLAGS_SEPARATOR))
        .env_remove("RUSTFLAGS")
        .status()
        .map_err(|err| format!("failed to run cargo build: {err}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("cargo build failed with status {status}"))
    }
}

fn run_training_bench(binary: &Path, raw_dir: &Path, depth: u16) -> Result<()> {
    println_flush(format_args!(
        "Training PGO profile with internal bench depth {depth}"
    ));
    let profile_pattern = raw_dir.join("rarog-%p-%m.profraw");
    let mut child = Command::new(binary)
        .env("LLVM_PROFILE_FILE", &profile_pattern)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|err| format!("failed to run `{}`: {err}", binary.display()))?;

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| "failed to open engine stdin".to_string())?;
        writeln!(stdin, "bench {depth}").map_err(|err| format!("failed to start bench: {err}"))?;
        stdin
            .flush()
            .map_err(|err| format!("failed to flush stdin: {err}"))?;
    }

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "failed to open engine stdout".to_string())?;
    let (line_tx, line_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            if line_tx.send(line).is_err() {
                break;
            }
        }
    });

    let deadline = Instant::now() + PGO_TRAINING_TIMEOUT;
    let mut saw_summary = false;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            kill_child(&mut child);
            return Err(format!(
                "training bench timed out after {} seconds",
                PGO_TRAINING_TIMEOUT.as_secs()
            ));
        }

        match line_rx.recv_timeout(remaining.min(Duration::from_millis(250))) {
            Ok(Ok(line)) => {
                println_flush(format_args!("{line}"));
                // The PGO guard: a corrupt/illegal bench position
                // must never silently train the profile. `bench` emits
                // "failed to parse" for any position `from_fen` rejects (bad pawn
                // count, back-rank pawns, etc.) and then aborts without a summary
                // — fail fast here rather than hanging until the timeout.
                const ILLEGAL_MARKERS: [&str; 3] = [
                    "failed to parse",
                    "more than 8 pawns",
                    "not legal on the first or eighth rank",
                ];
                if ILLEGAL_MARKERS.iter().any(|marker| line.contains(marker)) {
                    kill_child(&mut child);
                    return Err(format!(
                        "PGO training hit an illegal bench position: {line}"
                    ));
                }
                if line.starts_with("Nodes/second") {
                    saw_summary = true;
                    break;
                }
            }
            Ok(Err(err)) => {
                kill_child(&mut child);
                return Err(format!("failed reading engine output: {err}"));
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some(status) = child
                    .try_wait()
                    .map_err(|err| format!("failed checking engine status: {err}"))?
                {
                    if status.success() {
                        break;
                    }
                    return Err(format!("training bench exited with status {status}"));
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }

    if let Some(stdin) = child.stdin.as_mut() {
        let _ = writeln!(stdin, "quit");
    }

    let status = wait_child_with_timeout(&mut child, Duration::from_secs(10))?;
    if !status.success() {
        return Err(format!("training bench exited with status {status}"));
    }
    if !saw_summary {
        return Err("training bench did not produce a bench summary".to_string());
    }
    Ok(())
}

fn wait_child_with_timeout(
    child: &mut Child,
    timeout: Duration,
) -> Result<std::process::ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|err| format!("failed checking engine status: {err}"))?
        {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            kill_child(child);
            return child
                .wait()
                .map_err(|err| format!("failed waiting for killed engine: {err}"));
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn kill_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// The search's node functions, as their mangled names spell them: every
/// instantiation of each must have run in the training bench.
const KERNEL_FUNCTIONS: [&str; 2] = ["6Search11search_node", "6Search12qsearch_node"];

/// The functions the training bench must have run: the search's, and the
/// network's loops in a build that embeds one and so trains with it. Without
/// a network they never run, and are built from no profile.
fn trained_functions() -> Vec<&'static str> {
    let embeds_network = env::var_os("RAROG_EVALFILE").is_some_and(|path| !path.is_empty());
    let loops = NETWORK_LOOPS
        .iter()
        .map(|network_loop| network_loop.function);
    KERNEL_FUNCTIONS
        .into_iter()
        .chain(loops.filter(|_| embeds_network))
        .collect()
}

/// Fail when a copy of the search kernel has a profile that never ran.
///
/// A copy the training bench never reaches still has a profile record, with
/// every count zero, so LLVM lays it out cold without a word: its
/// missing-profile warning fires only for functions with no record at all.
/// A kernel instantiated per caller would leave every multi-thread search
/// running untrained copies this way. The merged profile says which ran.
fn check_kernel_trained(llvm_profdata: &Path, profdata: &Path, functions: &[&str]) -> Result<()> {
    let output = Command::new(llvm_profdata)
        .args(["show", "--all-functions", "--counts"])
        .arg(profdata)
        .output()
        .map_err(|err| format!("failed to run `{}`: {err}", llvm_profdata.display()))?;
    if !output.status.success() {
        return Err(format!(
            "llvm-profdata show failed with status {}",
            output.status
        ));
    }
    for line in kernel_verdict(&String::from_utf8_lossy(&output.stdout), functions)? {
        println_flush(format_args!("{line}"));
    }
    Ok(())
}

/// The check's verdict on a dump: a line per kernel function when every copy
/// ran, else the copies that did not.
fn kernel_verdict(dump: &str, functions: &[&str]) -> Result<Vec<String>> {
    let copies = kernel_largest_counts(dump, functions);
    let mut lines = Vec::new();
    for kernel in functions {
        let trained = copies.iter().filter(|(name, _)| name.contains(kernel));
        let (mut seen, mut cold) = (0, Vec::new());
        for (name, largest) in trained {
            seen += 1;
            if *largest == 0 {
                cold.push(name.as_str());
            }
        }
        if seen == 0 {
            return Err(format!("the profile has no `{kernel}` record"));
        }
        if !cold.is_empty() {
            return Err(format!(
                "{} of {seen} `{kernel}` copies never ran in training: {}",
                cold.len(),
                cold.join(", ")
            ));
        }
        lines.push(format!("profile: all {seen} `{kernel}` copies trained"));
    }
    Ok(lines)
}

/// Each record of an `llvm-profdata show --all-functions --counts` dump
/// naming a kernel function, with the largest of its counts. The first is no
/// entry count: LLVM counts a spanning tree's edges and derives the rest, so
/// the first counter can belong to a block that never runs in a function
/// entered millions of times.
fn kernel_largest_counts(dump: &str, functions: &[&str]) -> Vec<(String, u64)> {
    let mut records = Vec::new();
    let mut name: Option<&str> = None;
    for line in dump.lines() {
        let line = line.trim();
        if let Some(record) = line.strip_suffix(':')
            && !record.contains(' ')
        {
            name = functions
                .iter()
                .any(|kernel| record.contains(kernel))
                .then_some(record);
        } else if let (Some(record), Some(counts)) = (name, line.strip_prefix("Block counts: [")) {
            let largest = counts
                .split([',', ']'])
                .filter_map(|count| count.trim().parse().ok())
                .max()
                .unwrap_or(0);
            records.push((record.to_string(), largest));
            name = None;
        }
    }
    records
}

fn merge_profiles(
    llvm_profdata: &Path,
    raw_dir: &Path,
    profdata: &Path,
    target: &str,
) -> Result<()> {
    let mut inputs = Vec::new();
    for entry in fs::read_dir(raw_dir)
        .map_err(|err| format!("failed to read `{}`: {err}", raw_dir.display()))?
    {
        let path = entry
            .map_err(|err| format!("failed to read profile entry: {err}"))?
            .path();
        if path.extension() == Some(OsStr::new("profraw")) {
            inputs.push(path);
        }
    }
    if inputs.is_empty() {
        return Err(format!(
            "no .profraw files found in `{}`",
            raw_dir.display()
        ));
    }

    println_flush(format_args!("Merging {} profile file(s)", inputs.len()));
    let status = Command::new(llvm_profdata)
        .arg("merge")
        .arg("-output")
        .arg(profdata)
        .args(&inputs)
        .status()
        .map_err(|err| format!("failed to run `{}`: {err}", llvm_profdata.display()))?;

    if status.success() {
        return Ok(());
    }
    let mut message = format!("llvm-profdata merge failed with status {status}");
    message.push_str(&pgo_merge_hint(target));
    Err(message)
}

/// Targets with a known merge failure mode get an actionable hint instead of a
/// bare exit code.
///
/// On `aarch64-pc-windows-msvc` a merge failure means the LLD override in
/// [`linker_flags`] did not take effect — with it, the merge succeeds; without
/// it, every `.profraw` has an empty symbol-name table. So point at the
/// override rather than declaring PGO impossible.
fn pgo_merge_hint(target: &str) -> String {
    if target.starts_with("aarch64-pc-windows") {
        format!(
            "\n\nnote: PGO on `{target}` works only when the instrumented \
             binary is linked with LLD — MSVC link.exe emits .profraw files \
             with an empty symbol-name table (rust-lang/rust#156675). This \
             build should have passed `-C linker-flavor=lld-link` via \
             `linker_flags`; verify rust-lld exists in the toolchain sysroot."
        )
    } else {
        String::new()
    }
}

fn ensure_rust_target(target: &str) -> Result<()> {
    if find_on_path("rustup").is_none() {
        eprintln!(
            "rustup not found; if `{target}` is not installed, run `rustup target add {target}`."
        );
        return Ok(());
    }

    let status = Command::new("rustup")
        .arg("target")
        .arg("add")
        .arg(target)
        .status()
        .map_err(|err| format!("failed to run rustup target add: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "failed to install target `{target}`; run `rustup target add {target}` manually"
        ))
    }
}

fn ensure_llvm_profdata() -> Result<PathBuf> {
    if let Some(path) = find_llvm_profdata() {
        return Ok(path);
    }

    if find_on_path("rustup").is_none() {
        return Err(
            "llvm-profdata was not found. Install it with `rustup component add llvm-tools` or add LLVM's bin directory to PATH."
                .to_string(),
        );
    }

    println_flush(format_args!("Installing llvm-tools for PGO support"));
    let status = Command::new("rustup")
        .arg("component")
        .arg("add")
        .arg("llvm-tools")
        .status()
        .map_err(|err| format!("failed to run rustup component add: {err}"))?;
    if !status.success() {
        return Err(
            "failed to install llvm-tools; run `rustup component add llvm-tools` manually"
                .to_string(),
        );
    }

    find_llvm_profdata()
        .ok_or_else(|| "llvm-profdata was still not found after installing llvm-tools".to_string())
}

fn find_llvm_profdata() -> Option<PathBuf> {
    find_llvm_tool("llvm-profdata")
}

fn find_on_path(program: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
        if cfg!(windows) && !program.ends_with(".exe") {
            let candidate = dir.join(format!("{program}.exe"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn tool_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn host_triple() -> Result<String> {
    let output = command_output("rustc", &["-vV"])?;
    output
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_string))
        .ok_or_else(|| "failed to parse rustc host triple".to_string())
}

fn command_output(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| format!("failed to run `{program}`: {err}"))?;
    if !output.status.success() {
        return Err(format!("`{program}` failed with status {}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn target_dir(kind: &str, arch: Arch, native: bool, target: &str) -> PathBuf {
    PathBuf::from("target").join("xtask").join(format!(
        "{kind}-{}-{}",
        sanitize(target),
        flavour_name(arch, native)
    ))
}

fn binary_path(target_dir: &Path, target: &str) -> PathBuf {
    target_dir
        .join(target)
        .join("release")
        .join(format!("rarog{}", exe_suffix(target)))
}

/// Copy the build to `target/dist` under its name; returns the copy.
fn copy_dist_binary(binary: &Path, config: &Config, version: &str) -> Result<PathBuf> {
    if !binary.exists() {
        return Err(format!(
            "expected binary `{}` does not exist",
            binary.display()
        ));
    }
    let dist = PathBuf::from("target").join("dist");
    fs::create_dir_all(&dist)
        .map_err(|err| format!("failed to create `{}`: {err}", dist.display()))?;
    let asset = dist.join(asset_name(config, config.pgo, version));
    fs::copy(binary, &asset).map_err(|err| {
        format!(
            "failed to copy `{}` to `{}`: {err}",
            binary.display(),
            asset.display()
        )
    })?;
    println_flush(format_args!("Built {}", asset.display()));
    Ok(asset)
}

fn println_flush(args: std::fmt::Arguments<'_>) {
    println!("{args}");
    io::stdout().flush().expect("stdout flush failed");
}

/// `rarog-<version>-<os>-<x64|arm64>[-<tier>][-<kind>...]`: the version as
/// `id name` reports it, the tier word (`native` in its place), then the
/// kinds. A PGO build with the default features names no kind.
fn asset_name(config: &Config, pgo: bool, version: &str) -> String {
    let arch = if config.arch == Arch::Arm64 {
        "arm64"
    } else {
        "x64"
    };
    let mut name = format!("rarog-{version}-{}-{arch}", os_name(&config.target));
    let kinds = build_name::kinds(pgo, false, &config.feature_list());
    for word in config
        .tier_word()
        .into_iter()
        .chain(kinds.iter().map(String::as_str))
    {
        name.push('-');
        name.push_str(word);
    }
    name.push_str(exe_suffix(&config.target));
    name
}

/// Run `binary` with `input` on stdin, `RAROG_ISA` set to `forced` if given;
/// returns its exit status and stdout.
fn run_engine(binary: &Path, input: &str, forced: Option<&str>) -> Result<(i32, String)> {
    let mut command = Command::new(binary);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    match forced {
        Some(tier) => command.env(cpu_tier::FORCE_VARIABLE, tier),
        None => command.env_remove(cpu_tier::FORCE_VARIABLE),
    };
    let mut child = command
        .spawn()
        .map_err(|err| format!("failed to run `{}`: {err}", binary.display()))?;
    child
        .stdin
        .take()
        .ok_or("no stdin for the engine")?
        .write_all(input.as_bytes())
        .map_err(|err| format!("failed to talk to `{}`: {err}", binary.display()))?;
    let output = child
        .wait_with_output()
        .map_err(|err| format!("failed to read `{}`: {err}", binary.display()))?;
    Ok((
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
    ))
}

/// Run the built engine and require it to report the name its file carries:
/// `id name Rarog <version>`, and `label` (the start-up line's tier and
/// kinds). A stale binary, or a `build.rs` that read the build differently,
/// fails here. `forced` sets the universal binary's tier.
fn check_reported_name(
    binary: &Path,
    version: &str,
    label: &str,
    forced: Option<&str>,
) -> Result<()> {
    let (_, stdout) = run_engine(binary, "uci\nquit\n", forced)?;
    let banner = stdout.lines().next().unwrap_or_default();
    let banner_prefix = format!("Rarog {version} by ");
    let banner_ok = banner.starts_with(&banner_prefix)
        && if label.is_empty() {
            !banner.ends_with(')')
        } else {
            banner.ends_with(&format!(" ({label})"))
        };
    let id_line = format!("id name Rarog {version}");
    let id_ok = stdout.lines().any(|line| line == id_line);
    if banner_ok && id_ok {
        println_flush(format_args!(
            "  reports `{id_line}`, start-up line `{banner}`"
        ));
        Ok(())
    } else {
        Err(format!(
            "`{}` does not report the name its file carries: expected `{id_line}` and a \
             start-up line `{banner_prefix}...{}`, got:\n{stdout}",
            binary.display(),
            if label.is_empty() {
                String::new()
            } else {
                format!(" ({label})")
            }
        ))
    }
}

fn package_version() -> Result<String> {
    let manifest = fs::read_to_string("Cargo.toml")
        .map_err(|err| format!("failed to read Cargo.toml: {err}"))?;
    for line in manifest.lines() {
        let line = line.trim();
        if let Some(version) = line.strip_prefix("version = ") {
            return Ok(version.trim_matches('"').to_string());
        }
    }
    Err("failed to find package version in Cargo.toml".to_string())
}

fn os_name(target: &str) -> &'static str {
    if target.contains("windows") {
        "windows"
    } else if target.contains("apple-darwin") {
        "macos"
    } else {
        "linux"
    }
}

fn exe_suffix(target: &str) -> &'static str {
    if target.contains("windows") {
        ".exe"
    } else {
        ""
    }
}

fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    /// An excerpt in the form of an `llvm-profdata show --all-functions
    /// --counts` dump: two node-function copies trained, one not, and an
    /// unrelated record whose name shares a prefix.
    const PROFILE_DUMP: &str = "Counters:
  rarog.cgu.0;_RINvMs_NtNtCs4_5rarog6search6searchNtB4_6Search11search_nodeKh2_EB8_:
    Hash: 0x033f7e9ac0d80e85
    Counters: 496
    Block counts: [12443005, 7727191, 400818, 0]
  rarog.cgu.0;_RNvMNtNtCs4_5rarog6search6driverNtB2_8Searcher6search:
    Hash: 0x08c2aba3344fef37
    Counters: 6
    Block counts: [0, 0, 0]
  rarog.cgu.0;_RINvMs_NtNtCs4_5rarog6search6searchNtB4_6Search11search_nodeKh1_EB8_:
    Hash: 0x0e9dd448b466f90b
    Counters: 342
    Block counts: [0, 0, 0]
  rarog.cgu.0;_RINvMs_NtNtCs4_5rarog6search6searchNtB4_6Search12qsearch_nodeKb0_EB8_:
    Hash: 0x0bcf9b0838dc3c7a
    Counters: 203
    Block counts: [5, 3]
Instrumentation level: IR
";

    #[test]
    fn kernel_records_are_read_with_their_largest_counts() {
        let records = super::kernel_largest_counts(PROFILE_DUMP, &super::KERNEL_FUNCTIONS);
        let counts: Vec<u64> = records.iter().map(|(_, largest)| *largest).collect();
        assert_eq!(counts, [12_443_005, 0, 5], "{records:?}");
        assert!(records[1].0.contains("6Search11search_nodeKh1_"));
        assert!(
            records
                .iter()
                .all(|(name, _)| !name.contains("8Searcher6search"))
        );
    }

    #[test]
    fn an_untrained_kernel_copy_fails_the_build() {
        let verdict = super::kernel_verdict(PROFILE_DUMP, &super::KERNEL_FUNCTIONS)
            .expect_err("a copy never ran");
        assert!(
            verdict.starts_with("1 of 2 `6Search11search_node` copies never ran"),
            "{verdict}"
        );
        // Trained, though its first counter never ran.
        let trained = PROFILE_DUMP.replace(
            "Counters: 342
    Block counts: [0, 0, 0]",
            "Counters: 342
    Block counts: [0, 0, 10022]",
        );
        let lines =
            super::kernel_verdict(&trained, &super::KERNEL_FUNCTIONS).expect("every copy ran");
        assert_eq!(lines.len(), 2, "{lines:?}");
        let missing = PROFILE_DUMP.replace("6Search12qsearch_node", "6Search10other_name");
        assert!(
            super::kernel_verdict(
                &missing.replace("[0, 0, 0]", "[1]"),
                &super::KERNEL_FUNCTIONS
            )
            .is_err()
        );
    }

    use super::*;

    const ALL_ARCHES: [Arch; 6] = [
        Arch::Base,
        Arch::Sse42,
        Arch::Avx2,
        Arch::Pext,
        Arch::Universal,
        Arch::Arm64,
    ];
    const WINDOWS: &str = "x86_64-pc-windows-msvc";
    const LINUX: &str = "x86_64-unknown-linux-gnu";

    fn flags(arch: Arch, native: bool) -> String {
        rustflags(arch, native).join(" ")
    }

    fn config(arch: Arch, target: &str, native: bool, pgo: bool, features: &[&str]) -> Config {
        Config {
            command: CommandKind::Build,
            exe: None,
            default_cpu: false,
            arch,
            native,
            target: target.to_string(),
            pgo,
            bench_depth: 13,
            features: features.iter().map(|f| (*f).to_string()).collect(),
        }
    }

    /// The parser has to pick out mnemonics from real `llvm-objdump` output and
    /// reject everything else. A parser that quietly matched nothing would make
    /// `verify-isa` pass every artifact — the failure mode that looks exactly
    /// like success.
    #[test]
    fn disassembly_parser_finds_mnemonics_and_ignores_everything_else() {
        assert_eq!(
            disassembled_mnemonic("140001024:     \tcmpl\t$0x11, 0x10(%rdi)"),
            Some("cmpl")
        );
        assert_eq!(
            disassembled_mnemonic("  100000: \tstp\tx29, x30, [sp, #-16]!"),
            Some("stp")
        );
        assert_eq!(
            disassembled_mnemonic("140037d0d:     \tmovddup\t%xmm1, %xmm1"),
            Some("movddup")
        );
        assert_eq!(disassembled_mnemonic("Disassembly of section .text:"), None);
        assert_eq!(disassembled_mnemonic("0000000140001000 <.text>:"), None);
        assert_eq!(disassembled_mnemonic(""), None);
    }

    /// AT&T prints `popcntq`, AArch64 prints `prfm`. One class list has to name
    /// both without listing every suffix.
    #[test]
    fn instruction_classes_match_with_and_without_operand_suffixes() {
        let popcnt = &X86_CLASSES[0];
        assert_eq!(popcnt.name, "popcnt");
        assert!(popcnt.matches("popcntq"));
        assert!(popcnt.matches("popcnt"));
        assert!(!popcnt.matches("popa"));

        // Named with its trailing `b`, so stripping must not lose it.
        let ssse3 = X86_CLASSES
            .iter()
            .find(|class| class.name == "ssse3")
            .expect("ssse3 class");
        assert!(ssse3.matches("pshufb"));

        let avx = X86_CLASSES
            .iter()
            .find(|class| class.name == "avx")
            .expect("avx class");
        assert!(avx.matches("vmovdqu"));
        assert!(!avx.matches("movdqu"));
    }

    /// `tzcnt` must never be classified as BMI1 — it is the one instruction in
    /// that family a baseline artifact may legitimately contain.
    #[test]
    fn tzcnt_is_not_classified_as_bmi1() {
        let bmi1 = X86_CLASSES
            .iter()
            .find(|class| class.name == "bmi1")
            .expect("bmi1 class");
        assert!(!bmi1.matches("tzcntq"));
        assert!(bmi1.matches("blsrq"));
        assert!(!TZCNT_IS_BASELINE_SAFE.is_empty());
    }

    /// Every class must name a feature rustc actually reports, or the contract
    /// silently permits it: an unknown feature name is never in the enabled
    /// list, which would make the class permanently forbidden rather than
    /// permanently allowed — still wrong, and far harder to notice.
    #[test]
    fn every_class_feature_is_reported_by_rustc_for_the_richest_tier() {
        let features = tier_features(Arch::Pext, "x86_64-unknown-linux-gnu", false)
            .expect("rustc --print cfg");
        for class in X86_CLASSES {
            assert!(
                features.iter().any(|enabled| enabled == class.feature),
                "class `{}` names feature `{}`, which `x86-64-v3 +bmi2` does not enable — \
                 either the name is a typo or the class does not belong to this tier",
                class.name,
                class.feature
            );
        }
    }

    /// A TT prefetch compiled to nothing is invisible — the engine plays
    /// identically without a cache hint, just slower, so no node count, test or
    /// fingerprint moves. Requiring the instruction is the only instrument that
    /// catches a silent loss of that shape, so pin that it IS required.
    #[test]
    fn the_arm64_tier_requires_the_tt_prefetch() {
        assert!(isa_contract(Arch::Arm64).required.contains(&"prefetch"));

        let prefetch = ARM_CLASSES
            .iter()
            .find(|class| class.name == "prefetch")
            .expect("prefetch class");
        assert!(prefetch.matches("prfm"));
        // `prfm` is ARMv8 baseline, so the feature it names must be one the
        // generic tier enables — otherwise the class would be forbidden AND
        // required at once, and the tier could never pass.
        let features = tier_features(Arch::Arm64, "aarch64-unknown-linux-gnu", false)
            .expect("rustc --print cfg");
        assert!(features.iter().any(|f| f == prefetch.feature));
    }

    /// The one tier distinction that is a packaging choice rather than a CPU
    /// capability: avx2 and pext require the same features, so only an explicit
    /// rule keeps the PEXT source path out of the avx2 asset.
    #[test]
    fn only_the_avx2_tier_bans_a_capability_its_cpu_allows() {
        assert_eq!(isa_contract(Arch::Avx2).also_forbidden, &["pext"]);
        assert!(isa_contract(Arch::Base).also_forbidden.is_empty());
        assert!(isa_contract(Arch::Sse42).also_forbidden.is_empty());
        assert!(isa_contract(Arch::Pext).also_forbidden.is_empty());
        assert!(isa_contract(Arch::Sse42).required.contains(&"popcnt"));
        assert!(isa_contract(Arch::Pext).required.contains(&"pext"));
    }

    /// `--arch` and `--native` are INDEPENDENT: a `native` arch that hardcoded
    /// the PEXT path would give a pre-BMI2 x86_64 host `_pext_u64` against a
    /// `target-cpu` that does not enable BMI2.
    #[test]
    fn native_is_orthogonal_to_arch() {
        // Non-PEXT archs must NEVER pull in the PEXT path or BMI2, native or not.
        for arch in [Arch::Base, Arch::Sse42, Arch::Avx2, Arch::Arm64] {
            for native in [false, true] {
                let f = flags(arch, native);
                assert!(
                    !f.contains("rarog_pext"),
                    "{arch:?} native={native} must not enable the PEXT source path: {f}"
                );
                assert!(
                    !f.contains("bmi2"),
                    "{arch:?} native={native} must not require BMI2: {f}"
                );
            }
        }
        // ...and every arch must honour `--native` by targeting the host CPU.
        for arch in ALL_ARCHES {
            assert!(
                flags(arch, true).contains("target-cpu=native"),
                "{arch:?} --native must target the host CPU"
            );
            assert!(
                !flags(arch, false).contains("target-cpu=native"),
                "{arch:?} without --native must stay portable"
            );
        }
    }

    /// Exact portable baselines — these are the contract the shipped assets are
    /// built against, so a change here changes what users run.
    #[test]
    fn portable_baselines_are_pinned() {
        assert_eq!(flags(Arch::Base, false), "-C target-cpu=x86-64");
        assert_eq!(flags(Arch::Sse42, false), "-C target-cpu=x86-64-v2");
        assert_eq!(flags(Arch::Avx2, false), "-C target-cpu=x86-64-v3");
        assert_eq!(
            flags(Arch::Pext, false),
            "--cfg rarog_pext -C target-cpu=x86-64-v3 -C target-feature=+bmi2"
        );
        assert_eq!(flags(Arch::Arm64, false), "-C target-cpu=generic");
    }

    /// PEXT compiles `_pext_u64`, so BMI2 must be required even under `--native`
    /// — `target-cpu=native` alone would not guarantee the feature is on.
    #[test]
    fn pext_requires_bmi2_even_when_native() {
        let f = flags(Arch::Pext, true);
        assert!(f.contains("--cfg rarog_pext"), "{f}");
        assert!(f.contains("target-feature=+bmi2"), "{f}");
        assert!(f.contains("target-cpu=native"), "{f}");
    }

    /// A bare `llvm-profdata` exit code is unactionable on the one target that
    /// requires a linker workaround, so that target — and only that target —
    /// must explain how to verify the LLD override.
    #[test]
    fn pgo_merge_hint_fires_only_for_windows_arm64() {
        let hint = pgo_merge_hint("aarch64-pc-windows-msvc");
        assert!(
            hint.contains("linked with LLD")
                && hint.contains("linker-flavor=lld-link")
                && hint.contains("rust-lld"),
            "windows-arm64 merge failure must explain itself: {hint}"
        );
        for target in [
            "aarch64-apple-darwin",
            "aarch64-unknown-linux-gnu",
            "x86_64-pc-windows-msvc",
            "x86_64-unknown-linux-gnu",
        ] {
            assert!(
                pgo_merge_hint(target).is_empty(),
                "{target} has working PGO and must not claim otherwise"
            );
        }
    }

    /// PGO is a third independent axis: it PREPENDS its own flag and must leave
    /// the arch/native flags untouched, in both phases.
    #[test]
    fn pgo_flags_compose_with_every_flavour() {
        for arch in ALL_ARCHES {
            for native in [false, true] {
                for phase in ["profile-generate=/tmp/raw", "profile-use=/tmp/x.profdata"] {
                    let mut composed = vec!["-C".to_string(), phase.to_string()];
                    composed.extend(rustflags(arch, native));
                    let joined = composed.join(" ");
                    assert!(joined.contains(phase), "{joined}");
                    for flag in rustflags(arch, native) {
                        assert!(
                            joined.contains(&flag),
                            "PGO composition dropped `{flag}` for {arch:?} native={native}"
                        );
                    }
                }
            }
        }
    }

    /// The file-name scheme: the version as `id name`
    /// gives it, `x64` or `arm64`, the tier word, then the kinds in order.
    #[test]
    fn file_names_follow_the_scheme() {
        let dev = "dev-20261104-209b555a";
        let name = |c: &Config, pgo: bool, v: &str| asset_name(c, pgo, v);
        assert_eq!(
            name(
                &config(Arch::Pext, WINDOWS, false, true, &[]),
                true,
                "2.7.0"
            ),
            "rarog-2.7.0-windows-x64-pext.exe"
        );
        assert_eq!(
            name(&config(Arch::Pext, WINDOWS, false, true, &[]), true, dev),
            "rarog-dev-20261104-209b555a-windows-x64-pext.exe"
        );
        assert_eq!(
            name(&config(Arch::Sse42, LINUX, false, true, &[]), true, "2.7.0"),
            "rarog-2.7.0-linux-x64-sse42"
        );
        assert_eq!(
            name(
                &config(Arch::Base, LINUX, false, false, &[]),
                false,
                "2.7.0"
            ),
            "rarog-2.7.0-linux-x64-base-nopgo"
        );
        assert_eq!(
            name(&config(Arch::Pext, WINDOWS, true, true, &[]), true, dev),
            "rarog-dev-20261104-209b555a-windows-x64-native.exe"
        );
        // Kinds keep their order whatever order they were asked in.
        assert_eq!(
            name(
                &config(Arch::Pext, WINDOWS, false, false, &["diag", "tune"]),
                false,
                dev
            ),
            "rarog-dev-20261104-209b555a-windows-x64-pext-nopgo-tune-diag.exe"
        );
        assert_eq!(
            name(
                &config(Arch::Arm64, "aarch64-apple-darwin", false, true, &[]),
                true,
                "2.7.0"
            ),
            "rarog-2.7.0-macos-arm64"
        );
        assert_eq!(
            name(
                &config(Arch::Arm64, "aarch64-pc-windows-msvc", true, true, &[]),
                true,
                "2.7.0"
            ),
            "rarog-2.7.0-windows-arm64-native.exe"
        );
        assert_eq!(
            name(
                &config(Arch::Universal, WINDOWS, false, true, &[]),
                true,
                "2.7.0"
            ),
            "rarog-2.7.0-windows-x64.exe"
        );
        assert_eq!(
            name(&config(Arch::Universal, LINUX, false, true, &[]), true, dev),
            "rarog-dev-20261104-209b555a-linux-x64"
        );
        // No file is named after a guessed release, and none carries a `v`.
        let release = name(
            &config(Arch::Avx2, WINDOWS, false, true, &[]),
            true,
            "2.7.0",
        );
        assert!(
            !release.contains("-v2") && !release.contains("pgo"),
            "{release}"
        );
    }

    /// The start-up line says what the file name says, in the same order.
    #[test]
    fn the_label_matches_the_file_name() {
        let c = config(Arch::Pext, WINDOWS, false, false, &["tune"]);
        assert_eq!(
            build_name::label(c.tier_word(), &c.kinds()),
            "pext, nopgo, tune"
        );
        let c = config(Arch::Arm64, "aarch64-apple-darwin", false, true, &[]);
        assert_eq!(build_name::label(c.tier_word(), &c.kinds()), "");
        let c = config(Arch::Avx2, WINDOWS, true, true, &[]);
        assert_eq!(build_name::label(c.tier_word(), &c.kinds()), "native");
    }

    #[test]
    fn a_tier_is_named_by_its_word_only() {
        assert_eq!(parse_tier("sse42").unwrap(), cpu_tier::Tier::Sse42);
        assert_eq!(parse_tier("pext").unwrap(), cpu_tier::Tier::Pext);
        for retired in ["x86-64", "bmi2", "native", "arm64", "PEXT"] {
            assert!(parse_tier(retired).is_err(), "{retired}");
        }
    }

    #[test]
    fn features_are_build_kinds() {
        assert_eq!(parse_features("tune").unwrap(), ["tune"]);
        assert_eq!(parse_features("diag, tune").unwrap(), ["diag", "tune"]);
        assert!(parse_features("").unwrap().is_empty());
        // A candidate arm's own feature is named after the engine's kinds.
        assert_eq!(parse_features("b2core").unwrap(), ["b2core"]);
        assert!(parse_features("B2-core").is_err());
        assert!(parse_features("b2.core").is_err());
        // A hyphen passes to cargo as written and is named with `_`.
        assert_eq!(parse_features("probe-arm").unwrap(), ["probe-arm"]);
        assert_eq!(
            build_name::kinds(true, false, &["probe-arm"]),
            ["probe_arm"]
        );
        assert!(parse_features("default").is_err());
    }

    #[test]
    fn a_request_resolves_to_one_build() {
        let tier = |t| Request::Tier(t);
        // A named tier on an x86-64 target, from any host.
        assert_eq!(
            resolve_arch(tier(cpu_tier::Tier::Avx2), LINUX, WINDOWS).unwrap(),
            Arch::Avx2
        );
        assert_eq!(
            resolve_arch(Request::Universal, WINDOWS, WINDOWS).unwrap(),
            Arch::Universal
        );
        // An aarch64 target is arm64 and takes no tier, nor the universal binary.
        assert_eq!(
            resolve_arch(
                Request::Best,
                "aarch64-apple-darwin",
                "aarch64-apple-darwin"
            )
            .unwrap(),
            Arch::Arm64
        );
        assert!(resolve_arch(tier(cpu_tier::Tier::Pext), "aarch64-apple-darwin", WINDOWS).is_err());
        assert!(resolve_arch(Request::Universal, "aarch64-apple-darwin", WINDOWS).is_err());
        // A cross build names its tier; this host's CPU says nothing about it.
        assert!(resolve_arch(Request::Best, LINUX, WINDOWS).is_err());
        // Native builds for this host only.
        assert!(resolve_arch(Request::Native, LINUX, WINDOWS).is_err());
        assert!(resolve_arch(Request::Best, "riscv64gc-unknown-linux-gnu", WINDOWS).is_err());
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn the_default_build_is_this_hosts_best_tier() {
        let host = host_triple().unwrap();
        let best = host_best_tier().unwrap();
        assert_eq!(
            resolve_arch(Request::Best, &host, &host).unwrap(),
            Arch::from_tier(best)
        );
        assert_eq!(
            resolve_arch(Request::Native, &host, &host).unwrap(),
            Arch::from_tier(best)
        );
        assert!(host_runs(&config(Arch::from_tier(best), &host, false, true, &[])).unwrap());
        assert!(host_runs(&config(Arch::Base, &host, false, true, &[])).unwrap());
    }

    #[test]
    fn arch_and_target_must_agree() {
        assert!(ensure_arch_target_pair(Arch::Pext, WINDOWS).is_ok());
        assert!(ensure_arch_target_pair(Arch::Sse42, LINUX).is_ok());
        assert!(ensure_arch_target_pair(Arch::Pext, "aarch64-apple-darwin").is_err());
        assert!(ensure_arch_target_pair(Arch::Arm64, "aarch64-apple-darwin").is_ok());
        assert!(ensure_arch_target_pair(Arch::Arm64, LINUX).is_err());
    }

    /// Native and portable builds must not share PGO or intermediate dirs.
    #[test]
    fn native_builds_keep_their_own_directories() {
        assert_eq!(flavour_name(Arch::Pext, false), "pext");
        assert_eq!(flavour_name(Arch::Pext, true), "pext-native");
        assert_ne!(
            target_dir("pgo-gen", Arch::Pext, false, WINDOWS),
            target_dir("pgo-gen", Arch::Pext, true, WINDOWS),
            "native and portable PGO builds must not share an intermediate dir"
        );
    }

    // `src/build_name.rs` has no test target of its own in the engine, which
    // compiles it only into `build.rs`; its rules are tested here.

    #[test]
    fn a_release_reports_its_version_whatever_the_commit() {
        let dirty = build_name::DevId::Commit {
            date: "20261104".into(),
            sha: "209b555a".into(),
            modified: true,
        };
        assert_eq!(build_name::format_version("2.7.0", &dirty), "2.7.0");
        assert!(!build_name::is_development("2.7.0"));
        assert!(build_name::is_development("2.7.0-dev"));
    }

    #[test]
    fn a_development_build_reports_its_commit() {
        let commit = |modified| build_name::DevId::Commit {
            date: "20261104".into(),
            sha: "209b555a".into(),
            modified,
        };
        assert_eq!(
            build_name::format_version("2.7.0-dev", &commit(false)),
            "dev-20261104-209b555a"
        );
        assert_eq!(
            build_name::format_version("2.7.0-dev", &commit(true)),
            "dev-20261104-m-209b555a"
        );
        assert_eq!(
            build_name::format_version(
                "2.7.0-dev",
                &build_name::DevId::NoGit {
                    date: "20261104".into()
                }
            ),
            "dev-20261104-nogit"
        );
        let fixed = build_name::DevId::fixed("20261104-209b555a").unwrap();
        assert_eq!(
            build_name::format_version("2.7.0-dev", &fixed),
            "dev-20261104-209b555a"
        );
    }

    #[test]
    fn a_fixed_id_is_a_plain_word() {
        for bad in ["", "Bad", "has space", "20261104_209b555a", "v2.7.0"] {
            assert!(build_name::DevId::fixed(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn this_tree_reports_a_well_formed_name() {
        // Tests run in `xtask/`; the repository is its parent.
        let version = build_name::display_version("2.7.0-dev", Path::new("..")).unwrap();
        {
            let rest = version.strip_prefix("dev-").expect(&version);
            let (date, sha) = rest.split_once('-').expect(&version);
            assert!(
                date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()),
                "{version}"
            );
            let sha = sha.trim_prefix("m-");
            assert!(
                sha == "nogit" || (sha.len() == 8 && sha.bytes().all(|b| b.is_ascii_hexdigit())),
                "{version}"
            );
        }
    }

    #[test]
    fn kinds_keep_their_order() {
        assert!(build_name::kinds(true, false, &[]).is_empty());
        assert_eq!(build_name::kinds(false, false, &[]), ["nopgo"]);
        assert_eq!(
            build_name::kinds(false, true, &["texel", "diag", "tune"]),
            ["nopgo", "debug", "tune", "diag", "texel"]
        );
        // Other features follow, sorted, as a build script sees them.
        assert_eq!(
            build_name::kinds(true, false, &["zeta", "tune", "b2-core", "default"]),
            ["tune", "b2_core", "zeta"]
        );
        assert_eq!(
            build_name::label(Some("pext"), &["nopgo".to_string()]),
            "pext, nopgo"
        );
        assert_eq!(build_name::label(None, &[]), "");
    }

    /// A listing in `llvm-objdump -d --no-show-raw-insn`'s form.
    fn listing(mnemonics: &[&str]) -> String {
        mnemonics
            .iter()
            .enumerate()
            .map(|(i, m)| format!("  {:x}: \t{m}\t%rdi, %rax\n", 0x1000 + 4 * i))
            .collect()
    }

    /// The failures a listing earns against `arch`'s contract, with the
    /// features rustc really enables for it.
    fn isa_failures(arch: Arch, target: &str, mnemonics: &[&str]) -> Vec<String> {
        let features = tier_features(arch, target, false).expect("rustc --print cfg");
        judge_disassembly(&listing(mnemonics), arch, &features, &HashSet::new()).failures
    }

    fn fails_naming(failures: &[String], class: &str) -> bool {
        failures.iter().any(|f| f.contains(&format!("`{class}`")))
    }

    /// Every planted instruction above a tier's level fails, by name, and
    /// the tier's own instructions pass.
    #[test]
    fn a_planted_instruction_above_the_tier_fails() {
        // `tzcnt` runs as `bsf` before BMI1; SSE3 is above `x86-64` on Linux.
        let base = ["movq", "addq", "tzcntq"];
        assert!(isa_failures(Arch::Base, LINUX, &base).is_empty());
        for (planted, class) in [
            ("movddup", "sse3"),
            ("popcntq", "popcnt"),
            ("pshufb", "ssse3"),
            ("ptest", "sse4.1"),
            ("crc32q", "sse4.2"),
            ("vpermq", "avx"),
            ("andnq", "bmi1"),
            ("shlxq", "bmi2"),
            ("pextq", "pext"),
            ("lzcntq", "lzcnt"),
        ] {
            let mut planted_listing = base.to_vec();
            planted_listing.push(planted);
            let failures = isa_failures(Arch::Base, LINUX, &planted_listing);
            assert!(
                fails_naming(&failures, class),
                "base with {planted}: {failures:?}"
            );
        }

        let sse42 = ["movq", "popcntq", "pshufb", "ptest", "crc32q"];
        assert!(isa_failures(Arch::Sse42, LINUX, &sse42).is_empty());
        for (planted, class) in [
            ("vpermq", "avx"),
            ("andnq", "bmi1"),
            ("lzcntq", "lzcnt"),
            ("pextq", "pext"),
        ] {
            let mut planted_listing = sse42.to_vec();
            planted_listing.push(planted);
            let failures = isa_failures(Arch::Sse42, LINUX, &planted_listing);
            assert!(
                fails_naming(&failures, class),
                "sse42 with {planted}: {failures:?}"
            );
        }

        let avx2 = ["popcntq", "vpermq", "shlxq", "andnq", "lzcntq"];
        assert!(isa_failures(Arch::Avx2, LINUX, &avx2).is_empty());
        let mut with_pext = avx2.to_vec();
        with_pext.push("pextq");
        assert!(fails_naming(
            &isa_failures(Arch::Avx2, LINUX, &with_pext),
            "pext"
        ));

        let pext = ["popcntq", "vpermq", "shlxq", "pextq"];
        assert!(isa_failures(Arch::Pext, LINUX, &pext).is_empty());
        assert!(isa_failures(Arch::Universal, LINUX, &pext).is_empty());
    }

    /// A tier that lost the instructions it exists for fails as surely as one
    /// that gained some: it would still compute the right answer, slowly.
    #[test]
    fn a_tier_without_its_own_instructions_fails() {
        for (arch, missing) in [
            (Arch::Sse42, "popcnt"),
            (Arch::Avx2, "avx"),
            (Arch::Pext, "pext"),
            (Arch::Universal, "pext"),
        ] {
            let failures = isa_failures(arch, LINUX, &["movq", "addq"]);
            assert!(
                failures
                    .iter()
                    .any(|f| f.starts_with(&format!("REQUIRED `{missing}`"))),
                "{arch:?}: {failures:?}"
            );
        }
        let failures = isa_failures(Arch::Arm64, "aarch64-unknown-linux-gnu", &["ret", "ldr"]);
        assert!(fails_naming(&failures, "prefetch"), "{failures:?}");
        let failures = isa_failures(
            Arch::Arm64,
            "aarch64-unknown-linux-gnu",
            &["prfm", "ptrue", "aese", "sdot"],
        );
        for class in ["sve", "aes", "dotprod"] {
            assert!(
                fails_naming(&failures, class),
                "arm64 with {class}: {failures:?}"
            );
        }
    }

    /// A listing of the network's loops, with `instruction` in the one named.
    fn loops_listing(damaged: &str, instruction: &str) -> String {
        NETWORK_LOOPS
            .iter()
            .enumerate()
            .map(|(at, network_loop)| {
                let function = network_loop.function;
                let good = if network_loop.whole_register {
                    "vpaddw\t(%rcx), %ymm0, %ymm0"
                } else {
                    "vpmullw\t%xmm1, %xmm2, %xmm1"
                };
                let line = if function == damaged {
                    instruction
                } else {
                    good
                };
                format!(
                    "{0:016x} <_RNvMNtCs1_5rarog5layer{function}>:\n  {0:x}: \t{line}\n",
                    0x1000 * (at + 1)
                )
            })
            .collect()
    }

    /// A loop fails without its vector instruction, with one of half the
    /// width where the whole is wanted, and when it is not in the program.
    #[test]
    fn a_network_loop_without_its_vector_instructions_fails() {
        let whole = judge_network_loops(&loops_listing("", "")).unwrap();
        assert_eq!(whole.len(), NETWORK_LOOPS.len());
        for network_loop in &NETWORK_LOOPS {
            let function = network_loop.function;
            let mut slow = vec!["addw\t(%rcx), %ax", "imull\t%eax, %ecx"];
            if network_loop.whole_register {
                slow.push("vpaddw\t(%rcx), %xmm0, %xmm0");
            }
            for instruction in slow {
                let failure = judge_network_loops(&loops_listing(function, instruction));
                let failure = failure.expect_err(instruction);
                assert!(
                    failure.starts_with(&format!("`{function}` has no")),
                    "{failure}"
                );
            }
            let absent = loops_listing("", "").replace(function, "5other");
            let failure = judge_network_loops(&absent).expect_err(function);
            assert_eq!(failure, format!("the program has no function `{function}`"));
        }
    }

    /// The same listing without labels, as a Windows program gives it, is
    /// judged by the names of its link map, and by no other program's.
    #[test]
    fn a_link_map_names_the_functions_of_a_program_without_symbols() {
        let labelled = loops_listing("", "");
        let is_label = |line: &&str| function_label(line).is_some();
        let bare: Vec<&str> = labelled.lines().filter(|line| !is_label(line)).collect();
        let bare = bare.join("\n");
        assert!(judge_network_loops(&bare).is_err());
        let map = |base: usize| -> String {
            let names = labelled.lines().filter_map(function_label).enumerate();
            let lines = names.map(|(at, name)| {
                let address = base + 0x1000 * (at + 1);
                format!(" 0001:{address:08x}       {name} {address:016x} f   rarog.o\n")
            });
            format!(" rarog\n\n Static symbols\n\n{}", lines.collect::<String>())
        };
        let named = name_functions(&bare, &map(0)).unwrap();
        assert_eq!(named, labelled);
        assert!(name_functions(&bare, &map(0x10)).is_err());
    }

    /// Only a finished Windows program of a tier without AVX can fail for the
    /// C runtime's sake; its objects and every other build are still judged.
    #[test]
    fn the_windows_runtime_can_hide_only_in_a_program_without_avx() {
        let hides = |exe: &str, target: &str, arch: Arch| {
            let features = tier_features(arch, target, false).unwrap();
            can_hide_runtime_variants(Path::new(exe), target, &features)
        };
        assert!(hides("rarog.exe", WINDOWS, Arch::Base));
        assert!(hides("rarog.exe", WINDOWS, Arch::Sse42));
        assert!(!hides("rarog.exe", WINDOWS, Arch::Avx2));
        assert!(!hides("rarog.exe", WINDOWS, Arch::Pext));
        assert!(!hides("rarog.o", WINDOWS, Arch::Base));
        assert!(!hides("rarog", LINUX, Arch::Base));
        assert!(!hides("rarog.exe", "aarch64-pc-windows-msvc", Arch::Arm64));
    }

    /// A static Linux binary carries glibc's run-time-picked variants: they
    /// are left out by name, and the same instruction in engine code still
    /// fails.
    #[test]
    fn the_static_runtimes_own_functions_are_left_out_and_only_they() {
        let features = tier_features(Arch::Base, LINUX, false).unwrap();
        let disassembly = "
0000000000401000 <_ZN5rarog6search7negamax>:
  401000: \tmovq\t%rdi, %rax
0000000000402000 <__memmove_avx_unaligned>:
  402000: \tvmovdqu\t(%rsi), %ymm0
  402004: \tvmovdqu\t%ymm0, (%rdi)
";
        let runtime: HashSet<String> = ["__memmove_avx_unaligned".to_string()].into();
        let judgement = judge_disassembly(disassembly, Arch::Base, &features, &runtime);
        assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
        assert_eq!(
            (judgement.instructions, judgement.runtime_instructions),
            (3, 2)
        );
        // Nothing is left out without the runtime's names.
        let judgement = judge_disassembly(disassembly, Arch::Base, &features, &HashSet::new());
        assert!(fails_naming(&judgement.failures, "avx"));
        // A failure names the function it was found in.
        assert!(
            judgement
                .failures
                .iter()
                .any(|f| f.contains("(in __memmove_avx_unaligned)")),
            "{:?}",
            judgement.failures
        );
        // The same instruction in an engine function still fails.
        let planted = disassembly.replace("  401000: \tmovq", "  401000: \tvmovdqu");
        let judgement = judge_disassembly(&planted, Arch::Base, &features, &runtime);
        assert!(fails_naming(&judgement.failures, "avx"));
    }

    /// `compiler_builtins`' FMA variants, which `f32::mul_add` reaches on a
    /// tier without FMA, are picked at run time and left out by name; the
    /// dispatcher and the same instruction in engine code are still checked.
    #[test]
    fn the_sysroots_fma_variants_are_left_out_and_only_they() {
        let features = tier_features(Arch::Base, LINUX, false).unwrap();
        let prefix = "_RNvNtNtNtNtNtCsaoqDdJB9WAk_17compiler_builtins4math9libm_math4arch3x863fma";
        let disassembly = format!(
            "
0000000000401000 <_ZN5rarog6search7negamax>:
  401000: \tmovq\t%rdi, %rax
0000000000402000 <{prefix}13fmaf_with_fma>:
  402000: \tvfmadd213ss\t%xmm2, %xmm1, %xmm0
"
        );
        let none = HashSet::new();
        let judgement = judge_disassembly(&disassembly, Arch::Base, &features, &none);
        assert!(judgement.failures.is_empty(), "{:?}", judgement.failures);
        assert_eq!(
            (judgement.instructions, judgement.runtime_instructions),
            (2, 1)
        );
        // The dispatcher is checked: it must not run FMA itself.
        let dispatcher = disassembly.replace("13fmaf_with_fma>", "4fmaf>");
        let judgement = judge_disassembly(&dispatcher, Arch::Base, &features, &none);
        assert!(fails_naming(&judgement.failures, "avx"));
        // The same instruction in an engine function still fails.
        let planted = disassembly.replace("  401000: \tmovq", "  401000: \tvfmadd213ss");
        let judgement = judge_disassembly(&planted, Arch::Base, &features, &none);
        assert!(fails_naming(&judgement.failures, "avx"));
        for variant in [
            "12fma_with_fma",
            "13fmaf_with_fma",
            "13fma_with_fma4",
            "14fmaf_with_fma4",
        ] {
            let name = format!("{prefix}{variant}");
            assert!(is_dispatched_sysroot_function(&name), "{name}");
        }
        for name in [
            format!("{prefix}4fmaf"),
            format!("{prefix}13fmaf_fallback"),
            "_RNvNtNtCsaoqDdJB9WAk_17compiler_builtins4math9libm_math3fma13fmaf_with_fma"
                .to_string(),
            "_ZN5rarog6search13fmaf_with_fma17h0123456789abcdefE".to_string(),
        ] {
            assert!(!is_dispatched_sysroot_function(&name), "{name}");
        }
    }

    /// Only run-time-picked variants and the guarded unwinder and SME
    /// functions are left out; the runtime's other code is checked, so a
    /// `libc.a` built for a newer CPU fails.
    #[test]
    fn only_the_runtimes_dispatched_functions_are_left_out() {
        for name in [
            "__memset_avx2_unaligned",
            "__memmove_avx_unaligned_erms",
            "__memcpy_evex_unaligned",
            "__strchr_sse4_2",
            "__strcasecmp_ssse3",
            "__sin_fma",
            "__memcpy_sve",
            "__memmove_a64fx",
            "_Unwind_GetGR",
            "execute_stack_op",
            "__libc_arm_za_disable",
            "unw_get_reg",
            "_ZN9libunwind12UnwindCursorINS_17LocalAddressSpaceENS_15Registers_arm64EE6getRegEi",
            "_ZN9libunwind17DwarfInstructionsINS_17LocalAddressSpaceENS_15Registers_arm64EE18evaluateExpressionEmRS1_RKS2_m",
        ] {
            assert!(is_dispatched_runtime_function(name), "{name}");
        }
        for name in [
            "init_cpu_features.constprop.0",
            "init_cpu_features",
            "__libc_start_main",
            "memset",
            "__memset_sse2_unaligned",
            "_Unwind_RaiseException",
            "__unw_step",
        ] {
            assert!(!is_dispatched_runtime_function(name), "{name}");
        }
        // The 26.04 runtime's AVX in a non-variant fails the base tier.
        let features = tier_features(Arch::Base, LINUX, false).unwrap();
        let disassembly = "
0000000000401000 <init_cpu_features.constprop.0>:
  401000: \tvpinsrd\t$0x1, %ecx, %xmm1, %xmm0
";
        let runtime: HashSet<String> = ["init_cpu_features.constprop.0"]
            .into_iter()
            .filter(|name| is_dispatched_runtime_function(name))
            .map(str::to_string)
            .collect();
        let judgement = judge_disassembly(disassembly, Arch::Base, &features, &runtime);
        assert!(
            fails_naming(&judgement.failures, "avx"),
            "{:?}",
            judgement.failures
        );
    }

    #[test]
    fn a_linker_script_names_its_archives() {
        let script = "/* GNU ld script\n*/\nOUTPUT_FORMAT(elf64-x86-64)\n\
                      GROUP ( /usr/lib/x86_64-linux-gnu/libm-2.39.a /usr/lib/x86_64-linux-gnu/libmvec.a )\n";
        assert_eq!(
            linker_script_archives(script),
            [
                "/usr/lib/x86_64-linux-gnu/libm-2.39.a",
                "/usr/lib/x86_64-linux-gnu/libmvec.a"
            ]
        );
        assert!(linker_script_archives("INPUT ( -lfoo )").is_empty());
    }

    #[test]
    fn function_labels_are_read_and_nothing_else() {
        assert_eq!(
            function_label("0000000000402000 <__memmove_avx_unaligned>:"),
            Some("__memmove_avx_unaligned")
        );
        assert_eq!(function_label("  402000: \tvmovdqu\t(%rsi), %ymm0"), None);
        assert_eq!(function_label("Disassembly of section .text:"), None);
        assert!(
            static_runtime_functions(Path::new("x.o"), LINUX)
                .unwrap()
                .is_empty()
        );
        assert!(
            static_runtime_functions(Path::new("rarog.exe"), WINDOWS)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn an_empty_listing_is_not_a_pass() {
        let features = tier_features(Arch::Base, LINUX, false).unwrap();
        let judgement = judge_disassembly(
            "Disassembly of section .text:\n",
            Arch::Base,
            &features,
            &HashSet::new(),
        );
        assert_eq!(judgement.instructions, 0);
    }

    /// A PGO build trains where it runs: on its own target, and on Linux with
    /// either C library, but never on another processor or system.
    #[test]
    fn a_static_linux_build_trains_under_either_c_library() {
        let musl = "x86_64-unknown-linux-musl";
        assert!(host_runs_target(WINDOWS, WINDOWS));
        assert!(host_runs_target(musl, LINUX));
        assert!(host_runs_target(LINUX, musl));
        assert!(!host_runs_target("aarch64-unknown-linux-musl", LINUX));
        assert!(!host_runs_target(musl, WINDOWS));
        assert!(!host_runs_target("aarch64-apple-darwin", WINDOWS));
    }

    /// Windows and Linux link their runtime in; macOS cannot.
    #[test]
    fn the_runtime_is_static_where_the_platform_allows() {
        for target in [
            WINDOWS,
            LINUX,
            "aarch64-pc-windows-msvc",
            "aarch64-unknown-linux-gnu",
            "x86_64-unknown-linux-musl",
            "aarch64-unknown-linux-musl",
        ] {
            assert_eq!(
                runtime_flags(target),
                ["-C", "target-feature=+crt-static"],
                "{target}"
            );
        }
        assert!(runtime_flags("aarch64-apple-darwin").is_empty());
    }

    #[test]
    fn a_runtime_dll_import_is_found() {
        let dynamic = "
  Import {
    Name: KERNEL32.dll
  }
  Import {
    Name: VCRUNTIME140.dll
  }
  Import {
    Name: api-ms-win-crt-heap-l1-1-0.dll
  }
  Import {
    Name: api-ms-win-core-synch-l1-2-0.dll
  }";
        assert_eq!(
            runtime_imports(dynamic),
            ["VCRUNTIME140.dll", "api-ms-win-crt-heap-l1-1-0.dll"]
        );
        let static_imports =
            "  Import {\n    Name: KERNEL32.dll\n  }\n  Import {\n    Name: WINMM.dll\n  }";
        assert!(runtime_imports(static_imports).is_empty());
    }

    #[test]
    fn a_dynamic_loader_or_needed_library_is_found() {
        let dynamic = "
  ProgramHeader {
    Type: PT_INTERP (0x3)
  }
DynamicSection [ (27 entries)
  Tag                Type     Name/Value
  0x0000000000000001 NEEDED   Shared library: [libc.so.6]
  0x000000000000000C INIT     0x1000
]";
        assert_eq!(
            elf_runtime_dependencies(dynamic),
            ["a dynamic loader (PT_INTERP)", "needed [libc.so.6]"]
        );
        let static_pie = "
  ProgramHeader {
    Type: PT_LOAD (0x1)
  }
DynamicSection [ (12 entries)
  Tag                Type     Name/Value
  0x000000000000001E FLAGS    BIND_NOW
]";
        assert!(elf_runtime_dependencies(static_pie).is_empty());
    }

    #[test]
    fn the_calendar_is_right_at_its_edges() {
        assert_eq!(build_name::civil_from_days(0), (1970, 1, 1));
        assert_eq!(build_name::civil_from_days(59), (1970, 3, 1));
        assert_eq!(build_name::civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(build_name::civil_from_days(20_761), (2026, 11, 4));
        assert_eq!(build_name::civil_from_days(20_819), (2027, 1, 1));
    }
}
