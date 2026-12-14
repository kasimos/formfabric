mod abc;
mod gltf_reader;
mod obj;
mod paint;

#[cfg(not(target_arch = "wasm32"))]
pub mod fbx;

use std::path::Path;

use crate::math::*;
use crate::skin;
use crate::{Body, Joint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Units {
    Auto,
    Mm,
    Cm,
    M,
    Inch,
    Foot,
}

impl Units {
    pub fn parse(s: &str) -> Option<Units> {
        match s.trim().to_lowercase().as_str() {
            "auto" => Some(Units::Auto),
            "mm" => Some(Units::Mm),
            "cm" => Some(Units::Cm),
            "m" => Some(Units::M),
            "in" | "inch" => Some(Units::Inch),
            "ft" | "foot" => Some(Units::Foot),
            _ => None,
        }
    }

    fn factor(self) -> Option<f32> {
        match self {
            Units::Auto => None,
            Units::Mm => Some(1.0),
            Units::Cm => Some(10.0),
            Units::M => Some(1000.0),
            Units::Inch => Some(25.4),
            Units::Foot => Some(304.8),
        }
    }
}

pub fn up_rotation(up: &str) -> Option<Q> {
    let axis = match up.trim().to_lowercase().as_str() {
        "y" | "+y" => return Some(IDENTITY),
        "-y" => [0.0, -1.0, 0.0],
        "z" | "+z" => [0.0, 0.0, 1.0],
        "-z" => [0.0, 0.0, -1.0],
        "x" | "+x" => [1.0, 0.0, 0.0],
        "-x" => [-1.0, 0.0, 0.0],
        _ => return None,
    };
    Some(qarc(axis, [0.0, 1.0, 0.0]))
}

#[derive(Debug, Clone)]
pub struct Options {
    pub units: Units,
    pub up: Q,
    pub ground: bool,
    pub name: Option<String>,
    pub leave_out: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RawJoint {
    pub name: String,
    pub parent: Option<u16>,
    pub pos: V3,
    pub rot: Q,
}

#[derive(Debug, Clone, Default)]
pub struct Raw {
    pub positions: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    pub joints: Vec<RawJoint>,
    pub weights: Vec<[(u16, f32); 4]>,
    pub colors: Vec<[u8; 3]>,
    pub unit_mm: Option<f32>,
    pub label: Option<String>,
    pub meshes: Vec<(String, u32, u32)>,
}

pub(crate) const MAX_FILE_BYTES: u64 = 1 << 30;
pub(crate) const MAX_VERTICES: usize = 5_000_000;
pub(crate) const MAX_TRIANGLES: usize = 10_000_000;
pub(crate) const MAX_JOINTS: usize = 1024;

pub fn extensions() -> &'static [&'static str] {
    &["obj", "glb", "gltf", "fbx", "abc"]
}

pub fn read(path: &str, options: &Options) -> Result<Body, String> {
    read_sample(path, options, None)
}

pub fn read_sample(path: &str, options: &Options, sample: Option<usize>) -> Result<Body, String> {
    let mut raw = read_raw(path, sample)?;
    leave_out(&mut raw, &options.leave_out)?;
    let stem = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("Body").to_string();
    finish(raw, options, stem)
}

/// Reads several files as one figure: a body, its head and eyes exported apart keep
/// their places relative to each other, and are converted and grounded together.
pub fn read_parts(paths: &[String], options: &Options, sample: Option<usize>) -> Result<Body, String> {
    let first = paths.first().ok_or("no files to import")?;
    let mut raws = Vec::with_capacity(paths.len());
    for p in paths {
        raws.push(read_raw(p, sample).map_err(|e| format!("{}: {e}", Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or(p)))?);
    }
    if !options.leave_out.is_empty() {
        let mut all = Raw::default();
        for r in &raws {
            all.meshes.extend(r.meshes.iter().cloned());
        }
        check_leave_out(&all, &options.leave_out)?;
        for r in raws.iter_mut() {
            let named: Vec<String> = options.leave_out.iter().filter(|n| matches(r, n)).cloned().collect();
            leave_out(r, &named)?;
        }
    }
    let stem = Path::new(first).file_stem().and_then(|s| s.to_str()).unwrap_or("Body").to_string();
    finish(merge(raws)?, options, stem)
}

fn matches(raw: &Raw, name: &str) -> bool {
    let want = name.trim().to_lowercase();
    !want.is_empty() && raw.meshes.iter().any(|m| m.0.to_lowercase().contains(&want))
}

fn check_leave_out(raw: &Raw, names: &[String]) -> Result<(), String> {
    if let Some(miss) = names.iter().find(|n| !matches(raw, n)) {
        let have: Vec<&str> = raw.meshes.iter().map(|m| m.0.as_str()).collect();
        return Err(if have.is_empty() {
            format!("no mesh named {miss}: this file does not name its meshes")
        } else {
            format!("no mesh named {miss}; the file's meshes are {}", have.join(", "))
        });
    }
    Ok(())
}

/// Drops the meshes whose names contain any of the given words (case ignored), such as
/// the clothing modelled on a downloaded character, and the vertices only they used.
fn leave_out(raw: &mut Raw, names: &[String]) -> Result<(), String> {
    if names.is_empty() {
        return Ok(());
    }
    check_leave_out(raw, names)?;
    let mut gone = vec![false; raw.positions.len()];
    for (name, start, end) in &raw.meshes {
        let low = name.to_lowercase();
        if names.iter().any(|n| low.contains(&n.trim().to_lowercase())) {
            for g in gone.iter_mut().take(*end as usize).skip(*start as usize) {
                *g = true;
            }
        }
    }
    raw.triangles.retain(|t| !t.iter().any(|&i| gone.get(i as usize).copied().unwrap_or(false)));
    if raw.triangles.is_empty() {
        return Err("leaving those meshes out leaves nothing to import".into());
    }
    raw.meshes.clear();
    compact(&mut raw.positions, &mut raw.triangles, &mut raw.weights, &mut raw.colors);
    Ok(())
}

fn merge(raws: Vec<Raw>) -> Result<Raw, String> {
    if raws.len() == 1 {
        return Ok(raws.into_iter().next().unwrap_or_default());
    }
    let known = raws.iter().all(|r| r.unit_mm.is_some());
    let any_colors = raws.iter().any(|r| !r.colors.is_empty());
    let any_weights = raws.iter().any(|r| !r.weights.is_empty());
    let mut out = Raw { unit_mm: known.then_some(1.0), label: raws[0].label.clone(), ..Raw::default() };
    for mut r in raws {
        let k = if known { r.unit_mm.unwrap_or(1.0) } else { 1.0 };
        let base = out.positions.len() as u32;
        let n = r.positions.len();
        let mut map: Vec<u16> = Vec::with_capacity(r.joints.len());
        for j in &r.joints {
            let at = match out.joints.iter().position(|o| o.name == j.name) {
                Some(i) => i,
                None => {
                    if out.joints.len() >= MAX_JOINTS {
                        return Err(format!("the parts together have more than {MAX_JOINTS} joints"));
                    }
                    let parent = j.parent.and_then(|p| r.joints.get(p as usize)).and_then(|p| out.joints.iter().position(|o| o.name == p.name)).map(|i| i as u16);
                    out.joints.push(RawJoint { name: j.name.clone(), parent, pos: scale(j.pos, k), rot: j.rot });
                    out.joints.len() - 1
                }
            };
            map.push(at as u16);
        }
        out.positions.extend(r.positions.iter().map(|p| scale(*p, k)));
        out.triangles.extend(r.triangles.iter().map(|t| [t[0] + base, t[1] + base, t[2] + base]));
        if any_colors {
            if r.colors.len() == n {
                out.colors.append(&mut r.colors);
            } else {
                out.colors.extend(std::iter::repeat_n([200u8, 200, 200], n));
            }
        }
        if any_weights {
            if r.weights.len() == n {
                out.weights.extend(r.weights.iter().map(|w| w.map(|(j, x)| (map.get(j as usize).copied().unwrap_or(0), x))));
            } else {
                out.weights.extend(std::iter::repeat_n([(0u16, 0.0f32); 4], n));
            }
        }
    }
    if out.positions.len() > MAX_VERTICES || out.triangles.len() > MAX_TRIANGLES {
        return Err(format!("the parts together are over the import limits ({MAX_VERTICES} vertices, {MAX_TRIANGLES} triangles)"));
    }
    Ok(out)
}

fn read_raw(path: &str, sample: Option<usize>) -> Result<Raw, String> {
    let ext = Path::new(path).extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let meta = std::fs::metadata(path).map_err(|e| format!("could not read {path}: {e}"))?;
    if !meta.is_file() {
        return Err(format!("{path} is not a regular file"));
    }
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!("{path} is larger than the {} MB import limit", MAX_FILE_BYTES >> 20));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("could not read {path}: {e}"))?;
    let raw = match ext.as_str() {
        "obj" => obj::read(&bytes)?,
        "glb" | "gltf" => gltf_reader::read(&bytes, Path::new(path).parent())?,
        "fbx" => read_fbx(path, &bytes)?,
        "abc" => abc::read(&bytes, sample)?,
        other => return Err(format!("unsupported body format .{other}; Import Body reads .obj, .glb, .gltf, .fbx and .abc")),
    };
    Ok(raw)
}

