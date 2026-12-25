//! ALG-23: Paxos & Multi-Paxos Distributed Consensus.
//!
//! Pure Sans-I/O single-decree Paxos state machine implementing the two-phase
//! Prepare/Promise and Accept/Accepted protocol over majority quorums.

/// Unique, totally ordered proposal number `(round, proposer_id)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ballot {
    pub round: u64,
    pub node_id: u64,
}

impl Ballot {
    pub fn new(round: u64, node_id: u64) -> Self {
        Self { round, node_id }
    }
}

/// Messages exchanged in single-decree Paxos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaxosMsg<V> {
    Prepare {
        from: u64,
        ballot: Ballot,
    },
    Promise {
        from: u64,
        ballot: Ballot,
        accepted: Option<(Ballot, V)>,
    },
    Accept {
        from: u64,
        ballot: Ballot,
        value: V,
    },
    Accepted {
        from: u64,
        ballot: Ballot,
        value: V,
    },
}

/// Paxos acceptor state machine.
#[derive(Debug, Clone)]
pub struct Acceptor<V> {
    pub id: u64,
    pub promised: Option<Ballot>,
    pub accepted: Option<(Ballot, V)>,
}

impl<V: Clone + Eq> Acceptor<V> {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            promised: None,
            accepted: None,
        }
    }

    /// Process an incoming `Prepare` or `Accept` message and optionally emit
    /// a `Promise` or `Accepted` response.
    pub fn handle(&mut self, msg: PaxosMsg<V>) -> Option<PaxosMsg<V>> {
        let _ = msg;
        todo!()
    }
}

/// Paxos proposer driving Prepare/Promise (Phase 1) and Accept/Accepted (Phase 2).
#[derive(Debug, Clone)]
pub struct Proposer<V> {
    pub id: u64,
    pub quorum: usize,
    pub current_ballot: Option<Ballot>,
    pub proposed_value: Option<V>,
    pub decided: Option<V>,
    promises: Vec<(u64, Option<(Ballot, V)>)>,
    accepteds: Vec<u64>,
    phase2_sent: bool,
}

impl<V: Clone + Eq> Proposer<V> {
    pub fn new(id: u64, cluster_size: usize) -> Self {
        Self {
            id,
            quorum: cluster_size / 2 + 1,
            current_ballot: None,
            proposed_value: None,
            decided: None,
            promises: Vec::new(),
            accepteds: Vec::new(),
            phase2_sent: false,
        }
    }

    /// Start Phase 1 with a strictly higher ballot than previously seen.
    pub fn start_prepare(&mut self, round: u64, value: V) -> PaxosMsg<V> {
        let _ = (round, value);
        todo!()
    }

    /// Process a `Promise` or `Accepted` message. When a majority of promises
    /// arrives, emits `Accept` adopting the value from the highest-ballot
    /// prior acceptance (if any).
    pub fn handle(&mut self, msg: PaxosMsg<V>) -> Option<PaxosMsg<V>> {
        let _ = msg;
        todo!()
    }

    pub fn decided(&self) -> Option<&V> {
        self.decided.as_ref()
    }
}
