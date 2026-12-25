"""Read a search record (`RecordFile`): check it and count what it holds.

    python tools/search_tables.py RECORD

A record is the text a `search-record` build writes; tools/search_record_format.txt
lists its lines and fields. The check: every line is one of the eight types with its
required fields; every `up` that is not 0 names an `N` or `Q` line of the same run;
node ids are unique and above the id of the search's `G` line; `G` and `R` ids never
go back. A `G` line with `id=0` starts a new run, so appended runs read as one record.
The exit status is 1 when a check fails.
"""

from __future__ import annotations

import argparse
import collections
import dataclasses
import sys
from typing import Iterable

RULES = ("razor", "rfp", "nmp", "pc", "smallpc")
RULE_NAMES = {
    "razor": "razoring",
    "rfp": "reverse futility",
    "nmp": "null move",
    "pc": "ProbCut",
    "smallpc": "table ProbCut",
}
EXITS = ("draw", "mdp", "ttcut", "tb", "razor", "rfp", "nmp", "probcut", "smallpc", "multicut", "stop", "loop")
QUIESCENCE_EXITS = ("draw", "ttcut", "standpat", "loop")

REQUIRED = {
    "G": "fen",
    "N": "key ply kind d0 alpha beta check r50 razor rfp nmp pc smallpc searched handed exit value nodes",
    "M": "move kind check gain d a see end",
    "S": "ply d move ttv ttd ttb bar xd xv",
    "Q": "key ply pv check alpha beta r50 exit value nodes",
    "H": "stm depth ply check pawnkey h1 h2 h3 h4 h5 h6 quiets captures qgen cgen best",
    "C": "src ply depth value s raw cv bonus excl stm queen pawnkey minorkey npwkey npbkey "
         "prev cont2 cont4 cont6 mat",
    "R": "depth score best share effort nodes fail_low fail_high width width_last stopped ms",
}
REQUIRED = {tag: frozenset(("id up " + names).split()) for tag, names in REQUIRED.items()}

#: Errors kept with their text; the rest are only counted.
SHOWN = 20


