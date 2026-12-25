//! Project 74: Coverage-Guided Fuzzer (Mini-AFL)
//!
//! AFL-style edge-coverage bitmap novelty tracker with logarithmic hit-count
//! bucketing, edge hashing, and deterministic byte mutation helpers.

/// Maps a raw edge hit count into an AFL-style one-hot power-of-two bucket byte.
pub fn classify_hit_count(count: u8) -> u8 {
    match count {
        0 => 0,
        1 => 1,
        2 => 2,
        3 => 4,
        4..=7 => 8,
        8..=15 => 16,
        16..=31 => 32,
        32..=127 => 64,
        128..=255 => 128,
    }
}

/// Computes the AFL edge bitmap index for transition `prev_loc -> cur_loc`.
pub fn edge_index(prev_loc: usize, cur_loc: usize, map_size: usize) -> usize {
    ((prev_loc >> 1) ^ cur_loc) % map_size
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Novelty {
    None,
    NewBucket,
    NewEdge,
}

/// Tracks unseen `(edge, hit-count bucket)` pairs using an AFL `virgin_bits` bitmap.
pub struct CoverageTracker {
    virgin_bits: Vec<u8>,
}

impl CoverageTracker {
    pub fn new(map_size: usize) -> Self {
        Self {
            virgin_bits: vec![0xFF; map_size],
        }
    }

    /// Compares a raw per-edge hit-count trace against `virgin_bits`, clearing newly
    /// observed bucket bits and reporting the highest novelty discovered.
    pub fn observe(&mut self, trace: &[u8]) -> Novelty {
        let mut novelty = Novelty::None;
        for (slot, &raw) in self.virgin_bits.iter_mut().zip(trace.iter()) {
            let bucket = classify_hit_count(raw);
            if bucket != 0 && (*slot & bucket) != 0 {
                if *slot == 0xFF {
                    novelty = Novelty::NewEdge;
                } else if novelty == Novelty::None {
                    novelty = Novelty::NewBucket;
                }
                *slot &= !bucket;
            }
        }
        novelty
    }

    /// Number of edges that have been executed at least once.
    pub fn covered_edges(&self) -> usize {
        self.virgin_bits.iter().filter(|&&b| b != 0xFF).count()
    }

    /// Percentage of edges covered in `[0.0, 100.0]`.
    pub fn coverage_pct(&self) -> f64 {
        if self.virgin_bits.is_empty() {
            return 0.0;
        }
        (self.covered_edges() as f64 / self.virgin_bits.len() as f64) * 100.0
    }
}

/// Returns a mutated copy of `input` with `input[idx % len]` XORed by `xor_mask`.
pub fn mutate_xor_byte(input: &[u8], idx: usize, xor_mask: u8) -> Vec<u8> {
    let mut out = input.to_vec();
    if !out.is_empty() {
        let pos = idx % out.len();
        out[pos] ^= xor_mask;
    }
    out
}
