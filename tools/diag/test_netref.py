"""The network reference against cases worked by hand, the refusals of its file,
and the tracked networks and vectors against the reference (tools/netref.py).

    python tools/diag/test_netref.py
"""

from __future__ import annotations

import pathlib
import struct
import sys
import tempfile
import unittest

import chess

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
import netref as nr  # noqa: E402

FIXTURES = ROOT / "tests" / "fixtures" / "network"
VECTORS = FIXTURES / "vectors.tsv"
RANDOM, EDGE_32, EDGE_64 = "3e91457d6d2f.net", "caa8ac6e5ef7.net", "c387ed66c3d3.net"

# White: king e1, pawn a2. Black: king a8. White's king is on the mirrored
# half and Black's is not.
HAND_FEN = "k7/8/8/8/8/8/P7/4K3 w - - 0 1"
# Pawn a2 to h2 (15), king e1 to d1 (320 + 3), king a8 to h8 (384 + 320 + 63).
HAND_WHITE = [15, 323, 767]
# King a8 seen as a1 (320), pawn a2 as a7 (384 + 48), king e1 as e8 (384 + 320 + 60).
HAND_BLACK = [320, 432, 764]


def network(width=1, scale=400, hidden=None, hidden_biases=None, output=None, output_biases=None) -> nr.Network:
    """A network of zeros but for the values given: hidden weights by (input,
    neuron), output weights by (output, place)."""
    hidden_weights = [0] * (768 * width)
    for (index, neuron), weight in (hidden or {}).items():
        hidden_weights[index * width + neuron] = weight
    output_weights = [0] * (16 * width)
    for (row, place), weight in (output or {}).items():
        output_weights[row * 2 * width + place] = weight
    return nr.Network(width, scale, hidden_weights, hidden_biases or [0] * width, output_weights, output_biases or [0] * 8)


def distinct_network() -> nr.Network:
    """Width 2, no two neighbouring values alike in any tensor."""
    return nr.Network(2, 300, [i % 997 - 498 for i in range(1536)], [7, -9], [i * 5 - 80 for i in range(32)],
                      [i * 1000 - 3500 for i in range(8)])


class Inputs(unittest.TestCase):
    def test_both_perspectives_of_a_position_worked_by_hand(self):
        board = chess.Board(HAND_FEN)
        self.assertEqual(nr.active_inputs(board, chess.WHITE), HAND_WHITE)
        self.assertEqual(nr.active_inputs(board, chess.BLACK), HAND_BLACK)

    def test_the_mirror_turns_on_between_files_d_and_e(self):
        rook = chess.Piece(chess.ROOK, chess.WHITE)
        index = lambda king: nr.input_index(chess.WHITE, rook, chess.A1, king)
        self.assertEqual([index(king) for king in (chess.A1, chess.D1, chess.D8)], [192] * 3)
        self.assertEqual([index(king) for king in (chess.E1, chess.H1, chess.E8)], [199] * 3)

    def test_the_kinds_are_in_order_for_either_side(self):
        for color, first in ((chess.BLACK, 0), (chess.WHITE, 384)):
            got = [nr.input_index(chess.BLACK, chess.Piece(kind, color), chess.A8, chess.A8) for kind in chess.PIECE_TYPES]
            self.assertEqual(got, [first + 64 * kind for kind in range(6)])

    def test_the_output_for_every_count_of_men(self):
        expected = [0] * 4 + [1] * 4 + [2] * 4 + [3] * 4 + [4] * 4 + [5] * 4 + [6] * 4 + [7] * 3
        self.assertEqual([nr.output_index(men) for men in range(2, 33)], expected)

    def test_positions_without_a_value_are_refused(self):
        for men in (1, 33):
            with self.assertRaises(nr.BadPosition):
                nr.output_index(men)
        with self.assertRaises(nr.BadPosition):
            nr.active_inputs(chess.Board("8/8/8/8/8/8/P7/4K3 w - - 0 1"), chess.WHITE)

    def test_the_line_of_indices(self):
        # The side to move comes first; clocks, remarks and empty lines go.
        text = 'k7/8/8/8/8/8/P7/4K3  b - - id "game 1 ply 9";\n\nk7/8/8/8/8/8/P7/4K3 w - - 3 9\n'
        lines = [nr.indices_line(position) for position in nr.positions_of(text)]
        self.assertEqual(lines, ["k7/8/8/8/8/8/P7/4K3 b - -\t320,432,764\t15,323,767",
                                 "k7/8/8/8/8/8/P7/4K3 w - -\t15,323,767\t320,432,764"])


