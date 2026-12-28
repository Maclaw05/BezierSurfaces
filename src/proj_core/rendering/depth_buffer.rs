//! Larger z means closer to the viewer.

pub struct DepthBuffer {
    values: Vec<f64>,
}

impl DepthBuffer {
    pub fn new(len: usize) -> Self {
        Self {
            values: vec![f64::NEG_INFINITY; len],
        }
    }

    pub fn clear(&mut self) {
        self.values.fill(f64::NEG_INFINITY);
    }

    pub fn test_and_set(&mut self, index: usize, z: f64) -> bool {
        if z <= self.values[index] {
            return false;
        }
        self.values[index] = z;
        true
    }
}
