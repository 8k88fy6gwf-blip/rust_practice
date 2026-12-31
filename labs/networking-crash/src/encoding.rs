//! Stage 1 — Wire encodings: IPv4/CIDR parsing, hex, and LEB128 varints.
//!
//! Every network protocol starts with bytes on a wire. This stage builds the
//! little parsing and serialization primitives used by every later stage.

/// Parse a dotted-quad IPv4 address. Rejects leading zeros (ambiguous octal form),
/// values above 255, and wrong segment counts.
pub fn parse_ipv4(s: &str) -> Option<[u8; 4]> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return None;
    }
    let mut out = [0u8; 4];
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() || part.len() > 3 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if part.len() > 1 && part.starts_with('0') {
            return None;
        }
        let value: u16 = part.parse().ok()?;
        if value > 255 {
            return None;
        }
        out[i] = value as u8;
    }
    Some(out)
}

pub fn format_ipv4(ip: [u8; 4]) -> String {
    format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}

/// Is `ip` (big-endian `u32`) inside `network` with prefix length `len` (`0..=32`)?
pub fn prefix_match(ip: u32, network: u32, len: u8) -> bool {
    assert!(len <= 32);
    if len == 0 {
        return true;
    }
    if len == 32 {
        return ip == network;
    }
    let mask = u32::MAX << (32 - len);
    (ip & mask) == (network & mask)
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

pub fn hex_decode(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.len() % 2 != 0 {
        return None;
    }
    let nibble = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        out.push((nibble(pair[0])? << 4) | nibble(pair[1])?);
    }
    Some(out)
}

/// Unsigned LEB128 varint (like protobuf / QUIC variable-length integers).
pub fn encode_varint(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
            out.push(byte);
        } else {
            out.push(byte);
            break;
        }
    }
}

/// Decode one unsigned LEB128 varint; returns `(value, bytes_consumed)`.
pub fn decode_varint(bytes: &[u8]) -> Option<(u64, usize)> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for (i, &b) in bytes.iter().enumerate() {
        if shift >= 64 {
            return None;
        }
        let payload = (b & 0x7f) as u64;
        // The 10th byte (shift == 63) may only carry the top bit of a u64.
        if shift == 63 && payload > 1 {
            return None;
        }
        result |= payload << shift;
        if b & 0x80 == 0 {
            return Some((result, i + 1));
        }
        shift += 7;
        if i >= 9 {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_round_trip_and_validation() {
        let ip = parse_ipv4("192.168.1.42").unwrap();
        assert_eq!(ip, [192, 168, 1, 42]);
        assert_eq!(format_ipv4(ip), "192.168.1.42");
        assert_eq!(parse_ipv4("0.0.0.0"), Some([0, 0, 0, 0]));
        assert_eq!(parse_ipv4("255.255.255.255"), Some([255; 4]));
        for bad in ["256.1.1.1", "1.2.3", "1.2.3.4.5", "1..2.3", "01.2.3.4", "a.b.c.d", ""] {
            assert_eq!(parse_ipv4(bad), None, "accepted invalid {bad:?}");
        }
    }

    #[test]
    fn cidr_prefix_matching() {
        let net = u32::from_be_bytes([10, 0, 0, 0]);
        let host = u32::from_be_bytes([10, 1, 2, 3]);
        let other = u32::from_be_bytes([192, 168, 0, 1]);
        assert!(prefix_match(net, net, 8));
        assert!(prefix_match(host, net, 8));
        assert!(!prefix_match(other, net, 8));
        assert!(prefix_match(host, net, 0));
        assert!(!prefix_match(host, net, 16));
        assert!(prefix_match(host, host, 32));
        let exact_host = u32::from_be_bytes([10, 1, 2, 3]);
        assert!(prefix_match(host, exact_host, 32));
        assert!(!prefix_match(net, exact_host, 32));
    }

    #[test]
    fn hex_round_trip_and_errors() {
        assert_eq!(hex_encode(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
        assert_eq!(hex_decode("000fA5ff"), Some(vec![0x00, 0x0f, 0xa5, 0xff]));
        assert_eq!(hex_decode(""), Some(vec![]));
        assert_eq!(hex_decode("abc"), None);
        assert_eq!(hex_decode("zz"), None);
    }

    #[test]
    fn varint_covers_boundaries_and_rejects_bad_input() {
        for value in [0u64, 1, 127, 128, 300, 16_383, 16_384, u32::MAX as u64, u64::MAX] {
            let mut buf = Vec::new();
            encode_varint(value, &mut buf);
            let (decoded, used) = decode_varint(&buf).unwrap();
            assert_eq!(decoded, value);
            assert_eq!(used, buf.len());
        }
        assert_eq!(decode_varint(&[0x00]), Some((0, 1)));
        assert_eq!(decode_varint(&[0x80, 0x01]), Some((128, 2)));
        assert_eq!(decode_varint(&[]), None);
        assert_eq!(decode_varint(&[0x80]), None); // unterminated
        // 10th byte with more than 1 payload bit overflows u64.
        assert_eq!(decode_varint(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x02]), None);
        // Trailing bytes are left unconsumed.
        assert_eq!(decode_varint(&[0x05, 0x99]), Some((5, 1)));
    }
}
