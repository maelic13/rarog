"""Add positions whose men stand near the pawns to the candidate corpus.

Stockfish 11's scaling functions ask about exact geometry (the defending
king on the queening square, a rook behind its pawn, two pawns on one file
before a wrong bishop), which uniform placement almost never reaches. Here
the strong pawns go mostly to the far ranks and the other men mostly near
them, their path or the queening square. One family is written out in full:
KRP-KR with the pawn on the seventh and its rook in front of it.

Appends to <prefix>.fens and <prefix>.src; a placement already there is
skipped. Deterministic.

usage: make_clustered.py <prefix>
"""

import random
import sys

import chess

SEED = 2026120402
PER_SIGNATURE = 2500

SIGNATURES = [
    "KRP-KR", "KRP-KB", "KBPP-KB", "KBP-KB", "KBP-KP", "KBPP-KP", "KBP-KPP",
    "KBPP-KPP", "KRPP-KRP", "KNP-K", "KNP-KB", "KBP-KN", "KP-KP", "KPP-K",
    "KQ-KRP", "KQ-KRPP", "KR-KP", "KQ-KP", "KNN-KP", "KP-K", "KBP-K", "KBPP-K",
]

PIECES = {"K": chess.KING, "Q": chess.QUEEN, "R": chess.ROOK, "B": chess.BISHOP,
          "N": chess.KNIGHT, "P": chess.PAWN}


def relative(square_file: int, relative_rank: int, colour: bool) -> int:
    rank = relative_rank if colour else 7 - relative_rank
    return chess.square(square_file, rank)


def near(rng: random.Random, keys: list[int], taken: set[int], pawn: bool) -> int | None:
    for _ in range(40):
        roll = rng.random()
        if keys and roll < 0.7:
            key = rng.choice(keys)
            file = chess.square_file(key) + rng.randint(-2, 2)
            rank = chess.square_rank(key) + rng.randint(-2, 2)
        elif keys and roll < 0.85:
            file = chess.square_file(rng.choice(keys))
            rank = rng.randint(0, 7)
        else:
            file, rank = rng.randint(0, 7), rng.randint(0, 7)
        if not (0 <= file <= 7 and 0 <= rank <= 7):
            continue
        if pawn and rank in (0, 7):
            continue
        square = chess.square(file, rank)
        if square not in taken:
            return square
    return None


def clustered(rng: random.Random, signature: str, strong: bool) -> chess.Board | None:
    strong_men, weak_men = signature.split("-")
    board = chess.Board(None)
    taken: set[int] = set()
    keys: list[int] = []

    def put(square: int, letter: str, colour: bool) -> None:
        taken.add(square)
        board.set_piece_at(square, chess.Piece(PIECES[letter], colour))

    first_pawn = None
    for _ in range(strong_men.count("P")):
        if first_pawn is None:
            file = rng.choice([0, 1, 6, 7]) if rng.random() < 0.5 else rng.randint(0, 7)
        else:
            roll = rng.random()
            base = chess.square_file(first_pawn)
            file = base if roll < 0.4 else base + rng.choice([-1, 1]) if roll < 0.8 else rng.randint(0, 7)
            if not 0 <= file <= 7:
                file = base
        rank = rng.choice([4, 5, 6]) if rng.random() < 0.7 else rng.randint(1, 3)
        square = relative(file, rank, strong)
        if square in taken:
            return None
        put(square, "P", strong)
        first_pawn = first_pawn if first_pawn is not None else square
        step = 8 if strong else -8
        keys.append(square)
        keys.extend(sq for sq in (square + step, square + 2 * step, square + 3 * step) if 0 <= sq < 64)
        keys.append(relative(file, 7, strong))
    for _ in range(weak_men.count("P")):
        strong_pawns = list(board.pieces(chess.PAWN, strong))
        square = None
        if strong_pawns and rng.random() < 0.5:
            ahead = rng.choice(strong_pawns) + (8 if strong else -8) * rng.randint(1, 2)
            if 8 <= ahead < 56 and ahead not in taken:
                square = ahead
        if square is None:
            square = near(rng, keys, taken, pawn=True)
        if square is None:
            return None
        put(square, "P", not strong)
        keys.append(square)
    for men, colour in ((strong_men, strong), (weak_men, not strong)):
        for letter in men:
            if letter == "P":
                continue
            square = near(rng, keys, taken, pawn=False)
            if square is None:
                return None
            put(square, letter, colour)
    board.turn = rng.choice([chess.WHITE, chess.BLACK])
    if not board.is_valid() or board.is_check():
        return None
    return board


def rook_before_pawn(strong: bool):
    """KRP-KR, the pawn on the seventh, its rook on the queening square, the
    defending king two or three files off on the pawn's rank, the defending
    rook on the pawn's file: every square of the attacking king."""
    for pawn_file, king_files in ((0, (6, 7)), (7, (1, 0))):
        for king_file in king_files:
            for rook_rank in range(6):
                for strong_king in range(64):
                    for turn in (chess.WHITE, chess.BLACK):
                        board = chess.Board(None)
                        squares = {
                            relative(pawn_file, 6, strong): chess.Piece(chess.PAWN, strong),
                            relative(pawn_file, 7, strong): chess.Piece(chess.ROOK, strong),
                            relative(king_file, 6, strong): chess.Piece(chess.KING, not strong),
                            relative(pawn_file, rook_rank, strong): chess.Piece(chess.ROOK, not strong),
                        }
                        if strong_king in squares:
                            continue
                        squares[strong_king] = chess.Piece(chess.KING, strong)
                        for square, piece in squares.items():
                            board.set_piece_at(square, piece)
                        board.turn = turn
                        if board.is_valid() and not board.is_check():
                            yield board


def fen_of(board: chess.Board) -> str:
    return f"{board.board_fen()} {'w' if board.turn else 'b'} - - 0 1"


def main() -> int:
    prefix = sys.argv[1]
    rng = random.Random(SEED)
    with open(prefix + ".fens", encoding="ascii") as handle:
        seen = {" ".join(line.split()[:3]) for line in handle if line.strip()}
    fens: list[str] = []
    tags: list[str] = []

    def add(board: chess.Board, tag: str) -> bool:
        fen = fen_of(board)
        key = " ".join(fen.split()[:3])
        if key in seen:
            return False
        seen.add(key)
        fens.append(fen)
        tags.append(tag)
        return True

    for signature in SIGNATURES:
        for strong in (chess.WHITE, chess.BLACK):
            made = tries = 0
            while made < PER_SIGNATURE and tries < PER_SIGNATURE * 100:
                tries += 1
                board = clustered(rng, signature, strong)
                if board is not None:
                    made += add(board, f"clu:{signature}:{'w' if strong else 'b'}")
    for strong in (chess.WHITE, chess.BLACK):
        for board in rook_before_pawn(strong):
            add(board, f"fam:KRP-KR-seventh:{'w' if strong else 'b'}")

    with open(prefix + ".fens", "a", encoding="ascii", newline="\n") as handle:
        handle.write("\n".join(fens) + "\n")
    with open(prefix + ".src", "a", encoding="ascii", newline="\n") as handle:
        handle.write("\n".join(tags) + "\n")
    print(f"clustered: {len(fens)} positions added for {len(SIGNATURES)} signatures and one family")
    return 0


if __name__ == "__main__":
    sys.exit(main())
