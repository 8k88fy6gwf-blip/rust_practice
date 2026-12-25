//! Project 21: LSM-Tree Storage Engine (Mini-RocksDB)

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Record {
    Put(Vec<u8>, Vec<u8>),
    Delete(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalError {
    Truncated,
    InvalidTag(u8),
    ChecksumMismatch { expected: u32, actual: u32 },
}

pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub fn encode_record(record: &Record) -> Vec<u8> {
    let (tag, key, val): (u8, &[u8], &[u8]) = match record {
        Record::Put(k, v) => (1, k, v),
        Record::Delete(k) => (2, k, &[]),
    };
    let mut out = Vec::with_capacity(1 + 4 + 4 + key.len() + val.len() + 4);
    out.push(tag);
    out.extend_from_slice(&(key.len() as u32).to_le_bytes());
    out.extend_from_slice(&(val.len() as u32).to_le_bytes());
    out.extend_from_slice(key);
    out.extend_from_slice(val);
    let sum = crc32(&out);
    out.extend_from_slice(&sum.to_le_bytes());
    out
}

pub fn decode_records(bytes: &[u8]) -> Result<Vec<Record>, WalError> {
    let mut records = Vec::new();
    let mut pos = 0;
    while pos < bytes.len() {
        let start = pos;
        if pos + 9 > bytes.len() {
            return Err(WalError::Truncated);
        }
        let tag = bytes[pos];
        let klen = u32::from_le_bytes(bytes[pos + 1..pos + 5].try_into().unwrap()) as usize;
        let vlen = u32::from_le_bytes(bytes[pos + 5..pos + 9].try_into().unwrap()) as usize;
        pos += 9;
        let payload_end = pos.checked_add(klen).and_then(|n| n.checked_add(vlen));
        let end = payload_end.and_then(|n| n.checked_add(4)).ok_or(WalError::Truncated)?;
        if end > bytes.len() {
            return Err(WalError::Truncated);
        }
        let key = bytes[pos..pos + klen].to_vec();
        let val = bytes[pos + klen..pos + klen + vlen].to_vec();
        let expected = u32::from_le_bytes(bytes[end - 4..end].try_into().unwrap());
        let actual = crc32(&bytes[start..end - 4]);
        if expected != actual {
            return Err(WalError::ChecksumMismatch { expected, actual });
        }
        let record = match tag {
            1 => Record::Put(key, val),
            2 => Record::Delete(key),
            other => return Err(WalError::InvalidTag(other)),
        };
        records.push(record);
        pos = end;
    }
    Ok(records)
}

#[derive(Debug, Default)]
pub struct MemTable {
    entries: BTreeMap<Vec<u8>, Option<Vec<u8>>>,
}

impl MemTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, key: Vec<u8>, value: Vec<u8>) {
        self.entries.insert(key, Some(value));
    }

    pub fn delete(&mut self, key: Vec<u8>) {
        self.entries.insert(key, None);
    }

    pub fn get(&self, key: &[u8]) -> Option<Option<&[u8]>> {
        self.entries.get(key).map(|v| v.as_deref())
    }

    pub fn apply_record(&mut self, record: Record) {
        match record {
            Record::Put(k, v) => self.put(k, v),
            Record::Delete(k) => self.delete(k),
        }
    }

    pub fn replay_wal(&mut self, wal_bytes: &[u8]) -> Result<usize, WalError> {
        let records = decode_records(wal_bytes)?;
        let count = records.len();
        for rec in records {
            self.apply_record(rec);
        }
        Ok(count)
    }

    pub fn flush_entries(&mut self) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
        std::mem::take(&mut self.entries).into_iter().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub fn merge_sstables(runs: &[Vec<(Vec<u8>, Option<Vec<u8>>)>]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut merged: BTreeMap<Vec<u8>, Option<Vec<u8>>> = BTreeMap::new();
    for run in runs {
        for (k, v) in run {
            merged.insert(k.clone(), v.clone());
        }
    }
    merged
        .into_iter()
        .filter_map(|(k, v)| v.map(|val| (k, val)))
        .collect()
}
