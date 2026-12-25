//! Project 63: Raft Replicated State Machine
//!
//! Pure Sans-I/O Raft consensus core implementing `step(event) -> Vec<Action>`
//! for leader election, log replication, and quorum commit tracking.

use std::collections::{HashMap, HashSet};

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
    votes: HashSet<u64>,
    next_index: HashMap<u64, usize>,
    match_index: HashMap<u64, usize>,
}

impl RaftNode {
    pub fn new(id: u64, peers: Vec<u64>) -> Self {
        Self {
            id,
            peers,
            role: Role::Follower,
            current_term: 0,
            voted_for: None,
            log: Vec::new(),
            commit_index: 0,
            votes: HashSet::new(),
            next_index: HashMap::new(),
            match_index: HashMap::new(),
        }
    }

    pub fn last_log_index(&self) -> usize {
        self.log.len()
    }

    pub fn last_log_term(&self) -> u64 {
        self.log.last().map(|e| e.term).unwrap_or(0)
    }

    fn quorum(&self) -> usize {
        (self.peers.len() + 1) / 2 + 1
    }

    fn term_at(&self, index: usize) -> u64 {
        if index == 0 {
            0
        } else {
            self.log.get(index - 1).map(|e| e.term).unwrap_or(0)
        }
    }

    fn become_follower(&mut self, term: u64) {
        self.current_term = term;
        self.role = Role::Follower;
        self.voted_for = None;
        self.votes.clear();
    }

    fn become_leader(&mut self) -> Vec<Action> {
        self.role = Role::Leader;
        let next = self.last_log_index() + 1;
        self.next_index.clear();
        self.match_index.clear();
        for &p in &self.peers {
            self.next_index.insert(p, next);
            self.match_index.insert(p, 0);
        }
        self.broadcast_append()
    }

    fn broadcast_append(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        for &p in &self.peers {
            let next = *self.next_index.get(&p).unwrap_or(&1);
            let prev_idx = next.saturating_sub(1);
            let prev_term = self.term_at(prev_idx);
            let entries = self.log.get(prev_idx..).unwrap_or(&[]).to_vec();
            actions.push(Action::Send {
                to: p,
                event: Event::AppendEntries {
                    term: self.current_term,
                    leader_id: self.id,
                    prev_log_index: prev_idx,
                    prev_log_term: prev_term,
                    entries,
                    leader_commit: self.commit_index,
                },
            });
        }
        actions
    }

    fn is_up_to_date(&self, last_index: usize, last_term: u64) -> bool {
        let my_term = self.last_log_term();
        last_term > my_term || (last_term == my_term && last_index >= self.last_log_index())
    }

    fn emit_commits(&mut self, new_commit: usize, actions: &mut Vec<Action>) {
        let target = new_commit.min(self.log.len());
        while self.commit_index < target {
            self.commit_index += 1;
            let cmd = self.log[self.commit_index - 1].command.clone();
            actions.push(Action::Committed {
                index: self.commit_index,
                command: cmd,
            });
        }
    }

