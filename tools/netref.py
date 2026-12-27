"""The integer reference of Rarog's network: its inputs, its arithmetic, its
file and the vectors that hold the engine and the trainer to them.

    python tools/netref.py write-net --kind random --seed 1 --out-dir <folder>
    python tools/netref.py write-net --kind material --width 1024 --out-dir <folder>
    python tools/netref.py eval <net> <positions.epd>
    python tools/netref.py indices <positions.epd>
    python tools/netref.py vectors <net> [<net> ...] --out <vectors.tsv>
    python tools/netref.py check <net> [<net> ...]

It is written to be read, not to be fast: Python's own integers, which never
wrap, and python-chess for the board. It shares no code with the engine or the
trainer. The contract is `analysis/f0_network_card_2026-12-27.md`, 6.1 and 6.4.

INPUTS. For a perspective P every man on the board is one input:

    side    0 for P's own men, 1 for the other side's
    kind    pawn 0, knight 1, bishop 2, rook 3, queen 4, king 5
    square  a1 0 ... h1 7, a2 8 ... h8 63, seen from P: for Black, square ^ 56
    mirror  when P's own king stands on files e to h, square ^ 7
    index   384 * side + 64 * kind + square

ARITHMETIC. `us` is the accumulator of the side to move, `them` the other
side's; W is the width; `/` divides toward zero, which Python's `//` does not
do on a negative value:

    accumulator[i] = hidden_bias[i] + sum over the inputs of hidden_weight[input][i]
    output         = (count of all men - 2) / 4
    s              = sum over i of clamp(us[i],   0, 255)^2 * weight[output][i]
                   + sum over i of clamp(them[i], 0, 255)^2 * weight[output][W + i]
    value          = ((s / 255) + bias[output]) * K / (255 * 64)

The value is the side to move's, and nothing holds it inside the search's
range here: a caller that needs that clamps the value it gets.

BOUNDS. `Network.bounds` gives the exact worst cases, and its docstring the
formulas. A file whose accumulators could leave 16 bits is refused. A file
whose sums could leave 32 bits is valid, and needs 64-bit arithmetic.

FILE. Little-endian: a header of 128 bytes, four tensors of 16-bit integers,
then zeros to a multiple of 64 bytes.

    0    8 bytes   the text RAROGNET
    8    u32       format version, 1
    12   u32       input set, 1
    16   u32       king buckets, 1
    20   u32       width W
    24   u32       outputs, 8
    28   u32       activation, 1
    32   u32       QA, 255
    36   u32       QB, 64
    40   u32       K, 1 to 4,096
    44   4 bytes   zero
    48   32 bytes  the king-bucket table, all zero with one bucket
    80   48 bytes  zero
    128            hidden weights 768 x W (for each input, its W values),
                   hidden biases W,
                   output weights 8 x 2W (for each output, the side to move's
                   W, then the other side's W), output biases 8

The padding is zero, so one network has one file whoever writes it, and a file
whose padding is anything else is refused. A file is named by the first twelve
hexadecimal digits of its SHA-256, with `.net` after them.

POSITIONS. `eval` and `indices` read one position a line, a FEN or an EPD, and
skip empty lines. They print its first four fields, joined by single spaces
and otherwise as written, then their columns, each after a tab. Input lists
are ascending, separated by commas.

VECTORS. A text file of tab-separated columns, LF line endings:

    #network  name  width  K  sum_min  sum_max  product_min  product_max  bits
        one line for each network, with its bounds; bits is 32 or 64
    #...      any other line that starts with # is a remark
    fen  output  us  them  <name of network 1>  <name of network 2> ...
        the one line of column titles
    then one line for each position: the FEN, the output used, the active
    inputs of the side to move and of the other side (ascending, separated by
    commas), and each network's value, in the order of the titles
"""

from __future__ import annotations

import argparse
import hashlib
import struct
import sys
from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass
from pathlib import Path

import chess

ROOT = Path(__file__).resolve().parents[1]
COHORT = ROOT / "tools" / "game_cohort_v1.epd"

INPUTS = 768
OUTPUTS = 8
MAX_MEN = 32
QA = 255
QB = 64
MAX_SCALE = 4096

