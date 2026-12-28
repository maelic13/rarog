//! `setoption` and the option list `uci` advertises, from one table: each
//! option's name, type, default and range are written once, and both the
//! advertised line and the range a value is held to come from it.

use std::ops::RangeInclusive;
use std::str::FromStr;

use crate::infra::to_i32;
use crate::physical_memory;
use crate::search::options::{EngineOptions, MAX_MULTI_PV, MAX_THREADS};

/// What a `setoption` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionUpdate {
    /// The option took the value; the engine thread must be reconfigured.
    Applied,
    /// `Hash` took the value: the engine thread must try the table, and say
    /// so if it cannot have it, however often the same value is sent.
    HashApplied,
    /// `SyzygyPath` took the value: the engine thread must try loading it even
    /// if the text matches an earlier path that loaded no tables.
    SyzygyPathApplied,
    /// `EvalFile` took the value: the engine thread must read the file, even
    /// one it has read before.
    EvalFileApplied,
    /// The `Clear Hash` button: nothing to store, one action to run.
    ClearHash,
    /// A recognised option whose value was not taken; the setting is
    /// unchanged and the notice says why.
    Rejected { notice: String },
    /// Not an option this engine has, by the name the GUI sent.
    Unknown { name: String },
}

/// Why a spin's value was not taken.
enum Refusal {
    /// It does not read at the option's type.
    Unreadable,
    /// It reads, but is more than the machine can hold; the notice says so.
    TooLarge(String),
}

/// Holds `value` to `range` and stores it, at its field's own type.
type SpinApply = fn(&mut EngineOptions, &str, &RangeInclusive<i32>) -> Result<(), Refusal>;

/// The largest `Hash` the protocol takes on any machine, in MiB.
const MAX_HASH_MB: i32 = 33_554_432;

/// The largest `Hash` this machine can hold, in MiB: its physical memory, or
/// `MAX_HASH_MB` where the platform does not report it.
pub(crate) fn hash_limit_mb(physical_bytes: Option<u64>) -> i32 {
    physical_bytes.map_or(MAX_HASH_MB, |bytes| {
        i32::try_from(bytes >> 20).map_or(MAX_HASH_MB, |mb| mb.clamp(1, MAX_HASH_MB))
    })
}

/// A `Hash` above the limit is refused, not held to it: a table the size of
/// the whole machine cannot be held either, and a GUI that sent more meant a
/// setting the engine cannot honour, so it is told. Below the limit the
/// allocator may still refuse, and the engine thread says so.
fn apply_hash(
    engine: &mut EngineOptions,
    value: &str,
    range: &RangeInclusive<i32>,
) -> Result<(), Refusal> {
    let mb: usize = value.parse().map_err(|_| Refusal::Unreadable)?;
    if i128::try_from(mb).unwrap_or(i128::MAX) > i128::from(*range.end()) {
        return Err(Refusal::TooLarge(format!(
            "Hash value {mb} is above the {} MiB this machine can hold; the setting is unchanged.",
            range.end()
        )));
    }
    store(&mut engine.hash_mb, clamped(value, range))
}

enum Kind {
    Spin {
        default: i32,
        range: RangeInclusive<i32>,
        apply: SpinApply,
    },
    Check {
        default: bool,
        apply: fn(&mut EngineOptions, bool),
    },
    /// A string, advertised with the `<empty>` placeholder as its default.
    Text {
        apply: fn(&mut EngineOptions, String),
    },
    Button,
}

struct UciOption {
    name: &'static str,
    kind: Kind,
}

fn spin(
    name: &'static str,
    default: i32,
    range: RangeInclusive<i32>,
    apply: SpinApply,
) -> UciOption {
    UciOption {
        name,
        kind: Kind::Spin {
            default,
            range,
            apply,
        },
    }
}

fn check(name: &'static str, default: bool, apply: fn(&mut EngineOptions, bool)) -> UciOption {
    UciOption {
        name,
        kind: Kind::Check { default, apply },
    }
}