    /// Processes a single event and returns outgoing messages / committed commands.
    pub fn step(&mut self, event: Event) -> Vec<Action> {
        let mut actions = Vec::new();
        match event {
            Event::ElectionTimeout => {
                self.current_term += 1;
                self.role = Role::Candidate;
                self.voted_for = Some(self.id);
                self.votes.clear();
                self.votes.insert(self.id);
                if self.votes.len() >= self.quorum() {
                    return self.become_leader();
                }
                let last_idx = self.last_log_index();
                let last_term = self.last_log_term();
                for &p in &self.peers {
                    actions.push(Action::Send {
                        to: p,
                        event: Event::RequestVote {
                            term: self.current_term,
                            candidate_id: self.id,
                            last_log_index: last_idx,
                            last_log_term: last_term,
                        },
                    });
                }
            }
            Event::HeartbeatTick => {
                if self.role == Role::Leader {
                    actions.extend(self.broadcast_append());
                }
            }
            Event::ClientCommand(command) => {
                if self.role == Role::Leader {
                    self.log.push(LogEntry {
                        term: self.current_term,
                        command,
                    });
                    if self.quorum() == 1 {
                        self.emit_commits(self.last_log_index(), &mut actions);
                    } else {
                        actions.extend(self.broadcast_append());
                    }
                }
            }
            Event::RequestVote {
                term,
                candidate_id,
                last_log_index,
                last_log_term,
            } => {
                if term > self.current_term {
                    self.become_follower(term);
                }
                let can_vote = self.voted_for.is_none() || self.voted_for == Some(candidate_id);
                let grant = term >= self.current_term
                    && can_vote
                    && self.is_up_to_date(last_log_index, last_log_term);
                if grant {
                    self.voted_for = Some(candidate_id);
                }
                actions.push(Action::Send {
                    to: candidate_id,
                    event: Event::RequestVoteResp {
                        term: self.current_term,
                        from: self.id,
                        vote_granted: grant,
                    },
                });
            }
            Event::RequestVoteResp {
                term,
                from,
                vote_granted,
            } => {
                if term > self.current_term {
                    self.become_follower(term);
                } else if self.role == Role::Candidate && term == self.current_term && vote_granted {
                    self.votes.insert(from);
                    if self.votes.len() >= self.quorum() {
                        actions.extend(self.become_leader());
                    }
                }
            }
            Event::AppendEntries {
                term,
                leader_id,
                prev_log_index,
                prev_log_term,
                entries,
                leader_commit,
            } => {
                if term < self.current_term {
                    actions.push(Action::Send {
                        to: leader_id,
                        event: Event::AppendEntriesResp {
                            term: self.current_term,
                            from: self.id,
                            success: false,
                            match_index: 0,
                        },
                    });
                    return actions;
                }
                if term > self.current_term || self.role != Role::Follower {
                    self.current_term = term;
                    self.role = Role::Follower;
                    self.votes.clear();
                }
                let log_ok = prev_log_index == 0
                    || (prev_log_index <= self.log.len()
                        && self.term_at(prev_log_index) == prev_log_term);
                if !log_ok {
                    actions.push(Action::Send {
                        to: leader_id,
                        event: Event::AppendEntriesResp {
                            term: self.current_term,
                            from: self.id,
                            success: false,
                            match_index: 0,
                        },
                    });
                    return actions;
                }
                let mut idx = prev_log_index;
                for entry in entries {
                    idx += 1;
                    if let Some(existing) = self.log.get(idx - 1) {
                        if existing.term != entry.term {
                            self.log.truncate(idx - 1);
                            self.log.push(entry);
                        }
                    } else {
                        self.log.push(entry);
                    }
                }
                if leader_commit > self.commit_index {
                    self.emit_commits(leader_commit, &mut actions);
                }
                actions.push(Action::Send {
                    to: leader_id,
                    event: Event::AppendEntriesResp {
                        term: self.current_term,
                        from: self.id,
                        success: true,
                        match_index: self.last_log_index(),
                    },
                });
            }
            Event::AppendEntriesResp {
                term,
                from,
                success,
                match_index,
            } => {
                if term > self.current_term {
                    self.become_follower(term);
                } else if self.role == Role::Leader && term == self.current_term {
                    if success {
                        let mi = self.match_index.entry(from).or_insert(0);
                        if match_index > *mi {
                            *mi = match_index;
                        }
                        self.next_index.insert(from, match_index + 1);

                        let mut new_commit = self.commit_index;
                        for idx in (self.commit_index + 1)..=self.last_log_index() {
                            if self.term_at(idx) == self.current_term {
                                let count = 1 + self
                                    .match_index
                                    .values()
                                    .filter(|&&m| m >= idx)
                                    .count();
                                if count >= self.quorum() {
                                    new_commit = idx;
                                }
                            }
                        }
                        self.emit_commits(new_commit, &mut actions);
                    } else {
                        let ni = self.next_index.entry(from).or_insert(1);
                        *ni = (*ni).saturating_sub(1).max(1);
                    }
                }
            }
        }
        actions
    }
}
