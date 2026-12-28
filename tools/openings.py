"""Books for tools/datagen.py: random openings, and positions of other people's games.

    python tools/openings.py random --count 100000 --seed 1 --engine RAROG --nodes 2000 --band 100 --out random.epd
    python tools/openings.py sample A.pgn B.pgn --count 100000 --seed 1 --plies 10 40 --out sampled.epd
        [--weights 1 1] [--engine RAROG --nodes 2000 --band 100]

`random` plays a seeded number of random legal moves from the start position and
keeps the position when a short search of the engine scores it inside the band.
`sample` draws games, and of each game one position inside the range of plies, so
no game gives two starts and none can straddle the splits, which go by the start.
Each source gives its share exactly: by its number of games, or by --weights.

A book is one position a line, the four fields of a FEN without the clocks, as the
other books are. A position is in it once, by those four fields, which are also the
key of a game's split. A position that ends the game is never kept. Beside
BOOK.epd, BOOK.manifest.json states the seed, the ranges, the band, the engine's
SHA-256 and search, the counts, and for `sample` every source with its SHA-256.

A seed gives one book whatever --jobs is: each candidate has a random stream of its
own, the engine searches with one thread and a node count and forgets everything
before each group of 64 candidates, and the book is filled in the candidates' order.
(Forgetting before every search costs more than the searches: it clears the
histories, and the memory's speed then holds all the workers to one's pace.) A score
is the search's last one that is not a window's bound, in printed centipawns for the
side to move; a mate is outside every band.

`sample` reads each source once from end to end into memory: the games lie on a
disk where a seek for every game would take hours.
"""

from __future__ import annotations

import argparse
import array
import io
import json
import os
import pathlib
import platform
import random
import subprocess
import sys
import threading
from collections import Counter
from collections.abc import Callable, Iterable, Iterator
from dataclasses import dataclass, field
from multiprocessing import Pool

import chess
import chess.pgn

from harness import Refused, run_tool, sha256
from pack_games import game_offsets, in_order, tool_revision

sys.path.append(str(pathlib.Path(__file__).resolve().parent / "texel"))
import extract  # noqa: E402

SCHEMA = "rarog-openings-v1"
# The groups are part of what a seed means: another size gives another book.
CANDIDATES_A_TASK = 64
# A task's searches take seconds; an engine that takes this long is stuck.
STUCK_SECONDS = 300


# --- the engine --------------------------------------------------------------


@dataclass(frozen=True)
class Search:
    """The short search that a position's score comes from."""

    command: tuple[str, ...]
    nodes: int
    hash_mb: int
    band: int

    def inside(self, score: int | None) -> bool:
        return score is not None and abs(score) <= self.band


class Engine:
    """One engine process, driven over UCI."""

    def __init__(self, search: Search) -> None:
        self.search = search
        self.process = subprocess.Popen(search.command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                        stderr=subprocess.DEVNULL, text=True, encoding="utf-8")
        self.name = next((line[8:].strip() for line in self.ask("uci", "uciok") if line.startswith("id name ")), "")
        self.send(f"setoption name Hash value {search.hash_mb}", "setoption name Threads value 1")
        self.ask("isready", "readyok")

    def send(self, *lines: str) -> None:
        try:
            self.process.stdin.write("".join(line + "\n" for line in lines))
            self.process.stdin.flush()
        except OSError:
            raise Refused(f"{self.search.command[-1]} went away") from None

    def ask(self, line: str, last: str) -> list[str]:
        """What the engine writes from `line` to the line that begins with `last`."""
        self.send(line)
        answer = []
        while not answer or answer[-1].split(" ", 1)[0] != last:
            answer.append(self.process.stdout.readline())
            if not answer[-1]:
                raise Refused(f"{self.search.command[-1]} went away after {line!r}")
            answer[-1] = answer[-1].rstrip()
        return answer

    def forget(self) -> None:
        self.send("ucinewgame")
        self.ask("isready", "readyok")

    def score(self, key: str) -> int | None:
        """Printed centipawns for the side to move, or None for a mate."""
        self.send(f"position fen {key} 0 1")
        shown = None
        for line in self.ask(f"go nodes {self.search.nodes}", "bestmove"):
            words = line.split()
            if words[:1] == ["info"] and "score" in words and not {"lowerbound", "upperbound"} & set(words):
                at = words.index("score")
                shown = words[at + 1], int(words[at + 2])
        if shown is None:
            raise Refused(f"{self.search.command[-1]} gave no score for {key}")
        return shown[1] if shown[0] == "cp" else None

    def close(self) -> None:
        self.process.stdin.close()
        self.process.wait(timeout=30)


