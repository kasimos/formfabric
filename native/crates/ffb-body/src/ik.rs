use std::collections::BTreeMap;

use crate::math::*;
use crate::measure::{self, Side};
use crate::{contact, skin, Body, Joint};

const CONTACT_ROUNDS: usize = 6;
const TRACE_DONE: f32 = 2.0;
const CONTACT_WEIGHT: f32 = 50.0;
const POLE_RANK_WEIGHT: f32 = 2.0;
const ARM_POLES: [V3; 11] = [
    [0.8, -1.0, -0.1],
    [0.6, -1.0, 0.4],
    [0.3, -1.0, 0.5],
    [0.9, -0.8, 0.4],
    [1.0, -0.6, 0.0],
    [0.7, -0.6, 0.7],
    [0.4, -1.0, -0.6],
    [1.0, -0.4, 0.4],
    [1.0, -0.3, -0.5],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 0.5],
];
const LEG_POLES: [V3; 2] = [[0.4, 0.0, 1.0], [-0.3, 0.0, 1.0]];
const WRIST_POLES: usize = 7;
const WRIST_TRIES: [f32; 6] = [-25.0, 25.0, -45.0, 45.0, -rom::WRIST_FLEXION, rom::WRIST_FLEXION];

fn bend_wrist(body: &Body, pose: &mut BTreeMap<String, Q>, l: &Limb, axis_bind: V3, angle: f32) {
    let bind = skin::bind_frames(body);
    let f = frames(body, pose);
    let carry = qmul(f.rot[l.c], qconj(qnorm(bind.rot[l.c])));
    set_world_rot(body, pose, &f, l.c, qmul(qaxis(qrot(carry, axis_bind), angle), f.rot[l.c]));
}

pub const HANDLES: [&str; 5] = ["hand_l", "hand_r", "foot_l", "foot_r", "head"];
const NECK_SHARE: f32 = 0.4;

pub mod rom {
    pub const ELBOW_FLEXION: f32 = 145.0;
    pub const KNEE_FLEXION: f32 = 138.0;
    pub const SHOULDER_ELEVATION: f32 = 170.0;
    pub const SHOULDER_EXTENSION: f32 = 50.0;
    pub const SHOULDER_ADDUCTION: f32 = 30.0;
    pub const SHOULDER_ROTATION: f32 = 70.0;
    pub const WRIST_FLEXION: f32 = 60.0;
    pub const HIP_ROTATION: f32 = 40.0;
    pub const SCAPULAR_SETTING: f32 = 30.0;
    pub const SCAPULOHUMERAL_RATIO: f32 = 2.0;
    pub const HIP_FLEXION: f32 = 125.0;
    pub const HIP_EXTENSION: f32 = 17.0;
    pub const HIP_ABDUCTION: f32 = 35.0;
    pub const HIP_ADDUCTION: f32 = 20.0;
    pub const ANKLE_HOLD: f32 = 13.0;
    pub const NECK_ROTATION: f32 = 70.0;
    pub const NECK_FLEXION: f32 = 50.0;
    pub const NECK_EXTENSION: f32 = 60.0;
}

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

fn stem(name: &str) -> String {
    let n = name.to_lowercase();
    let n = n.rsplit(':').next().unwrap_or(&n).to_string();
    let mut s = n.replace("left", "").replace("right", "");
    for side in [".l", ".r", "_l", "_r", "-l", "-r"] {
        if let Some(cut) = s.strip_suffix(side) {
            s = cut.to_string();
        }
    }
    for side in ["l_", "r_"] {
        if let Some(cut) = s.strip_prefix(side) {
            s = cut.to_string();
        }
    }
    s.trim_end_matches(|c: char| c.is_ascii_digit() || c == '_' || c == '.').to_string()
}

