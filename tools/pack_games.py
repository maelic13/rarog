"""Pack a game file of tools/datagen.py into viriformat, and prove the pack against it.

    python tools/pack_games.py pack RUN/games.pgn --out PACKS/pilot.vf
    python tools/pack_games.py verify PACKS/pilot.vf --games RUN/games.pgn [--sample 2000 --seed 1 | --all]

`pack` writes three files: the pack; `pilot.splits`, one byte a game in the pack's
order (0 train, 1 validation, 2 test); and `pilot.manifest.json`. Every game and
every ply of the game file goes in, in order. A game that cannot be packed whole
is a fault, and a file with a fault is refused: nothing is written.

The score is the printed one, turned to White's side. A mate in N is 32,767 - N
with its sign. A ply whose node count reached the hard cap holds no exact label
and takes the reserved score -32,768. Without a soft node limit nearly every ply
ends at the cap; --labels-as-printed keeps those scores, for a trial of the tools
and not for a corpus, and the manifest says so.

The pack's bytes do not depend on --jobs.

The layout, read in the source of the crate viriformat, 2.0.1 and 3.0.0. Both
write and read the same bytes (their marlinformat.rs and chessmove.rs are
identical, and dataformat.rs differs in its filter alone), little-endian:

  The start, 32 bytes (dataformat/marlinformat.rs:12-21, packed at 32-74)
    0   u64   the occupied squares, a1 the lowest bit
    8   16 B  a nibble for each occupied square in rising order, the low nibble
              first (183-190): pawn 0, knight 1, bishop 2, rook 3, queen 4, king 5
              (chess/piece.rs:49-56), plus 8 for Black. 6 is a rook that may still
              castle (8, 47-57); read back, it is the king's side when its king
              came before it in square order (86-99)
    24  u8    bit 7 set when Black is to move; below it the en passant square, 64
              for none (67)
    25  u8    the halfmove clock; the reader's debug build takes 0 to 100
              (chess/board/validation.rs:58-65)
    26  u16   the fullmove number. The reader computes (n - 1) * 2
              (chess/board/mod.rs:201-203), so 0 panics in a debug build and in a
              release build wraps to a ply near 2^64: never written
    28  i16   a score of the start; a game leaves it 0 (dataformat.rs:278-283)
    30  u8    the result: 2 White won, 1 a draw, 0 Black won
              (chess/board/mod.rs, `as_packed_u8`)
    31  u8    unused, 0
  A ply, 4 bytes (dataformat.rs:315-323)
    0   u16   from | to << 6 | flags (chess/chessmove.rs:18-84): en passant
              0x4000, castling 0x8000 with the rook's square as `to`, promotion
              0xC000 | (piece - 1) << 12, so knight 0 to queen 3
    2   i16   the score of the position the move was played from, White's side
  The end of a game: 4 zero bytes (dataformat.rs:262, 348)

The reader takes a game of any length (a growing vector, dataformat.rs:326-380);
`MAX_SPLATTABLE_GAME_SIZE`, 512, is used by nothing in the crate. A release build
checks neither the start nor a move's legality, so `verify` does.
"""

from __future__ import annotations

import argparse
import array
import io
import json
import mmap
import os
import pathlib
import random
import re
import struct
import subprocess
import sys
import time
from collections import Counter, deque
from collections.abc import Callable, Iterable, Iterator
from dataclasses import dataclass, field
from multiprocessing import Pool

import chess
import chess.pgn

from harness import ROOT, Refused, load_json, run_tool, sha256

sys.path.append(str(pathlib.Path(__file__).resolve().parent / "texel"))
import extract  # noqa: E402

SCHEMA = "rarog-pack-v1"
GAME_SCHEMAS = ("colosseum-datagen-v1", "rarog-colosseum-datagen-v1")
START = struct.Struct("<Q16sBBHhBB")
PLY = struct.Struct("<Hh")
END = bytes(PLY.size)
CASTLING_ROOK = 6
NO_SQUARE = 64
EN_PASSANT, CASTLING, PROMOTION = 0x4000, 0x8000, 0xC000
NO_EXACT_LABEL = -32_768
MATE_TOP = 32_767
# An ordinary or tablebase score prints at most 20,000 and a mate lies within the
# search's plies, so the two bands of the pack cannot meet.
LARGEST_SCORE, LONGEST_MATE = 20_000, 1_000
RESULTS = {"1-0": 2, "1/2-1/2": 1, "0-1": 0}
SPLIT_CODES = {name: code for code, name in enumerate(extract.SPLITS)}
VALIDATION_PCT = TEST_PCT = 5.0
AS_PRINTED, EXACT_ONLY = "as printed, exact or not", "exact: a ply at the cap is reserved"
GAMES_A_TASK = 256


