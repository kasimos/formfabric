use std::collections::HashMap;

use glam::DVec3;

use crate::collide::{resolve, Contact};
use crate::solver::Solver;

const CELL: f64 = 25.0;
const REACH: f64 = 30.0;
const STEP_CAP: f64 = 8.0;
const PASSES: usize = 2;
const CLEAR_MM: f64 = 1.0;

fn cell(p: DVec3) -> (i32, i32, i32) {
    ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32, (p.z / CELL).floor() as i32)
}

fn hit(o: DVec3, d: DVec3, a: DVec3, b: DVec3, c: DVec3) -> Option<(f64, [f64; 3])> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1.0e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let s = o - a;
    let u = s.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some((e2.dot(q) * inv, [1.0 - u - v, u, v]))
}

impl Solver {
    pub(crate) fn push_faces(&mut self, pre: &[DVec3]) {
        let offset = self.params.skin_offset.max(0.0) as f64;
        let lift = offset.min(CLEAR_MM);
        let tris = &self.model.triangles;
        if tris.is_empty() || !self.colliders.iter().any(|c| c.surface_points().is_some()) {
            return;
        }
        let n = self.x.len();
        let mut sum = vec![DVec3::ZERO; n];
        let mut count = vec![0u32; n];
        let mut normal = vec![DVec3::ZERO; n];
        for _ in 0..PASSES {
            let (mut lo, mut hi) = (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN));
            for p in &self.x {
                lo = lo.min(*p);
                hi = hi.max(*p);
            }
            lo -= DVec3::splat(REACH);
            hi += DVec3::splat(REACH);
            let mut grid: HashMap<(i32, i32, i32), Vec<u32>> = HashMap::new();
            for (k, t) in tris.iter().enumerate() {
                let (a, b, c) = (self.x[t[0] as usize], self.x[t[1] as usize], self.x[t[2] as usize]);
                let (l, h) = (cell(a.min(b).min(c) - DVec3::splat(REACH)), cell(a.max(b).max(c) + DVec3::splat(REACH)));
                for i in l.0..=h.0 {
                    for j in l.1..=h.1 {
                        for m in l.2..=h.2 {
                            grid.entry((i, j, m)).or_default().push(k as u32);
                        }
                    }
                }
            }
            let mut moved = false;
            for col in &self.colliders {
                let Some((points, normals)) = col.surface_points() else { continue };
                for (p, nb) in points.iter().zip(normals) {
                    if p.cmplt(lo).any() || p.cmpgt(hi).any() || nb.length_squared() < 0.5 {
                        continue;
                    }
                    let Some(list) = grid.get(&cell(*p)) else { continue };
                    let mut best: Option<(f64, u32, [f64; 3])> = None;
                    for &k in list {
                        let t = tris[k as usize];
                        let (a, b, c) = (self.x[t[0] as usize], self.x[t[1] as usize], self.x[t[2] as usize]);
                        let Some((s, w)) = hit(*p, *nb, a, b, c) else { continue };
                        if s < -REACH || s >= 0.0 {
                            continue;
                        }
                        if best.is_none_or(|q| s > q.0) {
                            best = Some((s, k, w));
                        }
                    }
                    let Some((s, k, w)) = best else { continue };
                    if s < -offset {
                        let at = *p + *nb * s;
                        let inside = self.colliders.iter().any(|c| c.signed_distance(at, REACH * 2.0).is_some_and(|(d, _)| d < 0.0));
                        if !inside {
                            continue;
                        }
                    }
                    let t = tris[k as usize];
                    let free: f64 = (0..3).filter(|i| !self.pinned[t[*i] as usize]).map(|i| w[i] * w[i]).sum();
                    if free < 1.0e-6 {
                        continue;
                    }
                    let depth = (lift - s).min(STEP_CAP);
                    for i in 0..3 {
                        let v = t[i] as usize;
                        if self.pinned[v] {
                            continue;
                        }
                        sum[v] += *nb * (depth * w[i] / free);
                        count[v] += 1;
                        normal[v] += *nb;
                    }
                    moved = true;
                }
            }
            if !moved {
                break;
            }
            for v in 0..n {
                if count[v] > 0 {
                    sum[v] /= count[v] as f64;
                }
            }
            for l in &self.model.links {
                let k = (0..l.n).max_by(|a, b| sum[l.v[*a] as usize].length_squared().total_cmp(&sum[l.v[*b] as usize].length_squared())).unwrap_or(0);
                let d = sum[l.v[k] as usize];
                let len = d.length();
                if len < 1.0e-9 {
                    continue;
                }
                let dir = d / len;
                for j in 0..l.n {
                    let v = l.v[j] as usize;
                    if self.pinned[v] {
                        continue;
                    }
                    let along = sum[v].dot(dir);
                    if along < len {
                        sum[v] += dir * (len - along);
                        count[v] = count[v].max(1);
                    }
                }
            }
            for v in 0..n {
                if count[v] > 0 {
                    self.x[v] = resolve(&self.colliders, self.x[v] + sum[v], offset).0;
                    sum[v] = DVec3::ZERO;
                    count[v] = 0;
                }
            }
        }
        for (v, nv) in normal.iter().enumerate() {
            let l = nv.length();
            if l > 1.0e-9 && self.contact[v].is_none() && v < pre.len() {
                self.contact[v] = Some(Contact { normal: *nv / l, depth: 0.0 });
            }
        }
    }
}
