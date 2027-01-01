//! Deterministic reservoir sampling (Algorithm R) and a t-digest-style
//! centroid quantile sketch with merge support.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.max(1) } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state >> 11
    }
    pub fn next_f64(&mut self) -> f64 { (self.next_u64() as f64) / ((1u64 << 53) as f64) }
}

#[derive(Debug, Clone)]
pub struct ReservoirSampler {
    capacity: usize,
    seen: u64,
    rng: Lcg,
    items: Vec<f64>,
}

impl ReservoirSampler {
    pub fn new(capacity: usize, seed: u64) -> Self {
        assert!(capacity > 0);
        Self { capacity, seen: 0, rng: Lcg::new(seed), items: Vec::new() }
    }
    pub fn push(&mut self, x: f64) {
        self.seen += 1;
        if self.items.len() < self.capacity {
            self.items.push(x);
        } else {
            let j = (self.rng.next_u64() % self.seen) as usize;
            if j < self.capacity { self.items[j] = x; }
        }
    }
    pub fn samples(&self) -> &[f64] { &self.items }
    pub fn seen(&self) -> u64 { self.seen }
    pub fn capacity(&self) -> usize { self.capacity }
}

#[derive(Debug, Clone)]
pub struct TDigest {
    compression: f64,
    centroids: Vec<(f64, f64)>,
    total: f64,
    buffer: Vec<f64>,
}

impl TDigest {
    pub fn new(compression: f64) -> Self {
        assert!(compression >= 1.0);
        Self { compression, centroids: Vec::new(), total: 0.0, buffer: Vec::new() }
    }

    pub fn add(&mut self, x: f64) {
        if x.is_finite() {
            self.buffer.push(x);
            self.total += 1.0;
            if self.buffer.len() >= (self.compression as usize).max(16) * 4 { self.compress(); }
        }
    }

    pub fn merge(&mut self, other: &TDigest) {
        self.compress();
        self.buffer.extend(other.buffer.iter().copied());
        self.centroids.extend(other.centroids.iter().copied());
        self.total += other.total;
        self.compress();
    }

    pub fn compress(&mut self) {
        let mut pts = std::mem::take(&mut self.buffer);
        if !pts.is_empty() {
            self.centroids.extend(pts.drain(..).map(|x| (x, 1.0)));
        }
        self.centroids.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let total = self.total.max(1.0);
        let mut merged: Vec<(f64, f64)> = Vec::with_capacity(self.centroids.len());
        let mut cum = 0.0f64;
        for (m, w) in self.centroids.drain(..) {
            if let Some(last) = merged.last_mut() {
                let combined = last.1 + w;
                let q = ((cum + combined / 2.0) / total).clamp(0.0, 1.0);
                let limit = (total * 4.0 * q * (1.0 - q) / self.compression).max(1.0);
                if combined <= limit {
                    last.0 = (last.0 * last.1 + m * w) / combined;
                    last.1 = combined;
                    continue;
                }
                cum += last.1;
            }
            merged.push((m, w));
        }
        self.centroids = merged;
    }

    pub fn centroid_count(&self) -> usize { self.centroids.len() }
    pub fn total_weight(&self) -> f64 { self.total }

    pub fn quantile(&mut self, q: f64) -> f64 {
        assert!((0.0..=1.0).contains(&q));
        self.compress();
        if self.centroids.is_empty() { return f64::NAN; }
        if self.centroids.len() == 1 { return self.centroids[0].0; }
        let target = q * self.total;
        let mut cum = 0.0;
        for i in 0..self.centroids.len() - 1 {
            let (m0, w0) = self.centroids[i];
            let (m1, w1) = self.centroids[i + 1];
            let mid = cum + w0 / 2.0;
            let next_mid = cum + w0 + w1 / 2.0;
            if target <= next_mid || i == self.centroids.len() - 2 {
                if target <= mid { return m0; }
                let t = ((target - mid) / (next_mid - mid)).clamp(0.0, 1.0);
                return m0 + (m1 - m0) * t;
            }
            cum += w0;
        }
        self.centroids.last().unwrap().0
    }
}