class Arithmetic(unittest.TestCase):
    def test_a_network_worked_by_hand_with_either_side_to_move(self):
        # White's accumulator: 5 + 100 + 20 - 10 = 115.
        # Black's: 5 - 50 + 300 + 40 = 295, held to 255.
        hidden = {(15, 0): 100, (323, 0): 20, (767, 0): -10, (320, 0): -50, (432, 0): 300, (764, 0): 40}
        output = {(0, 0): 3, (0, 1): -7, (1, 0): 1000, (1, 1): 1000}
        net = network(hidden=hidden, hidden_biases=[5], output=output, output_biases=[100, 0, 0, 0, 0, 0, 0, 0])
        board = chess.Board(HAND_FEN)
        self.assertEqual(net.accumulator(nr.active_inputs(board, chess.WHITE)), [115])
        self.assertEqual(net.accumulator(nr.active_inputs(board, chess.BLACK)), [295])
        # 115^2 * 3 - 255^2 * 7 = -415,500; / 255 = -1,629; + 100 = -1,529;
        # * 400 = -611,600; / 16,320 = -37.
        self.assertEqual(net.output_sum([115], [295], 0), -415_500)
        self.assertEqual(net.evaluate(board), -37)
        # 255^2 * 3 - 115^2 * 7 = 102,500; / 255 = 401; + 100 = 501;
        # * 400 = 200,400; / 16,320 = 12.
        board.turn = chess.BLACK
        self.assertEqual(net.evaluate(board), 12)

    def test_an_accumulator_below_zero_counts_as_zero(self):
        self.assertEqual(network(output={(0, 0): 10}).output_sum([-200], [0], 0), 0)

    def test_both_divisions_go_toward_zero(self):
        self.assertEqual([nr.divide(n, 5) for n in (-11, -10, -4, 0, 4, 11)], [-2, -2, 0, 0, 0, 2])
        # -1 / 255 is 0, so the value is -3 * 4,096 / 16,320 = 0; a first
        # division that floors gives -4 * 4,096 / 16,320 = -1.
        self.assertEqual(network(scale=4096, output_biases=[-3] * 8).value_of_sum(-1, 0), 0)
        # The first division is exact here, and the second is -2,000 / 16,320.
        self.assertEqual(network(scale=400).value_of_sum(-5 * 255, 0), 0)


class Limits(unittest.TestCase):
    def test_an_accumulator_that_can_pass_16_bits_is_refused(self):
        # 32 weights of 1,000 count; the 33rd and the small ones do not.
        for sign in (1, -1):
            hidden = {(index, 1): sign * 1000 for index in range(100, 133)} | {(index, 1): 3 for index in range(50)}
            network(width=2, hidden=hidden, hidden_biases=[0, sign * 767])
            with self.assertRaises(nr.AccumulatorOverflow):
                network(width=2, hidden=hidden, hidden_biases=[0, sign * 768])

    def test_the_worst_cases_by_hand(self):
        output = {(2, 0): 5, (2, 3): 6, (2, 1): -4, (5, 2): -9, (5, 3): -1}
        net = network(width=2, scale=10, output=output, output_biases=[0, 0, 100, 0, 0, -200, 0, 0])
        # Output 2 holds 11 above zero, output 5 holds 10 below it.
        self.assertEqual(net.bounds(), nr.Bounds(sum_min=-65_025 * 10, sum_max=65_025 * 11,
                                                 product_min=(-2550 - 200) * 10, product_max=(2805 + 100) * 10))

    def test_32_bits_end_where_the_worst_cases_do(self):
        def bits(total, bias, scale):
            """The verdict on an output whose weights, all of one sign, sum to `total`."""
            large = 30_000 if total > 0 else -30_000
            return network(scale=scale, output={(3, 0): total - large, (3, 1): large},
                           output_biases=[0, 0, 0, bias, 0, 0, 0, 0]).bounds().bits

        # The sum alone, then the product alone, each at both ends.
        for sign in (1, -1):
            self.assertEqual([bits(sign * 33_025, 0, 1), bits(sign * 33_026, 0, 1)], [32, 64])
            self.assertEqual([bits(sign * 33_025, sign * 129, 255), bits(sign * 33_025, sign * 130, 255)], [32, 64])


