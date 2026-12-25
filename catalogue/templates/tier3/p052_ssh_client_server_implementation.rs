//! Project 52: SSH Client & Server Implementation
//!
//! RFC 4253 binary packet framing with block-aligned padding and a
//! sequence-number-bound authentication tag (MAC).

pub const MAC_LEN: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SshPacketError {
    Truncated,
    InvalidLength,
    InvalidPadding,
    MacMismatch,
}

/// Frames `payload` into an SSH-2 binary packet with alignment padding and MAC.
pub fn encode_packet(payload: &[u8], block_size: usize, mac_key: &[u8], seq: u32) -> Vec<u8> {
    let _ = (payload, block_size, mac_key, seq);
    todo!("encode [packet_length: u32 BE][padding_length: u8][payload][padding][mac]")
}

/// Parses and authenticates a single SSH-2 binary packet, returning `(payload, bytes_consumed)`.
pub fn decode_packet(
    frame: &[u8],
    block_size: usize,
    mac_key: &[u8],
    seq: u32,
) -> Result<(Vec<u8>, usize), SshPacketError> {
    let _ = (frame, block_size, mac_key, seq);
    todo!("validate alignment, padding, and MAC tag")
}
