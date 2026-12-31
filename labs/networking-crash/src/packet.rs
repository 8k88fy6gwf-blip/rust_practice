//! Stage 3 — Packet headers: IPv4, UDP, and TCP with pseudo-header checksums.
//!
//! This is the layer-3/layer-4 wire format: 20-byte IPv4 headers (version/IHL,
//! length, TTL, protocol, addresses, header checksum) plus UDP/TCP segments whose
//! checksums cover an IPv4 pseudo-header (src, dst, protocol, length).

use crate::checksum::{internet_checksum, verify_internet_checksum};

pub const PROTO_TCP: u8 = 6;
pub const PROTO_UDP: u8 = 17;

pub const TCP_FIN: u8 = 0x01;
pub const TCP_SYN: u8 = 0x02;
pub const TCP_RST: u8 = 0x04;
pub const TCP_PSH: u8 = 0x08;
pub const TCP_ACK: u8 = 0x10;
pub const TCP_URG: u8 = 0x20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ipv4Header {
    pub ttl: u8,
    pub protocol: u8,
    pub src: [u8; 4],
    pub dst: [u8; 4],
    pub total_len: u16,
    pub identification: u16,
}

impl Ipv4Header {
    /// Serialize a 20-byte IPv4 header (no options, DF flag set) with checksum.
    pub fn build(&self) -> [u8; 20] {
        let mut h = [0u8; 20];
        h[0] = 0x45; // version 4, IHL 5 (20 bytes)
        h[2..4].copy_from_slice(&self.total_len.to_be_bytes());
        h[4..6].copy_from_slice(&self.identification.to_be_bytes());
        h[6] = 0x40; // Don't Fragment
        h[8] = self.ttl;
        h[9] = self.protocol;
        h[12..16].copy_from_slice(&self.src);
        h[16..20].copy_from_slice(&self.dst);
        let checksum = internet_checksum(&h);
        h[10..12].copy_from_slice(&checksum.to_be_bytes());
        h
    }

    /// Parse and validate an IPv4 packet (supports IHL >= 5; checks checksum and
    /// that total_len fits inside `packet`).
    pub fn parse(packet: &[u8]) -> Option<Self> {
        if packet.len() < 20 {
            return None;
        }
        let version = packet[0] >> 4;
        let ihl = ((packet[0] & 0x0f) as usize) * 4;
        if version != 4 || ihl < 20 || packet.len() < ihl {
            return None;
        }
        let total_len = u16::from_be_bytes([packet[2], packet[3]]) as usize;
        if total_len < ihl || total_len > packet.len() {
            return None;
        }
        if !verify_internet_checksum(&packet[..ihl]) {
            return None;
        }
        Some(Self {
            ttl: packet[8],
            protocol: packet[9],
            src: [packet[12], packet[13], packet[14], packet[15]],
            dst: [packet[16], packet[17], packet[18], packet[19]],
            total_len: total_len as u16,
            identification: u16::from_be_bytes([packet[4], packet[5]]),
        })
    }
}

fn pseudo_header(src: [u8; 4], dst: [u8; 4], protocol: u8, length: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + length);
    out.extend_from_slice(&src);
    out.extend_from_slice(&dst);
    out.push(0);
    out.push(protocol);
    out.extend_from_slice(&(length as u16).to_be_bytes());
    out
}

/// UDP checksum over the IPv4 pseudo-header + UDP segment. The segment's checksum
/// field must be zero when computing. A computed zero is transmitted as `0xFFFF`.
pub fn udp_checksum(src: [u8; 4], dst: [u8; 4], segment_zero_checksum: &[u8]) -> u16 {
    let mut buf = pseudo_header(src, dst, PROTO_UDP, segment_zero_checksum.len());
    buf.extend_from_slice(segment_zero_checksum);
    let checksum = internet_checksum(&buf);
    if checksum == 0 {
        0xffff
    } else {
        checksum
    }
}

fn verify_udp_checksum(src: [u8; 4], dst: [u8; 4], segment: &[u8]) -> bool {
    let mut buf = pseudo_header(src, dst, PROTO_UDP, segment.len());
    buf.extend_from_slice(segment);
    internet_checksum(&buf) == 0
}

