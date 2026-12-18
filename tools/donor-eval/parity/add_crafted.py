"""Append hand-built positions, each with its file mirror and colour flip.

One sub-condition of Stockfish 11's KRP-KR rule was reached by no random
placement: the attacking rook behind its pawn, the attacking king beside
the queening square but two squares from the pawn's stop, the defending
king within two squares of that rook. Two positions, one for each side to
move, written from the rule's own inequalities.

usage: add_crafted.py <pool prefix>
"""

import sys

import chess

CRAFTED = [
    "1K6/8/8/2P5/7r/8/1k6/2R5 w - - 0 1",
    "1K6/8/8/2P5/7r/8/2R5/k7 b - - 0 1",
]


def fen_of(board: chess.Board) -> str:
    return f"{board.board_fen()} {'w' if board.turn else 'b'} - - 0 1"


def main() -> int:
    prefix = sys.argv[1]
    with open(prefix + ".fens", encoding="ascii") as handle:
        seen = {" ".join(line.split()[:3]) for line in handle if line.strip()}
    fens = []
    for fen in CRAFTED:
        board = chess.Board(fen)
        for variant in (
            board,
            board.transform(chess.flip_horizontal),
            board.mirror(),
            board.mirror().transform(chess.flip_horizontal),
        ):
            assert variant.is_valid() and not variant.is_check(), variant.fen()
            text = fen_of(variant)
            key = " ".join(text.split()[:3])
            if key not in seen:
                seen.add(key)
                fens.append(text)
    with open(prefix + ".fens", "a", encoding="ascii", newline="\n") as handle:
        handle.write("\n".join(fens) + "\n")
    with open(prefix + ".src", "a", encoding="ascii", newline="\n") as handle:
        handle.write("\n".join("man:KRP-KR" for _ in fens) + "\n")
    print(f"crafted: {len(fens)} positions added")
    return 0


if __name__ == "__main__":
    sys.exit(main())