class File(unittest.TestCase):
    def refuse(self, error, change=None, data=None):
        changed = bytearray(nr.to_bytes(distinct_network()) if data is None else data)
        for offset, value in (change or {}).items():
            changed[offset] = value
        with self.assertRaises(nr.NetworkError, msg=f"{change}") as caught:
            nr.from_bytes(bytes(changed))
        self.assertIs(type(caught.exception), error, change)

    def test_a_network_survives_its_file(self):
        net = distinct_network()
        data = nr.to_bytes(net)
        again = nr.from_bytes(data)
        self.assertEqual((again.width, again.scale), (2, 300))
        for (name, before), (_, after) in zip(net.tensors(), again.tensors(), strict=True):
            self.assertEqual(list(before), list(after), name)
        self.assertEqual(nr.to_bytes(again), data)

    def test_the_layout_is_the_contracts(self):
        data = nr.to_bytes(distinct_network())
        self.assertEqual(data[:8], b"RAROGNET")
        self.assertEqual(struct.unpack("<9I", data[8:44]), (1, 1, 1, 2, 8, 1, 255, 64, 300))
        self.assertEqual(data[44:128], bytes(84))
        at = lambda place: struct.unpack_from("<h", data, 128 + 2 * place)[0]
        # Input 1's second neuron; the biases; output 3's third weight; output 7's bias.
        self.assertEqual([at(3), at(1536), at(1537)], [3 - 498, 7, -9])
        self.assertEqual([at(1538 + 3 * 4 + 2), at(1570 + 7)], [14 * 5 - 80, 3500])
        # 128 + 2 * (1,536 + 2 + 32 + 8) = 3,284 bytes, padded to 52 times 64.
        self.assertEqual(len(data), 3328)
        self.assertEqual(data[3284:], bytes(44))

    def test_no_padding_is_added_to_a_whole_length(self):
        # 128 + 2 * (785 * 24 + 8) = 37,824 = 591 * 64.
        self.assertEqual((nr.file_length(24), nr.file_length(25)), (37_824, 39_424))

    def test_every_field_of_the_header_is_refused_by_name(self):
        for error, change in (
            (nr.BadMagic, {0: ord("r")}),
            (nr.BadMagic, {7: 0}),
            (nr.BadVersion, {8: 2}),
            (nr.BadInputSet, {12: 2}),
            (nr.BadKingBuckets, {16: 4}),
            (nr.BadWidth, {20: 0}),
            (nr.BadOutputs, {24: 1}),
            (nr.BadActivation, {28: 2}),
            (nr.BadQA, {32: 254}),
            (nr.BadQB, {36: 65}),
            (nr.BadScale, {40: 0, 41: 0}),
            (nr.BadScale, {40: 1, 41: 16}),
            (nr.BadLength, {20: 3}),
        ):
            self.refuse(error, change)
        self.assertEqual(nr.from_bytes(nr.to_bytes(network(scale=4096))).scale, 4096)

    def test_every_byte_that_must_be_zero(self):
        for error, offsets in ((nr.BadReserved, (*range(44, 48), *range(80, 128))),
                               (nr.BadBucketTable, range(48, 80)),
                               (nr.BadPadding, range(3284, 3328))):
            for offset in offsets:
                self.refuse(error, {offset: 1})

    def test_the_length_must_be_the_headers(self):
        data = nr.to_bytes(distinct_network())
        self.refuse(nr.BadMagic, data=b"")
        for wrong in (data[:127], data[:128], data[:3284], data[:-1], data + b"\0", data + bytes(64)):
            self.refuse(nr.BadLength, data=wrong)

    def test_an_overflowing_file_is_refused(self):
        # Neuron 0's bias, at 128 + 2 * 1,536, goes from 0x0007 to 0x7f07.
        self.refuse(nr.AccumulatorOverflow, {3201: 0x7F})

    def test_values_the_file_cannot_hold_are_refused(self):
        for biases in ([32_768] + [0] * 7, [0] * 7):
            with self.assertRaises(nr.BadTensor):
                network(output_biases=biases)

    def test_a_name_is_held_against_its_content(self):
        with tempfile.TemporaryDirectory() as folder:
            data = nr.to_bytes(distinct_network())
            path = pathlib.Path(folder, nr.name_of(data))
            self.assertRegex(path.name, r"^[0-9a-f]{12}\.net$")
            path.write_bytes(data)
            self.assertEqual(nr.load(path).width, 2)
            path.write_bytes(nr.to_bytes(network()))
            with self.assertRaises(nr.BadName):
                nr.load(path)


