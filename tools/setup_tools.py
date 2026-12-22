"""Stage the pinned Colosseum CLI and the opening book.

    python tools/setup_tools.py [--book-source DIR]

Run it after cloning and whenever tools/colosseum/colosseum.pin.json changes. The
release archive is checked against the pin's digest before it is opened, and the
program inside it against its own. The book is not in Git: it is copied from
--book-source when it is not staged yet.

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import os
import pathlib
import shutil
import tarfile
import tempfile
import urllib.request
import zipfile

from harness import CLI, Refused, load_project, pinned_cli, read_pin, run_tool, sha256, this_platform


def stage_runner() -> None:
    pin, build = read_pin(), this_platform()
    if CLI.is_file() and sha256(CLI) == pin["builds"][build]["sha256"]:
        return
    stated = pin["builds"][build]
    with tempfile.TemporaryDirectory() as folder:
        archive = pathlib.Path(folder) / stated["archive"]
        print(f"Downloading {stated['archive']}")
        urllib.request.urlretrieve(f"{pin['release']}/{stated['archive']}", archive)
        if (digest := sha256(archive)) != stated["archive_sha256"]:
            raise Refused(f"the downloaded {archive.name} is {digest}, not the pinned {stated['archive_sha256']}")
        opened = pathlib.Path(folder) / "opened"
        if archive.suffix == ".zip":
            with zipfile.ZipFile(archive) as stream:
                stream.extractall(opened)
        else:
            with tarfile.open(archive) as stream:
                stream.extractall(opened, filter="data")
        found = list(opened.rglob(CLI.name))
        if len(found) != 1 or sha256(found[0]) != stated["sha256"]:
            raise Refused(f"{archive.name} does not hold the pinned {CLI.name}")
        CLI.parent.mkdir(parents=True, exist_ok=True)
        # Replaced in one step, so a run that is starting never sees half a program.
        staged = CLI.with_name(CLI.name + ".new")
        shutil.copy2(found[0], staged)
        os.replace(staged, CLI)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--book-source", type=pathlib.Path, help="the directory that holds the book")
    args = parser.parse_args()
    stage_runner()
    print(f"Runner: {pinned_cli().version}")
    project = load_project()
    book = project["book"]
    source = args.book_source or pathlib.Path(project.get("book_source", ""))
    if not book.is_file():
        if not (source / book.name).is_file():
            raise Refused(f"{book.name} is not staged and not in {source}; name its directory with --book-source")
        book.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source / book.name, book)
    print(f"Book: {book} {sha256(book)}")
    return 0


if __name__ == "__main__":
    run_tool(main)
