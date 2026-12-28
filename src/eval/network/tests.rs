use super::fixtures::{Fixture, VECTORS, fixtures, widened};
use super::*;
use crate::eval::Evaluator;
use crate::eval::classical::ClassicalEvaluator;

/// The width of the fixtures.
const NARROW: usize = 32;
/// The row of the hidden biases, after a row of weights for each input.
const BIASES: usize = INPUTS;
const LIMIT: i64 = VALUE_TB_WIN_IN_MAX_PLY as i64 - 1;

fn network(fixture: &Fixture) -> Network<NARROW> {
    Network::read(&fixture.file).unwrap_or_else(|err| panic!("{}: {err}", fixture.name))
}

/// One position of the vectors.
struct Vector {
    board: Board,
    output: usize,
    /// The side to move's active inputs and the other side's, ascending.
    inputs: [Vec<usize>; 2],
    /// By network.
    values: Vec<i64>,
}

fn vectors() -> Vec<Vector> {
    let numbers = |list: &str| list.split(',').map(|n| n.parse().unwrap()).collect();
    VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            Vector {
                board: Board::from_fen(columns[0]).unwrap(),
                output: columns[1].parse().unwrap(),
                inputs: [numbers(columns[2]), numbers(columns[3])],
                values: columns[4..].iter().map(|v| v.parse().unwrap()).collect(),
            }
        })
        .collect()
}

#[test]
fn inputs_outputs_and_values_are_the_vectors() {
    let networks: Vec<_> = fixtures().iter().map(network).collect();
    let vectors = vectors();
    assert!(networks.len() >= 3 && vectors.len() > 200);
    let ways: Vec<OutputSum> = networks.iter().map(|n| n.output_sum()).collect();
    assert_eq!(
        ways,
        [
            OutputSum::Blocks,
            OutputSum::Bits64,
            OutputSum::Bits64,
            OutputSum::Blocks
        ]
    );
    for vector in &vectors {
        let board = &vector.board;
        let fen = board.to_fen();
        let us = board.side_to_move();
        for (perspective, expected) in [us, !us].into_iter().zip(&vector.inputs) {
            let king = board.king_sq(perspective);
            let view = View { perspective, king };
            let mut inputs: Vec<usize> = men(board).map(|man| input_index(view, man)).collect();
            inputs.sort_unstable();
            assert_eq!(&inputs, expected, "{perspective:?} of {fen}");
        }
        assert_eq!(output_index(board), vector.output, "{fen}");
        let values: Vec<i64> = networks.iter().map(|n| n.value(board)).collect();
        assert_eq!(values, vector.values, "{fen}");
        let from_sums = |n: &Network<NARROW>| n.value_of_sums(&n.sums(board), board);
        let values: Vec<i64> = networks.iter().map(from_sums).collect();
        assert_eq!(values, vector.values, "{fen}");
    }
}

/// A network's file with every weight random: sums on both sides of the
/// clamp and inside it, and output weights from -127 to 127.
pub(super) fn dense(width: usize) -> Vec<u8> {
    let mut file = widened(&fixtures()[0].file, width);
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut up_to = |size: i64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let below = i64::try_from(state >> 1).unwrap() % (2 * size + 1);
        i16::try_from(below - size).unwrap()
    };
    let (values, _) = file[128..].as_chunks_mut::<2>();
    let rows = [(INPUTS, 60), (1, 200), (2 * OUTPUTS, 127)];
    let sizes = rows
        .iter()
        .flat_map(|&(rows, size)| std::iter::repeat_n(size, rows * width));
    for (value, size) in values.iter_mut().zip(sizes) {
        *value = up_to(size).to_le_bytes();
    }
    file
}

/// The largest network the format allows, `W` wide: every neuron at its
/// clamp and every output weight `weight`.
fn extreme<const W: usize>(weight: i16) -> Network<W> {
    let mut file = widened(&fixtures()[0].file, W);
    file[40..44].copy_from_slice(&4096_u32.to_le_bytes());
    let biases = 128 + 2 * BIASES * W;
    file[128..].fill(0);
    let (values, _) = file[biases..].as_chunks_mut::<2>();
    values[..W].fill(255_i16.to_le_bytes());
    values[W..W + 2 * OUTPUTS * W].fill(weight.to_le_bytes());
    Network::read(&file).unwrap()
}

