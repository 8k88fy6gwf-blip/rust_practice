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
    let mut sum: u32 = 0;
    let mut chunks = data.chunks_exact(2);
    for chunk in &mut chunks {
        sum += u16::from_be_bytes([chunk[0], chunk[1]]) as u32;
    }
    if let Some(&last) = chunks.remainder().first() {
        sum += (last as u32) << 8;
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

/// Computes the TCP checksum including the 12-byte IPv4 pseudo-header.
pub fn tcp_checksum(src_ip: [u8; 4], dst_ip: [u8; 4], tcp_segment: &[u8]) -> u16 {
    let len = tcp_segment.len() as u16;
    let mut buf = Vec::with_capacity(12 + tcp_segment.len());
    buf.extend_from_slice(&src_ip);
    buf.extend_from_slice(&dst_ip);
    buf.push(0);
    buf.push(6); // IPPROTO_TCP
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(tcp_segment);
    internet_checksum(&buf)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TcpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub seq: u32,
    pub ack: u32,
    pub data_offset: u8,
    pub flags: u8,
    pub window: u16,
    pub checksum: u16,
    pub urgent: u16,
}

impl TcpHeader {
    /// Serializes the base 20-byte TCP header in network byte order.
    pub fn encode(&self) -> [u8; 20] {
        let mut out = [0u8; 20];
        out[0..2].copy_from_slice(&self.src_port.to_be_bytes());
        out[2..4].copy_from_slice(&self.dst_port.to_be_bytes());
        out[4..8].copy_from_slice(&self.seq.to_be_bytes());
        out[8..12].copy_from_slice(&self.ack.to_be_bytes());
        out[12] = self.data_offset << 4;
        out[13] = self.flags;
        out[14..16].copy_from_slice(&self.window.to_be_bytes());
        out[16..18].copy_from_slice(&self.checksum.to_be_bytes());
        out[18..20].copy_from_slice(&self.urgent.to_be_bytes());
        out
    }

    /// Parses the base 20-byte TCP header from network byte order bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        if bytes.len() < 20 {
            return Err(CodecError::Truncated);
        }
        let data_offset = bytes[12] >> 4;
        if data_offset < 5 {
            return Err(CodecError::InvalidDataOffset(data_offset));
        }
        Ok(Self {
            src_port: u16::from_be_bytes([bytes[0], bytes[1]]),
            dst_port: u16::from_be_bytes([bytes[2], bytes[3]]),
            seq: u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
            ack: u32::from_be_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
            data_offset,
            flags: bytes[13],
            window: u16::from_be_bytes([bytes[14], bytes[15]]),
            checksum: u16::from_be_bytes([bytes[16], bytes[17]]),
            urgent: u16::from_be_bytes([bytes[18], bytes[19]]),
        })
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
        Self {
            state: TcpState::Listen,
            local_port,
            iss,
            snd_nxt: iss,
            rcv_nxt: 0,
        }
    }

    fn reply(&self, dst_port: u16, flags: u8) -> TcpHeader {
        TcpHeader {
            src_port: self.local_port,
            dst_port,
            seq: self.snd_nxt,
            ack: self.rcv_nxt,
            data_offset: 5,
            flags,
            window: 65535,
            checksum: 0,
            urgent: 0,
        }
    }

    /// Processes an incoming segment header and returns an optional reply header.
    pub fn on_segment(&mut self, seg: &TcpHeader, payload_len: usize) -> Option<TcpHeader> {
        if seg.flags & FLAG_RST != 0 {
            self.state = TcpState::Closed;
            return None;
        }
        match self.state {
            TcpState::Listen if seg.flags & FLAG_SYN != 0 => {
                self.rcv_nxt = seg.seq.wrapping_add(1);
                let resp = self.reply(seg.src_port, FLAG_SYN | FLAG_ACK);
                self.snd_nxt = self.snd_nxt.wrapping_add(1);
                self.state = TcpState::SynReceived;
                Some(resp)
            }
            TcpState::SynReceived if seg.flags & FLAG_ACK != 0 && seg.ack == self.snd_nxt => {
                self.state = TcpState::Established;
                None
            }
            TcpState::Established => {
                if payload_len > 0 && seg.seq == self.rcv_nxt {
                    self.rcv_nxt = self.rcv_nxt.wrapping_add(payload_len as u32);
                    if seg.flags & FLAG_FIN != 0 {
                        self.rcv_nxt = self.rcv_nxt.wrapping_add(1);
                        let resp = self.reply(seg.src_port, FLAG_FIN | FLAG_ACK);
                        self.snd_nxt = self.snd_nxt.wrapping_add(1);
                        self.state = TcpState::LastAck;
                        return Some(resp);
                    }
                    return Some(self.reply(seg.src_port, FLAG_ACK));
                }
                if seg.flags & FLAG_FIN != 0 && seg.seq == self.rcv_nxt {
                    self.rcv_nxt = self.rcv_nxt.wrapping_add(1);
                    let resp = self.reply(seg.src_port, FLAG_FIN | FLAG_ACK);
                    self.snd_nxt = self.snd_nxt.wrapping_add(1);
                    self.state = TcpState::LastAck;
                    return Some(resp);
                }
                None
            }
            TcpState::LastAck if seg.flags & FLAG_ACK != 0 && seg.ack == self.snd_nxt => {
                self.state = TcpState::Closed;
                None
            }
            _ => None,
        }
    }
}
