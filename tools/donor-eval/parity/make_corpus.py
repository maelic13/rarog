"""Build the candidate corpus for the evaluation port's parity table.

Three sources, every FEN written with halfmove clock 0 and move number 1
(the port's evaluation does not read the clock), no position in check, no
duplicate placement:

  b0    B.0's corpus, in its order.
  game  positions from the kernel's own games (RAR-S139) and the donor arm's
        (RAR-O13, sf_11) with at most 12 men, capped per material signature.
  syn   random legal positions for each material signature Stockfish 11's
        material table treats specially, both strong colours, with the
        rook-file pawn placements its drawing rules ask about.

Writes <out>.fens (one FEN a line) and <out>.src (one source tag a line, the
same order). Deterministic: a fixed seed, sources read in order.

usage: make_corpus.py <b0 corpus> <rows s139> <rows o13> <out prefix>
"""

import random
import sys
from collections import defaultdict

import chess

SEED = 20261204
PER_SIGNATURE = 300
PER_VARIANT = 120
GAME_CAP = 150
GAME_MEN = 12

# Strong side's men, then the weak side's, kings included.
SIGNATURES = [
    # Value functions with their own material key.
    "KP-K", "KNN-K", "KBN-K", "KR-KP", "KR-KB", "KR-KN", "KQ-KP", "KQ-KR", "KNN-KP",
    # The generic mate against a bare king.
    "KQ-K", "KR-K", "KBB-K", "KQQ-K", "KRR-K", "KQR-K", "KRB-K", "KRN-K", "KQB-K",
    "KQN-K", "KRP-K", "KQP-K", "KBBP-K", "KRPP-K", "KBNP-K", "KNNN-K", "KBBB-K",
    # Scaling functions with their own material key.
    "KNP-K", "KNP-KB", "KRP-KR", "KRP-KB", "KBP-KB", "KBP-KN", "KBPP-KB", "KRPP-KRP",
    # A bishop and pawns, against anything.
    "KBP-K", "KBPP-K", "KBPPP-K", "KBP-KP", "KBPP-KP", "KBP-KPP", "KBPP-KPP",
    "KBP-KR", "KBPP-KN", "KBPP-KR", "KBP-KQ", "KBPPP-KPP",
    # A queen against a rook and pawns.
    "KQ-KRP", "KQ-KRPP", "KQ-KRPPP",
    # Pawns alone.
    "KPP-K", "KPPP-K", "KP-KP", "KPP-KP", "KPP-KPP", "KPPP-KPP", "KPPPP-KPPP",
    # No pawns and little to choose: the material table's own factors.
    "K-K", "KB-K", "KN-K", "KN-KN", "KB-KB", "KB-KN", "KNN-KN", "KNN-KB", "KBN-KB",
    "KBN-KN", "KBB-KN", "KBB-KB", "KR-KBP", "KR-KNP", "KRB-KR", "KRN-KR", "KQ-KRB",
    "KQ-KRN", "KQ-KBB", "KQ-KNN", "KQ-KBN", "KQB-KQ", "KQN-KQ", "KRR-KRB", "KRR-KRN",
    "KRB-KBB", "KRN-KBN", "KQR-KQB", "KRR-KQ", "KQ-KQ", "KR-KR", "KRBN-KRB",
    # One pawn and little to choose.
    "KRP-KBP", "KRP-KNP", "KNP-KN", "KBP-KBP", "KNP-KNP", "KRP-KRP", "KQP-KQ",
    "KRPP-KR", "KRPP-KRPP", "KBNP-KB", "KRBP-KR", "KRNP-KR", "KQP-KRB",
    # Opposite bishops with more on the board.
    "KBPP-KBP", "KBPPP-KBPP", "KBPPP-KBP", "KRBPP-KRBP", "KRBPPP-KRBPP",
    "KQBPPP-KQBPP", "KBNPP-KBNP", "KRBPP-KRB",
]

# Signatures whose drawing rules ask where the pawns stand: also drawn with
# every strong pawn on one rook file.
ROOK_FILE = {
    "KBP-K", "KBPP-K", "KBPPP-K", "KBP-KP", "KBPP-KP", "KBP-KPP", "KBPP-KPP",
    "KBPPP-KPP", "KPP-K", "KPPP-K", "KNP-K", "KBP-KN", "KBP-KR", "KBP-KQ",
    "KRP-KR", "KRP-KB", "KRPP-KRP", "KQ-KRP",
}

PIECES = {"K": chess.KING, "Q": chess.QUEEN, "R": chess.ROOK, "B": chess.BISHOP,
          "N": chess.KNIGHT, "P": chess.PAWN}