/// Past the range a value is held to it before it is narrowed: these two
/// have their other sign, and nothing left, in their low 32 bits.
#[test]
fn a_value_is_held_to_the_range_before_it_is_narrowed() {
    let board = Board::starting_position();
    let most = extreme::<1024>(i16::MAX);
    assert_eq!(most.value(&board), (1 << 32) - (1 << 17));
    assert_eq!(i64::from(most.evaluate(&board)), LIMIT);
    let least = extreme::<1024>(i16::MIN);
    assert_eq!(least.value(&board), -(1 << 32));
    assert_eq!(i64::from(least.evaluate(&board)), -LIMIT);
}

/// The blocks at the most they can reach: every value at its clamp, every
/// weight the largest. One larger weight anywhere is summed in 64 bits.
#[test]
fn blocks_are_exact_to_their_largest_weight_and_not_used_past_it() {
    let board = Board::starting_position();
    for weight in [127, -127] {
        let network = extreme::<1024>(weight);
        assert_eq!(network.output_sum(), OutputSum::Blocks);
        let sums = network.sums(&board);
        assert_eq!(sums[0].0, [255; 1024]);
        let block = 256 * 255 * 255 * i64::from(weight);
        let weights = Layer([weight; 1024]);
        assert_eq!(sums[0].sum_in_blocks(&weights), 4 * block);
        assert_eq!(network.value_of_sums(&sums, &board), network.value(&board));
        // Past the clamp on both sides, and in a block that is not whole.
        let mut ends = Layer([i16::MAX; 300]);
        ends.0[290..].fill(i16::MIN);
        let expected = 290 * 255 * 255 * i64::from(weight);
        assert_eq!(ends.sum_in_blocks(&Layer([weight; 300])), expected);
    }
    for (row, weight) in [(0, 128), (2 * OUTPUTS - 1, -128)] {
        let mut file = fixtures()[0].file.clone();
        let neuron = (INPUTS + 1 + row) * NARROW + 31;
        file[128 + 2 * neuron..][..2].copy_from_slice(&i16::to_le_bytes(weight));
        let network = Network::<NARROW>::read(&file).unwrap();
        assert_eq!(network.output_sum(), OutputSum::Bits64, "{weight}");
    }
}

fn refusal(file: &[u8]) -> Option<NetworkError> {
    Network::<NARROW>::read(file).err()
}

#[test]
fn a_header_that_differs_anywhere_is_refused_by_name() {
    let file = &fixtures()[0].file;
    assert_eq!(refusal(file), None);
    let with_byte = |at: usize| {
        let mut file = file.clone();
        file[at] ^= 1;
        refusal(&file)
    };
    for at in 0..8 {
        assert_eq!(with_byte(at), Some(NetworkError::Magic), "byte {at}");
    }
    for at in (44..48).chain(80..128) {
        assert_eq!(with_byte(at), Some(NetworkError::ReservedByte { at }));
    }
    for at in 48..80 {
        assert_eq!(with_byte(at), Some(NetworkError::BucketTable { at }));
    }

    let with_field = |at: usize, value: u32| {
        let mut file = file.clone();
        file[at..at + 4].copy_from_slice(&value.to_le_bytes());
        refusal(&file)
    };
    type Refusal = fn(u32) -> NetworkError;
    let fields: [(usize, u32, Refusal); 8] = [
        (8, 1, NetworkError::Version),
        (12, 1, NetworkError::InputSet),
        (16, 1, NetworkError::KingBuckets),
        (20, 32, |file| NetworkError::Width { file, build: 32 }),
        (24, 8, NetworkError::Outputs),
        (28, 1, NetworkError::Activation),
        (32, 255, NetworkError::HiddenOne),
        (36, 64, NetworkError::OutputOne),
    ];
    for (at, valid, refused) in fields {
        assert_eq!(with_field(at, valid), None);
        for wrong in [0, valid - 1, valid + 1, valid + (1 << 24)] {
            assert_eq!(with_field(at, wrong), Some(refused(wrong)));
        }
    }
    for scale in [1, 4096] {
        assert_eq!(with_field(40, scale), None);
    }
    for scale in [0, 4097, 400 + (1 << 24)] {
        assert_eq!(with_field(40, scale), Some(NetworkError::Scale(scale)));
    }
}

