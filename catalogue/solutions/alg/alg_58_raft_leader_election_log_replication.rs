//! Deterministic single-process Raft simulation: terms, RequestVote,
//! AppendEntries log replication with conflict truncation, commit advancement
//! by majority replication, leader failover and recovery.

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
pub struct Rng { state: u64 }
impl Rng {
    fn new(seed: u64) -> Self { Self { state: seed ^ 0xa5a5_5a5a_1234_5678 } }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z ^ (z >> 31)
    }
}

#[derive(Debug, Clone)]
pub struct RaftCluster {
    pub nodes: Vec<RaftNode>,
    crashed: Vec<bool>,
    rng: Rng,
}

impl RaftCluster {
    pub fn new(n: usize, seed: u64) -> Self {
        assert!(n >= 1);
        let mut rng = Rng::new(seed);
        let nodes = (0..n).map(|id| {
            let timeout = 8 + (rng.next() % 8);
            RaftNode {
                id, term: 0, voted_for: None, log: Vec::new(), commit_index: -1,
                state: Role::Follower, election_elapsed: 0, election_timeout: timeout,
                next_index: vec![0; n], match_index: vec![0; n],
            }
        }).collect();
        Self { nodes, crashed: vec![false; n], rng }
    }

    fn timeout(&mut self) -> u64 { 8 + (self.rng.next() % 8) }

    pub fn crash(&mut self, id: usize) { self.crashed[id] = true; self.nodes[id].state = Role::Follower; }
    pub fn recover(&mut self, id: usize) { self.crashed[id] = false; }

    pub fn leader(&self) -> Option<usize> {
        let mut found = None;
        for (i, node) in self.nodes.iter().enumerate() {
            if !self.crashed[i] && node.state == Role::Leader {
                if found.is_some() { return None; }
                found = Some(i);
            }
        }
        found
    }

    pub fn tick_n(&mut self, steps: usize) {
        for _ in 0..steps {
            self.tick();
        }
    }

    pub fn tick(&mut self) {
        let n = self.nodes.len();
        for i in 0..n {
            if self.crashed[i] { continue; }
            if self.nodes[i].state == Role::Leader {
                self.nodes[i].election_elapsed = 0;
                self.replicate(i);
            } else {
                self.nodes[i].election_elapsed += 1;
                if self.nodes[i].election_elapsed >= self.nodes[i].election_timeout {
                    self.start_election(i);
                }
            }
        }
    }

    fn log_up_to_date(candidate: &[LogEntry], peer: &[LogEntry]) -> bool {
        let cl = candidate.last().copied();
        let pl = peer.last().copied();
        match (cl, pl) {
            (None, _) => true,
            (Some(_), None) => false,
            (Some(a), Some(b)) => a.term > b.term || (a.term == b.term && candidate.len() >= peer.len()),
        }
    }

    fn start_election(&mut self, i: usize) {
        let new_term = self.nodes[i].term + 1;
        self.nodes[i].term = new_term;
        self.nodes[i].state = Role::Candidate;
        self.nodes[i].voted_for = Some(i);
        self.nodes[i].election_elapsed = 0;
        self.nodes[i].election_timeout = self.timeout();
        let mut granted = 1usize;
        let n = self.nodes.len();
        let candidate_log = self.nodes[i].log.clone();
        for j in 0..n {
            if j == i || self.crashed[j] { continue; }
            if self.nodes[j].term > new_term {
                self.nodes[i].state = Role::Follower;
                self.nodes[i].term = self.nodes[j].term;
                return;
            }
            let up_to_date = Self::log_up_to_date(&candidate_log, &self.nodes[j].log);
            if self.nodes[j].term < new_term {
                self.nodes[j].term = new_term;
                self.nodes[j].voted_for = None;
                self.nodes[j].state = Role::Follower;
            }
            if (self.nodes[j].voted_for.is_none() || self.nodes[j].voted_for == Some(i)) && up_to_date {
                self.nodes[j].voted_for = Some(i);
                self.nodes[j].election_elapsed = 0;
                granted += 1;
            }
        }
        if granted > n / 2 && self.nodes[i].state == Role::Candidate && self.nodes[i].term == new_term {
            self.become_leader(i);
        }
    }

