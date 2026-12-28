//! Files of 32-byte training rows, and the manifests that vouch for them.

use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

use bullet::game::formats::bulletformat::ChessBoard;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::sha256::{Sha256, hex_digest};

pub const ROW_BYTES: usize = 32;

/// A row file as its manifest names it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct RowFile {
    pub file: String,
    pub rows: usize,
    pub sha256: String,
}

impl RowFile {
    pub fn write(path: &Path, rows: &[ChessBoard]) -> Result<Self, String> {
        let fault = |e: std::io::Error| format!("{}: {e}", path.display());
        let mut out = BufWriter::with_capacity(1 << 20, File::create(path).map_err(fault)?);
        let mut hash = Sha256::new();
        for chunk in rows.chunks(1 << 15) {
            let bytes: Vec<u8> = chunk.iter().flat_map(encode).collect();
            hash.update(&bytes);
            out.write_all(&bytes).map_err(fault)?;
        }
        out.flush().map_err(fault)?;
        Ok(Self {
            file: file_name(path)?,
            rows: rows.len(),
            sha256: hash.finish(),
        })
    }

    /// Reads the file beside its manifest and holds it to its hash.
    pub fn read(&self, folder: &Path) -> Result<Vec<ChessBoard>, String> {
        let path = folder.join(&self.file);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if bytes.len() != self.rows * ROW_BYTES || hex_digest(&bytes) != self.sha256 {
            return Err(format!(
                "{}: not the file its manifest names",
                path.display()
            ));
        }
        Ok(bytes.as_chunks().0.iter().map(decode).collect())
    }
}

pub fn file_name(path: &Path) -> Result<String, String> {
    let name = path.file_name().and_then(|name| name.to_str());
    name.map(str::to_string)
        .ok_or_else(|| format!("{}: not a file's name", path.display()))
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn write_json(path: &Path, value: &impl Serialize) -> Result<(), String> {
    let mut text = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    text.push('\n');
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn encode(row: &ChessBoard) -> [u8; ROW_BYTES] {
    let mut bytes = [0; ROW_BYTES];
    bytes[..8].copy_from_slice(&row.occ.to_le_bytes());
    bytes[8..24].copy_from_slice(&row.pcs);
    bytes[24..26].copy_from_slice(&row.score.to_le_bytes());
    bytes[26] = row.result;
    bytes[27] = row.ksq;
    bytes[28] = row.opp_ksq;
    bytes[29..].copy_from_slice(&row.extra);
    bytes
}

fn decode(bytes: &[u8; ROW_BYTES]) -> ChessBoard {
    ChessBoard {
        occ: u64::from_le_bytes(std::array::from_fn(|i| bytes[i])),
        pcs: std::array::from_fn(|i| bytes[8 + i]),
        score: i16::from_le_bytes([bytes[24], bytes[25]]),
        result: bytes[26],
        ksq: bytes[27],
        opp_ksq: bytes[28],
        extra: [bytes[29], bytes[30], bytes[31]],
    }
}
