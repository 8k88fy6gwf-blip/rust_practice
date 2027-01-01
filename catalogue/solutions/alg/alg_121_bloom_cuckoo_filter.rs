//! Bloom filter and Cuckoo filter for approximate set membership.

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Debug, Clone)]
pub struct BloomFilter { bits: Vec<u64>, nbits: usize, k: usize, pub inserted: usize }

impl BloomFilter {
    pub fn new(expected_items: usize, bits_per_item: usize) -> Self {
        let nbits = (expected_items.max(1) * bits_per_item.max(1)).max(64);
        let k = ((bits_per_item as f64) * std::f64::consts::LN_2).round().max(1.0) as usize;
        Self { bits: vec![0; (nbits + 63) / 64], nbits, k, inserted: 0 }
    }
    fn hashes(&self, key: u64) -> (usize, usize) {
        let h1 = splitmix(key) as usize % self.nbits;
        let h2 = (splitmix(key ^ 0xd6e8feb86659fd93) as usize % self.nbits) | 1;
        (h1, h2)
    }
    pub fn insert(&mut self, key: u64) {
        let (h1, h2) = self.hashes(key);
        for i in 0..self.k {
            let b = (h1 + i * h2) % self.nbits;
            self.bits[b / 64] |= 1u64 << (b % 64);
        }
        self.inserted += 1;
    }
    pub fn contains(&self, key: u64) -> bool {
        let (h1, h2) = self.hashes(key);
        (0..self.k).all(|i| {
            let b = (h1 + i * h2) % self.nbits;
            self.bits[b / 64] & (1u64 << (b % 64)) != 0
        })
    }
    pub fn bit_count(&self) -> usize { self.bits.iter().map(|w| w.count_ones() as usize).sum() }
    pub fn merge(&mut self, other: &BloomFilter) -> bool {
        if self.nbits != other.nbits || self.k != other.k { return false; }
        for (a, b) in self.bits.iter_mut().zip(&other.bits) { *a |= *b; }
        true
    }
}

#[derive(Debug, Clone)]
pub struct CuckooFilter {
    buckets: Vec<[u16; 4]>,
    mask: usize,
    pub len: usize,
    rng: u64,
}

impl CuckooFilter {
    pub fn new(capacity: usize) -> Self {
        let nbuckets = (capacity / 4 * 2).max(8).next_power_of_two();
        Self { buckets: vec![[0u16; 4]; nbuckets], mask: nbuckets - 1, len: 0, rng: 0x1234_5678_9abc_def0 }
    }
    fn fingerprint(key: u64) -> u16 {
        let fp = (splitmix(key) as u16).max(1);
        fp
    }
    fn primary(&self, key: u64) -> usize { (splitmix(key) as usize) & self.mask }
    fn alternate(&self, idx: usize, fp: u16) -> usize { (idx ^ ((splitmix(fp as u64) as usize) & self.mask)) & self.mask }
    fn next_slot(&mut self) -> usize {
        self.rng = self.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.rng >> 33) as usize) % 4
    }
    fn place(&mut self, mut idx: usize, mut fp: u16) -> bool {
        for _ in 0..512 {
            if let Some(slot) = self.buckets[idx].iter().position(|&x| x == 0) {
                self.buckets[idx][slot] = fp;
                return true;
            }
            let slot = self.next_slot();
            std::mem::swap(&mut self.buckets[idx][slot], &mut fp);
            idx = self.alternate(idx, fp);
        }
        false
    }
    pub fn insert(&mut self, key: u64) -> bool {
        let fp = Self::fingerprint(key);
        let i1 = self.primary(key);
        let i2 = self.alternate(i1, fp);
        if let Some(slot) = self.buckets[i1].iter().position(|&x| x == 0) {
            self.buckets[i1][slot] = fp; self.len += 1; return true;
        }
        if let Some(slot) = self.buckets[i2].iter().position(|&x| x == 0) {
            self.buckets[i2][slot] = fp; self.len += 1; return true;
        }
        if self.place(i1, fp) { self.len += 1; true } else { false }
    }
    pub fn contains(&self, key: u64) -> bool {
        let fp = Self::fingerprint(key);
        let i1 = self.primary(key);
        let i2 = self.alternate(i1, fp);
        self.buckets[i1].contains(&fp) || self.buckets[i2].contains(&fp)
    }
    pub fn remove(&mut self, key: u64) -> bool {
        let fp = Self::fingerprint(key);
        let i1 = self.primary(key);
        let i2 = self.alternate(i1, fp);
        for idx in [i1, i2] {
            if let Some(slot) = self.buckets[idx].iter().position(|&x| x == fp) {
                self.buckets[idx][slot] = 0;
                self.len -= 1;
                return true;
            }
        }
        false
    }
    pub fn bucket_count(&self) -> usize { self.buckets.len() }
}
