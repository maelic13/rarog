//! `cargo xtask release-check vX.Y.Z [--notes <path>] [--base <ref>]`
//!
//! The checks a release tag must pass before anything is built or published,
//! runnable locally before the tag is pushed and run first by the release
//! workflow: the tag names `Cargo.toml`'s version, the tagged commit is on
//! the default branch (or, for a patch release, descends from its line's
//! first release there), `CHANGELOG.md` has a dated section for that version,
//! and PLAN's checkpoint marks that version released at the fingerprint it
//! declares. With `--notes`, the release page's text is written out, so the
//! GitHub form is never typed into: the section's opening summary and its
//! `### Highlights` list, with a link to the whole section at the tag. A
//! section with neither is refused whether or not `--notes` is given.
use std::fs;
use std::path::Path;
use std::process::Command;

type Result<T> = std::result::Result<T, String>;

/// The document whose checkpoint table declares the development head's
/// fingerprint and the released baseline.
pub const CHECKPOINT_DOC: &str = "docs/PLAN.md";

pub struct ReleaseCheck {
    pub tag: String,
    pub notes: Option<std::path::PathBuf>,
    /// The branch a release must be reachable from, as a git ref.
    pub base: String,
}

pub fn run(check: &ReleaseCheck) -> Result<()> {
    let version = version_of_tag(&check.tag)?;
    let manifest = fs::read_to_string("Cargo.toml").map_err(|e| format!("Cargo.toml: {e}"))?;
    let declared = manifest_version(&manifest)?;
    if declared != version {
        return Err(format!(
            "tag {} names version {version}, but Cargo.toml declares {declared}",
            check.tag
        ));
    }
    let changelog = fs::read_to_string("CHANGELOG.md").map_err(|e| format!("CHANGELOG.md: {e}"))?;
    let section = changelog_section(&changelog, &version)?;
    let notes = release_notes(&section, &check.tag)?;
    let plan = fs::read_to_string(CHECKPOINT_DOC).map_err(|e| format!("{CHECKPOINT_DOC}: {e}"))?;
    let fingerprint = release_marked_in_plan(&plan, &version)?;
    let placement = ensure_on_base(&version, &check.base)?;
    if let Some(path) = &check.notes {
        fs::write(path, &notes).map_err(|e| format!("{}: {e}", path.display()))?;
        println!(
            "release notes for {version}: {} bytes to {}",
            notes.len(),
            path.display()
        );
    }
    println!(
        "release-check {}: version {version} in Cargo.toml, CHANGELOG section present, \
         PLAN marks it released at bench {fingerprint}, {placement}",
        check.tag
    );
    Ok(())
}

/// `vX.Y.Z` and nothing else: no pre-release suffix, no `arm/` or `oracle/`
/// marker, no bare version.
pub fn version_of_tag(tag: &str) -> Result<String> {
    let version = tag
        .strip_prefix('v')
        .ok_or_else(|| format!("tag `{tag}` must read vX.Y.Z"))?;
    let parts: Vec<&str> = version.split('.').collect();
    let numeric = parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    if !numeric {
        return Err(format!("tag `{tag}` must read vX.Y.Z with three numbers"));
    }
    Ok(version.to_string())
}

/// The `version = "..."` of the first `[package]` in a manifest.
pub fn manifest_version(manifest: &str) -> Result<String> {
    let mut in_package = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if in_package && let Some(rest) = line.strip_prefix("version") {
            let rest = rest.trim_start();
            if let Some(rest) = rest.strip_prefix('=') {
                return Ok(rest.trim().trim_matches('"').to_string());
            }
        }
    }
    Err("Cargo.toml has no [package] version".to_string())
}

