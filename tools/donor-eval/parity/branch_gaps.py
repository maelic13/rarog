"""List a gcov report's source lines that hold a branch never taken.

gcov -b -c prints, after each source line, one `branch N taken K` (or
`never executed`) per branch, and repeats a template's lines once per
instantiation. A branch is counted as taken when any instantiation took it:
the port has one body for both colours, checked by its colour-flip test.
Lines that are assertions are left out.

usage: branch_gaps.py <file.gcov> [...]
"""

import re
import sys
from collections import defaultdict

SOURCE = re.compile(r"^\s*(-|#####|=====|\d+\*?):\s*(\d+):(.*)$")
BRANCH = re.compile(r"^branch\s+(\d+)\s+(never executed|taken (\d+))")


def gaps(path: str) -> tuple[int, int, list[tuple[int, str, list[int]]]]:
    taken: dict[int, dict[int, int]] = defaultdict(lambda: defaultdict(int))
    text: dict[int, str] = {}
    line_no = 0
    with open(path, encoding="utf-8", errors="replace") as handle:
        for raw in handle:
            source = SOURCE.match(raw)
            if source:
                line_no = int(source.group(2))
                text.setdefault(line_no, source.group(3).rstrip())
                continue
            branch = BRANCH.match(raw)
            if branch and line_no:
                count = int(branch.group(3)) if branch.group(3) else 0
                taken[line_no][int(branch.group(1))] += count
    total = missed = 0
    rows = []
    for number in sorted(taken):
        if "assert" in text[number]:
            continue
        never = [index for index, count in sorted(taken[number].items()) if count == 0]
        total += len(taken[number])
        missed += len(never)
        if never:
            rows.append((number, text[number], never))
    return total, missed, rows


def main() -> int:
    for path in sys.argv[1:]:
        total, missed, rows = gaps(path)
        print(f"== {path}: {missed} of {total} branches never taken, on {len(rows)} lines")
        for number, source, never in rows:
            print(f"{number:5d} [{','.join(map(str, never))}] {source.strip()[:110]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
