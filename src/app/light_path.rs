use std::ops::RangeInclusive;

use egui::Pos2;
use glam::{DVec2, DVec3};

use crate::proj_core::geometry::{ClosedBSplineCurve, ClosedBezierCurve};
use crate::proj_core::rendering::Light;

/// Together with the closing point V6 = V0 this gives 7 control points.
const DEFAULT_POINTS: usize = 6;
const DEFAULT_RADIUS: f64 = 300.0;

const PERIOD_RANGE: RangeInclusive<f64> = 2.0..=30.0;
const Z_RANGE: RangeInclusive<f64> = 0.0..=1000.0;

const SPOT_COLORS: [DVec3; 3] = [DVec3::X, DVec3::Y, DVec3::Z];
const SPOT_TARGET: DVec3 = DVec3::ZERO;
const SPOT_EXPONENT_RANGE: RangeInclusive<f64> = 1.0..=100.0;

const GRAB_RADIUS: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveKind {
    Bezier,
    BSpline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightMode {
    Single,
    RgbSpots,
}

pub struct LightPath {
    /// Both curves share the same control points; `kind` selects the one the light follows.
    bezier: ClosedBezierCurve,
    bspline: ClosedBSplineCurve,
    pub kind: CurveKind,
    pub mode: LightMode,
    pub spot_exponent: f64,
    /// Current position on the curve.
    pub t: f64,
    /// Height of the plane containing the curve.
    pub z: f64,
    pub animate: bool,
    /// Time of one lap in seconds.
    pub period: f64,
    pub show_curve: bool,
    pub dragged_point: Option<usize>,
}

impl Default for LightPath {
    fn default() -> Self {
        let bezier = ClosedBezierCurve::regular(DEFAULT_POINTS, DEFAULT_RADIUS);
        let bspline = ClosedBSplineCurve::new(bezier.control_points().to_vec());
        Self {
            bezier,
            bspline,
            kind: CurveKind::Bezier,
            mode: LightMode::Single,
            spot_exponent: 20.0,
            t: 0.0,
            z: 400.0,
            animate: true,
            period: 10.0,
            show_curve: true,
            dragged_point: None,
        }
    }
}

impl LightPath {
    pub fn advance(&mut self, dt: f64) {
        if self.animate {
            self.t = (self.t + dt / self.period).fract();
        }
    }

    pub fn control_points(&self) -> &[DVec2] {
        self.bezier.control_points()
    }

    pub fn set_control_point(&mut self, index: usize, point: DVec2) {
        self.bezier.set_control_point(index, point);
        self.bspline.set_control_point(index, point);
    }

    pub fn bspline(&self) -> Option<&ClosedBSplineCurve> {
        (self.kind == CurveKind::BSpline).then_some(&self.bspline)
    }

    pub fn point_at(&self, t: f64) -> DVec2 {
        match self.kind {
            CurveKind::Bezier => self.bezier.point_at(t),
            CurveKind::BSpline => self.bspline.point_at(t),
        }
    }

    fn position_at(&self, t: f64) -> DVec3 {
        self.point_at(t.rem_euclid(1.0)).extend(self.z)
    }

    /// How far the parameter of the k-th spotlight is ahead of t. On the Bézier curve the
    /// spotlights are evenly spaced: 0, 1/3, 2/3. On the B-spline they are shifted by whole
    /// segments ⌊k·n/3⌋, so that all of them start their segment at u = 0.
    fn spot_offset(&self, k: usize) -> f64 {
        match self.kind {
            CurveKind::Bezier => k as f64 / SPOT_COLORS.len() as f64,
            CurveKind::BSpline => {
                let segments = self.bspline.segment_count();
                (k * segments / SPOT_COLORS.len()) as f64 / segments as f64
            }
        }
    }

    pub fn lights(&self, color: DVec3) -> Vec<Light> {
        match self.mode {
            LightMode::Single => vec![Light::point(self.position_at(self.t), color)],
            LightMode::RgbSpots => SPOT_COLORS
                .iter()
                .enumerate()
                .map(|(k, &spot_color)| {
                    let position = self.position_at(self.t + self.spot_offset(k));
                    let direction = SPOT_TARGET - position;
                    Light::spot(position, spot_color, direction, self.spot_exponent)
                })
                .collect(),
        }
    }

    pub fn point_under(&self, pointer: Pos2, to_ui: impl Fn(DVec2) -> Pos2) -> Option<usize> {
        if !self.show_curve {
            return None;
        }
        self.control_points()
            .iter()
            .map(|&point| to_ui(point).distance(pointer))
            .enumerate()
            .filter(|&(_, distance)| distance <= GRAB_RADIUS)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Curve:");
            ui.radio_value(&mut self.kind, CurveKind::Bezier, "Bézier");
            ui.radio_value(&mut self.kind, CurveKind::BSpline, "B-spline");
        });
        ui.horizontal(|ui| {
            ui.label("Sources:");
            ui.radio_value(&mut self.mode, LightMode::Single, "single light");
            ui.radio_value(&mut self.mode, LightMode::RgbSpots, "3 RGB spotlights");
        });
        if self.mode == LightMode::RgbSpots {
            ui.add(
                egui::Slider::new(&mut self.spot_exponent, SPOT_EXPONENT_RANGE).text("spotlight n"),
            );
            ui.weak("I = I_L·cosⁿ(α), spotlights aim at the scene center.");
        }
        ui.checkbox(&mut self.animate, "Animation");
        ui.add(
            egui::Slider::new(&mut self.period, PERIOD_RANGE)
                .text("lap time [s]")
                .fixed_decimals(1),
        );
        ui.add_enabled(
            !self.animate,
            egui::Slider::new(&mut self.t, 0.0..=1.0).text("position t"),
        );
        if let Some(bspline) = self.bspline() {
            let (segment, u) = bspline.locate(self.t);
            ui.weak(format!("segment i = {segment}, u = {u:.2}"));
        }
        ui.add(egui::Slider::new(&mut self.z, Z_RANGE).text("light z"));
        ui.checkbox(&mut self.show_curve, "Show and edit curve");
        if self.show_curve {
            ui.label("Drag a control point of the curve to move it.");
        }
    }
}
