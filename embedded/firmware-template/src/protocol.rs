//! Fixed-buffer binary protocol: COBS framing + CRC16-CCITT + compact messages.
//!
//! Frame format on the wire:
//! ```text
//! [ COBS( type | payload bytes | crc16_lo | crc16_hi ) ] 0x00
//! ```
//! - All multi-byte fields are little-endian.
//! - The CRC is CRC-16/CCITT-FALSE (init `0xFFFF`, poly `0x1021`) over
//!   `type | payload` bytes (excluding the CRC itself).
//! - The trailing `0x00` delimiter allows stream resynchronization; COBS
//!   guarantees no zero appears inside the encoded frame.
//! - Floats are intentionally avoided on the wire: setpoints/odometry use
//!   scaled integers (mm/s, mrad/s, mm, mrad) for deterministic firmware math.
//!
//! All operations are allocation-free and bounded by [`MAX_FRAME_BYTES`].

/// Maximum encoded bytes between delimiters (COBS output).
pub const MAX_FRAME_BYTES: usize = 32;
/// Maximum raw payload + CRC bytes before COBS encoding.
const MAX_RAW_BYTES: usize = 24;

const TYPE_SETPOINT: u8 = 1;
const TYPE_HEARTBEAT: u8 = 2;
const TYPE_ODOMETRY: u8 = 3;
const TYPE_FAULT: u8 = 4;
const TYPE_ARM: u8 = 5;
const TYPE_DISARM: u8 = 6;

/// Protocol errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolError {
    BufferTooSmall,
    InvalidFrame,
    CrcMismatch,
    Overflow,
    InvalidMessage,
}

impl core::fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let msg = match self {
            ProtocolError::BufferTooSmall => "buffer too small",
            ProtocolError::InvalidFrame => "invalid frame",
            ProtocolError::CrcMismatch => "CRC mismatch",
            ProtocolError::Overflow => "frame overflow",
            ProtocolError::InvalidMessage => "invalid message",
        };
        f.write_str(msg)
    }
}

/// Host ↔ firmware messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// Host → MCU velocity setpoint with sequence number, scaled units and lease.
    Setpoint {
        seq: u16,
        linear_mm_s: i16,
        angular_mrad_s: i16,
        lease_ms: u16,
    },
    /// MCU → host liveness/uptime.
    Heartbeat { seq: u16, uptime_ms: u32 },
    /// MCU → host odometry/body twist telemetry.
    Odometry {
        seq: u16,
        x_mm: i32,
        y_mm: i32,
        theta_mrad: i16,
        v_mm_s: i16,
        omega_mrad_s: i16,
    },
    /// MCU → host fault notification, or host reset request.
    Fault { code: u8 },
    /// Host → MCU arm (requires explicit host action; firmware also checks e-stop).
    Arm { seq: u16 },
    /// Host → MCU disarm (forces zero command and disarmed mode).
    Disarm { seq: u16 },
}

/// CRC-16/CCITT-FALSE.
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            if crc & 0x8000 != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// COBS-encode `input` into `out`, returning encoded length (no delimiter).
pub fn cobs_encode(input: &[u8], out: &mut [u8]) -> Result<usize, ProtocolError> {
    if out.is_empty() {
        return Err(ProtocolError::BufferTooSmall);
    }
    let mut write_idx = 1usize;
    let mut code_idx = 0usize;
    let mut code: u8 = 1;
    for &b in input {
        if b == 0 {
            out[code_idx] = code;
            code = 1;
            if write_idx >= out.len() {
                return Err(ProtocolError::BufferTooSmall);
            }
            code_idx = write_idx;
            write_idx += 1;
        } else {
            if write_idx >= out.len() {
                return Err(ProtocolError::BufferTooSmall);
            }
            out[write_idx] = b;
            write_idx += 1;
            code = code.wrapping_add(1);
            if code == 0 {
                out[code_idx] = 0xFF;
                code = 1;
                if write_idx >= out.len() {
                    return Err(ProtocolError::BufferTooSmall);
                }
                code_idx = write_idx;
                write_idx += 1;
            }
        }
    }
    if code_idx >= out.len() {
        return Err(ProtocolError::BufferTooSmall);
    }
    out[code_idx] = code;
    Ok(write_idx)
}

