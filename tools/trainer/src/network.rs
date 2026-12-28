//! The network's shape, its trainer in Bullet, and the file it is saved as.

use std::path::Path;

use bullet::{
    game::{inputs::ChessBucketsMirrored, outputs::MaterialCount},
    nn::optimiser::{AdamW, AdamWOptimiser},
    trainer::save::SavedFormat,
    value::{ValueTrainer, ValueTrainerBuilder},
};
use bullet_compiler::tensor::TValue;
use bullet_trainer::model::ModelWeights;
use serde::Serialize;

use crate::random::Random;

pub const INPUTS: usize = 768;
pub const OUTPUTS: usize = 8;
/// Scale of the hidden layer's weights and biases.
pub const QA: i16 = 255;
/// Scale of the output weights; the output biases have `QA * QB`.
pub const QB: i16 = 64;
/// The optimiser clips every weight to this size, which keeps a full board's
/// sum and each quantised value inside `i16`.
const WEIGHT_LIMIT: f32 = 1.98;

const FILE_ALIGNMENT: usize = 64;

/// What the build chooses about a network; the rest of the shape is fixed.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Architecture {
    width: u16,
    output_scale: u16,
}

impl Architecture {
    pub const HEADER_BYTES: usize = 128;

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

    pub fn output_scale(self) -> u16 {
        self.output_scale
    }

    /// What a network's file is made for. Its header has to be the very one
    /// this shape has, and its length the one the header implies.
    pub fn of_file(file: &[u8]) -> Result<Self, String> {
        let field = |at: usize| {
            let bytes = file.get(at..at + 4)?;
            u16::try_from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])).ok()
        };
        let (Some(width), Some(output_scale)) = (field(20), field(40)) else {
            return Err("not a network's header".to_string());
        };
        let architecture = Self::new(width, output_scale)?;
        if file[..Self::HEADER_BYTES.min(file.len())] != architecture.header() {
            return Err("not the header of a network of this shape".to_string());
        }
        if file.len() != architecture.file_bytes() {
            return Err(format!(
                "{} bytes, its header implies {}",
                file.len(),
                architecture.file_bytes()
            ));
        }
        Ok(architecture)
    }

    /// The file's first 128 bytes; every number is a little-endian `u32`.
    fn header(self) -> [u8; Self::HEADER_BYTES] {
        const FORMAT_VERSION: u32 = 1;
        const MIRRORED_768: u32 = 1;
        const KING_BUCKETS: u32 = 1;
        const SQUARED_CLAMP: u32 = 1;

        let mut header = [0; Self::HEADER_BYTES];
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

    /// The four tensors, quantised, in the file's order. An output's weights
    /// and bias are multiplied by its factor.
    fn tensors(factors: [f64; OUTPUTS]) -> [SavedFormat; 4] {
        // Bullet keeps the eight outputs of a neuron together, and the biases
        // in the outputs' order, so both run through the factors in turn.
        let by_output = move |_: &ModelWeights, mut values: Vec<f32>| {
            for (value, factor) in values.iter_mut().zip(factors.into_iter().cycle()) {
                *value = (f64::from(*value) * factor) as f32;
            }
            values
        };
        [
            // Bullet keeps a matrix by columns, and a column is one input.
            SavedFormat::id("l0w").round().quantise::<i16>(QA),
            SavedFormat::id("l0b").round().quantise::<i16>(QA),
            // Transposed, so that each output's weights are contiguous: the
            // side to move's width, then the other side's.
            SavedFormat::id("l1w")
                .transform(by_output)
                .round()
                .quantise::<i16>(QB)
                .transpose(),
            SavedFormat::id("l1b")
                .transform(by_output)
                .round()
                .quantise::<i16>(QA * QB),
        ]
    }

    fn file_bytes(self) -> usize {
        (Self::HEADER_BYTES + self.tensor_bytes()).next_multiple_of(FILE_ALIGNMENT)
    }

    pub fn tensor_bytes(self) -> usize {
        2 * (self.width() * (INPUTS + 1 + 2 * OUTPUTS) + OUTPUTS)
    }
}

pub type Trainer = ValueTrainer<AdamWOptimiser, ChessBucketsMirrored, MaterialCount<OUTPUTS>>;

/// The largest output weight the engine adds up in its fast loop. A larger one
/// is legal in the file and sends every evaluation to the slow loop.
const FAST_WEIGHT: f64 = 127.0;

/// The engine's file of a network, and what became of its output scale.
pub struct EngineFile {
    pub bytes: Vec<u8>,
    /// The `K` in the header.
    pub scale: u16,
    /// The largest output weight there would be at the network's own `K`. Over
    /// 127 the file's `K` was raised to keep the weights within it.
    pub largest_weight_at_unit: f64,
}