class IdSet:
    """The node ids of one run, a bit each."""

    def __init__(self) -> None:
        self.bits = bytearray()

    def add(self, number: int) -> bool:
        """Adds `number`; False when it was there already."""
        byte, bit = divmod(number, 8)
        if byte >= len(self.bits):
            self.bits.extend(bytes(byte + 1 - len(self.bits) + len(self.bits) // 2))
        new = not self.bits[byte] & 1 << bit
        self.bits[byte] |= 1 << bit
        return new


@dataclasses.dataclass
class Summary:
    runs: int = 0
    lines: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    exits: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    fired: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    reached: collections.Counter = dataclasses.field(default_factory=collections.Counter)
    errors: list = dataclasses.field(default_factory=list)
    error_count: int = 0

    def fail(self, where: str, what: str) -> None:
        self.error_count += 1
        if len(self.errors) < SHOWN:
            self.errors.append(f"{where}: {what}")


class Reader:
    """Takes a record a line at a time."""

    def __init__(self) -> None:
        self.summary = Summary()
        self.number = 0
        self._start_run()

    def _start_run(self) -> None:
        self.nodes = IdSet()
        self.waiting: dict[int, int] = {}
        self.search_id = 0
        self.last_id = 0

    def _end_run(self) -> None:
        for up, number in sorted(self.waiting.items(), key=lambda item: item[1]):
            self.summary.fail(f"line {number}", f"up={up} names no N or Q line")

    def read(self, line: str) -> None:
        self.number += 1
        where = f"line {self.number}"
        words = line.split()
        if not words:
            self.summary.fail(where, "empty line")
            return
        tag, pairs = words[0], [word.split("=", 1) for word in words[1:]]
        if tag not in REQUIRED or any(len(pair) != 2 for pair in pairs):
            self.summary.fail(where, "not a record line")
            return
        fields = dict(pairs)
        if len(fields) != len(pairs):
            self.summary.fail(where, f"{tag} line has a field twice")
        missing = REQUIRED[tag] - fields.keys()
        if tag == "S" and not fields.keys() & {"ext", "multicut"}:
            missing |= {"ext|multicut"}
        if missing:
            self.summary.fail(where, f"{tag} line lacks {' '.join(sorted(missing))}")
        try:
            number, up = int(fields["id"]), int(fields["up"])
        except (KeyError, ValueError):
            self.summary.fail(where, f"{tag} line has no whole-number id and up")
            return
        if tag == "G" and number == 0:
            self._end_run()
            self._start_run()
            self.summary.runs += 1
        self.summary.lines[tag] += 1
        self._check_ids(where, tag, number, up)
        if tag == "N":
            self._count_node(where, fields)
        elif tag == "Q" and fields.get("exit") not in QUIESCENCE_EXITS:
            self.summary.fail(where, f"Q line has exit={fields.get('exit')}")

    def _check_ids(self, where: str, tag: str, number: int, up: int) -> None:
        if tag in ("G", "R"):
            if number < self.last_id:
                self.summary.fail(where, f"{tag} id {number} is below an earlier {self.last_id}")
            self.last_id = number
            if tag == "G":
                self.search_id = number
            if up:
                self.summary.fail(where, f"{tag} line has up={up}")
        elif number <= self.search_id:
            self.summary.fail(where, f"{tag} id {number} is not above the G line's {self.search_id}")
        if tag in ("N", "Q"):
            if up != number:
                self.summary.fail(where, f"{tag} line has up={up}, not its id {number}")
            if number > 0 and not self.nodes.add(number):
                self.summary.fail(where, f"node id {number} twice")
            self.waiting.pop(number, None)
        elif tag not in ("G", "R") and up:
            if up != number:
                self.summary.fail(where, f"{tag} line has up={up}, not its node's id {number}")
            self.waiting.setdefault(up, self.number)

    def _count_node(self, where: str, fields: dict[str, str]) -> None:
        exit_name = fields.get("exit")
        if exit_name not in EXITS:
            self.summary.fail(where, f"N line has exit={exit_name}")
        self.summary.exits[exit_name] += 1
        for rule in RULES:
            said = fields.get(rule)
            if said not in ("n", "0", "1"):
                self.summary.fail(where, f"N line has {rule}={said}")
            self.summary.reached[rule] += said in ("0", "1")
            self.summary.fired[rule] += said == "1"

    def done(self) -> Summary:
        self._end_run()
        if not self.summary.runs:
            self.summary.fail("record", "no G line with id=0: not a whole run")
        return self.summary


def read_record(lines: Iterable[str]) -> Summary:
    reader = Reader()
    for line in lines:
        reader.read(line)
    return reader.done()


def report(summary: Summary) -> str:
    out = [f"runs {summary.runs}, searches {summary.lines['G']}", "", "lines"]
    out += [f"  {tag}  {summary.lines[tag]:>12,}" for tag in REQUIRED]
    nodes = summary.lines["N"]
    if nodes:
        out += ["", f"how the {nodes:,} sampled main-search nodes ended"]
        out += [f"  {name:<10} {summary.exits[name]:>12,}  {100 * summary.exits[name] / nodes:6.2f}%"
                for name in EXITS if summary.exits[name]]
        out += ["", "rules before the move loop, as shares of the sampled main-search nodes",
                "  fired: the rule's condition held; for the null move and ProbCut that starts",
                "  their searches, and the ends above say where they cut",
                f"  {'':<18} {'reached':>8}  {'fired':>8}"]
        out += [f"  {RULE_NAMES[rule]:<18} {100 * summary.reached[rule] / nodes:7.2f}%  "
                f"{100 * summary.fired[rule] / nodes:7.2f}%" for rule in RULES]
    if summary.error_count:
        out += ["", f"{summary.error_count:,} check failures"]
        out += [f"  {error}" for error in summary.errors]
    else:
        out += ["", "checks passed"]
    return "\n".join(out)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("record", help="a file a search-record build wrote")
    args = parser.parse_args()
    try:
        with open(args.record, encoding="ascii", errors="replace") as record:
            summary = read_record(record)
    except OSError as error:
        print(f"cannot read {args.record}: {error}", file=sys.stderr)
        return 2
    print(report(summary))
    return 1 if summary.error_count else 0


if __name__ == "__main__":
    sys.exit(main())
