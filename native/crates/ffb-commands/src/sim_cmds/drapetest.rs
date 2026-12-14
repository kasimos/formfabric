use std::f64::consts::PI;

use ffb_sim::{Cloth, Collider, Material, Method, PinPoint};
use serde_json::{json, Value};

use super::adapter;
use crate::{Command, CommandError, Group, Session, READ};

const HEIGHT: f64 = 600.0;
const CELL: f64 = 1.0;
const SETTLE_SPEED: f32 = 2.0;

fn bad(message: impl Into<String>) -> CommandError {
    CommandError::new("bad_args", message)
}

fn num(unit: &str, lo: f64, hi: f64, default: f64, description: &str) -> Value {
    json!({"type": "number", "unit": unit, "minimum": lo, "maximum": hi, "default": default, "description": description})
}

fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "fabric": {"type": "integer", "minimum": 0, "description": "Fabric of the open garment to test."},
            "preset": {"type": "string", "description": "Fabric preset id to test instead of a garment fabric (see fabric.presets)."},
            "specimen": num("mm", 100.0, 600.0, 300.0, "Specimen diameter. BS 5058 templates are 240, 300 and 360."),
            "disc": num("mm", 50.0, 400.0, 180.0, "Support disc diameter, 180 in BS 5058."),
            "particle_distance": num("mm", 5.0, 30.0, 10.0, "Mesh spacing of the specimen."),
            "frames": num("frames", 30.0, 900.0, 300.0, "Most frames to settle for."),
            "self_collision": {"type": "boolean", "default": true, "description": "Keep the folds from passing through each other."}
        },
        "additionalProperties": false
    })
}

fn arg(a: &Value, key: &str, lo: f64, hi: f64, default: f64) -> Result<f64, CommandError> {
    match a.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let x = v.as_f64().ok_or_else(|| bad(format!("{key} must be a number")))?;
            if !(lo..=hi).contains(&x) {
                return Err(bad(format!("{key} must be between {lo} and {hi}")));
            }
            Ok(x)
        }
    }
}

struct Specimen {
    cloth: Cloth,
    pins: Vec<PinPoint>,
}

/// Concentric rings of spacing h around the centre, with one ring on the disc edge.
/// Ring k holds round(2 pi k) points, so the triangles stay near equilateral.
fn specimen(radius: f64, disc: f64, pd: f64, material: Material) -> Specimen {
    let step = 30.0 / (30.0 / pd).round().max(1.0);
    let rings = (radius / step).round() as usize;
    let mut pos: Vec<[f32; 3]> = vec![[0.0, HEIGHT as f32, 0.0]];
    let mut rest: Vec<[f32; 2]> = vec![[0.0, 0.0]];
    let mut starts = vec![(0usize, 1usize, 0.0f64)];
    for k in 1..=rings {
        let n = ((2.0 * PI * k as f64).round() as usize).max(6);
        let off = if k % 2 == 0 { PI / n as f64 } else { 0.0 };
        let r = k as f64 * step;
        starts.push((pos.len(), n, off));
        for i in 0..n {
            let t = off + 2.0 * PI * i as f64 / n as f64;
            let (x, z) = (r * t.cos(), r * t.sin());
            pos.push([x as f32, HEIGHT as f32, z as f32]);
            rest.push([x as f32, z as f32]);
        }
    }
    let mut tris: Vec<[u32; 3]> = Vec::new();
    let (b0, nb, _) = starts[1];
    for i in 0..nb {
        tris.push([0, (b0 + i) as u32, (b0 + (i + 1) % nb) as u32]);
    }
    for k in 1..rings {
        let (a0, na, oa) = starts[k];
        let (b0, nb, ob) = starts[k + 1];
        let ang_a = |i: usize| oa + 2.0 * PI * i as f64 / na as f64;
        let ang_b = |j: usize| ob + 2.0 * PI * j as f64 / nb as f64;
        let (mut i, mut j) = (0usize, 0usize);
        while i < na || j < nb {
            let (ai, ai1) = ((a0 + i % na) as u32, (a0 + (i + 1) % na) as u32);
            let (bj, bj1) = ((b0 + j % nb) as u32, (b0 + (j + 1) % nb) as u32);
            if i < na && (j >= nb || ang_a(i + 1) <= ang_b(j + 1)) {
                tris.push([ai, bj, ai1]);
                i += 1;
            } else {
                tris.push([ai, bj, bj1]);
                j += 1;
            }
        }
    }
    let n = pos.len();
    let held = disc + 1.0e-3;
    let pins: Vec<PinPoint> = (0..n)
        .filter(|&v| f64::from(rest[v][0]).hypot(f64::from(rest[v][1])) <= held)
        .map(|v| PinPoint { vertex: v as u32, target: pos[v] })
        .collect();
    let cloth = Cloth {
        triangle_material: vec![0; tris.len()],
        triangle_grain: vec![0.0; tris.len()],
        vertex_panel: vec![0; n],
        vertex_layer: vec![0; n],
        materials: vec![material],
        pins: pins.clone(),
        positions: pos,
        rest,
        triangles: tris,
        ..Cloth::default()
    };
    Specimen { cloth, pins }
}