class Fault(ValueError):
    """A game that cannot be packed whole."""


# --- a game file's games -----------------------------------------------------


def game_offsets(data) -> array.array:
    """Where each game starts, and the file's length after the last."""
    offsets = array.array("Q")
    head = 3 if data[:3] == b"\xef\xbb\xbf" else 0
    found = data.find(b"[Event ")
    if found < 0 or data[head:found].strip():
        raise Refused("the file does not begin with a game's [Event] tag")
    while found >= 0:
        offsets.append(found)
        found = data.find(b"\n[Event ", found)
        found += found >= 0
    offsets.append(len(data))
    return offsets


def in_order(pool, function: Callable, tasks: Iterable, window: int) -> Iterator:
    """The results in the tasks' order, with at most `window` tasks under way."""
    waiting: deque = deque()
    for task in tasks:
        waiting.append(pool.apply_async(function, (task,)))
        if len(waiting) >= window:
            yield waiting.popleft().get()
    while waiting:
        yield waiting.popleft().get()


# --- packing a game ----------------------------------------------------------


@dataclass(frozen=True)
class Labels:
    """What a ply's score is packed as."""

    hard_nodes: int
    as_printed: bool

    @property
    def rule(self) -> str:
        return AS_PRINTED if self.as_printed else EXACT_ONLY


@dataclass
class Tally:
    """The counts a manifest states."""

    counts: Counter = field(default_factory=Counter)
    results: Counter = field(default_factory=Counter)
    terminations: Counter = field(default_factory=Counter)
    ends: Counter = field(default_factory=Counter)
    splits: Counter = field(default_factory=Counter)
    longest: int = 0

    def add(self, other: Tally) -> None:
        for name in ("counts", "results", "terminations", "ends", "splits"):
            getattr(self, name).update(getattr(other, name))
        self.longest = max(self.longest, other.longest)


@dataclass(frozen=True)
class Start:
    """What `extract.start_key` asks of a game: the board it begins on."""

    first: chess.Board

    def board(self) -> chess.Board:
        return self.first


