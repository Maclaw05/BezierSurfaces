use glam::DVec3;

use super::SurfacePoint;
use super::forward_differences::{ForwardDifferences, derivative, power_basis};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezierSurface {
    control_points: [[DVec3; 4]; 4],
}

impl BezierSurface {
    pub fn from_rows_array(m: &[DVec3; 16]) -> Self {
        let mut control_points: [[DVec3; 4]; 4] = [[DVec3::default(); 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                control_points[i][j] = m[i * 4 + j];
            }
        }
        Self { control_points }
    }

    pub fn get_at(&self, row: usize, col: usize) -> DVec3 {
        self.control_points[row][col]
    }

    /// Computes surface points (P, Pu, Pv, N) on a regular parameter grid
    /// u = k/n, v = l/n (k, l = 0..=n).
    ///
    /// Rows and columns refer to the control point array `control_points[i][j]`:
    /// - row i, i.e. V[i][0..4], defines a Bézier curve in v: Qᵢ(v),
    /// - for a fixed v, the four points Q₀(v), …, Q₃(v), one from each row, are the
    ///   control points of a column: a Bézier curve in u lying on the surface.
    ///
    /// This reduces evaluating the surface to evaluating ordinary cubic Bézier curves
    /// (4 row curves and one column for each v), which is done with forward differences.
    pub fn evaluate_on_uv_grid(&self, n: usize) -> Vec<SurfacePoint> {
        let h = 1.0 / n as f64;

        let mut row_curves: [ForwardDifferences; 4] = std::array::from_fn(|i| {
            ForwardDifferences::new(power_basis(self.control_points[i]), h)
        });
        let mut row_curve_derivatives: [ForwardDifferences; 4] = std::array::from_fn(|i| {
            ForwardDifferences::new(derivative(power_basis(self.control_points[i])), h)
        });

        let mut grid = Vec::with_capacity((n + 1) * (n + 1));
        for _column in 0..=n {
            // Points of the row curves at the current v are the control points of the column.
            // In the same way, their derivatives give the curve Pv along the column.
            let column_points: [DVec3; 4] = row_curves.each_mut().map(|row| row.next_value());
            let column_dv_points: [DVec3; 4] =
                row_curve_derivatives.each_mut().map(|row| row.next_value());
            let column_coefficients: [DVec3; 4] = power_basis(column_points);

            let mut p_along_column = ForwardDifferences::new(column_coefficients, h);
            let mut pu_along_column = ForwardDifferences::new(derivative(column_coefficients), h);
            let mut pv_along_column = ForwardDifferences::new(power_basis(column_dv_points), h);

            for _point in 0..=n {
                let p = p_along_column.next_value();
                let pu = pu_along_column.next_value();
                let pv = pv_along_column.next_value();
                grid.push(SurfacePoint {
                    p,
                    pu,
                    pv,
                    n: pu.cross(pv).normalize_or_zero(),
                });
            }
        }
        grid
    }
}
