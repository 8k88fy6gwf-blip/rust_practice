//! Deterministic MinHash (Jaccard estimation) and 64-bit SimHash
//! near-duplicate detection with banded candidate index.

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}

pub fn minhash_signature(features: &[u64], num_hashes: usize) -> Vec<u64> {
    let mut sorted = features.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    (0..num_hashes as u64)
        .map(|seed| {
            sorted.iter().map(|&f| mix(f ^ mix(seed + 0x1234))).min().unwrap_or(u64::MAX)
        })
        .collect()
}

pub fn estimate_jaccard(a: &[u64], b: &[u64]) -> f64 {
    assert_eq!(a.len(), b.len(), "signatures must have equal length");
    if a.is_empty() { return 1.0; }
    let equal = a.iter().zip(b).filter(|(x, y)| x == y).count();
    equal as f64 / a.len() as f64
}

pub fn jaccard_sets(a: &[u64], b: &[u64]) -> f64 {
    let sa: std::collections::HashSet<_> = a.iter().copied().collect();
    let sb: std::collections::HashSet<_> = b.iter().copied().collect();
    let inter = sa.intersection(&sb).count();
    let union = sa.union(&sb).count();
    if union == 0 { 1.0 } else { inter as f64 / union as f64 }
}

pub fn simhash64(features: &[u64]) -> u64 {
    simhash_weighted(features.iter().map(|&f| (f, 1.0)).collect::<Vec<_>>().as_slice())
}

pub fn simhash_weighted(features: &[(u64, f64)]) -> u64 {
    let mut votes = [0.0f64; 64];
    for &(feat, weight) in features {
        let h = mix(feat);
        for (bit, vote) in votes.iter_mut().enumerate() {
            if (h >> bit) & 1 == 1 { *vote += weight; } else { *vote -= weight; }
        }
    }
    let mut out = 0u64;
    for (bit, vote) in votes.iter().enumerate() {
        if *vote > 0.0 { out |= 1 << bit; }
    }
    out
}

pub fn hamming_distance(a: u64, b: u64) -> u32 { (a ^ b).count_ones() }

pub fn are_near_duplicates(a: u64, b: u64, max_hamming: u32) -> bool {
    hamming_distance(a, b) <= max_hamming
}

#[derive(Debug, Clone)]
pub struct SimHashIndex {
    bands: usize,
    width: usize,
    buckets: std::collections::HashMap<u64, Vec<usize>>,
    hashes: Vec<u64>,
}

impl SimHashIndex {
    pub fn new(bands: usize, width: usize) -> Self {
        assert!(bands > 0 && width > 0 && bands * width <= 64);
        Self { bands, width, buckets: std::collections::HashMap::new(), hashes: Vec::new() }
    }

    pub fn insert(&mut self, id: usize, simhash: u64) {
        while self.hashes.len() <= id { self.hashes.push(0); }
        self.hashes[id] = simhash;
        let mask = (1u64 << self.width) - 1;
        for band in 0..self.bands {
            let key = ((simhash >> (band * self.width)) & mask) << 16 | band as u64;
            self.buckets.entry(key).or_default().push(id);
        }
    }

    pub fn candidates(&self, simhash: u64) -> Vec<usize> {
        let mask = (1u64 << self.width) - 1;
        let mut out = Vec::new();
        for band in 0..self.bands {
            let key = ((simhash >> (band * self.width)) & mask) << 16 | band as u64;
            if let Some(ids) = self.buckets.get(&key) { out.extend(ids.iter().copied()); }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    pub fn query(&self, simhash: u64, max_hamming: u32) -> Vec<usize> {
        self.candidates(simhash).into_iter()
            .filter(|&id| hamming_distance(self.hashes[id], simhash) <= max_hamming)
            .collect()
    }
}