#[cfg(not(target_arch = "wasm32"))]
fn read_fbx(path: &str, _bytes: &[u8]) -> Result<Raw, String> {
    fbx::read(path)
}

#[cfg(target_arch = "wasm32")]
fn read_fbx(_path: &str, _bytes: &[u8]) -> Result<Raw, String> {
    Err("FBX import is not available in the browser build".into())
}

pub fn finish(mut raw: Raw, options: &Options, stem: String) -> Result<Body, String> {
    if raw.positions.is_empty() || raw.triangles.is_empty() {
        return Err("the file holds no triangle mesh".into());
    }
    if raw.positions.len() > MAX_VERTICES || raw.triangles.len() > MAX_TRIANGLES || raw.joints.len() > MAX_JOINTS {
        return Err(format!("the mesh is over the import limits ({MAX_VERTICES} vertices, {MAX_TRIANGLES} triangles, {MAX_JOINTS} joints)"));
    }
    if raw.positions.iter().flatten().any(|x| !x.is_finite()) {
        return Err("the mesh has points that are not numbers".into());
    }
    let rot = qnorm(options.up);
    for p in raw.positions.iter_mut() {
        *p = qrot(rot, *p);
    }
    for j in raw.joints.iter_mut() {
        j.pos = qrot(rot, j.pos);
        j.rot = qmul(rot, qnorm(j.rot));
    }
    let height = {
        let lo = raw.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let hi = raw.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        hi - lo
    };
    if !height.is_finite() || height <= 0.0 {
        return Err("the mesh has no height; check the up axis".into());
    }
    let factor = match options.units.factor().or(raw.unit_mm) {
        Some(f) => f,
        None => {
            if height < 4.0 {
                1000.0
            } else if height < 400.0 {
                10.0
            } else {
                1.0
            }
        }
    };
    for p in raw.positions.iter_mut() {
        *p = scale(*p, factor);
    }
    for j in raw.joints.iter_mut() {
        j.pos = scale(j.pos, factor);
    }
    if options.ground {
        let lo = raw.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        for p in raw.positions.iter_mut() {
            p[1] -= lo;
        }
        for j in raw.joints.iter_mut() {
            j.pos[1] -= lo;
        }
    }
    let n = raw.positions.len() as u32;
    raw.triangles.retain(|t| t[0] < n && t[1] < n && t[2] < n && t[0] != t[1] && t[1] != t[2] && t[0] != t[2]);
    if raw.triangles.is_empty() {
        return Err("the file holds no usable triangles".into());
    }
    let final_height = {
        let lo = raw.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let hi = raw.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        hi - lo
    };
    if !(300.0..=4000.0).contains(&final_height) {
        return Err(format!("the body is {final_height:.0} mm tall after conversion; set units (mm, cm, m, in, ft) and the up axis so it reads between 300 and 4000 mm"));
    }
    if raw.positions.iter().flatten().any(|x| x.abs() > 100_000.0) {
        return Err("the body reaches more than 100 m from the origin after conversion; move it to the origin in the source file".into());
    }
    let joint_count = raw.joints.len();
    let mut joints: Vec<Joint> = raw.joints.iter().map(|j| Joint { name: j.name.clone(), parent: j.parent, rest: [0.0; 3], rest_rotation: IDENTITY }).collect();
    let jpos: Vec<V3> = raw.joints.iter().map(|j| j.pos).collect();
    let jrot: Vec<Q> = raw.joints.iter().map(|j| qnorm(j.rot)).collect();
    skin::set_from_world(&mut joints, &jpos, &jrot);
    let mut weights = std::mem::take(&mut raw.weights);
    if joint_count > 0 {
        if weights.len() != raw.positions.len() {
            let bones = skin::hierarchy_bones(&joints, &jpos);
            weights = skin::compute_weights(&raw.positions, joint_count, &bones, 20.0);
        } else {
            skin::normalize_weights(&mut weights, joint_count);
            let bones = skin::hierarchy_bones(&joints, &jpos);
            let fallback = skin::compute_weights(&raw.positions, joint_count, &bones, 20.0);
            for (w, f) in weights.iter_mut().zip(fallback) {
                if w.iter().map(|s| s.1).sum::<f32>() < 0.5 {
                    *w = f;
                }
            }
        }
    } else {
        weights.clear();
    }
    let normals = skin::compute_normals(&raw.positions, &raw.triangles);
    let colors = if raw.colors.len() == raw.positions.len() { std::mem::take(&mut raw.colors) } else { Vec::new() };
    let mut body = Body {
        colors,
        name: options.name.clone().or(raw.label).unwrap_or(stem),
        positions: raw.positions,
        normals,
        triangles: raw.triangles,
        joints,
        weights,
        skin_offset: 3.0,
        friction: 0.3,
        visible: true,
        ..Body::default()
    };
    body.measurements = crate::measure::measure(&body);
    Ok(body)
}