/// Area of the union of the triangles projected onto the floor, on a 1 mm grid.
fn shadow(p: &[[f32; 3]], tris: &[[u32; 3]], reach: f64) -> f64 {
    let side = (2.0 * reach / CELL).ceil() as usize + 1;
    let mut hit = vec![false; side * side];
    for t in tris {
        let q = t.map(|v| (f64::from(p[v as usize][0]), f64::from(p[v as usize][2])));
        let (lo_x, hi_x) = (q[0].0.min(q[1].0).min(q[2].0), q[0].0.max(q[1].0).max(q[2].0));
        let (lo_z, hi_z) = (q[0].1.min(q[1].1).min(q[2].1), q[0].1.max(q[1].1).max(q[2].1));
        let den = (q[1].1 - q[2].1) * (q[0].0 - q[2].0) + (q[2].0 - q[1].0) * (q[0].1 - q[2].1);
        if den.abs() < 1.0e-9 {
            continue;
        }
        let cell = |x: f64| (((x + reach) / CELL).floor().max(0.0) as usize).min(side - 1);
        for gx in cell(lo_x)..=cell(hi_x) {
            for gz in cell(lo_z)..=cell(hi_z) {
                let (x, z) = ((gx as f64 + 0.5) * CELL - reach, (gz as f64 + 0.5) * CELL - reach);
                let w0 = ((q[1].1 - q[2].1) * (x - q[2].0) + (q[2].0 - q[1].0) * (z - q[2].1)) / den;
                let w1 = ((q[2].1 - q[0].1) * (x - q[2].0) + (q[0].0 - q[2].0) * (z - q[2].1)) / den;
                if w0 >= 0.0 && w1 >= 0.0 && w0 + w1 <= 1.0 {
                    hit[gx * side + gz] = true;
                }
            }
        }
    }
    hit.iter().filter(|h| **h).count() as f64 * CELL * CELL
}

/// Outline radius in 5 degree bins and the number of nodes (folds) it shows: bins
/// that stand at least 3 mm above the lowest point within 30 degrees either side and
/// are the highest there.
fn outline(p: &[[f32; 3]]) -> (Vec<f64>, usize) {
    const BINS: usize = 72;
    let mut r = vec![0.0f64; BINS];
    for q in p {
        let (x, z) = (f64::from(q[0]), f64::from(q[2]));
        let b = (((z.atan2(x) + PI) / (2.0 * PI) * BINS as f64) as usize).min(BINS - 1);
        r[b] = r[b].max(x.hypot(z));
    }
    let near = 6;
    let mut nodes = 0;
    for b in 0..BINS {
        let around = (1..=near).flat_map(|d| [r[(b + d) % BINS], r[(b + BINS - d) % BINS]]);
        let (mut hi, mut lo) = (f64::MIN, f64::MAX);
        for v in around {
            hi = hi.max(v);
            lo = lo.min(v);
        }
        let first = (1..=near).all(|d| r[(b + BINS - d) % BINS] < r[b]);
        if r[b] >= hi && first && r[b] - lo >= 3.0 {
            nodes += 1;
        }
    }
    (r.iter().map(|v| (v * 10.0).round() / 10.0).collect(), nodes)
}

