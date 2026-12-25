//! Project 33: HTTP/2 & WebSocket Server from Scratch

pub const FRAME_HEADER_LEN: usize = 9;
pub const MAX_FRAME_PAYLOAD: u32 = (1 << 24) - 1;
pub const MAX_STREAM_ID: u32 = (1 << 31) - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameType {
    Data,
    Headers,
    Priority,
    RstStream,
    Settings,
    PushPromise,
    Ping,
    GoAway,
    WindowUpdate,
    Continuation,
    Unknown(u8),
}

impl FrameType {
    fn from_u8(b: u8) -> Self {
        match b {
            0x0 => Self::Data,
            0x1 => Self::Headers,
            0x2 => Self::Priority,
            0x3 => Self::RstStream,
            0x4 => Self::Settings,
            0x5 => Self::PushPromise,
            0x6 => Self::Ping,
            0x7 => Self::GoAway,
            0x8 => Self::WindowUpdate,
            0x9 => Self::Continuation,
            other => Self::Unknown(other),
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::Data => 0x0,
            Self::Headers => 0x1,
            Self::Priority => 0x2,
            Self::RstStream => 0x3,
            Self::Settings => 0x4,
            Self::PushPromise => 0x5,
            Self::Ping => 0x6,
            Self::GoAway => 0x7,
            Self::WindowUpdate => 0x8,
            Self::Continuation => 0x9,
            Self::Unknown(b) => b,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameHeader {
    pub length: u32,
    pub frame_type: FrameType,
    pub flags: u8,
    pub stream_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    TooShort,
    LengthOverflow(u32),
    WindowExhausted,
    WindowOverflow,
}

pub fn encode_header(hdr: &FrameHeader) -> Result<[u8; FRAME_HEADER_LEN], FrameError> {
    if hdr.length > MAX_FRAME_PAYLOAD {
        return Err(FrameError::LengthOverflow(hdr.length));
    }
    let sid = (hdr.stream_id & MAX_STREAM_ID).to_be_bytes();
    Ok([
        ((hdr.length >> 16) & 0xFF) as u8,
        ((hdr.length >> 8) & 0xFF) as u8,
        (hdr.length & 0xFF) as u8,
        hdr.frame_type.to_u8(),
        hdr.flags,
        sid[0],
        sid[1],
        sid[2],
        sid[3],
    ])
}

pub fn decode_header(bytes: &[u8]) -> Result<FrameHeader, FrameError> {
    if bytes.len() < FRAME_HEADER_LEN {
        return Err(FrameError::TooShort);
    }
    let length = ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | (bytes[2] as u32);
    let frame_type = FrameType::from_u8(bytes[3]);
    let flags = bytes[4];
    let stream_id =
        u32::from_be_bytes([bytes[5], bytes[6], bytes[7], bytes[8]]) & MAX_STREAM_ID;
    Ok(FrameHeader {
        length,
        frame_type,
        flags,
        stream_id,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowControlWindow {
    available: i64,
}

impl FlowControlWindow {
    pub fn new(initial_bytes: i64) -> Self {
        Self {
            available: initial_bytes,
        }
    }

    pub fn available(&self) -> i64 {
        self.available
    }

    pub fn consume(&mut self, bytes: u32) -> Result<(), FrameError> {
        let cost = i64::from(bytes);
        if self.available < cost {
            return Err(FrameError::WindowExhausted);
        }
        self.available -= cost;
        Ok(())
    }

    pub fn replenish(&mut self, increment: u32) -> Result<(), FrameError> {
        let next = self.available + i64::from(increment);
        if next > i64::from(MAX_STREAM_ID) {
            return Err(FrameError::WindowOverflow);
        }
        self.available = next;
        Ok(())
    }
}
