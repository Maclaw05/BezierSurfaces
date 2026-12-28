use std::ops::RangeInclusive;
use std::path::Path;

use egui::{Color32, CursorIcon, Pos2, Rect, Sense, TextureHandle, TextureOptions, Vec2};
use glam::{DMat3, DQuat, DVec2, DVec3};

use crate::proj_core::geometry::{BezierSurface, Mesh};
use crate::proj_core::rendering::{FrameBuffer, Lighting, Material, Rasterizer};

mod appearance;
mod light_path;
mod overlays;
mod surface_file_picker;
use appearance::Appearance;
use light_path::{LightMode, LightPath};
use surface_file_picker::SurfaceFilePicker;

const BACKGROUND: Color32 = Color32::from_rgb(30, 30, 30);

/// Radians per pixel of mouse movement.
const MOUSE_SENSITIVITY: f64 = 0.01;

const DEFAULT_SURFACES_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/surfaces.txt");

const DEFAULT_TEXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/textures/floor.png");
const DEFAULT_NORMAL_MAP: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/data/textures/floorNormal.png");

const DIVISIONS_RANGE: RangeInclusive<usize> = 1..=50;
const DEFAULT_DIVISIONS: usize = 10;

/// In seconds.
const MAX_ANIMATION_STEP: f32 = 0.1;

/// Everything the filled image depends on; it is re-rendered only when this changes.
#[derive(PartialEq)]
struct RenderKey {
    orientation: DQuat,
    size: [usize; 2],
    meshes_version: u64,
    lighting: Lighting,
    materials: Vec<Material>,
}

