#!/usr/bin/env python3
"""A phase's closing sweep: what leaves the tree for local/.

The tree holds the engine, what builds, tests and releases it, the documents
and the tools in use. A ledger record, an analysis, an arm recipe or a study's
script stays tracked while a kept document or kept code names it. When a phase
closes, its text leaves PLAN for its summary (PROCESS, *Phase close and the
local folder*), and this sweep untracks whatever nothing kept names any more
and moves the bytes to `local/`, the one untracked root, at the same relative
path. Nothing is deleted, and Git's history keeps every swept file.

What is kept:

- every file outside `docs/`, `analysis/` and `tools/`, and the named
  documents and rule files below: the roots;
- a file a root names: by its path (from the repository or from the citing
  file), by its ledger ID (`RAR-X12` is `docs/experiments/RAR-X12.md`), or,
  from code, by a tools script's module or file name;
- from kept code, the code and data it names in turn (a file is also named
  by its bare file name, when no other file has it), and its `test_` file;
- a kept file's sidecar: `<file>.manifest.txt`, `.manifest.json` or `.sha256`.

A record or analysis that is kept does not keep what it cites: followed to
the end, the records' links to each other keep nearly everything. PLAN keeps
what it names, all of it, so reduce PLAN first. EXPERIMENTS keeps only what
its open retry map names; its index rows, HISTORY, GUIDE and the analysis
index name everything and keep nothing.

  python tools/diag/phase_sweep.py               # counts by group; changes nothing
  python tools/diag/phase_sweep.py --list GROUP  # that group's files, and what keeps each
  python tools/diag/phase_sweep.py --apply       # untrack what goes, move it to local/,
                                                 # turn links to it into plain text
  python tools/diag/phase_sweep.py --links       # exit 1 if a tracked document links to
                                                 # a file that is not tracked
  python tools/diag/phase_sweep.py --move PATH.. # untrack and move the named files or
                                                 # folders whatever names them: another
                                                 # engine's code (docs/rules/evidence.md)
"""
from __future__ import annotations

import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path, PurePosixPath
from typing import Callable

ROOT = Path(__file__).resolve().parents[2]
LOCAL = "local"

SWEEPABLE = ("docs/", "analysis/", "tools/")
ROOT_PREFIXES = ("docs/rules/",)
ROOT_FILES = {"docs/PROCESS.md", "docs/EXPERIMENTS.md", "docs/PLAN.md", "docs/HISTORY.md"}
# Documents that index or retell the others: roots that keep nothing by naming it.
# Histories and indexes name everything; Git's attribute and ignore files
# follow the files, they are no reason to keep one.
NAMES_NOTHING = {"docs/HISTORY.md", "GUIDE.md", "analysis/README.md", ".gitattributes",
                 ".gitignore"}
RETRY_MAP = "## 9. Open retry map"
# A folder named as a kind of file, not as its contents.
NO_EXPAND = {"tools/diag", "docs/experiments", "analysis/arm_patches", "docs/archive",
             "analysis/archive", "docs/rules", "analysis", "tools", "docs"}
BINARY = {".png", ".jpg", ".ico", ".svg", ".bin", ".pdf", ".webp", ".exe", ".dll"}
CODE = {".py", ".ps1", ".sh", ".rs", ".yml", ".toml"}

LEDGER_ID = re.compile(r"\bRAR-[A-Z]+\d+[a-z]?\b")
PATHLIKE = re.compile(r"(?<![A-Za-z0-9_])((?:\.\./)*(?:[A-Za-z0-9_.-]+/)+[A-Za-z0-9_.-]+)")
MD_LINK = re.compile(r"\[([^\]\n]*)\]\(([^)#\s]+)(#[^)\s]*)?\)")
PY_IMPORT = re.compile(r"^\s*(?:from|import)\s+([A-Za-z_][A-Za-z0-9_]*)", re.M)
SCRIPT_NAME = re.compile(r"[A-Za-z0-9_.-]+\.(?:py|ps1|sh)\b")
FILE_NAME = re.compile(r"[A-Za-z0-9_][A-Za-z0-9_.-]*\.[A-Za-z0-9]+")
SIDECARS = (".manifest.txt", ".manifest.json", ".sha256")


def is_root(path: str) -> bool:
    return (not path.startswith(SWEEPABLE)) or path in ROOT_FILES or path.startswith(ROOT_PREFIXES)


def resolve(base_dir: str, ref: str) -> str:
    """`ref` as written in a file of `base_dir`, as a repository path."""
    parts: list[str] = []
    for part in (PurePosixPath(base_dir) / ref).parts:
        if part == "..":
            if parts:
                parts.pop()
        elif part != ".":
            parts.append(part)
    return "/".join(parts)


def retry_map(text: str) -> str:
    start = text.find(RETRY_MAP)
    if start < 0:
        return ""
    end = text.find("\n## ", start + len(RETRY_MAP))
    return text[start:] if end < 0 else text[start:end]


def naming_text(path: str, text: str) -> str:
    """The part of a root's text whose names keep files."""
    if path in NAMES_NOTHING:
        return ""
    if path == "docs/EXPERIMENTS.md":
        return retry_map(text)
    return text