/// The body of `## [version] - YYYY-MM-DD`, up to the next `## ` heading,
/// trimmed, with one trailing newline. An undated or missing section is an
/// error: the changelog is closed before the tag, never after.
pub fn changelog_section(changelog: &str, version: &str) -> Result<String> {
    let heading = format!("## [{version}] - ");
    let lines: Vec<&str> = changelog.lines().collect();
    let start = lines
        .iter()
        .position(|l| l.starts_with(&heading) && is_date(&l[heading.len()..]))
        .ok_or_else(|| {
            format!("CHANGELOG.md has no `## [{version}] - YYYY-MM-DD` section; close [Unreleased] first")
        })?;
    let end = lines[start + 1..]
        .iter()
        .position(|l| l.starts_with("## "))
        .map_or(lines.len(), |n| start + 1 + n);
    let body = lines[start + 1..end].join("\n").trim().to_string();
    if body.is_empty() {
        return Err(format!("the CHANGELOG section for {version} is empty"));
    }
    Ok(body + "\n")
}

/// Where a release's changelog section is read in full.
const CHANGELOG_URL: &str = "https://github.com/maelic13/rarog/blob";

const HIGHLIGHTS: &str = "### Highlights";

/// The release page's text: the section's summary (what stands before its
/// first `###` heading) and its `### Highlights` list, then a link to the
/// whole section at the tag, which keeps every entry. Either part may be
/// missing, not both: a page that says nothing is refused.
pub fn release_notes(section: &str, tag: &str) -> Result<String> {
    let lines: Vec<&str> = section.lines().collect();
    let is_heading = |l: &&str| l.starts_with("### ");
    let first = lines.iter().position(is_heading).unwrap_or(lines.len());
    let summary = lines[..first].join("\n").trim().to_string();
    let highlights = lines
        .iter()
        .position(|l| l.trim() == HIGHLIGHTS)
        .map(|start| {
            let rest = &lines[start + 1..];
            let end = rest.iter().position(is_heading).unwrap_or(rest.len());
            rest[..end].join("\n").trim().to_string()
        })
        .unwrap_or_default();
    if summary.is_empty() && highlights.is_empty() {
        return Err(format!(
            "the CHANGELOG section has neither a summary before its first `###` heading \
             nor a non-empty `{HIGHLIGHTS}` list; the release page shows those two"
        ));
    }
    let mut parts = Vec::new();
    if !summary.is_empty() {
        parts.push(unwrap(&summary));
    }
    if !highlights.is_empty() {
        parts.push(format!("{HIGHLIGHTS}\n\n{}", unwrap(&highlights)));
    }
    parts.push(format!(
        "Every change is in [CHANGELOG.md]({CHANGELOG_URL}/{tag}/CHANGELOG.md), \
         which every download also includes."
    ));
    Ok(parts.join("\n\n") + "\n")
}

/// Joins each paragraph's and list item's wrapped lines into one: GitHub
/// renders every newline in a release's notes as a line break. A line that
/// starts a list item, or follows or is a heading, stays on its own; a text
/// with a fenced block is left as written, since a block's lines are its own.
fn unwrap(text: &str) -> String {
    if text.contains("```") {
        return text.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let joins = out
            .last()
            .is_some_and(|last| !last.trim().is_empty() && !last.starts_with('#'))
            && !line.trim().is_empty()
            && !line.starts_with('#')
            && !is_list_item(line);
        match out.last_mut() {
            Some(last) if joins => {
                last.push(' ');
                last.push_str(line.trim());
            }
            _ => out.push(line.trim_end().to_string()),
        }
    }
    out.join("\n")
}

/// `- `, `* `, `+ ` or `1. `, after any indentation.
fn is_list_item(line: &str) -> bool {
    let rest = line.trim_start();
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    matches!(rest.as_bytes().first(), Some(b'-' | b'*' | b'+'))
        && rest.as_bytes().get(1) == Some(&b' ')
        || digits > 0 && rest[digits..].starts_with(". ")
}

fn is_date(s: &str) -> bool {
    let s = s.trim();
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 {
                b == b'-'
            } else {
                b.is_ascii_digit()
            }
        })
}

/// The bench fingerprint PLAN's checkpoint declares for the source in this
/// commit: the `fingerprint **N` of its Development head row. The Released
/// baseline row above it names the last release, which a candidate carrying
/// a new fingerprint does not match.
pub fn declared_fingerprint(plan: &str) -> Result<u64> {
    fingerprint_in(
        checkpoint_row(plan, "Development head")?,
        "Development head",
    )
}