#[test]
fn a_length_or_a_padding_that_is_not_the_width_s_is_refused() {
    let file = &fixtures()[0].file;
    let expected = file.len();
    let end = 128 + 2 * ((INPUTS + 1 + 2 * OUTPUTS) * NARROW + OUTPUTS);
    assert!(end < expected, "the fixture is padded");
    let with_length = |bytes: usize| {
        let mut file = file.clone();
        file.resize(bytes, 0);
        refusal(&file)
    };
    for bytes in [
        128,
        end,
        expected - 64,
        expected - 1,
        expected + 1,
        expected + 64,
    ] {
        let refused = NetworkError::Length { bytes, expected };
        assert_eq!(with_length(bytes), Some(refused));
    }
    for bytes in [8, 127] {
        let refused = NetworkError::ShorterThanHeader { bytes };
        assert_eq!(with_length(bytes), Some(refused));
    }
    assert_eq!(with_length(0), Some(NetworkError::Magic));
    for at in end..expected {
        let mut file = file.clone();
        file[at] = 1;
        assert_eq!(refusal(&file), Some(NetworkError::Padding { at }));
    }
}

/// A neuron's bias and its 32 largest weights together, by size, may reach
/// 32,767 and no more.
#[test]
fn a_neuron_that_could_pass_16_bits_is_refused() {
    const NEURON: usize = 5;
    let file = &fixtures()[0].file;
    let place = |row: usize| 128 + 2 * (row * NARROW + NEURON);
    let mut sizes: Vec<u16> = (0..INPUTS)
        .map(|row| i16::from_le_bytes([file[place(row)], file[place(row) + 1]]).unsigned_abs())
        .collect();
    sizes.sort_unstable();
    assert!(sizes[INPUTS - 33] > 0, "a 33rd weight that must not count");
    let weights: u16 = sizes[INPUTS - 32..].iter().sum();
    let room = i16::try_from(32_767 - weights).unwrap();
    let with = |row: usize, value: i16| {
        let mut file = file.clone();
        file[place(row)..place(row) + 2].copy_from_slice(&value.to_le_bytes());
        refusal(&file)
    };
    let refused = |largest| {
        Some(NetworkError::AccumulatorRange {
            neuron: NEURON,
            largest,
        })
    };
    for bias in [room, -room] {
        assert_eq!(with(BIASES, bias), None);
    }
    for bias in [room + 1, -room - 1] {
        assert_eq!(with(BIASES, bias), refused(32_768));
    }
    assert_eq!(with(BIASES, i16::MIN), refused(32_768 + u32::from(weights)));
}

/// The vectors give each network's extremes and whether 32 bits hold them.
#[test]
fn the_bounds_and_their_verdict_are_the_vectors() {
    let fixtures = fixtures();
    let lines: Vec<Vec<&str>> = VECTORS
        .lines()
        .filter_map(|line| line.strip_prefix("#network\t"))
        .filter(|line| !line.starts_with("name\t"))
        .map(|line| line.split('\t').collect())
        .collect();
    assert_eq!(lines.len(), fixtures.len());
    for (line, fixture) in lines.iter().zip(&fixtures) {
        assert_eq!(line[0], fixture.name);
        let network = network(fixture);
        let number = |at: usize| line[at].parse::<i64>().unwrap();
        let expected = Bounds {
            sum_min: number(3),
            sum_max: number(4),
            product_min: number(5),
            product_max: number(6),
        };
        assert_eq!(network.bounds(), expected, "{}", fixture.name);
        let bits = match network.arithmetic() {
            Arithmetic::Bits32 => "32",
            Arithmetic::Bits64 => "64",
        };
        assert_eq!(bits, line[7], "{}", fixture.name);
    }
}

/// This network's largest product is the last that 32 bits hold: one more in
/// the last output's bias needs 64.
#[test]
fn one_step_past_32_bits_changes_the_verdict() {
    let fixtures = fixtures();
    let edge = fixtures
        .iter()
        .find(|fixture| fixture.name == "caa8ac6e5ef7.net")
        .expect("the network at the edge of 32 bits");
    assert_eq!(network(edge).arithmetic(), Arithmetic::Bits32);
    let mut file = edge.file.clone();
    let bias = 128 + 2 * ((INPUTS + 1 + 2 * OUTPUTS) * NARROW + OUTPUTS - 1);
    assert_eq!(file[bias..bias + 2], 129_i16.to_le_bytes());
    file[bias..bias + 2].copy_from_slice(&130_i16.to_le_bytes());
    let network = Network::<NARROW>::read(&file).unwrap();
    assert_eq!(network.arithmetic(), Arithmetic::Bits64);
}