/// Every option, in the order `uci` lists them.
fn table() -> Vec<UciOption> {
    let mut options = vec![
        spin(
            "Hash",
            64,
            1..=hash_limit_mb(physical_memory::total_bytes()),
            apply_hash,
        ),
        UciOption {
            name: "Clear Hash",
            kind: Kind::Button,
        },
        check("Ponder", false, |engine, on| engine.ponder = on),
        // Fractional milliseconds are taken; a value outside the range is
        // refused, not held to it.
        spin(
            "Move Overhead",
            10,
            0..=5000,
            |engine, value, range| match value.parse::<f64>() {
                Ok(ms)
                    if ms.is_finite()
                        && (f64::from(*range.start())..=f64::from(*range.end())).contains(&ms) =>
                {
                    engine.move_overhead = ms;
                    Ok(())
                }
                _ => Err(Refusal::Unreadable),
            },
        ),
        spin(
            "Threads",
            1,
            1..=to_i32(MAX_THREADS),
            |engine, value, range| store(&mut engine.threads, clamped(value, range)),
        ),
        spin(
            "MultiPV",
            1,
            1..=to_i32(MAX_MULTI_PV),
            |engine, value, range| store(&mut engine.multi_pv, clamped(value, range)),
        ),
        // The name GUIs know: the rates they show beside the score.
        check("UCI_ShowWDL", false, |engine, on| engine.show_wdl = on),
        UciOption {
            name: "SyzygyPath",
            kind: Kind::Text {
                apply: |engine, path| engine.syzygy.path = path,
            },
        },
        spin("SyzygyProbeDepth", 1, 1..=100, |engine, value, range| {
            store(&mut engine.syzygy.probe_depth, clamped(value, range))
        }),
        spin("SyzygyProbeLimit", 7, 0..=7, |engine, value, range| {
            store(&mut engine.syzygy.probe_limit, clamped(value, range))
        }),
        check("Syzygy50MoveRule", true, |engine, on| {
            engine.syzygy.fifty_move_rule = on;
        }),
        UciOption {
            name: "EvalFile",
            kind: Kind::Text {
                apply: |engine, path| engine.eval_file = path,
            },
        },
    ];
    // Only Windows and Linux have the page allocator the option switches.
    #[cfg(any(windows, target_os = "linux"))]
    options.push(check("LargePages", true, |engine, on| {
        engine.large_pages = on;
    }));
    // Nodes spent in place of time.
    options.push(spin("nodestime", 0, 0..=10_000, |engine, value, range| {
        store(&mut engine.nodestime, clamped(value, range))
    }));
    // Zero is no soft limit.
    options.push(spin(
        "SoftNodeLimit",
        0,
        0..=i32::MAX,
        |engine, value, range| {
            let nodes = clamped(value, range).map(|nodes: u64| (nodes > 0).then_some(nodes));
            store(&mut engine.soft_nodes, nodes)
        },
    ));
    // The search's trace, a line an event.
    #[cfg(feature = "search-trace")]
    options.push(UciOption {
        name: "TraceFile",
        kind: Kind::Text {
            apply: |engine, path| engine.trace_file = path,
        },
    });
    #[cfg(feature = "search-record")]
    options.extend([
        UciOption {
            name: "RecordFile",
            kind: Kind::Text {
                apply: |engine, path| engine.record_file = path,
            },
        },
        spin("RecordStride", 64, 1..=i32::MAX, |engine, value, range| {
            store(&mut engine.record_stride, clamped(value, range))
        }),
        check("RecordAll", false, |engine, on| engine.record_all = on),
        check("RecordCorr", false, |engine, on| engine.record_corr = on),
        check("RecordPrice", false, |engine, on| engine.record_price = on),
        check("RecordFen", false, |engine, on| engine.record_fen = on),
        UciOption {
            name: "RecordTag",
            kind: Kind::Text {
                apply: |engine, tag| engine.record_tag = tag,
            },
        },
    ]);
    options
}

impl UciOption {
    fn advertised(&self) -> String {
        let name = self.name;
        match &self.kind {
            Kind::Spin { default, range, .. } => format!(
                "option name {name} type spin default {default} min {} max {}",
                range.start(),
                range.end()
            ),
            Kind::Check { default, .. } => {
                format!("option name {name} type check default {default}")
            }
            Kind::Text { .. } => format!("option name {name} type string default <empty>"),
            Kind::Button => format!("option name {name} type button"),
        }
    }
}

/// `value` read as `T` and held to `range`; `None` when it does not read as
/// `T`, so a negative value for an unsigned field is refused, not raised.
fn clamped<T>(value: &str, range: &RangeInclusive<i32>) -> Option<T>
where
    T: FromStr + TryInto<i128> + TryFrom<i128>,
{
    let wide: i128 = value.parse::<T>().ok()?.try_into().ok()?;
    T::try_from(wide.clamp(i128::from(*range.start()), i128::from(*range.end()))).ok()
}