MAGIC = b"RAROGNET"
VERSION = 1
INPUT_SET = 1
KING_BUCKETS = 1
ACTIVATION = 1
HEADER = struct.Struct("<8s9I4x32s48x")
RESERVED = (range(44, 48), range(80, 128))
ALIGNMENT = 64

I16 = range(-(2**15), 2**15)
I32 = range(-(2**31), 2**31)


class NetworkError(ValueError):
    """A network, or its file, that breaks the contract."""


class BadMagic(NetworkError):
    pass


class BadVersion(NetworkError):
    pass


class BadInputSet(NetworkError):
    pass


class BadKingBuckets(NetworkError):
    pass


class BadWidth(NetworkError):
    pass


class BadOutputs(NetworkError):
    pass


class BadActivation(NetworkError):
    pass


class BadQA(NetworkError):
    pass


class BadQB(NetworkError):
    pass


class BadScale(NetworkError):
    pass


class BadReserved(NetworkError):
    pass


class BadBucketTable(NetworkError):
    pass


class BadLength(NetworkError):
    pass


class BadPadding(NetworkError):
    pass


class BadTensor(NetworkError):
    """A tensor of the wrong size, or a value 16 bits cannot hold."""


class AccumulatorOverflow(NetworkError):
    pass


class BadName(NetworkError):
    pass


class BadPosition(ValueError):
    """A position the network has no value for."""


# Inputs


def input_index(perspective: chess.Color, piece: chess.Piece, square: chess.Square, own_king: chess.Square) -> int:
    """One man's input for `perspective`, whose own king stands on `own_king`.

    Both squares are the board's own, a1 0 to h8 63."""
    if perspective == chess.BLACK:
        square ^= 56
        own_king ^= 56
    if own_king % 8 >= 4:
        square ^= 7
    side = 0 if piece.color == perspective else 1
    kind = piece.piece_type - 1
    return 384 * side + 64 * kind + square


def active_inputs(board: chess.Board, perspective: chess.Color) -> list[int]:
    """Every man's input for `perspective`, ascending."""
    for color in chess.COLORS:
        if len(board.pieces(chess.KING, color)) != 1:
            raise BadPosition(f"not one king a side: {board.fen()}")
    own_king = board.king(perspective)
    return sorted(input_index(perspective, piece, square, own_king) for square, piece in board.piece_map().items())


def output_index(men: int) -> int:
    """The output for a count of all men on the board, kings included."""
    if not 2 <= men <= MAX_MEN:
        raise BadPosition(f"{men} men on the board")
    return (men - 2) // 4


# Arithmetic


def divide(numerator: int, denominator: int) -> int:
    """Integer division toward zero, for a positive denominator."""
    quotient = abs(numerator) // denominator
    return -quotient if numerator < 0 else quotient


def clamp(value: int) -> int:
    return max(0, min(QA, value))


@dataclass(frozen=True)
class Bounds:
    """The worst cases over all outputs. `Network.bounds` says how they are had."""

    sum_min: int
    sum_max: int
    product_min: int
    product_max: int

    @property
    def bits(self) -> int:
        """32 when code that adds and multiplies in 32 bits is exact, else 64."""
        cases = (self.sum_min, self.sum_max, self.product_min, self.product_max)
        return 32 if all(case in I32 for case in cases) else 64


