//! Starter for Bloom and Cuckoo filters.

#[derive(Debug, Clone)]
pub struct BloomFilter { bits: Vec<u64>, nbits: usize, k: usize, pub inserted: usize }
impl BloomFilter {
    pub fn new(expected_items: usize, bits_per_item: usize) -> Self { todo!() }
    pub fn insert(&mut self, key: u64) { todo!() }
    pub fn contains(&self, key: u64) -> bool { todo!() }
    pub fn bit_count(&self) -> usize { todo!() }
    pub fn merge(&mut self, other: &BloomFilter) -> bool { todo!() }
}
#[derive(Debug, Clone)]
pub struct CuckooFilter { buckets: Vec<[u16; 4]>, mask: usize, pub len: usize }
impl CuckooFilter {
    pub fn new(capacity: usize) -> Self { todo!() }
    pub fn insert(&mut self, key: u64) -> bool { todo!() }
    pub fn contains(&self, key: u64) -> bool { todo!() }
    pub fn remove(&mut self, key: u64) -> bool { todo!() }
    pub fn bucket_count(&self) -> usize { todo!() }
}