def pack_start(board: chess.Board, result: int) -> bytes:
    if board.halfmove_clock > 100 or not 1 <= board.fullmove_number <= 0xFFFF:
        raise Fault(f"clocks outside the format: {board.fen()}")
    may_castle = board.clean_castling_rights()
    pieces = bytearray(16)
    for index, square in enumerate(chess.scan_forward(board.occupied)):
        code = CASTLING_ROOK if may_castle >> square & 1 else board.piece_type_at(square) - 1
        code |= 0 if board.occupied_co[chess.WHITE] >> square & 1 else 8
        pieces[index // 2] |= code << index % 2 * 4
    en_passant = board.ep_square if board.has_legal_en_passant() else NO_SQUARE
    side = 0 if board.turn == chess.WHITE else 0x80
    return START.pack(board.occupied, bytes(pieces), side | en_passant, board.halfmove_clock,
                      board.fullmove_number, 0, result, 0)


def pack_move(board: chess.Board, move: chess.Move) -> int:
    if move.promotion:
        return move.from_square | move.to_square << 6 | PROMOTION | (move.promotion - chess.KNIGHT) << 12
    if board.is_castling(move):
        rook_file = 7 if move.to_square > move.from_square else 0
        return move.from_square | chess.square(rook_file, chess.square_rank(move.from_square)) << 6 | CASTLING
    if board.is_en_passant(move):
        return move.from_square | move.to_square << 6 | EN_PASSANT
    return move.from_square | move.to_square << 6


COMMENT = re.compile(r"(?:^|\s)s=(#?)(-?\d+)\s(?:.*\s)?n=(\d+)(?:\s|$)", re.S)


def pack_score(comment: str, white: bool, labels: Labels, counts: Counter) -> int:
    """The score of a move's comment, `s=25 d=12 t=13ms h=1ms n=7456` with
    `s=#-5` for a mate, from the mover's side."""
    found = COMMENT.search(comment)
    if not found:
        raise Fault(f"a ply without its score or nodes: {comment!r}")
    value, nodes = int(found[2]), int(found[3])
    if found[1]:
        if not 1 <= abs(value) <= LONGEST_MATE:
            raise Fault(f"a mate the format cannot hold: {comment!r}")
        counts["mate_scores"] += 1
        value = MATE_TOP - value if value > 0 else -MATE_TOP - value
    elif abs(value) > LARGEST_SCORE:
        raise Fault(f"a score no search prints: {comment!r}")
    if nodes >= labels.hard_nodes:
        counts["plies_at_cap"] += 1
        if not labels.as_printed:
            return NO_EXACT_LABEL
    return value if white else -value


def how_it_ended(board: chess.Board) -> str:
    """The rule that ended the game, by the runner's names and in its order."""
    if board.is_checkmate():
        return "Checkmate"
    if board.is_stalemate():
        return "Stalemate"
    if board.is_insufficient_material():
        return "InsufficientMaterial"
    if board.halfmove_clock >= 100:
        return "FiftyMove"
    return "Threefold" if board.is_repetition(3) else "none on the board"


class GameReader(chess.pgn.BaseVisitor):
    """python-chess's reader, packing each ply as it is played."""

    def __init__(self, labels: Labels) -> None:
        self.labels = labels
        self.tags: dict[str, str] = {}
        self.board: chess.Board | None = None
        self.start: chess.Board | None = None
        self.moves: list[tuple[int, bool]] = []
        self.scores: list[int] = []
        self.counts: Counter = Counter()
        self.shown_result = ""

    def visit_header(self, tagname: str, tagvalue: str) -> None:
        self.tags[tagname] = tagvalue

    def visit_board(self, board: chess.Board) -> None:
        if self.start is None:
            self.start = board.copy(stack=False)
        self.board = board

    def visit_move(self, board: chess.Board, move: chess.Move) -> None:
        if not move:
            raise Fault("a null move")
        if len(self.scores) != len(self.moves):
            raise Fault(f"ply {len(self.moves)} has no score")
        self.moves.append((pack_move(board, move), board.turn))

    def visit_comment(self, comment: str) -> None:
        if len(self.scores) + 1 != len(self.moves):
            raise Fault(f"a comment that belongs to no move: {comment!r}")
        self.scores.append(pack_score(comment, self.moves[-1][1], self.labels, self.counts))

    def begin_variation(self) -> None:
        raise Fault("a variation")

    def visit_result(self, result: str) -> None:
        self.shown_result = result

    def handle_error(self, error: Exception) -> None:
        raise Fault(str(error))

    def result(self) -> GameReader:
        return self


def pack_game(text: str, labels: Labels) -> tuple[bytes, int, Tally]:
    """A game's bytes, its split's code and its counts."""
    stream = io.StringIO(text)
    game = chess.pgn.read_game(stream, Visitor=lambda: GameReader(labels))
    if stream.read().strip():
        raise Fault("text after the game's end")
    result = game.tags.get("Result", "")
    if result not in RESULTS:
        raise Fault(f"no result: {result!r}")
    if game.shown_result != result:
        raise Fault(f"the header says {result} and the moves end in {game.shown_result!r}")
    if game.start.chess960 or not game.start.is_valid():
        raise Fault(f"not a start of ordinary chess: {game.start.fen()}")
    if len(game.scores) != len(game.moves):
        raise Fault(f"ply {len(game.moves)} has no score")
    for side in ("White", "Black"):
        if game.tags.get(f"{side}NodeBudget") != str(labels.hard_nodes):
            raise Fault(f"{side}'s node budget is {game.tags.get(f'{side}NodeBudget')}, not {labels.hard_nodes}")
    split = extract.split_for(Start(game.start), VALIDATION_PCT, TEST_PCT)
    tally = Tally(game.counts, Counter([result]), Counter([game.tags.get("Termination", "<missing>")]),
                  Counter([how_it_ended(game.board)]), Counter([split]), len(game.moves))
    tally.counts.update(games=1, plies=len(game.moves))
    plies = b"".join(PLY.pack(move, score) for (move, _), score in zip(game.moves, game.scores, strict=True))
    return pack_start(game.start, RESULTS[result]) + plies + END, SPLIT_CODES[split], tally


@dataclass(frozen=True)
class PackTask:
    games: pathlib.Path
    offsets: array.array
    first: int
    labels: Labels


def pack_task(task: PackTask) -> tuple[bytes, bytes, Tally, list[str]]:
    base = task.offsets[0]
    with task.games.open("rb") as stream:
        stream.seek(base)
        data = stream.read(task.offsets[-1] - base)
    pack, splits, tally, faults = bytearray(), bytearray(), Tally(), []
    for index, (start, end) in enumerate(zip(task.offsets, task.offsets[1:])):
        try:
            packed, split, counts = pack_game(data[start - base:end - base].decode("utf-8"), task.labels)
        except ValueError as fault:
            faults.append(f"game {task.first + index + 1} (byte {start}): {fault}")
            continue
        pack += packed
        splits.append(split)
        tally.add(counts)
    return bytes(pack), bytes(splits), tally, faults


# --- the manifest ------------------------------------------------------------


def git(*args: str) -> str:
    done = subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True, text=True, encoding="utf-8")
    if done.returncode != 0:
        raise Refused(f"git {' '.join(args)}: {done.stderr.strip()}")
    return done.stdout


