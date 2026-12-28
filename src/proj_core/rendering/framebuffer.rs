use egui::Color32;
use glam::{DVec2, DVec3};

use super::DepthBuffer;

pub struct FrameBuffer {
    width: usize,
    height: usize,
    color: Vec<Color32>,
    depth: DepthBuffer,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            color: vec![Color32::BLACK; width * height],
            depth: DepthBuffer::new(width * height),
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn size(&self) -> [usize; 2] {
        [self.width, self.height]
    }

    pub fn pixels(&self) -> &[Color32] {
        &self.color
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        if (width, height) != (self.width, self.height) {
            *self = Self::new(width, height);
        }
    }

    pub fn clear(&mut self, background: Color32) {
        self.color.fill(background);
        self.depth.clear();
    }

    pub fn to_screen(&self, p: DVec3) -> DVec2 {
        DVec2::new(
            self.width as f64 / 2.0 + p.x,
            self.height as f64 / 2.0 - p.y,
        )
    }

    /// Inverse of [`Self::to_screen`] on the xy plane.
    pub fn to_scene(&self, screen: DVec2) -> DVec2 {
        DVec2::new(
            screen.x - self.width as f64 / 2.0,
            self.height as f64 / 2.0 - screen.y,
        )
    }

    pub fn plot(&mut self, x: i32, y: i32, z: f64, shade: impl FnOnce() -> Color32) -> bool {
        let Some(i) = self.index(x, y) else {
            return false;
        };
        if !self.depth.test_and_set(i, z) {
            return false;
        }
        self.color[i] = shade();
        true
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: Color32) {
        if let Some(i) = self.index(x, y) {
            self.color[i] = color;
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let x = usize::try_from(x).ok()?;
        let y = usize::try_from(y).ok()?;
        (x < self.width && y < self.height).then_some(y * self.width + x)
    }
}
