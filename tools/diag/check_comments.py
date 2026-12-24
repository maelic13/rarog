#!/usr/bin/env python3
"""Keep the engine's source free of words that say nothing about the code.

The rule is `docs/rules/engine.md`, *Names* and *Comments*. This check reads
every tracked text file under `src/`, `tests/`, `benches/` and `xtask/`, with
`build.rs` and `Cargo.toml`, and fails on:

1. **Another engine's name**, anywhere in the file.
2. **A roadmap or ledger number**, or a document's name, in a comment or a
   string: the reason stands in the sentence or it is not given.
3. **A numbered step**, and wording that says where code came from ("the
   port", "the donor's form") in place of what it does.
4. **A file that does not exist**, named in a comment.

With `--against <repository>@<revision>` it also lists the comments that share
a run of words with that tree's, and fails from MAX_RUN words. That needs the
other project's clone, so it is run by hand before a change that was written
with another engine's source open.

Usage:
    python tools/diag/check_comments.py [--against D:/code/stockfish@sf_19]
"""

import argparse
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
SCOPE = ["src", "tests", "benches", "xtask", "build.rs", "Cargo.toml"]
TEXT = {".rs", ".toml", ".epd", ".tsv", ".md"}

ENGINES = re.compile(
    r"\b(stockfish|reckless|basilisk|manta|sabertooth|hydra|whitespine|beast|whitebox|"
    r"triumviratus|ethereal|berserk|komodo|dragon|houdini|rybka|crafty|fruit|glaurung|critter|"
    r"koivisto|weiss|lynx|clockwork|sirius|obsidian|viridithas|coda|leela|lc0|shredder|hiarcs|"
    r"igel|rofchade|sf_?1[0-9]|fishtest)\b", re.I)
NUMBERS = re.compile(
    r"\b(RAR|BAS|PROTO|ADR|RUST|EVAL|DRIVER)-[A-Z]?\d+|\b[A-H]\d?\.\d+(\.\d+)*\b(?!\w)|\b[Pp]hase ([A-H]\d?|\d)\b|"
    r"\b(GUIDE|EXPERIMENTS|PROCESS|HISTORY|AGENTS|PLAN)\b|\bmaintainer|\bdocs/|\banalysis/")
ORIGIN = re.compile(
    r"\b[Ss]tep \d+\b|\bthe port\b|\bthe port's\b|\bported from\b|\bdonor|\boracle's\b|"
    r"\breference (search|engine|build|evaluation|implementation)\b|\b(other|another|top|strong) engines?\b|"
    r"\blike \w+ does\b", re.I)
NAMED = re.compile(r"[\w./-]*\w\.(?:rs|py|epd|tsv|ps1)\b")

# The release tool reads PLAN's checkpoint, which is what it is for, and the
# build tool names the rustc source a symbol comes from.
EXEMPT = {
    "xtask/src/release.rs": {"number"},
    "xtask/src/main.rs": {"number"},
}
KNOWN_ABSENT = {"fma.rs"}

WORDS = 6
MAX_RUN = 9


def comment_of(line: str, suffix: str) -> str:
    """The comment on a line, and the strings of a Rust one: a test's reason
    to be ignored is read like a comment."""
    if suffix == ".rs":
        comment = re.search(r"(?:^|\s)//.*", line)
        ignored = re.search(r"#\[ignore = \"(.*)\"\]", line)
        return (comment[0] if comment else "") + (ignored[1] if ignored else "")
    if suffix == ".md":
        return line
    return line[line.index("#"):] if "#" in line and suffix != ".epd" else \
        line if suffix == ".epd" and (line.startswith("#") or ";" in line) else ""


def check_text(name: str, text: str, files: set[str]) -> list[str]:
    suffix, problems = pathlib.PurePosixPath(name).suffix, []
    skip, base_names = EXEMPT.get(name, set()), {pathlib.PurePosixPath(f).name for f in files}
    for number, line in enumerate(text.splitlines(), 1):
        comment = comment_of(line, suffix)
        found = [("names another engine", m[0]) for m in ENGINES.finditer(line)]
        if "number" not in skip:
            found += [("cites a plan, a document or a person", m[0]) for m in NUMBERS.finditer(comment)]
        found += [("says where code came from, or numbers a step", m[0]) for m in ORIGIN.finditer(comment)]
        if suffix == ".rs":
            found += [("names a file that does not exist", m) for m in NAMED.findall(comment)
                      if pathlib.PurePosixPath(m).name not in base_names | KNOWN_ABSENT]
        problems += [f"{name}:{number}: {why}: {what}" for why, what in found]
    return problems


def blocks(text: str):
    """(line, words) of each comment block of a C++ or Rust file."""
    run, start = [], 0
    for number, line in enumerate(text.splitlines() + [""], 1):
        whole = re.match(r"\s*//[/!]?(.*)", line)
        if whole:
            start = start if run else number
            run.append(whole[1])
            continue
        if run:
            yield start, re.findall(r"[a-z0-9]+", " ".join(run).lower())
            run = []
        if trailing := re.search(r"(?<![:\"'])//[/!]?\s(.*)$", line):
            yield number, re.findall(r"[a-z0-9]+", trailing[1].lower())


def git(repository, *arguments) -> str:
    done = subprocess.run(["git", "-C", str(repository), *arguments], capture_output=True, check=True)
    return done.stdout.decode("utf-8", "replace")


def shared_runs(ours: dict[str, str], theirs: list[str]) -> list[tuple[int, str]]:
    known = set()
    for text in theirs:
        for _, words in blocks(text):
            known.update(tuple(words[i:i + WORDS]) for i in range(len(words) - WORDS + 1))
    found = []
    for name, text in ours.items():
        for line, words in blocks(text):
            i = 0
            while i <= len(words) - WORDS:
                j = i
                while tuple(words[j:j + WORDS]) in known:
                    j += 1
                if j > i:
                    found.append((j - i + WORDS - 1, f"{name}:{line}: {' '.join(words[i:j + WORDS - 1])}"))
                i = max(j, i + 1)
    return sorted(found, reverse=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--against", metavar="REPOSITORY@REVISION")
    options = parser.parse_args()

    files = set(git(ROOT, "ls-files").splitlines())
    names = [f for f in git(ROOT, "ls-files", *SCOPE).splitlines()
             if pathlib.PurePosixPath(f).suffix in TEXT]
    texts = {name: (ROOT / name).read_text(encoding="utf-8") for name in names}
    problems = [p for name, text in texts.items() for p in check_text(name, text, files)]

    if options.against:
        repository, revision = options.against.rsplit("@", 1)
        theirs = [git(repository, "show", f"{revision}:{path}")
                  for path in git(repository, "ls-tree", "-r", "--name-only", revision).splitlines()
                  if re.search(r"\.(cpp|cc|c|h|hpp|rs)$", path)]
        runs = shared_runs({n: t for n, t in texts.items() if n.endswith(".rs")}, theirs)
        for length, where in runs:
            print(f"  {length} words shared: {where}")
            if length >= MAX_RUN:
                problems.append(f"{where} ({length} words, shared with {options.against})")

    for problem in problems:
        print(problem, file=sys.stderr)
    print(f"{len(names)} source files: {len(problems) or 'no'} comment problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