def keep_set(tracked: set[str], read: Callable[[str], str]) -> tuple[set[str], dict[str, str]]:
    """The kept files, and for each one that is not a root, the file that keeps it."""
    by_name: dict[str, set[str]] = defaultdict(set)
    data_by_name: dict[str, set[str]] = defaultdict(set)
    names_in_tree: dict[str, int] = defaultdict(int)
    for path in tracked:
        names_in_tree[PurePosixPath(path).name] += 1
    for path in tracked:
        if path.startswith(("docs/", "analysis/")):
            # A test may read a note by a path it joins from parts.
            data_by_name[PurePosixPath(path).name].add(path)
        if not path.startswith("tools/"):
            continue
        if PurePosixPath(path).suffix in {".py", ".ps1", ".sh"}:
            by_name[PurePosixPath(path).name].add(path)
            by_name[PurePosixPath(path).stem].add(path)
        else:
            data_by_name[PurePosixPath(path).name].add(path)
    records = {PurePosixPath(p).stem: p for p in tracked if p.startswith("docs/experiments/RAR-")}

    def named_path(base_dir: str, ref: str) -> set[str]:
        # Punctuation ends a name; dots that open one are a path (`../analysis/x.md`).
        ref = ref.lstrip("`'\"<").rstrip("`'\"<>.,;:)").rstrip("/")
        found: set[str] = set()
        for candidate in {ref, resolve(base_dir, ref)}:
            if candidate in tracked:
                found.add(candidate)
            elif candidate not in NO_EXPAND and "/" in candidate and len(candidate) > 6:
                prefix = candidate + "/"
                found.update(p for p in tracked if p.startswith(prefix))
        return found

    def names(path: str, text: str) -> set[str]:
        base_dir = str(PurePosixPath(path).parent)
        found = {records[i] for i in LEDGER_ID.findall(text) if i in records}
        for match in PATHLIKE.finditer(text):
            found |= named_path(base_dir, match.group(1))
        for match in MD_LINK.finditer(text):
            found |= named_path(base_dir, match.group(2))
        if PurePosixPath(path).suffix in CODE:
            for module in PY_IMPORT.findall(text):
                found |= {p for p in by_name.get(module, ()) if p.endswith(".py")}
            for name in SCRIPT_NAME.findall(text):
                found |= by_name.get(name, set())
            # Code reads a data file by its bare name; a name several files
            # share (README.md, Cargo.toml) says nothing.
            for name in set(FILE_NAME.findall(text)):
                if len(data_by_name.get(name, ())) == 1 and names_in_tree[name] == 1:
                    found |= data_by_name[name]
        found.discard(path)
        return found

    kept: set[str] = set()
    why: dict[str, str] = {}
    todo = sorted(p for p in tracked if is_root(p))
    roots = set(todo)
    while todo:
        path = todo.pop()
        if path in kept:
            continue
        kept.add(path)
        suffix = PurePosixPath(path).suffix
        if path.startswith("tools/") and not PurePosixPath(path).name.startswith("test_"):
            for ext in (".py", ".ps1"):
                test = "tools/diag/test_" + PurePosixPath(path).stem + ext
                if test in tracked and test not in kept:
                    why.setdefault(test, path)
                    todo.append(test)
        for sidecar in SIDECARS:
            if path + sidecar in tracked and path + sidecar not in kept:
                why.setdefault(path + sidecar, path)
                todo.append(path + sidecar)
        if suffix in BINARY:
            continue
        # A kept record or analysis does not keep what it cites; kept code does.
        if path not in roots and suffix not in CODE:
            continue
        for named in names(path, naming_text(path, read(path))):
            if named not in kept:
                why.setdefault(named, path)
                todo.append(named)
    # A test whose subject is not a tools file by name tests something kept.
    stems = {PurePosixPath(p).stem for p in tracked if p.startswith("tools/")}
    for path in tracked:
        if path.startswith("tools/diag/test_") and PurePosixPath(path).stem[5:] not in stems:
            if path not in kept:
                kept.add(path)
                why[path] = "a test without a subject by name"
    return kept, why


def unlink(text: str, base_dir: str, gone: set[str]) -> tuple[str, int]:
    """`text` with each markdown link to a file in `gone` replaced by its link text."""
    count = 0

    def plain(match: re.Match[str]) -> str:
        nonlocal count
        target = match.group(2)
        if "://" in target or target.startswith("mailto:"):
            return match.group(0)
        if resolve(base_dir, target) in gone or target in gone:
            count += 1
            return match.group(1)
        return match.group(0)

    return MD_LINK.sub(plain, text), count


def dangling_links(tracked: set[str], read: Callable[[str], str]) -> list[str]:
    """Markdown links in tracked documents to repository files that are not tracked."""
    found = []
    folders = {str(PurePosixPath(p).parent) for p in tracked}
    for path in sorted(p for p in tracked if p.endswith(".md")):
        base_dir = str(PurePosixPath(path).parent)
        for match in MD_LINK.finditer(read(path)):
            target = match.group(2)
            if "://" in target or target.startswith(("mailto:", "<")):
                continue
            target_path = resolve(base_dir, target).rstrip("/")
            if target_path not in tracked and target_path not in folders and target_path != "":
                found.append(f"{path}: link to {target}, not tracked")
    return found


