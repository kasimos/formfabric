#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{json, Map, Value};

use crate::output_cmds::{link_scene, LinkScene};
use crate::{Command, CommandError, Group, Session, READ, SET};

const MM: f32 = 0.001;
#[cfg(not(target_arch = "wasm32"))]
const PERIOD_MS: u64 = 50;
#[cfg(not(target_arch = "wasm32"))]
const MIN_GAP_MS: u128 = 150;
#[cfg(not(target_arch = "wasm32"))]
const SETTLE_MS: u128 = 250;
const SKIN: [f32; 3] = [0.87, 0.7, 0.6];

#[derive(Default)]
struct Status {
    syncs: u64,
    last_ms: u64,
    last_parts: usize,
    last_frame: u64,
    last_error: Option<String>,
    stopped: Option<String>,
    group: Option<Value>,
    port: Option<u16>,
    version: Option<String>,
}

#[derive(Clone)]
struct Payload {
    scene: Arc<LinkScene>,
    bodies: Arc<Vec<Value>>,
    body_version: u64,
    source: String,
}

#[derive(Default)]
struct Shared {
    generation: AtomicU64,
    following: AtomicBool,
    version: AtomicU64,
    txn: AtomicU64,
    payload: Mutex<Option<Payload>>,
    status: Mutex<Status>,
    #[cfg(not(target_arch = "wasm32"))]
    conn: Mutex<Option<net::Conn>>,
    sending: Mutex<()>,
}

#[derive(Default)]
pub struct FormShotState {
    shared: Arc<Shared>,
}

