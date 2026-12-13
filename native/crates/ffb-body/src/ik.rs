use std::collections::BTreeMap;

use crate::math::*;
use crate::measure::{self, Side};
use crate::{skin, Body, Joint};

pub const HANDLES: [&str; 5] = ["hand_l", "hand_r", "foot_l", "foot_r", "head"];
const HEAD_MAX_DEGREES: f32 = 75.0;
const NECK_SHARE: f32 = 0.4;

#[derive(Debug, Clone, Copy)]
pub struct Limb {
    pub a: usize,
    pub b: usize,
    pub c: usize,
    pub side: Side,
    pub leg: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Handle {
    Limb(Limb),
    Head(usize),
}

#[derive(Debug, Clone)]
pub struct Target {
    pub handle: String,
    pub to: V3,
    pub pole: Option<V3>,
}

fn parent_of(joints: &[Joint], i: usize) -> Option<usize> {
    joints[i].parent.map(|p| p as usize).filter(|p| *p < joints.len() && *p != i)
}

fn named(joints: &[Joint], i: usize, words: &[&str]) -> bool {
    let n = joints[i].name.to_lowercase();
    words.iter().any(|w| n.contains(w))
}

pub fn leg_chains(joints: &[Joint], pos: &[V3]) -> Vec<Limb> {
    let mut out: Vec<Limb> = Vec::new();
    for i in 0..joints.len() {
        if !named(joints, i, &["foot", "ankle"]) || named(joints, i, &["toe", "end", "ball"]) {
            continue;
        }
        let Some(mut b) = parent_of(joints, i) else { continue };
        if named(joints, b, &["foot", "ankle"]) {
            let Some(p) = parent_of(joints, b) else { continue };
            b = p;
        }
        let Some(a) = parent_of(joints, b) else { continue };
        let side = measure::side_of(&joints[i].name, pos[i][0]);
        if out.iter().any(|l| l.side == side) {
            continue;
        }
        out.push(Limb { a, b, c: i, side, leg: true });
    }
    out
}

pub fn head_joint(joints: &[Joint]) -> Option<usize> {
    let depth = |mut i: usize| {
        let mut d = 0;
        while let Some(p) = parent_of(joints, i) {
            i = p;
            d += 1;
            if d > joints.len() {
                break;
            }
        }
        d
    };
    (0..joints.len()).filter(|i| named(joints, *i, &["head"]) && !named(joints, *i, &["end", "top", "nub"])).min_by_key(|i| depth(*i))
}

pub fn limbs(body: &Body) -> Vec<Limb> {
    let bind = skin::bind_frames(body);
    let mut out: Vec<Limb> = measure::arm_chains(&body.joints, &bind.pos).into_iter().map(|c| Limb { a: c.shoulder, b: c.elbow, c: c.wrist, side: c.side, leg: false }).collect();
    out.extend(leg_chains(&body.joints, &bind.pos));
    out
}

pub fn handle(body: &Body, name: &str) -> Result<Handle, String> {
    let key = name.trim().to_lowercase();
    if key == "head" {
        return head_joint(&body.joints).map(Handle::Head).ok_or_else(|| "this body has no head joint".to_string());
    }
    let (leg, side) = match key.as_str() {
        "hand_l" => (false, Side::Left),
        "hand_r" => (false, Side::Right),
        "foot_l" => (true, Side::Left),
        "foot_r" => (true, Side::Right),
        _ => {
            let i = body.joints.iter().position(|j| j.name == name).ok_or_else(|| format!("no handle or joint named {name}; the handles are hand_l, hand_r, foot_l, foot_r and head"))?;
            let b = parent_of(&body.joints, i).ok_or_else(|| format!("{name} has no parent to bend"))?;
            let a = parent_of(&body.joints, b).ok_or_else(|| format!("{name} needs two joints above it to reach"))?;
            return Ok(Handle::Limb(Limb { a, b, c: i, side: Side::Left, leg: false }));
        }
    };
    limbs(body).into_iter().find(|l| l.leg == leg && l.side == side).map(Handle::Limb).ok_or_else(|| format!("this body has no {name} chain"))
}

pub fn handles(body: &Body) -> Vec<(String, usize)> {
    HANDLES.iter().filter_map(|h| match handle(body, h) {
        Ok(Handle::Limb(l)) => Some((h.to_string(), l.c)),
        Ok(Handle::Head(i)) => Some((h.to_string(), i)),
        Err(_) => None,
    }).collect()
}

fn set_world_rot(body: &Body, pose: &mut BTreeMap<String, Q>, f: &skin::Frames, i: usize, rot: Q) {
    let j = &body.joints[i];
    let parent = parent_of(&body.joints, i).map_or(IDENTITY, |p| f.rot[p]);
    let local = qmul(qconj(qnorm(parent)), qnorm(rot));
    let delta = qnorm(qmul(qconj(qnorm(j.rest_rotation)), local));
    if (delta[3].abs() - 1.0).abs() < 1e-7 {
        pose.remove(&j.name);
    } else {
        pose.insert(j.name.clone(), delta);
    }
}

fn frames(body: &Body, pose: &BTreeMap<String, Q>) -> skin::Frames {
    skin::frames(&body.joints, Some(pose))
}

fn any_perpendicular(d: V3) -> V3 {
    let t = if d[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    normalize(cross(d, t))
}

fn default_pole(l: &Limb) -> V3 {
    if l.leg {
        [0.0, 0.0, 1.0]
    } else {
        normalize([0.0, -1.0, -0.6])
    }
}

pub fn two_bone(body: &Body, pose: &mut BTreeMap<String, Q>, l: &Limb, target: V3, pole: Option<V3>) -> f32 {
    let f = frames(body, pose);
    let (pa, pb, pc) = (f.pos[l.a], f.pos[l.b], f.pos[l.c]);
    let end_rot = f.rot[l.c];
    let l1 = length(sub(pb, pa));
    let l2 = length(sub(pc, pb));
    let lt = l1 + l2;
    let dv = sub(target, pa);
    let d = length(dv);
    if lt < 1e-6 || d < 1e-6 {
        return length(sub(pc, target));
    }
    let reach = d.min(lt * (1.0 - 1e-5)).max((l1 - l2).abs() + 1e-4);
    let dir = scale(dv, 1.0 / d);
    let x = (l1 * l1 + reach * reach - l2 * l2) / (2.0 * reach);
    let h = (l1 * l1 - x * x).max(0.0).sqrt();
    let off = |v: V3| sub(v, scale(dir, dot(v, dir)));
    let bend = off(sub(pb, pa));
    let mut perp = match pole {
        Some(p) => off(sub(p, pa)),
        None if length(bend) > 0.02 * lt => bend,
        None => off(default_pole(l)),
    };
    if length(perp) < 1e-4 * lt {
        perp = bend;
    }
    let perp = if length(perp) < 1e-7 { any_perpendicular(dir) } else { normalize(perp) };
    let b_new = add(add(pa, scale(dir, x)), scale(perp, h));
    let c_new = add(pa, scale(dir, reach));
    let old = sub(pb, pa);
    let new = sub(b_new, pa);
    if length(old) > 0.0 && length(new) > 0.0 {
        set_world_rot(body, pose, &f, l.a, qmul(qarc(old, new), f.rot[l.a]));
    }
    let f = frames(body, pose);
    let old = sub(f.pos[l.c], f.pos[l.b]);
    let new = sub(c_new, f.pos[l.b]);
    if length(old) > 0.0 && length(new) > 0.0 {
        set_world_rot(body, pose, &f, l.b, qmul(qarc(old, new), f.rot[l.b]));
    }
    let f = frames(body, pose);
    set_world_rot(body, pose, &f, l.c, end_rot);
    let f = frames(body, pose);
    length(sub(f.pos[l.c], target))
}

fn clamp_angle(q: Q, max_radians: f32) -> Q {
    let q = qnorm(if q[3] < 0.0 { [-q[0], -q[1], -q[2], -q[3]] } else { q });
    let angle = 2.0 * q[3].clamp(-1.0, 1.0).acos();
    if angle <= max_radians {
        return q;
    }
    let axis = [q[0], q[1], q[2]];
    if length(axis) < 1e-9 {
        return IDENTITY;
    }
    qaxis(normalize(axis), max_radians)
}

fn slerp_identity(q: Q, t: f32) -> Q {
    let q = qnorm(if q[3] < 0.0 { [-q[0], -q[1], -q[2], -q[3]] } else { q });
    let angle = 2.0 * q[3].clamp(-1.0, 1.0).acos();
    let axis = [q[0], q[1], q[2]];
    if length(axis) < 1e-9 {
        return IDENTITY;
    }
    qaxis(normalize(axis), angle * t)
}

pub fn look_at(body: &Body, pose: &mut BTreeMap<String, Q>, head: usize, target: V3) -> f32 {
    let bind = skin::bind_frames(body);
    let fwd_local = qrot(qconj(qnorm(bind.rot[head])), [0.0, 0.0, 1.0]);
    let neck = parent_of(&body.joints, head).filter(|p| named(&body.joints, *p, &["neck"]));
    let f = frames(body, pose);
    let cur = qrot(f.rot[head], fwd_local);
    let want = sub(target, f.pos[head]);
    if length(want) < 1e-6 {
        return 0.0;
    }
    let turn = clamp_angle(qarc(cur, want), HEAD_MAX_DEGREES.to_radians());
    if let Some(n) = neck {
        set_world_rot(body, pose, &f, n, qmul(slerp_identity(turn, NECK_SHARE), f.rot[n]));
        let f = frames(body, pose);
        let cur = qrot(f.rot[head], fwd_local);
        let rest = clamp_angle(qarc(cur, want), HEAD_MAX_DEGREES.to_radians());
        set_world_rot(body, pose, &f, head, qmul(rest, f.rot[head]));
    } else {
        set_world_rot(body, pose, &f, head, qmul(turn, f.rot[head]));
    }
    let f = frames(body, pose);
    let now = normalize(qrot(f.rot[head], fwd_local));
    dot(now, normalize(want)).clamp(-1.0, 1.0).acos().to_degrees()
}

pub fn solve(body: &Body, pose: &mut BTreeMap<String, Q>, t: &Target) -> Result<f32, String> {
    match handle(body, &t.handle)? {
        Handle::Limb(l) => Ok(two_bone(body, pose, &l, t.to, t.pole)),
        Handle::Head(h) => Ok(look_at(body, pose, h, t.to)),
    }
}

fn swap_side(name: &str) -> Vec<String> {
    const PAIRS: [(&str, &str); 10] = [("Left", "Right"), ("left", "right"), ("LEFT", "RIGHT"), (".L", ".R"), ("_L", "_R"), ("_l", "_r"), ("L_", "R_"), ("l_", "r_"), (".l", ".r"), ("-L", "-R")];
    let mut out = Vec::new();
    for (a, b) in PAIRS {
        for (from, to) in [(a, b), (b, a)] {
            if name.contains(from) {
                out.push(name.replacen(from, to, 1));
            }
        }
    }
    out
}

pub fn mirror(body: &Body, pose: &mut BTreeMap<String, Q>, from: Side) -> usize {
    let bind = skin::bind_frames(body);
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (i, j) in body.joints.iter().enumerate() {
        if measure::side_of(&j.name, bind.pos[i][0]) != from || bind.pos[i][0].abs() < 1e-3 {
            continue;
        }
        let partner = swap_side(&j.name).into_iter().find_map(|n| body.joints.iter().position(|k| k.name == n));
        if let Some(r) = partner.filter(|r| *r != i) {
            pairs.push((i, r));
        }
    }
    let rank: Vec<usize> = {
        let order = skin::order(&body.joints);
        let mut rank = vec![0; body.joints.len()];
        for (k, i) in order.into_iter().enumerate() {
            rank[i] = k;
        }
        rank
    };
    pairs.sort_by_key(|(_, r)| rank[*r]);
    for &(l, r) in &pairs {
        let f = frames(body, pose);
        let d = qmul(f.rot[l], qconj(qnorm(bind.rot[l])));
        let m = [d[0], -d[1], -d[2], d[3]];
        set_world_rot(body, pose, &f, r, qmul(m, bind.rot[r]));
    }
    pairs.len()
}
