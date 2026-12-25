//! Project 52: SSH Client & Server Implementation

pub const MAC_LEN: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SshPacketError {
    Truncated,
    InvalidLength,
    InvalidPadding,
    MacMismatch,
}

fn compute_mac(key: &[u8], seq: u32, packet_bytes: &[u8]) -> [u8; MAC_LEN] {
    // Keyed FNV-1a 64-bit over (key || seq || packet_bytes) for self-contained framing.
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for &b in key {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    for &b in &seq.to_be_bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    for &b in packet_bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash.to_be_bytes()
}

fn ct_eq_mac(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    std::hint::black_box(diff) == 0
}

/// Frames `payload` into an SSH-2 binary packet with alignment padding and MAC.
pub fn encode_packet(payload: &[u8], block_size: usize, mac_key: &[u8], seq: u32) -> Vec<u8> {
    let align = block_size.max(8);
    let base = 4 + 1 + payload.len();
    let rem = base % align;
    let mut pad_len = if rem == 0 { align } else { align - rem };
    if pad_len < 4 {
        pad_len += align;
    }
    let packet_length = (1 + payload.len() + pad_len) as u32;

    let mut out = Vec::with_capacity(4 + packet_length as usize + MAC_LEN);
    out.extend_from_slice(&packet_length.to_be_bytes());
    out.push(pad_len as u8);
    out.extend_from_slice(payload);
    for i in 0..pad_len {
        out.push(((i as u8).wrapping_mul(37)).wrapping_add(11));
    }
    let mac = compute_mac(mac_key, seq, &out);
    out.extend_from_slice(&mac);
    out
}

/// Parses and authenticates a single SSH-2 binary packet, returning `(payload, bytes_consumed)`.
pub fn decode_packet(
    frame: &[u8],
    block_size: usize,
    mac_key: &[u8],
    seq: u32,
) -> Result<(Vec<u8>, usize), SshPacketError> {
    let align = block_size.max(8);
    if frame.len() < 5 + MAC_LEN {
        return Err(SshPacketError::Truncated);
    }
    let packet_length = u32::from_be_bytes(frame[0..4].try_into().unwrap()) as usize;
    let total_without_mac = 4_usize
        .checked_add(packet_length)
        .ok_or(SshPacketError::InvalidLength)?;
    if packet_length < 5 || total_without_mac % align != 0 {
        return Err(SshPacketError::InvalidLength);
    }
    let total = total_without_mac
        .checked_add(MAC_LEN)
        .ok_or(SshPacketError::InvalidLength)?;
    if frame.len() < total {
        return Err(SshPacketError::Truncated);
    }

    let expected_mac = compute_mac(mac_key, seq, &frame[..total_without_mac]);
    let actual_mac = &frame[total_without_mac..total];
    if !ct_eq_mac(&expected_mac, actual_mac) {
        return Err(SshPacketError::MacMismatch);
    }

    let pad_len = frame[4] as usize;
    if pad_len < 4 || pad_len >= packet_length {
        return Err(SshPacketError::InvalidPadding);
    }
    let payload_len = packet_length - 1 - pad_len;
    let payload = frame[5..5 + payload_len].to_vec();
    Ok((payload, total))
}