ENGINE: Engine | None = None


def scores(search: Search | None, keys: list[str | None]) -> list[int | None]:
    """Each position's score by this worker's engine. The engine stays for the
    worker's next task and ends when the worker's pipe to it closes."""
    global ENGINE
    if search is None:
        return [None] * len(keys)
    if ENGINE is None or ENGINE.search != search:
        ENGINE = Engine(search)
    alarm = threading.Timer(STUCK_SECONDS, ENGINE.process.kill)
    alarm.start()
    try:
        ENGINE.forget()
        return [ENGINE.score(key) if key else None for key in keys]
    finally:
        alarm.cancel()


# --- candidates --------------------------------------------------------------


@dataclass(frozen=True)
class Candidate:
    """A position that may enter the book, or why there is none."""

    key: str | None
    dropped: str = ""
    score: int | None = None


def candidate(board: chess.Board) -> Candidate:
    if board.is_game_over():
        return Candidate(None, "game_over")
    return Candidate(" ".join(board.fen().split()[:4]))


def with_scores(search: Search | None, found: list[Candidate]) -> list[Candidate]:
    return [Candidate(one.key, one.dropped, score)
            for one, score in zip(found, scores(search, [one.key for one in found]), strict=True)]


@dataclass(frozen=True)
class Plies:
    low: int
    high: int

    def __post_init__(self) -> None:
        if not 0 <= self.low <= self.high:
            raise Refused(f"no range of plies: {self.low} to {self.high}")


@dataclass(frozen=True)
class RandomTask:
    seed: int
    numbers: range
    plies: Plies
    search: Search


def random_opening(seed: int, number: int, plies: Plies) -> chess.Board:
    chance = random.Random(f"random opening {seed} {number}")
    board = chess.Board()
    for _ in range(chance.randint(plies.low, plies.high)):
        moves = list(board.legal_moves)
        if not moves:
            break
        board.push(chance.choice(moves))
    return board


def random_task(task: RandomTask) -> list[Candidate]:
    return with_scores(task.search, [candidate(random_opening(task.seed, number, task.plies))
                                     for number in task.numbers])


class MainLine(chess.pgn.BaseVisitor):
    """A game's moves without its variations; anything unreadable is raised."""

    def __init__(self) -> None:
        self.tags: dict[str, str] = {}
        self.moves: list[chess.Move] = []

    def visit_header(self, tagname: str, tagvalue: str) -> None:
        self.tags[tagname] = tagvalue

    def begin_variation(self):
        return chess.pgn.SKIP

    def visit_move(self, board: chess.Board, move: chess.Move) -> None:
        self.moves.append(move)

    def handle_error(self, error: Exception) -> None:
        raise error

    def result(self) -> MainLine:
        return self


@dataclass(frozen=True)
class SampleTask:
    # A game's text and the name of its random stream.
    games: list[tuple[str, str]]
    plies: Plies
    search: Search | None


def sampled(text: str, stream: str, plies: Plies) -> Candidate:
    try:
        game = chess.pgn.read_game(io.StringIO(text), Visitor=MainLine)
    except ValueError:
        return Candidate(None, "unreadable")
    if "FEN" in game.tags or "Variant" in game.tags:
        return Candidate(None, "set_up")
    if len(game.moves) < plies.low:
        return Candidate(None, "short")
    board = chess.Board()
    for move in game.moves[:random.Random(stream).randint(plies.low, min(plies.high, len(game.moves)))]:
        board.push(move)
    return candidate(board)


def sample_task(task: SampleTask) -> list[Candidate]:
    return with_scores(task.search, [sampled(text, stream, task.plies) for text, stream in task.games])


