use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use crate::math::*;
use crate::{skin, Body, Joint};

const CELL: f32 = 45.0;
const NEAR: f32 = 45.0;
pub const TOLERANCE: f32 = 0.5;

pub struct Parts {
    pub moving: Vec<u32>,
    pub obstacle: Vec<u32>,
    pub triangles: Vec<u32>,
}

pub struct Push {
    pub depth: f32,
    pub normal: V3,
    pub count: usize,
}

fn under(joints: &[Joint], mut j: usize, root: usize) -> bool {
    for _ in 0..=joints.len() {
        if j == root {
            return true;
        }
        match joints[j].parent.map(|p| p as usize).filter(|p| *p < joints.len() && *p != j) {
            Some(p) => j = p,
            None => return false,
        }
    }
    false
}

fn dominant(w: &[(u16, f32); 4]) -> Option<usize> {
    w.iter().filter(|(_, x)| *x > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(j, _)| *j as usize)
}

pub fn parts(body: &Body, moving_root: usize, own_root: usize) -> Parts {
    let mut moving = Vec::new();
    let mut obstacle = Vec::new();
    for (i, w) in body.weights.iter().enumerate() {
        let Some(j) = dominant(w).filter(|j| *j < body.joints.len()) else { continue };
        let touches_own = w.iter().any(|(k, x)| *x > 0.05 && (*k as usize) < body.joints.len() && under(&body.joints, *k as usize, own_root));
        if under(&body.joints, j, moving_root) {
            moving.push(i as u32);
        } else if !touches_own {
            obstacle.push(i as u32);
        }
    }
    let mut is_obstacle = vec![false; body.positions.len()];
    for &i in &obstacle {
        is_obstacle[i as usize] = true;
    }
    let triangles = (0..body.triangles.len() as u32).filter(|ti| body.triangles[*ti as usize].iter().all(|v| (*v as usize) < is_obstacle.len() && is_obstacle[*v as usize])).collect();
    Parts { moving, obstacle, triangles }
}

pub fn hand_flex_axis(body: &Body, end: usize) -> Option<V3> {
    let bind = skin::bind_frames(body);
    let origin = bind.pos[end];
    let pts: Vec<V3> = body
        .weights
        .iter()
        .zip(&body.positions)
        .filter(|(w, _)| dominant(w).is_some_and(|j| j < body.joints.len() && j != end && under(&body.joints, j, end)))
        .map(|(_, p)| sub(*p, origin))
        .collect();
    if pts.len() < 12 {
        return None;
    }
    let n = pts.len() as f32;
    let mean = scale(pts.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / n);
    let fingers = normalize(mean);
    let mut c = [[0.0f32; 3]; 3];
    for p in &pts {
        let d = sub(*p, mean);
        for (i, row) in c.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell += d[i] * d[j] / n;
            }
        }
    }
    let trace = c[0][0] + c[1][1] + c[2][2];
    let seed = if fingers[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let mut v = normalize(cross(fingers, seed));
    for _ in 0..60 {
        let mv = [c[0][0] * v[0] + c[0][1] * v[1] + c[0][2] * v[2], c[1][0] * v[0] + c[1][1] * v[1] + c[1][2] * v[2], c[2][0] * v[0] + c[2][1] * v[1] + c[2][2] * v[2]];
        let w = sub(scale(v, trace), mv);
        let w = sub(w, scale(fingers, dot(w, fingers)));
        if length(w) < 1e-9 {
            break;
        }
        v = normalize(w);
    }
    Some(normalize(cross(v, fingers)))
}

fn key(p: V3) -> (i32, i32, i32) {
    ((p[0] / CELL).floor() as i32, (p[1] / CELL).floor() as i32, (p[2] / CELL).floor() as i32)
}

fn closest_on_triangle(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return add(b, scale(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

pub struct Scene<'a> {
    body: &'a Body,
    parts: &'a Parts,
    pos: Vec<V3>,
    grid: HashMap<(i32, i32, i32), Vec<u32>>,
    stamp: RefCell<Vec<u32>>,
}

impl<'a> Scene<'a> {
    pub fn new(body: &'a Body, pose: &BTreeMap<String, Q>, parts: &'a Parts) -> Scene<'a> {
        let pos = skin::posed_with(body, pose);
        let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
        for &ti in &parts.triangles {
            let t = body.triangles[ti as usize];
            let (a, b, c) = (pos[t[0] as usize], pos[t[1] as usize], pos[t[2] as usize]);
            let lo = [a[0].min(b[0]).min(c[0]), a[1].min(b[1]).min(c[1]), a[2].min(b[2]).min(c[2])];
            let hi = [a[0].max(b[0]).max(c[0]), a[1].max(b[1]).max(c[1]), a[2].max(b[2]).max(c[2])];
            let (k0, k1) = (key(lo), key(hi));
            for x in k0.0..=k1.0 {
                for y in k0.1..=k1.1 {
                    for z in k0.2..=k1.2 {
                        grid.entry((x, y, z)).or_default().push(ti);
                    }
                }
            }
        }
        Scene { body, parts, pos, grid, stamp: RefCell::new(vec![u32::MAX; body.triangles.len()]) }
    }

    pub fn depth(&self, pose: &BTreeMap<String, Q>) -> Push {
        let moving = skin::posed_subset(self.body, pose, Some(&self.parts.moving));
        let mut stamp = self.stamp.borrow_mut();
        stamp.fill(u32::MAX);
        let mut out = Push { depth: 0.0, normal: [0.0; 3], count: 0 };
        let mut sum = [0.0f32; 3];
        for (round, p) in moving.iter().enumerate() {
            let round = round as u32;
            let (cx, cy, cz) = key(*p);
            let mut best: Option<(f32, f32, V3)> = None;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let Some(list) = self.grid.get(&(cx + dx, cy + dy, cz + dz)) else { continue };
                        for &ti in list {
                            if stamp[ti as usize] == round {
                                continue;
                            }
                            stamp[ti as usize] = round;
                            let t = self.body.triangles[ti as usize];
                            let (a, b, c) = (self.pos[t[0] as usize], self.pos[t[1] as usize], self.pos[t[2] as usize]);
                            let q = closest_on_triangle(*p, a, b, c);
                            let d = length(sub(*p, q));
                            if d < NEAR && best.is_none_or(|(bd, _, _)| d < bd) {
                                let n = normalize(cross(sub(b, a), sub(c, a)));
                                best = Some((d, dot(sub(*p, q), n), n));
                            }
                        }
                    }
                }
            }
            let Some((_, signed, n)) = best else { continue };
            if signed < 0.0 {
                out.count += 1;
                sum = add(sum, scale(n, -signed));
                out.depth = out.depth.max(-signed);
            }
        }
        if out.count > 0 && length(sum) > 1e-9 {
            out.normal = normalize(sum);
        }
        out
    }
}
