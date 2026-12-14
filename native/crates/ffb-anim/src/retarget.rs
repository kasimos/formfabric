use std::collections::BTreeMap;

use ffb_body::math::*;
use ffb_body::{skin, Joint};
use serde_json::{json, Value};

use crate::clip::{world, Clip};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootMode {
    Keep,
    InPlace,
    Off,
}

impl RootMode {
    pub fn name(self) -> &'static str {
        match self {
            RootMode::Keep => "keep",
            RootMode::InPlace => "inplace",
            RootMode::Off => "off",
        }
    }

    pub fn parse(s: &str) -> Option<RootMode> {
        match s.trim().to_lowercase().as_str() {
            "keep" | "full" => Some(RootMode::Keep),
            "inplace" | "in_place" | "in-place" => Some(RootMode::InPlace),
            "off" | "none" => Some(RootMode::Off),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub map: BTreeMap<String, String>,
    pub root: RootMode,
    pub scale: Option<f32>,
    pub looped: bool,
    pub align: bool,
    pub posture: BTreeMap<String, Q>,
}

impl Default for Options {
    fn default() -> Self {
        Options { map: BTreeMap::new(), root: RootMode::InPlace, scale: None, looped: false, align: true, posture: BTreeMap::new() }
    }
}

impl Options {
    pub fn from_json(v: &Value) -> Result<Options, String> {
        let mut o = Options::default();
        if v.is_null() {
            return Ok(o);
        }
        let m = v.as_object().ok_or("retarget must be an object")?;
        for (k, x) in m {
            match k.as_str() {
                "map" => {
                    let map = x.as_object().ok_or("retarget.map must map source joint names to body joint names")?;
                    for (a, b) in map {
                        o.map.insert(a.clone(), b.as_str().ok_or("retarget.map values must be joint names")?.to_string());
                    }
                }
                "root" => o.root = x.as_str().and_then(RootMode::parse).ok_or("retarget.root must be keep, inplace or off")?,
                "scale" => {
                    if !x.is_null() {
                        let s = x.as_f64().ok_or("retarget.scale must be a number")?;
                        if !(s.is_finite() && s > 0.0 && s < 100.0) {
                            return Err("retarget.scale must be between 0 and 100".into());
                        }
                        o.scale = Some(s as f32);
                    }
                }
                "loop" => o.looped = x.as_bool().ok_or("retarget.loop must be true or false")?,
                "align" => o.align = x.as_bool().ok_or("retarget.align must be true or false")?,
                "posture" => {
                    if !x.is_null() {
                        let map = x.as_object().ok_or("retarget.posture must map body joint names to rotations")?;
                        for (name, q) in map {
                            let v: Vec<f32> = q.as_array().map(|a| a.iter().filter_map(Value::as_f64).map(|f| f as f32).collect()).unwrap_or_default();
                            if v.len() != 4 || v.iter().any(|f| !f.is_finite()) {
                                return Err("retarget.posture values must be [x, y, z, w] rotations".into());
                            }
                            o.posture.insert(name.clone(), qnorm([v[0], v[1], v[2], v[3]]));
                        }
                    }
                }
                other => return Err(format!("retarget has no option {other}")),
            }
        }
        Ok(o)
    }

    pub fn to_json(&self) -> Value {
        json!({"map": self.map, "root": self.root.name(), "scale": self.scale, "loop": self.looped, "align": self.align, "posture": self.posture})
    }
}

struct Canon {
    side: char,
    key: &'static str,
}

fn strip_prefix(name: &str) -> String {
    let lower = name.to_lowercase();
    let lower = lower.rsplit(':').next().unwrap_or(&lower).to_string();
    for p in ["bip01 ", "bip001 ", "bip01_", "cc_base_", "mixamorig_", "mixamorig", "def-", "def_", "j_bip_c_", "j_bip_"] {
        if let Some(rest) = lower.strip_prefix(p) {
            return rest.to_string();
        }
    }
    lower
}

fn canon(name: &str) -> Option<Canon> {
    let s = strip_prefix(name);
    let (side, core) = if let Some(r) = s.strip_prefix("left") {
        ('L', r.to_string())
    } else if let Some(r) = s.strip_prefix("right") {
        ('R', r.to_string())
    } else if let Some(r) = s.strip_prefix("l_").or_else(|| s.strip_prefix("l ")).or_else(|| s.strip_prefix("l.")) {
        ('L', r.to_string())
    } else if let Some(r) = s.strip_prefix("r_").or_else(|| s.strip_prefix("r ")).or_else(|| s.strip_prefix("r.")) {
        ('R', r.to_string())
    } else if let Some(r) = s.strip_suffix(".l").or_else(|| s.strip_suffix("_l")).or_else(|| s.strip_suffix("-l")).or_else(|| s.strip_suffix(" l")) {
        ('L', r.to_string())
    } else if let Some(r) = s.strip_suffix(".r").or_else(|| s.strip_suffix("_r")).or_else(|| s.strip_suffix("-r")).or_else(|| s.strip_suffix(" r")) {
        ('R', r.to_string())
    } else {
        ('C', s)
    };
    let core: String = core.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let key = match (side, core.as_str()) {
        ('C', "hips" | "hip" | "pelvis" | "root" | "cog" | "center") => "hips",
        ('C', "spine" | "lowerback" | "spine0") => "spine",
        ('C', "spine1" | "chest") => "spine1",
        ('C', "spine2" | "upperchest" | "spine3" | "upperback") => "spine2",
        ('C', "neck" | "neck1" | "neck01") => "neck",
        ('C', "head") => "head",
        ('L' | 'R', "shoulder" | "clavicle" | "collar" | "shoulder01") => "shoulder",
        ('L' | 'R', "arm" | "upperarm" | "uparm" | "upperarm01") => "arm",
        ('L' | 'R', "forearm" | "lowerarm" | "loarm" | "lowerarm01") => "forearm",
        ('L' | 'R', "hand" | "wrist") => "hand",
        ('L' | 'R', "upleg" | "upperleg" | "thigh" | "femur" | "upperleg01") => "thigh",
        ('L' | 'R', "leg" | "lowerleg" | "calf" | "shin" | "lowerleg01") => "calf",
        ('L' | 'R', "foot" | "ankle") => "foot",
        _ => return None,
    };
    Some(Canon { side, key })
}

fn mpfb_name(c: &Canon) -> Option<String> {
    let side = |base: &str| format!("{base}.{}", c.side);
    Some(match c.key {
        "hips" => "root".to_string(),
        "spine" => "spine05".to_string(),
        "spine1" => "spine03".to_string(),
        "spine2" => "spine01".to_string(),
        "neck" => "neck01".to_string(),
        "head" => "head".to_string(),
        "shoulder" => side("clavicle"),
        "arm" => side("upperarm01"),
        "forearm" => side("lowerarm01"),
        "hand" => side("wrist"),
        "thigh" => side("upperleg01"),
        "calf" => side("lowerleg01"),
        "foot" => side("foot"),
        _ => return None,
    })
}

pub fn build_map(clip: &Clip, joints: &[Joint], overrides: &BTreeMap<String, String>) -> Vec<(usize, usize)> {
    let mut by_name: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, j) in joints.iter().enumerate() {
        by_name.insert(j.name.as_str(), i);
    }
    let mut by_canon: BTreeMap<(char, &'static str), usize> = BTreeMap::new();
    for (i, j) in joints.iter().enumerate() {
        if let Some(c) = canon(&j.name) {
            by_canon.entry((c.side, c.key)).or_insert(i);
        }
    }
    let mut used = vec![false; joints.len()];
    let mut out: Vec<(usize, usize)> = Vec::new();
    let take = |s: usize, t: usize, out: &mut Vec<(usize, usize)>, used: &mut Vec<bool>| {
        if !used[t] {
            used[t] = true;
            out.push((s, t));
        }
    };
    for (s, cj) in clip.joints.iter().enumerate() {
        if let Some(target) = overrides.get(&cj.name) {
            if let Some(t) = by_name.get(target.as_str()) {
                take(s, *t, &mut out, &mut used);
            }
        }
    }
    let done = |out: &Vec<(usize, usize)>, s: usize| out.iter().any(|p| p.0 == s);
    for (s, cj) in clip.joints.iter().enumerate() {
        if done(&out, s) {
            continue;
        }
        if let Some(t) = by_name.get(cj.name.as_str()) {
            take(s, *t, &mut out, &mut used);
        }
    }
    for (s, cj) in clip.joints.iter().enumerate() {
        if done(&out, s) {
            continue;
        }
        let Some(c) = canon(&cj.name) else { continue };
        let named = mpfb_name(&c).and_then(|n| by_name.get(n.as_str()).copied());
        let t = named.or_else(|| by_canon.get(&(c.side, c.key)).copied());
        if let Some(t) = t {
            take(s, t, &mut out, &mut used);
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct Retargeter {
    pairs: Vec<(usize, usize)>,
    z: Vec<Q>,
    src_of: Vec<Option<usize>>,
    tgt_rest_rot: Vec<Q>,
    tgt_local: Vec<Q>,
    parent: Vec<Option<usize>>,
    order: Vec<usize>,
    names: Vec<String>,
    hips: Option<usize>,
    ratio: f32,
    root: RootMode,
    looped: bool,
    src_rest_rot: Vec<Q>,
    first: Option<V3>,
    bone: Vec<Option<V3>>,
    posture: Vec<Q>,
    kind: Vec<Kind>,
    arm_of: Vec<Option<usize>>,
    legs: Vec<[usize; 3]>,
    off_local: Vec<V3>,
    bind_pos: Vec<V3>,
    feet: Vec<(usize, usize)>,
    src_floor: Vec<f32>,
    knee_off: Vec<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    World,
    Inherit,
    Clavicle,
}

/// Clavicle elevation per degree of humeral elevation: about 6 degrees at rest to
/// 17 at full elevation (Ludewig et al. 2009, J Bone Joint Surg Am 91(2):378).
const CLAVICLE_PER_DEG: f32 = 0.065;

const POSTURE_SAMPLES: usize = 16;
const POSTURE_MIN_DEG: f32 = 10.0;
const POSTURE_MIN_TAKES: usize = 3;
const TWIST_DEPTH: usize = 2;
/// A source whose knees never straighten past this in any take (a crouched character).
const KNEE_MIN_DEG: f32 = 25.0;

fn posture_joint(name: &str, root: bool) -> bool {
    !root && canon(name).is_some_and(|c| matches!(c.key, "spine" | "spine1" | "spine2" | "neck" | "head"))
}

#[derive(Debug, Clone, Default)]
pub struct Posed {
    pub rotations: BTreeMap<String, Q>,
    pub offset: V3,
}

fn direction(from: V3, to: V3) -> Option<V3> {
    let d = sub(to, from);
    let l = length(d);
    (l > 1e-4).then(|| scale(d, 1.0 / l))
}

impl Retargeter {
    pub fn new(clip: &Clip, joints: &[Joint], options: &Options) -> Result<Retargeter, String> {
        if joints.is_empty() {
            return Err("this body has no skeleton to receive a motion".into());
        }
        let pairs = build_map(clip, joints, &options.map);
        if pairs.len() < 4 {
            let names: Vec<&str> = clip.joints.iter().take(12).map(|j| j.name.as_str()).collect();
            return Err(format!("only {} motion joints map onto this body; the motion has {} joints, for example {}. Give retarget.map from motion joint names to body joint names", pairs.len(), clip.joints.len(), names.join(", ")));
        }
        let n = joints.len();
        let rest = clip.rest();
        let (src_wp, src_wr) = world(&clip.joints, &rest.rot, &rest.pos);
        let bind = skin::bind_frames(&ffb_body::Body { joints: joints.to_vec(), ..ffb_body::Body::default() });
        let mut src_of = vec![None; n];
        let mut tgt_of = vec![None; clip.joints.len()];
        for (s, t) in &pairs {
            src_of[*t] = Some(*s);
            tgt_of[*s] = Some(*t);
        }
        let mut children: Vec<Vec<usize>> = vec![Vec::new(); clip.joints.len()];
        for (i, j) in clip.joints.iter().enumerate() {
            if let Some(p) = j.parent {
                children[p].push(i);
            }
        }
        fn first_mapped(s: usize, children: &[Vec<usize>], tgt_of: &[Option<usize>], out: &mut Vec<usize>) {
            for c in &children[s] {
                if tgt_of[*c].is_some() {
                    out.push(*c);
                } else {
                    first_mapped(*c, children, tgt_of, out);
                }
            }
        }
        let mut z = vec![IDENTITY; n];
        let mut z_done = vec![false; n];
        let tparent: Vec<Option<usize>> = joints.iter().map(|j| j.parent.map(|p| p as usize).filter(|p| *p < n)).collect();
        let order = skin::order(joints);
        if options.align {
            for t in &order {
                let Some(s) = src_of[*t] else { continue };
                let mut kids = Vec::new();
                first_mapped(s, &children, &tgt_of, &mut kids);
                if kids.is_empty() {
                    if let Some(top) = children[s].iter().find(|c| clip.joints[**c].name.to_lowercase().contains("top")) {
                        let tt = (0..n).find(|c| tparent[*c] == Some(*t) && joints[*c].name.to_lowercase().contains("top"));
                        if let (Some(tt), Some(ds)) = (tt, direction(src_wp[s], src_wp[*top])) {
                            if let Some(dt) = direction(bind.pos[*t], bind.pos[tt]) {
                                z[*t] = qarc(dt, ds);
                                z_done[*t] = true;
                                continue;
                            }
                        }
                    }
                }
                if kids.len() == 1 {
                    let c = kids[0];
                    let tc = tgt_of[c].unwrap_or(*t);
                    if let (Some(ds), Some(dt)) = (direction(src_wp[s], src_wp[c]), direction(bind.pos[*t], bind.pos[tc])) {
                        z[*t] = qarc(dt, ds);
                        z_done[*t] = true;
                    }
                } else if kids.len() > 1 {
                    let mid = |pts: Vec<V3>| {
                        let k = pts.len() as f32;
                        pts.iter().fold([0.0; 3], |a, p| [a[0] + p[0] / k, a[1] + p[1] / k, a[2] + p[2] / k])
                    };
                    let sc = mid(kids.iter().map(|c| src_wp[*c]).collect());
                    let tc = mid(kids.iter().map(|c| bind.pos[tgt_of[*c].unwrap_or(*t)]).collect());
                    let fan = |from: V3, to: &[V3], mean: V3| to.iter().all(|p| direction(from, *p).is_some_and(|d| d[0] * mean[0] + d[1] * mean[1] + d[2] * mean[2] > 0.5));
                    if let (Some(ds), Some(dt)) = (direction(src_wp[s], sc), direction(bind.pos[*t], tc)) {
                        let tk: Vec<V3> = kids.iter().map(|c| bind.pos[tgt_of[*c].unwrap_or(*t)]).collect();
                        let sk: Vec<V3> = kids.iter().map(|c| src_wp[*c]).collect();
                        if fan(src_wp[s], &sk, ds) && fan(bind.pos[*t], &tk, dt) {
                            z[*t] = qarc(dt, ds);
                            z_done[*t] = true;
                        }
                    }
                } else if kids.is_empty() {
                    let mut p = tparent[*t];
                    let mut steps = 0;
                    while let Some(x) = p {
                        if src_of[x].is_some() && z_done[x] {
                            z[*t] = z[x];
                            z_done[*t] = true;
                            break;
                        }
                        p = tparent[x];
                        steps += 1;
                        if steps > n {
                            break;
                        }
                    }
                }
            }
        }
        let root_t = (0..n).find(|i| tparent[*i].is_none() && src_of[*i].is_some());
        let hips = root_t.and_then(|t| src_of[t]).or_else(|| pairs.iter().find(|(s, _)| clip.joints[*s].parent.is_none()).map(|p| p.0));
        let src_h = hips.map_or(0.0, |h| src_wp[h][1]);
        let tgt_h = hips.and_then(|h| tgt_of[h]).map_or(0.0, |t| bind.pos[t][1]);
        let ratio = options.scale.unwrap_or(if src_h > 1.0 && tgt_h > 1.0 { tgt_h / src_h } else { 1.0 });
        let first = hips.map(|h| {
            let s0 = clip.sample(0.0, false);
            world(&clip.joints, &s0.rot, &s0.pos).0[h]
        });
        let key = |t: usize| canon(&joints[t].name).map(|c| (c.side, c.key));
        let child_with = |t: usize, k: &str| (0..n).find(|c| tparent[*c] == Some(t) && key(*c).is_some_and(|x| x.1 == k));
        let kind: Vec<Kind> = (0..n)
            .map(|t| match key(t).map(|x| x.1) {
                Some("spine" | "spine1" | "spine2" | "neck" | "head") => Kind::Inherit,
                Some("shoulder") if child_with(t, "arm").is_some_and(|a| src_of[a].is_some()) => Kind::Clavicle,
                _ => Kind::World,
            })
            .collect();
        let arm_of: Vec<Option<usize>> = (0..n).map(|t| child_with(t, "arm")).collect();
        let below_with = |t: usize, k: &str| {
            let mut at = t;
            for _ in 0..=TWIST_DEPTH {
                if let Some(c) = child_with(at, k) {
                    return Some(c);
                }
                at = (0..n).find(|c| tparent[*c] == Some(at) && key(*c).is_none())?;
            }
            None
        };
        let legs: Vec<[usize; 3]> = (0..n)
            .filter(|u| key(*u).is_some_and(|x| x.1 == "thigh") && src_of[*u].is_some())
            .filter_map(|u| {
                let k = below_with(u, "calf").filter(|k| src_of[*k].is_some())?;
                let f = below_with(k, "foot")?;
                Some([u, k, f])
            })
            .collect();
        let off_local: Vec<V3> = (0..n).map(|t| tparent[t].map_or([0.0; 3], |p| qrot(qconj(qnorm(bind.rot[p])), sub(bind.pos[t], bind.pos[p])))).collect();
        let mut feet: Vec<(usize, usize)> = Vec::new();
        for [_, _, f] in &legs {
            let toe = (0..n).find(|c| tparent[*c] == Some(*f) && joints[*c].name.to_lowercase().contains("toe") && !joints[*c].name.to_lowercase().contains("end"));
            for t in std::iter::once(*f).chain(toe) {
                if let Some(s) = src_of[t] {
                    feet.push((t, s));
                }
            }
        }
        let mut src_floor = vec![f32::MAX; clip.joints.len()];
        for f in 0..clip.frames {
            let smp = clip.sample(f as f32 / clip.fps.max(1.0), false);
            let wp = world(&clip.joints, &smp.rot, &smp.pos).0;
            for (_, s) in &feet {
                src_floor[*s] = src_floor[*s].min(wp[*s][1]);
            }
        }
        Ok(Retargeter {
            kind,
            arm_of,
            legs,
            off_local,
            bind_pos: bind.pos.clone(),
            feet,
            src_floor,
            knee_off: vec![0.0; n],
            pairs,
            z,
            src_of,
            tgt_rest_rot: bind.rot.clone(),
            tgt_local: joints.iter().map(|j| qnorm(j.rest_rotation)).collect(),
            parent: tparent,
            order,
            names: joints.iter().map(|j| j.name.clone()).collect(),
            hips,
            ratio,
            root: options.root,
            looped: options.looped,
            src_rest_rot: src_wr,
            first,
            bone: (0..n)
                .map(|t| {
                    let up = |c: usize| joints[c].parent.map(usize::from);
                    let kids: Vec<usize> = (0..n).filter(|c| up(*c) == Some(t)).collect();
                    let depth = |c: usize| {
                        (0..n)
                            .filter(|d| {
                                let mut u = up(*d);
                                while let Some(p) = u {
                                    if p == c {
                                        return true;
                                    }
                                    u = up(p);
                                }
                                false
                            })
                            .count()
                    };
                    let top = kids.iter().copied().find(|c| joints[*c].name.to_lowercase().contains("top"));
                    let c = top.or_else(|| kids.into_iter().max_by_key(|c| depth(*c)))?;
                    direction(bind.pos[t], bind.pos[c]).map(|d| qrot(qconj(qnorm(bind.rot[t])), d))
                })
                .collect(),
            posture: joints.iter().map(|j| options.posture.get(&j.name).copied().unwrap_or(IDENTITY)).collect(),
        }
        .knees_set())
    }

    fn knees_set(mut self) -> Retargeter {
        self.set_knees();
        self
    }

    fn set_knees(&mut self) {
        for t in 0..self.names.len() {
            self.knee_off[t] = if self.legs.iter().any(|l| l[1] == t) { 2.0 * qnorm(self.posture[t])[3].abs().min(1.0).acos() } else { 0.0 };
        }
    }

    /// Takes a crouched source character's build out of the motion. When the knees
    /// never straighten past KNEE_MIN_DEG in any sampled frame of the file's takes, that
    /// least bend becomes the body's straight knee, and each spine, neck and head
    /// segment loses its average lean (over POSTURE_MIN_DEG), keeping its motion about
    /// it. Needs several takes, so one squat clip is left alone; a source whose knees
    /// straighten somewhere is left exactly as it moves.
    pub fn calibrate(&mut self, clips: &[Clip]) -> BTreeMap<String, (Q, f32)> {
        let n = self.names.len();
        self.posture = vec![IDENTITY; n];
        if clips.len() < POSTURE_MIN_TAKES {
            return BTreeMap::new();
        }
        let neutral: Vec<Option<V3>> = (0..n)
            .map(|t| {
                let e = self.bone[t]?;
                let pr = self.parent[t].map_or(IDENTITY, |p| self.tgt_rest_rot[p]);
                Some(qrot(qconj(pr), qrot(self.tgt_rest_rot[t], e)))
            })
            .collect();
        let mut best: Vec<Option<(f32, V3)>> = vec![None; n];
        let mut mean: Vec<V3> = vec![[0.0; 3]; n];
        let mut knee_min = f32::MAX;
        for clip in clips {
            let dur = clip.frames.saturating_sub(1) as f32 / clip.fps.max(1.0);
            for k in 0..POSTURE_SAMPLES {
                let (_, pw) = self.solve(clip, dur * k as f32 / (POSTURE_SAMPLES - 1) as f32);
                for [u, kn, _] in &self.legs {
                    if let (Some(bu), Some(bk)) = (self.bone[*u], self.bone[*kn]) {
                        let flex = dot(qrot(pw[*u], bu), qrot(pw[*kn], bk)).clamp(-1.0, 1.0).acos().to_degrees();
                        knee_min = knee_min.min(flex);
                    }
                }
                for t in 0..n {
                    let (Some(e), Some(b)) = (self.bone[t], neutral[t]) else { continue };
                    if self.src_of[t].is_none() || !posture_joint(&self.names[t], self.parent[t].is_none()) {
                        continue;
                    }
                    let pr = self.parent[t].map_or(IDENTITY, |p| pw[p]);
                    let p = qrot(qconj(pr), qrot(pw[t], e));
                    let ang = dot(p, b).clamp(-1.0, 1.0).acos().to_degrees();
                    mean[t] = add(mean[t], p);
                    if best[t].is_none_or(|(a, _)| ang < a) {
                        best[t] = Some((ang, p));
                    }
                }
            }
        }
        let mut out = BTreeMap::new();
        let crouched = knee_min.is_finite() && knee_min > KNEE_MIN_DEG && knee_min < 90.0;
        if !crouched {
            return out;
        }
        for t in 0..n {
            let (Some(b), true) = (neutral[t], best[t].is_some()) else { continue };
            let l = length(mean[t]);
            if l < 1e-6 {
                continue;
            }
            let m = scale(mean[t], 1.0 / l);
            let ang = dot(m, b).clamp(-1.0, 1.0).acos().to_degrees();
            if ang > POSTURE_MIN_DEG {
                self.posture[t] = qarc(m, b);
                out.insert(self.names[t].clone(), (self.posture[t], ang));
            }
        }
        {
            let h = knee_min.to_radians() * 0.5;
            for [_, k, _] in self.legs.clone() {
                self.posture[k] = [h.sin(), 0.0, 0.0, h.cos()];
                out.insert(self.names[k].clone(), (self.posture[k], knee_min));
            }
        }
        self.set_knees();
        out
    }

    pub fn mapping<'a>(&'a self, clip: &'a Clip) -> Vec<(&'a str, &'a str)> {
        self.pairs.iter().map(|(s, t)| (clip.joints[*s].name.as_str(), self.names[*t].as_str())).collect()
    }

    pub fn ratio(&self) -> f32 {
        self.ratio
    }

    pub fn pose_at(&self, clip: &Clip, time: f32) -> Posed {
        self.solve(clip, time).0
    }

    fn solve(&self, clip: &Clip, time: f32) -> (Posed, Vec<Q>) {
        let sample = clip.sample(time, self.looped);
        let (wp, wr) = world(&clip.joints, &sample.rot, &sample.pos);
        let n = self.names.len();
        let mut pw = vec![IDENTITY; n];
        let mut change = vec![IDENTITY; n];
        let mut out = Posed::default();
        for t in &self.order {
            let parent_rot = self.parent[*t].map_or(IDENTITY, |p| pw[p]);
            let inherited = self.parent[*t].map_or(IDENTITY, |p| change[p]);
            let rest_world_local = qmul(parent_rot, self.tgt_local[*t]);
            match self.src_of[*t] {
                Some(s) => {
                    let copied = self.copied(&wr, s, *t);
                    let target = match self.kind[*t] {
                        Kind::Inherit => {
                            let fix = qmul(qmul(parent_rot, self.posture[*t]), qconj(parent_rot));
                            qnorm(qmul(fix, qmul(inherited, copied)))
                        }
                        Kind::Clavicle => self.clavicle(&wr, *t, parent_rot).unwrap_or(copied),
                        Kind::World => copied,
                    };
                    change[*t] = qnorm(qmul(target, qconj(copied)));
                    let local = qnorm(qmul(qconj(rest_world_local), target));
                    pw[*t] = target;
                    out.rotations.insert(self.names[*t].clone(), local);
                }
                None => {
                    pw[*t] = rest_world_local;
                    change[*t] = inherited;
                }
            }
        }
        for leg in &self.legs {
            self.straighten(leg, &mut pw, &mut out);
        }
        if let (Some(h), Some(first)) = (self.hips, self.first) {
            let d = scale(sub(wp[h], first), self.ratio);
            out.offset = match self.root {
                RootMode::Keep => d,
                RootMode::InPlace => [0.0, d[1], 0.0],
                RootMode::Off => [0.0; 3],
            };
            if self.root != RootMode::Off && !self.feet.is_empty() {
                let tp = self.joint_positions(&pw, out.offset);
                let target_contact = self.feet.iter().map(|(t, _)| tp[*t][1] - self.bind_pos[*t][1]).fold(f32::MAX, f32::min);
                let source_contact = self.feet.iter().map(|(_, s)| (wp[*s][1] - self.src_floor[*s]) * self.ratio).fold(f32::MAX, f32::min);
                out.offset[1] += source_contact - target_contact;
            }
        }
        (out, pw)
    }

    fn copied(&self, wr: &[Q], s: usize, t: usize) -> Q {
        let delta_world = qmul(wr[s], qconj(self.src_rest_rot[s]));
        qnorm(qmul(qmul(delta_world, self.z[t]), self.tgt_rest_rot[t]))
    }

    /// The clavicle follows the humerus (scapulohumeral rhythm) instead of copying the
    /// source character's shoulder girdle, whose build and stance differ from the body's.
    fn clavicle(&self, wr: &[Q], t: usize, parent_rot: Q) -> Option<Q> {
        let p = self.parent[t]?;
        let arm = self.arm_of[t]?;
        let s_arm = self.src_of[arm]?;
        let arm_dir = qrot(self.copied(wr, s_arm, arm), self.bone[arm]?);
        let up = qrot(qconj(self.tgt_rest_rot[p]), [0.0, 1.0, 0.0]);
        let a = qrot(qconj(parent_rot), arm_dir);
        let elevation = dot(a, scale(up, -1.0)).clamp(-1.0, 1.0).acos().to_degrees();
        let rest_dir = qrot(qconj(self.tgt_rest_rot[p]), qrot(self.tgt_rest_rot[t], self.bone[t]?));
        let axis = cross(rest_dir, up);
        if length(axis) < 1e-4 {
            return None;
        }
        let axis = scale(axis, 1.0 / length(axis));
        let half = (CLAVICLE_PER_DEG * (elevation - 90.0)).to_radians() * 0.5;
        let lift = [axis[0] * half.sin(), axis[1] * half.sin(), axis[2] * half.sin(), half.cos()];
        Some(qnorm(qmul(parent_rot, qmul(lift, self.tgt_local[t]))))
    }

    /// Takes the baked knee offset out of a leg while the ankle keeps the direction
    /// from the hip that the clip gives it, so the leg straightens under the body
    /// instead of tipping it backwards.
    fn straighten(&self, leg: &[usize; 3], pw: &mut [Q], out: &mut Posed) {
        let [u, k, f] = *leg;
        let off = self.knee_off[k];
        let (Some(bu), Some(bk)) = (self.bone[u], self.bone[k]) else { return };
        if off <= 1e-4 {
            return;
        }
        let l1 = length(sub(self.bind_pos[k], self.bind_pos[u]));
        let l2 = length(sub(self.bind_pos[f], self.bind_pos[k]));
        let (dt, ds) = (qrot(pw[u], bu), qrot(pw[k], bk));
        let flex = dot(dt, ds).clamp(-1.0, 1.0).acos();
        let n = cross(dt, ds);
        if length(n) < 1e-5 || l1 < 1e-3 || l2 < 1e-3 {
            return;
        }
        let n = scale(n, 1.0 / length(n));
        let ankle = add(scale(dt, l1), scale(ds, l2));
        let Some(a) = direction([0.0; 3], ankle) else { return };
        let bend = (flex - off).max(0.0);
        let d = (l1 * l1 + l2 * l2 + 2.0 * l1 * l2 * bend.cos()).sqrt();
        let beta = (l2 * bend.sin() / d).clamp(-1.0, 1.0).asin();
        let spin = |v: V3, ang: f32| {
            let h = ang * 0.5;
            qrot([n[0] * h.sin(), n[1] * h.sin(), n[2] * h.sin(), h.cos()], v)
        };
        let thigh = spin(a, -beta);
        let shin = spin(thigh, bend);
        let nu = qnorm(qmul(qarc(dt, thigh), pw[u]));
        let nk = qnorm(qmul(qarc(ds, shin), pw[k]));
        pw[u] = nu;
        pw[k] = nk;
        let local = |p: Q, t: usize, w: Q| qnorm(qmul(qconj(qmul(p, self.tgt_local[t])), w));
        let pu = self.parent[u].map_or(IDENTITY, |p| pw[p]);
        out.rotations.insert(self.names[u].clone(), local(pu, u, nu));
        out.rotations.insert(self.names[k].clone(), local(nu, k, nk));
        out.rotations.insert(self.names[f].clone(), local(nk, f, pw[f]));
    }

    fn joint_positions(&self, pw: &[Q], offset: V3) -> Vec<V3> {
        let mut p = self.bind_pos.clone();
        for t in &self.order {
            p[*t] = match self.parent[*t] {
                Some(q) => add(p[q], qrot(pw[q], self.off_local[*t])),
                None => add(self.bind_pos[*t], offset),
            };
        }
        p
    }
}

pub fn blend(from: &BTreeMap<String, Q>, to: &Posed, from_offset: V3, t: f32) -> Posed {
    let mut out = Posed::default();
    let ident = IDENTITY;
    for (k, q) in &to.rotations {
        let a = from.get(k).copied().unwrap_or(ident);
        out.rotations.insert(k.clone(), crate::interp::slerp(a, *q, t));
    }
    out.offset = lerp(from_offset, to.offset, t);
    out
}
