use crate::collide::Prepared;
use crate::Collider;

/// Largest collider travel allowed in one substep, in millimetres: under half a
/// typical cloth triangle, so a finger cannot pass between cloth points.
const STEP_MM: f32 = 6.0;
const MAX_SPLIT: u32 = 8;

pub fn split(from: &[Collider], to: &[Collider]) -> u32 {
    let mut far = 0.0f32;
    for (a, b) in from.iter().zip(to) {
        if let (Collider::Mesh { positions: p, .. }, Collider::Mesh { positions: q, .. }) = (a, b) {
            for (x, y) in p.iter().zip(q) {
                let d = (x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2) + (x[2] - y[2]).powi(2);
                far = far.max(d);
            }
        }
    }
    ((far.sqrt() / STEP_MM).ceil() as u32).clamp(1, MAX_SPLIT)
}

pub fn lerp(from: &[Collider], to: &[Collider], t: f32) -> Vec<Collider> {
    from.iter()
        .zip(to)
        .map(|(a, b)| match (a, b) {
            (Collider::Mesh { positions: p, .. }, Collider::Mesh { positions: q, triangles }) if p.len() == q.len() => {
                let positions = p.iter().zip(q).map(|(x, y)| [x[0] + (y[0] - x[0]) * t, x[1] + (y[1] - x[1]) * t, x[2] + (y[2] - x[2]) * t]).collect();
                Collider::Mesh { positions, triangles: triangles.clone() }
            }
            _ => b.clone(),
        })
        .collect()
}

pub(crate) fn between(from: &[Collider], to: &[Collider], t: f32) -> Vec<Prepared> {
    from.iter()
        .zip(to)
        .map(|(a, b)| match (a, b) {
            (Collider::Mesh { positions: p, .. }, Collider::Mesh { positions: q, triangles }) => {
                let positions = p.iter().zip(q).map(|(x, y)| [x[0] + (y[0] - x[0]) * t, x[1] + (y[1] - x[1]) * t, x[2] + (y[2] - x[2]) * t]).collect();
                Prepared::from_collider(&Collider::Mesh { positions, triangles: triangles.clone() })
            }
            _ => Prepared::from_collider(b),
        })
        .collect()
}
