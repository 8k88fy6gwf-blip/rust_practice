//! Vector clocks with happens-before, concurrency, and merge operations.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorClock { pub slots: Vec<u64> }
impl VectorClock {
    pub fn new(n: usize) -> Self { Self { slots: vec![0; n] } }
    pub fn tick(&mut self, p: usize) { self.slots[p] += 1; }
    pub fn merge(&mut self, other: &VectorClock) {
        assert_eq!(self.slots.len(), other.slots.len());
        for (a, &b) in self.slots.iter_mut().zip(&other.slots) { *a = (*a).max(b); }
    }
    pub fn happens_before(&self, other: &VectorClock) -> bool {
        assert_eq!(self.slots.len(), other.slots.len());
        self.slots.iter().zip(&other.slots).all(|(a, b)| a <= b)
            && self.slots.iter().zip(&other.slots).any(|(a, b)| a < b)
    }
    pub fn concurrent(&self, other: &VectorClock) -> bool {
        !self.happens_before(other) && !other.happens_before(self) && self != other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_causally_related_events() {
        let mut a = VectorClock::new(3);
        a.tick(0);
        let mut b = a.clone();
        b.tick(1);
        assert!(a.happens_before(&b));
        assert!(!b.happens_before(&a));
        assert!(!a.concurrent(&b));
    }

    #[test]
    fn detects_concurrency_and_merges() {
        let mut a = VectorClock::new(2);
        let mut b = VectorClock::new(2);
        a.tick(0); b.tick(1);
        assert!(a.concurrent(&b));
        a.merge(&b);
        assert!(b.happens_before(&a));
        assert_eq!(a.slots, vec![1, 1]);
    }
}
