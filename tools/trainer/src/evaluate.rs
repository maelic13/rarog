//! The network's value for a training row, computed here and not by Bullet:
//! in integers from the file the engine loads, and in floats from a
//! checkpoint's weights.

use std::path::Path;

use bullet::game::{
    formats::bulletformat::ChessBoard,
    inputs::{ChessBucketsMirrored, SparseInputType},
    outputs::{MaterialCount, OutputBuckets},
};
use bullet_trainer::model::utils::read_from_byte_buffer;

use crate::network::{Architecture, INPUTS, OUTPUTS, QA, QB};

/// The engine's file. The padding and every header field are held to the one
/// form a network has.
pub struct EngineNetwork {
    architecture: Architecture,
    hidden_weights: Vec<i16>,
    hidden_biases: Vec<i16>,
    output_weights: Vec<i16>,
    output_biases: Vec<i16>,
}

impl EngineNetwork {
    pub fn read(path: &Path) -> Result<Self, String> {
        let file = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&file).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(file: &[u8]) -> Result<Self, String> {
        let architecture = Architecture::of_file(file)?;
        let (tensors, padding) =
            file[Architecture::HEADER_BYTES..].split_at(architecture.tensor_bytes());
        if padding.iter().any(|&byte| byte != 0) {
            return Err("padding that is not zero".to_string());
        }
        let mut numbers = tensors
            .as_chunks()
            .0
            .iter()
            .map(|&bytes| i16::from_le_bytes(bytes));
        let mut take = |count: usize| numbers.by_ref().take(count).collect::<Vec<_>>();
        let width = architecture.width();
        Ok(Self {
            architecture,
            hidden_weights: take(INPUTS * width),
            hidden_biases: take(width),
            output_weights: take(2 * OUTPUTS * width),
            output_biases: take(OUTPUTS),
        })
    }

    pub fn architecture(&self) -> Architecture {
        self.architecture
    }

    /// The value for the side to move; every division is toward zero.
    pub fn value(&self, row: &ChessBoard) -> i64 {
        let width = self.architecture.width();
        let mut sides = [(); 2].map(|()| {
            self.hidden_biases
                .iter()
                .map(|&b| i32::from(b))
                .collect::<Vec<_>>()
        });
        ChessBucketsMirrored::default().map_features(row, |ours, theirs| {
            for (side, input) in sides.iter_mut().zip([ours, theirs]) {
                for (sum, &weight) in side
                    .iter_mut()
                    .zip(&self.hidden_weights[input * width..][..width])
                {
                    *sum += i32::from(weight);
                }
            }
        });

        let output = output_of(row);
        let weights = self.output_weights[2 * width * output..].chunks_exact(width);
        let sum: i64 = sides
            .iter()
            .zip(weights)
            .flat_map(|(side, weights)| side.iter().zip(weights))
            .map(|(&sum, &weight)| {
                let clamped = i64::from(sum.clamp(0, i32::from(QA)));
                clamped * clamped * i64::from(weight)
            })
            .sum();
        let (qa, qb, scale) = (
            i64::from(QA),
            i64::from(QB),
            i64::from(self.architecture.output_scale()),
        );
        (sum / qa + i64::from(self.output_biases[output])) * scale / (qa * qb)
    }
}

/// A checkpoint's float weights, read by name.
pub struct FloatNetwork {
    architecture: Architecture,
    hidden_weights: Vec<f32>,
    hidden_biases: Vec<f32>,
    /// As Bullet keeps them: for each neuron, its weight to each output.
    output_weights: Vec<f32>,
    output_biases: Vec<f32>,
}

impl FloatNetwork {
    pub fn read(path: &Path, architecture: Architecture) -> Result<Self, String> {
        let file = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut tensors = std::collections::BTreeMap::new();
        let mut rest = &file[..];
        while !rest.is_empty() {
            let (values, name, bytes) = read_from_byte_buffer(rest);
            tensors.insert(name, values);
            rest = &rest[bytes..];
        }
        let mut take = |name: &str, count: usize| {
            let values = tensors.remove(name).filter(|values| values.len() == count);
            values
                .ok_or_else(|| format!("{}: {name} is missing or of another size", path.display()))
        };
        let width = architecture.width();
        Ok(Self {
            architecture,
            hidden_weights: take("l0w", INPUTS * width)?,
            hidden_biases: take("l0b", width)?,
            output_weights: take("l1w", 2 * OUTPUTS * width)?,
            output_biases: take("l1b", OUTPUTS)?,
        })
    }

    pub fn value(&self, row: &ChessBoard) -> f64 {
        let width = self.architecture.width();
        let mut sides = [(); 2].map(|()| self.hidden_biases.clone());
        ChessBucketsMirrored::default().map_features(row, |ours, theirs| {
            for (side, input) in sides.iter_mut().zip([ours, theirs]) {
                for (sum, &weight) in side
                    .iter_mut()
                    .zip(&self.hidden_weights[input * width..][..width])
                {
                    *sum += weight;
                }
            }
        });

        let output = output_of(row);
        let weights = self.output_weights.as_chunks::<OUTPUTS>().0;
        let sum: f64 = sides
            .iter()
            .flatten()
            .zip(weights)
            .map(|(&sum, weights)| {
                let clamped = f64::from(sum.clamp(0.0, 1.0));
                clamped * clamped * f64::from(weights[output])
            })
            .sum();
        (sum + f64::from(self.output_biases[output])) * f64::from(self.architecture.output_scale())
    }
}

/// The output a row uses, by Bullet's own count of men.
pub fn output_of(row: &ChessBoard) -> usize {
    usize::from(MaterialCount::<OUTPUTS>.bucket(row))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows::Position;

    /// The tracked vectors come from the integer reference in Python.
    #[test]
    fn values_match_the_conformance_vectors() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/network");
        let text = std::fs::read_to_string(folder.join("vectors.tsv")).unwrap();
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let titles: Vec<&str> = lines.next().unwrap().split('\t').collect();
        assert_eq!(titles[..4], ["fen", "output", "us", "them"]);
        let networks: Vec<EngineNetwork> = titles[4..]
            .iter()
            .map(|name| EngineNetwork::read(&folder.join(name)).unwrap())
            .collect();

        let mut positions = 0;
        for line in lines {
            let columns: Vec<&str> = line.split('\t').collect();
            let row = Position::parse(columns[0]).unwrap().row().unwrap();
            assert_eq!(output_of(&row).to_string(), columns[1], "{line}");
            for (network, expected) in networks.iter().zip(&columns[4..]) {
                assert_eq!(network.value(&row).to_string(), *expected, "{line}");
            }
            positions += 1;
        }
        assert!(networks.len() >= 4 && positions >= 200);
    }
}
