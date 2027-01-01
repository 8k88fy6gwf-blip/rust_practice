//! Starter for Cuckoo hashing and Hopscotch hashing.

#[derive(Debug, Clone)]
pub struct CuckooMap {
    slots: Vec<Option<(u64, u64)>>,
    size: usize,
    mask: usize,
}

impl CuckooMap {
    pub fn new(capacity: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn get(&self, key: u64) -> Option<u64> { todo!() }
    pub fn insert(&mut self, key: u64, value: u64) -> Option<u64> { todo!() }
    pub fn remove(&mut self, key: u64) -> Option<u64> { todo!() }
    pub fn capacity(&self) -> usize { todo!() }
}

#[derive(Debug, Clone)]
pub struct HopscotchMap {
    slots: Vec<Option<(u64, u64, usize)>>,
    size: usize,
    mask: usize,
}

impl HopscotchMap {
    pub const NEIGHBORHOOD: usize = 32;
    pub fn new(capacity: usize) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn get(&self, key: u64) -> Option<u64> { todo!() }
    pub fn insert(&mut self, key: u64, value: u64) -> Option<u64> { todo!() }
    pub fn remove(&mut self, key: u64) -> Option<u64> { todo!() }
}
