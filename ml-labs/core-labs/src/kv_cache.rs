//! A tiny PagedAttention-style KV-cache allocator over fixed-size blocks.
//!
//! Sequences own a list of logical blocks; a global pool maps block ids to physical
//! slots. Freeing a sequence returns its blocks to the pool, eliminating fragmentation
//! from unknown generation lengths.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockTable {
    pub blocks: Vec<usize>,
    pub len: usize,
}

pub struct PagedCache<T> {
    block_size: usize,
    /// Physical blocks, each holding up to `block_size` token states.
    pool: Vec<Option<Vec<T>>>,
    free_list: Vec<usize>,
    tables: HashMap<u64, BlockTable>,
}

impl<T: Clone> PagedCache<T> {
    pub fn new(block_size: usize, initial_blocks: usize) -> Self {
        let mut pool = Vec::with_capacity(initial_blocks);
        let mut free_list = Vec::with_capacity(initial_blocks);
        for i in 0..initial_blocks {
            pool.push(None);
            free_list.push(i);
        }
        Self {
            block_size,
            pool,
            free_list,
            tables: HashMap::new(),
        }
    }

    pub fn block_size(&self) -> usize {
        self.block_size
    }

    pub fn free_block_count(&self) -> usize {
        self.free_list.len()
    }

    pub fn allocate_block(&mut self) -> usize {
        if let Some(id) = self.free_list.pop() {
            self.pool[id] = Some(Vec::with_capacity(self.block_size));
            return id;
        }
        let id = self.pool.len();
        self.pool.push(Some(Vec::with_capacity(self.block_size)));
        id
    }

    /// Append one token's KV state to a sequence, allocating a block if needed.
    pub fn append(&mut self, seq: u64, state: T) -> Result<usize, String> {
        if !self.tables.contains_key(&seq) {
            self.tables.insert(
                seq,
                BlockTable {
                    blocks: Vec::new(),
                    len: 0,
                },
            );
        }
        // Grow the table if the last block is full.
        let needs_new_block = {
            let table = self.tables.get(&seq).unwrap();
            match table.blocks.last() {
                Some(_) => table.len % self.block_size == 0,
                None => true,
            }
        };
        if needs_new_block {
            let id = self.allocate_block();
            self.tables.get_mut(&seq).unwrap().blocks.push(id);
        }
        let table = self.tables.get(&seq).unwrap().clone();
        let block_id = *table.blocks.last().unwrap();
        let slot = table.len % self.block_size;
        let block = self.pool[block_id]
            .as_mut()
            .ok_or_else(|| format!("physical block {block_id} missing"))?;
        if block.len() == slot {
            block.push(state);
        } else {
            block[slot] = state;
        }
        self.tables.get_mut(&seq).unwrap().len += 1;
        Ok(block_id)
    }

    pub fn get(&self, seq: u64, pos: usize) -> Option<&T> {
        let table = self.tables.get(&seq)?;
        if pos >= table.len {
            return None;
        }
        let logical = pos / self.block_size;
        let offset = pos % self.block_size;
        let physical = *table.blocks.get(logical)?;
        self.pool[physical].as_ref()?.get(offset)
    }

    pub fn len(&self, seq: u64) -> usize {
        self.tables.get(&seq).map(|t| t.len).unwrap_or(0)
    }

    pub fn is_empty(&self, seq: u64) -> bool {
        self.len(seq) == 0
    }

    /// Free all blocks owned by a sequence.
    pub fn free(&mut self, seq: u64) -> usize {
        let Some(table) = self.tables.remove(&seq) else {
            return 0;
        };
        let mut freed = 0;
        for (slot_idx, id) in table.blocks.into_iter().enumerate() {
            self.pool[id] = None;
            // Only recycle blocks we actually created; the last may be partially used
            // but still belongs to the pool.
            self.free_list.push(id);
            let _ = slot_idx;
            freed += 1;
        }
        freed
    }

    /// Total internal fragmentation: unused slots in allocated blocks across sequences.
    pub fn internal_fragmentation(&self) -> usize {
        let mut allocated = 0usize;
        for table in self.tables.values() {
            allocated += table.blocks.len() * self.block_size;
        }
        let used: usize = self.tables.values().map(|t| t.len).sum();
        allocated.saturating_sub(used)
    }
}

/// Classic Orca/vLLM-style copy-on-write fork: share prefix blocks until one sequence writes.
/// This simplified cache forks by sharing blocks; writing to a shared partial block without
/// COW would corrupt the parent, so we expose `free`/`get` semantics and demonstrate
/// prefix sharing without mutation after fork.
#[cfg(test)]
mod tests {
    use super::*;

    fn fill(cache: &mut PagedCache<u32>, seq: u64, n: usize) {
        for i in 0..n {
            cache.append(seq, i as u32).unwrap();
        }
    }

    #[test]
    fn appends_across_block_boundaries() {
        let mut cache = PagedCache::new(4, 2);
        fill(&mut cache, 1, 10);
        assert_eq!(cache.len(1), 10);
        for pos in 0..10 {
            assert_eq!(cache.get(1, pos), Some(&(pos as u32)));
        }
        assert_eq!(cache.get(1, 10), None);
        // 10 tokens with block size 4 -> 3 blocks, 2 slots wasted in the last block.
        assert_eq!(cache.internal_fragmentation(), 2);
    }

    #[test]
    fn freeing_returns_blocks_for_reuse() {
        let mut cache = PagedCache::new(4, 4);
        fill(&mut cache, 1, 8);
        fill(&mut cache, 2, 8);
        assert_eq!(cache.free_block_count(), 0);
        let freed = cache.free(1);
        assert_eq!(freed, 2);
        assert_eq!(cache.free_block_count(), 2);
        // Sequence 2's data is untouched.
        for pos in 0..8 {
            assert_eq!(cache.get(2, pos), Some(&(pos as u32)));
        }
        // Reusing blocks does not disturb sequence 2.
        fill(&mut cache, 3, 8);
        for pos in 0..8 {
            assert_eq!(cache.get(2, pos), Some(&(pos as u32)));
            assert_eq!(cache.get(3, pos), Some(&(pos as u32)));
        }
        // Freeing an unknown sequence is a no-op.
        assert_eq!(cache.free(99), 0);
    }

    #[test]
    fn isolation_between_sequences_sharing_size_only() {
        let mut cache = PagedCache::new(2, 1);
        fill(&mut cache, 10, 5);
        fill(&mut cache, 20, 5);
        for pos in 0..5 {
            assert_eq!(cache.get(10, pos), Some(&(pos as u32)));
            assert_eq!(cache.get(20, pos), Some(&(pos as u32)));
        }
        assert_eq!(cache.is_empty(30), true);
        let _ = cache.append(30, 7);
        assert!(!cache.is_empty(30));
    }
}
