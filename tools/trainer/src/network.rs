//! The network's shape, its trainer in Bullet, and the file it is saved as.

use bullet::{
    game::{inputs::ChessBucketsMirrored, outputs::MaterialCount},
    nn::optimiser::{AdamW, AdamWOptimiser},
    trainer::save::SavedFormat,
    value::{ValueTrainer, ValueTrainerBuilder},
};
use bullet_compiler::tensor::TValue;

pub const INPUTS: usize = 768;
pub const OUTPUTS: usize = 8;
/// Scale of the hidden layer's weights and biases.
pub const QA: i16 = 255;
/// Scale of the output weights; the output biases have `QA * QB`.
pub const QB: i16 = 64;
/// The optimiser clips every weight to this size, which keeps a full board's
/// sum and each quantised value inside `i16`.
const WEIGHT_LIMIT: f32 = 1.98;

const HEADER_BYTES: usize = 128;
const FILE_ALIGNMENT: usize = 64;

/// What the build chooses about a network; the rest of the shape is fixed.
#[derive(Clone, Copy, Debug)]
pub struct Architecture {
    width: u16,
    output_scale: u16,
}

impl Architecture {
    pub fn new(width: u16, output_scale: u16) -> Result<Self, String> {
        if !(1..=8192).contains(&width) {
            return Err(format!("width {width} is outside 1 to 8192"));
        }
        if !(1..=4096).contains(&output_scale) {
            return Err(format!("output scale {output_scale} is outside 1 to 4096"));
        }
        Ok(Self {
            width,
            output_scale,
        })
    }

    pub fn width(self) -> usize {
        usize::from(self.width)
    }

    /// The file's first 128 bytes; every number is a little-endian `u32`.
    fn header(self) -> [u8; HEADER_BYTES] {
        const FORMAT_VERSION: u32 = 1;
        const MIRRORED_768: u32 = 1;
        const KING_BUCKETS: u32 = 1;
        const SQUARED_CLAMP: u32 = 1;

        let mut header = [0; HEADER_BYTES];
        header[..8].copy_from_slice(b"RAROGNET");
        let fields = [
            FORMAT_VERSION,
            MIRRORED_768,
            KING_BUCKETS,
            u32::from(self.width),
            OUTPUTS as u32,
            SQUARED_CLAMP,
            QA as u32,
            QB as u32,
            u32::from(self.output_scale),
        ];
        for (bytes, field) in header[8..].as_chunks_mut::<4>().0.iter_mut().zip(fields) {
            *bytes = field.to_le_bytes();
        }
        // Bytes 48 to 79 are the king-bucket table: one bucket, so all zero.
        header
    }

    /// The four tensors, quantised, in the file's order.
    fn tensors() -> [SavedFormat; 4] {
        [
            // Bullet keeps a matrix by columns, and a column is one input.
            SavedFormat::id("l0w").round().quantise::<i16>(QA),
            SavedFormat::id("l0b").round().quantise::<i16>(QA),
            // Transposed, so that each output's weights are contiguous: the
            // side to move's width, then the other side's.
            SavedFormat::id("l1w")
                .round()
                .quantise::<i16>(QB)
                .transpose(),
            SavedFormat::id("l1b").round().quantise::<i16>(QA * QB),
        ]
    }

    fn tensor_bytes(self) -> usize {
        2 * (self.width() * (INPUTS + 1 + 2 * OUTPUTS) + OUTPUTS)
    }
}

type Trainer = ValueTrainer<AdamWOptimiser, ChessBucketsMirrored, MaterialCount<OUTPUTS>>;

/// A network held by Bullet: float weights, with the trainer around them.
pub struct Network {
    architecture: Architecture,
    trainer: Trainer,
}

