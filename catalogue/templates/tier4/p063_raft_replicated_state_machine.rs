//! Project 63: Raft Replicated State Machine
//!
//! Pure Sans-I/O Raft consensus core implementing `step(event) -> Vec<Action>`
//! for leader election, log replication, and quorum commit tracking.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Follower,
    Candidate,
    Leader,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub term: u64,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    ElectionTimeout,
    HeartbeatTick,
    ClientCommand(String),
    RequestVote {
        term: u64,
        candidate_id: u64,
        last_log_index: usize,
        last_log_term: u64,
    },
    RequestVoteResp {
        term: u64,
        from: u64,
        vote_granted: bool,
    },
    AppendEntries {
        term: u64,
        leader_id: u64,
        prev_log_index: usize,
        prev_log_term: u64,
        entries: Vec<LogEntry>,
        leader_commit: usize,
    },
    AppendEntriesResp {
        term: u64,
        from: u64,
        success: bool,
        match_index: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Send { to: u64, event: Event },
    Committed { index: usize, command: String },
}

/// Pure, I/O-free Raft state machine for one cluster member.
/// Log indices are 1-based externally (`0` means empty/sentinel).
pub struct RaftNode {
    pub id: u64,
    pub peers: Vec<u64>,
    pub role: Role,
    pub current_term: u64,
    pub voted_for: Option<u64>,
    pub log: Vec<LogEntry>,
    pub commit_index: usize,
    // Internal leader/election tracking state.
}

impl RaftNode {
    pub fn new(id: u64, peers: Vec<u64>) -> Self {
        let _ = (id, peers);
        todo!("initialize node as Follower at term 0")
    }

    pub fn last_log_index(&self) -> usize {
        self.log.len()
    }

    pub fn last_log_term(&self) -> u64 {
        self.log.last().map(|e| e.term).unwrap_or(0)
    }

    /// Processes a single event and returns outgoing messages / committed commands.
    pub fn step(&mut self, event: Event) -> Vec<Action> {
        let _ = event;
        todo!("implement Raft election, log replication, and commit advancement")
    }
}
