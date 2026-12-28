use glam::DVec3;

/// Coefficients `[a, b, c, d]` of the polynomial a·t³ + b·t² + c·t + d equal to
/// the cubic Bézier curve with control points `p` (power basis).
pub fn power_basis(p: [DVec3; 4]) -> [DVec3; 4] {
    [
        -p[0] + 3.0 * p[1] - 3.0 * p[2] + p[3],
        3.0 * p[0] - 6.0 * p[1] + 3.0 * p[2],
        3.0 * (p[1] - p[0]),
        p[0],
    ]
}

pub fn derivative([a, b, c, _]: [DVec3; 4]) -> [DVec3; 4] {
    [DVec3::ZERO, 3.0 * a, 2.0 * b, c]
}

/// Generates successive polynomial values at t = 0, h, 2h, …
pub struct ForwardDifferences {
    value: DVec3,
    delta1: DVec3,
    delta2: DVec3,
    delta3: DVec3,
}

impl ForwardDifferences {
    pub fn new([a, b, c, d]: [DVec3; 4], h: f64) -> Self {
        let (h2, h3) = (h * h, h * h * h);
        Self {
            value: d,
            delta1: a * h3 + b * h2 + c * h,
            delta2: 6.0 * h3 * a + 2.0 * h2 * b,
            delta3: 6.0 * h3 * a,
        }
    }

    pub fn next_value(&mut self) -> DVec3 {
        let value = self.value;
        self.value += self.delta1;
        self.delta1 += self.delta2;
        self.delta2 += self.delta3;
        value
    }
}
