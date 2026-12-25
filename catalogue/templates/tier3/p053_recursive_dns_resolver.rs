//! Project 53: Recursive DNS Resolver & Authoritative Server
//!
//! RFC 1035 DNS wire-format domain name encoding and cycle-safe label
//! pointer decompression on untrusted packets.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DnsError {
    Truncated,
    LabelTooLong,
    PointerCycle,
    TooManyJumps,
    InvalidUtf8,
}

/// Encodes a dotted domain name into RFC 1035 length-prefixed labels terminated by `0x00`.
pub fn encode_name(domain: &str) -> Result<Vec<u8>, DnsError> {
    let _ = domain;
    todo!("encode domain labels with length prefix <= 63")
}

/// Decompresses a DNS name starting at `offset`, following `0xC0` compression pointers
/// safely with cycle detection. Returns `(domain_name, next_offset_after_name)`.
pub fn decompress_name(packet: &[u8], offset: usize) -> Result<(String, usize), DnsError> {
    let _ = (packet, offset);
    todo!("follow labels and compression pointers safely")
}
