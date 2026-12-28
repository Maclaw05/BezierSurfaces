//! `to_ui` maps a scene point (after rotation) to an `egui` screen point.

use egui::{Color32, Painter, Pos2, Shape, Stroke};
use glam::{DMat3, DVec2, DVec3};

use super::light_path::LightPath;
use crate::proj_core::geometry::{BezierSurface, ClosedBSplineCurve, Mesh};
use crate::proj_core::rendering::{Light, to_color32};

const CURVE_SEGMENTS: usize = 200;
const CURVE_COLOR: Color32 = Color32::from_rgb(255, 230, 90);
const CURVE_POLYGON_COLOR: Color32 = Color32::from_gray(140);
const CONSTRUCTION_COLOR: Color32 = Color32::from_gray(100);

const MESH_COLORS: [Color32; 3] = [
    Color32::from_rgb(110, 190, 255),
    Color32::from_rgb(255, 170, 80),
    Color32::from_rgb(140, 220, 120),
];

const POLYGON_COLORS: [Color32; 3] = [
    Color32::from_rgb(255, 90, 90),
    Color32::from_rgb(210, 120, 255),
    Color32::from_rgb(255, 255, 255),
];

const LIGHT_COLOR: Color32 = Color32::from_rgb(255, 230, 90);
/// In scene units.
const SPOT_AXIS_LENGTH: f64 = 60.0;

/// Each edge is drawn as a separate segment, because `Shape::closed_line`
/// produces long spikes at the joints when the angles are very sharp.
pub fn paint_meshes(painter: &Painter, meshes: &[Mesh], to_ui: impl Fn(DVec3) -> Pos2) {
    for (mesh, &color) in meshes.iter().zip(MESH_COLORS.iter().cycle()) {
        let stroke = Stroke::new(1.0, color);
        painter.extend(mesh.triangles.iter().flat_map(|triangle| {
            let [a, b, c] = triangle.vertices.map(|vertex| to_ui(vertex.rotated.p));
            [[a, b], [b, c], [c, a]].map(|edge| Shape::line_segment(edge, stroke))
        }));
    }
}

pub fn paint_bezier_polygons(
    painter: &Painter,
    surfaces: &[BezierSurface],
    rotation: DMat3,
    to_ui: impl Fn(DVec3) -> Pos2,
) {
    for (surface, &color) in surfaces.iter().zip(POLYGON_COLORS.iter().cycle()) {
        let points: [[Pos2; 4]; 4] = std::array::from_fn(|i| {
            std::array::from_fn(|j| to_ui(rotation * surface.get_at(i, j)))
        });
        let stroke = Stroke::new(1.5, color);
        for i in 0..4 {
            for j in 0..4 {
                if j < 3 {
                    painter.line_segment([points[i][j], points[i][j + 1]], stroke);
                }
                if i < 3 {
                    painter.line_segment([points[i][j], points[i + 1][j]], stroke);
                }
            }
        }
        for &point in points.as_flattened() {
            painter.circle_filled(point, 3.5, color);
        }
    }
}

pub fn paint_light_curve(
    painter: &Painter,
    light: &LightPath,
    highlighted: Option<usize>,
    to_ui: impl Fn(DVec2) -> Pos2,
) {
    let points: Vec<Pos2> = light.control_points().iter().map(|&p| to_ui(p)).collect();
    painter.extend(Shape::dashed_line(
        &[points.as_slice(), &points[..1]].concat(),
        Stroke::new(1.0, CURVE_POLYGON_COLOR),
        6.0,
        4.0,
    ));

    if let Some(bspline) = light.bspline() {
        paint_bspline_construction(painter, bspline, &to_ui);
    }

    let samples = (0..=CURVE_SEGMENTS)
        .map(|k| to_ui(light.point_at(k as f64 / CURVE_SEGMENTS as f64)))
        .collect();
    painter.add(Shape::line(samples, Stroke::new(1.5, CURVE_COLOR)));

    for (index, &point) in points.iter().enumerate() {
        let radius = if highlighted == Some(index) { 7.0 } else { 4.5 };
        painter.circle_filled(point, radius, CURVE_POLYGON_COLOR);
        painter.circle_stroke(point, radius, Stroke::new(1.0, Color32::BLACK));
    }
}

fn paint_bspline_construction(
    painter: &Painter,
    bspline: &ClosedBSplineCurve,
    to_ui: &impl Fn(DVec2) -> Pos2,
) {
    let n = bspline.segment_count();
    for i in 0..n {
        let (_, before) = bspline.thirds(i + n - 1);
        let (after, b) = bspline.thirds(i);
        painter.line_segment(
            [to_ui(before), to_ui(after)],
            Stroke::new(1.0, CONSTRUCTION_COLOR),
        );
        painter.circle_filled(to_ui(after), 2.5, CONSTRUCTION_COLOR);
        painter.circle_filled(to_ui(b), 2.5, CONSTRUCTION_COLOR);
        painter.circle_filled(to_ui(bspline.junction(i)), 3.0, CURVE_COLOR);
    }
}

pub fn paint_light(painter: &Painter, light: &Light, to_ui: impl Fn(DVec3) -> Pos2) {
    let position = to_ui(light.position);
    let fill = match light.spot {
        None => LIGHT_COLOR,
        Some(spot) => {
            let axis_end = to_ui(light.position + SPOT_AXIS_LENGTH * spot.direction);
            painter.line_segment(
                [position, axis_end],
                Stroke::new(2.0, to_color32(light.color)),
            );
            to_color32(light.color)
        }
    };
    painter.circle_filled(position, 6.0, fill);
    painter.circle_stroke(position, 6.0, Stroke::new(1.5, Color32::BLACK));
}
