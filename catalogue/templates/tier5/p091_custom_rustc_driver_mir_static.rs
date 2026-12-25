//! Project 91: Custom rustc Driver & MIR Static Analyzer
//!
//! Pure-`std` control-flow graph (CFG) reachability and dominator analysis
//! modeling the dataflow queries performed on compiler MIR basic blocks.

use std::collections::{BTreeSet, HashSet};

/// Directed control-flow graph of basic blocks indexed `0..num_blocks`.
#[derive(Debug, Clone)]
pub struct Cfg {
    num_blocks: usize,
    succs: Vec<Vec<usize>>,
    preds: Vec<Vec<usize>>,
}

impl Cfg {
    pub fn new(num_blocks: usize) -> Self {
        let _ = num_blocks;
        todo!("initialize empty CFG with num_blocks nodes")
    }

    /// Adds a directed control-flow edge `from -> to`.
    pub fn add_edge(&mut self, from: usize, to: usize) {
        let _ = (from, to);
        todo!("record successor and predecessor edge")
    }

    /// Returns the number of basic blocks in the graph.
    pub fn num_blocks(&self) -> usize {
        todo!("return num_blocks")
    }

    /// Returns all blocks reachable from `entry`.
    pub fn reachable(&self, entry: usize) -> HashSet<usize> {
        let _ = entry;
        todo!("BFS/DFS from entry")
    }

    /// Computes dominator sets for every reachable block starting from `entry`.
    /// Unreachable blocks have an empty dominator set.
    pub fn dominators(&self, entry: usize) -> Vec<BTreeSet<usize>> {
        let _ = entry;
        todo!("iterative dataflow intersection over predecessors")
    }

    /// Returns `true` if block `a` dominates block `b` with respect to `entry`.
    pub fn dominates(&self, entry: usize, a: usize, b: usize) -> bool {
        let _ = (entry, a, b);
        todo!("check membership in dominators(entry)[b]")
    }
}
