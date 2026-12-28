use std::sync::Arc;

use glam::DVec3;

use super::Texture;

#[derive(Clone)]
pub struct Material {
    pub use_texture: bool,
    pub color: DVec3,
    pub texture: Option<Arc<Texture>>,
    pub normal_map: NormalMap,
}

impl Material {
    pub fn color_at(&self, u: f64, v: f64) -> DVec3 {
        match (&self.texture, self.use_texture) {
            (Some(texture), true) => texture.sample_color(u, v),
            _ => self.color,
        }
    }
}

impl PartialEq for Material {
    fn eq(&self, other: &Self) -> bool {
        self.use_texture == other.use_texture
            && self.color == other.color
            && same_texture(&self.texture, &other.texture)
            && self.normal_map == other.normal_map
    }
}

#[derive(Clone, Default)]
pub struct NormalMap {
    pub enabled: bool,
    pub texture: Option<Arc<Texture>>,
}

impl NormalMap {
    pub fn active(&self) -> Option<&Texture> {
        self.texture.as_deref().filter(|_| self.enabled)
    }

    /// Modified normal vector: N = M · N_texture
    pub fn perturb(n_texture: DVec3, pu: DVec3, pv: DVec3, n: DVec3) -> DVec3 {
        let m = glam::DMat3::from_cols(pu.normalize_or_zero(), pv.normalize_or_zero(), n);
        (m * n_texture).normalize_or_zero()
    }
}

impl PartialEq for NormalMap {
    fn eq(&self, other: &Self) -> bool {
        self.enabled == other.enabled && same_texture(&self.texture, &other.texture)
    }
}

fn same_texture(a: &Option<Arc<Texture>>, b: &Option<Arc<Texture>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}