pub fn build_udp_segment(
    src: [u8; 4],
    dst: [u8; 4],
    src_port: u16,
    dst_port: u16,
    payload: &[u8],
) -> Vec<u8> {
    let len = 8 + payload.len();
    assert!(len <= u16::MAX as usize, "UDP datagram too large");
    let mut seg = vec![0u8; len];
    seg[0..2].copy_from_slice(&src_port.to_be_bytes());
    seg[2..4].copy_from_slice(&dst_port.to_be_bytes());
    seg[4..6].copy_from_slice(&(len as u16).to_be_bytes());
    seg[8..].copy_from_slice(payload);
    let checksum = udp_checksum(src, dst, &seg);
    seg[6..8].copy_from_slice(&checksum.to_be_bytes());
    seg
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UdpPacket {
    pub src: [u8; 4],
    pub dst: [u8; 4],
    pub src_port: u16,
    pub dst_port: u16,
    pub payload: Vec<u8>,
}

/// Build a complete IPv4+UDP datagram.
pub fn build_ipv4_udp(
    src: [u8; 4],
    dst: [u8; 4],
    src_port: u16,
    dst_port: u16,
    payload: &[u8],
) -> Vec<u8> {
    let segment = build_udp_segment(src, dst, src_port, dst_port, payload);
    let header = Ipv4Header {
        ttl: 64,
        protocol: PROTO_UDP,
        src,
        dst,
        total_len: (20 + segment.len()) as u16,
        identification: 0x1234,
    }
    .build();
    let mut packet = Vec::with_capacity(20 + segment.len());
    packet.extend_from_slice(&header);
    packet.extend_from_slice(&segment);
    packet
}

/// Parse an IPv4+UDP datagram, validating the IPv4 checksum, length fields, and
/// UDP checksum (a zero UDP checksum field is accepted as "not computed").
pub fn parse_ipv4_udp(packet: &[u8]) -> Option<UdpPacket> {
    let header = Ipv4Header::parse(packet)?;
    if header.protocol != PROTO_UDP {
        return None;
    }
    let ihl = ((packet[0] & 0x0f) as usize) * 4;
    let total = header.total_len as usize;
    if total < ihl + 8 {
        return None;
    }
    let segment = &packet[ihl..total];
    let udp_len = u16::from_be_bytes([segment[4], segment[5]]) as usize;
    if udp_len != segment.len() || udp_len < 8 {
        return None;
    }
    let checksum = u16::from_be_bytes([segment[6], segment[7]]);
    if checksum != 0 && !verify_udp_checksum(header.src, header.dst, segment) {
        return None;
    }
    Some(UdpPacket {
        src: header.src,
        dst: header.dst,
        src_port: u16::from_be_bytes([segment[0], segment[1]]),
        dst_port: u16::from_be_bytes([segment[2], segment[3]]),
        payload: segment[8..].to_vec(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub flags: u8,
    pub window: u16,
}

impl TcpHeader {
    pub fn build(&self) -> [u8; 20] {
        let mut h = [0u8; 20];
        h[0..2].copy_from_slice(&self.src_port.to_be_bytes());
        h[2..4].copy_from_slice(&self.dst_port.to_be_bytes());
        h[4..8].copy_from_slice(&self.seq.to_be_bytes());
        h[8..12].copy_from_slice(&self.ack.to_be_bytes());
        h[12] = 0x50; // data offset 5 (20 bytes), no options
        h[13] = self.flags;
        h[14..16].copy_from_slice(&self.window.to_be_bytes());
        h
    }

    pub fn parse(segment: &[u8]) -> Option<Self> {
        if segment.len() < 20 {
            return None;
        }
        let data_offset = ((segment[12] >> 4) as usize) * 4;
        if data_offset < 20 || data_offset > segment.len() {
            return None;
        }
        Some(Self {
            src_port: u16::from_be_bytes([segment[0], segment[1]]),
            dst_port: u16::from_be_bytes([segment[2], segment[3]]),
            seq: u32::from_be_bytes([segment[4], segment[5], segment[6], segment[7]]),
            ack: u32::from_be_bytes([segment[8], segment[9], segment[10], segment[11]]),
            flags: segment[13],
            window: u16::from_be_bytes([segment[14], segment[15]]),
        })
    }
}

pub fn tcp_checksum(src: [u8; 4], dst: [u8; 4], segment_zero_checksum: &[u8]) -> u16 {
    let mut buf = pseudo_header(src, dst, PROTO_TCP, segment_zero_checksum.len());
    buf.extend_from_slice(segment_zero_checksum);
    internet_checksum(&buf)
}

pub fn build_tcp_segment(
    src: [u8; 4],
    dst: [u8; 4],
    header: &TcpHeader,
    payload: &[u8],
) -> Vec<u8> {
    let mut segment = header.build().to_vec();
    segment.extend_from_slice(payload);
    let checksum = tcp_checksum(src, dst, &segment);
    segment[16..18].copy_from_slice(&checksum.to_be_bytes());
    segment
}

pub fn verify_tcp_checksum(src: [u8; 4], dst: [u8; 4], segment: &[u8]) -> bool {
    if segment.len() < 20 {
        return false;
    }
    let mut buf = pseudo_header(src, dst, PROTO_TCP, segment.len());
    buf.extend_from_slice(segment);
    internet_checksum(&buf) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipv4_header_round_trip_and_checksum_validation() {
        let header = Ipv4Header {
            ttl: 64,
            protocol: PROTO_UDP,
            src: [192, 168, 0, 1],
            dst: [192, 168, 0, 2],
            total_len: 28,
            identification: 0xbeef,
        };
        let bytes = header.build();
        assert_eq!(bytes.len(), 20);
        assert_eq!(bytes[0], 0x45);
        // parse() expects a complete packet holding total_len bytes.
        let mut packet = bytes.to_vec();
        packet.extend_from_slice(&[0u8; 8]);
        assert_eq!(Ipv4Header::parse(&packet), Some(header));

        let mut corrupted = packet.clone();
        corrupted[8] = 63; // TTL changed without updating checksum
        assert!(Ipv4Header::parse(&corrupted).is_none());
        assert!(Ipv4Header::parse(&bytes[..10]).is_none());

        // total_len larger than the supplied buffer is rejected.
        let mut truncated = bytes;
        truncated[2] = 0;
        truncated[3] = 200;
        let csum = internet_checksum(&truncated);
        truncated[10..12].copy_from_slice(&csum.to_be_bytes());
        assert!(Ipv4Header::parse(&truncated).is_none());
    }

    #[test]
    fn ipv4_udp_round_trip_and_tamper_detection() {
        let src = [10, 0, 0, 1];
        let dst = [10, 0, 0, 2];
        let packet = build_ipv4_udp(src, dst, 53000, 53, b"dns query");
        let parsed = parse_ipv4_udp(&packet).unwrap();
        assert_eq!(parsed.src, src);
        assert_eq!(parsed.dst, dst);
        assert_eq!(parsed.src_port, 53000);
        assert_eq!(parsed.dst_port, 53);
        assert_eq!(parsed.payload, b"dns query");

        let mut corrupted = packet.clone();
        let last = corrupted.len() - 1;
        corrupted[last] ^= 0x01;
        assert!(parse_ipv4_udp(&corrupted).is_none());

        // Wrong protocol is rejected.
        let mut wrong_proto = packet;
        wrong_proto[9] = PROTO_TCP;
        let csum = internet_checksum(&wrong_proto[..20]);
        wrong_proto[10..12].copy_from_slice(&csum.to_be_bytes());
        assert!(parse_ipv4_udp(&wrong_proto).is_none());
    }

    #[test]
    fn udp_checksum_uses_pseudo_header() {
        let src = [192, 168, 1, 1];
        let dst = [192, 168, 1, 2];
        let seg = build_udp_segment(src, dst, 1234, 5678, b"hi");
        assert_eq!(seg.len(), 10);
        let csum = u16::from_be_bytes([seg[6], seg[7]]);
        assert_ne!(csum, 0);
        // Same payload with different source address must not verify.
        let mut buf = pseudo_header([192, 168, 1, 9], dst, PROTO_UDP, seg.len());
        buf.extend_from_slice(&seg);
        assert!(internet_checksum(&buf) != 0);
        // Same src/dst verifies.
        let mut ok = pseudo_header(src, dst, PROTO_UDP, seg.len());
        ok.extend_from_slice(&seg);
        assert_eq!(internet_checksum(&ok), 0);
    }

    #[test]
    fn tcp_segment_round_trip_and_checksum() {
        let src = [10, 1, 0, 1];
        let dst = [10, 1, 0, 2];
        let header = TcpHeader {
            src_port: 40000,
            dst_port: 443,
            seq: 0x0102_0304,
            ack: 0x0506_0708,
            flags: TCP_SYN | TCP_ACK,
            window: 65535,
        };
        let payload = b"hello tcp";
        let segment = build_tcp_segment(src, dst, &header, payload);
        assert_eq!(segment.len(), 20 + payload.len());
        assert_eq!(TcpHeader::parse(&segment), Some(header.clone()));
        assert!(verify_tcp_checksum(src, dst, &segment));
        assert_eq!(&segment[20..], payload);
        assert!(header.flags & TCP_SYN != 0);
        assert!(header.flags & TCP_ACK != 0);

        let mut tampered = segment.clone();
        tampered[5] ^= 0xff; // flip a sequence-number byte
        assert!(!verify_tcp_checksum(src, dst, &tampered));
        assert_eq!(TcpHeader::parse(&[0u8; 12]), None);
    }
}
