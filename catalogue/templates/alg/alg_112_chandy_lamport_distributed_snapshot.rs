//! Starter for Chandy-Lamport snapshot simulation.
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event { Message(i64), Marker }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot { pub states: Vec<Option<i64>>, pub channels: HashMap<(usize, usize), Vec<i64>> }
#[derive(Debug, Clone)]
pub struct SnapshotSim { pub n: usize, pub local_state: Vec<i64> }
impl SnapshotSim {
    pub fn new(n: usize) -> Self { todo!() }
    pub fn send(&mut self, from: usize, to: usize, value: i64) { todo!() }
    pub fn initiate_snapshot(&mut self, initiator: usize) { todo!() }
    pub fn deliver(&mut self, from: usize, to: usize) -> Option<Event> { todo!() }
    pub fn drain(&mut self) -> usize { todo!() }
    pub fn snapshot(&self) -> Snapshot { todo!() }
    pub fn total_snapshot_value(&self) -> Option<i64> { todo!() }
    pub fn can_deliver_marker(&self, from: usize, to: usize) -> bool { todo!() }
    pub fn is_complete(&self) -> bool { todo!() }
}
