//! Stage 8 — DNS: wire-format names, compression pointers, and query packets.
//!
//! DNS names are sequences of length-prefixed labels ending in a zero byte. To
//! shrink messages, a label can be replaced by a 2-byte pointer (`0xC0 | hi`)
//! that references an earlier occurrence of the suffix — which also means a
//! parser must guard against pointer loops.

/// Encode a domain name into length-prefixed labels ending with `0`.
pub fn encode_name(name: &str) -> Option<Vec<u8>> {
    let trimmed = name.trim_end_matches('.');
    let mut out = Vec::new();
    if !trimmed.is_empty() {
        for label in trimmed.split('.') {
            if label.is_empty() || label.len() > 63 {
                return None;
            }
            out.push(label.len() as u8);
            out.extend_from_slice(label.as_bytes());
        }
    }
    out.push(0);
    Some(out)
}

/// Decode a DNS name starting at `start`, following compression pointers.
/// Returns `(dotted_name, offset_after_the_name_field)`.
pub fn decode_name(msg: &[u8], start: usize) -> Option<(String, usize)> {
    let mut labels: Vec<String> = Vec::new();
    let mut pos = start;
    let mut ret_pos = start;
    let mut jumped = false;
    let mut jumps = 0usize;
    loop {
        let len = *msg.get(pos)?;
        if len == 0 {
            if !jumped {
                ret_pos = pos + 1;
            }
            break;
        }
        if len & 0xc0 == 0xc0 {
            let hi = (len & 0x3f) as usize;
            let lo = *msg.get(pos + 1)? as usize;
            let ptr = (hi << 8) | lo;
            if !jumped {
                ret_pos = pos + 2;
                jumped = true;
            }
            jumps += 1;
            if jumps > 16 || ptr >= msg.len() {
                return None;
            }
            pos = ptr;
        } else if len & 0xc0 != 0 {
            return None;
        } else {
            let len = len as usize;
            let end = pos + 1 + len;
            if end > msg.len() {
                return None;
            }
            labels.push(std::str::from_utf8(&msg[pos + 1..end]).ok()?.to_string());
            pos = end;
            if !jumped {
                ret_pos = pos;
            }
        }
    }
    Some((labels.join("."), ret_pos))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsQuery {
    pub id: u16,
    pub flags: u16,
    pub name: String,
    pub qtype: u16,
    pub qclass: u16,
}

/// Build a standard recursive DNS query (RD=1, one question, IN class).
pub fn build_query(id: u16, name: &str, qtype: u16) -> Option<Vec<u8>> {
    let qname = encode_name(name)?;
    let mut out = Vec::with_capacity(12 + qname.len() + 4);
    out.extend_from_slice(&id.to_be_bytes());
    out.extend_from_slice(&0x0100u16.to_be_bytes()); // RD flag
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    out.extend_from_slice(&[0u8; 6]); // ANCOUNT, NSCOUNT, ARCOUNT
    out.extend_from_slice(&qname);
    out.extend_from_slice(&qtype.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // QCLASS IN
    Some(out)
}

/// Parse the header and first question of a DNS query packet.
pub fn parse_query(msg: &[u8]) -> Option<DnsQuery> {
    if msg.len() < 12 {
        return None;
    }
    let id = u16::from_be_bytes([msg[0], msg[1]]);
    let flags = u16::from_be_bytes([msg[2], msg[3]]);
    let qdcount = u16::from_be_bytes([msg[4], msg[5]]);
    if qdcount == 0 {
        return None;
    }
    let (name, off) = decode_name(msg, 12)?;
    if off + 4 > msg.len() {
        return None;
    }
    let qtype = u16::from_be_bytes([msg[off], msg[off + 1]]);
    let qclass = u16::from_be_bytes([msg[off + 2], msg[off + 3]]);
    Some(DnsQuery {
        id,
        flags,
        name,
        qtype,
        qclass,
    })
}

/// Build an A-record response for a query packet by echoing the question and
/// appending one answer pointing at the question's name via compression.
pub fn build_a_response(query: &[u8], ip: [u8; 4], ttl: u32) -> Option<Vec<u8>> {
    let parsed = parse_query(query)?;
    if query.len() < 16 {
        return None;
    }
    // Question ends where parse_query's name stopped; recompute offset.
    let (_name, q_end) = decode_name(query, 12)?;
    let question_end = q_end + 4;
    if question_end > query.len() {
        return None;
    }
    let mut out = Vec::with_capacity(question_end + 16);
    // Header: echo ID and RD bit, set QR=1, RA=1, RCODE=0, ANCOUNT=1.
    out.extend_from_slice(&parsed.id.to_be_bytes());
    out.extend_from_slice(&0x8180u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes()); // QDCOUNT
    out.extend_from_slice(&1u16.to_be_bytes()); // ANCOUNT
    out.extend_from_slice(&[0u8; 4]); // NSCOUNT + ARCOUNT
    out.extend_from_slice(&query[12..question_end]);
    // Answer: pointer to name at offset 12, type A (1), class IN (1), ttl, rdlen 4, IP.
    out.extend_from_slice(&[0xc0, 0x0c]);
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&1u16.to_be_bytes());
    out.extend_from_slice(&ttl.to_be_bytes());
    out.extend_from_slice(&4u16.to_be_bytes());
    out.extend_from_slice(&ip);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_name_round_trip() {
        let wire = encode_name("example.com").unwrap();
        assert_eq!(
            wire,
            vec![7, b'e', b'x', b'a', b'm', b'p', b'l', b'e', 3, b'c', b'o', b'm', 0]
        );
        let (name, next) = decode_name(&wire, 0).unwrap();
        assert_eq!(name, "example.com");
        assert_eq!(next, wire.len());

        let trailing_dot = encode_name("example.com.").unwrap();
        assert_eq!(trailing_dot, wire);
        let root = encode_name("").unwrap();
        assert_eq!(root, vec![0]);
        assert_eq!(decode_name(&root, 0), Some((String::new(), 1)));

        assert_eq!(encode_name("a..b"), None);
        assert_eq!(encode_name(&"x".repeat(64)), None);
        let ok = "a".repeat(63);
        assert!(encode_name(&ok).is_some());
    }

    #[test]
    fn compression_pointers_and_loop_detection() {
        let mut msg = vec![0u8; 12];
        let first = encode_name("example.com").unwrap();
        let first_offset = msg.len();
        msg.extend_from_slice(&first);
        // Append "www" + pointer to offset 12 (the "example.com" suffix).
        msg.push(3);
        msg.extend_from_slice(b"www");
        let pointer_offset = msg.len();
        msg.extend_from_slice(&[0xc0, 0x0c]);

        // The "www" label starts 4 bytes before the pointer (1 length + 3 chars).
        let (name, next) = decode_name(&msg, pointer_offset - 4).unwrap();
        assert_eq!(name, "www.example.com");
        assert_eq!(next, msg.len());
        let (base, base_next) = decode_name(&msg, first_offset).unwrap();
        assert_eq!(base, "example.com");
        assert_eq!(base_next, first_offset + first.len());

        // Pointer to itself must not hang.
        let loop_msg = [0xc0, 0x00];
        assert_eq!(decode_name(&loop_msg, 0), None);
        // Truncated label / pointer.
        assert_eq!(decode_name(&[5, b'a'], 0), None);
        assert_eq!(decode_name(&[0xc0], 0), None);
    }

    #[test]
    fn query_packet_round_trip() {
        let packet = build_query(0xbeef, "rust-lang.org", 1).unwrap();
        let parsed = parse_query(&packet).unwrap();
        assert_eq!(parsed.id, 0xbeef);
        assert_eq!(parsed.flags & 0x0100, 0x0100); // RD set
        assert_eq!(parsed.name, "rust-lang.org");
        assert_eq!(parsed.qtype, 1);
        assert_eq!(parsed.qclass, 1);
        // Header layout: 12 bytes + encoded name + 4.
        assert_eq!(packet.len(), 12 + encode_name("rust-lang.org").unwrap().len() + 4);
        assert!(parse_query(&packet[..11]).is_none());
        // QDCOUNT = 0 is rejected.
        let mut no_question = packet.clone();
        no_question[4] = 0;
        no_question[5] = 0;
        assert!(parse_query(&no_question).is_none());
    }

    #[test]
    fn builds_a_response_with_compressed_answer_name() {
        let query = build_query(42, "example.com", 1).unwrap();
        let response = build_a_response(&query, [93, 184, 216, 34], 300).unwrap();
        assert_eq!(&response[0..2], &42u16.to_be_bytes());
        assert_eq!(&response[2..4], &0x8180u16.to_be_bytes());
        assert_eq!(&response[4..6], &1u16.to_be_bytes()); // QDCOUNT
        assert_eq!(&response[6..8], &1u16.to_be_bytes()); // ANCOUNT
        let (qname, qnext) = decode_name(&response, 12).unwrap();
        assert_eq!(qname, "example.com");
        let answer_offset = qnext + 4;
        assert_eq!(&response[answer_offset..answer_offset + 2], &[0xc0, 0x0c]);
        let (aname, anext) = decode_name(&response, answer_offset).unwrap();
        assert_eq!(aname, "example.com");
        // Type A, class IN, TTL 300, RDLENGTH 4, then the four IP bytes at the end.
        assert_eq!(&response[anext..anext + 2], &1u16.to_be_bytes());
        assert_eq!(&response[response.len() - 4..], &[93, 184, 216, 34]);
        assert_eq!(&response[anext + 8..anext + 10], &4u16.to_be_bytes());
    }
}