pub struct App {
    orientation: DQuat,
    surface_file: SurfaceFilePicker,
    surfaces: Vec<BezierSurface>,
    /// Each surface is split into n×n cells, i.e. 2n² triangles.
    divisions: usize,
    meshes: Vec<Mesh>,
    /// Incremented on every mesh rebuild.
    meshes_version: u64,
    /// Orientation for which the rotated vertices were computed.
    meshes_orientation: Option<DQuat>,
    show_polygon: bool,
    show_mesh: bool,
    show_fill: bool,
    lighting: Lighting,
    light: LightPath,
    appearance: Appearance,
    rasterizer: Rasterizer,
    framebuffer: FrameBuffer,
    texture: Option<TextureHandle>,
    last_render: Option<RenderKey>,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            orientation: DQuat::IDENTITY,
            surface_file: SurfaceFilePicker::new(DEFAULT_SURFACES_FILE),
            surfaces: Vec::new(),
            divisions: DEFAULT_DIVISIONS,
            meshes: Vec::new(),
            meshes_version: 0,
            meshes_orientation: None,
            show_polygon: false,
            show_mesh: false,
            show_fill: true,
            lighting: Lighting::default(),
            light: LightPath::default(),
            appearance: Appearance::new(Path::new(DEFAULT_TEXTURE), Path::new(DEFAULT_NORMAL_MAP)),
            rasterizer: Rasterizer::default(),
            framebuffer: FrameBuffer::new(0, 0),
            texture: None,
            last_render: None,
        };
        if let Some(surfaces) = app.surface_file.load() {
            app.set_surfaces(surfaces);
        }
        app
    }

    fn set_surfaces(&mut self, surfaces: Vec<BezierSurface>) {
        self.surfaces = surfaces;
        self.appearance.resize(self.surfaces.len());
        self.rebuild_meshes();
    }

    fn rebuild_meshes(&mut self) {
        let n = self.divisions;
        self.meshes = self
            .surfaces
            .iter()
            .map(|surface| Mesh::new(n, surface))
            .collect();
        self.meshes_version += 1;
        self.meshes_orientation = None;
    }

    fn rotate_by_mouse(&mut self, delta: Vec2) {
        let (dx, dy) = (f64::from(delta.x), f64::from(delta.y));
        let increment = DQuat::from_rotation_y(dx * MOUSE_SENSITIVITY)
            * DQuat::from_rotation_x(dy * MOUSE_SENSITIVITY);
        self.orientation = (increment * self.orientation).normalize();
    }

    fn update_mesh_rotation(&mut self) {
        if self.meshes_orientation == Some(self.orientation) {
            return;
        }
        let rotation = DMat3::from_quat(self.orientation);
        for mesh in &mut self.meshes {
            mesh.rotate(rotation);
        }
        self.meshes_orientation = Some(self.orientation);
    }

    fn render_fill(&mut self) {
        self.framebuffer.clear(BACKGROUND);
        for (mesh, material) in self.meshes.iter().zip(&self.appearance.materials) {
            for triangle in &mesh.triangles {
                self.rasterizer.fill_triangle(
                    &mut self.framebuffer,
                    triangle,
                    &self.lighting,
                    material,
                );
            }
        }
    }

    fn update_fill_image(&mut self, ctx: &egui::Context) {
        let key = RenderKey {
            orientation: self.orientation,
            size: self.framebuffer.size(),
            meshes_version: self.meshes_version,
            lighting: self.lighting.clone(),
            materials: self.appearance.materials.clone(),
        };
        if self.texture.is_some() && self.last_render.as_ref() == Some(&key) {
            return;
        }

        self.render_fill();
        let image =
            egui::ColorImage::new(self.framebuffer.size(), self.framebuffer.pixels().to_vec());
        match &mut self.texture {
            Some(texture) => texture.set(image, TextureOptions::LINEAR),
            None => {
                self.texture = Some(ctx.load_texture("scene", image, TextureOptions::LINEAR));
            }
        }
        self.last_render = Some(key);
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.label("Drag the scene to rotate it, or a light curve point to move it.");
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| {
            if let Some(surfaces) = self.surface_file.ui(ui) {
                self.set_surfaces(surfaces);
            }

            section(ui, "Triangulation", true, |ui| {
                let slider =
                    egui::Slider::new(&mut self.divisions, DIVISIONS_RANGE).text("divisions n");
                if ui.add(slider).changed() {
                    self.rebuild_meshes();
                }
                let triangles = 2 * self.divisions * self.divisions;
                ui.label(format!("Triangles per surface: {triangles}"));
            });

            section(ui, "Displayed elements", true, |ui| {
                ui.checkbox(&mut self.show_polygon, "Bézier polygon");
                ui.checkbox(&mut self.show_mesh, "Triangle mesh");
                ui.checkbox(&mut self.show_fill, "Filled triangles");
            });

            section(ui, "Lighting", true, |ui| {
                ui.add_enabled_ui(self.show_fill, |ui| {
                    let lighting = &mut self.lighting;
                    ui.add(egui::Slider::new(&mut lighting.kd, 0.0..=1.0).text("kd"));
                    ui.add(egui::Slider::new(&mut lighting.ks, 0.0..=1.0).text("ks"));
                    ui.add(egui::Slider::new(&mut lighting.m, 1.0..=100.0).text("m"));
                    // Spotlights have fixed R, G, B colors.
                    ui.add_enabled_ui(self.light.mode == LightMode::Single, |ui| {
                        ui.horizontal(|ui| {
                            appearance::color_button(ui, &mut lighting.light_color);
                            ui.label("light color I_L");
                        });
                    });
                });
            });

            section(ui, "Light source", true, |ui| self.light.ui(ui));

            section(ui, "Surface appearance (I_O, normal map)", true, |ui| {
                ui.add_enabled_ui(self.show_fill, |ui| self.appearance.materials_ui(ui));
            });
        });
    }

    fn scene_to_ui(&self, origin: Pos2, p: DVec3) -> Pos2 {
        let screen = self.framebuffer.to_screen(p);
        origin + Vec2::new(screen.x as f32, screen.y as f32)
    }

    fn ui_to_scene(&self, origin: Pos2, position: Pos2) -> DVec2 {
        let local = position - origin;
        self.framebuffer
            .to_scene(DVec2::new(local.x.into(), local.y.into()))
    }

    fn curve_point_under(&self, origin: Pos2, position: Pos2) -> Option<usize> {
        self.light
            .point_under(position, |p| self.scene_to_ui(origin, p.extend(0.0)))
    }

    fn handle_drag(&mut self, ui: &egui::Ui, response: &egui::Response, origin: Pos2) {
        if response.drag_started() {
            let press = ui.input(|input| input.pointer.press_origin());
            let grabbed = press.and_then(|position| self.curve_point_under(origin, position));
            self.light.dragged_point = grabbed;
        }
        if response.dragged() {
            match (self.light.dragged_point, response.interact_pointer_pos()) {
                (Some(index), Some(pointer)) => {
                    let point = self.ui_to_scene(origin, pointer);
                    self.light.set_control_point(index, point);
                }
                _ => self.rotate_by_mouse(response.drag_delta()),
            }
        }
        if response.drag_stopped() {
            self.light.dragged_point = None;
        }
    }

    fn scene_ui(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());

        let (width, height) = (rect.width() as usize, rect.height() as usize);
        if width == 0 || height == 0 {
            return;
        }
        self.framebuffer.resize(width, height);

        self.handle_drag(ui, &response, rect.min);
        let hovered_point = response
            .hover_pos()
            .and_then(|position| self.curve_point_under(rect.min, position));
        if self.light.dragged_point.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if hovered_point.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        self.lighting.lights = self.light.lights(self.lighting.light_color);

        if self.show_mesh || self.show_fill {
            self.update_mesh_rotation();
        }

        let painter = ui.painter();
        if self.show_fill {
            self.update_fill_image(ui.ctx());
            if let Some(texture) = &self.texture {
                let image_rect =
                    Rect::from_min_size(rect.min, Vec2::new(width as f32, height as f32));
                let full_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                painter.image(texture.id(), image_rect, full_uv, Color32::WHITE);
            }
        } else {
            painter.rect_filled(rect, 0.0, BACKGROUND);
        }

        let to_ui = |p: DVec3| self.scene_to_ui(rect.min, p);
        if self.show_mesh {
            overlays::paint_meshes(painter, &self.meshes, to_ui);
        }
        if self.show_polygon {
            let rotation = DMat3::from_quat(self.orientation);
            overlays::paint_bezier_polygons(painter, &self.surfaces, rotation, to_ui);
        }
        if self.light.show_curve {
            let highlighted = self.light.dragged_point.or(hovered_point);
            overlays::paint_light_curve(painter, &self.light, highlighted, |p| {
                to_ui(p.extend(0.0))
            });
        }
        if self.show_fill || self.light.show_curve {
            for light in &self.lighting.lights {
                overlays::paint_light(painter, light, to_ui);
            }
        }
    }
}

fn section(ui: &mut egui::Ui, title: &str, open: bool, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(open)
        .show(ui, add_contents);
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let dt = ui.input(|input| input.stable_dt).min(MAX_ANIMATION_STEP);
        self.light.advance(dt.into());
        if self.light.animate && (self.show_fill || self.light.show_curve) {
            ui.ctx().request_repaint();
        }

        egui::Panel::right("settings")
            .default_size(300.0)
            .show(ui, |ui| self.settings_ui(ui));
        egui::CentralPanel::no_frame().show(ui, |ui| self.scene_ui(ui));
    }
}