/// COBS-decode `input` (bytes between delimiters) into `out`, returning length.
pub fn cobs_decode(input: &[u8], out: &mut [u8]) -> Result<usize, ProtocolError> {
    let mut read_idx = 0usize;
    let mut write_idx = 0usize;
    while read_idx < input.len() {
        let code = input[read_idx];
        read_idx += 1;
        if code == 0 {
            return Err(ProtocolError::InvalidFrame);
        }
        let count = usize::from(code - 1);
        if read_idx + count > input.len() {
            return Err(ProtocolError::InvalidFrame);
        }
        for _ in 0..count {
            if write_idx >= out.len() {
                return Err(ProtocolError::BufferTooSmall);
            }
            out[write_idx] = input[read_idx];
            write_idx += 1;
            read_idx += 1;
        }
        if code != 0xFF && read_idx < input.len() {
            if write_idx >= out.len() {
                return Err(ProtocolError::BufferTooSmall);
            }
            out[write_idx] = 0;
            write_idx += 1;
        }
    }
    Ok(write_idx)
}

fn encode_payload(msg: &Message, payload: &mut [u8]) -> Result<usize, ProtocolError> {
    let mut i = 0usize;
    let mut put = |bytes: &[u8]| -> Result<(), ProtocolError> {
        if i + bytes.len() > payload.len() {
            return Err(ProtocolError::BufferTooSmall);
        }
        payload[i..i + bytes.len()].copy_from_slice(bytes);
        i += bytes.len();
        Ok(())
    };
    match *msg {
        Message::Setpoint {
            seq,
            linear_mm_s,
            angular_mrad_s,
            lease_ms,
        } => {
            put(&[TYPE_SETPOINT])?;
            put(&seq.to_le_bytes())?;
            put(&linear_mm_s.to_le_bytes())?;
            put(&angular_mrad_s.to_le_bytes())?;
            put(&lease_ms.to_le_bytes())?;
        }
        Message::Heartbeat { seq, uptime_ms } => {
            put(&[TYPE_HEARTBEAT])?;
            put(&seq.to_le_bytes())?;
            put(&uptime_ms.to_le_bytes())?;
        }
        Message::Odometry {
            seq,
            x_mm,
            y_mm,
            theta_mrad,
            v_mm_s,
            omega_mrad_s,
        } => {
            put(&[TYPE_ODOMETRY])?;
            put(&seq.to_le_bytes())?;
            put(&x_mm.to_le_bytes())?;
            put(&y_mm.to_le_bytes())?;
            put(&theta_mrad.to_le_bytes())?;
            put(&v_mm_s.to_le_bytes())?;
            put(&omega_mrad_s.to_le_bytes())?;
        }
        Message::Fault { code } => {
            put(&[TYPE_FAULT, code])?;
        }
        Message::Arm { seq } => {
            put(&[TYPE_ARM])?;
            put(&seq.to_le_bytes())?;
        }
        Message::Disarm { seq } => {
            put(&[TYPE_DISARM])?;
            put(&seq.to_le_bytes())?;
        }
    }
    Ok(i)
}

/// Encode a message into a complete frame (COBS + CRC + trailing `0x00`).
pub fn encode_message(msg: &Message, out: &mut [u8]) -> Result<usize, ProtocolError> {
    let mut payload = [0u8; MAX_RAW_BYTES];
    let plen = encode_payload(msg, &mut payload)?;
    let crc = crc16_ccitt(&payload[..plen]);
    payload[plen] = (crc & 0xFF) as u8;
    payload[plen + 1] = (crc >> 8) as u8;
    let raw_len = plen + 2;
    let mut encoded = [0u8; MAX_FRAME_BYTES];
    let enc_len = cobs_encode(&payload[..raw_len], &mut encoded)?;
    if enc_len + 1 > out.len() {
        return Err(ProtocolError::BufferTooSmall);
    }
    out[..enc_len].copy_from_slice(&encoded[..enc_len]);
    out[enc_len] = 0;
    Ok(enc_len + 1)
}

