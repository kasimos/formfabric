use crate::graph::MeshGraph;
use crate::math::{gelu, layer_norm, linear, silu};
use crate::weights::Weights;

pub const WIDTH: usize = 96;
const HIDDEN: usize = 384;
const EPS: f32 = 1e-5;

#[derive(Debug, Clone)]
pub struct Network {
    w: Weights,
}

fn transposed(mut w: Weights) -> Weights {
    for t in w.tensors.values_mut() {
        if let [rows, cols] = t.shape[..] {
            t.data = crate::math::transpose(&t.data, rows, cols);
        }
    }
    w
}

fn each<F>(n: usize, out: &mut [f32], width: usize, f: F)
where
    F: Fn(usize, &mut [f32]) + Sync + Send,
{
    #[cfg(all(feature = "rayon", not(target_arch = "wasm32")))]
    {
        use rayon::prelude::*;
        if n >= 512 {
            out.par_chunks_mut(width).enumerate().for_each(|(i, row)| f(i, row));
            return;
        }
    }
    for (i, row) in out.chunks_mut(width).enumerate().take(n) {
        f(i, row);
    }
}

impl Network {
    pub fn new(weights: Weights) -> Network {
        Network { w: transposed(weights) }
    }

    pub fn initial_scale(&self) -> f32 {
        self.w.initial_scale
    }

    pub fn parameter_count(&self) -> usize {
        self.w.parameter_count()
    }

    pub fn encode(&self, features: &[f32], graph: &MeshGraph) -> (Vec<f32>, Vec<f32>) {
        let n = features.len() / 9;
        let w = &self.w;
        let mut h0 = vec![0.0f32; n * WIDTH];
        each(n, &mut h0, WIDTH, |i, row| {
            let mut a = [0.0f32; WIDTH];
            linear(w.get("input_encoder.0.weight"), w.get("input_encoder.0.bias"), &features[i * 9..i * 9 + 9], &mut a);
            for x in a.iter_mut() {
                *x = silu(*x);
            }
            linear(w.get("input_encoder.2.weight"), w.get("input_encoder.2.bias"), &a, row);
        });
        let mut n1 = vec![0.0f32; n * WIDTH];
        each(n, &mut n1, WIDTH, |i, row| layer_norm(&h0[i * WIDTH..(i + 1) * WIDTH], w.get("blocks.0.norm1.weight"), w.get("blocks.0.norm1.bias"), EPS, row));
        let mut out = vec![0.0f32; n * WIDTH];
        each(n, &mut out, WIDTH, |i, row| {
            let mut mean = [0.0f32; WIDTH];
            let nb = graph.of(i);
            for &j in nb {
                for (m, x) in mean.iter_mut().zip(&n1[j as usize * WIDTH..(j as usize + 1) * WIDTH]) {
                    *m += x;
                }
            }
            let inv = 1.0 / nb.len().max(1) as f32;
            for m in mean.iter_mut() {
                *m *= inv;
            }
            let mut h = [0.0f32; WIDTH];
            linear(w.get("blocks.0.projection.weight"), w.get("blocks.0.projection.bias"), &mean, &mut h);
            for (x, base) in h.iter_mut().zip(&h0[i * WIDTH..(i + 1) * WIDTH]) {
                *x += base;
            }
            let mut z = [0.0f32; WIDTH];
            layer_norm(&h, w.get("blocks.0.norm2.weight"), w.get("blocks.0.norm2.bias"), EPS, &mut z);
            let mut wide = [0.0f32; HIDDEN];
            linear(w.get("blocks.0.mlp.0.weight"), w.get("blocks.0.mlp.0.bias"), &z, &mut wide);
            for x in wide.iter_mut() {
                *x = gelu(*x);
            }
            let mut back = [0.0f32; WIDTH];
            linear(w.get("blocks.0.mlp.2.weight"), w.get("blocks.0.mlp.2.bias"), &wide, &mut back);
            for (x, b) in h.iter_mut().zip(&back) {
                *x += b;
            }
            layer_norm(&h, w.get("output_norm.weight"), w.get("output_norm.bias"), EPS, row);
        });
        let mut dir = vec![0.0f32; n * 3];
        each(n, &mut dir, 3, |i, row| {
            let mut a = [0.0f32; WIDTH];
            linear(w.get("direction_head.0.weight"), w.get("direction_head.0.bias"), &out[i * WIDTH..(i + 1) * WIDTH], &mut a);
            for x in a.iter_mut() {
                *x = silu(*x);
            }
            linear(w.get("direction_head.2.weight"), w.get("direction_head.2.bias"), &a, row);
            for x in row.iter_mut() {
                *x = x.tanh();
            }
        });
        (out, dir)
    }

    pub fn weights(&self) -> &Weights {
        &self.w
    }

    pub fn controller(&self, hidden: &[f32]) -> [f32; 3] {
        let n = (hidden.len() / WIDTH).max(1);
        let mut pool = [0.0f64; WIDTH];
        for row in hidden.as_chunks::<WIDTH>().0 {
            for (p, x) in pool.iter_mut().zip(row) {
                *p += f64::from(*x);
            }
        }
        let pool: Vec<f32> = pool.iter().map(|p| (p / n as f64) as f32).collect();
        self.controller_pooled(&pool)
    }

    pub fn controller_pooled(&self, pool: &[f32]) -> [f32; 3] {
        let mut a = [0.0f32; WIDTH];
        linear(self.w.get("scale_head.0.weight"), self.w.get("scale_head.0.bias"), pool, &mut a);
        for x in a.iter_mut() {
            *x = silu(*x);
        }
        let mut c = [0.0f32; 3];
        linear(self.w.get("scale_head.2.weight"), self.w.get("scale_head.2.bias"), &a, &mut c);
        c.map(|x| 2.0 * (x / 2.0).tanh() - 1.0)
    }
}
