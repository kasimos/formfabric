use super::paint::{decode_png, Image, Paint};
use super::{compact, Raw, RawJoint};
use crate::math::*;

fn point(m: &ufbx::Matrix, p: &ufbx::Vec3) -> V3 {
    [
        (m.m00 * p.x + m.m01 * p.y + m.m02 * p.z + m.m03) as f32,
        (m.m10 * p.x + m.m11 * p.y + m.m12 * p.z + m.m13) as f32,
        (m.m20 * p.x + m.m21 * p.y + m.m22 * p.z + m.m23) as f32,
    ]
}

fn rotation(m: &ufbx::Matrix) -> Q {
    let c0 = normalize([m.m00 as f32, m.m10 as f32, m.m20 as f32]);
    let c1 = normalize([m.m01 as f32, m.m11 as f32, m.m21 as f32]);
    let c2 = normalize([m.m02 as f32, m.m12 as f32, m.m22 as f32]);
    qfrom_columns(c0, c1, c2)
}

fn options(memory_limit: usize) -> ufbx::LoadOpts<'static> {
    ufbx::LoadOpts {
        ignore_animation: true,
        target_axes: ufbx::CoordinateAxes { right: ufbx::CoordinateAxis::PositiveX, up: ufbx::CoordinateAxis::PositiveY, front: ufbx::CoordinateAxis::PositiveZ },
        target_unit_meters: 0.001,
        temp_allocator: ufbx::AllocatorOpts { memory_limit, ..Default::default() },
        result_allocator: ufbx::AllocatorOpts { memory_limit, ..Default::default() },
        ..Default::default()
    }
}

pub fn read(path: &str) -> Result<Raw, String> {
    let scene = ufbx::load_file(path, options(0)).map_err(|e| format!("could not read the FBX file: {}", e.description))?;
    build(&scene, std::path::Path::new(path).parent())
}

pub fn read_memory(bytes: &[u8], memory_limit: usize) -> Result<Raw, String> {
    let scene = ufbx::load_memory(bytes, options(memory_limit)).map_err(|e| format!("could not read the FBX file: {}", e.description))?;
    build(&scene, None)
}

fn texture_bytes(tex: &ufbx::Texture, dir: Option<&std::path::Path>) -> Option<Vec<u8>> {
    if !tex.content.is_empty() {
        return Some(tex.content.to_vec());
    }
    if let Some(v) = tex.video.as_ref() {
        if !v.content.is_empty() {
            return Some(v.content.to_vec());
        }
    }
    if let Some(inner) = tex.file_textures.iter().find(|t| t.element.element_id != tex.element.element_id) {
        return texture_bytes(inner, dir);
    }
    let mut tries: Vec<std::path::PathBuf> = Vec::new();
    if let Some(d) = dir {
        if !tex.relative_filename.is_empty() {
            tries.push(d.join(tex.relative_filename.as_ref() as &str));
        }
        if let Some(name) = std::path::Path::new(tex.filename.as_ref() as &str).file_name() {
            tries.push(d.join(name));
        }
    }
    if !tex.absolute_filename.is_empty() {
        tries.push(std::path::PathBuf::from(tex.absolute_filename.as_ref() as &str));
    }
    tries.into_iter().find(|p| p.is_file()).and_then(|p| std::fs::read(p).ok())
}

enum Look {
    Flat([f32; 3]),
    Map(std::rc::Rc<Image>),
}

fn look_of(mat: &ufbx::Material, dir: Option<&std::path::Path>, cache: &mut std::collections::HashMap<u32, Option<std::rc::Rc<Image>>>) -> Look {
    let map = if mat.pbr.base_color.texture.is_some() || mat.pbr.base_color.has_value { &mat.pbr.base_color } else { &mat.fbx.diffuse_color };
    if let Some(tex) = map.texture.as_ref() {
        let img = cache.entry(tex.element.element_id).or_insert_with(|| texture_bytes(tex, dir).and_then(|b| decode_png(&b)).map(std::rc::Rc::new)).clone();
        if let Some(img) = img {
            return Look::Map(img);
        }
    }
    let v = map.value_vec4;
    Look::Flat([(v.x * 255.0) as f32, (v.y * 255.0) as f32, (v.z * 255.0) as f32])
}

