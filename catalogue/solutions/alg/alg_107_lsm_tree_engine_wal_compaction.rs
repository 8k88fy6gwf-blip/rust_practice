//! Log-structured merge tree with memtable, bloom-filtered sorted runs and compaction.

use std::collections::BTreeMap;

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Debug, Clone)]
pub struct BloomFilter { bits: Vec<u64>, k: usize }

impl BloomFilter {
    pub fn new(expected_items: usize) -> Self {
        let nbits = (expected_items.max(1) * 16).max(64);
        Self { bits: vec![0; (nbits + 63) / 64], k: 3 }
    }
    fn hash(&self, key: i64, i: usize) -> usize {
        let total_bits = self.bits.len() * 64;
        (splitmix(key as u64 ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15)) as usize) % total_bits
    }
    pub fn insert(&mut self, key: i64) {
        for i in 0..self.k {
            let h = self.hash(key, i);
            self.bits[h / 64] |= 1u64 << (h % 64);
        }
    }
    pub fn might_contain(&self, key: i64) -> bool {
        (0..self.k).all(|i| {
            let h = self.hash(key, i);
            self.bits[h / 64] & (1u64 << (h % 64)) != 0
        })
    }
}

#[derive(Debug, Clone)]
pub struct SsTable {
    pub entries: Vec<(i64, Option<i64>)>,
    bloom: BloomFilter,
}

impl SsTable {
    pub fn new(entries: Vec<(i64, Option<i64>)>) -> Self {
        let mut bloom = BloomFilter::new(entries.len());
        for &(k, _) in &entries { bloom.insert(k); }
        Self { entries, bloom }
    }
    pub fn get(&self, key: i64) -> Option<Option<i64>> {
        if !self.bloom.might_contain(key) { return None; }
        self.entries.binary_search_by_key(&key, |&(k, _)| k).ok().map(|i| self.entries[i].1)
    }
}

#[derive(Debug, Clone)]
pub struct LsmEngine {
    pub memtable: BTreeMap<i64, Option<i64>>,
    pub memtable_limit: usize,
    /// Newest run first.
    pub runs: Vec<SsTable>,
    pub flushes: usize,
    pub compactions: usize,
}

impl LsmEngine {
    pub fn new(memtable_limit: usize) -> Self {
        Self { memtable: BTreeMap::new(), memtable_limit: memtable_limit.max(1), runs: Vec::new(), flushes: 0, compactions: 0 }
    }
    pub fn put(&mut self, key: i64, value: i64) {
        self.memtable.insert(key, Some(value));
        if self.memtable.len() >= self.memtable_limit { self.flush(); }
    }
    pub fn delete(&mut self, key: i64) {
        self.memtable.insert(key, None);
        if self.memtable.len() >= self.memtable_limit { self.flush(); }
    }
    pub fn flush(&mut self) {
        if self.memtable.is_empty() { return; }
        let had_tombstones = self.memtable.values().any(|v| v.is_none());
        let entries: Vec<(i64, Option<i64>)> = std::mem::take(&mut self.memtable).into_iter().collect();
        self.runs.insert(0, SsTable::new(entries));
        self.flushes += 1;
        if self.runs.len() >= 3 {
            self.compact_all();
            self.compactions += 1;
        }
        let _ = had_tombstones;
    }
    pub fn get(&self, key: i64) -> Option<i64> {
        if let Some(v) = self.memtable.get(&key) { return *v; }
        for run in &self.runs {
            if let Some(v) = run.get(key) { return v; }
        }
        None
    }
    pub fn compact_all(&mut self) {
        if self.memtable.len() > 0 { self.flush(); }
        let mut merged: BTreeMap<i64, Option<i64>> = BTreeMap::new();
        for run in &self.runs {
            for &(k, v) in &run.entries {
                merged.entry(k).or_insert(v);
            }
        }
        let entries: Vec<(i64, Option<i64>)> = merged.into_iter().filter(|(_, v)| v.is_some()).collect();
        self.runs = vec![SsTable::new(entries)];
    }
    pub fn scan(&self, lo: i64, hi: i64) -> Vec<(i64, i64)> {
        if lo >= hi { return Vec::new(); }
        let mut all: BTreeMap<i64, Option<i64>> = self.memtable.clone();
        for run in &self.runs {
            for &(k, v) in &run.entries { all.entry(k).or_insert(v); }
        }
        all.into_iter().filter_map(|(k, v)| if k >= lo && k < hi { v.map(|x| (k, x)) } else { None }).collect()
    }
}