fn run(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    let specimen_d = arg(a, "specimen", 100.0, 600.0, 300.0)?;
    let disc_d = arg(a, "disc", 50.0, 400.0, 180.0)?;
    if disc_d + 20.0 > specimen_d {
        return Err(bad("the specimen must be at least 20 mm wider than the disc"));
    }
    let pd = arg(a, "particle_distance", 5.0, 30.0, 10.0)?;
    let frames = arg(a, "frames", 30.0, 900.0, 300.0)? as u32;
    let (name, physical) = match (a.get("fabric").and_then(Value::as_u64), a.get("preset").and_then(Value::as_str)) {
        (Some(_), Some(_)) => return Err(bad("give fabric or preset, not both")),
        (Some(id), None) => {
            let f = s.garment.fabrics.iter().find(|f| u64::from(f.id) == id).ok_or_else(|| bad(format!("no fabric {id}")))?;
            (f.name.clone(), f.physical.clone())
        }
        (None, Some(id)) => {
            let p = ffb_fabric::presets::find(id).ok_or_else(|| bad(format!("no fabric preset {id}")))?;
            (p.name.to_string(), p.physical)
        }
        (None, None) => return Err(bad("give a fabric or a preset")),
    };
    let (radius, disc) = (specimen_d / 2.0, disc_d / 2.0);
    let sp = specimen(radius, disc, pd, Material::from_physical(&physical));
    let mut params = *s.sim.params.lock().unwrap_or_else(|e| e.into_inner());
    if params.method == Method::Neural {
        params.method = Method::Vbd;
    }
    params.self_collision = a.get("self_collision").and_then(Value::as_bool).unwrap_or(true);
    let tris = sp.cloth.triangles.clone();
    let vertices = sp.cloth.positions.len();
    let want_gpu = s.sim.device == "gpu";
    let (mut st, device) = adapter::new_stepper(sp.cloth, params, want_gpu);
    st.set_pins(sp.pins);
    st.set_colliders(vec![Collider::Plane { point: [0.0, 0.0, 0.0], normal: [0.0, 1.0, 0.0] }]);
    let t0 = std::time::Instant::now();
    let (mut used, mut settled, mut quiet) = (0u32, false, 0u32);
    while used < frames {
        let stats = st.step();
        used += 1;
        quiet = if stats.max_velocity < SETTLE_SPEED { quiet + 1 } else { 0 };
        if used >= 30 && quiet >= 10 {
            settled = true;
            break;
        }
    }
    let p = st.positions().to_vec();
    let disc_area = PI * disc * disc;
    let full = PI * radius * radius;
    let area = shadow(&p, &tris, radius + 5.0).max(disc_area);
    let dc = ((area - disc_area) / (full - disc_area)).clamp(0.0, 1.0);
    let (profile, nodes) = outline(&p);
    let lowest = p.iter().map(|q| HEIGHT - f64::from(q[1])).fold(0.0, f64::max);
    Ok(json!({
        "fabric": name,
        "density": physical.density,
        "drape_coefficient": (dc * 1000.0).round() / 1000.0,
        "drape_percent": (dc * 1000.0).round() / 10.0,
        "nodes": nodes,
        "drop": (lowest * 10.0).round() / 10.0,
        "shadow_area": (area / 100.0).round() / 100.0,
        "specimen": specimen_d,
        "disc": disc_d,
        "particle_distance": pd,
        "vertices": vertices,
        "frames": used,
        "settled": settled,
        "device": if device.is_empty() { "cpu".to_string() } else { device },
        "ms": t0.elapsed().as_millis(),
        "outline": profile
    }))
}

pub(super) fn commands() -> Vec<Command> {
    vec![Command {
        id: "fabric.drape_test",
        mcp: "fabric_drape_test",
        group: Group::Fabric,
        label: "Drape Test",
        description: "Simulate the Cusick drape test of BS 5058 on a fabric: a circular specimen held on a support disc hangs under its own weight until it settles. Reports the drape coefficient (shadow area beyond the disc over the area of the unsupported ring; 0 hangs straight down, 1 stays flat), the number of nodes (folds), the drop, and the outline in 5 degree bins. Uses the session solver and device; does not touch the garment or the running simulation.",
        keys: &[],
        hints: READ,
        schema,
        run,
    }]
}