fn build(scene: &ufbx::Scene, dir: Option<&std::path::Path>) -> Result<Raw, String> {
    let mut raw = Raw { unit_mm: Some(1.0), ..Raw::default() };
    let mut bone_ids: Vec<u32> = Vec::new();
    let mut binds: Vec<ufbx::Matrix> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut ups: Vec<Option<u32>> = Vec::new();
    for node in scene.nodes.iter() {
        let Some(mesh) = node.mesh.as_ref() else { continue };
        for d in mesh.skin_deformers.iter() {
            for c in d.clusters.iter() {
                let Some(bone) = c.bone_node.as_ref() else { continue };
                let mut at = Some(bone);
                let mut bind = Some(c.bind_to_world);
                while let Some(n) = at {
                    if bone_ids.contains(&n.element.element_id) {
                        break;
                    }
                    if bone_ids.len() >= super::MAX_JOINTS {
                        return Err(format!("the FBX skin has more than {} joints", super::MAX_JOINTS));
                    }
                    bone_ids.push(n.element.element_id);
                    binds.push(bind.take().unwrap_or(n.node_to_world));
                    names.push(n.element.name.to_string());
                    let parent = n.parent.as_ref().filter(|p| p.bone.is_some() && !p.is_root);
                    ups.push(parent.map(|p| p.element.element_id));
                    at = parent;
                }
            }
        }
    }
    for (k, m) in binds.iter().enumerate() {
        let parent = ups[k].and_then(|id| bone_ids.iter().position(|b| *b == id)).map(|j| j as u16);
        raw.joints.push(RawJoint { name: names[k].clone(), parent, pos: [m.m03 as f32, m.m13 as f32, m.m23 as f32], rot: rotation(m) });
    }
    let mut weights: Vec<[(u16, f32); 4]> = Vec::new();
    let mut any = false;
    let mut buf: Vec<u32> = Vec::new();
    let mut paint = Paint::new();
    let mut images = std::collections::HashMap::new();
    for node in scene.nodes.iter() {
        let Some(mesh) = node.mesh.as_ref() else { continue };
        if raw.positions.len() + mesh.vertices.len() > super::MAX_VERTICES || raw.triangles.len() + mesh.num_triangles > super::MAX_TRIANGLES {
            return Err("the FBX mesh is over the vertex or triangle import limit".into());
        }
        let base = raw.positions.len() as u32;
        let skin = mesh.skin_deformers.first();
        let to_world = match skin.and_then(|d| d.clusters.first()) {
            Some(c) => c.geometry_to_world,
            None => node.geometry_to_world,
        };
        for v in mesh.vertices.iter() {
            raw.positions.push(point(&to_world, v));
        }
        raw.meshes.push((node.element.name.to_string(), base, raw.positions.len() as u32));
        paint.grow(raw.positions.len());
        let looks: Vec<Look> = mesh.materials.iter().map(|m| look_of(m, dir, &mut images)).collect();
        for (fi, face) in mesh.faces.iter().enumerate() {
            let look = mesh.face_material.get(fi).and_then(|m| looks.get(*m as usize)).or(looks.first());
            let Some(look) = look else { continue };
            for ix in face.index_begin..face.index_begin + face.num_indices {
                let ix = ix as usize;
                let Some(v) = mesh.vertex_indices.get(ix) else { continue };
                let rgb = match look {
                    Look::Flat(c) => *c,
                    Look::Map(img) => match mesh.vertex_uv.exists.then(|| mesh.vertex_uv.indices.get(ix).and_then(|k| mesh.vertex_uv.values.get(*k as usize))).flatten() {
                        Some(uv) => img.sample(uv.x as f32, 1.0 - uv.y as f32),
                        None => continue,
                    },
                };
                paint.add((*v + base) as usize, rgb);
            }
        }
        for face in mesh.faces.iter() {
            let n = ufbx::triangulate_face_vec(&mut buf, mesh, *face);
            for t in 0..n as usize {
                let ix = |k: usize| mesh.vertex_indices[buf[t * 3 + k] as usize] + base;
                raw.triangles.push([ix(0), ix(1), ix(2)]);
            }
        }
        let mut slot = vec![[(0u16, 0.0f32); 4]; mesh.vertices.len()];
        if let Some(d) = skin {
            let joint_of: Vec<Option<u16>> = d
                .clusters
                .iter()
                .map(|c| c.bone_node.as_ref().and_then(|n| bone_ids.iter().position(|b| *b == n.element.element_id)).map(|j| j as u16))
                .collect();
            for (vi, sv) in d.vertices.iter().enumerate().take(slot.len()) {
                let mut list: Vec<(u16, f32)> = Vec::new();
                for w in d.weights.iter().skip(sv.weight_begin as usize).take(sv.num_weights as usize) {
                    if let Some(Some(j)) = joint_of.get(w.cluster_index as usize) {
                        list.push((*j, w.weight as f32));
                    }
                }
                list.sort_by(|a, b| b.1.total_cmp(&a.1));
                for (k, w) in list.into_iter().take(4).enumerate() {
                    slot[vi][k] = w;
                    any = true;
                }
            }
        }
        weights.extend(slot);
    }
    if raw.positions.is_empty() || raw.triangles.is_empty() {
        return Err("the FBX file has no triangle meshes".into());
    }
    if any && !raw.joints.is_empty() {
        raw.weights = weights;
    }
    if paint.any() {
        raw.colors = paint.finish();
    }
    let mut positions = std::mem::take(&mut raw.positions);
    let mut tris = std::mem::take(&mut raw.triangles);
    compact(&mut positions, &mut tris, &mut raw.weights, &mut raw.colors);
    raw.positions = positions;
    raw.triangles = tris;
    Ok(raw)
}
