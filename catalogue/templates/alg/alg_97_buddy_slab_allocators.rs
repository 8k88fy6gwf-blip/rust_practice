//! Starter for buddy and slab allocators.
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone)]
pub struct BuddyAllocator {
    pub size: usize, max_order: usize, free_lists: Vec<BTreeSet<usize>>, allocs: HashMap<usize, usize>,
}
impl BuddyAllocator {
    pub fn new(size: usize) -> Self { todo!() }
    pub fn allocate(&mut self, size: usize) -> Option<usize> { todo!() }
    pub fn deallocate(&mut self, addr: usize) -> bool { todo!() }
    pub fn allocated_bytes(&self) -> usize { todo!() }
    pub fn free_bytes(&self) -> usize { todo!() }
    pub fn largest_free_block(&self) -> usize { todo!() }
    pub fn live_blocks(&self) -> Vec<(usize, usize)> { todo!() }
    pub fn allocated_blocks(&self) -> usize { todo!() }
}

#[derive(Debug, Clone)]
pub struct SlabAllocator {
    classes: Vec<usize>, slab_capacity: usize, free_lists: Vec<Vec<(usize, usize)>>,
    slabs: Vec<Vec<bool>>, live: usize,
}
impl SlabAllocator {
    pub fn new(classes: &[usize], slab_capacity: usize) -> Self { todo!() }
    pub fn class_for(&self, size: usize) -> Option<usize> { todo!() }
    pub fn allocate(&mut self, size: usize) -> Option<usize> { todo!() }
    pub fn deallocate(&mut self, handle: usize) -> bool { todo!() }
    pub fn stats(&self) -> (usize, usize) { todo!() }
    pub fn slab_count(&self) -> usize { todo!() }
    pub fn classes(&self) -> &[usize] { todo!() }
}
