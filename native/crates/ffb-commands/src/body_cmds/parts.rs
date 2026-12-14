use std::io::Read;
use std::path::{Path, PathBuf};

use crate::CommandError;

const MESH_EXT: [&str; 5] = ["fbx", "glb", "gltf", "obj", "abc"];
const MAX_ENTRIES: usize = 4096;
const MAX_TOTAL: u64 = 2 << 30;

/// A zip unpacked into a private temporary folder, removed when dropped.
pub(super) struct Unpacked {
    dir: PathBuf,
    pub files: Vec<String>,
}

impl Drop for Unpacked {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn failed(message: impl Into<String>) -> CommandError {
    CommandError::new("import_failed", message)
}

fn rank(name: &str) -> u8 {
    let stem = Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    if stem.contains("body") {
        0
    } else if stem.contains("head") || stem.contains("face") {
        1
    } else {
        2
    }
}

pub(super) fn unpack(path: &str) -> Result<Unpacked, CommandError> {
    let file = std::fs::File::open(path).map_err(|e| failed(format!("could not read {path}: {e}")))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| failed(format!("{path} is not a readable zip: {e}")))?;
    if zip.len() > MAX_ENTRIES {
        return Err(failed(format!("{path} holds more than {MAX_ENTRIES} files")));
    }
    if zip.file_names().any(|n| n.eq_ignore_ascii_case("Manifest.json")) && zip.file_names().any(|n| n.to_lowercase().ends_with(".uasset")) {
        return Err(failed(unreal_message(path)));
    }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!("formfabric-parts-{}-{stamp}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| failed(format!("could not make a temporary folder: {e}")))?;
    let mut out = Unpacked { dir: dir.clone(), files: Vec::new() };
    let mut spent: u64 = 0;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| failed(format!("{path}: {e}")))?;
        if entry.is_dir() {
            continue;
        }
        let Some(rel) = entry.enclosed_name() else { continue };
        if rel.components().any(|c| c.as_os_str().to_string_lossy().starts_with('.') || c.as_os_str() == "__MACOSX") {
            continue;
        }
        spent = spent.saturating_add(entry.size());
        if spent > MAX_TOTAL {
            return Err(failed(format!("{path} unpacks to more than {} MB", MAX_TOTAL >> 20)));
        }
        let target = dir.join(&rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| failed(format!("could not unpack {}: {e}", rel.display())))?;
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).map_err(|e| failed(format!("could not unpack {}: {e}", rel.display())))?;
        std::fs::write(&target, &bytes).map_err(|e| failed(format!("could not unpack {}: {e}", rel.display())))?;
        let ext = rel.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if MESH_EXT.contains(&ext.as_str()) {
            out.files.push(target.to_string_lossy().into_owned());
        }
    }
    if out.files.is_empty() {
        return Err(failed(format!("{path} holds no .fbx, .glb, .gltf, .obj or .abc file")));
    }
    out.files.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.cmp(b)));
    Ok(out)
}

fn manifest(path: &str) -> Option<(String, String)> {
    let file = std::fs::File::open(path).ok()?;
    let mut zip = zip::ZipArchive::new(file).ok()?;
    let mut text = String::new();
    zip.by_name("Manifest.json").ok()?.take(1 << 20).read_to_string(&mut text).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("This character").to_string();
    let engine = v.pointer("/details/engineVersion").and_then(|x| x.as_str()).unwrap_or("5.6 or later").to_string();
    Some((name, engine))
}

pub(super) fn unreal_message(path: &str) -> String {
    let (name, engine) = manifest(path).unwrap_or_else(|| ("This file".into(), "5.6 or later".into()));
    format!(
        "{name} is a MetaHuman package for Unreal Engine {engine}: the character is stored as Unreal assets, which only Unreal Engine can open. In Unreal, assemble the character, then export its body and face skeletal meshes as FBX (with their skeletons and textures), and import those files here together: the body file as the path and the head and eyes as parts, or all of them in one .zip."
    )
}