fn store<T>(field: &mut T, value: Option<T>) -> Result<(), Refusal> {
    *field = value.ok_or(Refusal::Unreadable)?;
    Ok(())
}

/// The `option` lines `uci` prints.
pub fn advertised() -> Vec<String> {
    table()
        .iter()
        .map(UciOption::advertised)
        .chain(tune_option_lines())
        .collect()
}

/// The value of a string option, with the `<empty>` placeholder read as the
/// empty string. A GUI echoes back the default the engine advertised, and
/// CuteChess sends this one literally: taken at face value, `SyzygyPath` would
/// search a folder called `<empty>`.
fn string_option_value(raw: &str) -> String {
    if raw.trim() == "<empty>" {
        String::new()
    } else {
        raw.to_string()
    }
}

/// Apply one `setoption` to `engine`. An invalid value keeps the previous
/// setting and says so; names compare without regard to case.
pub fn apply(engine: &mut EngineOptions, args: &[String]) -> OptionUpdate {
    // The first word should be "name"; it is dropped whatever it is.
    let words = args.get(1..).unwrap_or_default();
    let (name, value) = words
        .split_once(|word| word == "value")
        .unwrap_or((words, &[]));

    let name = name.join(" ");
    let value_raw = string_option_value(&value.join(" "));
    let value = value_raw.to_lowercase();

    let options = table();
    let Some(option) = options
        .iter()
        .find(|option| option.name.eq_ignore_ascii_case(&name))
    else {
        return apply_tunable(engine, &name, &value);
    };
    let taken = match &option.kind {
        Kind::Spin { range, apply, .. } => apply(engine, &value, range),
        Kind::Check { apply, .. } => match value.as_str() {
            "true" => {
                apply(engine, true);
                Ok(())
            }
            "false" => {
                apply(engine, false);
                Ok(())
            }
            _ => Err(Refusal::Unreadable),
        },
        Kind::Text { apply } => {
            apply(engine, value_raw);
            Ok(())
        }
        Kind::Button => return OptionUpdate::ClearHash,
    };
    match taken {
        Ok(()) if option.name == "Hash" => OptionUpdate::HashApplied,
        Ok(()) if option.name == "SyzygyPath" => OptionUpdate::SyzygyPathApplied,
        Ok(()) if option.name == "EvalFile" => OptionUpdate::EvalFileApplied,
        Ok(()) => OptionUpdate::Applied,
        Err(Refusal::Unreadable) => OptionUpdate::Rejected {
            notice: format!("Invalid {} value.", option.name),
        },
        Err(Refusal::TooLarge(notice)) => OptionUpdate::Rejected { notice },
    }
}

/// The tuning build's options: generated from the single `search_params!`
/// declaration in the search's parameter table, so the strings cannot drift
/// from the defaults and clamps. A production build lists none, so a GUI's
/// list stays short.
#[cfg(feature = "tune")]
fn tune_option_lines() -> Vec<String> {
    let mut lines = crate::search::params::Params::uci_option_strings();
    lines.extend(crate::eval::classical::tune_options::uci_option_strings());
    lines
}

#[cfg(not(feature = "tune"))]
fn tune_option_lines() -> Vec<String> {
    Vec::new()
}

/// A name the table does not hold: a tuning option in the tuning build,
/// otherwise unknown.
#[cfg(feature = "tune")]
fn apply_tunable(engine: &mut EngineOptions, name: &str, value: &str) -> OptionUpdate {
    use crate::eval::classical::tune_options::{Setting, set};
    if crate::search::params::P.set_uci_option(name, value) {
        return OptionUpdate::Applied;
    }
    match set(&mut engine.eval, name, value) {
        Setting::Set => OptionUpdate::Applied,
        Setting::Refused(notice) => OptionUpdate::Rejected { notice },
        Setting::NotOurs => OptionUpdate::Unknown {
            name: name.to_string(),
        },
    }
}

#[cfg(not(feature = "tune"))]
fn apply_tunable(_engine: &mut EngineOptions, name: &str, _value: &str) -> OptionUpdate {
    OptionUpdate::Unknown {
        name: name.to_string(),
    }
}

#[cfg(test)]
mod tests;