impl Network {
    /// A network with Bullet's starting weights for `seed`.
    pub fn untrained(architecture: Architecture, seed: u64) -> Self {
        let width = architecture.width();
        let trainer = ValueTrainerBuilder::default()
            .dual_perspective()
            .optimiser(AdamW)
            .inputs(ChessBucketsMirrored::default())
            .output_buckets(MaterialCount::<OUTPUTS>)
            // Bullet's own saver pads a file with text. It is given nothing to
            // save, so `engine_file` is the only writer of a network.
            .save_format(&[])
            .seed(seed)
            .loss_fn(|output, target| output.sigmoid().squared_error(target))
            .build(|builder, side_to_move, other_side, output| {
                let hidden = builder.new_affine("l0", INPUTS, width);
                let outputs = builder.new_affine("l1", 2 * width, OUTPUTS);
                let us = hidden.forward(side_to_move).screlu();
                let them = hidden.forward(other_side).screlu();
                outputs.forward(us.concat(them)).select(output)
            });
        Self {
            architecture,
            trainer,
        }
    }

    /// Adds seeded noise to every weight and bias. Bullet starts all biases at
    /// zero, and equal parts would hide a wrong output or a swapped side.
    pub fn perturb(&mut self, seed: u64) -> Result<(), String> {
        const NOISE: [(&str, f32); 4] = [("l0w", 0.25), ("l0b", 0.5), ("l1w", 0.5), ("l1b", 1.0)];

        let optimiser = &self.trainer.optimiser;
        let mut weights = optimiser
            .cpu_weights()
            .map_err(|e| format!("{e:?}"))?
            .clone();
        let mut noise = Noise(seed);
        for (id, size) in NOISE {
            let mut values = weights.get(id).values.f32().to_vec();
            for value in &mut values {
                *value = (*value + size * noise.next_unit()).clamp(-WEIGHT_LIMIT, WEIGHT_LIMIT);
            }
            if !weights.set(id, TValue::F32(values)) {
                return Err(format!("{id} could not be replaced"));
            }
        }
        weights
            .write_to_device(optimiser.weights())
            .map_err(|e| format!("{e:?}"))
    }

    /// The file the engine loads: header, tensors, zeros to a multiple of 64
    /// bytes. A network has one form only, because its name is its hash.
    pub fn engine_file(&self) -> Result<Vec<u8>, String> {
        let weights = self
            .trainer
            .optimiser
            .cpu_weights()
            .map_err(|e| format!("{e:?}"))?;
        let tensors = weights
            .to_quantised_buffer(&Architecture::tensors(), false)
            .map_err(|e| e.to_string())?;
        if tensors.len() != self.architecture.tensor_bytes() {
            return Err(format!(
                "the tensors have {} bytes, not what the header says",
                tensors.len()
            ));
        }

        let mut file = self.architecture.header().to_vec();
        file.extend_from_slice(&tensors);
        file.resize(file.len().next_multiple_of(FILE_ALIGNMENT), 0);
        Ok(file)
    }

    /// The float weights by name, in the form of a checkpoint's `weights.bin`.
    pub fn float_file(&self) -> Result<Vec<u8>, String> {
        let weights = self
            .trainer
            .optimiser
            .cpu_weights()
            .map_err(|e| format!("{e:?}"))?;
        let mut file = Vec::new();
        weights.write_into(&mut file).map_err(|e| e.to_string())?;
        Ok(file)
    }

    pub fn load_floats(&mut self, path: &str) -> Result<(), String> {
        if !std::path::Path::new(path).is_file() {
            return Err(format!("{path}: no such file"));
        }
        self.trainer
            .optimiser
            .load_weights_from_file(path)
            .map_err(|e| format!("{e:?}"))
    }

    /// The value Bullet computes from the float weights, in the engine's unit.
    pub fn evaluate(&mut self, fen: &str) -> Result<f64, String> {
        if !cfg!(feature = "cuda") {
            return Err("evaluating needs a build with --features cuda".to_string());
        }
        Ok(f64::from(self.trainer.eval(fen)) * f64::from(self.architecture.output_scale))
    }
}

