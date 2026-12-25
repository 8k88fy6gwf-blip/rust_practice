//! Project 76: Continuous eBPF Production Profiler
//!
//! Stack-frame flamegraph folder aggregating sampled call stacks into
//! deterministic folded-stack output (`root;child;leaf count`), self/inclusive
//! hotspot rankings, and cross-folder merging.

use std::collections::BTreeMap;

/// Aggregates sampled call stacks into Gregg-style folded flamegraph lines.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FlamegraphFolder {
    stacks: BTreeMap<String, u64>,
}

impl FlamegraphFolder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records `count` samples for a stack ordered root-to-leaf. Empty stacks are ignored.
    pub fn record_stack(&mut self, frames: &[&str], count: u64) {
        let _ = (frames, count);
        todo!("join frames with ';' and accumulate count")
    }

    /// Merges counts from another folder into `self`.
    pub fn merge(&mut self, other: &FlamegraphFolder) {
        let _ = other;
        todo!("sum stack counts from other into self")
    }

    /// Renders deterministic folded lines (`"a;b;c 42"`), sorted lexicographically by stack.
    pub fn to_folded(&self) -> String {
        todo!("format sorted stacks separated by newlines")
    }

    /// Parses folded-stack text back into a `FlamegraphFolder`, skipping blank/invalid lines.
    pub fn from_folded(input: &str) -> Self {
        let _ = input;
        todo!("parse '<stack> <count>' lines")
    }

    /// Returns top `limit` leaf (on-CPU self-time) frames ordered by count desc, then name asc.
    pub fn top_self(&self, limit: usize) -> Vec<(String, u64)> {
        let _ = limit;
        todo!("aggregate leaf frame counts and sort descending")
    }

    /// Returns top `limit` inclusive frames (counting unique frames per stack once).
    pub fn top_inclusive(&self, limit: usize) -> Vec<(String, u64)> {
        let _ = limit;
        todo!("aggregate unique frame counts per stack and sort descending")
    }
}