def engine_constants(revision: str, source: Callable[[str], str] | None = None) -> dict:
    """What turns a printed score back into the search's value, read from the
    engine's source at the revision that scored the games."""
    source = source or (lambda path: git("show", f"{revision}:{path}"))
    texts: dict[str, str] = {}

    def read(path: str, pattern: str) -> list[float]:
        text = texts.setdefault(path, source(path))
        found = re.findall(pattern, text, re.S)
        if len(found) != 1:
            raise Refused(f"{path} at {revision[:12]} has {len(found)} matches of {pattern!r}, not one")
        groups = found[0] if isinstance(found[0], tuple) else (found[0],)
        numbers = [part.replace("_", "") for group in groups for part in re.findall(r"-?\d[\d_]*(?:\.[\d_]+)?", group)]
        return [float(n) if "." in n else int(n) for n in numbers]

    info, bands, scaling = "src/uci/info.rs", "src/score.rs", "src/search/params.rs"
    # The form of each rule, so that a source that computes otherwise is refused.
    read(info, r"let cp = \((100)\.0 \* f64::from\(score\) / a\)\.round\(\)")
    read(info, r"MAX_ORDINARY_CP: i32 = TB_DISPLAY_CP - \(TB_VALUE - TB_WIN_SCORE\) - (1);")
    read(bands, r"TB_WIN_SCORE: i32 = MATE_SCORE - (2) \* MAX_PLY_SCORE;")
    read(bands, r"TB_VALUE: i32 = MATE_BOUND - (1);")
    longest = read(bands, r"MAX_PLY: usize = (\d+);")[0]
    display = read(info, r"TB_DISPLAY_CP: i32 = ([\d_]+);")[0]
    material = read("src/search/interface.rs", r"fn score_material\(.*?\[(.*?)\]\s*\.into_iter")
    names = ("pawn", "knight", "bishop", "rook", "queen")
    if display > LARGEST_SCORE or len(material) != len(names):
        raise Refused(f"the printed score at {revision[:12]} is not the one this tool packs")
    return {
        "printed_score": {
            "rule": "cp = 100 * x * 1024 / (HceScale * a(m)), rounded; a a cubic in m / anchor, from the cube down",
            "a": read(info, r"WDL_A: \[f64; 4\] = \[(.*?)\];"),
            "b": read(info, r"WDL_B: \[f64; 4\] = \[(.*?)\];"),
            "material": dict(zip(names, material)),
            "material_range": read(info, r"WDL_MATERIAL: \(i32, i32\) = \((.*?)\);"),
            "anchor": read(info, r"WDL_ANCHOR: f64 = ([\d.]+);")[0],
            "largest_ordinary_cp": display - (longest - 1) - 1,
            "tablebase_cp": display,
        },
        "search_scaling": {
            "rule": "v += material * v / material_divisor; v -= v * rule50 / rule50_divisor",
            "hce_scale": read(scaling, r"hce_scale = (\d+),")[0],
            "pawn": read(scaling, r"eval_material_pawn = (\d+),")[0],
            **{name: read("src/search/types.rs", rf"const {name.upper()}_VALUE: Value = (\d+);")[0]
               for name in names[1:]},
            "material_divisor": read(scaling, r"eval_material_div = (\d+),")[0],
            "rule50_divisor": read(scaling, r"eval_rule50_div = (\d+),")[0],
        },
    }


