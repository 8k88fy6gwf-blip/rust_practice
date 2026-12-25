//! Project 78: High-Frequency Multicast Feed Handler
//!
//! Sequence-gap detector for UDP multicast market-data streams supporting
//! in-order tracking, duplicate detection, out-of-order recovery, and coalesced gap ranges.

use std::collections::BTreeSet;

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
    next_expected: Option<u64>,
    missing: BTreeSet<u64>,
}

impl SeqTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Initializes the tracker expecting `first_seq` as the first packet.
    pub fn with_initial(first_seq: u64) -> Self {
        Self {
            next_expected: Some(first_seq),
            missing: BTreeSet::new(),
        }
    }

    /// Processes an incoming packet sequence number and returns its classification.
    pub fn observe(&mut self, seq: u64) -> SeqStatus {
        let Some(expected) = self.next_expected else {
            self.next_expected = Some(seq + 1);
            return SeqStatus::InOrder;
        };

        if seq == expected {
            self.next_expected = Some(expected + 1);
            SeqStatus::InOrder
        } else if seq > expected {
            for s in expected..seq {
                self.missing.insert(s);
            }
            self.next_expected = Some(seq + 1);
            SeqStatus::Gap { expected, got: seq }
        } else if self.missing.remove(&seq) {
            SeqStatus::OutOfOrderRecovered { got: seq }
        } else {
            SeqStatus::Duplicate { got: seq }
        }
    }

    /// Returns all currently missing sequence numbers coalesced into inclusive ranges.
    pub fn missing_ranges(&self) -> Vec<GapRange> {
        let mut ranges: Vec<GapRange> = Vec::new();
        for &seq in &self.missing {
            if let Some(last) = ranges.last_mut() {
                if seq == last.end + 1 {
                    last.end = seq;
                    continue;
                }
            }
            ranges.push(GapRange { start: seq, end: seq });
        }
        ranges
    }

    pub fn missing_count(&self) -> usize {
        self.missing.len()
    }

    pub fn is_complete(&self) -> bool {
        self.missing.is_empty()
    }
}
