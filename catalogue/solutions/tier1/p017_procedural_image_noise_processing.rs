//! Project 17 — Procedural Image & Noise Processing Pipeline — Reference Solution

/// Row-major 8-bit grayscale image backed by a flat `Vec<u8>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

impl Image {
    /// Creates a zero-initialized `width x height` image.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![0; width * height],
        }
    }

    /// Reads the pixel at `(x, y)` clamping coordinates to image bounds.
    pub fn get_clamped(&self, x: isize, y: isize) -> u8 {
        if self.width == 0 || self.height == 0 {
            return 0;
        }
        let cx = x.clamp(0, self.width as isize - 1) as usize;
        let cy = y.clamp(0, self.height as isize - 1) as usize;
        self.data[cy * self.width + cx]
    }

    /// Sets the pixel at `(x, y)` if in bounds.
    pub fn set(&mut self, x: usize, y: usize, val: u8) {
        if x < self.width && y < self.height {
            self.data[y * self.width + x] = val;
        }
    }

    /// Applies a 3x3 convolution kernel divided by `divisor`, clamping outputs to `0..=255`.
    pub fn convolve_3x3(&self, kernel: [[f32; 3]; 3], divisor: f32) -> Image {
        let mut out = Image::new(self.width, self.height);
        let denom = if divisor == 0.0 { 1.0 } else { divisor };
        for y in 0..self.height {
            for x in 0..self.width {
                let mut acc = 0.0f32;
                for (ky, row) in kernel.iter().enumerate() {
                    for (kx, &weight) in row.iter().enumerate() {
                        let px = x as isize + kx as isize - 1;
                        let py = y as isize + ky as isize - 1;
                        acc += f32::from(self.get_clamped(px, py)) * weight;
                    }
                }
                out.data[y * self.width + x] = (acc / denom).round().clamp(0.0, 255.0) as u8;
            }
        }
        out
    }

    /// Applies a 3x3 box blur filter.
    pub fn box_blur(&self) -> Image {
        self.convolve_3x3([[1.0; 3]; 3], 9.0)
    }

    /// Computes Sobel gradient magnitude edge map clamped to `0..=255`.
    pub fn sobel_edges(&self) -> Image {
        let gx_k = [[-1.0f32, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]];
        let gy_k = [[-1.0f32, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]];
        let mut out = Image::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let mut gx = 0.0f32;
                let mut gy = 0.0f32;
                for ky in 0..3 {
                    for kx in 0..3 {
                        let px = x as isize + kx as isize - 1;
                        let py = y as isize + ky as isize - 1;
                        let p = f32::from(self.get_clamped(px, py));
                        gx += p * gx_k[ky][kx];
                        gy += p * gy_k[ky][kx];
                    }
                }
                let mag = (gx * gx + gy * gy).sqrt();
                out.data[y * self.width + x] = mag.round().clamp(0.0, 255.0) as u8;
            }
        }
        out
    }
}