impl Drop for FormShotState {
    fn drop(&mut self) {
        self.shared.following.store(false, Ordering::Release);
        self.shared.generation.fetch_add(1, Ordering::AcqRel);
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn bad(message: impl Into<String>) -> CommandError {
    CommandError::new("bad_args", message)
}

fn b64_f32(values: impl Iterator<Item = f32>) -> String {
    let bytes: Vec<u8> = values.flat_map(f32::to_le_bytes).collect();
    crate::b64::encode(&bytes)
}

fn b64_u32(values: &[u32]) -> String {
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    crate::b64::encode(&bytes)
}

fn srgb_to_linear(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn srgb_byte(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round()
}

const IDENTITY: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn mesh_value(positions: &[[f32; 3]], indices: &[u32], uvs: Option<&[[f32; 2]]>) -> Value {
    let normals = ffb_io::export::vertex_normals(positions, indices);
    mesh_with(positions, &normals, indices, uvs)
}

fn mesh_with(positions: &[[f32; 3]], normals: &[[f32; 3]], indices: &[u32], uvs: Option<&[[f32; 2]]>) -> Value {
    let mut m = json!({
        "positions": b64_f32(positions.iter().flat_map(|p| p.iter().map(|x| x * MM))),
        "normals": b64_f32(normals.iter().flatten().copied()),
        "indices": b64_u32(indices),
    });
    if let Some(uv) = uvs.filter(|u| u.len() == positions.len()) {
        m["uvs"] = json!(b64_f32(uv.iter().flatten().copied()));
    }
    m
}

fn garment_upserts(scene: &LinkScene, raw: &[[f32; 3]]) -> Result<Vec<Value>, String> {
    let positions = scene.built.frame(raw)?;
    let mut out = Vec::new();
    let mut at = 0;
    for (k, object) in scene.built.scene.objects.iter().enumerate() {
        let n = object.positions.len();
        let part = positions.get(at..at + n).ok_or("the frame does not match the garment")?;
        at += n;
        let mut indices = object.indices.clone();
        for q in &object.quads {
            indices.extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
        if indices.is_empty() {
            continue;
        }
        let material = object.groups.first().and_then(|g| scene.built.scene.materials.get(g.material));
        let mut up = json!({
            "key": format!("garment/{k}/{}", object.name),
            "name": object.name,
            "parent": null,
            "matrix": IDENTITY,
            "mesh": mesh_value(part, &indices, Some(&object.uvs)),
            "metadata": {"formfabric.kind": "panel"},
        });
        if let Some(m) = material {
            up["material"] = json!({
                "name": m.name,
                "base_color": [srgb_to_linear(m.color[0]), srgb_to_linear(m.color[1]), srgb_to_linear(m.color[2])],
                "metallic": m.metalness.clamp(0.0, 1.0),
                "roughness": m.roughness.clamp(0.0, 1.0),
                "opacity": (m.opacity * m.color[3]).clamp(0.0, 1.0),
            });
        }
        out.push(up);
    }
    Ok(out)
}

const MAX_SWATCHES: usize = 6;
const SWATCH_APART: f32 = 0.05;
const SHADE_HUE: f32 = 0.07;
const SHADE_RATIO: f32 = 2.2;

fn swatches(colors: &[[u8; 3]]) -> (Vec<[f32; 3]>, Vec<u8>) {
    let lin: Vec<[f32; 3]> = colors.iter().map(|c| [srgb_to_linear(c[0] as f32 / 255.0), srgb_to_linear(c[1] as f32 / 255.0), srgb_to_linear(c[2] as f32 / 255.0)]).collect();
    let near = |c: &[f32; 3], centres: &[[f32; 3]]| -> usize {
        let d = |m: &[f32; 3]| (0..3).map(|k| (c[k].sqrt() - m[k].sqrt()).powi(2)).sum::<f32>();
        (0..centres.len()).min_by(|a, b| d(&centres[*a]).total_cmp(&d(&centres[*b]))).unwrap_or(0)
    };
    let mut centres: Vec<[f32; 3]> = vec![lin[0]];
    while centres.len() < MAX_SWATCHES {
        let far = lin.iter().step_by(7).max_by(|a, b| {
            let da = centres.iter().map(|m| (0..3).map(|k| (a[k].sqrt() - m[k].sqrt()).powi(2)).sum::<f32>()).fold(f32::MAX, f32::min);
            let db = centres.iter().map(|m| (0..3).map(|k| (b[k].sqrt() - m[k].sqrt()).powi(2)).sum::<f32>()).fold(f32::MAX, f32::min);
            da.total_cmp(&db)
        });
        match far {
            Some(f) if centres.iter().all(|m| (0..3).map(|k| (f[k].sqrt() - m[k].sqrt()).powi(2)).sum::<f32>() > SWATCH_APART) => centres.push(*f),
            _ => break,
        }
    }
    let mut label = vec![0u8; lin.len()];
    for _ in 0..8 {
        let mut sum = vec![[0.0f32; 4]; centres.len()];
        for (i, c) in lin.iter().enumerate() {
            let k = near(c, &centres);
            label[i] = k as u8;
            for j in 0..3 {
                sum[k][j] += c[j];
            }
            sum[k][3] += 1.0;
        }
        for (m, s) in centres.iter_mut().zip(&sum) {
            if s[3] > 0.0 {
                *m = [s[0] / s[3], s[1] / s[3], s[2] / s[3]];
            }
        }
    }
    merge_shades(centres, label, &lin)
}

fn merge_shades(centres: Vec<[f32; 3]>, label: Vec<u8>, lin: &[[f32; 3]]) -> (Vec<[f32; 3]>, Vec<u8>) {
    let luma = |c: &[f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let chroma = |c: &[f32; 3]| {
        let g = [srgb_byte(c[0]), srgb_byte(c[1]), srgb_byte(c[2])];
        let s = (g[0] + g[1] + g[2]).max(1.0);
        [g[0] / s, g[1] / s, g[2] / s]
    };
    let mut root: Vec<usize> = (0..centres.len()).collect();
    fn find(r: &mut [usize], i: usize) -> usize {
        let mut i = i;
        while r[i] != i {
            r[i] = r[r[i]];
            i = r[i];
        }
        i
    }
    for a in 0..centres.len() {
        for b in a + 1..centres.len() {
            let (ca, cb) = (chroma(&centres[a]), chroma(&centres[b]));
            let hue = (0..3).map(|k| (ca[k] - cb[k]).powi(2)).sum::<f32>().sqrt();
            let (la, lb) = (luma(&centres[a]).max(1e-4), luma(&centres[b]).max(1e-4));
            if hue < SHADE_HUE && la.max(lb) / la.min(lb) < SHADE_RATIO {
                let (ra, rb) = (find(&mut root, a), find(&mut root, b));
                root[rb] = ra;
            }
        }
    }
    let mut index = vec![usize::MAX; centres.len()];
    let mut sums: Vec<[f32; 4]> = Vec::new();
    let label: Vec<u8> = label
        .iter()
        .zip(lin)
        .map(|(l, c)| {
            let r = find(&mut root, *l as usize);
            if index[r] == usize::MAX {
                index[r] = sums.len();
                sums.push([0.0; 4]);
            }
            let s = &mut sums[index[r]];
            for k in 0..3 {
                s[k] += c[k];
            }
            s[3] += 1.0;
            index[r] as u8
        })
        .collect();
    let centres = sums.iter().map(|s| [s[0] / s[3], s[1] / s[3], s[2] / s[3]]).collect();
    (centres, label)
}

fn body_upserts(s: &Session) -> Vec<Value> {
    let mut out = Vec::new();
    for b in s.bodies.iter().filter(|b| b.visible && !b.triangles.is_empty()) {
        let posed = ffb_body::skin::posed_positions(b);
        let indices: Vec<u32> = b.triangles.iter().flatten().copied().collect();
        let normals = ffb_io::export::vertex_normals(&posed, &indices);
        let (centres, label) = if b.colors.len() == b.positions.len() && !b.colors.is_empty() {
            swatches(&b.colors)
        } else {
            (vec![[srgb_to_linear(SKIN[0]), srgb_to_linear(SKIN[1]), srgb_to_linear(SKIN[2])]], vec![0u8; posed.len()])
        };
        for (k, colour) in centres.iter().enumerate() {
            let mut map = vec![u32::MAX; posed.len()];
            let (mut pos, mut nrm, mut idx) = (Vec::new(), Vec::new(), Vec::new());
            for t in &b.triangles {
                let l = [label[t[0] as usize], label[t[1] as usize], label[t[2] as usize]];
                let owner = if l[1] == l[2] { l[1] } else { l[0] };
                if owner as usize != k {
                    continue;
                }
                for v in t {
                    let slot = &mut map[*v as usize];
                    if *slot == u32::MAX {
                        *slot = pos.len() as u32;
                        pos.push(posed[*v as usize]);
                        nrm.push(normals[*v as usize]);
                    }
                    idx.push(*slot);
                }
            }
            if idx.is_empty() {
                continue;
            }
            let hex: String = colour.iter().map(|c| format!("{:02x}", (srgb_byte(*c)) as u8)).collect();
            out.push(json!({
                "key": format!("body/{}/{hex}", b.id),
                "name": if centres.len() == 1 { b.name.clone() } else { format!("{} {}", b.name, k + 1) },
                "parent": null,
                "matrix": IDENTITY,
                "mesh": mesh_with(&pos, &nrm, &idx, None),
                "material": {"name": format!("{} #{hex}", b.name), "base_color": colour, "roughness": 0.6},
                "metadata": {"formfabric.kind": "body"},
            }));
        }
    }
    out
}

fn source_of(s: &Session) -> String {
    match &s.path {
        Some(p) => format!("formfabric:{p}"),
        None => "formfabric:untitled".into(),
    }
}

fn payload(s: &mut Session, version: u64) -> Result<Payload, CommandError> {
    let scene = Arc::new(link_scene(s, "garment", false, false)?);
    let source = lock(&s.formshot.shared.payload).as_ref().map_or_else(|| source_of(s), |p| p.source.clone());
    Ok(Payload { scene, bodies: Arc::new(body_upserts(s)), body_version: version, source })
}

fn camera_args(a: &Value) -> Result<Option<Value>, CommandError> {
    let Some(c) = a.get("camera").filter(|c| !c.is_null()) else { return Ok(None) };
    let vec3 = |k: &str| -> Result<[f64; 3], CommandError> {
        let v = c.get(k).and_then(Value::as_array).filter(|v| v.len() == 3).ok_or_else(|| bad(format!("camera.{k} must be three numbers in millimetres")))?;
        let mut out = [0.0; 3];
        for (o, x) in out.iter_mut().zip(v) {
            *o = x.as_f64().filter(|x| x.is_finite()).ok_or_else(|| bad(format!("camera.{k} must be finite numbers")))? * f64::from(MM);
        }
        Ok(out)
    };
    let focal = c.get("focal_length_mm").and_then(Value::as_f64).unwrap_or(50.0);
    if !(1.0..=2000.0).contains(&focal) {
        return Err(bad("camera.focal_length_mm must be from 1 to 2000"));
    }
    Ok(Some(json!({"position": vec3("position")?, "target": vec3("target")?, "focal_length_mm": focal})))
}

#[cfg(not(target_arch = "wasm32"))]
mod net {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpStream;
    use std::path::PathBuf;
    use std::time::Duration;

    use serde_json::{json, Map, Value};

    pub struct Conn {
        reader: BufReader<TcpStream>,
        writer: TcpStream,
        token: String,
        next: u64,
        pub port: u16,
        pub version: Option<String>,
        pub hello: Option<String>,
    }

    pub fn discovery_path() -> Option<PathBuf> {
        let home = std::env::var_os("FORMSHOT_HOME").or_else(|| std::env::var_os("HOME")).or_else(|| std::env::var_os("USERPROFILE"))?;
        Some(PathBuf::from(home).join(".formshot").join("scripting.json"))
    }

    pub fn discover() -> Result<Value, String> {
        let path = discovery_path().ok_or("no home folder to look for FormShot in")?;
        let text = std::fs::read_to_string(&path).map_err(|_| format!("FormShot is not running: {} was not found. Start FormShot (or `./formshot serve --headless`) with its scripting channel on, then try again.", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{} is not readable: {e}", path.display()))
    }

    pub fn connect() -> Result<Conn, String> {
        let info = discover()?;
        let port = info.get("port").and_then(Value::as_u64).filter(|p| *p > 0 && *p < 65536).ok_or("FormShot's discovery file has no port")? as u16;
        let token = info.get("token").and_then(Value::as_str).ok_or("FormShot's discovery file has no token")?.to_string();
        let stream = TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), Duration::from_secs(3)).map_err(|e| format!("FormShot did not answer on port {port}: {e}. Is it still running?"))?;
        stream.set_read_timeout(Some(Duration::from_secs(120))).map_err(|e| e.to_string())?;
        stream.set_nodelay(true).ok();
        let writer = stream.try_clone().map_err(|e| e.to_string())?;
        let version = info.get("version").and_then(Value::as_str).map(str::to_string);
        let mut conn = Conn { reader: BufReader::new(stream), writer, token, next: 1, port, version, hello: None };
        conn.call("hello", json!({"client": format!("formfabric {}", env!("CARGO_PKG_VERSION")), "capabilities": []}))?;
        Ok(conn)
    }

    impl Conn {
        pub fn call(&mut self, op: &str, args: Value) -> Result<Value, String> {
            let id = self.next;
            self.next += 1;
            let mut req = Map::new();
            req.insert("id".into(), json!(id));
            req.insert("token".into(), json!(self.token));
            req.insert("op".into(), json!(op));
            if op.starts_with("link.") {
                req.insert("args".into(), args);
            } else if let Value::Object(m) = args {
                req.extend(m);
            }
            let mut line = serde_json::to_vec(&Value::Object(req)).map_err(|e| e.to_string())?;
            line.push(b'\n');
            self.writer.write_all(&line).map_err(|e| format!("lost the connection to FormShot: {e}"))?;
            loop {
                let mut text = String::new();
                let n = self.reader.read_line(&mut text).map_err(|e| format!("FormShot did not reply: {e}"))?;
                if n == 0 {
                    return Err("FormShot closed the connection".into());
                }
                let Ok(reply) = serde_json::from_str::<Value>(&text) else { continue };
                if reply.get("event").is_some() || reply.get("id") != Some(&json!(id)) {
                    continue;
                }
                if let Some(e) = reply.get("error") {
                    let msg = e.get("message").and_then(Value::as_str).or_else(|| e.get("code").and_then(Value::as_str)).unwrap_or("refused");
                    return Err(format!("FormShot refused {op}: {msg}"));
                }
                return Ok(reply.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn with_conn<T>(shared: &Shared, source: &str, f: impl Fn(&mut net::Conn) -> Result<T, String>) -> Result<T, String> {
    let mut guard = lock(&shared.conn);
    for attempt in 0..2 {
        if guard.is_none() {
            *guard = Some(net::connect()?);
        }
        let conn = guard.as_mut().expect("connected above");
        if conn.hello.as_deref() != Some(source) {
            match conn.call("link.hello", json!({"source": source, "client": "formfabric", "protocol": 1})) {
                Ok(_) => {
                    conn.hello = Some(source.to_string());
                    shared.txn.store(0, Ordering::Release);
                }
                Err(e) if attempt == 0 => {
                    let _ = e;
                    *guard = None;
                    continue;
                }
                Err(e) => return Err(e),
            }
        }
        match f(conn) {
            Ok(v) => return Ok(v),
            Err(e) if attempt == 0 && (e.starts_with("lost the connection") || e.starts_with("FormShot closed") || e.starts_with("FormShot did not reply")) => {
                *guard = None;
            }
            Err(e) => return Err(e),
        }
    }
    Err("could not reach FormShot".into())
}

#[cfg(not(target_arch = "wasm32"))]
fn push(shared: &Shared, p: &Payload, raw: &[[f32; 3]], with_bodies: bool, complete: bool, camera: Option<&Value>, frame: u64) -> Result<Value, String> {
    let started = std::time::Instant::now();
    let mut upserts = garment_upserts(&p.scene, raw)?;
    if with_bodies {
        upserts.extend(p.bodies.iter().cloned());
    }
    let parts = upserts.len();
    let reply = with_conn(shared, &p.source, |conn| {
        let txn = shared.txn.fetch_add(1, Ordering::AcqRel) + 1;
        let mut args = Map::new();
        args.insert("source".into(), json!(p.source));
        args.insert("txn".into(), json!(txn));
        args.insert("label".into(), json!("formfabric"));
        args.insert("upserts".into(), Value::Array(upserts.clone()));
        if complete {
            args.insert("complete".into(), json!(true));
        }
        let r = conn.call("link.sync", Value::Object(args))?;
        if let Some(c) = camera {
            let mut c = c.clone();
            c["source"] = json!(p.source);
            conn.call("link.camera", c)?;
        }
        Ok((r, conn.port, conn.version.clone()))
    });
    let mut st = lock(&shared.status);
    match reply {
        Ok((r, port, version)) => {
            st.syncs += 1;
            st.last_ms = started.elapsed().as_millis() as u64;
            st.last_parts = parts;
            st.last_frame = frame;
            st.last_error = None;
            st.group = r.get("group").cloned();
            st.port = Some(port);
            st.version = version;
            Ok(r)
        }
        Err(e) => {
            st.last_error = Some(e.clone());
            Err(e)
        }
    }
}

type Fetch = Box<dyn Fn(&LinkScene) -> Vec<[f32; 3]> + Send + Sync>;
type FrameNow = Box<dyn Fn() -> u64 + Send + Sync>;

fn fetcher(s: &Session) -> (Fetch, FrameNow) {
    let core = s.sim.core.clone();
    let again = s.sim.core.clone();
    let fetch: Fetch = Box::new(move |scene: &LinkScene| {
        let c = core.lock().unwrap_or_else(|e| e.into_inner());
        let Some(stepper) = c.stepper.as_ref() else { return scene.raw.clone() };
        let all = stepper.positions();
        let mut out = Vec::with_capacity(scene.raw.len());
        let mut at = 0;
        for (id, n) in scene.ids.iter().zip(&scene.counts) {
            let live = c.slices.iter().find(|sl| sl.id == *id && sl.count == *n).and_then(|sl| all.get(sl.start..sl.start + *n));
            match live {
                Some(part) => out.extend_from_slice(part),
                None => out.extend_from_slice(&scene.raw[at..at + *n]),
            }
            at += *n;
        }
        out
    });
    let frame_now: FrameNow = Box::new(move || again.lock().unwrap_or_else(|e| e.into_inner()).frame);
    (fetch, frame_now)
}

#[cfg(not(target_arch = "wasm32"))]
fn follow(shared: Arc<Shared>, mine: u64, fetch: Fetch, frame_now: FrameNow) {
    let mut last_version = shared.version.load(Ordering::Acquire);
    let mut sent_bodies = lock(&shared.payload).as_ref().map_or(0, |p| p.body_version);
    let mut written = frame_now();
    let mut seen = written;
    let mut moved_at = std::time::Instant::now();
    let mut sent_at = std::time::Instant::now();
    let mut dirty = false;
    let mut failures = 0u32;
    loop {
        if shared.generation.load(Ordering::Acquire) != mine {
            break;
        }
        let version = shared.version.load(Ordering::Acquire);
        let frame = frame_now();
        if frame != seen {
            seen = frame;
            moved_at = std::time::Instant::now();
            dirty = frame != written;
        }
        let due = version != last_version || (frame != written && sent_at.elapsed().as_millis() >= MIN_GAP_MS) || (dirty && moved_at.elapsed().as_millis() >= SETTLE_MS);
        if due {
            if let Some(p) = lock(&shared.payload).clone() {
                let raw = fetch(&p.scene);
                let gate = lock(&shared.sending);
                if shared.generation.load(Ordering::Acquire) != mine {
                    break;
                }
                let bodies = p.body_version != sent_bodies;
                let result = push(&shared, &p, &raw, bodies, version != last_version, None, frame);
                drop(gate);
                match result {
                    Ok(_) => {
                        failures = 0;
                        if bodies {
                            sent_bodies = p.body_version;
                        }
                    }
                    Err(_) => {
                        failures += 1;
                        if failures >= 20 {
                            shared.following.store(false, Ordering::Release);
                            lock(&shared.status).stopped = Some("FormShot stopped answering".into());
                            break;
                        }
                    }
                }
                sent_at = std::time::Instant::now();
                last_version = version;
                written = frame;
                dirty = false;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(PERIOD_MS));
    }
}

fn halt(shared: &Shared, reason: Option<&str>) {
    shared.generation.fetch_add(1, Ordering::AcqRel);
    let _gate = lock(&shared.sending);
    if shared.following.swap(false, Ordering::AcqRel) {
        lock(&shared.status).stopped = reason.map(str::to_string);
    }
}

fn report(shared: &Shared) -> Value {
    let st = lock(&shared.status);
    #[cfg(not(target_arch = "wasm32"))]
    let discovery = net::discovery_path().map(|p| p.to_string_lossy().into_owned());
    #[cfg(target_arch = "wasm32")]
    let discovery: Option<String> = None;
    #[cfg(not(target_arch = "wasm32"))]
    let available = net::discover().is_ok();
    #[cfg(target_arch = "wasm32")]
    let available = false;
    json!({
        "available": available,
        "discovery": discovery,
        "following": shared.following.load(Ordering::Acquire),
        "source": lock(&shared.payload).as_ref().map(|p| p.source.clone()),
        "syncs": st.syncs,
        "txn": shared.txn.load(Ordering::Acquire),
        "last_ms": st.last_ms,
        "last_parts": st.last_parts,
        "last_frame": st.last_frame,
        "group": st.group,
        "port": st.port,
        "formshot_version": st.version,
        "last_error": st.last_error,
        "stopped": st.stopped,
    })
}

pub(crate) fn after_change(s: &mut Session, command: &str) {
    let shared = s.formshot.shared.clone();
    if command == "file.new" || command == "file.open" {
        *lock(&shared.payload) = None;
    }
    if !shared.following.load(Ordering::Acquire) || command.starts_with("formshot.") {
        return;
    }
    if command == "file.new" || command == "file.open" {
        halt(&shared, Some("a file command ran"));
        *lock(&shared.payload) = None;
        return;
    }
    let version = shared.version.load(Ordering::Acquire) + 1;
    match payload(s, version) {
        Ok(p) => {
            *lock(&shared.payload) = Some(p);
            shared.version.store(version, Ordering::Release);
        }
        Err(e) => halt(&shared, Some(&format!("the garment can no longer be sent: {}", e.message))),
    }
}

fn send_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "follow": {"type": "boolean", "default": false, "description": "Keep FormShot in step after this send: every change to the garment or bodies, and every simulation frame (at most about 7 a second, and the last frame once the simulation settles), is sent again. Stops with formshot.stop, a file command, or when FormShot stops answering."},
            "bodies": {"type": "boolean", "default": true, "description": "Send the visible bodies, posed, as well as the garment."},
            "camera": {"type": "object", "description": "Optional camera for FormShot, in this document's millimetres: position, target, and focal_length_mm (default 50).", "properties": {"position": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}, "target": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}, "focal_length_mm": {"type": "number"}}, "required": ["position", "target"], "additionalProperties": false}
        },
        "additionalProperties": false
    })
}

fn send(s: &mut Session, a: &Value) -> Result<Value, CommandError> {
    if cfg!(target_arch = "wasm32") {
        return Err(CommandError::new("unsupported", "Sending to FormShot needs the desktop or service engine"));
    }
    let follow_on = a.get("follow").and_then(Value::as_bool).unwrap_or(false);
    let with_bodies = a.get("bodies").and_then(Value::as_bool).unwrap_or(true);
    let camera = camera_args(a)?;
    let shared = s.formshot.shared.clone();
    halt(&shared, None);
    let version = shared.version.load(Ordering::Acquire) + 1;
    let mut p = payload(s, version)?;
    if !with_bodies {
        p.bodies = Arc::new(Vec::new());
    }
    let (fetch, frame_now) = fetcher(s);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let frame = frame_now();
        let raw = fetch(&p.scene);
        let reply = {
            let _gate = lock(&shared.sending);
            push(&shared, &p, &raw, true, true, camera.as_ref(), frame).map_err(|e| CommandError::new("formshot", e))?
        };
        *lock(&shared.payload) = Some(p);
        shared.version.store(version, Ordering::Release);
        lock(&shared.status).stopped = None;
        if follow_on {
            shared.following.store(true, Ordering::Release);
            let mine = shared.generation.load(Ordering::Acquire);
            let thread_shared = shared.clone();
            if let Err(e) = std::thread::Builder::new().name("ffb-formshot".into()).spawn(move || follow(thread_shared, mine, fetch, frame_now)) {
                shared.following.store(false, Ordering::Release);
                return Err(CommandError::new("internal", format!("could not start following: {e}")));
            }
        }
        let mut out = report(&shared);
        out["reply"] = json!({
            "added": reply.get("added").cloned().unwrap_or(Value::Null),
            "reshaped": reply.get("reshaped").cloned().unwrap_or(Value::Null),
            "hidden": reply.get("hidden").cloned().unwrap_or(Value::Null),
            "warnings": reply.get("warnings").cloned().unwrap_or(Value::Null),
        });
        Ok(out)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (p, fetch, frame_now, camera, follow_on, version);
        Err(CommandError::new("unsupported", "Sending to FormShot needs the desktop or service engine"))
    }
}

fn stop(s: &mut Session, _: &Value) -> Result<Value, CommandError> {
    let shared = s.formshot.shared.clone();
    let was = shared.following.load(Ordering::Acquire);
    halt(&shared, Some("formshot.stop"));
    let mut out = report(&shared);
    out["was_following"] = json!(was);
    Ok(out)
}

fn status(s: &mut Session, _: &Value) -> Result<Value, CommandError> {
    Ok(report(&s.formshot.shared))
}

pub(crate) fn commands() -> Vec<Command> {
    vec![
        Command {
            id: "formshot.send",
            mcp: "formshot_send",
            group: Group::Export,
            label: "Send to FormShot",
            description: "Send the draped garment and the posed bodies to FormShot, the photoreal renderer, over its live link (FormShot must be running on this computer; it is found through ~/.formshot/scripting.json). Each panel arrives as a part with its fabric's colour and roughness; a body as one part coloured by its average colour. Units become metres. FormShot keeps the parts in one group per formfabric document; sending again updates them in place, and parts no longer in the garment are hidden there. With follow, FormShot stays in step while you edit and simulate. Materials, lights and render settings made in FormShot are kept.",
            keys: &[],
            hints: SET,
            schema: send_schema,
            run: send,
        },
        Command {
            id: "formshot.stop",
            mcp: "formshot_stop",
            group: Group::Export,
            label: "Stop Following in FormShot",
            description: "Stop keeping FormShot in step. What was sent stays in FormShot.",
            keys: &[],
            hints: SET,
            schema: crate::no_args,
            run: stop,
        },
        Command {
            id: "formshot.status",
            mcp: "formshot_status",
            group: Group::Export,
            label: "FormShot Link",
            description: "Read whether FormShot is running on this computer, whether formfabric is following, how many syncs were sent, the last one's time and part count, FormShot's group id and version, and the last error.",
            keys: &[],
            hints: READ,
            schema: crate::no_args,
            run: status,
        },
    ]
}
