//! Project 27: B-Tree Relational Database Engine (Mini-SQLite)
//!
//! Implement a slotted fixed-size page for variable-length records and a
//! B+Tree leaf node supporting sorted insertion and median splits.

/// Fixed-size slotted page layout:
/// - Bytes 0..2: slot count (`u16` LE)
/// - Bytes 2..4: free-space end offset (`u16` LE, starts at page size)
/// - Slot directory grows forward from byte 4: `(offset: u16, len: u16)` per slot (`len == 0` means deleted)
/// - Record payloads grow backward from the end of the page.
#[derive(Debug, Clone)]
pub struct SlottedPage {
    buf: Vec<u8>,
}

impl SlottedPage {
    pub fn new(page_size: usize) -> Self {
        todo!()
    }

    pub fn slot_count(&self) -> u16 {
        todo!()
    }

    pub fn free_space(&self) -> usize {
        todo!()
    }

    pub fn insert(&mut self, record: &[u8]) -> Option<u16> {
        todo!()
    }

    pub fn get(&self, slot: u16) -> Option<&[u8]> {
        todo!()
    }

    pub fn delete(&mut self, slot: u16) -> bool {
        todo!()
    }

    pub fn as_bytes(&self) -> &[u8] {
        todo!()
    }
}

/// Sorted B+Tree leaf node. When `keys.len() > order`, `insert` splits the leaf
/// and returns `Some((separator_key, right_sibling))`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BPlusLeaf {
    pub order: usize,
    pub keys: Vec<i64>,
    pub values: Vec<String>,
}

impl BPlusLeaf {
    pub fn new(order: usize) -> Self {
        todo!()
    }

    pub fn get(&self, key: i64) -> Option<&str> {
        todo!()
    }

    pub fn insert(&mut self, key: i64, value: String) -> Option<(i64, BPlusLeaf)> {
        todo!()
    }
}
