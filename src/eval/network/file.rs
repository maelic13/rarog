//! A network's file: a header of 128 bytes, the weights as 16-bit integers,
//! then zeros to a multiple of 64 bytes, all little-endian.
//!
//! The build script checks the file it embeds with this module too, so it
//! uses the standard library alone.

use std::fmt;

/// The inputs of one perspective: six types of men on 64 squares for each
/// side.
pub const INPUTS: usize = 768;
/// The outputs, of which a position uses one, by its count of men.
pub const OUTPUTS: usize = 8;
/// What stands for 1.0 in the hidden layer.
pub const HIDDEN_ONE: u16 = 255;
/// What stands for 1.0 in an output's weights.
pub const OUTPUT_ONE: u16 = 64;

/// The rows of weights, each as long as the network is wide: one for each
/// input, the hidden biases, and for each output the side to move's and the
/// other side's.
pub const ROWS: usize = INPUTS + 1 + 2 * OUTPUTS;

const HEADER_BYTES: usize = 128;
/// Where the header has the output's scale.
const SCALE_AT: usize = 40;
const FILE_ALIGNMENT: usize = 64;
const MAX_SCALE: u32 = 4096;
/// The most men a board holds, and so the most inputs that are active.
const MAX_MEN: usize = 32;

/// Why a file is not a network this build can use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkError {
    /// It does not start with `RAROGNET`.
    Magic,
    ShorterThanHeader {
        bytes: usize,
    },
    Version(u32),
    InputSet(u32),
    KingBuckets(u32),
    Width {
        file: u32,
        build: usize,
    },
    Outputs(u32),
    Activation(u32),
    HiddenOne(u32),
    OutputOne(u32),
    Scale(u32),
    ReservedByte {
        at: usize,
    },
    BucketTable {
        at: usize,
    },
    Length {
        bytes: usize,
        expected: usize,
    },
    Padding {
        at: usize,
    },
    /// Some board could take a neuron's sum past 16 bits.
    AccumulatorRange {
        neuron: usize,
        largest: u32,
    },
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Magic => write!(f, "it does not start with RAROGNET"),
            Self::ShorterThanHeader { bytes } => {
                write!(f, "its {bytes} bytes are fewer than a header's")
            }
            Self::Version(found) => write!(f, "format version {found}, not 1"),
            Self::InputSet(found) => write!(f, "input set {found}, not 1"),
            Self::KingBuckets(found) => write!(f, "{found} king buckets, not 1"),
            Self::Width { file, build } => {
                write!(f, "its width is {file} and this build's is {build}")
            }
            Self::Outputs(found) => write!(f, "{found} outputs, not {OUTPUTS}"),
            Self::Activation(found) => write!(f, "activation {found}, not 1"),
            Self::HiddenOne(found) => write!(f, "QA is {found}, not {HIDDEN_ONE}"),
            Self::OutputOne(found) => write!(f, "QB is {found}, not {OUTPUT_ONE}"),
            Self::Scale(found) => write!(f, "K is {found}, not 1 to {MAX_SCALE}"),
            Self::ReservedByte { at } => write!(f, "reserved byte {at} is not zero"),
            Self::BucketTable { at } => write!(f, "king-bucket byte {at} is not zero"),
            Self::Length { bytes, expected } => {
                write!(
                    f,
                    "it is {bytes} bytes long, and its width takes {expected}"
                )
            }
            Self::Padding { at } => write!(f, "padding byte {at} is not zero"),
            Self::AccumulatorRange { neuron, largest } => {
                write!(
                    f,
                    "neuron {neuron} can reach {largest}, more than 16 bits hold"
                )
            }
        }
    }
}

impl std::error::Error for NetworkError {}

/// What a header says that is not the same in every file.
#[derive(Clone, Copy, Debug)]
pub struct Header {
    pub width: u32,
    /// The output's scale, `K`.
    pub scale: u32,
}

