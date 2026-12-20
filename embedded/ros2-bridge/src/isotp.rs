//! ISO-TP (ISO 15765-2) framing for Classic CAN (8-byte frames).
//!
//! Pure, testable fragmentation/reassembly:
//! - Single Frame (SF): payloads ≤ 7 bytes (`[len, data..., 0xCC pad]`)
//! - First Frame (FF): `[0x10 | len_hi, len_lo, first 6 bytes]` (len ≤ 4095)
//! - Consecutive Frames (CF): `[0x20 | seq, 7 bytes...]`, sequence 1..15 then 0..15
//!
//! With `--features can`, [`can::CanLink`] wraps a Linux SocketCAN socket and
//! sends/receives whole payloads using this framing (configure the interface
//! with `ip link set can0 up type can bitrate 1000000`).

use std::fmt;

pub const CLASSIC_CAN_LEN: usize = 8;
pub const MAX_ISOTP_LEN: usize = 4095;
const PAD_BYTE: u8 = 0xCC;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsotpError {
    Empty,
    TooLong,
    InvalidFrame,
    SequenceMismatch { expected: u8, actual: u8 },
    Incomplete,
}

impl fmt::Display for IsotpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IsotpError::Empty => write!(f, "empty ISO-TP payload"),
            IsotpError::TooLong => write!(f, "payload exceeds 4095-byte classic ISO-TP limit"),
            IsotpError::InvalidFrame => write!(f, "invalid ISO-TP frame"),
            IsotpError::SequenceMismatch { expected, actual } => {
                write!(
                    f,
                    "ISO-TP sequence mismatch: expected {expected}, got {actual}"
                )
            }
            IsotpError::Incomplete => write!(f, "incomplete ISO-TP multi-frame message"),
        }
    }
}

impl std::error::Error for IsotpError {}

/// Encode a payload into Classic CAN (8-byte) ISO-TP frames.
pub fn encode_isotp(payload: &[u8]) -> Result<Vec<[u8; CLASSIC_CAN_LEN]>, IsotpError> {
    if payload.is_empty() {
        return Err(IsotpError::Empty);
    }
    if payload.len() > MAX_ISOTP_LEN {
        return Err(IsotpError::TooLong);
    }
    let mut frames = Vec::new();
    if payload.len() <= 7 {
        let mut frame = [PAD_BYTE; CLASSIC_CAN_LEN];
        frame[0] = payload.len() as u8;
        frame[1..1 + payload.len()].copy_from_slice(payload);
        frames.push(frame);
        return Ok(frames);
    }
    let len = payload.len();
    let mut ff = [PAD_BYTE; CLASSIC_CAN_LEN];
    ff[0] = 0x10 | ((len >> 8) as u8 & 0x0F);
    ff[1] = (len & 0xFF) as u8;
    ff[2..8].copy_from_slice(&payload[..6]);
    frames.push(ff);
    let mut offset = 6usize;
    let mut seq = 1u8;
    while offset < len {
        let mut cf = [PAD_BYTE; CLASSIC_CAN_LEN];
        cf[0] = 0x20 | (seq & 0x0F);
        let n = (len - offset).min(7);
        cf[1..1 + n].copy_from_slice(&payload[offset..offset + n]);
        frames.push(cf);
        offset += n;
        seq = (seq + 1) & 0x0F;
    }
    Ok(frames)
}

