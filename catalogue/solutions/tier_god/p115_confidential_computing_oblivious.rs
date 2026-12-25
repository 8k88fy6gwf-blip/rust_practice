//! Project 115: Confidential Computing & Oblivious RAM (ORAM) Enclave Runtime
//!
//! Pure-`std` Path ORAM binary-tree simulation with position map, stash,
//! full-path read, leaf remapping, and greedy leaf-to-root eviction.

use std::collections::HashMap;

/// A single encrypted ORAM block tagged with its logical `id` and mapped `leaf`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub id: usize,
    pub leaf: usize,
    pub data: Vec<u8>,
}

/// Returns the 1-indexed binary-tree node ids along the path from root (`1`)
/// to `leaf` (inclusive).
pub fn path_nodes(height: usize, leaf: usize) -> Vec<usize> {
    let mut node = (1usize << height) + leaf;
    let mut path = Vec::with_capacity(height + 1);
    while node >= 1 {
        path.push(node);
        node >>= 1;
    }
    path.reverse();
    path
}

/// Deterministic Path ORAM simulator (caller supplies `new_leaf` per access).
pub struct PathOram {
    height: usize,
    bucket_size: usize,
    position_map: HashMap<usize, usize>,
    stash: Vec<Block>,
    tree: Vec<Vec<Block>>,
    access_count: usize,
}

impl PathOram {
    /// Creates a tree of `height` (`2^height` leaves) with buckets of capacity `bucket_size`.
    pub fn new(height: usize, bucket_size: usize) -> Self {
        let total_nodes = 1usize << (height + 1);
        Self {
            height,
            bucket_size,
            position_map: HashMap::new(),
            stash: Vec::new(),
            tree: vec![Vec::new(); total_nodes],
            access_count: 0,
        }
    }

    fn node_covers_leaf(&self, node: usize, leaf: usize) -> bool {
        let depth = (usize::BITS - node.leading_zeros() - 1) as usize;
        let leaf_node = (1usize << self.height) + leaf;
        (leaf_node >> (self.height - depth)) == node
    }

    /// Reads (or writes if `write_data` is `Some`) logical `block_id`, remapping
    /// it to `new_leaf` in `[0, 2^height)` and evicting along the old path.
    pub fn access(
        &mut self,
        block_id: usize,
        write_data: Option<Vec<u8>>,
        new_leaf: usize,
    ) -> Vec<u8> {
        let num_leaves = 1usize << self.height;
        assert!(new_leaf < num_leaves, "leaf index out of bounds");
        self.access_count += 1;

        let old_leaf = self.position_map.insert(block_id, new_leaf).unwrap_or(0);
        let path = path_nodes(self.height, old_leaf);

        // Read all buckets along old_leaf's path into the stash.
        for &node in &path {
            let drained = std::mem::take(&mut self.tree[node]);
            self.stash.extend(drained);
        }

        // Locate, update (or insert), and remap target block in stash.
        let result = if let Some(b) = self.stash.iter_mut().find(|b| b.id == block_id) {
            b.leaf = new_leaf;
            if let Some(data) = write_data {
                b.data = data;
            }
            b.data.clone()
        } else {
            let data = write_data.unwrap_or_default();
            self.stash.push(Block {
                id: block_id,
                leaf: new_leaf,
                data: data.clone(),
            });
            data
        };

        // Greedy bottom-up eviction back onto old_leaf's path.
        for &node in path.iter().rev() {
            let mut placed = 0usize;
            let mut idx = 0usize;
            while idx < self.stash.len() && placed < self.bucket_size {
                if self.node_covers_leaf(node, self.stash[idx].leaf) {
                    let block = self.stash.swap_remove(idx);
                    self.tree[node].push(block);
                    placed += 1;
                } else {
                    idx += 1;
                }
            }
        }

        result
    }

    /// Number of blocks currently residing in the enclave stash.
    pub fn stash_len(&self) -> usize {
        self.stash.len()
    }

    /// Total number of accesses executed so far.
    pub fn access_count(&self) -> usize {
        self.access_count
    }

    /// Verifies bucket capacity limits and that every stored block sits on the
    /// path to its assigned leaf in `position_map`.
    pub fn check_invariants(&self) -> bool {
        for (node, bucket) in self.tree.iter().enumerate().skip(1) {
            if bucket.len() > self.bucket_size {
                return false;
            }
            for block in bucket {
                if self.position_map.get(&block.id) != Some(&block.leaf) {
                    return false;
                }
                if !self.node_covers_leaf(node, block.leaf) {
                    return false;
                }
            }
        }
        true
    }
}
