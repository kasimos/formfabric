use glam::DVec3;

use crate::collide::resolve;
use crate::energy::LinkElem;
use crate::solver::Solver;

const PASSES: usize = 10;
const ROUNDS: usize = 3;
const LATCH_MM: f64 = 5.0;

fn gap_of(x: &[DVec3], l: &LinkElem) -> DVec3 {
    (0..l.n).map(|s| x[l.v[s] as usize] * l.c[s]).sum()
}

impl Solver {
    /// Sewn seams do not open. A seam (a link of rest length zero) latches once its sides
    /// have come within the closing gap (or 5 mm, where the fabric holds them a little
    /// apart). From then on, after every substep and every frame, its sides are brought
    /// together, each moving by its share of the inverse mass, and the joined point is
    /// set outside the bodies as one, so a seam lying on the body is not pushed apart by
    /// its two sides finding different surfaces. Seams that share a vertex settle over a
    /// few rounds of closing and setting out. Not for the Neural method: its crossing
    /// tracker (DAT) keeps seams shut on its own, and moving vertices behind its back
    /// makes it read the cloth as tangled.
    pub(crate) fn hold_seams(&mut self) {
        if self.params.method == crate::Method::Neural {
            return;
        }
        if self.seam_held.len() != self.model.links.len() {
            self.seam_held = vec![false; self.model.links.len()];
        }
        let latch = f64::from(self.params.close_gap).max(LATCH_MM);
        for (i, l) in self.model.links.iter().enumerate() {
            if !self.seam_held[i] && l.rest <= 0.0 && gap_of(&self.x, l).length() <= latch {
                self.seam_held[i] = true;
            }
        }
        if !self.seam_held.iter().any(|h| *h) {
            return;
        }
        for _ in 0..ROUNDS {
            self.close_held();
            if self.colliders.is_empty() || !self.set_out_held() {
                return;
            }
        }
        self.close_held();
    }

    fn close_held(&mut self) {
        for _ in 0..PASSES {
            let mut any = false;
            for (i, l) in self.model.links.iter().enumerate() {
                if !self.seam_held[i] {
                    continue;
                }
                let d = gap_of(&self.x, l);
                if d.length_squared() < 1.0e-12 {
                    continue;
                }
                let w = |s: usize| if self.pinned[l.v[s] as usize] { 0.0 } else { self.inv_mass[l.v[s] as usize] };
                let denom: f64 = (0..l.n).map(|s| w(s) * l.c[s] * l.c[s]).sum();
                if denom < 1.0e-12 {
                    continue;
                }
                for s in 0..l.n {
                    self.x[l.v[s] as usize] -= d * (w(s) * l.c[s] / denom);
                }
                any = true;
            }
            if !any {
                break;
            }
        }
    }

    fn set_out_held(&mut self) -> bool {
        let offset = self.params.skin_offset.max(0.0) as f64;
        let mut moved = false;
        for (i, l) in self.model.links.iter().enumerate() {
            if !self.seam_held[i] {
                continue;
            }
            let a = l.v[0] as usize;
            let (out, _) = resolve(&self.colliders, self.x[a], offset);
            if (out - self.x[a]).length_squared() < 1.0e-12 {
                continue;
            }
            let q: DVec3 = (1..l.n).map(|s| self.x[l.v[s] as usize] * -l.c[s]).sum();
            if !self.pinned[a] {
                self.x[a] = out;
            }
            let back = out - q;
            for s in 1..l.n {
                let v = l.v[s] as usize;
                if !self.pinned[v] {
                    self.x[v] += back;
                }
            }
            moved = true;
        }
        moved
    }
}