class Material(unittest.TestCase):
    """The network that counts the men, at K = 400 but where it says."""

    @classmethod
    def setUpClass(cls):
        cls.net = nr.material_network(64, 400)

    @staticmethod
    def stated(board: chess.Board) -> int:
        """The value the network's description states, from the board alone."""
        def balance(count):
            total = 0
            for square, piece in board.piece_map().items():
                file, rank = square % 8, square // 8
                if piece.color == chess.BLACK:
                    rank = 7 - rank
                total += count(piece.piece_type, file, rank) * (1 if piece.color == board.turn else -1)
            return total

        total = 0
        for kind, limit, weight in ((chess.PAWN, 8, 15 * 137), (chess.KNIGHT, 4, 31 * 258), (chess.BISHOP, 4, 31 * 271),
                                    (chess.ROOK, 4, 31 * 423), (chess.QUEEN, 4, 31 * 839)):
            men = balance(lambda k, file, rank: k == kind)
            assert abs(men) <= limit, board.fen()
            total += weight * men
        total += 3 * 20 * balance(lambda k, file, rank: rank - 1 if k == chess.PAWN else 0)
        total += 4 * 20 * balance(lambda k, file, rank: min(file, 7 - file, rank, 7 - rank)
                                  if k in (chess.KNIGHT, chess.BISHOP, chess.QUEEN) else 0)
        value = abs(1016 * total) // 255 * 400 // 16_320
        return -value if total < 0 else value

    def test_the_value_is_the_stated_function_of_the_men(self):
        for fen in nr.vector_positions():
            board = chess.Board(fen)
            value = self.net.evaluate(board)
            self.assertEqual(value, self.stated(board), fen)
            self.assertEqual(self.net.evaluate(board.mirror()), value, fen)
            board.turn = not board.turn
            self.assertEqual(self.net.evaluate(board), -value, fen)

    def test_level_men_are_worth_nothing_and_a_pawn_200_at_every_output(self):
        board = chess.Board()
        self.assertEqual(self.net.evaluate(board), 0)
        board.remove_piece_at(chess.A7)
        outputs = set()
        for square in (*range(chess.B2, chess.H2 + 1), *range(chess.A1, chess.D1 + 1), *range(chess.F1, chess.H1 + 1)):
            outputs.add(nr.output_index(len(board.piece_map())))
            self.assertLessEqual(abs(self.net.evaluate(board) - 200), 3, board.fen())
            board.remove_piece_at(square)
            board.remove_piece_at(square ^ 56)
        outputs.add(nr.output_index(len(board.piece_map())))
        self.assertLessEqual(abs(self.net.evaluate(board) - 200), 3, board.fen())
        self.assertEqual(outputs, set(range(8)))

    def test_a_term_stops_growing_past_its_limit(self):
        # Five queens on the rim, x = 155: 2 * 65,025 * 839 / 255 * 400 / 16,320.
        for queens in ("QQQQQ1K1", "QQQQQQK1"):
            self.assertEqual(self.net.evaluate(chess.Board(f"k7/8/8/8/8/8/8/{queens} w - - 0 1")), 10_487)

    def test_the_width_and_k_change_the_weights_and_not_the_men(self):
        wide = nr.from_bytes(nr.to_bytes(nr.material_network(1024, 400)))
        self.assertEqual(wide.bounds().bits, 32)
        for fen in nr.vector_positions()[::25]:
            self.assertEqual(wide.evaluate(chess.Board(fen)), self.net.evaluate(chess.Board(fen)))
        # At K = 101 a term's weight is just past what its pairs hold at 127 each.
        narrow = nr.material_network(512, 101)
        for net in (self.net, wide, narrow):
            self.assertLessEqual(max(abs(weight) for weight in net.output_weights), 127)
        pawn_up = chess.Board("4k3/8/8/8/8/8/P7/4K3 w - - 0 1")
        self.assertLessEqual(abs(narrow.evaluate(pawn_up) - 200), 3)
        with self.assertRaises(nr.BadWidth):
            nr.material_network(64, 100)


