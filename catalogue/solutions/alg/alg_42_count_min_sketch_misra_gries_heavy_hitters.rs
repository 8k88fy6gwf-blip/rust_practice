//! Count-Min Sketch (point estimates) and Misra-Gries k-counter heavy hitters.

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

#[derive(Debug, Clone)]
pub struct CountMinSketch {
    width: usize,
    depth: usize,
    counts: Vec<u32>,
    seeds: Vec<u64>,
}

impl CountMinSketch {
    pub fn new(width: usize, depth: usize) -> Self {
        assert!(width > 0 && depth > 0);
        let seeds = (0..depth as u64).map(|i| splitmix64(i + 1)).collect();
        Self { width, depth, counts: vec![0; width * depth], seeds }
    }

    fn index(&self, hash: u64, row: usize) -> usize {
        let h = splitmix64(hash ^ self.seeds[row]);
        row * self.width + (h as usize % self.width)
    }

    pub fn add_hash(&mut self, hash: u64, delta: u32) {
        for row in 0..self.depth {
            let i = self.index(hash, row);
            self.counts[i] = self.counts[i].saturating_add(delta);
        }
    }

    pub fn add(&mut self, item: &[u8], delta: u32) { self.add_hash(fnv1a(item), delta); }

    pub fn estimate_hash(&self, hash: u64) -> u32 {
        (0..self.depth).map(|row| self.counts[self.index(hash, row)]).min().unwrap_or(0)
    }

    pub fn estimate(&self, item: &[u8]) -> u32 { self.estimate_hash(fnv1a(item)) }
    pub fn width(&self) -> usize { self.width }
    pub fn depth(&self) -> usize { self.depth }
}

#[derive(Debug, Clone, Default)]
pub struct MisraGries {
    k: usize,
    counters: std::collections::HashMap<u64, u64>,
    processed: u64,
}

impl MisraGries {
    pub fn new(k: usize) -> Self {
        assert!(k >= 2);
        Self { k, counters: std::collections::HashMap::new(), processed: 0 }
    }

    pub fn add_hash(&mut self, hash: u64) {
        *self.counters.entry(hash).or_insert(0) += 1;
        self.processed += 1;
        if self.counters.len() == self.k {
            let mut to_remove = Vec::new();
            for (key, count) in self.counters.iter_mut() {
                *count -= 1;
                if *count == 0 { to_remove.push(*key); }
            }
            for key in to_remove { self.counters.remove(&key); }
        }
    }

    pub fn add(&mut self, item: &[u8]) { self.add_hash(fnv1a(item)); }

    pub fn candidates(&self) -> Vec<(u64, u64)> {
        let mut v: Vec<_> = self.counters.iter().map(|(&k, &c)| (k, c)).collect();
        v.sort_unstable();
        v
    }

    pub fn estimate_lower_bound(&self, hash: u64) -> u64 {
        self.counters.get(&hash).copied().unwrap_or(0)
    }

    pub fn processed(&self) -> u64 { self.processed }
}
