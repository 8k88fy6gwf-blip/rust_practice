//! Project 92: Byzantine Fault-Tolerant (BFT) Consensus Engine
//!
//! Pure-`std` HotStuff-style quorum certificate (QC) validator, quorum threshold
//! calculation (`2f + 1` of `3f + 1`), and equivocation detector.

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
    // Registered validator IDs.
}

impl ValidatorSet {
    pub fn new(validators: Vec<u32>) -> Self {
        let _ = validators;
        todo!("store unique validator IDs")
    }

    /// Maximum tolerated Byzantine faults `f = (n - 1) / 3`.
    pub fn max_faults(&self) -> usize {
        todo!("compute (n - 1) / 3")
    }

    /// Required quorum size `2f + 1` (minimum 1 for non-empty set).
    pub fn quorum_size(&self) -> usize {
        todo!("compute 2 * f + 1")
    }

    /// Validates a HotStuff quorum certificate for membership, uniqueness,
    /// matching `(view, block_hash)`, and quorum threshold.
    pub fn validate_qc(&self, qc: &QuorumCert) -> Result<(), QcError> {
        let _ = qc;
        todo!("check every vote and compare count against quorum_size()")
    }

    /// Detects a validator that signed two different block hashes in the same view.
    /// Returns `Some(voter_id)` for the first equivocator found.
    pub fn find_equivocator(votes: &[Vote]) -> Option<u32> {
        let _ = votes;
        todo!("track (view, voter) -> block_hash and detect conflicts")
    }
}
