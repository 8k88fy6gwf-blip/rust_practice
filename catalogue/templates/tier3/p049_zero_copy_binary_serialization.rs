//! Project 49: Zero-Copy Binary Serialization Framework (Mini-rkyv)
//!
//! Serialize an aligned record header with a relative byte offset, and validate
//! alignment, bounds, and UTF-8 to borrow directly from the byte buffer with
//! zero allocations.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchivedRecord<'a> {
    pub id: u64,
    pub label: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveError {
    Misaligned,
    Truncated,
    InvalidOffset,
    InvalidUtf8,
}

/// Serializes `(id, label)` into an 8-byte-aligned buffer using a relative offset.
pub fn serialize_record(id: u64, label: &str) -> Vec<u8> {
    let _ = (id, label);
    todo!("write [id: u64][rel_offset: i32][len: u32][label bytes + padding]")
}

/// Validates `buf` and returns a zero-copy `ArchivedRecord` borrowing from `buf`.
pub fn read_record_zero_copy(buf: &[u8]) -> Result<ArchivedRecord<'_>, ArchiveError> {
    let _ = buf;
    todo!("validate alignment, relative offset bounds, and UTF-8")
}
