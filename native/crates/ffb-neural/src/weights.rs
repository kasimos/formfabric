use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use crate::pickle::{self, Value};

#[derive(Debug, Clone)]
pub struct Tensor {
    pub shape: Vec<usize>,
    pub data: Vec<f32>,
}

#[derive(Debug, Clone)]
pub struct Weights {
    pub tensors: BTreeMap<String, Tensor>,
    pub initial_scale: f32,
}

pub const EXPECTED: [(&str, &[usize]); 24] = [
    ("input_encoder.0.weight", &[96, 9]),
    ("input_encoder.0.bias", &[96]),
    ("input_encoder.2.weight", &[96, 96]),
    ("input_encoder.2.bias", &[96]),
    ("blocks.0.norm1.weight", &[96]),
    ("blocks.0.norm1.bias", &[96]),
    ("blocks.0.projection.weight", &[96, 96]),
    ("blocks.0.projection.bias", &[96]),
    ("blocks.0.norm2.weight", &[96]),
    ("blocks.0.norm2.bias", &[96]),
    ("blocks.0.mlp.0.weight", &[384, 96]),
    ("blocks.0.mlp.0.bias", &[384]),
    ("blocks.0.mlp.2.weight", &[96, 384]),
    ("blocks.0.mlp.2.bias", &[96]),
    ("output_norm.weight", &[96]),
    ("output_norm.bias", &[96]),
    ("direction_head.0.weight", &[96, 96]),
    ("direction_head.0.bias", &[96]),
    ("direction_head.2.weight", &[3, 96]),
    ("direction_head.2.bias", &[3]),
    ("scale_head.0.weight", &[96, 96]),
    ("scale_head.0.bias", &[96]),
    ("scale_head.2.weight", &[3, 96]),
    ("scale_head.2.bias", &[3]),
];

const MAX_ENTRY: u64 = 64 << 20;

fn entry(archive: &mut zip::ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Vec<u8>, String> {
    let mut file = archive.by_name(name).map_err(|_| format!("the model file has no {name}"))?;
    if file.size() > MAX_ENTRY {
        return Err(format!("{name} in the model file is larger than {} MB", MAX_ENTRY >> 20));
    }
    let mut out = Vec::with_capacity(file.size() as usize);
    file.read_to_end(&mut out).map_err(|e| format!("could not read {name} in the model file: {e}"))?;
    Ok(out)
}

impl Weights {
    pub fn get(&self, name: &str) -> &[f32] {
        self.tensors.get(name).map(|t| t.data.as_slice()).unwrap_or(&[])
    }

    pub fn parameter_count(&self) -> usize {
        self.tensors.values().map(|t| t.data.len()).sum()
    }

    pub fn load_file(path: &std::path::Path) -> Result<Weights, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("could not read the model file {}: {e}", path.display()))?;
        Weights::load_bytes(&bytes)
    }

    pub fn load_bytes(bytes: &[u8]) -> Result<Weights, String> {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|_| "the model file is not a PyTorch checkpoint (not a zip archive)".to_string())?;
        let pkl = (0..archive.len())
            .filter_map(|i| archive.name_for_index(i).map(str::to_string))
            .find(|n| n.ends_with("/data.pkl") || n == "data.pkl")
            .ok_or("the model file has no data.pkl")?;
        let prefix = pkl.strip_suffix("data.pkl").unwrap_or("").to_string();
        if let Ok(order) = entry(&mut archive, &format!("{prefix}byteorder")) {
            if order.trim_ascii() != b"little" {
                return Err("the model file stores big-endian numbers, which formfabric does not read".into());
            }
        }
        let root = pickle::load(&entry(&mut archive, &pkl)?)?;
        let state = root.get("network").unwrap_or(&root);
        if let Some(net) = root.get("config").and_then(|c| c.get("network")) {
            let int = |k: &str| match net.get(k) {
                Some(Value::Int(i)) => Some(*i),
                _ => None,
            };
            if int("width").is_some_and(|w| w != 96) || int("depth").is_some_and(|d| d != 1) {
                return Err("the model has a network width or depth formfabric does not run (it runs width 96, depth 1)".into());
            }
        }
        let initial_scale = match root.get("config").and_then(|c| c.get("network")).and_then(|n| n.get("initial_scale")) {
            Some(Value::Float(f)) if f.is_finite() && *f > 0.0 => *f as f32,
            _ => 1e-4,
        };
        let mut tensors = BTreeMap::new();
        for (name, shape) in EXPECTED {
            let Some(Value::Tensor { key, dtype, offset, shape: got, stride }) = state.get(name) else {
                return Err(format!("the model has no tensor {name}"));
            };
            if got.as_slice() != shape {
                return Err(format!("the model's {name} has shape {got:?}, expected {shape:?}"));
            }
            if dtype != "FloatStorage" {
                return Err(format!("the model's {name} is {dtype}, formfabric reads 32-bit floats"));
            }
            let count: usize = shape.iter().product();
            let contiguous = match shape.len() {
                1 => stride.as_slice() == [1],
                _ => stride.as_slice() == [shape[1], 1],
            };
            if !contiguous {
                return Err(format!("the model's {name} is not stored contiguously"));
            }
            let raw = entry(&mut archive, &format!("{prefix}data/{key}"))?;
            let start = offset.checked_mul(4).ok_or("bad tensor offset")?;
            let end = start.checked_add(count * 4).filter(|e| *e <= raw.len()).ok_or_else(|| format!("the model's {name} runs past its storage"))?;
            let data: Vec<f32> = raw[start..end].as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();
            if data.iter().any(|x| !x.is_finite()) {
                return Err(format!("the model's {name} holds values that are not numbers"));
            }
            tensors.insert(name.to_string(), Tensor { shape: shape.to_vec(), data });
        }
        Ok(Weights { tensors, initial_scale })
    }
}