/// Decode bytes between delimiters (without trailing `0x00`).
pub fn decode_frame_bytes(frame: &[u8]) -> Result<Message, ProtocolError> {
    if frame.is_empty() || frame.len() > MAX_FRAME_BYTES {
        return Err(ProtocolError::InvalidFrame);
    }
    let mut raw = [0u8; MAX_RAW_BYTES];
    let raw_len = cobs_decode(frame, &mut raw)?;
    if raw_len < 3 {
        return Err(ProtocolError::InvalidFrame);
    }
    let body_len = raw_len - 2;
    let crc_expected = u16::from_le_bytes([raw[body_len], raw[body_len + 1]]);
    let crc_actual = crc16_ccitt(&raw[..body_len]);
    if crc_actual != crc_expected {
        return Err(ProtocolError::CrcMismatch);
    }
    decode_body(&raw[..body_len])
}

fn decode_body(body: &[u8]) -> Result<Message, ProtocolError> {
    let kind = *body.first().ok_or(ProtocolError::InvalidMessage)?;
    let b = &body[1..];
    match kind {
        TYPE_SETPOINT => {
            if b.len() != 8 {
                return Err(ProtocolError::InvalidMessage);
            }
            Ok(Message::Setpoint {
                seq: u16::from_le_bytes([b[0], b[1]]),
                linear_mm_s: i16::from_le_bytes([b[2], b[3]]),
                angular_mrad_s: i16::from_le_bytes([b[4], b[5]]),
                lease_ms: u16::from_le_bytes([b[6], b[7]]),
            })
        }
        TYPE_HEARTBEAT => {
            if b.len() != 6 {
                return Err(ProtocolError::InvalidMessage);
            }
            Ok(Message::Heartbeat {
                seq: u16::from_le_bytes([b[0], b[1]]),
                uptime_ms: u32::from_le_bytes([b[2], b[3], b[4], b[5]]),
            })
        }
        TYPE_ODOMETRY => {
            if b.len() != 16 {
                return Err(ProtocolError::InvalidMessage);
            }
            Ok(Message::Odometry {
                seq: u16::from_le_bytes([b[0], b[1]]),
                x_mm: i32::from_le_bytes([b[2], b[3], b[4], b[5]]),
                y_mm: i32::from_le_bytes([b[6], b[7], b[8], b[9]]),
                theta_mrad: i16::from_le_bytes([b[10], b[11]]),
                v_mm_s: i16::from_le_bytes([b[12], b[13]]),
                omega_mrad_s: i16::from_le_bytes([b[14], b[15]]),
            })
        }
        TYPE_FAULT => {
            if b.len() != 1 {
                return Err(ProtocolError::InvalidMessage);
            }
            Ok(Message::Fault { code: b[0] })
        }
        TYPE_ARM => {
            if b.len() != 2 {
                return Err(ProtocolError::InvalidMessage);
            }
            Ok(Message::Arm {
                seq: u16::from_le_bytes([b[0], b[1]]),
            })
        }
        TYPE_DISARM => {
            if b.len() != 2 {
                return Err(ProtocolError::InvalidMessage);
            }
            Ok(Message::Disarm {
                seq: u16::from_le_bytes([b[0], b[1]]),
            })
        }
        _ => Err(ProtocolError::InvalidMessage),
    }
}

/// Streaming byte parser: feed bytes one at a time, yields a decoded message
/// when a `0x00` delimiter completes a frame. Handles overflow and resync.
#[derive(Debug, Clone)]
pub struct FrameParser {
    buf: [u8; MAX_FRAME_BYTES],
    len: usize,
    overflowed: bool,
}

impl Default for FrameParser {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameParser {
    pub const fn new() -> Self {
        Self {
            buf: [0u8; MAX_FRAME_BYTES],
            len: 0,
            overflowed: false,
        }
    }

    pub fn reset(&mut self) {
        self.len = 0;
        self.overflowed = false;
    }

