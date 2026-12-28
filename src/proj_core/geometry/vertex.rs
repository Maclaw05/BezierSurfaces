use glam::DMat3;

use super::SurfacePoint;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex {
    pub original: SurfacePoint,
    pub rotated: SurfacePoint,
    pub u: f64,
    pub v: f64,
}

impl Vertex {
    pub fn new(original: SurfacePoint, u: f64, v: f64) -> Self {
        Self {
            original,
            rotated: original,
            u,
            v,
        }
    }

    pub fn rotate(&mut self, r: DMat3) {
        self.rotated = self.original.rotated(r);
    }
}