/// A release commit marks its own version released: PLAN's Released
/// baseline row names that version, at the fingerprint the Development head
/// row declares. Returns that fingerprint.
pub fn release_marked_in_plan(plan: &str, version: &str) -> Result<u64> {
    let declared = declared_fingerprint(plan)?;
    let row = checkpoint_row(plan, "Released baseline")?;
    let released = bold_versions(row)
        .next()
        .ok_or_else(|| "PLAN's Released baseline row names no **X.Y.Z** version".to_string())?;
    if released != version {
        return Err(format!(
            "PLAN's Released baseline row names {released}; the release commit must mark {version} released"
        ));
    }
    let released_nodes = fingerprint_in(row, "Released baseline")?;
    if released_nodes != declared {
        return Err(format!(
            "PLAN's Released baseline fingerprint {released_nodes} differs from the Development head's {declared}"
        ));
    }
    Ok(declared)
}

/// The one line of PLAN's checkpoint table that starts `| <name> |`.
fn checkpoint_row<'a>(plan: &'a str, name: &str) -> Result<&'a str> {
    let prefix = format!("| {name} |");
    let mut rows = plan.lines().filter(|l| l.starts_with(&prefix));
    let row = rows
        .next()
        .ok_or_else(|| format!("docs/PLAN.md has no `{prefix}` checkpoint row"))?;
    if rows.next().is_some() {
        return Err(format!("docs/PLAN.md has more than one `{prefix}` row"));
    }
    Ok(row)
}

/// The number after the row's first `fingerprint **`, thousands commas removed.
fn fingerprint_in(row: &str, name: &str) -> Result<u64> {
    let marker = "fingerprint **";
    let start = row
        .find(marker)
        .ok_or_else(|| format!("PLAN's {name} row carries no `fingerprint **N`"))?
        + marker.len();
    let digits: String = row[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == ',')
        .filter(char::is_ascii_digit)
        .collect();
    digits
        .parse()
        .map_err(|_| format!("PLAN's {name} row has no number after `fingerprint **`"))
}

/// The row's bold `**X.Y.Z**` spans, in order.
fn bold_versions(row: &str) -> impl Iterator<Item = &str> {
    row.split("**")
        .skip(1)
        .step_by(2)
        .filter(|span| version_of_tag(&format!("v{span}")).is_ok())
}

/// A release is cut from the default branch. A patch release that cannot
/// wait for it (the branch already holds unreleased work) is cut from a
/// temporary branch of its line's first release, so its commit descends from
/// `vX.Y.0`, which is on the default branch. Returns where HEAD was found.
fn ensure_on_base(version: &str, base: &str) -> Result<String> {
    if is_ancestor("HEAD", base)? {
        return Ok(format!("HEAD on {base}"));
    }
    let Some(line) = line_start_tag(version) else {
        return Err(format!(
            "HEAD is not reachable from {base}; a release is cut from the default branch"
        ));
    };
    if is_ancestor(&line, "HEAD")? && is_ancestor(&line, base)? {
        return Ok(format!(
            "HEAD on a patch branch from {line}, which is on {base}"
        ));
    }
    Err(format!(
        "HEAD is neither reachable from {base} nor a descendant of {line} on {base}; \
         a patch release is cut from a branch of its line's first release"
    ))
}

/// The first release of a patch version's line (`2.6.3` -> `v2.6.0`); none
/// for an `X.Y.0`, which has no line to descend from.
pub fn line_start_tag(version: &str) -> Option<String> {
    let (line, patch) = version.rsplit_once('.')?;
    (patch != "0").then(|| format!("v{line}.0"))
}

