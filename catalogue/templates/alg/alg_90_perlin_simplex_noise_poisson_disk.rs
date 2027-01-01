//! Starter for Perlin/simplex noise and Poisson-disk sampling.

#[derive(Debug, Clone)]
pub struct Noise2D { perm: [u8; 512] }
impl Noise2D {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn perlin(&self, x: f64, y: f64) -> f64 { todo!() }
    pub fn fbm(&self, x: f64, y: f64, octaves: usize, lacunarity: f64, gain: f64) -> f64 { todo!() }
    pub fn simplex(&self, x: f64, y: f64) -> f64 { todo!() }
}

pub fn poisson_disk(width: f64, height: f64, radius: f64, seed: u64) -> Vec<(f64, f64)> { todo!() }
