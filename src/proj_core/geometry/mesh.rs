use glam::DMat3;

use crate::proj_core::geometry::bezier_surface::BezierSurface;

use super::{Triangle, Vertex};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub triangles: Vec<Triangle>,
}

impl Mesh {
    pub fn rotate(&mut self, r: DMat3) {
        for triangle in &mut self.triangles {
            for vertex in &mut triangle.vertices {
                vertex.rotate(r);
            }
        }
    }

    pub fn new(n: usize, bezier_surface: &BezierSurface) -> Mesh {
        let grid = bezier_surface.evaluate_on_uv_grid(n);

        let at = |k: usize, l: usize| {
            Vertex::new(
                grid[l * (n + 1) + k],
                k as f64 / n as f64,
                l as f64 / n as f64,
            )
        };

        let mut triangles = Vec::with_capacity(2 * n * n);
        for l in 0..n {
            for k in 0..n {
                let (a, b, c, d) = (at(k, l), at(k + 1, l), at(k + 1, l + 1), at(k, l + 1));
                triangles.push(Triangle::new(a, b, c));
                triangles.push(Triangle::new(a, c, d));
            }
        }
        Mesh { triangles }
    }
}