/// Fails unless the output biases are all non-zero and distinct, and so are
/// the output weights of every output and side.
pub fn check_parts_differ(architecture: Architecture, file: &[u8]) -> Result<(), String> {
    let width_bytes = 2 * architecture.width();
    let start = HEADER_BYTES + (INPUTS + 1) * width_bytes;
    let (weights, rest) = file[start..].split_at(2 * OUTPUTS * width_bytes);
    let biases = &rest[..2 * OUTPUTS];

    for (name, tensor, part_bytes) in [("bias", biases, 2), ("weights", weights, width_bytes)] {
        let parts: Vec<&[u8]> = tensor.chunks_exact(part_bytes).collect();
        for (i, part) in parts.iter().enumerate() {
            if part.iter().all(|&byte| byte == 0) || parts[..i].contains(part) {
                return Err(format!("output {name} part {i} is zero or repeats another"));
            }
        }
    }
    Ok(())
}

/// SplitMix64, as numbers from -1 to 1.
struct Noise(u64);

impl Noise {
    fn next_unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        // The top 24 bits are exact in an `f32`.
        (z >> 40) as f32 / 8_388_608.0 - 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each float weight says where it belongs; the file must have it there,
    /// and nothing but zeros after the last.
    #[test]
    fn every_tensor_lands_where_the_format_says() {
        const WIDTH: usize = 2;
        let network = Network::untrained(Architecture::new(2, 400).unwrap(), 1);

        let input_weight = |input: usize, neuron: usize| ((input * WIDTH + neuron) % 499) as i16;
        let output_weight = |output: usize, neuron: usize| (output * 10 + neuron) as i16;
        let floats = |values: Vec<i16>, scale: i16| {
            TValue::F32(
                values
                    .into_iter()
                    .map(|v| f32::from(v) / f32::from(scale))
                    .collect(),
            )
        };
        // Bullet's own order: by columns, the outputs of one input together.
        let l0w: Vec<i16> = (0..INPUTS)
            .flat_map(|i| (0..WIDTH).map(move |n| input_weight(i, n)))
            .collect();
        let l1w = (0..2 * WIDTH)
            .flat_map(|n| (0..OUTPUTS).map(move |o| output_weight(o, n)))
            .collect();
        let mut weights = network.trainer.optimiser.cpu_weights().unwrap().clone();
        assert!(weights.set("l0w", floats(l0w.clone(), QA)));
        assert!(weights.set("l0b", floats(vec![-3, 7], QA)));
        assert!(weights.set("l1w", floats(l1w, QB)));
        assert!(weights.set("l1b", floats((1..=8).collect(), QA * QB)));
        weights
            .write_to_device(network.trainer.optimiser.weights())
            .unwrap();

        let mut expected = l0w;
        expected.extend([-3, 7]);
        expected
            .extend((0..OUTPUTS).flat_map(|o| (0..2 * WIDTH).map(move |n| output_weight(o, n))));
        expected.extend(1..=8);
        // 128 + 3,156 bytes, so 44 bytes of padding.
        expected.extend([0; 22]);
        let file = network.engine_file().unwrap();
        let numbers: Vec<i16> = file[HEADER_BYTES..]
            .as_chunks()
            .0
            .iter()
            .map(|&bytes| i16::from_le_bytes(bytes))
            .collect();
        assert_eq!(numbers, expected);
    }

    #[test]
    fn the_header_has_every_field_at_its_offset() {
        let header = Architecture::new(0x0420, 0x0190).unwrap().header();
        let mut expected = [0; HEADER_BYTES];
        expected[..8].copy_from_slice(b"RAROGNET");
        let bytes = [
            (8, 1),
            (12, 1),
            (16, 1),
            (20, 0x20),
            (21, 4),
            (24, 8),
            (28, 1),
            (32, 255),
            (36, 64),
        ];
        for (at, value) in bytes.into_iter().chain([(40, 0x90), (41, 1)]) {
            expected[at] = value;
        }
        assert_eq!(header, expected);
    }

    #[test]
    fn only_a_perturbed_network_has_distinct_parts() {
        let architecture = Architecture::new(4, 400).unwrap();
        let mut network = Network::untrained(architecture, 1);
        assert!(check_parts_differ(architecture, &network.engine_file().unwrap()).is_err());
        network.perturb(1).unwrap();
        check_parts_differ(architecture, &network.engine_file().unwrap()).unwrap();
    }
}
