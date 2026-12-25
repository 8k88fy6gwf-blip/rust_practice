//! Project 49: Zero-Copy Binary Serialization Framework (Mini-rkyv)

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

// Header layout (16 bytes, 8-byte aligned):
// [0..8]   id: u64 LE
// [8..12]  rel_offset: i32 LE (measured from byte 8 to start of string payload)
// [12..16] len: u32 LE
const HEADER_LEN: usize = 16;
const REL_FIELD_POS: usize = 8;

/// Serializes `(id, label)` into an 8-byte-aligned buffer using a relative offset.
pub fn serialize_record(id: u64, label: &str) -> Vec<u8> {
    let payload = label.as_bytes();
    let rel_offset = (HEADER_LEN - REL_FIELD_POS) as i32;
    let total_unpadded = HEADER_LEN + payload.len();
    let padded_len = (total_unpadded + 7) & !7;

    let mut buf = Vec::with_capacity(padded_len);
    buf.extend_from_slice(&id.to_le_bytes());
    buf.extend_from_slice(&rel_offset.to_le_bytes());
    buf.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    buf.extend_from_slice(payload);
    buf.resize(padded_len, 0);
    buf
}

/// Validates `buf` and returns a zero-copy `ArchivedRecord` borrowing from `buf`.
pub fn read_record_zero_copy(buf: &[u8]) -> Result<ArchivedRecord<'_>, ArchiveError> {
    if buf.len() % 8 != 0 {
        return Err(ArchiveError::Misaligned);
    }
    if buf.len() < HEADER_LEN {
        return Err(ArchiveError::Truncated);
    }
    let id = u64::from_le_bytes(buf[0..8].try_into().unwrap());
    let rel_offset = i32::from_le_bytes(buf[8..12].try_into().unwrap()) as isize;
    let len = u32::from_le_bytes(buf[12..16].try_into().unwrap()) as usize;

    let start_isize = (REL_FIELD_POS as isize)
        .checked_add(rel_offset)
        .ok_or(ArchiveError::InvalidOffset)?;
    if start_isize < HEADER_LEN as isize {
        return Err(ArchiveError::InvalidOffset);
    }
    let start = start_isize as usize;
    let end = start.checked_add(len).ok_or(ArchiveError::InvalidOffset)?;
    if end > buf.len() {
        return Err(ArchiveError::InvalidOffset);
    }
    let label = std::str::from_utf8(&buf[start..end]).map_err(|_| ArchiveError::InvalidUtf8)?;
    Ok(ArchivedRecord { id, label })
}
