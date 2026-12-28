"""Check a corpus and a training file of `rarog-trainer stream` from the packs.

    python tools/trainer/check_stream.py CORPUS_FOLDER [TRAINING.rows ...]

Everything is worked out again with python-chess from the packs the corpus names,
sharing no code with the trainer: which plies give a row, each rule's count, the
targets, the results and the rows' bytes. The corpus's output scales are taken from
its manifest and each is held to be a least squared error. The validation and the test rows are in
the packs' order, so their files are compared by hash; the test file itself is not
opened. A training file is compared as a sorted list of rows, since its order is
its seed's. It takes about a minute for 20,000 games.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import struct
import sys
from collections import Counter
from collections.abc import Iterator
from pathlib import Path

import chess

START = struct.Struct("<Q16sBBHhBB")
PLY = struct.Struct("<Hh")
ROW = struct.Struct("<Q16shBBBB2x")
SPLITS = ("train", "validation", "test")
KINDS = ("pawn", "knight", "bishop", "rook", "queen")
CASTLING_ROOK = 6


def read_start(data: bytes, at: int) -> tuple[chess.Board, int]:
    """The start position of the game at `at`, and its result from White's side."""
    occupied, nibbles, side, clock, fullmove, _, result, _ = START.unpack_from(data, at)
    board = chess.Board(None)
    squares = [square for square in chess.SQUARES if occupied >> square & 1]
    for i, square in enumerate(squares):
        code = nibbles[i // 2] >> 4 * (i % 2) & 15
        kind = code & 7
        if kind == CASTLING_ROOK:
            board.castling_rights |= chess.BB_SQUARES[square]
            kind = chess.ROOK - 1
        board.set_piece_at(square, chess.Piece(kind + 1, code < 8))
    board.turn = side < 128
    board.ep_square = side & 127 if side & 127 < 64 else None
    board.halfmove_clock, board.fullmove_number = clock, fullmove
    return board, result


def read_move(code: int) -> chess.Move:
    start, end, flags = code & 63, code >> 6 & 63, code & 0xC000
    if flags == 0xC000:
        return chess.Move(start, end, (code >> 12 & 3) + chess.KNIGHT)
    if flags == 0x8000:  # castling is written as the king taking its rook
        end = chess.square(chess.G1 if end > start else chess.C1, chess.square_rank(start))
    return chess.Move(start, end)


def row_bytes(board: chess.Board, target: int, result: int) -> bytes:
    """The row from the side to move: its men first, Black's board turned over."""
    black = board.turn == chess.BLACK
    men = {}
    for square, piece in board.piece_map().items():
        men[square ^ 56 if black else square] = piece.piece_type - 1 + 8 * (piece.color != board.turn)
    nibbles, occupied, own_king, other_king = bytearray(16), 0, 0, 0
    for i, square in enumerate(sorted(men)):
        occupied |= 1 << square
        nibbles[i // 2] |= men[square] << 4 * (i % 2)
        if men[square] == 5:
            own_king = square
        elif men[square] == 13:
            other_king = square ^ 56
    if black:
        target, result = -target, 2 - result
    return ROW.pack(occupied, bytes(nibbles), target, result, own_king, other_king, board.halfmove_clock)


class Scale:
    """From a printed score to the unit of the evaluator."""

    def __init__(self, constants: dict) -> None:
        self.printed, self.search = constants["printed_score"], constants["search_scaling"]

    def target(self, cp: int, board: chess.Board) -> int:
        counts = [len(board.pieces(kind + 1, True)) + len(board.pieces(kind + 1, False)) for kind in range(5)]
        weigh = lambda values: sum(n * values[name] for n, name in zip(counts, KINDS, strict=True))  # noqa: E731
        least, most = self.printed["material_range"]
        m = min(max(weigh(self.printed["material"]), least), most) / self.printed["anchor"]
        a = sum(c * m**power for c, power in zip(self.printed["a"], (3, 2, 1, 0), strict=True))
        value = cp * a / 100 / (1 + weigh(self.search) / self.search["material_divisor"])
        return half_away(value)


MASK = 2**64 - 1
GAMES_ORDER = 1


def shuffled(items: list, seed: int) -> list:
    """The trainer's order of a list: SplitMix64, and a swap from the last place down."""
    items, state = list(items), seed
    for last in range(len(items) - 1, 0, -1):
        state = (state + 0x9E3779B97F4A7C15) & MASK
        z = (state ^ state >> 30) * 0xBF58476D1CE4E5B9 & MASK
        z = (z ^ z >> 27) * 0x94D049BB133111EB & MASK
        other = (z ^ z >> 31) * (last + 1) >> 64
        items[last], items[other] = items[other], items[last]
    return items


def half_away(value: float) -> int:
    return int(math.copysign(math.floor(abs(value) + 0.5), value))


def at_own_scale(row: bytes, unit: int, scales: list[float]) -> bytes:
    """The row with its target put at its output's own scale."""
    occupied, men, target, *rest = ROW.unpack(row)
    scaled = half_away(target * unit / scales[(occupied.bit_count() - 2) // 4])
    return ROW.pack(occupied, men, min(max(scaled, -32_767), 32_767), *rest)


def scales_are_least(rows: list, scales: dict) -> bool:
    """Whether every recorded scale has a lower squared error than its near neighbours."""
    cells: dict[int, Counter] = {output: Counter() for output in range(-1, 8)}
    for _, row in rows:
        occupied, _, target, result, *_ = ROW.unpack(row)
        for output in (-1, (occupied.bit_count() - 2) // 4):
            cells[output][target, result] += 1

    def error(output: int, scale: float) -> float:
        chance = lambda target: 1 / (1 + math.exp(-max(-700, min(700, target / scale))))  # noqa: E731
        return sum(n * (chance(target) - result / 2) ** 2 for (target, result), n in cells[output].items())

    good = True
    for output, fit in enumerate([scales["overall"], *scales["by_output"]], -1):
        scale, rows_of_fit = fit["scale"], sum(cells[output].values())
        least = scale is None or error(output, scale) <= min(error(output, scale * by) for by in (0.995, 1.005))
        good &= least and rows_of_fit == fit["rows"]
    return good


def games(corpus: dict) -> Iterator[tuple[str, chess.Board, int, list[tuple[int, int]]]]:
    """Each game's split, start, result and plies, in the packs' order."""
    for pack in corpus["packs"]:
        path = Path(pack["path"])
        data, splits, at = path.read_bytes(), path.with_suffix(".splits").read_bytes(), 0
        for split in splits:
            board, result = read_start(data, at)
            at += START.size
            plies = []
            while (ply := PLY.unpack_from(data, at))[0]:
                plies.append(ply)
                at += PLY.size
            at += PLY.size
            yield SPLITS[split], board, result, plies
        if at != len(data):
            sys.exit(f"{path}: {len(data) - at} bytes after the last game")


def place(board: chess.Board) -> tuple:
    return (board.pawns, board.knights, board.bishops, board.rooks, board.queens, board.kings,
            board.occupied_co[chess.WHITE], board.turn)


def rows_of_game(board: chess.Board, result: int, plies: list, recipe: dict, corpus: dict, counts: Counter):
    """(position, row) of the plies that give a row, dropping as the rules say."""
    scale, reserved = Scale(corpus["constants"]), corpus["labels"]["reserved"]
    band = corpus["constants"]["printed_score"]["largest_ordinary_cp"]
    board, seen = board.copy(), set()
    counts["games"] += 1
    for number, (code, cp) in enumerate(plies):
        move, reason, target = read_move(code), None, 0
        counts["plies"] += 1
        if cp == reserved:
            reason = "no_exact_label"
        elif abs(cp) >= band or abs(target := scale.target(cp, board)) > 32_767:
            reason = "beyond_ordinary_scores"
        elif board.is_check():
            reason = "in_check"
        elif board.is_capture(move) or move.promotion:
            reason = "capture_or_promotion"
        elif number < recipe["first_ply"]:
            reason = "before_first_ply"
        elif recipe["max_cp"] is not None and abs(cp) > recipe["max_cp"]:
            reason = "outside_score_band"
        elif recipe["max_clock"] is not None and board.halfmove_clock > recipe["max_clock"]:
            reason = "clock_too_high"
        elif place(board) in seen:
            reason = "repeat_in_game"
        if reason:
            counts[reason] += 1
        else:
            seen.add(place(board))
            yield place(board), row_bytes(board, target, result)
        board.push(move)


def check(name: str, counts: Counter, rows: list, recorded: dict) -> bool:
    wanted = {**recorded["dropped"], "games": recorded["games"], "plies": recorded["plies"], "rows": recorded["rows"],
              "unique_positions": recorded["unique_positions"]}
    found = {**{key: 0 for key in wanted}, **counts, "rows": len(rows),
             "unique_positions": len({position for position, _ in rows})}
    wrong = {key: (found[key], wanted.get(key)) for key in found if found[key] != wanted.get(key)}
    print(f"{name}: {len(rows)} rows, counts {'differ, found and recorded: ' + str(wrong) if wrong else 'agree'}")
    return not wrong


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("corpus", type=Path)
    parser.add_argument("training", type=Path, nargs="*")
    args = parser.parse_args()
    corpus = json.loads((args.corpus / "corpus.manifest.json").read_text())
    every_game = list(games(corpus))
    skip_rule_alone = {"first_ply": 0, "max_cp": None, "max_clock": None}

    in_training = set()
    for split, board, _, plies in every_game:
        if split == "train":
            board = board.copy()
            in_training.add(place(board))
            for code, _ in plies:
                board.push(read_move(code))
                in_training.add(place(board))
    good = len(in_training) == corpus["training_positions"]
    print(f"training positions: {len(in_training)}, recorded {corpus['training_positions']}")

    for name in ("validation", "test"):
        counts, rows = Counter(), []
        for split, board, result, plies in every_game:
            if split == name:
                for position, row in rows_of_game(board, result, plies, skip_rule_alone, corpus, counts):
                    if position in in_training:
                        counts["in_training"] += 1
                    else:
                        rows.append((position, row))
        good &= check(name, counts, rows, corpus[f"{name}_counts"])
        same = hashlib.sha256(b"".join(row for _, row in rows)).hexdigest() == corpus[name]["sha256"]
        print(f"{name}: the file's bytes {'agree' if same else 'DIFFER'}")
        good &= same

    if not args.training:
        return 0 if good else 1
    training_games = [game for game in every_game if game[0] == "train"]
    rows = [row for _, board, result, plies in training_games
            for row in rows_of_game(board, result, plies, skip_rule_alone, corpus, Counter())]
    least = scales_are_least(rows, corpus["scales"])
    print(f"the corpus's output scales {'are least squared errors' if least else 'ARE NOT least squared errors'}")
    good &= least

    for path in args.training:
        manifest = json.loads(path.with_suffix(".manifest.json").read_text())
        recipe, counts, rows, seen = manifest["recipe"], Counter(), [], set()
        chosen = range(len(training_games))
        if recipe["games"] is not None:
            chosen = sorted(shuffled(chosen, GAMES_ORDER)[: recipe["games"]])
        for _, board, result, plies in (training_games[game] for game in chosen):
            for position, row in rows_of_game(board, result, plies, recipe, corpus, counts):
                if recipe["drop_repeats"] and position in seen:
                    counts["repeat_across_games"] += 1
                else:
                    seen.add(position)
                    rows.append((position, row))
        good &= check(path.name, counts, rows, manifest["counts"])
        if recipe["own_output_scales"]:
            own = [fit["scale"] for fit in corpus["scales"]["by_output"]]
            unit = half_away(corpus["scales"]["overall"]["scale"])
            good &= (own, unit) == (manifest["target_scales"], manifest["unit_scale"])
            rows = [(position, at_own_scale(row, unit, own)) for position, row in rows]
        data = path.read_bytes()
        held = sorted(data[at : at + ROW.size] for at in range(0, len(data), ROW.size))
        same = held == sorted(row for _, row in rows)
        print(f"{path.name}: the rows {'agree' if same else 'DIFFER'}")
        good &= same
    return 0 if good else 1


if __name__ == "__main__":
    sys.exit(main())