@dataclass(frozen=True)
class Network:
    """The weights as the file holds them, each tensor one flat run of values.

    Making one checks everything the file's contract asks of the values."""

    width: int
    scale: int
    hidden_weights: Sequence[int]
    hidden_biases: Sequence[int]
    output_weights: Sequence[int]
    output_biases: Sequence[int]

    def __post_init__(self) -> None:
        if self.width < 1:
            raise BadWidth(f"width {self.width}")
        if not 1 <= self.scale <= MAX_SCALE:
            raise BadScale(f"K is {self.scale}, not 1 to {MAX_SCALE}")
        for (name, tensor), count in zip(self.tensors(), tensor_counts(self.width), strict=True):
            if len(tensor) != count:
                raise BadTensor(f"{name}: {len(tensor)} values, not {count}")
            if min(tensor) not in I16 or max(tensor) not in I16:
                raise BadTensor(f"{name}: a value outside 16 bits")
        for neuron in range(self.width):
            largest = self.largest_accumulator(neuron)
            if largest > I16[-1]:
                raise AccumulatorOverflow(f"neuron {neuron} can reach {largest}, over {I16[-1]}")

    def tensors(self) -> tuple[tuple[str, Sequence[int]], ...]:
        """The four tensors in the file's order."""
        return (
            ("hidden weights", self.hidden_weights),
            ("hidden biases", self.hidden_biases),
            ("output weights", self.output_weights),
            ("output biases", self.output_biases),
        )

    def hidden_weight(self, index: int, neuron: int) -> int:
        return self.hidden_weights[index * self.width + neuron]

    def output_weight_row(self, output: int) -> Sequence[int]:
        """One output's 2W weights: the side to move's W, then the other side's."""
        return self.output_weights[output * 2 * self.width : (output + 1) * 2 * self.width]

    def accumulator(self, inputs: Iterable[int]) -> list[int]:
        values = list(self.hidden_biases)
        for index in inputs:
            for neuron in range(self.width):
                values[neuron] += self.hidden_weight(index, neuron)
        return values

    def output_sum(self, us: Sequence[int], them: Sequence[int], output: int) -> int:
        """`s`: the squared clamps of both accumulators, weighted."""
        weights = self.output_weight_row(output)
        total = 0
        for neuron in range(self.width):
            total += clamp(us[neuron]) ** 2 * weights[neuron]
            total += clamp(them[neuron]) ** 2 * weights[self.width + neuron]
        return total

    def value_of_sum(self, total: int, output: int) -> int:
        return divide((divide(total, QA) + self.output_biases[output]) * self.scale, QA * QB)

    def evaluate(self, board: chess.Board) -> int:
        """The position's value for the side to move."""
        us = self.accumulator(active_inputs(board, board.turn))
        them = self.accumulator(active_inputs(board, not board.turn))
        output = output_index(len(board.piece_map()))
        return self.value_of_sum(self.output_sum(us, them, output), output)

    def largest_accumulator(self, neuron: int) -> int:
        """The largest size a neuron's accumulator can be shown to stay within:

            |bias| + the sum of the 32 largest |weight| over the 768 inputs

        At most 32 men stand on a board, so no position passes it, and nor does
        any part of the sum, in any order. The file is refused when it is over
        32,767; the same limit serves both signs."""
        sizes = sorted((abs(self.hidden_weight(index, neuron)) for index in range(INPUTS)), reverse=True)
        return abs(self.hidden_biases[neuron]) + sum(sizes[:MAX_MEN])

    def bounds(self) -> Bounds:
        """The worst cases of the arithmetic, the least and the greatest over
        the eight outputs. For output o, over its 2W weights:

            P = the sum of the weights above zero
            N = the sum of the sizes of the weights below zero

            sum_max(o)     = 65,025 * P             65,025 = 255 * 255
            sum_min(o)     = -65,025 * N
            product_max(o) = ( 255 * P + bias) * K
            product_min(o) = (-255 * N + bias) * K

        A squared clamp is 0 to 65,025, so `s` and every part of it, added in
        any order, lie between sum_min and sum_max. Both ends divide by 255
        exactly, so the products are the extremes of (s / 255 + bias) * K.
        Code in 32 bits is exact when all four lie in -2^31 to 2^31 - 1."""
        rows = [self.output_weight_row(output) for output in range(OUTPUTS)]
        above = [sum(weight for weight in row if weight > 0) for row in rows]
        below = [-sum(weight for weight in row if weight < 0) for row in rows]
        return Bounds(
            sum_min=min(-QA * QA * n for n in below),
            sum_max=max(QA * QA * p for p in above),
            product_min=min((-QA * n + bias) * self.scale for n, bias in zip(below, self.output_biases, strict=True)),
            product_max=max((QA * p + bias) * self.scale for p, bias in zip(above, self.output_biases, strict=True)),
        )


# The file


def tensor_counts(width: int) -> tuple[int, int, int, int]:
    """How many values each tensor holds, in the file's order."""
    return (INPUTS * KING_BUCKETS * width, width, OUTPUTS * 2 * width, OUTPUTS)


