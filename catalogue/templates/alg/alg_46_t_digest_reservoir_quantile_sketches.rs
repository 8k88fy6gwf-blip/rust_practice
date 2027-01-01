//! Starter for reservoir sampling and t-digest quantile sketches.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_u64(&mut self) -> u64 { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
}

#[derive(Debug, Clone)]
pub struct ReservoirSampler {
    capacity: usize,
    seen: u64,
    rng: Lcg,
    items: Vec<f64>,
}
impl ReservoirSampler {
    pub fn new(capacity: usize, seed: u64) -> Self { todo!() }
    pub fn push(&mut self, x: f64) { todo!() }
    pub fn samples(&self) -> &[f64] { todo!() }
    pub fn seen(&self) -> u64 { todo!() }
    pub fn capacity(&self) -> usize { todo!() }
}

#[derive(Debug, Clone)]
pub struct TDigest {
    compression: f64,
    centroids: Vec<(f64, f64)>,
    total: f64,
    buffer: Vec<f64>,
}
impl TDigest {
    pub fn new(compression: f64) -> Self { todo!() }
    pub fn add(&mut self, x: f64) { todo!() }
    pub fn merge(&mut self, other: &TDigest) { todo!() }
    pub fn compress(&mut self) { todo!() }
    pub fn centroid_count(&self) -> usize { todo!() }
    pub fn total_weight(&self) -> f64 { todo!() }
    pub fn quantile(&mut self, q: f64) -> f64 { todo!() }
}