pub fn compact(positions: &mut Vec<V3>, triangles: &mut [[u32; 3]], weights: &mut Vec<[(u16, f32); 4]>, colors: &mut Vec<[u8; 3]>) {
    let mut map = vec![u32::MAX; positions.len()];
    let mut next = 0u32;
    for t in triangles.iter() {
        for v in t {
            let slot = &mut map[*v as usize];
            if *slot == u32::MAX {
                *slot = next;
                next += 1;
            }
        }
    }
    let mut np = vec![[0.0; 3]; next as usize];
    let has_w = weights.len() == positions.len();
    let mut nw = vec![[(0u16, 0.0f32); 4]; if has_w { next as usize } else { 0 }];
    let has_c = colors.len() == positions.len();
    let mut nc = vec![[0u8; 3]; if has_c { next as usize } else { 0 }];
    for (old, new) in map.iter().enumerate() {
        if *new != u32::MAX {
            np[*new as usize] = positions[old];
            if has_w {
                nw[*new as usize] = weights[old];
            }
            if has_c {
                nc[*new as usize] = colors[old];
            }
        }
    }
    *colors = nc;
    for t in triangles.iter_mut() {
        for v in t.iter_mut() {
            *v = map[*v as usize];
        }
    }
    *positions = np;
    *weights = nw;
}