/// Reassemble a payload from ISO-TP frames.
pub fn decode_isotp(frames: &[[u8; CLASSIC_CAN_LEN]]) -> Result<Vec<u8>, IsotpError> {
    let Some(first) = frames.first() else {
        return Err(IsotpError::Empty);
    };
    match first[0] & 0xF0 {
        0x00 => {
            let len = usize::from(first[0] & 0x0F);
            if len > 7 {
                return Err(IsotpError::InvalidFrame);
            }
            if len == 0 {
                return Err(IsotpError::Empty);
            }
            if frames.len() != 1 {
                return Err(IsotpError::InvalidFrame);
            }
            Ok(first[1..1 + len].to_vec())
        }
        0x10 => {
            let len = (usize::from(first[0] & 0x0F) << 8) | usize::from(first[1]);
            if !(8..=MAX_ISOTP_LEN).contains(&len) {
                return Err(IsotpError::InvalidFrame);
            }
            let mut out = Vec::with_capacity(len);
            out.extend_from_slice(&first[2..8]);
            let mut seq = 1u8;
            let mut idx = 1usize;
            while out.len() < len {
                let Some(cf) = frames.get(idx) else {
                    return Err(IsotpError::Incomplete);
                };
                if cf[0] & 0xF0 != 0x20 {
                    return Err(IsotpError::InvalidFrame);
                }
                let actual = cf[0] & 0x0F;
                if actual != seq {
                    return Err(IsotpError::SequenceMismatch {
                        expected: seq,
                        actual,
                    });
                }
                let remaining = len - out.len();
                let n = remaining.min(7);
                out.extend_from_slice(&cf[1..1 + n]);
                seq = (seq + 1) & 0x0F;
                idx += 1;
            }
            Ok(out)
        }
        _ => Err(IsotpError::InvalidFrame),
    }
}

/// Optional Linux SocketCAN transport using ISO-TP over Classic CAN frames.
#[cfg(feature = "can")]
pub mod can {
    use super::{decode_isotp, encode_isotp, IsotpError, CLASSIC_CAN_LEN};
    use socketcan::{CanFrame, CanSocket, EmbeddedFrame, Id, Socket, StandardId};
    use std::io;
    use std::time::Duration;

    #[derive(Debug)]
    pub enum CanError {
        IsoTp(IsotpError),
        Io(io::Error),
        InvalidId(u16),
        FrameLength,
    }