def file_length(width: int) -> int:
    unpadded = HEADER.size + 2 * sum(tensor_counts(width))
    return -(-unpadded // ALIGNMENT) * ALIGNMENT


def to_bytes(network: Network) -> bytes:
    """The network's file."""
    data = HEADER.pack(
        MAGIC, VERSION, INPUT_SET, KING_BUCKETS, network.width, OUTPUTS, ACTIVATION, QA, QB, network.scale, bytes(32)
    )
    for _, tensor in network.tensors():
        data += struct.pack(f"<{len(tensor)}h", *tensor)
    return data.ljust(file_length(network.width), b"\0")


def from_bytes(data: bytes) -> Network:
    """The network a file holds. Every departure from the contract is refused,
    here or, for K and the weights' own limits, by `Network`."""
    if data[: len(MAGIC)] != MAGIC:
        raise BadMagic("the file does not start with RAROGNET")
    if len(data) < HEADER.size:
        raise BadLength(f"{len(data)} bytes are less than a header")
    _, version, input_set, king_buckets, width, outputs, activation, qa, qb, scale, table = HEADER.unpack_from(data)
    if version != VERSION:
        raise BadVersion(f"format version {version}, not {VERSION}")
    if input_set != INPUT_SET:
        raise BadInputSet(f"input set {input_set}, not {INPUT_SET}")
    if king_buckets != KING_BUCKETS:
        raise BadKingBuckets(f"{king_buckets} king buckets, not {KING_BUCKETS}")
    if width < 1:
        raise BadWidth(f"width {width}")
    if outputs != OUTPUTS:
        raise BadOutputs(f"{outputs} outputs, not {OUTPUTS}")
    if activation != ACTIVATION:
        raise BadActivation(f"activation {activation}, not {ACTIVATION}")
    if qa != QA:
        raise BadQA(f"QA is {qa}, not {QA}")
    if qb != QB:
        raise BadQB(f"QB is {qb}, not {QB}")
    for offset in (offset for block in RESERVED for offset in block):
        if data[offset] != 0:
            raise BadReserved(f"reserved byte {offset} is {data[offset]}, not zero")
    if table != bytes(32):
        raise BadBucketTable("the king-bucket table is not all zero")
    if len(data) != file_length(width):
        raise BadLength(f"{len(data)} bytes, not the {file_length(width)} of width {width}")

    tensors = []
    offset = HEADER.size
    for count in tensor_counts(width):
        tensors.append(struct.unpack_from(f"<{count}h", data, offset))
        offset += 2 * count
    if any(data[offset:]):
        raise BadPadding("the padding after the tensors is not all zero")
    return Network(width, scale, *tensors)


def name_of(data: bytes) -> str:
    """The name of the file that holds these bytes."""
    return hashlib.sha256(data).hexdigest()[:12] + ".net"


def check_name(path: Path) -> None:
    expected = name_of(path.read_bytes())
    if path.name != expected:
        raise BadName(f"{path.name} holds the content of {expected}")


def load(path: Path) -> Network:
    """The network of a file whose name matches its content."""
    check_name(path)
    return from_bytes(path.read_bytes())


# The networks this tool writes


class Draws:
    """SplitMix64: the same numbers from a seed in every version of Python."""

    def __init__(self, seed: int) -> None:
        self.state = seed

    def between(self, low: int, high: int) -> int:
        """A whole number from low to high, both included."""
        mask = 2**64 - 1
        self.state = (self.state + 0x9E3779B97F4A7C15) & mask
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        z ^= z >> 31
        return low + (z * (high - low + 1) >> 64)

    def many(self, count: int, low: int, high: int) -> list[int]:
        return [self.between(low, high) for _ in range(count)]


def random_network(width: int, scale: int, seed: int) -> Network:
    """Values over the range of a trained network, whose float weights are
    clipped at 1.98: hidden ones to 505 with most of them small, output ones
    to 127, output biases to half a unit. No two outputs are alike."""
    draws = Draws(seed)
    hidden = [
        draws.between(-505, 505) if draws.between(1, 16) == 1 else draws.between(-50, 50)
        for _ in range(INPUTS * width)
    ]
    return Network(
        width=width,
        scale=scale,
        hidden_weights=hidden,
        hidden_biases=draws.many(width, -100, 355),
        output_weights=draws.many(OUTPUTS * 2 * width, -127, 127),
        output_biases=draws.many(OUTPUTS, -8160, 8160),
    )


SATURATED = 8
EDGE_WIDTH_MIN = 16
# With K = 255 and these, a sum of 65,025 * 33,025 and a product of
# (255 * 33,025 + 129) * 255 both fit 32 bits, and one more in either does not.
EDGE_32_SCALE = 255
EDGE_32_WEIGHT = 33_025
EDGE_32_BIAS = 129


def shares(draws: Draws, total: int, count: int) -> list[int]:
    """`count` unequal numbers above zero whose sum is `total`."""
    even = total // count
    parts = [even + draws.between(-even // 4, even // 4) for _ in range(count - 1)]
    return [*parts, total - sum(parts)]


def edge_network(width: int, seed: int, bits: int) -> Network:
    """A valid network at the edges of the arithmetic of `bits` bits.

    The first eight neurons saturate on a full board: the even ones are far
    above 255 there and the odd ones far below 0. Neurons 0 and 1 reach the
    accumulator's own limits, 32,767 and -32,767, with 32 men. The other
    neurons cross both ends of the clamp from position to position.

    Outputs 7 and 6 read the saturated neurons alone, so with 26 men or more
    their sums are the largest and the smallest their weights allow. For 32
    bits those are the last that fit. For 64 bits every weight there is the
    largest of its sign, and K is 4,096."""
    if width < EDGE_WIDTH_MIN:
        raise BadWidth(f"an edge network needs a width of {EDGE_WIDTH_MIN} or more, not {width}")
    draws = Draws(seed)

    hidden = []
    for _ in range(INPUTS):
        hidden += [1023, -1023]
        for neuron in range(2, SATURATED):
            size = draws.between(20, 1000)
            hidden.append(size if neuron % 2 == 0 else -size)
        hidden += draws.many(width - SATURATED, -60, 60)
    biases = [31, -31, *draws.many(SATURATED - 2, -200, 200), *draws.many(width - SATURATED, -100, 355)]

    # In each half of an output's weights: which neurons are above 255, below 0.
    high = [half * width + neuron for half in range(2) for neuron in range(0, SATURATED, 2)]
    low = [half * width + neuron for half in range(2) for neuron in range(1, SATURATED, 2)]
    ordinary = 1000 if bits == 32 else 32_767
    output_weights = draws.many((OUTPUTS - 2) * 2 * width, -ordinary, ordinary)
    for above, below in ((low, high), (high, low)):
        if bits == 32:
            gains, losses = (shares(draws, EDGE_32_WEIGHT, len(high)) for _ in range(2))
        else:
            gains, losses = [32_767] * len(high), [32_768] * len(high)
        row = [0] * (2 * width)
        for place, size in zip(above, gains, strict=True):
            row[place] = size
        for place, size in zip(below, losses, strict=True):
            row[place] = -size
        output_weights += row

    last = [-EDGE_32_BIAS, EDGE_32_BIAS] if bits == 32 else [-32_768, 32_767]
    network = Network(
        width=width,
        scale=EDGE_32_SCALE if bits == 32 else MAX_SCALE,
        hidden_weights=hidden,
        hidden_biases=biases,
        output_weights=output_weights,
        output_biases=[*draws.many(OUTPUTS - 2, -32_768, 32_767), *last],
    )
    if network.bounds().bits != bits:
        raise NetworkError(f"seed {seed} gives a network of {network.bounds().bits} bits, not {bits}")
    return network


MATERIAL_WIDTH_MIN = 64
# The middle of the clamp's range, from which an accumulator can move by as
# much either way.
MIDDLE = 127
OUTPUT_WEIGHT_MAX = 127


@dataclass(frozen=True)
class Term:
    """One part of the material network's value: how often each man counts, by
    its kind and its square seen from its own side."""

    units: int  # what one count is worth
    most: int  # the greatest balance of counts that keeps its weight
    count: Callable[[chess.PieceType, chess.Square], int]

    @property
    def step(self) -> int:
        """What one count adds to an accumulator."""
        return MIDDLE // self.most

    def output_weight(self, scale: int) -> int:
        """The weight, over all the term's pairs, that makes a count worth its
        units, to the nearest whole weight and at least 1."""
        one = 8 * MIDDLE * self.step * scale
        return max(1, (2 * self.units * QA * QA * QB + one) // (2 * one))


def centre(square: chess.Square) -> int:
    """Steps from the nearest edge: 0 on the rim, 3 on the four middle squares."""
    file, rank = chess.square_file(square), chess.square_rank(square)
    return min(file, 7 - file, rank, 7 - rank)


MATERIAL_TERMS = (
    Term(200, 8, lambda kind, _: int(kind == chess.PAWN)),
    Term(780, 4, lambda kind, _: int(kind == chess.KNIGHT)),
    Term(820, 4, lambda kind, _: int(kind == chess.BISHOP)),
    Term(1280, 4, lambda kind, _: int(kind == chess.ROOK)),
    Term(2540, 4, lambda kind, _: int(kind == chess.QUEEN)),
    # The ranks a pawn has advanced, and how central a knight, bishop or queen is.
    Term(6, 40, lambda kind, square: chess.square_rank(square) - 1 if kind == chess.PAWN else 0),
    Term(8, 31, lambda kind, square: centre(square) if kind in (chess.KNIGHT, chess.BISHOP, chess.QUEEN) else 0),
)


def material_network(width: int, scale: int) -> Network:
    """A network that counts the men, so that a search with it is a sensible one.

    For each term below, D is the side to move's count less the other side's,
    q the step and R the output weight, which K sets. While every |D| is within
    its limit, the value is exactly, with `/` toward zero,

        S     = the sum over the terms of R * q * D
        value = ((1,016 * S) / 255) * K / 16,320

    and does not depend on the width. With K = 400:

        term                                      limit    q    R   a count's value
        pawns                                         8   15  137     200.7
        knights                                       4   31  258     781.0
        bishops                                       4   31  271     820.4
        rooks                                         4   31  423   1,280.5
        queens                                        4   31  839   2,539.9
        ranks advanced by pawns                      40    3   20       5.9
        steps from the edge of knights,
        bishops and queens                           31    4   20       7.8

    A king counts for nothing. No position passes the limits of the pawns; the
    others take promotions, as a balance of five queens. Past its limit a term
    stops growing: it gives 130,050 * R to s, for a knight, bishop, rook or
    queen just over four men's worth.

    HOW. A term has pairs of neurons whose accumulators are 127 + x and
    127 - x, with x = q * D for that perspective. Both are inside the clamp
    while |x| is at most 127, and the difference of their squares is 508 * x.
    The other side's accumulators hold -x, so its half of the output weights
    has the opposite signs and adds as much again. A term's R is shared out
    over pairs so that no weight is beyond 127. All eight outputs are the same,
    the output biases are zero, and so is every neuron that is left over."""
    if width < MATERIAL_WIDTH_MIN:
        raise BadWidth(f"a material network needs a width of {MATERIAL_WIDTH_MIN} or more, not {width}")
    if not 1 <= scale <= MAX_SCALE:
        raise BadScale(f"K is {scale}, not 1 to {MAX_SCALE}")

    pairs: list[tuple[Term, int]] = []
    for term in MATERIAL_TERMS:
        whole = term.output_weight(scale)
        count = -(-whole // OUTPUT_WEIGHT_MAX)
        pairs += [(term, whole // count + (place < whole % count)) for place in range(count)]
    if 2 * len(pairs) > width:
        raise BadWidth(f"K = {scale} needs a width of {2 * len(pairs)}, not {width}")

    hidden = []
    for index in range(INPUTS):
        side, kind, square = index // 384, index // 64 % 6 + 1, index % 64
        row = [0] * width
        for place, (term, _) in enumerate(pairs):
            # The other side's man is counted from its own end of the board.
            x = -term.step * term.count(kind, square ^ 56) if side else term.step * term.count(kind, square)
            row[2 * place : 2 * place + 2] = [x, -x]
        hidden += row
    us = [weight for _, whole in pairs for weight in (whole, -whole)] + [0] * (width - 2 * len(pairs))
    return Network(
        width=width,
        scale=scale,
        hidden_weights=hidden,
        hidden_biases=[MIDDLE] * (2 * len(pairs)) + [0] * (width - 2 * len(pairs)),
        output_weights=[*us, *(-weight for weight in us)] * OUTPUTS,
        output_biases=[0] * OUTPUTS,
    )


# Positions and vectors

# What a game's positions may lack: the kings on each pair of board halves with
# either side to move, few men, the ends of the outputs' ranges, and more
# queens, rooks and knights than a game starts with.
HAND_MADE = (
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    "rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2",
    "2kr3r/ppp2ppp/2n2n2/3q4/3P4/2N2N2/PPP2PPP/2KR1B1R w - - 4 12",
    "2kr3r/ppp2ppp/2n2n2/3q4/3P4/2N2N2/PPP2PPP/2KR1B1R b - - 4 12",
    "2kr3r/ppp2ppp/2n2n2/3q4/3P4/2N2N2/PPP2PPP/R2Q1RK1 w - - 4 12",
    "2kr3r/ppp2ppp/2n2n2/3q4/3P4/2N2N2/PPP2PPP/R2Q1RK1 b - - 4 12",
    "r2q1rk1/ppp2ppp/2n2n2/3p4/3P4/2N2N2/PPP2PPP/2KR1B1R w - - 4 12",
    "r2q1rk1/ppp2ppp/2n2n2/3p4/3P4/2N2N2/PPP2PPP/2KR1B1R b - - 4 12",
    "r2q1rk1/ppp2ppp/2n2n2/3p4/3P4/2N2N2/PPP2PPP/R2Q1RK1 w - - 4 12",
    "r2q1rk1/ppp2ppp/2n2n2/3p4/3P4/2N2N2/PPP2PPP/R2Q1RK1 b - - 4 12",
    "8/8/3k4/8/8/3K4/8/8 w - - 0 1",
    "8/8/3k4/8/8/4K3/8/8 b - - 0 1",
    "8/8/4k3/8/8/3K4/8/8 w - - 0 1",
    "8/8/4k3/8/8/4K3/8/8 b - - 0 1",
    "8/8/8/8/8/4k3/4p3/4K3 w - - 0 1",
    "k7/8/8/8/8/8/6pp/7K w - - 0 1",
    "4k3/pp6/8/8/8/8/P7/4K3 b - - 0 1",
    "4k3/pp6/8/8/8/8/PP6/4K3 w - - 0 1",
    "4k3/ppp5/8/8/8/8/PPPP4/4K3 b - - 0 1",
    "4k3/pppp4/8/8/8/8/PPPP4/4K3 w - - 0 1",
    "1k6/8/8/2QQ4/8/8/5qq1/3K4 w - - 0 1",
    "1k6/8/8/2QQQ3/8/8/8/3K4 b - - 0 1",
    "6k1/5ppp/8/1N1N1N2/8/8/PP3PPP/2R1R1RK w - - 0 40",
    "r1b1kb1r/1pp2ppp/2n2n2/8/8/2N2N2/1PP2PPP/qQB1KB1R b - - 0 15",
)
COHORT_STEP = 4


def positions_of(text: str) -> list[str]:
    """The first four fields of each FEN or EPD, one a line. The clocks and an
    EPD's operations play no part in a value."""
    return [" ".join(line.split()[:4]) for line in text.splitlines() if line.strip()]


def read_positions(source: str) -> list[str]:
    """The positions of a file, or of standard input for `-`."""
    return positions_of(sys.stdin.read() if source == "-" else Path(source).read_text(encoding="utf-8"))


def vector_positions() -> list[str]:
    """Whole FENs: the hand-made ones, then every fourth of the game cohort."""
    games = positions_of(COHORT.read_text(encoding="utf-8"))
    return [*HAND_MADE, *(f"{position} 0 1" for position in games[::COHORT_STEP])]


def joined(inputs: Iterable[int]) -> str:
    return ",".join(str(index) for index in inputs)


def indices_line(fen: str) -> str:
    board = chess.Board(fen)
    return f"{fen}\t{joined(active_inputs(board, board.turn))}\t{joined(active_inputs(board, not board.turn))}"


def vectors_text(networks: Sequence[tuple[str, Network]], fens: Sequence[str]) -> str:
    """The vectors of named networks, in the format the module describes."""
    lines = ["# Network vectors, written by tools/netref.py, which describes the format."]
    lines.append("#network\tname\twidth\tK\tsum_min\tsum_max\tproduct_min\tproduct_max\tbits")
    for name, network in networks:
        b = network.bounds()
        fields = (name, network.width, network.scale, b.sum_min, b.sum_max, b.product_min, b.product_max, b.bits)
        lines.append("#network\t" + "\t".join(str(field) for field in fields))
    lines.append("\t".join(["fen", "output", "us", "them", *(name for name, _ in networks)]))
    for fen in fens:
        board = chess.Board(fen)
        if not board.is_valid():
            raise BadPosition(f"not a legal position: {fen}")
        us, them = active_inputs(board, board.turn), active_inputs(board, not board.turn)
        values = (str(network.evaluate(board)) for _, network in networks)
        lines.append("\t".join([fen, str(output_index(len(us))), joined(us), joined(them), *values]))
    return "\n".join(lines) + "\n"


# Commands


def write_net(args: argparse.Namespace) -> None:
    if args.kind == "random":
        network = random_network(args.width, args.scale, args.seed)
    elif args.kind == "material":
        network = material_network(args.width, args.scale)
    else:
        network = edge_network(args.width, args.seed, bits=int(args.kind.removeprefix("edge")))
    data = to_bytes(network)
    path = args.out_dir / name_of(data)
    path.write_bytes(data)
    print(path.as_posix())


def print_values(args: argparse.Namespace) -> None:
    network = load(args.net)
    for fen in read_positions(args.positions):
        print(f"{fen}\t{network.evaluate(chess.Board(fen))}")


def print_indices(args: argparse.Namespace) -> None:
    for fen in read_positions(args.positions):
        print(indices_line(fen))


def write_vectors(args: argparse.Namespace) -> None:
    networks = [(path.name, load(path)) for path in args.nets]
    fens = vector_positions()
    args.out.write_text(vectors_text(networks, fens), encoding="utf-8", newline="\n")
    print(f"{len(fens)} positions, {len(networks)} networks: {args.out.as_posix()}")


def print_checks(args: argparse.Namespace) -> None:
    for path in args.nets:
        network = load(path)
        bounds = network.bounds()
        largest = max(network.largest_accumulator(neuron) for neuron in range(network.width))
        print(f"{path.name}: width {network.width}, K {network.scale}, {path.stat().st_size} bytes")
        print(f"  accumulator  within {largest} of {I16[-1]}")
        print(f"  sum          {bounds.sum_min} to {bounds.sum_max}")
        print(f"  product      {bounds.product_min} to {bounds.product_max}")
        print(f"  arithmetic   {bounds.bits} bits")


def main() -> int:
    parser = argparse.ArgumentParser(description="The integer reference of Rarog's network.")
    commands = parser.add_subparsers(required=True)

    command = commands.add_parser("write-net", help="write a network, named by its content")
    command.add_argument("--kind", choices=("random", "edge32", "edge64", "material"), required=True)
    command.add_argument("--width", type=int, default=32)
    command.add_argument("--scale", type=int, help="K (400); an edge network sets its own")
    command.add_argument("--seed", type=int, help="for every kind but material, which has none")
    command.add_argument("--out-dir", type=Path, required=True)
    command.set_defaults(run=write_net)

    command = commands.add_parser("eval", help="<fen> TAB <value>, for each position of a file or of standard input")
    command.add_argument("net", type=Path)
    command.add_argument("positions", nargs="?", default="-")
    command.set_defaults(run=print_values)

    command = commands.add_parser("indices", help="<fen> TAB <inputs of the side to move> TAB <the other side's>")
    command.add_argument("positions", nargs="?", default="-")
    command.set_defaults(run=print_indices)

    command = commands.add_parser("vectors", help="write the conformance vectors of one or more networks")
    command.add_argument("nets", type=Path, nargs="+")
    command.add_argument("--out", type=Path, required=True)
    command.set_defaults(run=write_vectors)

    command = commands.add_parser("check", help="a file's header, name and bounds")
    command.add_argument("nets", type=Path, nargs="+")
    command.set_defaults(run=print_checks)

    args = parser.parse_args()
    if args.run is write_net:
        if (args.seed is None) != (args.kind == "material"):
            parser.error("a material network has no seed, and every other kind needs one")
        if args.kind in ("random", "material"):
            args.scale = 400 if args.scale is None else args.scale
        elif args.scale is not None:
            parser.error("an edge network sets its own K")
    # The same bytes on Windows and Linux, so that outputs can be compared.
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    try:
        args.run(args)
    except (ValueError, OSError) as error:
        print(f"netref: {type(error).__name__}: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