def tool_revision(*paths: str) -> dict:
    """The commit the tools ran from and each file's own object, which is the
    same under either line ending."""
    return {"git_sha": git("rev-parse", "HEAD").strip(), "git_dirty": bool(git("status", "--porcelain", "--", *paths)),
            "files": {path: git("hash-object", "--", str(ROOT / path)).strip() for path in paths},
            "chess": chess.__version__}


@dataclass(frozen=True)
class GameFile:
    """A game file with what tools/datagen.py wrote of it."""

    path: pathlib.Path
    manifest: pathlib.Path
    record: dict
    sha256: str

    @classmethod
    def read(cls, path: pathlib.Path, manifest: pathlib.Path | None) -> GameFile:
        path = path.resolve()
        manifest = (manifest or path.with_suffix(".manifest.json")).resolve()
        if not path.is_file() or not manifest.is_file():
            raise Refused(f"{path.name} and its manifest {manifest.name} are not both there")
        record = load_json(manifest)
        if record.get("schema") not in GAME_SCHEMAS:
            raise Refused(f"{manifest.name} is of schema {record.get('schema')!r}")
        if record["engine"].get("git_dirty") is not False:
            raise Refused(f"{manifest.name} names an engine of an uncommitted tree")
        digest = sha256(path)
        if digest != record["output"]["sha256"].upper():
            raise Refused(f"{path.name} is not the file {manifest.name} describes: {digest}")
        return cls(path, manifest, record, digest)

    @property
    def runner_terminations(self) -> dict:
        return self.record.get("terminations") or self.record.get("colosseum", {}).get("terminations", {})


def sidecars(pack: pathlib.Path) -> tuple[pathlib.Path, pathlib.Path]:
    return pack.with_suffix(".splits"), pack.with_suffix(".manifest.json")


