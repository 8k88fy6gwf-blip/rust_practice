//! Starter for a deterministic single-process Raft simulation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role { Follower, Candidate, Leader }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogEntry { pub term: u64, pub value: i64 }

#[derive(Debug, Clone)]
pub struct RaftNode {
    pub id: usize,
    pub term: u64,
    pub voted_for: Option<usize>,
    pub log: Vec<LogEntry>,
    pub commit_index: i64,
    pub state: Role,
    pub election_elapsed: u64,
    pub election_timeout: u64,
    pub next_index: Vec<usize>,
    pub match_index: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct RaftCluster {
    pub nodes: Vec<RaftNode>,
    crashed: Vec<bool>,
    rng: u64,
}

impl RaftCluster {
    pub fn new(n: usize, seed: u64) -> Self { todo!() }
    pub fn crash(&mut self, id: usize) { todo!() }
    pub fn recover(&mut self, id: usize) { todo!() }
    pub fn leader(&self) -> Option<usize> { todo!() }
    pub fn tick(&mut self) { todo!() }
    pub fn tick_n(&mut self, steps: usize) { todo!() }
    pub fn propose(&mut self, leader: usize, value: i64) -> bool { todo!() }
}
