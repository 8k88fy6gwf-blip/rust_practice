//! Buddy allocator with power-of-two splitting/coalescing and a size-class
//! slab allocator with free lists and per-slab occupancy tracking.

use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone)]
pub struct BuddyAllocator {
    pub size: usize,
    max_order: usize,
    free_lists: Vec<BTreeSet<usize>>,
    allocs: HashMap<usize, usize>, // address -> order
}

impl BuddyAllocator {
    pub fn new(size: usize) -> Self {
        assert!(size.is_power_of_two() && size > 0);
        let max_order = size.trailing_zeros() as usize;
        let mut free_lists = vec![BTreeSet::new(); max_order + 1];
        free_lists[max_order].insert(0);
        Self { size, max_order, free_lists, allocs: HashMap::new() }
    }
    fn order_for(size: usize) -> usize {
        if size <= 1 { 0 } else { (usize::BITS - (size - 1).leading_zeros()) as usize }
    }
    pub fn allocate(&mut self, size: usize) -> Option<usize> {
        if size == 0 || size > self.size { return None; }
        let order = Self::order_for(size);
        if order > self.max_order { return None; }
        let mut found = None;
        for o in order..=self.max_order {
            if let Some(&addr) = self.free_lists[o].iter().next() {
                self.free_lists[o].remove(&addr);
                found = Some((o, addr));
                break;
            }
        }
        let (mut o, addr) = found?;
        while o > order {
            o -= 1;
            let buddy = addr + (1usize << o);
            self.free_lists[o].insert(buddy);
        }
        self.allocs.insert(addr, order);
        Some(addr)
    }
    pub fn deallocate(&mut self, addr: usize) -> bool {
        let Some(order) = self.allocs.remove(&addr) else { return false; };
        let mut o = order;
        let mut a = addr;
        while o < self.max_order {
            let buddy = a ^ (1usize << o);
            if self.free_lists[o].remove(&buddy) {
                a = a.min(buddy);
                o += 1;
            } else { break; }
        }
        self.free_lists[o].insert(a);
        true
    }
    pub fn allocated_bytes(&self) -> usize {
        self.allocs.values().map(|&o| 1usize << o).sum()
    }
    pub fn free_bytes(&self) -> usize {
        (0..=self.max_order).map(|o| self.free_lists[o].len() * (1usize << o)).sum()
    }
    pub fn largest_free_block(&self) -> usize {
        for o in (0..=self.max_order).rev() {
            if !self.free_lists[o].is_empty() { return 1usize << o; }
        }
        0
    }
    pub fn live_blocks(&self) -> Vec<(usize, usize)> {
        let mut v: Vec<(usize, usize)> = self.allocs.iter().map(|(&a, &o)| (a, 1usize << o)).collect();
        v.sort_unstable();
        v
    }
    pub fn allocated_blocks(&self) -> usize { self.allocs.len() }
}

#[derive(Debug, Clone)]
pub struct SlabAllocator {
    classes: Vec<usize>,
    slab_capacity: usize,
    free_lists: Vec<Vec<(usize, usize)>>, // (slab index, slot)
    slabs: Vec<Vec<bool>>,
    live: usize,
}

impl SlabAllocator {
    pub fn new(classes: &[usize], slab_capacity: usize) -> Self {
        assert!(!classes.is_empty() && slab_capacity > 0);
        let mut classes = classes.to_vec();
        classes.sort_unstable();
        Self {
            free_lists: vec![Vec::new(); classes.len()],
            classes,
            slab_capacity,
            slabs: Vec::new(),
            live: 0,
        }
    }
    pub fn class_for(&self, size: usize) -> Option<usize> {
        self.classes.iter().position(|&c| c >= size)
    }
    pub fn allocate(&mut self, size: usize) -> Option<usize> {
        if size == 0 { return None; }
        let ci = self.class_for(size)?;
        if self.free_lists[ci].is_empty() {
            let sid = self.slabs.len();
            self.slabs.push(vec![false; self.slab_capacity]);
            for slot in (0..self.slab_capacity).rev() {
                self.free_lists[ci].push((sid, slot));
            }
        }
        let (sid, slot) = self.free_lists[ci].pop()?;
        self.slabs[sid][slot] = true;
        self.live += 1;
        Some((ci << 24) | (sid << 12) | slot)
    }
    pub fn deallocate(&mut self, handle: usize) -> bool {
        let ci = (handle >> 24) & 0xff;
        let sid = (handle >> 12) & 0xfff;
        let slot = handle & 0xfff;
        if ci >= self.classes.len() || sid >= self.slabs.len() || slot >= self.slab_capacity {
            return false;
        }
        if !self.slabs[sid][slot] { return false; }
        self.slabs[sid][slot] = false;
        self.free_lists[ci].push((sid, slot));
        self.live -= 1;
        false || true
    }
    pub fn stats(&self) -> (usize, usize) {
        let total = self.slabs.len() * self.slab_capacity;
        (self.live, total)
    }
    pub fn slab_count(&self) -> usize { self.slabs.len() }
    pub fn classes(&self) -> &[usize] { &self.classes }
}
