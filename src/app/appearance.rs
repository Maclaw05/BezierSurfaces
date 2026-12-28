use std::path::{Path, PathBuf};
use std::sync::Arc;

use glam::DVec3;

use crate::proj_core::rendering::{Material, NormalMap, Texture};

const DEFAULT_COLORS: [DVec3; 3] = [
    DVec3::new(0.35, 0.65, 1.0),
    DVec3::new(1.0, 0.6, 0.25),
    DVec3::new(0.5, 0.85, 0.45),
];

pub struct Appearance {
    pub materials: Vec<Material>,
    default_texture: Option<Arc<Texture>>,
    default_normal_map: Option<Arc<Texture>>,
    images_dir: Option<PathBuf>,
    error: Option<String>,
}

impl Appearance {
    pub fn new(default_texture: &Path, default_normal_map: &Path) -> Self {
        let mut errors = Vec::new();
        let mut load = |path: &Path| {
            Texture::load(path)
                .map(Arc::new)
                .map_err(|err| errors.push(err))
                .ok()
        };
        let texture = load(default_texture);
        let normal_map = load(default_normal_map);
        Self {
            materials: Vec::new(),
            default_texture: texture,
            default_normal_map: normal_map,
            images_dir: default_texture.parent().map(Path::to_path_buf),
            error: (!errors.is_empty()).then(|| errors.join("\n")),
        }
    }

    pub fn resize(&mut self, count: usize) {
        while self.materials.len() < count {
            let index = self.materials.len();
            self.materials.push(Material {
                use_texture: index == 0 && self.default_texture.is_some(),
                color: DEFAULT_COLORS[index % DEFAULT_COLORS.len()],
                texture: self.default_texture.clone(),
                normal_map: NormalMap {
                    enabled: false,
                    texture: self.default_normal_map.clone(),
                },
            });
        }
        self.materials.truncate(count);
    }

    pub fn materials_ui(&mut self, ui: &mut egui::Ui) {
        for index in 0..self.materials.len() {
            ui.group(|ui| {
                ui.strong(format!("Surface {}", index + 1));
                self.object_color_ui(ui, index);
                self.normal_map_ui(ui, index);
            });
        }
        self.error_ui(ui);
    }

    fn object_color_ui(&mut self, ui: &mut egui::Ui, index: usize) {
        ui.horizontal(|ui| {
            let material = &mut self.materials[index];
            ui.radio_value(&mut material.use_texture, false, "Color");
            color_button(ui, &mut material.color);
        });
        ui.horizontal(|ui| {
            let material = &mut self.materials[index];
            ui.add_enabled_ui(material.texture.is_some(), |ui| {
                ui.radio_value(&mut material.use_texture, true, "Texture");
            });
            if ui.button("Choose…").clicked()
                && let Some(texture) = self.pick_image("Choose a texture")
            {
                let material = &mut self.materials[index];
                material.texture = Some(texture);
                material.use_texture = true;
            }
            texture_name(ui, self.materials[index].texture.as_deref());
        });
    }

    fn normal_map_ui(&mut self, ui: &mut egui::Ui, index: usize) {
        ui.horizontal(|ui| {
            let normal_map = &mut self.materials[index].normal_map;
            ui.add_enabled_ui(normal_map.texture.is_some(), |ui| {
                ui.checkbox(&mut normal_map.enabled, "Normal map");
            });
            if ui.button("Choose…").clicked()
                && let Some(texture) = self.pick_image("Choose a normal map")
            {
                let normal_map = &mut self.materials[index].normal_map;
                normal_map.texture = Some(texture);
                normal_map.enabled = true;
            }
            texture_name(ui, self.materials[index].normal_map.texture.as_deref());
        });
    }

    fn pick_image(&mut self, title: &str) -> Option<Arc<Texture>> {
        let mut dialog = rfd::FileDialog::new()
            .set_title(title)
            .add_filter("Images", &["png", "jpg", "jpeg"]);
        if let Some(dir) = self.images_dir.as_deref().filter(|dir| dir.is_dir()) {
            dialog = dialog.set_directory(dir);
        }
        let path = dialog.pick_file()?;
        match Texture::load(&path) {
            Ok(texture) => {
                self.error = None;
                Some(Arc::new(texture))
            }
            Err(err) => {
                self.error = Some(err);
                None
            }
        }
    }

    fn error_ui(&self, ui: &mut egui::Ui) {
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }
}

pub fn color_button(ui: &mut egui::Ui, color: &mut DVec3) {
    let to_byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    let mut srgb = [to_byte(color.x), to_byte(color.y), to_byte(color.z)];
    if ui.color_edit_button_srgb(&mut srgb).changed() {
        *color = DVec3::from_array(srgb.map(f64::from)) / 255.0;
    }
}

fn texture_name(ui: &mut egui::Ui, texture: Option<&Texture>) {
    match texture {
        Some(texture) => ui.weak(texture.name()),
        None => ui.weak("(none)"),
    };
}
