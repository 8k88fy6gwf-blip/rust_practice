//! Project 76: Continuous eBPF Production Profiler
//!
//! Stack-frame flamegraph folder aggregating sampled call stacks into
//! deterministic folded-stack output (`root;child;leaf count`), self/inclusive
//! hotspot rankings, and cross-folder merging.

use std::collections::{BTreeMap, BTreeSet};

/// Aggregates sampled call stacks into Gregg-style folded flamegraph lines.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FlamegraphFolder {
    stacks: BTreeMap<String, u64>,
}

fn top_n(counts: BTreeMap<String, u64>, limit: usize) -> Vec<(String, u64)> {
    let mut rows: Vec<(String, u64)> = counts.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows.truncate(limit);
    rows
}

impl FlamegraphFolder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records `count` samples for a stack ordered root-to-leaf. Empty stacks are ignored.
    pub fn record_stack(&mut self, frames: &[&str], count: u64) {
        if frames.is_empty() || count == 0 {
            return;
        }
        let key = frames.join(";");
        *self.stacks.entry(key).or_insert(0) += count;
    }

    /// Merges counts from another folder into `self`.
    pub fn merge(&mut self, other: &FlamegraphFolder) {
        for (stack, &count) in &other.stacks {
            *self.stacks.entry(stack.clone()).or_insert(0) += count;
        }
    }

    /// Renders deterministic folded lines (`"a;b;c 42"`), sorted lexicographically by stack.
    pub fn to_folded(&self) -> String {
        self.stacks
            .iter()
            .map(|(stack, count)| format!("{stack} {count}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Parses folded-stack text back into a `FlamegraphFolder`, skipping blank/invalid lines.
    pub fn from_folded(input: &str) -> Self {
        let mut folder = Self::new();
        for line in input.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((stack, count_str)) = trimmed.rsplit_once(' ') {
                if !stack.is_empty() {
                    if let Ok(count) = count_str.parse::<u64>() {
                        if count > 0 {
                            *folder.stacks.entry(stack.to_string()).or_insert(0) += count;
                        }
                    }
                }
            }
        }
        folder
    }

    /// Returns top `limit` leaf (on-CPU self-time) frames ordered by count desc, then name asc.
    pub fn top_self(&self, limit: usize) -> Vec<(String, u64)> {
        let mut counts = BTreeMap::new();
        for (stack, &count) in &self.stacks {
            if let Some(leaf) = stack.rsplit(';').next() {
                *counts.entry(leaf.to_string()).or_insert(0) += count;
            }
        }
        top_n(counts, limit)
    }

    /// Returns top `limit` inclusive frames (counting unique frames per stack once).
    pub fn top_inclusive(&self, limit: usize) -> Vec<(String, u64)> {
        let mut counts = BTreeMap::new();
        for (stack, &count) in &self.stacks {
            let unique: BTreeSet<&str> = stack.split(';').collect();
            for frame in unique {
                *counts.entry(frame.to_string()).or_insert(0) += count;
            }
        }
        top_n(counts, limit)
    }
}
