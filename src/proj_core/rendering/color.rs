use egui::Color32;
use glam::DVec3;

pub fn to_color32(rgb: DVec3) -> Color32 {
    let c = (rgb.clamp(DVec3::ZERO, DVec3::ONE) * 255.0).round();
    Color32::from_rgb(c.x as u8, c.y as u8, c.z as u8)
}
