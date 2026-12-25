//! Project 15 — Bit-Packed Bloom Filter
//!
//! Space-efficient probabilistic set backed by packed `u64` words using
//! Kirsch-Mitzenmacher double hashing (FNV-1a + splitmix64).

/// Bit-packed Bloom filter with configurable bit count and hash function count.
#[derive(Debug, Clone)]
pub struct BloomFilter {
    words: Vec<u64>,
    num_bits: usize,
    num_hashes: u32,
}

impl BloomFilter {
    /// Creates a Bloom filter with at least 1 bit and `num_hashes` probes.
    pub fn new(num_bits: usize, num_hashes: u32) -> Self {
        todo!("allocate ceil(num_bits / 64) u64 words")
    }

    /// Inserts a byte slice into the filter.
    pub fn insert(&mut self, item: &[u8]) {
        todo!("set k bit positions via double hashing h1 + i * h2")
    }

    /// Returns `false` if `item` is definitely absent, or `true` if possibly present.
    pub fn contains(&self, item: &[u8]) -> bool {
        todo!("check all k bit positions are set")
    }

    /// Clears all bits to zero.
    pub fn clear(&mut self) {
        todo!("fill words with 0")
    }

    /// Returns the number of bits currently set to 1.
    pub fn count_ones(&self) -> usize {
        todo!("sum word.count_ones() across self.words")
    }

    /// Returns the configured bit capacity.
    pub fn num_bits(&self) -> usize {
        self.num_bits
    }
}
