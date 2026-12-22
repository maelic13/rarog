"""The tools two or more engine projects share, held to one text.

    python tools/diag/check_shared.py                    this checkout against its list
    python tools/diag/check_shared.py --against OTHER    and against another checkout
    python tools/diag/check_shared.py --write            after a change made on purpose

tools/shared_tools.json names each shared file with its SHA-256 and gives the set
a version. Text is hashed with LF line endings, because checkouts differ in them;
a file under "data" is hashed byte for byte. A shared file is changed in one
project, listed again with --write, which raises the version, and copied to the
others.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
LIST = "tools/shared_tools.json"


def digest(path: pathlib.Path, text: bool) -> str:
    content = path.read_bytes()
    return hashlib.sha256(content.replace(b"\r\n", b"\n") if text else content).hexdigest()


def current(root: pathlib.Path, listed: dict) -> dict:
    """The listed files as they are in `root`; one that is missing has no hash."""
    return {group: {name: digest(root / name, group == "text") if (root / name).is_file() else None
                    for name in listed[group]} for group in ("text", "data")}


def differences(listed: dict, found: dict) -> list[str]:
    return [f"{name}: {'missing' if found[group][name] is None else 'differs'}"
            for group in ("text", "data") for name in listed[group] if found[group][name] != listed[group][name]]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--against", type=pathlib.Path, help="another project's checkout")
    parser.add_argument("--write", action="store_true", help="list this checkout's files as they are")
    args = parser.parse_args(argv)
    listed = json.loads((ROOT / LIST).read_text(encoding="utf-8"))
    found = current(ROOT, listed)
    if args.write:
        if None in {*found["text"].values(), *found["data"].values()}:
            print("\n".join(differences(listed, found)), file=sys.stderr)
            return 1
        if any(found[group] != listed[group] for group in found):
            text = json.dumps({"version": listed["version"] + 1, **found}, indent=2) + "\n"
            (ROOT / LIST).write_text(text, encoding="utf-8", newline="\n")
        return 0
    failures = [f"here, {line}" for line in differences(listed, found)]
    if args.against:
        other = args.against / LIST
        if not other.is_file():
            failures.append(f"{args.against} has no {LIST}")
        else:
            theirs = json.loads(other.read_text(encoding="utf-8"))
            if theirs["version"] != listed["version"]:
                failures.append(f"{args.against} has version {theirs['version']}, here {listed['version']}")
            failures += [f"in {args.against}, {line}" for line in differences(listed, current(args.against, listed))]
            failures += [f"listed only in {args.against}: {name}" for group in ("text", "data")
                         for name in theirs[group] if name not in listed[group]]
    print("\n".join(failures) or f"shared tools version {listed['version']}: "
          f"{len(listed['text']) + len(listed['data'])} files as listed", file=sys.stderr if failures else sys.stdout)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
