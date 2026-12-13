use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::SystemTime;

use glam::DVec3;

use ffb_neural::{History, MeshGraph, Network, Optimizer, Weights};

use crate::collide::{deepest, resolve};
use crate::implicit::Clock;
use crate::solver::Solver;
use crate::StepStats;

const CONTACT_GAIN: f64 = 50.0;
const UNITS_PER_METRE: f32 = 1000.0;
const DAT_GAMMA: f32 = 0.85;
const QUERY_RADIUS_MM: f32 = 20.0;

type Cached = Option<(PathBuf, Option<SystemTime>, Arc<Network>)>;

fn cache() -> &'static Mutex<Cached> {
    static CACHE: OnceLock<Mutex<Cached>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

pub fn models_dir() -> Option<PathBuf> {
    std::env::var_os("FFB_MODELS_DIR").filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub fn model_path() -> Option<PathBuf> {
    models_dir().map(|d| d.join(ffb_neural::MODEL_FILE))
}

pub fn load_model() -> Result<Arc<Network>, String> {
    let path = model_path().ok_or("the neural solver's model folder is not set (FFB_MODELS_DIR)")?;
    let stamp = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok());
    if !path.is_file() {
        return Err("the neural solver's model is not downloaded; choose Download model in the Solver section or in Preferences, Local models".into());
    }
    let mut c = cache().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((p, s, net)) = c.as_ref() {
        if *p == path && *s == stamp {
            return Ok(net.clone());
        }
    }
    let net = Arc::new(Network::new(Weights::load_file(&path)?));
    *c = Some((path, stamp, net.clone()));
    Ok(net)
}

pub fn forget_model() {
    *cache().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[derive(Debug, Clone)]
pub struct State {
    opt: Optimizer,
    hist: History,
    imp: Box<crate::implicit::State>,
    pub residual: f32,
    pub iterations: u32,
}

impl State {
    fn new(s: &Solver, net: &Network) -> State {
        let n = s.x.len();
        let tris: Vec<[u32; 3]> = s.model.triangles.clone();
        let graph = MeshGraph::from_triangles(n, &tris);
        let opt = Optimizer::new(net.clone(), graph, s.pinned.clone());
        let hist = History::new(n, net.initial_scale() * UNITS_PER_METRE);
        State { opt, hist, imp: Box::new(crate::implicit::State::new(&s.model)), residual: 0.0, iterations: 0 }
    }
}

impl Solver {
    pub fn neural_residual(&self) -> Option<f32> {
        self.neu.as_ref().map(|s| s.residual)
    }

    pub fn neural_error(&self) -> Option<&str> {
        self.neu_error.as_deref()
    }

    pub(crate) fn step_neural(&mut self) -> StepStats {
        #[cfg(not(target_arch = "wasm32"))]
        let t0 = std::time::Instant::now();
        let net = match load_model() {
            Ok(n) => n,
            Err(e) => {
                self.neu_error = Some(e);
                self.neu = None;
                return self.step_implicit();
            }
        };
        self.neu_error = None;
        let mut st = match self.neu.take() {
            Some(s) if s.hist.last_gradient.len() == self.x.len() && s.opt.pinned == self.pinned => s,
            _ => Box::new(State::new(self, &net)),
        };
        let substeps = self.params.substeps.max(1);
        let iters = self.params.iterations.max(1);
        let h = self.substep_time();
        let nl = self.nl();
        let offset = self.params.skin_offset.max(0.0) as f64;
        let cap = Some((0.5 * DAT_GAMMA * QUERY_RADIUS_MM).ln());
        let ih2 = 1.0 / (h * h);
        let n = self.x.len();
        let mut vmax = 0.0;
        let mut grad = vec![[0.0f32; 3]; n];
        for sub in 0..substeps {
            let mut clock = Clock::now();
            self.begin_substep(h, (sub + 1) as f64 / substeps as f64, true);
            for _ in 0..iters {
                crate::implicit::gradient(self, &mut st.imp, h, nl);
                let b = &st.imp.b;
                let mut sum = 0.0f64;
                for i in 0..n {
                    if self.pinned[i] {
                        grad[i] = [0.0; 3];
                        continue;
                    }
                    let mut g = -DVec3::new(b[3 * i], b[3 * i + 1], b[3 * i + 2]);
                    if !self.colliders.is_empty() {
                        if let Some(c) = deepest(&self.colliders, self.x[i], offset) {
                            g -= c.normal * (CONTACT_GAIN * self.model.mass[i] * ih2 * c.depth.max(0.0));
                        }
                    }
                    sum += g.length_squared();
                    grad[i] = [g.x as f32, g.y as f32, g.z as f32];
                }
                st.residual = sum.sqrt() as f32;
                let step = st.opt.step(&grad, &st.hist);
                let mut applied = vec![[0.0f32; 3]; n];
                for (i, out) in applied.iter_mut().enumerate() {
                    if self.pinned[i] {
                        self.x[i] = self.pin_pos[i];
                        continue;
                    }
                    let u = step.update[i];
                    let mut p = self.x[i] + DVec3::new(u[0] as f64, u[1] as f64, u[2] as f64);
                    if !self.colliders.is_empty() {
                        p = resolve(&self.colliders, p, offset).0;
                    }
                    let d = p - self.x[i];
                    *out = [d.x as f32, d.y as f32, d.z as f32];
                    self.x[i] = p;
                }
                Optimizer::accept(&mut st.hist, &step, applied, cap);
            }
            if self.x.iter().any(|p| !p.is_finite()) {
                self.x.clone_from(&self.xn);
                st.hist = History::new(n, net.initial_scale() * UNITS_PER_METRE);
            }
            clock.lap();
            vmax = self.end_substep(h);
        }
        st.iterations = substeps * iters;
        self.finish_frame();
        let contacts = self.contacts;
        self.neu = Some(st);
        #[cfg(not(target_arch = "wasm32"))]
        let ms = t0.elapsed().as_secs_f32() * 1000.0;
        #[cfg(target_arch = "wasm32")]
        let ms = 0.0;
        StepStats { ms, iterations: substeps * iters, max_velocity: vmax as f32, contacts }
    }
}