# --- filling a book ----------------------------------------------------------


@dataclass
class Book:
    """The positions kept, each once."""

    lines: list[str] = field(default_factory=list)
    seen: set[str] = field(default_factory=set)

    def fill(self, count: int, found: Iterable[Candidate], search: Search | None) -> Counter:
        """Keep `count` more of the candidates, in their order. The counts end
        with the candidate that fills the book, so they are the seed's alone."""
        counts = Counter(tried=0, repeated=0, out_of_band=0, kept=0)
        candidates = iter(found)
        while counts["kept"] < count:
            one = next(candidates, None)
            if one is None:
                raise Refused(f"{counts['kept']} of {count} positions after {counts['tried']} candidates: {dict(counts)}")
            counts["tried"] += 1
            if one.key is None:
                counts[one.dropped] += 1
            elif one.key in self.seen:
                counts["repeated"] += 1
            else:
                self.seen.add(one.key)
                if search is not None and not search.inside(one.score):
                    counts["out_of_band"] += 1
                else:
                    counts["kept"] += 1
                    self.lines.append(one.key)
        return counts


def flat(pool, function: Callable, tasks: Iterable, jobs: int) -> Iterator[Candidate]:
    for found in in_order(pool, function, tasks, 2 * jobs):
        yield from found


@dataclass(frozen=True)
class RandomBook:
    count: int
    seed: int
    plies: Plies
    search: Search
    most: int


def random_book(want: RandomBook, jobs: int) -> tuple[list[str], Counter]:
    book = Book()
    tasks = (RandomTask(want.seed, range(at, min(at + CANDIDATES_A_TASK, want.most)), want.plies, want.search)
             for at in range(0, want.most, CANDIDATES_A_TASK))
    with Pool(jobs) as pool:
        counts = book.fill(want.count, flat(pool, random_task, tasks, jobs), want.search)
        pool.close()
        pool.join()
    return book.lines, counts


@dataclass(frozen=True)
class Source:
    """A file of games, whole in memory."""

    path: pathlib.Path
    data: bytes
    offsets: array.array
    sha256: str

    @classmethod
    def read(cls, path: pathlib.Path) -> Source:
        data = path.read_bytes()
        return cls(path.resolve(), data, game_offsets(data), sha256(path))

    @property
    def games(self) -> int:
        return len(self.offsets) - 1

    def text(self, game: int) -> str:
        return self.data[self.offsets[game]:self.offsets[game + 1]].decode("utf-8", errors="replace")


@dataclass(frozen=True)
class SampleBook:
    count: int
    seed: int
    plies: Plies
    search: Search | None
    weights: list[float] | None


def sample_book(want: SampleBook, sources: list[Source], jobs: int) -> tuple[list[str], list[Counter]]:
    shares = extract.allocate(want.count, want.weights or [source.games for source in sources])
    book, counts = Book(), []
    with Pool(jobs) as pool:
        for source, share in zip(sources, shares, strict=True):
            order = list(range(source.games))
            random.Random(f"games {want.seed} {source.sha256}").shuffle(order)

            def tasks(source: Source = source, order: list[int] = order) -> Iterator[SampleTask]:
                for at in range(0, len(order), CANDIDATES_A_TASK):
                    yield SampleTask([(source.text(game), f"ply {want.seed} {source.sha256} {game}")
                                      for game in order[at:at + CANDIDATES_A_TASK]], want.plies, want.search)

            try:
                counts.append(book.fill(share, flat(pool, sample_task, tasks(), jobs), want.search))
            except Refused as short:
                raise Refused(f"{source.path.name} cannot give its share: {short}") from None
        pool.close()
        pool.join()
    # A segment of the book then holds every source in its share.
    random.Random(f"order {want.seed}").shuffle(book.lines)
    return book.lines, counts


# --- the files ---------------------------------------------------------------