/// An evaluator gives its network's value along a line that trades the board
/// down to a few men, with each king on both halves, and the classical value
/// when it has none.
#[test]
fn an_evaluator_follows_a_line_with_its_network() {
    for fixture in fixtures() {
        let narrow = network(&fixture);
        let mut evaluator = Evaluator::default();
        evaluator.set_network(Some(Network::read(&widened(&fixture.file, WIDTH)).unwrap()));
        let mut classical = ClassicalEvaluator::default();
        let mut without = Evaluator::default();

        let mut board = Board::starting_position();
        evaluator.start_line(&board);
        let mut outputs = [false; OUTPUTS];
        let mut halves = [[false; 2]; 2];
        let mut state = 0x9E37_79B9_u32;
        let mut line = Vec::new();
        for _ in 0..200 {
            let expected = narrow.value(&board).clamp(-LIMIT, LIMIT);
            let fen = board.to_fen();
            assert_eq!(
                i64::from(evaluator.evaluate_line(&board)),
                expected,
                "{fen}"
            );
            assert_eq!(
                without.evaluate(&board),
                classical.evaluate(&board),
                "{fen}"
            );
            outputs[output_index(&board)] = true;
            for color in [Color::White, Color::Black] {
                halves[color as usize][board.king_sq(color).index() % 8 / 4] = true;
            }
            let moves = board.generate_legal_moves();
            let captures = moves
                .iter()
                .filter(|mv| board.piece_at(mv.to_sq()).is_some());
            let mut choices: Vec<_> = captures.copied().collect();
            if choices.is_empty() {
                choices.extend(moves.iter().copied());
            }
            if choices.is_empty() {
                break;
            }
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let mv = choices[state as usize % choices.len()];
            let made = board.make_move_with(mv, |_| ());
            evaluator.push_move(&board, made);
            line.push(mv);
        }
        assert_eq!(outputs, [true; OUTPUTS], "{} moves", line.len());
        assert_eq!(halves, [[true; 2]; 2]);

        for mv in line.into_iter().rev() {
            board.unmake_move(mv);
            evaluator.pop_move();
        }
        let expected = narrow.value(&board).clamp(-LIMIT, LIMIT);
        assert_eq!(i64::from(evaluator.evaluate_line(&board)), expected);
        evaluator.set_network(None);
        assert_eq!(evaluator.evaluate(&board), classical.evaluate(&board));
    }
}

/// A line goes on after a change of network, with nothing of the old one: not
/// the sums of its positions, nor the refreshes a king's return starts from.
#[test]
fn a_change_of_network_leaves_no_sums_behind() {
    let networks: Vec<SharedNetwork> = fixtures()[..2]
        .iter()
        .map(|fixture| Network::read(&widened(&fixture.file, WIDTH)).unwrap())
        .collect();
    let mut board = Board::from_fen("4k3/pppppppp/8/8/8/8/PPPPPPPP/3K4 w - - 0 1").unwrap();
    let mut evaluator = Evaluator::default();
    evaluator.set_network(Some(networks[0].clone()));
    evaluator.start_line(&board);
    assert_eq!(
        evaluator.evaluate_line(&board),
        networks[0].evaluate(&board)
    );
    evaluator.set_network(Some(networks[1].clone()));
    for text in ["d1e1", "e8d8", "e1d1"] {
        assert_eq!(
            evaluator.evaluate_line(&board),
            networks[1].evaluate(&board),
            "before {text}"
        );
        let mv = board.parse_move(text).unwrap();
        let made = board.make_move_with(mv, |_| ());
        evaluator.push_move(&board, made);
    }
    assert_eq!(
        evaluator.evaluate_line(&board),
        networks[1].evaluate(&board)
    );
}

/// The build holds the file its variable names, or no network without one. The
/// network made by the compiler is the one the file loads as, and in a build
/// given one of the fixtures it gives that fixture's values.
#[test]
fn the_embedded_network_is_the_file_the_build_was_given() {
    let given = option_env!("RAROG_EVALFILE")
        .filter(|path| !path.is_empty())
        .map(|path| std::fs::read(path).unwrap());
    assert!(EMBEDDED_FILE == given.as_deref(), "another file is inside");
    let network = embedded();
    assert_eq!(network.is_some(), given.is_some());
    let (Some(network), Some(file)) = (network, given) else {
        return;
    };
    assert!(!network.is_loaded());
    let loaded = Network::<WIDTH>::read(&file).unwrap();
    assert!(loaded.is_loaded());
    assert!(network.layers[..] == loaded.layers[..], "a layer differs");
    assert_eq!(network.output_biases, loaded.output_biases);
    assert_eq!(network.scale, loaded.scale);
    assert_eq!(network.output_sum(), loaded.output_sum());
    if let Some(column) = fixtures().iter().position(|fixture| fixture.file == file) {
        for vector in vectors() {
            let fen = vector.board.to_fen();
            assert_eq!(network.value(&vector.board), vector.values[column], "{fen}");
        }
    }
}
