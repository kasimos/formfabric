use std::sync::Arc;

use crate::accel::Accelerator;
use crate::graph::MeshGraph;
use crate::math::soft_clip;
use crate::net::Network;

pub const MIN_LOG_SCALE: f32 = -20.0;

#[derive(Debug, Clone)]
pub struct History {
    pub last_gradient: Vec<[f32; 3]>,
    pub last_update: Vec<[f32; 3]>,
    pub log_scale: [f32; 3],
}

impl History {
    pub fn new(vertices: usize, initial_scale: f32) -> History {
        let l = initial_scale.max(f32::MIN_POSITIVE).ln();
        History { last_gradient: vec![[0.0; 3]; vertices], last_update: vec![[0.0; 3]; vertices], log_scale: [l; 3] }
    }
}

#[derive(Debug, Clone)]
pub struct Step {
    pub update: Vec<[f32; 3]>,
    pub raw_gradient: Vec<[f32; 3]>,
    pub log_scale: [f32; 3],
}

pub fn free_rms(g: &[[f32; 3]], pinned: &[bool]) -> f32 {
    let tiny = f32::MIN_POSITIVE;
    let peak = g.iter().flatten().fold(0.0f32, |m, x| m.max(x.abs()));
    let free = pinned.iter().filter(|p| !**p).count().max(if pinned.is_empty() { g.len() } else { 0 });
    let count = ((free * 3) as f32).max(1.0);
    let div = if peak > 0.0 { peak } else { 1.0 };
    let ms: f64 = g.iter().flatten().map(|x| f64::from(x / div).powi(2)).sum::<f64>() / f64::from(count);
    (peak * (ms as f32).max(tiny).sqrt()).max(tiny)
}

#[derive(Debug, Clone)]
pub struct Optimizer {
    pub net: Network,
    pub graph: MeshGraph,
    pub pinned: Vec<bool>,
    pub accel: Option<Arc<dyn Accelerator>>,
    pub accel_note: String,
}

impl Optimizer {
    pub fn new(net: Network, graph: MeshGraph, pinned: Vec<bool>) -> Optimizer {
        let (accel, accel_note) = match crate::accel::factory().map(|f| f.make(&net, &graph)) {
            Some(Ok(a)) => {
                let name = a.name();
                (Some(a), name)
            }
            Some(Err(e)) => (None, e),
            None => (None, String::new()),
        };
        Optimizer { net, graph, pinned, accel, accel_note }
    }

    pub fn history(&self) -> History {
        History::new(self.graph.vertices(), self.net.initial_scale())
    }

    pub fn features(&self, gradient: &[[f32; 3]], history: &History) -> (Vec<f32>, Vec<[f32; 3]>) {
        let n = gradient.len();
        let pinned = |i: usize| self.pinned.get(i).copied().unwrap_or(false);
        let raw: Vec<[f32; 3]> = (0..n).map(|i| if pinned(i) { [0.0; 3] } else { gradient[i] }).collect();
        let rms = free_rms(&raw, &self.pinned);
        let tiny = f32::MIN_POSITIVE;
        let scale = history.log_scale.map(|l| l.exp().max(tiny));
        let mut f = vec![0.0f32; n * 9];
        for i in 0..n {
            let row = &mut f[i * 9..i * 9 + 9];
            let p = pinned(i);
            for k in 0..3 {
                row[k] = soft_clip(raw[i][k] / rms);
                row[3 + k] = if p { 0.0 } else { soft_clip(history.last_gradient.get(i).map_or(0.0, |g| g[k]) / rms) };
                row[6 + k] = if p { 0.0 } else { soft_clip(history.last_update.get(i).map_or(0.0, |u| u[k]) / scale[k]) };
            }
        }
        (f, raw)
    }

    pub fn step(&self, gradient: &[[f32; 3]], history: &History) -> Step {
        let (features, raw_gradient) = self.features(gradient, history);
        let mut fast = None;
        if let Some(a) = &self.accel {
            let mut pooled = vec![0.0f32; crate::net::WIDTH];
            let mut dir = vec![0.0f32; gradient.len() * 3];
            if a.run(&features, &mut pooled, &mut dir).is_ok() {
                fast = Some((self.net.controller_pooled(&pooled), dir));
            }
        }
        let (c, direction) = match fast {
            Some(done) => done,
            None => {
                let (hidden, direction) = self.net.encode(&features, &self.graph);
                (self.net.controller(&hidden), direction)
            }
        };
        let mut log_scale = [0.0f32; 3];
        for k in 0..3 {
            log_scale[k] = (history.log_scale[k] + c[k]).max(MIN_LOG_SCALE);
        }
        let s = log_scale.map(f32::exp);
        let update = direction.as_chunks::<3>().0.iter().map(|d| [s[0] * d[0], s[1] * d[1], s[2] * d[2]]).collect();
        Step { update, raw_gradient, log_scale }
    }

    pub fn accept(history: &mut History, step: &Step, applied: Vec<[f32; 3]>, max_log_scale: Option<f32>) {
        history.last_gradient.clone_from(&step.raw_gradient);
        history.last_update = applied;
        history.log_scale = step.log_scale.map(|l| max_log_scale.map_or(l, |m| l.min(m)));
    }
}