/// `git merge-base --is-ancestor`: exit 0 is yes, 1 is no, anything else
/// (an unknown ref) is an error rather than a no.
fn is_ancestor(ancestor: &str, descendant: &str) -> Result<bool> {
    let status = Command::new("git")
        .args(["merge-base", "--is-ancestor", ancestor, descendant])
        .status()
        .map_err(|e| format!("git: {e}"))?;
    match status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "git merge-base --is-ancestor {ancestor} {descendant} failed"
        )),
    }
}

/// `--notes` may name a directory that does not exist yet.
pub fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_version_belongs_to_its_lines_first_release() {
        assert_eq!(line_start_tag("2.6.1").as_deref(), Some("v2.6.0"));
        assert_eq!(line_start_tag("2.6.10").as_deref(), Some("v2.6.0"));
        assert_eq!(line_start_tag("3.0.2").as_deref(), Some("v3.0.0"));
        assert_eq!(line_start_tag("2.6.0"), None);
    }

    #[test]
    fn only_a_plain_three_number_tag_is_a_release() {
        assert_eq!(version_of_tag("v2.5.0").unwrap(), "2.5.0");
        for bad in [
            "2.5.0",
            "v2.5",
            "v2.5.0-dev",
            "arm/p46-root-relief",
            "oracle/hybrid",
            "v2.5.0.1",
        ] {
            assert!(version_of_tag(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_package_version_is_read_not_a_dependency_version() {
        let manifest = "[package]\nname = \"rarog\"\nversion = \"2.5.0\"\n\n[dependencies]\nfoo = { version = \"9.9.9\" }\n";
        assert_eq!(manifest_version(manifest).unwrap(), "2.5.0");
        assert!(manifest_version("[dependencies]\nfoo = { version = \"1\" }\n").is_err());
    }

    const PLAN: &str = "## Current checkpoint\n\n| Item | Value |\n|---|---|\n\
        | Released baseline | **2.4.0** on `master`; fingerprint **7,601,220 / EBF 2.474** |\n\
        | Development head | `dev`, version **2.5.0**; fingerprint **11,171,726 / EBF 2.512** |\n";

    #[test]
    fn the_declared_fingerprint_is_the_development_heads_not_the_first_in_the_file() {
        assert_eq!(declared_fingerprint(PLAN).unwrap(), 11_171_726);
        assert!(
            declared_fingerprint("| Released baseline | fingerprint **7,601,220** |\n").is_err()
        );
        let twice = format!("{PLAN}| Development head | fingerprint **1** |\n");
        assert!(declared_fingerprint(&twice).is_err());
        assert!(declared_fingerprint(include_str!("../../docs/PLAN.md")).is_ok());
    }

    #[test]
    fn a_release_commit_marks_its_version_released_at_the_declared_fingerprint() {
        // The previous release still standing as the baseline is refused.
        assert!(release_marked_in_plan(PLAN, "2.5.0").is_err());
        let marked = PLAN.replace(
            "**2.4.0** on `master`; fingerprint **7,601,220 / EBF 2.474**",
            "**2.5.0** on `master`; fingerprint **11,171,726 / EBF 2.512**",
        );
        assert_eq!(
            release_marked_in_plan(&marked, "2.5.0").unwrap(),
            11_171_726
        );
        assert!(release_marked_in_plan(&marked, "2.5.1").is_err());
        let stale_fingerprint = PLAN.replace("**2.4.0** on", "**2.5.0** on");
        assert!(release_marked_in_plan(&stale_fingerprint, "2.5.0").is_err());
    }

    const TAG: &str = "v2.8.0";
    const LINK: &str = "Every change is in [CHANGELOG.md](https://github.com/maelic13/rarog/blob/v2.8.0/CHANGELOG.md), which every download also includes.";

    #[test]
    fn the_notes_are_the_summary_and_the_highlights_and_a_link() {
        let section = "Fixes and a new\nsearch.\n\nIt is stronger.\n\n### Highlights\n\n- **One.** A point\n  that wraps.\n- Two.\n  - A nested\n    item.\n\n### Fixed\n\n- A detail\n  left out.\n";
        assert_eq!(
            release_notes(section, TAG).unwrap(),
            format!(
                "Fixes and a new search.\n\nIt is stronger.\n\n### Highlights\n\n\
                 - **One.** A point that wraps.\n- Two.\n  - A nested item.\n\n{LINK}\n"
            )
        );
    }

    #[test]
    fn a_summary_alone_or_highlights_alone_make_a_page() {
        assert_eq!(
            release_notes("A summary,\nwrapped.\n\n### Added\n\n- Detail.\n", TAG).unwrap(),
            format!("A summary, wrapped.\n\n{LINK}\n")
        );
        assert_eq!(
            release_notes(
                "### Highlights\n\n- The point.\n\n### Added\n\n- Detail.\n",
                TAG
            )
            .unwrap(),
            format!("### Highlights\n\n- The point.\n\n{LINK}\n")
        );
        // Highlights that are not the first heading still stand apart from
        // the summary above the first heading.
        assert_eq!(
            release_notes(
                "Summary.\n\n### Added\n\n- Detail.\n\n### Highlights\n\n- Point.\n",
                TAG
            )
            .unwrap(),
            format!("Summary.\n\n### Highlights\n\n- Point.\n\n{LINK}\n")
        );
    }

    #[test]
    fn a_section_with_neither_summary_nor_highlights_is_refused() {
        for section in [
            "### Added\n\n- Detail.\n",
            "### Highlights\n\n### Added\n\n- Detail.\n",
            "### Highlights\n",
        ] {
            let err = release_notes(section, TAG).unwrap_err();
            assert!(err.contains("neither"), "{err}");
        }
    }

    #[test]
    fn paragraphs_and_items_become_single_lines_and_a_fence_is_left_alone() {
        assert_eq!(unwrap("a\nb\n\nc\nd\ne"), "a b\n\nc d e");
        assert_eq!(
            unwrap("- one\n  wraps\n- two\n1. three\n   wraps"),
            "- one wraps\n- two\n1. three wraps"
        );
        assert_eq!(unwrap("text\n#### Sub\nmore"), "text\n#### Sub\nmore");
        assert_eq!(unwrap("trailing   \nspace  "), "trailing space");
        let fenced = "Run:\n```\ncargo xtask build\n--native\n```";
        assert_eq!(unwrap(fenced), fenced);
        assert!(is_list_item("  * x") && is_list_item("12. x"));
        assert!(!is_list_item("-x") && !is_list_item("2.5 million") && !is_list_item("**bold** x"));
    }

    #[test]
    fn a_dated_section_of_the_changelog_becomes_a_page_without_its_details() {
        let changelog = include_str!("../../CHANGELOG.md");
        let section = changelog_section(changelog, "2.7.0").unwrap();
        let page = release_notes(&section, "v2.7.0").unwrap();
        assert!(page.starts_with("Fixes and new downloads. 2.7.0 fixes many search, clock"));
        assert!(page.ends_with("which every download also includes.\n"));
        assert!(!page.contains("### Added") && !page.contains("LargePages"));
        assert_eq!(page.matches("\n\n").count(), 1, "{page}");
    }

    #[test]
    fn the_dated_section_body_is_extracted_and_an_undated_or_missing_one_refused() {
        let changelog = "# Changelog\n\n## [Unreleased]\n\n## [2.5.0] - 2026-10-04\n\nA new search.\n\n### Added\n\n- `MultiPV`.\n\n## [2.4.0] - 2026-09-11\n\nOlder.\n";
        assert_eq!(
            changelog_section(changelog, "2.5.0").unwrap(),
            "A new search.\n\n### Added\n\n- `MultiPV`.\n"
        );
        assert_eq!(changelog_section(changelog, "2.4.0").unwrap(), "Older.\n");
        assert!(changelog_section(changelog, "2.6.0").is_err());
        assert!(changelog_section("## [2.5.0]\n\nundated\n", "2.5.0").is_err());
        assert!(
            changelog_section(
                "## [2.5.0] - 2026-10-04\n\n## [2.4.0] - 2026-09-11\nx\n",
                "2.5.0"
            )
            .is_err()
        );
    }
}