fn run_top(joints: &[Joint], mut i: usize) -> usize {
    let s = stem(&joints[i].name);
    let mut steps = 0;
    while let Some(p) = parent_of(joints, i) {
        if stem(&joints[p].name) != s || steps > joints.len() {
            break;
        }
        i = p;
        steps += 1;
    }
    i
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
        b = run_top(joints, b);
        let Some(a) = parent_of(joints, b) else { continue };
        let a = run_top(joints, a);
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

fn side_sign(l: &Limb) -> f32 {
    if l.side == Side::Left {
        1.0
    } else {
        -1.0
    }
}

fn torso(body: &Body, f: &skin::Frames, bind: &skin::Frames, joint: usize) -> Q {
    match parent_of(&body.joints, joint) {
        Some(p) => qnorm(qmul(f.rot[p], qconj(qnorm(bind.rot[p])))),
        None => IDENTITY,
    }
}

fn girdle(body: &Body, l: &Limb) -> Option<usize> {
    if l.leg {
        return None;
    }
    parent_of(&body.joints, l.a).filter(|g| named(&body.joints, *g, &["shoulder", "clavicle"]))
}

fn signed_angle(from: V3, to: V3, axis: V3) -> f32 {
    let a = sub(from, scale(axis, dot(from, axis)));
    let b = sub(to, scale(axis, dot(to, axis)));
    if length(a) < 1e-9 || length(b) < 1e-9 {
        return 0.0;
    }
    let (a, b) = (normalize(a), normalize(b));
    dot(cross(a, b), axis).atan2(dot(a, b))
}

fn renormalize_free(v: V3, fixed: [bool; 3]) -> V3 {
    let pinned: f32 = (0..3).filter(|k| fixed[*k]).map(|k| v[k] * v[k]).sum();
    if pinned >= 1.0 {
        return normalize(v);
    }
    let free: f32 = (0..3).filter(|k| !fixed[*k]).map(|k| v[k] * v[k]).sum();
    let want = (1.0 - pinned).sqrt();
    let mut out = v;
    if free > 1e-12 {
        let k = want / free.sqrt();
        for i in 0..3 {
            if !fixed[i] {
                out[i] *= k;
            }
        }
    } else if let Some(i) = (0..3).find(|k| !fixed[*k]) {
        out[i] = if i == 1 { -want } else { want };
    }
    out
}

fn limit_upper(l: &Limb, u: V3) -> V3 {
    let s = side_sign(l);
    let [x, y, z] = u;
    if l.leg {
        let sag = z.atan2(-y).clamp(-rom::HIP_EXTENSION.to_radians(), rom::HIP_FLEXION.to_radians());
        let fr = (x * s).atan2((y * y + z * z).sqrt()).clamp(-rom::HIP_ADDUCTION.to_radians(), rom::HIP_ABDUCTION.to_radians());
        return normalize([s * fr.sin(), -fr.cos() * sag.cos(), fr.cos() * sag.sin()]);
    }
    let mut v = normalize([x, y, z]);
    let back = rom::SHOULDER_EXTENSION.to_radians().sin();
    let across = rom::SHOULDER_ADDUCTION.to_radians().sin();
    let cap = -rom::SHOULDER_ELEVATION.to_radians().cos();
    let mut fixed = [false; 3];
    for _ in 0..4 {
        if v[2] < -back - 1e-5 {
            v[2] = -back;
            fixed[2] = true;
        }
        if v[0] * s < -across - 1e-5 {
            v[0] = -across * s;
            fixed[0] = true;
        }
        if v[1] > cap + 1e-5 {
            v[1] = cap;
            fixed[1] = true;
        }
        v = renormalize_free(v, fixed);
    }
    v
}

pub fn axial_twist(world: Q, torso: Q, bind_rot: Q, u_bind: V3, u_torso: V3) -> f32 {
    let rel = qmul(qconj(torso), qmul(qnorm(world), qconj(bind_rot)));
    let tw = qmul(rel, qconj(qarc(u_bind, u_torso)));
    let s = tw[0] * u_torso[0] + tw[1] * u_torso[1] + tw[2] * u_torso[2];
    let mut a = 2.0 * s.atan2(tw[3]);
    if a > std::f32::consts::PI {
        a -= 2.0 * std::f32::consts::PI;
    } else if a < -std::f32::consts::PI {
        a += 2.0 * std::f32::consts::PI;
    }
    a
}

fn scapular_share(elevation_degrees: f32) -> f32 {
    ((elevation_degrees - rom::SCAPULAR_SETTING).max(0.0) / (rom::SCAPULOHUMERAL_RATIO + 1.0)).to_radians()
}

fn set_girdle(body: &Body, pose: &mut BTreeMap<String, Q>, bind: &skin::Frames, l: &Limb, g: usize, u_torso: V3) {
    let down = [0.0, -1.0, 0.0];
    let u0 = normalize(sub(bind.pos[l.b], bind.pos[l.a]));
    let elev = dot(u_torso, down).clamp(-1.0, 1.0).acos().to_degrees();
    let elev0 = dot(u0, down).clamp(-1.0, 1.0).acos().to_degrees();
    let turn = scapular_share(elev) - scapular_share(elev0);
    let f = frames(body, pose);
    let t = torso(body, &f, bind, g);
    let axis = qrot(t, [0.0, 0.0, side_sign(l)]);
    let rest = qmul(t, qnorm(bind.rot[g]));
    set_world_rot(body, pose, &f, g, qmul(qaxis(axis, turn), rest));
}

const SWIVELS: [f32; 11] = [0.0, 25.0, -25.0, 50.0, -50.0, 75.0, -75.0, 105.0, -105.0, 140.0, 180.0];

pub fn two_bone(body: &Body, pose: &mut BTreeMap<String, Q>, l: &Limb, target: V3, pole: Option<V3>) -> f32 {
    let start = pose.clone();
    let tries: &[f32] = if pole.is_some() { &SWIVELS[..1] } else { &SWIVELS };
    let mut best: Option<(f32, BTreeMap<String, Q>)> = None;
    for sw in tries {
        let mut trial = start.clone();
        let left = limb_pass(body, &mut trial, l, target, pole, sw.to_radians());
        if best.as_ref().is_none_or(|(b, _)| left < b - 1.0) {
            best = Some((left, trial));
        }
        if left < 0.5 {
            break;
        }
    }
    let (left, chosen) = best.unwrap_or((0.0, start));
    *pose = chosen;
    left
}

fn limb_pass(body: &Body, pose: &mut BTreeMap<String, Q>, l: &Limb, target: V3, pole: Option<V3>, swivel: f32) -> f32 {
    let bind = skin::bind_frames(body);
    let (max_flex, flex_dir) = if l.leg { (rom::KNEE_FLEXION, [0.0, 0.0, -1.0]) } else { (rom::ELBOW_FLEXION, [0.0, 0.0, 1.0]) };
    let u0 = normalize(sub(bind.pos[l.b], bind.pos[l.a]));
    let f0 = normalize(sub(bind.pos[l.c], bind.pos[l.b]));
    let hinge0 = normalize(cross(u0, sub(flex_dir, scale(u0, dot(flex_dir, u0)))));
    let hinge_local = qrot(qconj(qnorm(bind.rot[l.a])), hinge0);
    let bind_flex = signed_angle(u0, f0, hinge0).max(0.0);
    let l1 = length(sub(bind.pos[l.b], bind.pos[l.a]));
    let l2 = length(sub(bind.pos[l.c], bind.pos[l.b]));
    if l1 < 1e-6 || l2 < 1e-6 {
        return 0.0;
    }
    let end_world = frames(body, pose).rot[l.c];
    let passes = if girdle(body, l).is_some() { 2 } else { 1 };
    for _ in 0..passes {
        let f = frames(body, pose);
        let t = torso(body, &f, &bind, girdle(body, l).unwrap_or(l.a));
        let pa = f.pos[l.a];
        let dv = sub(target, pa);
        let d = length(dv);
        if d < 1e-6 {
            break;
        }
        let interior_min = std::f32::consts::PI - max_flex.to_radians();
        let d_min = (l1 * l1 + l2 * l2 - 2.0 * l1 * l2 * interior_min.cos()).max(0.0).sqrt();
        let reach = d.clamp(d_min + 1e-4, (l1 + l2) * (1.0 - 1e-5));
        let dir = scale(dv, 1.0 / d);
        let x = (l1 * l1 + reach * reach - l2 * l2) / (2.0 * reach);
        let h = (l1 * l1 - x * x).max(0.0).sqrt();
        let s = side_sign(l);
        let natural = if l.leg { qrot(t, [0.0, 0.0, 1.0]) } else { qrot(t, normalize([0.35 * s, -1.0, -0.15])) };
        let want = pole.map_or(natural, |p| sub(p, pa));
        let mut perp = sub(want, scale(dir, dot(want, dir)));
        if length(perp) < 1e-4 {
            let alt = if l.leg { qrot(t, [0.0, -1.0, 0.0]) } else { qrot(t, [0.0, 0.0, -1.0]) };
            perp = sub(alt, scale(dir, dot(alt, dir)));
        }
        let perp = if length(perp) < 1e-7 { any_perpendicular(dir) } else { normalize(perp) };
        let perp = qrot(qaxis(dir, swivel), perp);
        let b_want = add(add(pa, scale(dir, x)), scale(perp, h));
        let u_torso = limit_upper(l, qrot(qconj(t), normalize(sub(b_want, pa))));
        if let Some(g) = girdle(body, l) {
            set_girdle(body, pose, &bind, l, g, u_torso);
        }
        let f = frames(body, pose);
        let pa = f.pos[l.a];
        let u = qrot(t, u_torso);
        let b_new = add(pa, scale(u, l1));
        let to_target = sub(target, b_new);
        let fdir = if length(to_target) > 1e-6 { normalize(to_target) } else { u };
        let u_cur = normalize(sub(f.pos[l.b], pa));
        let mut wa = qmul(qarc(u_cur, u), f.rot[l.a]);
        let hinge_now = qrot(wa, hinge_local);
        let plane = cross(u, fdir);
        if length(plane) > 1e-3 {
            wa = qmul(qaxis(u, signed_angle(hinge_now, normalize(plane), u)), wa);
        }
        let spin = axial_twist(wa, t, qnorm(bind.rot[l.a]), u0, u_torso);
        let lim = if l.leg { rom::HIP_ROTATION } else { rom::SHOULDER_ROTATION }.to_radians();
        if spin.abs() > lim {
            wa = qmul(qaxis(u, spin.clamp(-lim, lim) - spin), wa);
        }
        set_world_rot(body, pose, &f, l.a, qnorm(wa));
        let f = frames(body, pose);
        let hinge = qrot(f.rot[l.a], hinge_local);
        let jb = &body.joints[l.b];
        let base = qmul(f.rot[l.a], qnorm(jb.rest_rotation));
        let fore_base = normalize(qrot(base, body.joints[l.c].rest));
        let (lo, hi) = (-bind_flex, max_flex.to_radians() - bind_flex);
        let mut flex = signed_angle(fore_base, fdir, hinge).clamp(lo, hi);
        let span = |pose: &mut BTreeMap<String, Q>, angle: f32| -> f32 {
            set_world_rot(body, pose, &f, l.b, qmul(qaxis(hinge, angle), base));
            let g = frames(body, pose);
            length(sub(g.pos[l.c], g.pos[l.a]))
        };
        let want = length(sub(target, pa));
        for _ in 0..4 {
            let d0 = span(pose, flex);
            let slope = (span(pose, flex + 1e-3) - d0) / 1e-3;
            if slope.abs() < 1e-6 || (d0 - want).abs() < 0.05 {
                break;
            }
            flex = (flex - (d0 - want) / slope).clamp(lo, hi);
        }
        span(pose, flex);
        let f = frames(body, pose);
        let now = sub(f.pos[l.c], f.pos[l.a]);
        let goal = sub(target, f.pos[l.a]);
        if length(now) > 1e-6 && length(goal) > 1e-6 {
            let swing = qarc(now, goal);
            let swung = normalize(qrot(qconj(t), qrot(swing, u)));
            if dot(swung, limit_upper(l, swung)) > 0.9999 {
                set_world_rot(body, pose, &f, l.a, qmul(swing, f.rot[l.a]));
            }
        }
    }
    if l.leg {
        let f = frames(body, pose);
        let follow = qmul(f.rot[l.b], qnorm(body.joints[l.c].rest_rotation));
        let keep = qmul(qconj(follow), end_world);
        let held = clamp_angle(keep, rom::ANKLE_HOLD.to_radians());
        set_world_rot(body, pose, &f, l.c, qmul(follow, held));
    }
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

fn turn_of(yaw: f32, pitch: f32) -> Q {
    qmul(qaxis([0.0, 1.0, 0.0], yaw), qaxis([1.0, 0.0, 0.0], -pitch))
}

pub fn look_at(body: &Body, pose: &mut BTreeMap<String, Q>, head: usize, target: V3) -> f32 {
    let bind = skin::bind_frames(body);
    let fwd_local = qrot(qconj(qnorm(bind.rot[head])), [0.0, 0.0, 1.0]);
    let neck = parent_of(&body.joints, head).filter(|p| named(&body.joints, *p, &["neck"]));
    let root = neck.unwrap_or(head);
    let f = frames(body, pose);
    let want = sub(target, f.pos[head]);
    if length(want) < 1e-6 {
        return 0.0;
    }
    let t = torso(body, &f, &bind, root);
    let w = normalize(qrot(qconj(t), want));
    let yaw = w[0].atan2(w[2]).clamp(-rom::NECK_ROTATION.to_radians(), rom::NECK_ROTATION.to_radians());
    let pitch = w[1].atan2((w[0] * w[0] + w[2] * w[2]).sqrt()).clamp(-rom::NECK_FLEXION.to_radians(), rom::NECK_EXTENSION.to_radians());
    if let Some(n) = neck {
        let part = turn_of(yaw * NECK_SHARE, pitch * NECK_SHARE);
        set_world_rot(body, pose, &f, n, qmul(t, qmul(part, qnorm(bind.rot[n]))));
    }
    let f = frames(body, pose);
    set_world_rot(body, pose, &f, head, qmul(t, qmul(turn_of(yaw, pitch), qnorm(bind.rot[head]))));
    let f = frames(body, pose);
    let now = normalize(qrot(f.rot[head], fwd_local));
    dot(now, normalize(want)).clamp(-1.0, 1.0).acos().to_degrees()
}

pub fn reach_with_contact(body: &Body, pose: &mut BTreeMap<String, Q>, l: &Limb, target: V3, pole: Option<V3>) -> f32 {
    let start = pose.clone();
    let own = girdle(body, l).unwrap_or(l.a);
    let parts = contact::parts(body, l.b, own);
    let scene = contact::Scene::new(body, &start, &parts);
    let allowed = scene.depth(&start).depth + contact::TOLERANCE;
    let bind = skin::bind_frames(body);
    let wrist = if l.leg { None } else { contact::hand_flex_axis(body, l.c) };
    let t = torso(body, &frames(body, &start), &bind, own);
    let pa = frames(body, &start).pos[l.a];
    let s = side_sign(l);
    let poles: Vec<Option<V3>> = match pole {
        Some(p) => vec![Some(p)],
        None => std::iter::once(None)
            .chain(if l.leg { &LEG_POLES[..] } else { &ARM_POLES[..] }.iter().map(|v| Some(add(pa, scale(qrot(t, normalize([v[0] * s, v[1], v[2]])), 400.0)))))
            .collect(),
    };
    let attempt = |goal: V3| -> (BTreeMap<String, Q>, contact::Push) {
        let mut chosen: Option<(f32, BTreeMap<String, Q>, contact::Push)> = None;
        for (rank, pl) in poles.iter().enumerate() {
            let mut trial = start.clone();
            let left = limb_pass(body, &mut trial, l, goal, *pl, 0.0);
            let mut push = scene.depth(&trial);
            if let Some(axis) = wrist.filter(|_| push.depth > allowed && left < 0.5 && rank < WRIST_POLES) {
                for angle in WRIST_TRIES {
                    let mut bent = trial.clone();
                    bend_wrist(body, &mut bent, l, axis, angle.to_radians());
                    let p = scene.depth(&bent);
                    if p.depth <= allowed {
                        trial = bent;
                        push = p;
                        break;
                    }
                }
            }
            let excess = (push.depth - allowed).max(0.0);
            let score = left + CONTACT_WEIGHT * excess + POLE_RANK_WEIGHT * rank as f32;
            let clean = left < 0.5 && excess == 0.0;
            if chosen.as_ref().is_none_or(|(s, _, _)| score < *s) {
                chosen = Some((score, trial, push));
            }
            if clean {
                break;
            }
        }
        let (_, trial, push) = chosen.unwrap_or((0.0, start.clone(), contact::Push { depth: 0.0, normal: [0.0; 3], count: 0 }));
        (trial, push)
    };
    let (whole, push) = attempt(target);
    if push.depth <= allowed {
        *pose = whole;
        return length(sub(frames(body, pose).pos[l.c], target));
    }
    let from = frames(body, &start).pos[l.c];
    let mut kept = start.clone();
    let stop = |a: V3, b: V3, kept: &mut BTreeMap<String, Q>| -> (V3, V3) {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        let mut normal = normalize(sub(a, b));
        for _ in 0..CONTACT_ROUNDS {
            let mid = 0.5 * (lo + hi);
            let (trial, p) = attempt(add(a, scale(sub(b, a), mid)));
            if p.depth <= allowed {
                lo = mid;
                *kept = trial;
            } else {
                hi = mid;
                if p.count > 0 {
                    normal = p.normal;
                }
            }
        }
        (add(a, scale(sub(b, a), lo)), normal)
    };
    let (at, n) = stop(from, target, &mut kept);
    let rest = sub(target, at);
    let into = dot(rest, n);
    let slide = if into < 0.0 { sub(rest, scale(n, into)) } else { rest };
    if length(slide) > TRACE_DONE {
        let (trial, p) = attempt(add(at, slide));
        if p.depth <= allowed {
            kept = trial;
        } else {
            stop(at, add(at, slide), &mut kept);
        }
    }
    *pose = kept;
    length(sub(frames(body, pose).pos[l.c], target))
}

pub fn solve(body: &Body, pose: &mut BTreeMap<String, Q>, t: &Target) -> Result<f32, String> {
    match handle(body, &t.handle)? {
        Handle::Limb(l) => Ok(reach_with_contact(body, pose, &l, t.to, t.pole)),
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
