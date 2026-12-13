use std::collections::HashMap;

use glam::DVec3;

use crate::bvh::closest_on_triangle;
use crate::selfcol::SpatialHash;

const SMALL: f64 = 1.0e-9;
const SEPARATION_EPS: f64 = 1.0e-6;

#[derive(Debug, Clone, Default)]
pub struct Dat {
    pub query: f64,
    pub gamma: f64,
    reference: Vec<DVec3>,
    vt: Vec<(u32, u32)>,
    ee: Vec<(u32, u32)>,
    edges: Vec<[u32; 2]>,
    edge_of: HashMap<(u32, u32), u32>,
    pub pairs: usize,
}

fn eps_of(points: &[DVec3]) -> f64 {
    let scale = points.iter().map(|p| p.abs().max_element()).fold(1.0, f64::max);
    SEPARATION_EPS.max(4.0 * f64::EPSILON * scale)
}

fn certify(raw: DVec3, pos: &[DVec3], neg: &[DVec3]) -> Option<(DVec3, DVec3, f64)> {
    let len = raw.length();
    if len <= SMALL {
        return None;
    }
    let n = raw / len;
    let origin = neg[0];
    let pos_min = pos.iter().map(|p| n.dot(*p - origin)).fold(f64::INFINITY, f64::min);
    let mut neg_max = 0.0;
    let mut support = neg[0];
    for v in &neg[1..] {
        let d = n.dot(*v - origin);
        if d > neg_max {
            neg_max = d;
            support = *v;
        }
    }
    let gap = pos_min - neg_max;
    (gap > 0.0).then_some((n, support, gap))
}

fn certify_either(axis: DVec3, pos: &[DVec3], neg: &[DVec3]) -> Option<(DVec3, DVec3, f64)> {
    certify(axis, pos, neg).or_else(|| certify(-axis, pos, neg))
}

fn feature_cross(u: DVec3, v: DVec3) -> DVec3 {
    let (u2, v2) = (u.length_squared(), v.length_squared());
    if u2 <= SMALL * SMALL || v2 <= SMALL * SMALL {
        return DVec3::ZERO;
    }
    let c = u.cross(v);
    let c2 = c.length_squared();
    if c2 <= 1.0e-8 * u2 * v2 {
        return DVec3::ZERO;
    }
    c / c2.sqrt()
}

fn closest_on_segment(p: DVec3, a: DVec3, b: DVec3) -> DVec3 {
    let d = b - a;
    let d2 = d.length_squared();
    if d2 <= SMALL * SMALL {
        return a;
    }
    a + d * ((p - a).dot(d) / d2).clamp(0.0, 1.0)
}

