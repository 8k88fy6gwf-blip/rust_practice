//! Project 92: Byzantine Fault-Tolerant (BFT) Consensus Engine
//!
//! Pure-`std` HotStuff-style quorum certificate (QC) validator, quorum threshold
//! calculation (`2f + 1` of `3f + 1`), and equivocation detector.

use std::collections::{HashMap, HashSet};

/// A validator vote for a block hash in a given view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vote {
    pub view: u64,
    pub block_hash: u64,
    pub voter: u32,
}

/// A quorum certificate bundling votes for one `(view, block_hash)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuorumCert {
    pub view: u64,
    pub block_hash: u64,
    pub votes: Vec<Vote>,
}

/// Reasons a quorum certificate can fail validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QcError {
    UnknownVoter(u32),
    DuplicateVoter(u32),
    ViewOrHashMismatch,
    InsufficientQuorum { needed: usize, got: usize },
}

/// Fixed validator set supporting up to `f` Byzantine faults.
#[derive(Debug, Clone)]
pub struct ValidatorSet {
    members: HashSet<u32>,
}

impl ValidatorSet {
    pub fn new(validators: Vec<u32>) -> Self {
        Self {
            members: validators.into_iter().collect(),
        }
    }

    /// Maximum tolerated Byzantine faults `f = (n - 1) / 3`.
    pub fn max_faults(&self) -> usize {
        if self.members.is_empty() {
            0
        } else {
            (self.members.len() - 1) / 3
        }
    }

    /// Required quorum size `2f + 1` (minimum 1 for non-empty set).
    pub fn quorum_size(&self) -> usize {
        if self.members.is_empty() {
            0
        } else {
            2 * self.max_faults() + 1
        }
    }

    /// Validates a HotStuff quorum certificate for membership, uniqueness,
    /// matching `(view, block_hash)`, and quorum threshold.
    pub fn validate_qc(&self, qc: &QuorumCert) -> Result<(), QcError> {
        let mut seen = HashSet::new();
        for vote in &qc.votes {
            if vote.view != qc.view || vote.block_hash != qc.block_hash {
                return Err(QcError::ViewOrHashMismatch);
            }
            if !self.members.contains(&vote.voter) {
                return Err(QcError::UnknownVoter(vote.voter));
            }
            if !seen.insert(vote.voter) {
                return Err(QcError::DuplicateVoter(vote.voter));
            }
        }
        let needed = self.quorum_size();
        if seen.len() < needed {
            return Err(QcError::InsufficientQuorum {
                needed,
                got: seen.len(),
            });
        }
        Ok(())
    }

    /// Detects a validator that signed two different block hashes in the same view.
    /// Returns `Some(voter_id)` for the first equivocator found.
    pub fn find_equivocator(votes: &[Vote]) -> Option<u32> {
        let mut seen: HashMap<(u64, u32), u64> = HashMap::new();
        for v in votes {
            if let Some(&prev_hash) = seen.get(&(v.view, v.voter)) {
                if prev_hash != v.block_hash {
                    return Some(v.voter);
                }
            } else {
                seen.insert((v.view, v.voter), v.block_hash);
            }
        }
        None
    }
}
