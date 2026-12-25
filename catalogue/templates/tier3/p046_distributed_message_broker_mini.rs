//! Project 46: Distributed Message Broker (Mini-Kafka)
//!
//! Segmented append-only commit log with checksummed record framing and a
//! sparse offset index for O(log N) seeks followed by short sequential scans.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SparseIndexEntry {
    pub offset: u64,
    pub byte_pos: usize,
}

#[derive(Debug, Clone)]
pub struct CommitLog {
    max_segment_bytes: usize,
    index_stride: u64,
    next_offset: u64,
    segments: Vec<LogSegment>,
}

#[derive(Debug, Clone)]
struct LogSegment {
    base_offset: u64,
    data: Vec<u8>,
    index: Vec<SparseIndexEntry>,
}

impl CommitLog {
    pub fn new(max_segment_bytes: usize, index_stride: u64) -> Self {
        let _ = (max_segment_bytes, index_stride);
        todo!("initialize CommitLog with an initial empty segment")
    }

    /// Appends `payload` to the active segment, rolling to a new segment when full.
    pub fn append(&mut self, payload: &[u8]) -> u64 {
        let _ = payload;
        todo!("frame record with offset/len/checksum, index sparsely, and append")
    }

    /// Reads the payload stored at `offset`, returning `None` if absent or corrupt.
    pub fn read(&self, offset: u64) -> Option<Vec<u8>> {
        let _ = offset;
        todo!("locate segment, seek via sparse index, scan and verify checksum")
    }

    pub fn next_offset(&self) -> u64 {
        todo!("return next offset to be assigned")
    }

    pub fn segment_count(&self) -> usize {
        todo!("return number of segments")
    }

    /// Exposes the sparse index for the given segment index (for inspection/tests).
    pub fn segment_index(&self, seg_idx: usize) -> Option<&[SparseIndexEntry]> {
        let _ = seg_idx;
        todo!("return sparse index slice")
    }
}
