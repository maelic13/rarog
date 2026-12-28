//! A checkpoint's folder: Bullet's float weights, the engine's file made from
//! them, and a manifest that says how the two belong together.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    evaluate::{EngineNetwork, FloatNetwork},
    network::{Network, OUTPUTS},
    row_file::{read_json, write_json},
    sha256::hex_digest,
};

const SCHEMA: &str = "rarog-checkpoint-v1";
const MANIFEST: &str = "checkpoint.manifest.json";
/// Where Bullet leaves a checkpoint's float weights.
pub const FLOAT_WEIGHTS: &str = "optimiser_state/weights.bin";

/// How far a run had come at a checkpoint.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub struct Progress {
    pub superbatch: usize,
    pub rows_seen: usize,
    pub passes: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct CheckpointManifest {
    schema: String,
    #[serde(flatten)]
    pub progress: Progress,
    pub net: String,
    pub sha256: String,
    width: usize,
    /// What each output's 1.0 is worth in the evaluator's unit.
    pub output_scales: [f64; OUTPUTS],
    /// The `K` in the file's header.
    pub file_scale: u16,
    /// The largest output weight at the run's own `K`. Over 127 the file's `K`
    /// was raised.
    pub largest_weight_at_unit: f64,
}

impl CheckpointManifest {
    /// Writes the engine's file and the manifest beside the float weights.
    pub fn write(network: &Network, folder: &Path, progress: Progress) -> Result<Self, String> {
        let file = network.engine_file()?;
        let sha256 = hex_digest(&file.bytes);
        let net = format!("{}.net", &sha256[..12]);
        let path = folder.join(&net);
        std::fs::write(&path, &file.bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let manifest = Self {
            schema: SCHEMA.to_string(),
            progress,
            net,
            sha256,
            width: network.width(),
            output_scales: network.output_scales(),
            file_scale: file.scale,
            largest_weight_at_unit: file.largest_weight_at_unit,
        };
        write_json(&folder.join(MANIFEST), &manifest)?;
        Ok(manifest)
    }
}

/// A checkpoint ready to be judged.
pub struct Checkpoint {
    pub net: PathBuf,
    pub manifest: CheckpointManifest,
    pub engine: EngineNetwork,
    pub float: FloatNetwork,
}

impl Checkpoint {
    pub fn open(folder: &Path) -> Result<Self, String> {
        let manifest: CheckpointManifest = read_json(&folder.join(MANIFEST))?;
        if manifest.schema != SCHEMA {
            return Err(format!("{}: schema {}", folder.display(), manifest.schema));
        }
        let net = folder.join(&manifest.net);
        let file = std::fs::read(&net).map_err(|e| format!("{}: {e}", net.display()))?;
        if hex_digest(&file) != manifest.sha256 {
            return Err(format!(
                "{}: not the file its manifest names",
                net.display()
            ));
        }
        let engine = EngineNetwork::parse(&file).map_err(|e| format!("{}: {e}", net.display()))?;
        let weights = folder.join(FLOAT_WEIGHTS);
        let float = FloatNetwork::read(&weights, manifest.width, manifest.output_scales)?;
        Ok(Self {
            net,
            manifest,
            engine,
            float,
        })
    }
}
