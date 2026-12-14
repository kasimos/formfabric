use glam::DVec3;

use crate::solver::Solver;

impl Solver {
    /// The end-of-frame corrections of the cpu path, for positions stepped by another
    /// solver (the gpu one): body points that crossed the cloth push their faces back out,
    /// then latched seams are closed and set outside the body. Uses the colliders, pins
    /// and seam latches of this solver. Writes the corrected positions into `p` and
    /// returns the vertices it moved.
    pub fn correct(&mut self, p: &mut [[f32; 3]]) -> Vec<u32> {
        if p.len() != self.x.len() {
            return Vec::new();
        }
        for (x, q) in self.x.iter_mut().zip(p.iter()) {
            *x = DVec3::new(f64::from(q[0]), f64::from(q[1]), f64::from(q[2]));
        }
        let pre = self.x.clone();
        for c in self.contact.iter_mut() {
            *c = None;
        }
        if !self.colliders.is_empty() {
            self.push_faces(&pre);
        }
        self.hold_seams();
        let mut moved = Vec::new();
        for (i, (x, q)) in self.x.iter().zip(p.iter_mut()).enumerate() {
            if (*x - pre[i]).length_squared() > 1.0e-8 {
                *q = [x.x as f32, x.y as f32, x.z as f32];
                moved.push(i as u32);
            }
        }
        moved
    }
}