    /// Feed one byte. Returns `Some(result)` only when a delimiter arrives for a
    /// non-empty frame (empty delimiters are ignored for resync).
    pub fn push(&mut self, byte: u8) -> Option<Result<Message, ProtocolError>> {
        if byte == 0 {
            if self.len == 0 && !self.overflowed {
                return None;
            }
            if self.overflowed {
                self.reset();
                return Some(Err(ProtocolError::Overflow));
            }
            let result = decode_frame_bytes(&self.buf[..self.len]);
            self.reset();
            return Some(result);
        }
        if self.overflowed {
            return None;
        }
        if self.len >= self.buf.len() {
            self.overflowed = true;
            return None;
        }
        self.buf[self.len] = byte;
        self.len += 1;
        None
    }

    /// Feed a byte slice, calling `on_message` for each completed frame.
    pub fn feed<F>(&mut self, bytes: &[u8], mut on_message: F)
    where
        F: FnMut(Result<Message, ProtocolError>),
    {
        for &b in bytes {
            if let Some(res) = self.push(b) {
                on_message(res);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cobs_roundtrip_various_patterns() {
        let cases: &[&[u8]] = &[
            &[1, 2, 3],
            &[0, 0, 0],
            &[0x11, 0, 0x22, 0, 0x33],
            &[0xFF, 0x00, 0xFF, 0xFF],
        ];
        for &case in cases {
            let mut enc = [0u8; 32];
            let n = cobs_encode(case, &mut enc).unwrap();
            assert!(enc[..n].iter().all(|&b| b != 0), "encoded contains zero");
            let mut dec = [0u8; 32];
            let m = cobs_decode(&enc[..n], &mut dec).unwrap();
            assert_eq!(&dec[..m], case);
        }
        // Known vectors.
        let mut enc = [0u8; 4];
        assert_eq!(cobs_encode(&[0], &mut enc).unwrap(), 2);
        assert_eq!(&enc[..2], &[1, 1]);
        assert_eq!(cobs_encode(&[1], &mut enc).unwrap(), 2);
        assert_eq!(&enc[..2], &[2, 1]);
    }

    #[test]
    fn cobs_errors_on_small_buffers_and_bad_input() {
        let mut small = [0u8; 1];
        assert_eq!(
            cobs_encode(&[1, 2], &mut small),
            Err(ProtocolError::BufferTooSmall)
        );
        let mut out = [0u8; 4];
        assert_eq!(
            cobs_decode(&[0, 1], &mut out),
            Err(ProtocolError::InvalidFrame)
        );
        assert_eq!(
            cobs_decode(&[3, 1], &mut out),
            Err(ProtocolError::InvalidFrame)
        );
        assert_eq!(
            cobs_decode(&[2, 1, 2, 3, 4, 5, 6], &mut out),
            Err(ProtocolError::InvalidFrame)
        );
        // Valid COBS of 5 non-zero bytes needs 5 output bytes; 4 is too small.
        assert_eq!(
            cobs_decode(&[6, 1, 2, 3, 4, 5], &mut out),
            Err(ProtocolError::BufferTooSmall)
        );
    }

    #[test]
    fn all_messages_roundtrip() {
        let msgs = [
            Message::Setpoint {
                seq: 7,
                linear_mm_s: -350,
                angular_mrad_s: 1200,
                lease_ms: 250,
            },
            Message::Heartbeat {
                seq: 8,
                uptime_ms: 123_456,
            },
            Message::Odometry {
                seq: 9,
                x_mm: -12_345,
                y_mm: 67_890,
                theta_mrad: -3141,
                v_mm_s: 500,
                omega_mrad_s: -200,
            },
            Message::Fault { code: 3 },
            Message::Arm { seq: 1 },
            Message::Disarm { seq: 2 },
        ];
        for msg in msgs {
            let mut frame = [0u8; 48];
            let n = encode_message(&msg, &mut frame).unwrap();
            assert_eq!(frame[n - 1], 0);
            let decoded = decode_frame_bytes(&frame[..n - 1]).unwrap();
            assert_eq!(decoded, msg);
        }
    }

    #[test]
    fn encode_respects_small_output_buffer() {
        let msg = Message::Setpoint {
            seq: 1,
            linear_mm_s: 1,
            angular_mrad_s: 2,
            lease_ms: 3,
        };
        let mut tiny = [0u8; 3];
        assert_eq!(
            encode_message(&msg, &mut tiny),
            Err(ProtocolError::BufferTooSmall)
        );
    }

    #[test]
    fn corrupted_frame_fails_crc_or_decode() {
        let msg = Message::Setpoint {
            seq: 42,
            linear_mm_s: 123,
            angular_mrad_s: -456,
            lease_ms: 200,
        };
        let mut frame = [0u8; 48];
        let n = encode_message(&msg, &mut frame).unwrap();
        let mut corrupted = frame;
        // Flip a bit in the middle of the encoded body.
        corrupted[2] ^= 0x01;
        let res = decode_frame_bytes(&corrupted[..n - 1]);
        assert!(res.is_err(), "corrupted frame should fail: {res:?}");
        // Corrupt the CRC field: decode the frame, flip last raw byte, re-encode.
        let mut raw = [0u8; MAX_RAW_BYTES];
        let rlen = cobs_decode(&frame[..n - 1], &mut raw).unwrap();
        raw[rlen - 1] ^= 0xFF;
        let mut enc = [0u8; MAX_FRAME_BYTES];
        let elen = cobs_encode(&raw[..rlen], &mut enc).unwrap();
        assert_eq!(
            decode_frame_bytes(&enc[..elen]),
            Err(ProtocolError::CrcMismatch)
        );
    }

    #[test]
    fn streaming_parser_handles_frames_splits_and_resync() {
        let mut bytes = Vec::new();
        let mut buf = [0u8; 48];
        for msg in [
            Message::Arm { seq: 1 },
            Message::Setpoint {
                seq: 2,
                linear_mm_s: 200,
                angular_mrad_s: 0,
                lease_ms: 150,
            },
            Message::Odometry {
                seq: 3,
                x_mm: 100,
                y_mm: 50,
                theta_mrad: 100,
                v_mm_s: 200,
                omega_mrad_s: 0,
            },
        ] {
            let n = encode_message(&msg, &mut buf).unwrap();
            bytes.extend_from_slice(&buf[..n]);
        }
        // Stray delimiters (empty frames) are ignored.
        bytes.insert(0, 0);
        bytes.push(0);

        let mut parser = FrameParser::new();
        let mut out = Vec::new();
        for &b in &bytes {
            if let Some(res) = parser.push(b) {
                out.push(res.unwrap());
            }
        }
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], Message::Arm { seq: 1 });
        assert_eq!(
            out[2].clone(),
            Message::Odometry {
                seq: 3,
                x_mm: 100,
                y_mm: 50,
                theta_mrad: 100,
                v_mm_s: 200,
                omega_mrad_s: 0,
            }
        );

        // Parser resynchronizes after a corrupted frame.
        let mut bad = buf;
        let n = encode_message(
            &Message::Heartbeat {
                seq: 4,
                uptime_ms: 10,
            },
            &mut bad,
        )
        .unwrap();
        bad[1] ^= 0x55;
        let mut out2 = Vec::new();
        parser.feed(&bad[..n], |r| out2.push(r));
        let mut good = [0u8; 48];
        let n = encode_message(&Message::Fault { code: 9 }, &mut good).unwrap();
        parser.feed(&good[..n], |r| out2.push(r));
        assert_eq!(out2.len(), 2);
        assert!(out2[0].is_err());
        assert_eq!(out2[1], Ok(Message::Fault { code: 9 }));
    }

    #[test]
    fn streaming_parser_overflow_reports_error_and_recovers() {
        let mut parser = FrameParser::new();
        for _ in 0..MAX_FRAME_BYTES {
            assert!(parser.push(0x41).is_none());
        }
        // Extra bytes before delimiter: still None until delimiter.
        assert!(parser.push(0x42).is_none());
        let res = parser.push(0).unwrap();
        assert_eq!(res, Err(ProtocolError::Overflow));
        // Recovers for next frame.
        let mut frame = [0u8; 48];
        let n = encode_message(&Message::Arm { seq: 5 }, &mut frame).unwrap();
        let mut got = None;
        parser.feed(&frame[..n], |r| got = Some(r));
        assert_eq!(got, Some(Ok(Message::Arm { seq: 5 })));
    }

    #[test]
    fn crc_known_value() {
        // CRC-16/CCITT-FALSE of "123456789" is 0x29B1.
        assert_eq!(crc16_ccitt(b"123456789"), 0x29B1);
    }
}