fn segment_params(a0: DVec3, a1: DVec3, b0: DVec3, b1: DVec3) -> (f64, f64) {
    let (d1, d2, r) = (a1 - a0, b1 - b0, a0 - b0);
    let (a, e, f) = (d1.length_squared(), d2.length_squared(), d2.dot(r));
    if a <= SMALL * SMALL && e <= SMALL * SMALL {
        return (0.0, 0.0);
    }
    if a <= SMALL * SMALL {
        return (0.0, (f / e).clamp(0.0, 1.0));
    }
    let c = d1.dot(r);
    if e <= SMALL * SMALL {
        return ((-c / a).clamp(0.0, 1.0), 0.0);
    }
    let b = d1.dot(d2);
    let denom = a * e - b * b;
    let mut s = if denom > SMALL { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
    let mut t = (b * s + f) / e;
    if t < 0.0 {
        t = 0.0;
        s = (-c / a).clamp(0.0, 1.0);
    } else if t > 1.0 {
        t = 1.0;
        s = ((b - c) / a).clamp(0.0, 1.0);
    }
    (s, t)
}

fn vt_separator(v: DVec3, a: DVec3, b: DVec3, c: DVec3, eps: f64) -> Option<(DVec3, DVec3, f64)> {
    let pv = [v];
    let tri = [a, b, c];
    let (closest, _) = closest_on_triangle(v, a, b, c);
    let first = certify_either(v - closest, &pv, &tri);
    if let Some(found) = first {
        if found.2 >= 2.0 * eps {
            return Some(found);
        }
    }
    let mut best = first;
    let face_n = feature_cross(b - a, c - a);
    for axis in [face_n, face_n.cross(b - a), face_n.cross(c - a), face_n.cross(c - b)] {
        if let Some(found) = certify_either(axis, &pv, &tri) {
            if best.is_none_or(|b| found.2 > b.2) {
                best = Some(found);
            }
        }
    }
    best
}

fn ee_separator(a0: DVec3, a1: DVec3, b0: DVec3, b1: DVec3, eps: f64) -> Option<(DVec3, DVec3, f64)> {
    let ea = [a0, a1];
    let eb = [b0, b1];
    let (da, db) = (a1 - a0, b1 - b0);
    let (s, t) = segment_params(a0, a1, b0, b1);
    let axis0 = a0 + da * s - b0 - db * t;
    let first = certify_either(axis0, &ea, &eb);
    if let Some(found) = first {
        if found.2 >= 2.0 * eps {
            return Some(found);
        }
    }
    let mut best = first;
    let (da2, db2) = (da.length_squared(), db.length_squared());
    let axes = [
        feature_cross(db, da),
        a0 - closest_on_segment(a0, b0, b1),
        a1 - closest_on_segment(a1, b0, b1),
        closest_on_segment(b0, a0, a1) - b0,
        closest_on_segment(b1, a0, a1) - b1,
        if da2 > SMALL * SMALL { axis0 - da * (axis0.dot(da) / da2) } else { DVec3::ZERO },
        if db2 > SMALL * SMALL { axis0 - db * (axis0.dot(db) / db2) } else { DVec3::ZERO },
    ];
    for axis in axes {
        if let Some(found) = certify_either(axis, &ea, &eb) {
            if best.is_none_or(|b| found.2 > b.2) {
                best = Some(found);
            }
        }
    }
    best
}

fn division_plane(n: DVec3, support: DVec3, gap: f64, pos_approach: f64, neg_approach: f64, eps: f64) -> DVec3 {
    let mut ratio = 0.5;
    if gap >= 2.0 * eps {
        let total = pos_approach + neg_approach;
        if total > 0.0 {
            ratio = neg_approach / total;
        }
        let lo = 0.05f64.max(eps / gap);
        ratio = ratio.clamp(lo, 1.0 - lo);
    }
    support + n * (ratio * gap)
}

fn truncation(v: DVec3, dv: DVec3, n: DVec3, plane: DVec3, gamma: f64) -> f64 {
    let s0 = n.dot(v - plane);
    let s1 = s0 + n.dot(dv);
    if s0 < 0.0 {
        return if s1 >= s0 { 1.0 } else { 0.0 };
    }
    if s1 >= 0.0 {
        return 1.0;
    }
    (s0 / (s0 - s1) * gamma).clamp(0.0, 1.0)
}

impl Dat {
    pub fn new(triangles: &[[u32; 3]], query: f64, gamma: f64) -> Dat {
        let mut edge_of = HashMap::new();
        let mut edges = Vec::new();
        for t in triangles {
            for k in 0..3 {
                let (a, b) = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
                edge_of.entry((a, b)).or_insert_with(|| {
                    edges.push([a, b]);
                    edges.len() as u32 - 1
                });
            }
        }
        Dat { query, gamma, edges, edge_of, ..Dat::default() }
    }

    pub fn radius(&self) -> f64 {
        self.gamma * self.query * 0.5
    }

    pub fn detect(&mut self, x: &[DVec3], tris: &[[u32; 3]], neighbors: &[Vec<u32>], skip: &[bool]) {
        self.reference = x.to_vec();
        self.vt.clear();
        self.ee.clear();
        let longest = self.edges.iter().map(|e| (x[e[0] as usize] - x[e[1] as usize]).length()).fold(0.0, f64::max);
        let hash = SpatialHash::build(x, tris, self.query + 0.5 * longest, self.query + 0.5 * longest);
        let near = |a: u32, b: u32| a == b || neighbors[a as usize].contains(&b);
        let mut cand = Vec::new();
        for (v, p) in x.iter().enumerate() {
            if skip[v] {
                continue;
            }
            hash.query(*p, &mut cand);
            for &ti in &cand {
                let t = tris[ti as usize];
                if t.iter().any(|&w| skip[w as usize] || near(v as u32, w)) {
                    continue;
                }
                let (c, _) = closest_on_triangle(*p, x[t[0] as usize], x[t[1] as usize], x[t[2] as usize]);
                if (c - *p).length() < self.query {
                    self.vt.push((v as u32, ti));
                }
            }
        }
        for (ai, e) in self.edges.iter().enumerate() {
            if skip[e[0] as usize] || skip[e[1] as usize] {
                continue;
            }
            hash.query((x[e[0] as usize] + x[e[1] as usize]) * 0.5, &mut cand);
            for &ti in &cand {
                let t = tris[ti as usize];
                for k in 0..3 {
                    let key = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
                    let Some(&bi) = self.edge_of.get(&key) else { continue };
                    if bi as usize <= ai {
                        continue;
                    }
                    let f = self.edges[bi as usize];
                    if skip[f[0] as usize] || skip[f[1] as usize] || e.iter().any(|&a| f.iter().any(|&b| a == b || neighbors[a as usize].contains(&b))) {
                        continue;
                    }
                    let (s, u) = segment_params(x[e[0] as usize], x[e[1] as usize], x[f[0] as usize], x[f[1] as usize]);
                    let pa = x[e[0] as usize].lerp(x[e[1] as usize], s);
                    let pb = x[f[0] as usize].lerp(x[f[1] as usize], u);
                    if (pa - pb).length() < self.query {
                        self.ee.push((ai as u32, bi));
                    }
                }
            }
        }
        self.ee.sort_unstable();
        self.ee.dedup();
        self.pairs = self.vt.len() + self.ee.len();
    }

    pub fn vertex_triangle(&self) -> &[(u32, u32)] {
        &self.vt
    }

    pub fn project(&self, current: &[DVec3], proposed: &mut [DVec3], tris: &[[u32; 3]]) -> bool {
        let n = current.len();
        let d: Vec<DVec3> = (0..n).map(|i| proposed[i] - current[i]).collect();
        let mut frac = vec![1.0f64; n];
        let mut clip = |i: u32, p: DVec3, dp: DVec3, nrm: DVec3, plane: DVec3| {
            let t = truncation(p, dp, nrm, plane, self.gamma);
            if t < frac[i as usize] {
                frac[i as usize] = t;
            }
        };
        for &(v, ti) in &self.vt {
            let t = tris[ti as usize];
            let ids = [v, t[0], t[1], t[2]];
            if ids.iter().all(|&i| d[i as usize] == DVec3::ZERO) {
                continue;
            }
            let p = ids.map(|i| current[i as usize]);
            let dp = ids.map(|i| d[i as usize]);
            let eps = eps_of(&p);
            let Some((nrm, support, gap)) = vt_separator(p[0], p[1], p[2], p[3], eps) else { continue };
            let v_app = (-nrm.dot(dp[0])).max(0.0);
            let t_app = nrm.dot(dp[1]).max(nrm.dot(dp[2])).max(nrm.dot(dp[3])).max(0.0);
            let plane = division_plane(nrm, support, gap, v_app, t_app, eps);
            clip(v, p[0], dp[0], nrm, plane);
            for k in 1..4 {
                clip(ids[k], p[k], dp[k], -nrm, plane);
            }
        }
        for &(ai, bi) in &self.ee {
            let (e, f) = (self.edges[ai as usize], self.edges[bi as usize]);
            let ids = [e[0], e[1], f[0], f[1]];
            if ids.iter().all(|&i| d[i as usize] == DVec3::ZERO) {
                continue;
            }
            let p = ids.map(|i| current[i as usize]);
            let dp = ids.map(|i| d[i as usize]);
            let eps = eps_of(&p);
            let Some((nrm, support, gap)) = ee_separator(p[0], p[1], p[2], p[3], eps) else { continue };
            let a_app = (-nrm.dot(dp[0])).max(-nrm.dot(dp[1])).max(0.0);
            let b_app = nrm.dot(dp[2]).max(nrm.dot(dp[3])).max(0.0);
            let plane = division_plane(nrm, support, gap, a_app, b_app, eps);
            clip(ids[0], p[0], dp[0], nrm, plane);
            clip(ids[1], p[1], dp[1], nrm, plane);
            clip(ids[2], p[2], dp[2], -nrm, plane);
            clip(ids[3], p[3], dp[3], -nrm, plane);
        }
        let r = self.radius();
        let mut refresh = false;
        for i in 0..n {
            let point = current[i];
            let dir = d[i] * frac[i];
            let off = point - self.reference[i];
            let (a, b, c) = (dir.dot(dir), 2.0 * off.dot(dir), off.dot(off) - r * r);
            let mut budget = 1.0;
            if (off + dir).length() > r && a > 0.0 {
                let disc = (b * b - 4.0 * a * c).max(0.0).sqrt();
                let root = if b >= 0.0 { -2.0 * c / (b + disc).max(1.0e-30) } else { (-b + disc) / (2.0 * a).max(1.0e-30) };
                budget = root.clamp(0.0, 1.0);
            }
            let pos = point + dir * budget;
            proposed[i] = pos;
            if budget < 1.0 || (pos - self.reference[i]).length() >= r * (1.0 - 1.0e-6) {
                refresh = true;
            }
        }
        refresh
    }
}
