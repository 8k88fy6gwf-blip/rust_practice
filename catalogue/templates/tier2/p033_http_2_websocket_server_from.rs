//! Project 33: HTTP/2 & WebSocket Server from Scratch
//!
//! Implement the RFC 9113 9-byte HTTP/2 binary frame header codec and a
//! per-stream/connection flow-control window tracker.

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

/// Encode an HTTP/2 9-byte frame header (clearing the reserved high bit of `stream_id`).
pub fn encode_header(hdr: &FrameHeader) -> Result<[u8; FRAME_HEADER_LEN], FrameError> {
    todo!()
}

/// Decode an HTTP/2 9-byte frame header, masking off the reserved high bit of `stream_id`.
pub fn decode_header(bytes: &[u8]) -> Result<FrameHeader, FrameError> {
    todo!()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowControlWindow {
    available: i64,
}

impl FlowControlWindow {
    pub fn new(initial_bytes: i64) -> Self {
        todo!()
    }

    pub fn available(&self) -> i64 {
        todo!()
    }

    pub fn consume(&mut self, bytes: u32) -> Result<(), FrameError> {
        todo!()
    }

    pub fn replenish(&mut self, increment: u32) -> Result<(), FrameError> {
        todo!()
    }
}
