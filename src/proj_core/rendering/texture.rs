use std::path::Path;

use glam::DVec3;

pub struct Texture {
    file_name: String,
    width: usize,
    height: usize,
    /// RGB, row by row from the top.
    pixels: Vec<[u8; 3]>,
}

impl Texture {
    pub fn load(path: &Path) -> Result<Self, String> {
        let image = image::open(path)
            .map_err(|err| format!("Cannot load image {}: {err}", path.display()))?
            .to_rgb8();
        let (width, height) = (image.width() as usize, image.height() as usize);
        let pixels = image.pixels().map(|pixel| pixel.0).collect();
        let mut texture = Self::from_pixels(width, height, pixels)?;
        texture.file_name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        Ok(texture)
    }

    pub fn name(&self) -> &str {
        &self.file_name
    }

    pub fn from_pixels(width: usize, height: usize, pixels: Vec<[u8; 3]>) -> Result<Self, String> {
        if width == 0 || height == 0 || pixels.len() != width * height {
            return Err(format!(
                "Invalid image: {width}x{height}, pixels: {}",
                pixels.len()
            ));
        }
        Ok(Self {
            file_name: String::new(),
            width,
            height,
            pixels,
        })
    }

    pub fn sample_rgb(&self, u: f64, v: f64) -> [u8; 3] {
        let column = (u.clamp(0.0, 1.0) * (self.width - 1) as f64).round() as usize;
        let row = ((1.0 - v.clamp(0.0, 1.0)) * (self.height - 1) as f64).round() as usize;
        self.pixels[row * self.width + column]
    }

    pub fn sample_color(&self, u: f64, v: f64) -> DVec3 {
        let [r, g, b] = self.sample_rgb(u, v);
        DVec3::new(r.into(), g.into(), b.into()) / 255.0
    }

    /// Vector from the normal map at (u, v): color components 0–255
    /// mapped to [−1, 1] and normalized.
    pub fn sample_normal(&self, u: f64, v: f64) -> DVec3 {
        (self.sample_color(u, v) * 2.0 - DVec3::ONE).normalize_or_zero()
    }
}
