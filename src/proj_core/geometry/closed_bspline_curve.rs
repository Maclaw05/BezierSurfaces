use glam::DVec2;

use super::closed_bezier_curve::de_casteljau;

#[derive(Clone, Debug, PartialEq)]
pub struct ClosedBSplineCurve {
    points: Vec<DVec2>,
}

impl ClosedBSplineCurve {
    pub const MIN_POINTS: usize = 6;

    pub fn new(points: Vec<DVec2>) -> Self {
        assert!(
            points.len() >= Self::MIN_POINTS,
            "a closed curve needs at least {} distinct points",
            Self::MIN_POINTS
        );
        Self { points }
    }

    pub fn control_points(&self) -> &[DVec2] {
        &self.points
    }

    pub fn set_control_point(&mut self, index: usize, point: DVec2) {
        self.points[index] = point;
    }

    pub fn segment_count(&self) -> usize {
        self.points.len()
    }

    fn point(&self, i: usize) -> DVec2 {
        self.points[i % self.points.len()]
    }

    /// Points A_i, B_i dividing the side P_i P_{i+1} into thirds.
    pub fn thirds(&self, i: usize) -> (DVec2, DVec2) {
        let (start, end) = (self.point(i), self.point(i + 1));
        (start.lerp(end, 1.0 / 3.0), start.lerp(end, 2.0 / 3.0))
    }

    /// Point where segments i-1 and i join.
    pub fn junction(&self, i: usize) -> DVec2 {
        let n = self.points.len();
        let (_, before) = self.thirds(i + n - 1);
        let (after, _) = self.thirds(i);
        before.midpoint(after)
    }

    pub fn segment(&self, i: usize) -> [DVec2; 4] {
        let (a, b) = self.thirds(i);
        [self.junction(i), a, b, self.junction(i + 1)]
    }

    pub fn segment_point(&self, i: usize, u: f64) -> DVec2 {
        de_casteljau(&mut self.segment(i), u)
    }

    /// Maps the parameter t of the whole curve to a segment and its own parameter u.
    /// Each segment covers 1/n of the range of t.
    pub fn locate(&self, t: f64) -> (usize, f64) {
        let n = self.segment_count();
        let s = t.rem_euclid(1.0) * n as f64;
        let segment = (s.floor() as usize).min(n - 1);
        (segment, s - segment as f64)
    }

    pub fn point_at(&self, t: f64) -> DVec2 {
        let (segment, u) = self.locate(t);
        self.segment_point(segment, u)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> ClosedBSplineCurve {
        ClosedBSplineCurve::new(vec![
            DVec2::new(0.0, 0.0),
            DVec2::new(300.0, -40.0),
            DVec2::new(250.0, 200.0),
            DVec2::new(90.0, 330.0),
            DVec2::new(-120.0, 260.0),
            DVec2::new(-280.0, 60.0),
            DVec2::new(-150.0, -200.0),
        ])
    }

    #[test]
    fn segments_join_into_closed_curve() {
        let curve = curve();
        let n = curve.segment_count();
        for i in 0..n {
            let end = curve.segment_point(i, 1.0);
            let next_start = curve.segment_point((i + 1) % n, 0.0);
            assert!(
                end.distance(next_start) < 1e-9,
                "gap between segments {i} and {}",
                i + 1
            );
        }
    }

    /// Checks that the geometric construction yields a uniform cubic B-spline,
    /// whose junction points are (Pᵢ₋₁ + 4Pᵢ + Pᵢ₊₁) / 6.
    #[test]
    fn junctions_match_uniform_cubic_bspline() {
        let curve = curve();
        let p = curve.control_points();
        let n = p.len();
        for i in 0..n {
            let expected = (p[(i + n - 1) % n] + 4.0 * p[i] + p[(i + 1) % n]) / 6.0;
            assert!(curve.junction(i).distance(expected) < 1e-9);
        }
    }

    #[test]
    fn global_parameter_walks_through_segments() {
        let curve = curve();
        let n = curve.segment_count() as f64;
        assert_eq!(curve.locate(0.0), (0, 0.0));
        let (segment, u) = curve.locate(2.5 / n);
        assert_eq!(segment, 2);
        assert!((u - 0.5).abs() < 1e-9);
        assert_eq!(curve.locate(1.0), (0, 0.0));
    }
}