/// A network held by Bullet: float weights, with the trainer around them.
pub struct Network {
    /// Its scale is the one the targets were trained in.
    architecture: Architecture,
    /// What an output's 1.0 is worth in the evaluator's unit. All are the
    /// architecture's scale unless each output was trained at its own.
    output_scales: [f64; OUTPUTS],
    pub trainer: Trainer,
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
            output_scales: [f64::from(architecture.output_scale); OUTPUTS],
            trainer,
        }
    }

    /// The same network, trained on targets that were divided by each output's
    /// own scale instead of the common one.
    pub fn with_output_scales(self, output_scales: [f64; OUTPUTS]) -> Self {
        Self {
            output_scales,
            ..self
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
        let mut noise = Random::new(seed);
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
    ///
    /// The file holds one scale. A value is linear in the output's weights and
    /// bias, so an output's own scale goes into those: the engine needs to know
    /// nothing of it.
    pub fn engine_file(&self) -> Result<EngineFile, String> {
        let weights = self
            .trainer
            .optimiser
            .cpu_weights()
            .map_err(|e| format!("{e:?}"))?;
        let largest = |id: &str, output: usize| -> f64 {
            let of_output = weights
                .get(id)
                .values
                .f32()
                .iter()
                .skip(output)
                .step_by(OUTPUTS);
            of_output.fold(0.0, |most, value| most.max(f64::from(value.abs())))
        };
        let unit = f64::from(self.architecture.output_scale);
        let (mut largest_weight, mut needed) = (0.0f64, unit);
        for (output, scale) in self.output_scales.iter().enumerate() {
            let weight = largest("l1w", output) * scale * f64::from(QB);
            let bias = largest("l1b", output) * scale * f64::from(QA) * f64::from(QB);
            largest_weight = largest_weight.max(weight / unit);
            needed = needed
                .max(weight / FAST_WEIGHT)
                .max(bias / f64::from(i16::MAX));
        }
        // Saturates far above what an architecture allows.
        let architecture = Architecture::new(self.architecture.width, needed.ceil() as u16)?;

        let factors = self
            .output_scales
            .map(|scale| scale / f64::from(architecture.output_scale));
        let tensors = weights
            .to_quantised_buffer(&Architecture::tensors(factors), false)
            .map_err(|e| e.to_string())?;
        if tensors.len() != architecture.tensor_bytes() {
            return Err(format!(
                "the tensors have {} bytes, not what the header says",
                tensors.len()
            ));
        }

        let mut bytes = architecture.header().to_vec();
        bytes.extend_from_slice(&tensors);
        bytes.resize(architecture.file_bytes(), 0);
        Ok(EngineFile {
            bytes,
            scale: architecture.output_scale,
            largest_weight_at_unit: largest_weight,
        })
    }

    pub fn width(&self) -> usize {
        self.architecture.width()
    }

    pub fn output_scales(&self) -> [f64; OUTPUTS] {
        self.output_scales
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

    pub fn load_floats(&mut self, path: &Path) -> Result<(), String> {
        let name = path.to_str().filter(|_| path.is_file());
        let path = name.ok_or_else(|| format!("{}: no such file", path.display()))?;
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
    let start = Architecture::HEADER_BYTES + (INPUTS + 1) * width_bytes;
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

#[cfg(test)]
impl Network {
    /// Every weight zero but the output biases, so that a value is known.
    pub fn with_output_biases(architecture: Architecture, biases: [f32; OUTPUTS]) -> Self {
        let network = Self::untrained(architecture, 1);
        let optimiser = &network.trainer.optimiser;
        let mut weights = optimiser.cpu_weights().unwrap().clone();
        for id in ["l0w", "l0b", "l1w"] {
            let count = weights.get(id).values.size();
            assert!(weights.set(id, TValue::F32(vec![0.0; count])));
        }
        assert!(weights.set("l1b", TValue::F32(biases.to_vec())));
        weights.write_to_device(optimiser.weights()).unwrap();
        network
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        evaluate::{EngineNetwork, FloatNetwork},
        rows::Position,
    };

    const HEADER_BYTES: usize = Architecture::HEADER_BYTES;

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
        let file = network.engine_file().unwrap().bytes;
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
        assert!(check_parts_differ(architecture, &network.engine_file().unwrap().bytes).is_err());
        network.perturb(1).unwrap();
        check_parts_differ(architecture, &network.engine_file().unwrap().bytes).unwrap();
    }

    /// The same rows are worth the same in the evaluator's unit, whichever
    /// scale the network was trained at, and no weight leaves the fast loop.
    #[test]
    fn an_output_s_own_scale_goes_into_its_weights() {
        const WIDTH: usize = 32;
        let architecture = Architecture::new(32, 150).unwrap();
        let scales = [600.0, 160.0, 136.0, 134.0, 139.0, 148.0, 159.0, 182.0];
        let mut network = Network::untrained(architecture, 9);
        network.perturb(9).unwrap();
        let folder = std::env::temp_dir();
        let floats = folder.join(format!("rarog-fold-{}.bin", std::process::id()));
        std::fs::write(&floats, network.float_file().unwrap()).unwrap();
        let network = network.with_output_scales(scales);
        let file = network.engine_file().unwrap();
        let float = FloatNetwork::read(&floats, WIDTH, scales).unwrap();
        std::fs::remove_file(&floats).unwrap();
        let engine = EngineNetwork::parse(&file.bytes).unwrap();

        // Two men, 14 and 32: three outputs with three scales.
        for fen in [
            "4k3/8/8/8/8/8/8/4K3 w - -",
            "4k3/pppppp2/8/8/8/8/PPPPPP2/4K3 b - -",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -",
        ] {
            let row = Position::parse(fen).unwrap().row().unwrap();
            let (value, exact) = (engine.value(&row) as f64, float.value(&row));
            assert!((value - exact).abs() < 12.0, "{fen}: {value} {exact}");
            assert!(exact.abs() > 40.0, "{fen}: {exact} tells too little");
        }
        assert!(file.largest_weight_at_unit > 127.0 && file.scale > 150);
        // Raised no further than it has to be: finer weights round less.
        let weights = Architecture::HEADER_BYTES + 2 * WIDTH * (INPUTS + 1);
        let weights = file.bytes[weights..].as_chunks().0[..2 * WIDTH * OUTPUTS].iter();
        let largest = weights
            .map(|&bytes| i16::from_le_bytes(bytes).unsigned_abs())
            .max();
        assert!((126..=127).contains(&largest.unwrap()), "{largest:?}");
    }
}