/// The fields with one valid value: where, the value, and the refusal.
type FixedField = (usize, u32, fn(u32) -> NetworkError);
const FIXED_FIELDS: [FixedField; 7] = [
    (8, 1, NetworkError::Version),
    (12, 1, NetworkError::InputSet),
    (16, 1, NetworkError::KingBuckets),
    (24, 8, NetworkError::Outputs),
    (28, 1, NetworkError::Activation),
    (32, HIDDEN_ONE as u32, NetworkError::HiddenOne),
    (36, OUTPUT_ONE as u32, NetworkError::OutputOne),
];

impl Header {
    /// The header of a file, with every field but the width checked: which
    /// width is the right one is the caller's to say.
    pub fn read(file: &[u8]) -> Result<Self, NetworkError> {
        if !file.starts_with(b"RAROGNET") {
            return Err(NetworkError::Magic);
        }
        let header: &[u8; HEADER_BYTES] = file
            .first_chunk()
            .ok_or(NetworkError::ShorterThanHeader { bytes: file.len() })?;
        let (words, _) = header.as_chunks::<4>();
        let field = |at: usize| u32::from_le_bytes(words[at / 4]);
        for (at, valid, refusal) in FIXED_FIELDS {
            if field(at) != valid {
                return Err(refusal(field(at)));
            }
        }
        let scale = scale(header);
        if !(1..=MAX_SCALE).contains(&scale) {
            return Err(NetworkError::Scale(scale));
        }
        if let Some(at) = (44..48).chain(80..128).find(|&at| header[at] != 0) {
            return Err(NetworkError::ReservedByte { at });
        }
        if let Some(at) = (48..80).find(|&at| header[at] != 0) {
            return Err(NetworkError::BucketTable { at });
        }
        Ok(Self {
            width: field(20),
            scale,
        })
    }
}

/// The output's scale, `K`, in a file at least as long as a header.
pub const fn scale(file: &[u8]) -> u32 {
    u32::from_le_bytes(file.as_chunks::<4>().0[SCALE_AT / 4])
}

/// The 16-bit values after the header, unchecked.
pub const fn values(file: &[u8]) -> &[[u8; 2]] {
    file.split_at(HEADER_BYTES).1.as_chunks::<2>().0
}

/// The weights of a network `width` wide, in the file's order: its rows, then
/// the output biases. The file's length, its padding and the range of its
/// accumulators are checked.
pub fn weights(file: &[u8], width: usize) -> Result<&[[u8; 2]], NetworkError> {
    let count = ROWS * width + OUTPUTS;
    let end = HEADER_BYTES + 2 * count;
    let expected = end.next_multiple_of(FILE_ALIGNMENT);
    if file.len() != expected {
        return Err(NetworkError::Length {
            bytes: file.len(),
            expected,
        });
    }
    if let Some(at) = (end..expected).find(|&at| file[at] != 0) {
        return Err(NetworkError::Padding { at });
    }
    let weights = &values(file)[..count];
    for neuron in 0..width {
        let largest = largest_accumulator(weights, width, neuron);
        if largest > i16::MAX.unsigned_abs().into() {
            return Err(NetworkError::AccumulatorRange { neuron, largest });
        }
    }
    Ok(weights)
}

/// The size no sum of `neuron` can pass, on any board and in any order of
/// adding: its bias and its largest weights, as many as there can be men.
fn largest_accumulator(weights: &[[u8; 2]], width: usize, neuron: usize) -> u32 {
    let size = |row: usize| i16::from_le_bytes(weights[row * width + neuron]).unsigned_abs();
    let mut sizes: [u16; INPUTS] = std::array::from_fn(size);
    sizes.select_nth_unstable(INPUTS - MAX_MEN);
    let largest = &sizes[INPUTS - MAX_MEN..];
    u32::from(size(INPUTS)) + largest.iter().copied().map(u32::from).sum::<u32>()
}
