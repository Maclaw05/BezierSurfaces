use glam::{DMat3, DVec3};

/// Surface point with its tangent vectors and normal.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SurfacePoint {
    pub p: DVec3,
    pub pu: DVec3,
    pub pv: DVec3,
    pub n: DVec3,
}

impl SurfacePoint {
    pub fn rotated(&self, r: DMat3) -> Self {
        Self {
            p: r * self.p,
            pu: r * self.pu,
            pv: r * self.pv,
            n: (r * self.n).normalize_or_zero(),
        }
    }
}
