//! State-based CRDTs: G-Counter, PN-Counter, LWW-Register and OR-Set.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GCounter { pub counts: BTreeMap<String, u64> }

impl GCounter {
    pub fn new() -> Self { Self::default() }
    pub fn increment(&mut self, replica: &str, delta: u64) {
        *self.counts.entry(replica.to_string()).or_insert(0) += delta;
    }
    pub fn value(&self) -> u64 { self.counts.values().sum() }
    pub fn merge(&mut self, other: &GCounter) {
        for (k, &v) in &other.counts {
            let e = self.counts.entry(k.clone()).or_insert(0);
            *e = (*e).max(v);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PnCounter { pub pos: GCounter, pub neg: GCounter }

impl PnCounter {
    pub fn new() -> Self { Self::default() }
    pub fn increment(&mut self, replica: &str, delta: u64) { self.pos.increment(replica, delta); }
    pub fn decrement(&mut self, replica: &str, delta: u64) { self.neg.increment(replica, delta); }
    pub fn value(&self) -> i64 { self.pos.value() as i64 - self.neg.value() as i64 }
    pub fn merge(&mut self, other: &PnCounter) { self.pos.merge(&other.pos); self.neg.merge(&other.neg); }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LwwRegister { pub value: i64, pub ts: u64, pub replica: String }

impl LwwRegister {
    pub fn new(value: i64, ts: u64, replica: &str) -> Self {
        Self { value, ts, replica: replica.to_string() }
    }
    pub fn assign(&mut self, value: i64, ts: u64, replica: &str) {
        let newer = ts > self.ts || (ts == self.ts && replica > self.replica.as_str());
        if newer { self.value = value; self.ts = ts; self.replica = replica.to_string(); }
    }
    pub fn merge(&mut self, other: &LwwRegister) {
        if other.ts > self.ts || (other.ts == self.ts && other.replica > self.replica) {
            *self = other.clone();
        }
    }
    pub fn read(&self) -> i64 { self.value }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OrSet {
    pub adds: BTreeMap<String, BTreeSet<String>>,
    pub removes: BTreeMap<String, BTreeSet<String>>,
}

impl OrSet {
    pub fn new() -> Self { Self::default() }
    pub fn add(&mut self, element: &str, tag: &str) {
        self.adds.entry(element.to_string()).or_default().insert(tag.to_string());
    }
    pub fn remove(&mut self, element: &str) -> usize {
        let tags = self.adds.get(element).cloned().unwrap_or_default();
        let n = tags.len();
        let rem = self.removes.entry(element.to_string()).or_default();
        for t in tags { rem.insert(t); }
        n
    }
    pub fn contains(&self, element: &str) -> bool {
        let Some(tags) = self.adds.get(element) else { return false; };
        let rem = self.removes.get(element);
        tags.iter().any(|t| rem.map_or(true, |r| !r.contains(t)))
    }
    pub fn elements(&self) -> BTreeSet<String> {
        self.adds.keys().filter(|k| self.contains(k)).cloned().collect()
    }
    pub fn merge(&mut self, other: &OrSet) {
        for (e, tags) in &other.adds { self.adds.entry(e.clone()).or_default().extend(tags.iter().cloned()); }
        for (e, tags) in &other.removes { self.removes.entry(e.clone()).or_default().extend(tags.iter().cloned()); }
    }
}
