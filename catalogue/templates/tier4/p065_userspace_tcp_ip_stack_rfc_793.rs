//! Project 65: Userspace TCP/IP Stack (RFC 793)
//!
//! RFC 1071 Internet checksum, IPv4 pseudo-header TCP checksum, 20-byte TCP
//! header codec, and passive-open RFC 793 handshake state machine.

pub const FLAG_FIN: u8 = 0x01;
pub const FLAG_SYN: u8 = 0x02;
pub const FLAG_RST: u8 = 0x04;
pub const FLAG_PSH: u8 = 0x08;
pub const FLAG_ACK: u8 = 0x10;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodecError {
    Truncated,
    InvalidDataOffset(u8),
}

/// Computes the RFC 1071 16-bit one's complement checksum.
pub fn internet_checksum(data: &[u8]) -> u16 {
    let _ = data;
    todo!("sum 16-bit big-endian words, fold carries, bitwise invert")
}

/// Computes the TCP checksum including the 12-byte IPv4 pseudo-header.
pub fn tcp_checksum(src_ip: [u8; 4], dst_ip: [u8; 4], tcp_segment: &[u8]) -> u16 {
    let _ = (src_ip, dst_ip, tcp_segment);
    todo!("build pseudo-header + segment and run internet_checksum")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub data_offset: u8, // in 32-bit words (minimum 5)
    pub flags: u8,
    pub window: u16,
    pub checksum: u16,
    pub urgent: u16,
}

impl TcpHeader {
    /// Serializes the base 20-byte TCP header in network byte order.
    pub fn encode(&self) -> [u8; 20] {
        todo!("encode TCP header fields big-endian")
    }

    /// Parses the base 20-byte TCP header from network byte order bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        let _ = bytes;
        todo!("decode TCP header and validate length/data_offset")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TcpState {
    Closed,
    Listen,
    SynReceived,
    Established,
    CloseWait,
    LastAck,
}

/// Minimal passive-open RFC 793 state machine.
pub struct TcpConn {
    pub state: TcpState,
    pub local_port: u16,
    pub iss: u32,
    pub snd_nxt: u32,
    pub rcv_nxt: u32,
}

impl TcpConn {
    pub fn listen(local_port: u16, iss: u32) -> Self {
        let _ = (local_port, iss);
        todo!("initialize listening socket")
    }

    /// Processes an incoming segment header and returns an optional reply header.
    pub fn on_segment(&mut self, seg: &TcpHeader, payload_len: usize) -> Option<TcpHeader> {
        let _ = (seg, payload_len);
        todo!("handle SYN, ACK, payload, FIN, and RST transitions")
    }
}
