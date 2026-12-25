//! Project 91: Custom rustc Driver & MIR Static Analyzer
//!
//! Pure-`std` control-flow graph (CFG) reachability and dominator analysis
//! modeling the dataflow queries performed on compiler MIR basic blocks.

use std::collections::{BTreeSet, HashSet, VecDeque};

/// Directed control-flow graph of basic blocks indexed `0..num_blocks`.
#[derive(Debug, Clone)]
pub struct Cfg {
    num_blocks: usize,
    succs: Vec<Vec<usize>>,
    preds: Vec<Vec<usize>>,
}

impl Cfg {
    pub fn new(num_blocks: usize) -> Self {
        Self {
            num_blocks,
            succs: vec![Vec::new(); num_blocks],
            preds: vec![Vec::new(); num_blocks],
        }
    }

    /// Adds a directed control-flow edge `from -> to`.
    pub fn add_edge(&mut self, from: usize, to: usize) {
        assert!(from < self.num_blocks && to < self.num_blocks);
        if !self.succs[from].contains(&to) {
            self.succs[from].push(to);
            self.preds[to].push(from);
        }
    }

    /// Returns the number of basic blocks in the graph.
    pub fn num_blocks(&self) -> usize {
        self.num_blocks
    }

    /// Returns all blocks reachable from `entry`.
    pub fn reachable(&self, entry: usize) -> HashSet<usize> {
        let mut seen = HashSet::new();
        if entry >= self.num_blocks {
            return seen;
        }
        let mut q = VecDeque::new();
        seen.insert(entry);
        q.push_back(entry);
        while let Some(u) = q.pop_front() {
            for &v in &self.succs[u] {
                if seen.insert(v) {
                    q.push_back(v);
                }
            }
        }
        seen
    }

    /// Computes dominator sets for every reachable block starting from `entry`.
    /// Unreachable blocks have an empty dominator set.
    pub fn dominators(&self, entry: usize) -> Vec<BTreeSet<usize>> {
        let reach = self.reachable(entry);
        let reach_sorted: BTreeSet<usize> = reach.iter().copied().collect();
        let mut dom: Vec<BTreeSet<usize>> = (0..self.num_blocks)
            .map(|b| {
                if b == entry && reach.contains(&entry) {
                    BTreeSet::from([entry])
                } else if reach.contains(&b) {
                    reach_sorted.clone()
                } else {
                    BTreeSet::new()
                }
            })
            .collect();

        let mut changed = true;
        while changed {
            changed = false;
            for &b in &reach_sorted {
                if b == entry {
                    continue;
                }
                let mut iter = self.preds[b].iter().copied().filter(|p| reach.contains(p));
                let Some(first) = iter.next() else {
                    continue;
                };
                let mut next = dom[first].clone();
                for p in iter {
                    next = next.intersection(&dom[p]).copied().collect();
                }
                next.insert(b);
                if next != dom[b] {
                    dom[b] = next;
                    changed = true;
                }
            }
        }
        dom
    }

    /// Returns `true` if block `a` dominates block `b` with respect to `entry`.
    pub fn dominates(&self, entry: usize, a: usize, b: usize) -> bool {
        if b >= self.num_blocks {
            return false;
        }
        self.dominators(entry)[b].contains(&a)
    }
}
