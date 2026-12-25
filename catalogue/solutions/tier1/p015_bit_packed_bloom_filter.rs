//! Project 15 — Bit-Packed Bloom Filter — Reference Solution

/// Bit-packed Bloom filter with configurable bit count and hash function count.
#[derive(Debug, Clone)]
pub struct BloomFilter {
    words: Vec<u64>,
    num_bits: usize,
    num_hashes: u32,
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

impl BloomFilter {
    /// Creates a Bloom filter with at least 1 bit and `num_hashes` probes.
    pub fn new(num_bits: usize, num_hashes: u32) -> Self {
        let num_bits = num_bits.max(1);
        let num_words = (num_bits + 63) / 64;
        Self {
            words: vec![0; num_words],
            num_bits,
            num_hashes: num_hashes.max(1),
        }
    }

    fn hashes(&self, item: &[u8]) -> (u64, u64) {
        let h1 = fnv1a_64(item);
        let h2 = splitmix64(h1 ^ 0x517c_c1b7_2722_0a95) | 1;
        (h1, h2)
    }

    /// Inserts a byte slice into the filter.
    pub fn insert(&mut self, item: &[u8]) {
        let (h1, h2) = self.hashes(item);
        let m = self.num_bits as u64;
        for i in 0..u64::from(self.num_hashes) {
            let bit = (h1.wrapping_add(i.wrapping_mul(h2)) % m) as usize;
            self.words[bit / 64] |= 1u64 << (bit % 64);
        }
    }

    /// Returns `false` if `item` is definitely absent, or `true` if possibly present.
    pub fn contains(&self, item: &[u8]) -> bool {
        let (h1, h2) = self.hashes(item);
        let m = self.num_bits as u64;
        for i in 0..u64::from(self.num_hashes) {
            let bit = (h1.wrapping_add(i.wrapping_mul(h2)) % m) as usize;
            if (self.words[bit / 64] & (1u64 << (bit % 64))) == 0 {
                return false;
            }
        }
        true
    }

    /// Clears all bits to zero.
    pub fn clear(&mut self) {
        self.words.fill(0);
    }

    /// Returns the number of bits currently set to 1.
    pub fn count_ones(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }

    /// Returns the configured bit capacity.
    pub fn num_bits(&self) -> usize {
        self.num_bits
    }
}
