use glam::DVec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub direction: DVec3,
    pub exponent: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub position: DVec3,
    pub color: DVec3,
    /// `None` for a point light.
    pub spot: Option<Spot>,
}

impl Light {
    pub fn point(position: DVec3, color: DVec3) -> Self {
        Self {
            position,
            color,
            spot: None,
        }
    }

    pub fn spot(position: DVec3, color: DVec3, direction: DVec3, exponent: f64) -> Self {
        Self {
            position,
            color,
            spot: Some(Spot {
                direction: direction.normalize_or_zero(),
                exponent,
            }),
        }
    }

    /// I_L * cos(alpha)^n
    pub fn intensity_at(&self, point: DVec3) -> DVec3 {
        match self.spot {
            None => self.color,
            Some(spot) => {
                let to_point = (point - self.position).normalize_or_zero();
                let cos_alpha = spot.direction.dot(to_point).max(0.0);
                self.color * cos_alpha.powf(spot.exponent)
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lighting {
    pub kd: f64,
    pub ks: f64,
    pub m: f64,
    /// I_L picked in the UI (used by the single point light).
    pub light_color: DVec3,
    pub lights: Vec<Light>,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            kd: 0.7,
            ks: 0.4,
            m: 20.0,
            light_color: DVec3::ONE,
            lights: vec![Light::point(DVec3::new(-150.0, 150.0, 400.0), DVec3::ONE)],
        }
    }
}

impl Lighting {
    pub const VIEW: DVec3 = DVec3::Z;

    pub fn shade(&self, point: DVec3, normal: DVec3, object_color: DVec3) -> DVec3 {
        let n = if normal.dot(Self::VIEW) < 0.0 {
            -normal
        } else {
            normal
        };
        self.lights.iter().fold(DVec3::ZERO, |sum, light| {
            sum + self.shade_one(light, point, n, object_color)
        })
    }

    /// Contribution of one light: I = kd·I_L·I_O·cos(N, L) + ks·I_L·I_O·cosᵐ(V, R)
    fn shade_one(&self, light: &Light, point: DVec3, n: DVec3, object_color: DVec3) -> DVec3 {
        let l = (light.position - point).normalize_or_zero();
        let n_dot_l = n.dot(l);
        let r = (2.0 * n_dot_l * n - l).normalize_or_zero();

        let diffuse = n_dot_l.max(0.0);
        let specular = if n_dot_l > 0.0 {
            Self::VIEW.dot(r).max(0.0).powf(self.m)
        } else {
            0.0
        };
        light.intensity_at(point) * object_color * (self.kd * diffuse + self.ks * specular)
    }
}
