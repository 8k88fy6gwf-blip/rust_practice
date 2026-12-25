//! Project 46: Distributed Message Broker (Mini-Kafka)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SparseIndexEntry {
    pub offset: u64,
    pub byte_pos: usize,
}

#[derive(Debug, Clone)]
struct LogSegment {
    base_offset: u64,
    data: Vec<u8>,
    index: Vec<SparseIndexEntry>,
}

#[derive(Debug, Clone)]
pub struct CommitLog {
    max_segment_bytes: usize,
    index_stride: u64,
    next_offset: u64,
    segments: Vec<LogSegment>,
}

fn fnv1a_32(bytes: &[u8]) -> u32 {
    let mut hash = 0x811c_9dc5_u32;
    for &b in bytes {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

// Record layout: [offset: u64 LE][len: u32 LE][checksum: u32 LE][payload: len bytes]
const HEADER_LEN: usize = 16;

impl CommitLog {
    pub fn new(max_segment_bytes: usize, index_stride: u64) -> Self {
        Self {
            max_segment_bytes: max_segment_bytes.max(HEADER_LEN),
            index_stride: index_stride.max(1),
            next_offset: 0,
            segments: vec![LogSegment {
                base_offset: 0,
                data: Vec::new(),
                index: Vec::new(),
            }],
        }
    }

    pub fn append(&mut self, payload: &[u8]) -> u64 {
        let record_len = HEADER_LEN + payload.len();
        let active_full = self
            .segments
            .last()
            .map(|s| !s.data.is_empty() && s.data.len() + record_len > self.max_segment_bytes)
            .unwrap_or(false);
        if active_full {
            self.segments.push(LogSegment {
                base_offset: self.next_offset,
                data: Vec::new(),
                index: Vec::new(),
            });
        }

        let offset = self.next_offset;
        self.next_offset += 1;

        let seg = self.segments.last_mut().unwrap();
        let rel = offset - seg.base_offset;
        if rel % self.index_stride == 0 {
            seg.index.push(SparseIndexEntry {
                offset,
                byte_pos: seg.data.len(),
            });
        }

        let checksum = fnv1a_32(payload);
        seg.data.extend_from_slice(&offset.to_le_bytes());
        seg.data.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        seg.data.extend_from_slice(&checksum.to_le_bytes());
        seg.data.extend_from_slice(payload);
        offset
    }

    pub fn read(&self, offset: u64) -> Option<Vec<u8>> {
        if offset >= self.next_offset {
            return None;
        }
        let seg_idx = match self
            .segments
            .binary_search_by_key(&offset, |s| s.base_offset)
        {
            Ok(i) => i,
            Err(i) => i.checked_sub(1)?,
        };
        let seg = &self.segments[seg_idx];
        let mut pos = match seg.index.binary_search_by_key(&offset, |e| e.offset) {
            Ok(i) => seg.index[i].byte_pos,
            Err(i) => i.checked_sub(1).map(|j| seg.index[j].byte_pos).unwrap_or(0),
        };

        while pos + HEADER_LEN <= seg.data.len() {
            let rec_off = u64::from_le_bytes(seg.data[pos..pos + 8].try_into().ok()?);
            let len = u32::from_le_bytes(seg.data[pos + 8..pos + 12].try_into().ok()?) as usize;
            let csum = u32::from_le_bytes(seg.data[pos + 12..pos + 16].try_into().ok()?);
            let start = pos + HEADER_LEN;
            let end = start.checked_add(len)?;
            if end > seg.data.len() {
                return None;
            }
            if rec_off == offset {
                let payload = &seg.data[start..end];
                if fnv1a_32(payload) != csum {
                    return None;
                }
                return Some(payload.to_vec());
            }
            if rec_off > offset {
                return None;
            }
            pos = end;
        }
        None
    }

    pub fn next_offset(&self) -> u64 {
        self.next_offset
    }

    pub fn segment_count(&self) -> usize {
        self.segments.len()
    }

    pub fn segment_index(&self, seg_idx: usize) -> Option<&[SparseIndexEntry]> {
        self.segments.get(seg_idx).map(|s| s.index.as_slice())
    }
}
