//! Chandy-Lamport distributed snapshot simulation over FIFO channels.

use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event { Message(i64), Marker }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub states: Vec<Option<i64>>,
    pub channels: HashMap<(usize, usize), Vec<i64>>,
}

#[derive(Debug, Clone)]
pub struct SnapshotSim {
    pub n: usize,
    pub local_state: Vec<i64>,
    channels: HashMap<(usize, usize), VecDeque<Event>>,
    snapshotted: Vec<bool>,
    channel_closed: HashSet<(usize, usize)>,
    snapshot_states: Vec<Option<i64>>,
    recorded: HashMap<(usize, usize), Vec<i64>>,
}

impl SnapshotSim {
    pub fn new(n: usize) -> Self {
        assert!(n >= 2);
        let mut channels = HashMap::new();
        for i in 0..n { for j in 0..n { if i != j { channels.insert((i, j), VecDeque::new()); } } }
        Self { n, local_state: vec![0; n], channels, snapshotted: vec![false; n],
               channel_closed: HashSet::new(), snapshot_states: vec![None; n], recorded: HashMap::new() }
    }
    pub fn send(&mut self, from: usize, to: usize, value: i64) {
        assert!(from < self.n && to < self.n && from != to);
        self.channels.get_mut(&(from, to)).unwrap().push_back(Event::Message(value));
    }
    fn start_snapshot(&mut self, p: usize) {
        self.snapshotted[p] = true;
        self.snapshot_states[p] = Some(self.local_state[p]);
        for q in 0..self.n {
            if q != p {
                self.channels.get_mut(&(p, q)).unwrap().push_back(Event::Marker);
            }
        }
    }
    pub fn initiate_snapshot(&mut self, initiator: usize) { self.start_snapshot(initiator); }
    pub fn deliver(&mut self, from: usize, to: usize) -> Option<Event> {
        let ev = self.channels.get_mut(&(from, to))?.pop_front()?;
        match &ev {
            Event::Message(v) => {
                self.local_state[to] += *v;
                if self.snapshotted[to] && self.snapshotted[from] && !self.channel_closed.contains(&(from, to)) {
                    self.recorded.entry((from, to)).or_default().push(*v);
                }
            }
            Event::Marker => {
                if !self.snapshotted[to] {
                    self.start_snapshot(to);
                }
                self.channel_closed.insert((from, to));
                self.recorded.entry((from, to)).or_default();
            }
        }
        Some(ev)
    }
    pub fn drain(&mut self) -> usize {
        let mut count = 0;
        for from in 0..self.n {
            for to in 0..self.n {
                if from == to { continue; }
                while self.channels.get(&(from, to)).map_or(false, |c| !c.is_empty()) {
                    self.deliver(from, to);
                    count += 1;
                }
            }
        }
        count
    }
    pub fn snapshot(&self) -> Snapshot {
        let channels = self.recorded.iter().map(|(&k, v)| (k, v.clone())).collect();
        Snapshot { states: self.snapshot_states.clone(), channels }
    }
    pub fn total_snapshot_value(&self) -> Option<i64> {
        if self.snapshot_states.iter().any(|s| s.is_none()) { return None; }
        let states: i64 = self.snapshot_states.iter().map(|s| s.unwrap()).sum();
        let channels: i64 = self.recorded.values().flat_map(|v| v.iter()).sum();
        Some(states + channels)
    }
    pub fn can_deliver_marker(&self, from: usize, to: usize) -> bool {
        self.channels.get(&(from, to)).map_or(false, |c| c.iter().any(|e| *e == Event::Marker))
    }
    pub fn is_complete(&self) -> bool {
        self.snapshotted.iter().all(|&s| s) && (0..self.n).all(|i| (0..self.n).all(|j| i == j || self.channel_closed.contains(&(i, j))))
    }
}