class Tracked(unittest.TestCase):
    """The tracked networks and vectors, which the engine's tests read."""

    @classmethod
    def setUpClass(cls):
        cls.text = VECTORS.read_bytes().decode("utf-8")
        lines = cls.text.splitlines()
        cls.names = [line.split("\t")[1] for line in lines if line.startswith("#network\t")][1:]
        cls.titles, *cls.rows = (line.split("\t") for line in lines if not line.startswith("#"))
        cls.networks = {name: nr.load(FIXTURES / name) for name in cls.names}

    def test_every_tracked_network_has_its_vectors(self):
        self.assertEqual(sorted(self.names), sorted(path.name for path in FIXTURES.glob("*.net")))

    def test_the_vectors_reproduce_from_the_networks(self):
        self.assertEqual(self.titles, ["fen", "output", "us", "them", *self.names])
        again = nr.vectors_text(list(self.networks.items()), nr.vector_positions())
        for old, new in zip(self.text.split("\n"), again.split("\n"), strict=True):
            self.assertEqual(old, new)

    def test_the_networks_reproduce_from_their_seeds(self):
        for name, again in ((RANDOM, nr.random_network(32, 400, 1)), (EDGE_32, nr.edge_network(32, 2, 32)),
                            (EDGE_64, nr.edge_network(32, 3, 64))):
            self.assertIn(name, self.names)
            self.assertEqual((FIXTURES / name).read_bytes(), nr.to_bytes(again))

    def test_the_positions_cover_what_the_vectors_are_for(self):
        boards = [chess.Board(row[0]) for row in self.rows]
        self.assertEqual({len(board.piece_map()) for board in boards}, set(range(2, 33)))
        halves = {(b.turn, b.king(chess.WHITE) % 8 > 3, b.king(chess.BLACK) % 8 > 3) for b in boards}
        self.assertEqual(len(halves), 8)
        for kind, most in ((chess.KNIGHT, 2), (chess.ROOK, 2), (chess.QUEEN, 1)):
            self.assertTrue(any(len(b.pieces(kind, color)) > most for b in boards for color in chess.COLORS))
        for net in (self.networks[name] for name in (RANDOM, EDGE_32, EDGE_64)):
            values = [value for row in self.rows for value in net.accumulator(map(int, row[2].split(",")))]
            self.assertGreater(sum(value < 0 for value in values), 1000)
            self.assertGreater(sum(value > 255 for value in values), 1000)

    def test_the_edge_networks_reach_their_edges(self):
        for name, bits in ((EDGE_32, 32), (EDGE_64, 64)):
            net = self.networks[name]
            bounds = net.bounds()
            self.assertEqual(bounds.bits, bits)
            sums: dict[int, set[int]] = {}
            ends = set()
            for _, output, *inputs in (row[:4] for row in self.rows):
                us, them = (net.accumulator(map(int, side.split(","))) for side in inputs)
                sums.setdefault(int(output), set()).add(net.output_sum(us, them, int(output)))
                ends |= {min(us), max(us)}
            # From 26 men up, every sum is the least or the greatest of its output's weights.
            least = 65_025 * sum(weight for weight in net.output_weight_row(6) if weight < 0)
            greatest = 65_025 * sum(weight for weight in net.output_weight_row(7) if weight > 0)
            self.assertEqual((sums[6], sums[7]), ({least}, {greatest}))
            if bits == 32:
                self.assertEqual((least, greatest), (bounds.sum_min, bounds.sum_max))
            self.assertLessEqual({-32_767, 32_767}, ends)


if __name__ == "__main__":
    unittest.main()
