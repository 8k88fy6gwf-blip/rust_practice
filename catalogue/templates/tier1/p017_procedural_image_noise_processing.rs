//! Project 17 — Procedural Image & Noise Processing Pipeline
//!
//! Flat 1D-indexed grayscale image buffer with clamped 3x3 convolution kernels,
//! box blur, and Sobel edge detection.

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
        todo!("allocate width * height zeroes")
    }

    /// Reads the pixel at `(x, y)` clamping coordinates to image bounds.
    pub fn get_clamped(&self, x: isize, y: isize) -> u8 {
        todo!("clamp x to 0..width-1 and y to 0..height-1, index y * width + x")
    }

    /// Sets the pixel at `(x, y)` if in bounds.
    pub fn set(&mut self, x: usize, y: usize, val: u8) {
        todo!("write val to data[y * width + x] when x < width && y < height")
    }

    /// Applies a 3x3 convolution kernel divided by `divisor`, clamping outputs to `0..=255`.
    pub fn convolve_3x3(&self, kernel: [[f32; 3]; 3], divisor: f32) -> Image {
        todo!("for every pixel, sum kernel weights * get_clamped neighbors")
    }

    /// Applies a 3x3 box blur filter.
    pub fn box_blur(&self) -> Image {
        todo!("call convolve_3x3 with all-1s kernel and divisor 9.0")
    }

    /// Computes Sobel gradient magnitude edge map clamped to `0..=255`.
    pub fn sobel_edges(&self) -> Image {
        todo!("apply Gx and Gy Sobel kernels and take sqrt(gx^2 + gy^2)")
    }
}