    fn become_leader(&mut self, i: usize) {
        self.nodes[i].state = Role::Leader;
        let n = self.nodes.len();
        let len = self.nodes[i].log.len();
        self.nodes[i].next_index = vec![len; n];
        self.nodes[i].match_index = vec![0; n];
        self.nodes[i].match_index[i] = len;
        self.replicate(i);
    }

    pub fn propose(&mut self, leader: usize, value: i64) -> bool {
        if leader >= self.nodes.len() || self.crashed[leader] || self.nodes[leader].state != Role::Leader {
            return false;
        }
        let term = self.nodes[leader].term;
        self.nodes[leader].log.push(LogEntry { term, value });
        let new_index = (self.nodes[leader].log.len() - 1) as i64;
        self.replicate(leader);
        self.nodes[leader].commit_index >= new_index
    }

    fn replicate(&mut self, leader: usize) {
        let n = self.nodes.len();
        let leader_term = self.nodes[leader].term;
        let leader_log = self.nodes[leader].log.clone();
        let leader_commit = self.nodes[leader].commit_index;
        for j in 0..n {
            if j == leader || self.crashed[j] { continue; }
            if self.nodes[j].term > leader_term {
                self.nodes[leader].state = Role::Follower;
                self.nodes[leader].term = self.nodes[j].term;
                return;
            }
            let mut next = self.nodes[leader].next_index[j];
            loop {
                let prev = next.saturating_sub(1);
                let prev_ok = if next == 0 {
                    true
                } else {
                    self.nodes[j].log.len() >= next
                        && self.nodes[j].log[prev].term == leader_log[prev].term
                };
                if prev_ok { break; }
                if next == 0 { break; }
                next -= 1;
            }
            self.nodes[leader].next_index[j] = next;
            if self.nodes[j].term < leader_term {
                self.nodes[j].term = leader_term;
                self.nodes[j].voted_for = None;
                self.nodes[j].state = Role::Follower;
            }
            if self.nodes[j].log.len() > next {
                let conflict = self.nodes[j].log[next].term != leader_log[next].term;
                if conflict {
                    self.nodes[j].log.truncate(next);
                    for entry in &leader_log[next..] { self.nodes[j].log.push(*entry); }
                } else {
                    for entry in &leader_log[self.nodes[j].log.len()..] { self.nodes[j].log.push(*entry); }
                }
            } else {
                for entry in &leader_log[next..] { self.nodes[j].log.push(*entry); }
            }
            let last_sent = leader_log.len() as i64 - 1;
            self.nodes[j].commit_index = self.nodes[j].commit_index.max(leader_commit.min(last_sent));
            self.nodes[leader].match_index[j] = leader_log.len();
            self.nodes[leader].next_index[j] = leader_log.len();
            self.nodes[j].election_elapsed = 0;
        }
        if self.crashed[leader] || self.nodes[leader].state != Role::Leader { return; }
        let mut new_commit = self.nodes[leader].commit_index;
        for idx in (0..leader_log.len()).rev() {
            let mut replicated = 1;
            for j in 0..n {
                if j == leader || self.crashed[j] { continue; }
                if self.nodes[leader].match_index[j] > idx && self.nodes[j].term >= leader_log[idx].term {
                    replicated += 1;
                }
            }
            if replicated > n / 2 {
                if idx as i64 > new_commit { new_commit = idx as i64; }
                break;
            }
        }
        if new_commit > self.nodes[leader].commit_index {
            self.nodes[leader].commit_index = new_commit;
            for j in 0..n {
                if j == leader || self.crashed[j] { continue; }
                if self.nodes[j].commit_index < new_commit
                    && self.nodes[j].log.len() as i64 > new_commit
                    && self.nodes[j].log[new_commit as usize] == leader_log[new_commit as usize]
                {
                    self.nodes[j].commit_index = new_commit;
                }
            }
        }
    }
}
