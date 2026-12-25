//! Project 53: Recursive DNS Resolver & Authoritative Server

use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DnsError {
    Truncated,
    LabelTooLong,
    PointerCycle,
    TooManyJumps,
    InvalidUtf8,
}

const MAX_JUMPS: usize = 16;

/// Encodes a dotted domain name into RFC 1035 length-prefixed labels terminated by `0x00`.
pub fn encode_name(domain: &str) -> Result<Vec<u8>, DnsError> {
    let trimmed = domain.trim_end_matches('.');
    if trimmed.is_empty() {
        return Ok(vec![0]);
    }
    let mut out = Vec::with_capacity(trimmed.len() + 2);
    for label in trimmed.split('.') {
        let bytes = label.as_bytes();
        if bytes.len() > 63 {
            return Err(DnsError::LabelTooLong);
        }
        out.push(bytes.len() as u8);
        out.extend_from_slice(bytes);
    }
    out.push(0);
    Ok(out)
}

/// Decompresses a DNS name starting at `offset`, following `0xC0` compression pointers
/// safely with cycle detection. Returns `(domain_name, next_offset_after_name)`.
pub fn decompress_name(packet: &[u8], offset: usize) -> Result<(String, usize), DnsError> {
    let mut pos = offset;
    let mut next_offset = None;
    let mut labels = Vec::new();
    let mut visited = HashSet::new();
    let mut jumps = 0_usize;

    loop {
        if !visited.insert(pos) {
            return Err(DnsError::PointerCycle);
        }
        let len = *packet.get(pos).ok_or(DnsError::Truncated)?;
        if len == 0 {
            let final_next = next_offset.unwrap_or(pos + 1);
            return Ok((labels.join("."), final_next));
        }
        if (len & 0xC0) == 0xC0 {
            let b2 = *packet.get(pos + 1).ok_or(DnsError::Truncated)?;
            let target = (((len & 0x3F) as usize) << 8) | (b2 as usize);
            if next_offset.is_none() {
                next_offset = Some(pos + 2);
            }
            jumps += 1;
            if jumps > MAX_JUMPS {
                return Err(DnsError::TooManyJumps);
            }
            if target >= packet.len() {
                return Err(DnsError::Truncated);
            }
            pos = target;
            continue;
        }
        if (len & 0xC0) != 0 {
            return Err(DnsError::LabelTooLong);
        }
        let l = len as usize;
        let start = pos + 1;
        let end = start.checked_add(l).ok_or(DnsError::Truncated)?;
        let slice = packet.get(start..end).ok_or(DnsError::Truncated)?;
        let s = std::str::from_utf8(slice).map_err(|_| DnsError::InvalidUtf8)?;
        labels.push(s);
        pos = end;
    }
}
