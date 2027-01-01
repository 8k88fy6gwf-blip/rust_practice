//! State-based G-Counter and LWW-Register CRDTs with join/merge.

use std::collections::BTreeMap;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LwwRegister { pub value: String, pub ts: u64, pub replica: String }
impl LwwRegister {
    pub fn new(value: &str, ts: u64, replica: &str) -> Self {
        Self { value: value.into(), ts, replica: replica.into() }
    }
    pub fn merge(&mut self, other: &LwwRegister) {
        let newer = other.ts > self.ts || (other.ts == self.ts && other.replica > self.replica);
        if newer { *self = other.clone(); }
    }
    pub fn read(&self) -> &str { &self.value }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcounter_merges_commutatively_and_idempotently() {
        let mut a = GCounter::new();
        let mut b = GCounter::new();
        a.increment("a", 4); a.increment("a", 2);
        b.increment("b", 9);
        let mut ab = a.clone(); ab.merge(&b);
        let mut ba = b.clone(); ba.merge(&a);
        assert_eq!(ab.value(), 15);
        assert_eq!(ab, ba);
        ab.merge(&a);
        assert_eq!(ab.value(), 15);
    }

    #[test]
    fn lww_register_uses_timestamp_then_replica() {
        let mut r = LwwRegister::new("old", 5, "a");
        r.merge(&LwwRegister::new("stale", 4, "z"));
        assert_eq!(r.read(), "old");
        r.merge(&LwwRegister::new("tie-winner", 5, "b"));
        assert_eq!(r.read(), "tie-winner");
        r.merge(&LwwRegister::new("latest", 6, "a"));
        assert_eq!(r.read(), "latest");
    }
}
