//! Project 78: High-Frequency Multicast Feed Handler
//!
//! Sequence-gap detector for UDP multicast market-data streams supporting
//! in-order tracking, duplicate detection, out-of-order recovery, and coalesced gap ranges.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqStatus {
    InOrder,
    Gap { expected: u64, got: u64 },
    Duplicate { got: u64 },
    OutOfOrderRecovered { got: u64 },
}

/// Inclusive range `[start, end]` of missing multicast sequence numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GapRange {
    pub start: u64,
    pub end: u64,
}

/// Tracks expected sequence numbers and pending gaps for a multicast feed.
#[derive(Default)]
pub struct SeqTracker {
    // Internal expected sequence, missing set, and counters.
}

impl SeqTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Initializes the tracker expecting `first_seq` as the first packet.
    pub fn with_initial(first_seq: u64) -> Self {
        let _ = first_seq;
        todo!("initialize tracker with expected sequence")
    }

    /// Processes an incoming packet sequence number and returns its classification.
    pub fn observe(&mut self, seq: u64) -> SeqStatus {
        let _ = seq;
        todo!("update expected sequence and missing set")
    }

    /// Returns all currently missing sequence numbers coalesced into inclusive ranges.
    pub fn missing_ranges(&self) -> Vec<GapRange> {
        todo!("coalesce sorted missing sequence numbers into contiguous GapRanges")
    }

    pub fn missing_count(&self) -> usize {
        todo!("return number of unrecovered missing sequence numbers")
    }

    pub fn is_complete(&self) -> bool {
        self.missing_count() == 0
    }
}