def pack_command(args: argparse.Namespace) -> int:
    out = args.out.resolve()
    splits_path, manifest_path = sidecars(out)
    if out.suffix in ("", ".splits", ".json"):
        raise Refused(f"{out.name}: name the pack with a suffix of its own, .vf")
    for path in (out, splits_path, manifest_path):
        if path.exists():
            raise Refused(f"{path} exists")
    source = GameFile.read(args.games, args.manifest)
    record = source.record
    labels = Labels(record["nodes_per_move"], args.labels_as_printed)
    constants = engine_constants(record["engine"]["git_sha"])
    began = time.perf_counter()
    with source.path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        offsets = game_offsets(data)
    games = len(offsets) - 1
    if games != record["games"]:
        raise Refused(f"{source.path.name} holds {games} games and its manifest says {record['games']}")
    tasks = (PackTask(source.path, offsets[first:first + GAMES_A_TASK + 1], first, labels)
             for first in range(0, games, GAMES_A_TASK))
    out.parent.mkdir(parents=True, exist_ok=True)
    partial = [path.with_name(path.name + ".partial") for path in (out, splits_path)]
    tally, faults, shown = Tally(), [], began
    try:
        with Pool(args.jobs) as pool, partial[0].open("wb") as pack, partial[1].open("wb") as splits:
            for packed, split, counts, faulty in in_order(pool, pack_task, tasks, 4 * args.jobs):
                pack.write(packed)
                splits.write(split)
                tally.add(counts)
                faults += faulty
                if time.perf_counter() - shown > 30:
                    shown = time.perf_counter()
                    print(f"{tally.counts['games']} of {games} games, {shown - began:.0f} s", flush=True)
        if faults:
            raise Refused(f"{len(faults)} faulty games, nothing packed:\n  " + "\n  ".join(faults[:20]))
        partial[0].replace(out)
        partial[1].replace(splits_path)
    finally:
        for path in partial:
            path.unlink(missing_ok=True)
    seconds = time.perf_counter() - began
    counts = tally.counts
    document = {
        "schema": SCHEMA,
        "format": "viriformat, as 2.0.1 and 3.0.0 read it",
        "pack": {"file": out.name, "bytes": out.stat().st_size, "sha256": sha256(out)},
        "splits": {"file": splits_path.name, "sha256": sha256(splits_path), "codes": SPLIT_CODES,
                   "function": "tools/texel/extract.py, split_for", "validation_pct": VALIDATION_PCT,
                   "test_pct": TEST_PCT, "games": {name: tally.splits[name] for name in SPLIT_CODES}},
        "game_file": {"path": str(source.path), "bytes": source.path.stat().st_size, "sha256": source.sha256,
                      "manifest": str(source.manifest), "manifest_sha256": sha256(source.manifest)},
        "counts": {"games": counts["games"], "plies": counts["plies"], "longest_game": tally.longest,
                   "results": {name: tally.results[name] for name in RESULTS},
                   "terminations": dict(sorted(tally.terminations.items())), "ends": dict(sorted(tally.ends.items())),
                   "runner_terminations": source.runner_terminations, "mate_scores": counts["mate_scores"],
                   "plies_at_cap": counts["plies_at_cap"]},
        "labels": {"rule": labels.rule, "side": "White", "mate_in_n": f"{MATE_TOP} - n", "reserved": NO_EXACT_LABEL,
                   "reserved_plies": 0 if labels.as_printed else counts["plies_at_cap"]},
        "engine": {key: record["engine"].get(key) for key in ("sha256", "git_sha", "bench_nodes")},
        "limits": {"hard_nodes": labels.hard_nodes, "soft_nodes": record.get("soft_nodes_per_move")},
        "constants": constants,
        "tool": tool_revision("tools/pack_games.py", "tools/texel/extract.py"),
    }
    manifest_path.write_text(json.dumps(document, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{counts['games']} games, {counts['plies']} plies in {seconds:.1f} s with {args.jobs} workers: "
          f"{counts['games'] / seconds:.0f} games/s, {counts['plies'] / seconds:.0f} plies/s")
    print(f"{out.name}: {out.stat().st_size} bytes, {out.stat().st_size / max(1, counts['plies']):.2f} a ply")
    at_cap = counts["plies_at_cap"] / max(1, counts["plies"])
    if at_cap > 0.5:
        print(f"WARNING: {at_cap:.1%} of the plies ended at the cap of {labels.hard_nodes} nodes; "
              f"labels {labels.rule}")
    return 0


# --- the proof ---------------------------------------------------------------


@dataclass(frozen=True)
class Ply:
    move: chess.Move
    score: int


def decode_game(data: bytes) -> tuple[chess.Board, list[Ply], int]:
    """A packed game as the format's reader takes it, each move checked legal and
    its flag against what the move is; the board is left at the start."""
    occupied, pieces, side_ep, halfmoves, fullmoves, score, result, extra = START.unpack_from(data)
    if data[-4:] != END or (score, extra) != (0, 0) or result not in RESULTS.values():
        raise ValueError("a malformed start or end")
    board = chess.Board(None)
    seen_king = {chess.WHITE: False, chess.BLACK: False}
    squares = [square for square in chess.SQUARES if occupied >> square & 1]
    for index, square in enumerate(squares):
        nibble = pieces[index // 2] >> 4 * (index % 2) & 0xF
        colour, code = nibble < 8, nibble & 7
        if code == 7:
            raise ValueError("a piece code the format does not have")
        if code == CASTLING_ROOK:
            home = 0 if colour else 56
            if square != home + (7 if seen_king[colour] else 0):
                raise ValueError("a castling rook off its corner")
            board.castling_rights |= chess.BB_SQUARES[square]
        kind = chess.ROOK if code == CASTLING_ROOK else code + 1
        seen_king[colour] |= kind == chess.KING
        board.set_piece_at(square, chess.Piece(kind, colour))
    board.turn = side_ep < 0x80
    board.ep_square = None if side_ep & 0x7F == NO_SQUARE else side_ep & 0x7F
    board.halfmove_clock, board.fullmove_number = halfmoves, fullmoves
    if not board.is_valid():
        raise ValueError(f"an invalid start: {board.fen()}")
    first, plies = board.copy(), []
    for word, score in PLY.iter_unpack(data[START.size:-4]):
        origin, target, flag = word & 63, word >> 6 & 63, word & 0xC000
        promotion = (word >> 12 & 3) + chess.KNIGHT if flag == PROMOTION else None
        if flag == CASTLING:
            if board.piece_at(target) != chess.Piece(chess.ROOK, board.turn):
                raise ValueError("castling with no rook")
            target = origin + (2 if target > origin else -2)
        move = chess.Move(origin, target, promotion)
        if not board.is_legal(move):
            raise ValueError(f"{move.uci()} is illegal in {board.fen()}")
        if (flag == CASTLING) != board.is_castling(move) or (flag == EN_PASSANT) != board.is_en_passant(move):
            raise ValueError(f"{move.uci()} has the wrong flag in {board.fen()}")
        plies.append(Ply(move, score))
        board.push(move)
    return first, plies, result


def pack_offsets(data) -> array.array:
    """Where each packed game starts, and the file's length after the last."""
    offsets, position = array.array("Q", [0]), 0
    while position < len(data):
        end = data.find(END, position + START.size)
        while end >= 0 and (end - position) % 4:
            end = data.find(END, end + 1)
        if end < 0:
            raise Refused(f"the pack ends inside the game at byte {position}")
        position = end + 4
        offsets.append(position)
    return offsets


def expected_score(comment: str, white: bool, hard_nodes: int, rule: str) -> int:
    """The score a ply should hold, worked out apart from `pack_score`."""
    fields = dict(part.split("=", 1) for part in comment.split())
    if int(fields["n"]) >= hard_nodes and rule == EXACT_ONLY:
        return NO_EXACT_LABEL
    shown, sign = fields["s"], 1 if white else -1
    if not shown.startswith("#"):
        return sign * int(shown)
    return sign * (-1 if shown.startswith("#-") else 1) * (MATE_TOP - int(shown.lstrip("#-")))


@dataclass(frozen=True)
class VerifyTask:
    games: pathlib.Path
    pack: pathlib.Path
    # A game's number, its split's code, its bytes in the game file and in the pack.
    rows: list[tuple[int, int, range, range]]
    hard_nodes: int
    rule: str


def verify_task(task: VerifyTask) -> tuple[int, int, list[str]]:
    plies, wrong = 0, []
    with task.games.open("rb") as games, task.pack.open("rb") as pack:
        for number, split, text_range, pack_range in task.rows:
            games.seek(text_range.start)
            pack.seek(pack_range.start)
            game = chess.pgn.read_game(io.StringIO(games.read(len(text_range)).decode("utf-8")))
            try:
                start, packed, result = decode_game(pack.read(len(pack_range)))
                nodes = list(game.mainline())
                if game.errors:
                    raise ValueError(f"the game file's game does not read: {game.errors[0]}")
                if start.fen() != game.board().fen():
                    raise ValueError(f"starts from {start.fen()}, not {game.board().fen()}")
                if [ply.move for ply in packed] != [node.move for node in nodes]:
                    raise ValueError("other moves than the game file's")
                board = start.copy()
                for ply in packed:
                    board.push(ply.move)
                if board.fen() != game.end().board().fen():
                    raise ValueError(f"ends in {board.fen()}, not {game.end().board().fen()}")
                if result != RESULTS.get(game.headers["Result"]):
                    raise ValueError(f"result {result} for {game.headers['Result']}")
                for index, (ply, node) in enumerate(zip(packed, nodes)):
                    due = expected_score(node.comment, node.turn() == chess.BLACK, task.hard_nodes, task.rule)
                    if ply.score != due:
                        raise ValueError(f"ply {index + 1} scores {ply.score}, not {due}")
                if split != SPLIT_CODES[extract.split_for(game, VALIDATION_PCT, TEST_PCT)]:
                    raise ValueError(f"split {split} is not the start's")
                plies += len(packed)
            except (ValueError, KeyError) as fault:
                wrong.append(f"game {number + 1}: {fault}")
    return len(task.rows), plies, wrong


def bullet_count(tool: pathlib.Path, pack: pathlib.Path) -> tuple[int, int]:
    """The games and positions `bullet-utils viribinpack count` finds. It stops
    without a word at the first game it cannot read, so both must be compared."""
    done = subprocess.run([str(tool), "viribinpack", "count", str(pack)], capture_output=True, text=True)
    found = re.search(r"Games = (\d+)\s+Positions = (\d+)", done.stdout)
    if done.returncode != 0 or not found:
        raise Refused(f"{tool.name} exited {done.returncode}: {(done.stderr or done.stdout)[-400:]}")
    return int(found[1]), int(found[2])


def verify_command(args: argparse.Namespace) -> int:
    pack = args.pack.resolve()
    splits_path, manifest_path = sidecars(pack)
    record = load_json(manifest_path)
    if record.get("schema") != SCHEMA:
        raise Refused(f"{manifest_path.name} is of schema {record.get('schema')!r}")
    games_path = (args.games or pathlib.Path(record["game_file"]["path"])).resolve()
    for path, said in ((pack, record["pack"]), (splits_path, record["splits"]), (games_path, record["game_file"])):
        if sha256(path) != said["sha256"]:
            raise Refused(f"{path.name} is not the file {manifest_path.name} describes")
    splits = splits_path.read_bytes()
    with pack.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        packed = pack_offsets(data)
        results = Counter(data[start + 30] for start in packed[:-1])
    with games_path.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        written = game_offsets(data)
    games = len(packed) - 1
    plies = (packed[-1] - games * (START.size + len(END))) // PLY.size
    counts = record["counts"]
    for name, found, said in (
            ("games in the pack", games, counts["games"]), ("games in the game file", len(written) - 1, counts["games"]),
            ("plies", plies, counts["plies"]), ("splits", len(splits), counts["games"]),
            ("results", {name: results[code] for name, code in RESULTS.items()}, counts["results"]),
            ("games a split", {name: splits.count(code) for name, code in SPLIT_CODES.items()},
             record["splits"]["games"])):
        if found != said:
            raise Refused(f"{name}: {found}, and the manifest says {said}")
    print(f"The counts agree: {games} games, {plies} plies")
    if args.bullet_utils:
        found = bullet_count(args.bullet_utils, pack)
        if found != (games, plies):
            raise Refused(f"{args.bullet_utils.name} counts {found[0]} games and {found[1]} positions")
        print(f"{args.bullet_utils.name} counts the same")
    else:
        print("The independent count of bullet-utils was not run (--bullet-utils)")
    chosen = range(games) if args.all else sorted(random.Random(args.seed).sample(range(games), min(args.sample, games)))
    rows = [(i, splits[i], range(written[i], written[i + 1]), range(packed[i], packed[i + 1])) for i in chosen]
    tasks = (VerifyTask(games_path, pack, rows[at:at + 64], record["limits"]["hard_nodes"], record["labels"]["rule"])
             for at in range(0, len(rows), 64))
    replayed, checked, wrong = 0, 0, []
    began = time.perf_counter()
    with Pool(args.jobs) as pool:
        for done, count, faults in in_order(pool, verify_task, tasks, 4 * args.jobs):
            replayed, checked, wrong = replayed + done, checked + count, wrong + faults
    if wrong:
        raise Refused(f"{len(wrong)} of {replayed} games are not the game file's:\n  " + "\n  ".join(wrong[:20]))
    print(f"{replayed} games, {checked} plies replayed to the game file's moves, scores, results, splits and "
          f"final positions in {time.perf_counter() - began:.1f} s")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(required=True, metavar="COMMAND")
    pack = commands.add_parser("pack", help="pack a game file")
    pack.add_argument("games", type=pathlib.Path)
    pack.add_argument("--out", type=pathlib.Path, required=True, metavar="PACK.vf")
    pack.add_argument("--manifest", type=pathlib.Path, help="of the game file; beside it by default")
    pack.add_argument("--labels-as-printed", action="store_true",
                      help="keep the score of a ply at the cap: a trial of the tools, not a corpus")
    pack.set_defaults(run=pack_command)
    verify = commands.add_parser("verify", help="prove a pack against its game file")
    verify.add_argument("pack", type=pathlib.Path)
    verify.add_argument("--games", type=pathlib.Path, help="the game file, where it is not at the manifest's path")
    verify.add_argument("--sample", type=int, default=2000, metavar="GAMES")
    verify.add_argument("--seed", type=int, default=1, help="of the sample")
    verify.add_argument("--all", action="store_true", help="replay every game")
    verify.add_argument("--bullet-utils", type=pathlib.Path, metavar="EXE",
                        help="Bullet's bullet-utils, for a count of games and positions that is not ours")
    verify.set_defaults(run=verify_command)
    for command in (pack, verify):
        command.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    args = parser.parse_args(argv)
    return args.run(args)


if __name__ == "__main__":
    run_tool(main)
