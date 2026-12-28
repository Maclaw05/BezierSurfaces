use glam::DVec2;

use super::{FrameBuffer, Lighting, Material, NormalMap, PolygonFiller, to_color32};
use crate::proj_core::geometry::Triangle;

fn cross(a: DVec2, b: DVec2) -> f64 {
    a.x * b.y - a.y * b.x
}

#[derive(Default)]
pub struct Rasterizer {
    filler: PolygonFiller,
}

impl Rasterizer {
    pub fn fill_triangle(
        &mut self,
        framebuffer: &mut FrameBuffer,
        triangle: &Triangle,
        lighting: &Lighting,
        material: &Material,
    ) {
        let normal_map = material.normal_map.active();
        let [va, vb, vc] = triangle.vertices;
        let [a, b, c] = [va.rotated, vb.rotated, vc.rotated];
        let screen = [a.p, b.p, c.p].map(|p| framebuffer.to_screen(p));
        let area = cross(screen[1] - screen[0], screen[2] - screen[0]);
        if area.abs() < 1e-12 {
            return; // triangle seen edge-on: its projection is a segment
        }

        let (width, height) = (framebuffer.width(), framebuffer.height());
        self.filler.fill(&screen, width, height, |x, y| {
            // Barycentric coordinates: ratios of the areas opposite the vertices.
            let pixel = DVec2::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
            let alpha = cross(screen[1] - pixel, screen[2] - pixel) / area;
            let beta = cross(screen[2] - pixel, screen[0] - pixel) / area;
            let gamma = 1.0 - alpha - beta;

            let z = alpha * a.p.z + beta * b.p.z + gamma * c.p.z;
            framebuffer.plot(x, y, z, || {
                // Computed only for pixels that passed the depth test.
                let point = alpha * a.p + beta * b.p + gamma * c.p;
                let u = alpha * va.u + beta * vb.u + gamma * vc.u;
                let v = alpha * va.v + beta * vb.v + gamma * vc.v;
                let mut normal = (alpha * a.n + beta * b.n + gamma * c.n).normalize_or_zero();
                if let Some(map) = normal_map {
                    let pu = alpha * a.pu + beta * b.pu + gamma * c.pu;
                    let pv = alpha * a.pv + beta * b.pv + gamma * c.pv;
                    normal = NormalMap::perturb(map.sample_normal(u, v), pu, pv, normal);
                }
                to_color32(lighting.shade(point, normal, material.color_at(u, v)))
            });
        });
    }
}