PAWN_SQUARES = list(range(8, 56))
ALL_SQUARES = list(range(64))


def fen_of(board: chess.Board) -> str:
    castling = board.castling_xfen() if board.castling_rights else "-"
    return f"{board.board_fen()} {'w' if board.turn else 'b'} {castling} - 0 1"


def random_position(rng: random.Random, signature: str, strong: bool, rook_file: bool):
    """One random placement, or None when it is not a legal position to score."""
    strong_men, weak_men = signature.split("-")
    board = chess.Board(None)
    taken: set[int] = set()
    file_choice = rng.choice([0, 7])
    for men, colour in ((strong_men, strong), (weak_men, not strong)):
        for letter in men:
            piece = PIECES[letter]
            if piece == chess.PAWN:
                squares = PAWN_SQUARES
                if rook_file and colour == strong:
                    squares = [sq for sq in PAWN_SQUARES if chess.square_file(sq) == file_choice]
            else:
                squares = ALL_SQUARES
            free = [sq for sq in squares if sq not in taken]
            if not free:
                return None
            square = rng.choice(free)
            taken.add(square)
            board.set_piece_at(square, chess.Piece(piece, colour))
    board.turn = rng.choice([chess.WHITE, chess.BLACK])
    if not board.is_valid() or board.is_check():
        return None
    return board


def signature_of(board: chess.Board) -> tuple[str, bool]:
    """The material signature, strong side first, and the strong colour."""
    def men(colour: bool) -> str:
        return "K" + "".join(
            letter * len(board.pieces(PIECES[letter], colour)) for letter in "QRBNP"
        )

    def weight(colour: bool) -> tuple[int, int]:
        values = {"Q": 2538, "R": 1276, "B": 825, "N": 781}
        material = sum(
            values[letter] * len(board.pieces(PIECES[letter], colour)) for letter in "QRBN"
        )
        return material, len(board.pieces(chess.PAWN, colour))

    strong = weight(chess.WHITE) >= weight(chess.BLACK)
    return f"{men(strong)}-{men(not strong)}", strong


def placement_key(fen: str) -> str:
    return " ".join(fen.split()[:3])


def main() -> int:
    b0_path, s139_path, o13_path, prefix = sys.argv[1:5]
    rng = random.Random(SEED)
    seen: set[str] = set()
    fens: list[str] = []
    tags: list[str] = []

    def add(board: chess.Board, tag: str) -> bool:
        if not board.is_valid() or board.is_check():
            return False
        fen = fen_of(board)
        key = placement_key(fen)
        if key in seen:
            return False
        seen.add(key)
        fens.append(fen)
        tags.append(tag)
        return True

    with open(b0_path, encoding="ascii") as handle:
        for line in handle:
            if line.strip():
                add(chess.Board(line.split("\t")[0].strip()), "b0")
    b0_count = len(fens)

    taken_per: dict[tuple[str, bool], int] = defaultdict(int)
    for path, name in ((s139_path, "s139"), (o13_path, "o13")):
        with open(path, encoding="ascii") as handle:
            for line in handle:
                fen = line.split(";")[0].strip()
                if not fen:
                    continue
                # Count the men from the placement before parsing the board.
                if sum(ch.isalpha() for ch in fen.split()[0]) > GAME_MEN:
                    continue
                board = chess.Board(fen)
                signature = signature_of(board)
                if taken_per[signature] >= GAME_CAP:
                    continue
                if add(board, f"game:{name}:{signature[0]}:{'w' if signature[1] else 'b'}"):
                    taken_per[signature] += 1
    game_count = len(fens) - b0_count

    for signature in SIGNATURES:
        variants = [(False, PER_SIGNATURE)]
        if signature in ROOK_FILE:
            variants.append((True, PER_VARIANT))
        for strong in (chess.WHITE, chess.BLACK):
            for rook_file, wanted in variants:
                made = tries = 0
                while made < wanted and tries < wanted * 200:
                    tries += 1
                    board = random_position(rng, signature, strong, rook_file)
                    if board is None:
                        continue
                    tag = f"syn:{signature}:{'w' if strong else 'b'}" + (":rf" if rook_file else "")
                    made += add(board, tag)
    syn_count = len(fens) - b0_count - game_count

    with open(prefix + ".fens", "w", encoding="ascii", newline="\n") as handle:
        handle.write("\n".join(fens) + "\n")
    with open(prefix + ".src", "w", encoding="ascii", newline="\n") as handle:
        handle.write("\n".join(tags) + "\n")
    print(
        f"corpus: {len(fens)} positions: b0 {b0_count}, game {game_count} "
        f"({len(taken_per)} signatures), synthetic {syn_count} ({len(SIGNATURES)} signatures)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
