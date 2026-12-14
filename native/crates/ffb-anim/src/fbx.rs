use std::collections::BTreeMap;

use ffb_body::math::*;

use crate::clip::{Clip, ClipJoint, MAX_FRAMES, MAX_JOINTS};

pub const MAX_BYTES: u64 = 64 << 20;

fn quat(q: &ufbx::Quat) -> Q {
    qnorm([q.x as f32, q.y as f32, q.z as f32, q.w as f32])
}

fn vec3(v: &ufbx::Vec3) -> V3 {
    [v.x as f32, v.y as f32, v.z as f32]
}

fn load(path: &str) -> Result<ufbx::SceneRoot, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("could not read {path}: {e}"))?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return Err(format!("{path} is not a regular file under {} MB", MAX_BYTES >> 20));
    }
    let opts = ufbx::LoadOpts {
        ignore_geometry: true,
        temp_allocator: ufbx::AllocatorOpts { memory_limit: 1 << 30, ..Default::default() },
        result_allocator: ufbx::AllocatorOpts { memory_limit: 1 << 30, ..Default::default() },
        target_axes: ufbx::CoordinateAxes { right: ufbx::CoordinateAxis::PositiveX, up: ufbx::CoordinateAxis::PositiveY, front: ufbx::CoordinateAxis::PositiveZ },
        target_unit_meters: 0.001,
        ..Default::default()
    };
    ufbx::load_file(path, opts).map_err(|e| format!("could not read the FBX file: {}", e.description))
}

pub fn takes(path: &str) -> Result<Vec<(String, f64)>, String> {
    let scene = load(path)?;
    Ok(scene.anim_stacks.iter().map(|s| (s.element.name.to_string(), (s.time_end - s.time_begin).max(0.0))).collect())
}

fn pick_take(scene: &ufbx::Scene, take: Option<&str>) -> Result<usize, String> {
    let stacks = &scene.anim_stacks;
    let filled = |i: &usize| stacks[*i].time_end > stacks[*i].time_begin;
    let all = 0..stacks.len();
    match take.map(str::trim).filter(|t| !t.is_empty()) {
        None => all.clone().find(filled).ok_or_else(|| "the FBX file has no take with animation".to_string()),
        Some(t) => {
            if let Some(i) = all.clone().find(|i| stacks[*i].element.name.eq_ignore_ascii_case(t)) {
                return Ok(i);
            }
            match t.parse::<usize>() {
                Ok(i) if i < stacks.len() => Ok(i),
                _ => {
                    let names: Vec<String> = all.filter(filled).take(12).map(|i| stacks[i].element.name.to_string()).collect();
                    Err(format!("the FBX file has no take named {t}; it has: {}", names.join(", ")))
                }
            }
        }
    }
}

pub fn parse(path: &str, fps: f32, name: String, take: Option<&str>) -> Result<Clip, String> {
    let scene = load(path)?;
    let index = pick_take(&scene, take)?;
    parse_stack(&scene, index, fps, name)
}

/// Every take of the file that has animation, each sampled at a low rate; for
/// measuring the source character's stance across all its motions.
pub fn parse_all(path: &str, fps: f32) -> Result<Vec<Clip>, String> {
    let scene = load(path)?;
    let mut out = Vec::new();
    for (i, s) in scene.anim_stacks.iter().enumerate() {
        if s.time_end > s.time_begin {
            out.push(parse_stack(&scene, i, fps, s.element.name.to_string())?);
        }
    }
    Ok(out)
}

fn parse_stack(scene: &ufbx::Scene, index: usize, fps: f32, name: String) -> Result<Clip, String> {
    let stack = &scene.anim_stacks[index];
    let mut list: Vec<usize> = Vec::new();
    for (i, node) in scene.nodes.iter().enumerate() {
        if node.bone.is_some() && !node.is_root {
            list.push(i);
        }
    }
    if list.is_empty() {
        return Err("the FBX file has no skeleton bones to read a motion from".into());
    }
    if list.len() > MAX_JOINTS {
        return Err(format!("the FBX motion drives more than {MAX_JOINTS} joints"));
    }
    let mut index_of: BTreeMap<u32, usize> = BTreeMap::new();
    for (k, i) in list.iter().enumerate() {
        index_of.insert(scene.nodes[*i].element.element_id, k);
    }
    let (t0, t1) = (stack.time_begin, stack.time_end);
    if t1.is_nan() || t0.is_nan() || t1 <= t0 || t1 - t0 > 3600.0 {
        return Err("the FBX file has no animation of up to one hour".into());
    }
    let fps = if fps.is_finite() && (1.0..=240.0).contains(&fps) { fps } else { 30.0 };
    let frames = (((t1 - t0) * f64::from(fps)).round() as usize + 1).clamp(1, MAX_FRAMES);
    if list.len().saturating_mul(frames) > crate::clip::MAX_VALUES / 7 {
        return Err("the FBX motion is larger than the import limit".into());
    }
    let mut joints = Vec::with_capacity(list.len());
    for i in &list {
        let node = &scene.nodes[*i];
        let mut parent = None;
        let mut up = node.parent.as_ref();
        while let Some(p) = up {
            if let Some(k) = index_of.get(&p.element.element_id) {
                parent = Some(*k);
                break;
            }
            up = p.parent.as_ref();
        }
        let local = &node.local_transform;
        joints.push(ClipJoint { name: node.element.name.to_string(), parent, rest_pos: vec3(&local.translation), rest_rot: quat(&local.rotation) });
    }
    let mut rot = Vec::with_capacity(frames * list.len());
    let mut pos = Vec::with_capacity(frames * list.len());
    for f in 0..frames {
        let time = t0 + f as f64 / f64::from(fps);
        for i in &list {
            let tr = ufbx::evaluate_transform(&stack.anim, &scene.nodes[*i], time);
            rot.push(quat(&tr.rotation));
            pos.push(vec3(&tr.translation));
        }
    }
    let clip = Clip { name, fps, joints, frames, rot, pos }.order_parents_first();
    clip.check()?;
    Ok(clip)
}