    impl std::fmt::Display for CanError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                CanError::IsoTp(e) => write!(f, "ISO-TP error: {e}"),
                CanError::Io(e) => write!(f, "CAN I/O error: {e}"),
                CanError::InvalidId(id) => write!(f, "invalid standard CAN id {id:#x}"),
                CanError::FrameLength => write!(f, "invalid CAN frame length"),
            }
        }
    }

    impl std::error::Error for CanError {}

    /// SocketCAN endpoint sending/receiving ISO-TP payloads on one CAN ID.
    pub struct CanLink {
        socket: CanSocket,
        can_id: StandardId,
    }

    impl CanLink {
        pub fn open(interface: &str, can_id: u16) -> Result<Self, CanError> {
            let can_id = StandardId::new(can_id).ok_or(CanError::InvalidId(can_id))?;
            let socket = CanSocket::open(interface).map_err(CanError::Io)?;
            Ok(Self { socket, can_id })
        }

        /// Fragment `payload` into ISO-TP frames and write them to the bus.
        pub fn send_payload(&mut self, payload: &[u8]) -> Result<(), CanError> {
            let frames = encode_isotp(payload).map_err(CanError::IsoTp)?;
            for bytes in frames {
                let frame = CanFrame::new(self.can_id, &bytes).ok_or(CanError::FrameLength)?;
                self.socket.write_frame(&frame).map_err(CanError::Io)?;
            }
            Ok(())
        }

        /// Receive one complete ISO-TP payload from `can_id`; returns `Ok(None)`
        /// on read timeout. Frames with other IDs are ignored.
        pub fn recv_payload(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, CanError> {
            self.socket
                .set_read_timeout(timeout)
                .map_err(CanError::Io)?;
            let mut frames: Vec<[u8; CLASSIC_CAN_LEN]> = Vec::new();
            let mut expected: Option<usize> = None;
            loop {
                match self.socket.read_frame() {
                    Ok(frame) => {
                        if frame.id() != Id::Standard(self.can_id) {
                            continue;
                        }
                        let data = frame.data();
                        if data.is_empty() {
                            continue;
                        }
                        let mut bytes = [0xCCu8; CLASSIC_CAN_LEN];
                        let n = data.len().min(CLASSIC_CAN_LEN);
                        bytes[..n].copy_from_slice(&data[..n]);
                        frames.push(bytes);
                        if expected.is_none() {
                            match frames[0][0] & 0xF0 {
                                0x00 => {
                                    if frames[0][0] & 0x0F <= 7 {
                                        return decode_isotp(&frames)
                                            .map(Some)
                                            .map_err(CanError::IsoTp);
                                    }
                                    frames.clear();
                                }
                                0x10 => {
                                    let len = (usize::from(frames[0][0] & 0x0F) << 8)
                                        | usize::from(frames[0][1]);
                                    if (8..=4095).contains(&len) {
                                        expected = Some(1 + (len - 6).div_ceil(7));
                                    } else {
                                        frames.clear();
                                    }
                                }
                                _ => frames.clear(),
                            }
                        } else if let Some(total) = expected {
                            if frames.len() >= total {
                                return decode_isotp(&frames).map(Some).map_err(CanError::IsoTp);
                            }
                        }
                    }
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock
                            || e.kind() == io::ErrorKind::TimedOut =>
                    {
                        return Ok(None);
                    }
                    Err(e) => return Err(CanError::Io(e)),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_frame_roundtrip_and_padding() {
        for len in 1..=7usize {
            let payload: Vec<u8> = (0..len as u8).map(|i| i + 1).collect();
            let frames = encode_isotp(&payload).unwrap();
            assert_eq!(frames.len(), 1);
            assert_eq!(usize::from(frames[0][0]), len);
            assert_eq!(decode_isotp(&frames).unwrap(), payload);
            for &b in &frames[0][1 + len..] {
                assert_eq!(b, PAD_BYTE);
            }
        }
    }

    #[test]
    fn multi_frame_roundtrip_and_sequence_wrap() {
        for len in [8usize, 13, 14, 20, 100, 200, 1000, MAX_ISOTP_LEN] {
            let payload: Vec<u8> = (0..len).map(|i| (i * 37 % 251) as u8).collect();
            let frames = encode_isotp(&payload).unwrap();
            if len > 7 {
                assert_eq!(frames[0][0] & 0xF0, 0x10);
                assert_eq!(frames[0][1], (len & 0xFF) as u8);
                assert_eq!(frames.len(), 1 + (len - 6usize).div_ceil(7));
                for (i, f) in frames[1..].iter().enumerate() {
                    assert_eq!(f[0], 0x20 | (((i + 1) & 0x0F) as u8));
                }
            }
            assert_eq!(decode_isotp(&frames).unwrap(), payload);
        }
    }

    #[test]
    fn error_cases() {
        assert_eq!(encode_isotp(&[]), Err(IsotpError::Empty));
        assert_eq!(encode_isotp(&vec![0u8; 4096]), Err(IsotpError::TooLong));
        assert_eq!(decode_isotp(&[]), Err(IsotpError::Empty));
        let frames = encode_isotp(&[1u8; 30]).unwrap();
        let mut bad_seq = frames.clone();
        bad_seq[2][0] = 0x24; // expected sequence 2, got 4
        assert_eq!(
            decode_isotp(&bad_seq),
            Err(IsotpError::SequenceMismatch {
                expected: 2,
                actual: 4
            })
        );
        assert_eq!(decode_isotp(&frames[..2]), Err(IsotpError::Incomplete));
        assert_eq!(
            decode_isotp(&[[0x08, 1, 2, 3, 4, 5, 6, 7]]),
            Err(IsotpError::InvalidFrame)
        );
        assert_eq!(
            decode_isotp(&[[0x30, 0, 0, 0, 0, 0, 0, 0]]),
            Err(IsotpError::InvalidFrame)
        );
        // Single frame with extra frames is rejected.
        let mut extra = encode_isotp(&[1, 2, 3]).unwrap();
        extra.push([0x21, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(decode_isotp(&extra), Err(IsotpError::InvalidFrame));
    }
}