def write_book(out: pathlib.Path, lines: list[str], document: dict) -> None:
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("".join(line + "\n" for line in lines), encoding="ascii", newline="\n")
    whole = {"schema": SCHEMA, **document,
             "book": {"file": out.name, "format": "epd, four fields", "positions": len(lines), "sha256": sha256(out)},
             "tool": tool_revision("tools/openings.py", "tools/pack_games.py", "tools/texel/extract.py"),
             "python": platform.python_version()}
    out.with_suffix(".manifest.json").write_text(json.dumps(whole, indent=2) + "\n", encoding="utf-8", newline="\n")


def search_record(search: Search | None) -> dict | None:
    if search is None:
        return None
    engine = Engine(search)
    engine.close()
    return {"engine": search.command[-1], "id": engine.name, "sha256": sha256(search.command[-1]),
            "nodes": search.nodes, "hash_mb": search.hash_mb, "threads": 1, "band_cp": [-search.band, search.band]}


def make(args: argparse.Namespace) -> int:
    out = args.out.resolve()
    if out.suffix != ".epd":
        raise Refused(f"{out.name} is not named .epd")
    for path in (out, out.with_suffix(".manifest.json")):
        if path.exists():
            raise Refused(f"{path} exists")
    if args.count < 1:
        raise Refused("a book of no positions")
    limits = (args.engine, args.nodes, args.band)
    if any(limit is None for limit in limits) and (args.kind == "random" or any(limit is not None for limit in limits)):
        raise Refused("a band needs --engine, --nodes and --band together")
    search = Search((str(args.engine.resolve()),), args.nodes, args.hash, args.band) if args.engine else None
    plies = Plies(*args.plies)
    document = {"kind": args.kind, "seed": args.seed, "plies": [plies.low, plies.high], "search": search_record(search)}
    if args.kind == "random":
        most = args.max_tries or 20 * args.count + 1000
        lines, counts = random_book(RandomBook(args.count, args.seed, plies, search, most), args.jobs)
        document["counts"] = dict(counts)
    else:
        if args.weights is not None and (len(args.weights) != len(args.games) or min(args.weights) <= 0):
            raise Refused("--weights takes one positive number for each file")
        sources = [Source.read(path) for path in args.games]
        if len({source.sha256 for source in sources}) != len(sources):
            raise Refused("a source is given twice")
        lines, each = sample_book(SampleBook(args.count, args.seed, plies, search, args.weights), sources, args.jobs)
        counts = sum(each, Counter())
        document |= {"counts": dict(counts), "weights": args.weights or "each source's games", "sources": [
            {"path": str(source.path), "sha256": source.sha256, "bytes": len(source.data), "games": source.games,
             "counts": dict(found)} for source, found in zip(sources, each, strict=True)]}
    write_book(out, lines, document)
    print(f"{out.name}: {len(lines)} positions of {counts['tried']} candidates "
          f"({', '.join(f'{name} {number}' for name, number in counts.items() if name not in ('tried', 'kept'))})")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    kinds = parser.add_subparsers(dest="kind", required=True, metavar="COMMAND")
    randoms = kinds.add_parser("random", help="random moves from the start position")
    samples = kinds.add_parser("sample", help="positions of the games of PGN files")
    samples.add_argument("games", type=pathlib.Path, nargs="+", metavar="FILE.pgn")
    samples.add_argument("--weights", type=float, nargs="+", metavar="W", help="each file's share; its games by default")
    randoms.add_argument("--plies", type=int, nargs=2, default=(8, 12), metavar=("LOW", "HIGH"))
    samples.add_argument("--plies", type=int, nargs=2, required=True, metavar=("LOW", "HIGH"))
    randoms.add_argument("--max-tries", type=int, metavar="N", help="give up after so many candidates")
    for kind in (randoms, samples):
        kind.add_argument("--count", type=int, required=True, help="of positions kept")
        kind.add_argument("--seed", type=int, required=True)
        kind.add_argument("--out", type=pathlib.Path, required=True, metavar="BOOK.epd")
        kind.add_argument("--engine", type=pathlib.Path)
        kind.add_argument("--nodes", type=int, help="of the short search")
        kind.add_argument("--band", type=int, metavar="CP", help="printed centipawns either side of zero")
        kind.add_argument("--hash", type=int, default=1, metavar="MB")
        kind.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    return make(parser.parse_args(argv))


if __name__ == "__main__":
    run_tool(main)