def group(path: str) -> str:
    parts = path.split("/")
    if parts[0] in ("docs", "analysis", "tools") and len(parts) > 2:
        return parts[0] + "/" + parts[1]
    return parts[0] if len(parts) > 1 else "(top level)"


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True,
                          check=True).stdout


def read_tracked(path: str) -> str:
    try:
        return (ROOT / path).read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


def rewrite(path: str, change: Callable[[str], str]) -> bool:
    """Apply `change` to a file's text, keeping its line endings byte for byte."""
    raw = (ROOT / path).read_bytes()
    text = raw.decode("utf-8")
    new = change(text)
    if new == text:
        return False
    (ROOT / path).write_bytes(new.encode("utf-8"))
    return True


def apply(going: list[str], kept: set[str]) -> int:
    ignored = subprocess.run(["git", "check-ignore", "-q", f"{LOCAL}/probe"], cwd=ROOT)
    if ignored.returncode != 0:
        print(f"FAIL: {LOCAL}/ is not ignored by Git; nothing was changed")
        return 1
    clashes = []
    for path in going:
        target = ROOT / LOCAL / path
        if target.exists() and target.read_bytes() != (ROOT / path).read_bytes():
            clashes.append(path)
    if clashes:
        print(f"FAIL: {len(clashes)} files already under {LOCAL}/ with other bytes; "
              "nothing was changed")
        for path in clashes[:20]:
            print("  " + path)
        return 1
    gone = set(going)
    for start in range(0, len(going), 100):
        git("rm", "--cached", "-q", "--", *going[start:start + 100])
    for path in going:
        target = ROOT / LOCAL / path
        target.parent.mkdir(parents=True, exist_ok=True)
        os.replace(ROOT / path, target)
        folder = (ROOT / path).parent
        while folder != ROOT and not any(folder.iterdir()):
            folder.rmdir()
            folder = folder.parent
    links = 0
    files = 0
    for path in sorted(p for p in kept if p.endswith(".md")):
        base_dir = str(PurePosixPath(path).parent)
        counted = [0]

        def change(text: str) -> str:
            new, counted[0] = unlink(text, base_dir, gone)
            return new

        if rewrite(path, change):
            links += counted[0]
            files += 1
    gone_ids = {PurePosixPath(p).stem for p in going if p.startswith("docs/experiments/RAR-")}
    exempt = "tools/diag/disposition_exempt.txt"
    if (ROOT / exempt).exists():
        rewrite(exempt, lambda text: "".join(
            line for line in text.splitlines(keepends=True) if line.strip() not in gone_ids))
    print(f"untracked and moved to {LOCAL}/: {len(going)} files; "
          f"{links} links made plain text in {files} documents")
    return 0


def main(argv: list[str]) -> int:
    tracked = {p for p in git("ls-files").split("\n") if p}
    if "--links" in argv:
        found = dangling_links(tracked, read_tracked)
        for line in found:
            print(line)
        print(f"{len(found)} links to files that are not tracked")
        return 1 if found else 0
    if "--move" in argv:
        # A file that must leave whatever names it: another engine's code.
        named = argv[argv.index("--move") + 1:]
        moving = sorted(p for p in tracked
                        if any(p == n or p.startswith(n.rstrip("/") + "/") for n in named))
        missing = [n for n in named
                   if not any(p == n or p.startswith(n.rstrip("/") + "/") for p in moving)]
        if missing or not moving:
            print(f"FAIL: not tracked: {', '.join(missing) or 'nothing named'}; nothing was changed")
            return 1
        return apply(moving, tracked - set(moving))
    kept, why = keep_set(tracked, read_tracked)
    going = sorted(tracked - kept)
    size = {p: (ROOT / p).stat().st_size for p in tracked if (ROOT / p).exists()}
    stats: dict[str, list[int]] = defaultdict(lambda: [0, 0, 0, 0])
    for path in tracked:
        row = stats[group(path)]
        offset = 0 if path in kept else 2
        row[offset] += 1
        row[offset + 1] += size.get(path, 0)
    print(f"kept {len(kept)} files, {sum(size.get(p, 0) for p in kept) / 1e6:.2f} MB; "
          f"goes {len(going)} files, {sum(size.get(p, 0) for p in going) / 1e6:.2f} MB")
    for name in sorted(stats, key=lambda g: -(stats[g][1] + stats[g][3])):
        k, ks, g, gs = stats[name]
        print(f"  {name:28s} kept {k:4d} {ks / 1e3:8.0f} KB   goes {g:4d} {gs / 1e3:8.0f} KB")
    if "--list" in argv:
        wanted = argv[argv.index("--list") + 1]
        for path in sorted(tracked):
            if group(path) == wanted:
                if path in kept:
                    print(f"KEEP {path}  <- {why.get(path, 'root')}")
                else:
                    print(f"GO   {path}")
    if "--apply" in argv:
        return apply(going, kept)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
