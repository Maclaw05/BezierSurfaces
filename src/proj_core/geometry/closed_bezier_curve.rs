use glam::DVec2;

#[derive(Clone, Debug, PartialEq)]
pub struct ClosedBezierCurve {
    points: Vec<DVec2>,
}

impl ClosedBezierCurve {
    pub const MIN_POINTS: usize = 6;

    pub fn new(points: Vec<DVec2>) -> Self {
        assert!(
            points.len() >= Self::MIN_POINTS,
            "a closed curve needs at least {} distinct points",
            Self::MIN_POINTS
        );
        Self { points }
    }

    /// Points evenly spaced on a circle, starting from the top.
    pub fn regular(count: usize, radius: f64) -> Self {
        Self::new(
            (0..count)
                .map(|k| {
                    let angle = std::f64::consts::FRAC_PI_2
                        + std::f64::consts::TAU * k as f64 / count as f64;
                    radius * DVec2::new(angle.cos(), angle.sin())
                })
                .collect(),
        )
    }

    pub fn control_points(&self) -> &[DVec2] {
        &self.points
    }

    pub fn set_control_point(&mut self, index: usize, point: DVec2) {
        self.points[index] = point;
    }

    pub fn point_at(&self, t: f64) -> DVec2 {
        let mut points: Vec<DVec2> = self
            .points
            .iter()
            .copied()
            .chain([self.points[0]])
            .collect();
        de_casteljau(&mut points, t)
    }
}

pub(super) fn de_casteljau(points: &mut [DVec2], t: f64) -> DVec2 {
    for level_len in (1..points.len()).rev() {
        for i in 0..level_len {
            points[i] = points[i].lerp(points[i + 1], t);
        }
    }
    points[0]
}
