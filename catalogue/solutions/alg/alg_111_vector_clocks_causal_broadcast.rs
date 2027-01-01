//! Vector clocks and a causal broadcast simulation with deferred delivery.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorClock { pub clock: Vec<u64> }

impl VectorClock {
    pub fn new(n: usize) -> Self { Self { clock: vec![0; n] } }
    pub fn tick(&mut self, process: usize) { assert!(process < self.clock.len()); self.clock[process] += 1; }
    pub fn merge(&mut self, other: &VectorClock) {
        assert_eq!(self.clock.len(), other.clock.len());
        for (a, &b) in self.clock.iter_mut().zip(&other.clock) { *a = (*a).max(b); }
    }
    pub fn happens_before(&self, other: &VectorClock) -> bool {
        assert_eq!(self.clock.len(), other.clock.len());
        self.clock.iter().zip(&other.clock).all(|(a, b)| a <= b)
            && self.clock.iter().zip(&other.clock).any(|(a, b)| a < b)
    }
    pub fn concurrent(&self, other: &VectorClock) -> bool {
        !self.happens_before(other) && !other.happens_before(self) && self != other
    }
    pub fn get(&self, i: usize) -> u64 { self.clock[i] }
}

#[derive(Debug, Clone)]
struct Pending { sender: usize, clock: Vec<u64>, message: String }

#[derive(Debug, Clone)]
pub struct CausalBroadcast {
    pub n: usize,
    pub clocks: Vec<VectorClock>,
    pending: Vec<Pending>,
    pub delivered: Vec<(usize, String)>,
}

impl CausalBroadcast {
    pub fn new(n: usize) -> Self {
        Self { n, clocks: vec![VectorClock::new(n); n], pending: Vec::new(), delivered: Vec::new() }
    }
    pub fn broadcast(&mut self, sender: usize, message: &str) -> (Vec<u64>, String) {
        assert!(sender < self.n);
        self.clocks[sender].tick(sender);
        (self.clocks[sender].clock.clone(), message.to_string())
    }
    pub fn receive(&mut self, receiver: usize, sender: usize, clock: Vec<u64>, message: String) -> Vec<(usize, String)> {
        assert!(receiver < self.n && sender < self.n && clock.len() == self.n);
        self.pending.push(Pending { sender, clock, message });
        let mut newly = Vec::new();
        loop {
            let mut deliver_idx = None;
            for (i, p) in self.pending.iter().enumerate() {
                let jclock = &self.clocks[receiver].clock;
                let causal_ready = p.clock[p.sender] == jclock[p.sender] + 1
                    && p.clock.iter().enumerate().all(|(k, &v)| k == p.sender || v <= jclock[k]);
                if causal_ready { deliver_idx = Some(i); break; }
            }
            let Some(idx) = deliver_idx else { break; };
            let p = self.pending.remove(idx);
            self.clocks[receiver].tick(p.sender);
            let item = (p.sender, p.message);
            self.delivered.push((receiver, item.1.clone()));
            newly.push(item);
        }
        newly
    }
    pub fn pending_count(&self) -> usize { self.pending.len() }
    pub fn delivered_count(&self, receiver: usize) -> usize {
        self.delivered.iter().filter(|(r, _)| *r == receiver).count()
    }
}

pub fn topological_sort_causal(events: &[(usize, Vec<u64>)]) -> Option<Vec<usize>> {
    let n = events.len();
    let mut indeg = vec![0usize; n];
    let mut adj = vec![Vec::new(); n];
    for i in 0..n {
        for j in 0..n {
            if i == j { continue; }
            let before = events[i].1.iter().zip(&events[j].1).all(|(a, b)| a <= b)
                && events[i].1.iter().zip(&events[j].1).any(|(a, b)| a < b);
            if before { adj[i].push(j); indeg[j] += 1; }
        }
    }
    let mut ready: BTreeSet<usize> = (0..n).filter(|&i| indeg[i] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(&u) = ready.iter().next() {
        ready.remove(&u);
        order.push(u);
        for &v in &adj[u] { indeg[v] -= 1; if indeg[v] == 0 { ready.insert(v); } }
    }
    if order.len() == n { Some(order) } else { None }
}
