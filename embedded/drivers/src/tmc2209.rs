//! TMC2209 stepper driver UART register interface.
//!
//! Implements the TMC2209 single-wire UART frame format (datasheet section
//! "UART Interface") over any `embedded-io` byte stream (half-duplex UART):
//!
//! ```text
//! sync=0x05 | slave_addr(0..3) | reg(bit7=1 write, 0 read) | 32-bit data BE | crc8
//! ```
//! `crc8` is CRC-8-ATM (poly `0x07`, init 0) over the first 7 bytes. This
//! driver encodes write frames and decodes read replies; callers must handle
//! half-duplex direction switching/echo on their transceiver (see README).
//! Configuration helpers (current, microstepping, StallGuard) can be layered
//! on `write_register`/`read_register`.

use embedded_io::{Read, Write};

pub const SYNC_BYTE: u8 = 0x05;
pub const WRITE_BIT: u8 = 0x80;

/// Common TMC2209 registers (subset).
pub mod registers {
    pub const GCONF: u8 = 0x00;
    pub const GSTAT: u8 = 0x01;
    pub const IFCNT: u8 = 0x02;
    pub const IHOLD_IRUN: u8 = 0x10;
    pub const TPOWERDOWN: u8 = 0x11;
    pub const TPWMTHRS: u8 = 0x13;
    pub const TCOOLTHRS: u8 = 0x14;
    pub const VACTUAL: u8 = 0x22;
    pub const CHOPCONF: u8 = 0x6C;
    pub const DRV_STATUS: u8 = 0x6F;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    Bus(E),
    InvalidAddress(u8),
    InvalidFrame,
    CrcMismatch { expected: u8, actual: u8 },
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Bus(e) => write!(f, "TMC2209 UART error: {e:?}"),
            Error::InvalidAddress(a) => write!(f, "TMC2209 invalid slave address {a}"),
            Error::InvalidFrame => write!(f, "TMC2209 invalid frame"),
            Error::CrcMismatch { expected, actual } => {
                write!(
                    f,
                    "TMC2209 CRC mismatch: expected {expected:#04x}, got {actual:#04x}"
                )
            }
        }
    }
}

/// CRC-8-ATM (poly `0x07`) used by TMC2209 UART frames.
pub fn crc8_atm(data: &[u8]) -> u8 {
    let mut crc: u8 = 0;
    for &byte in data {
        crc ^= byte;
        for _ in 0..8 {
            if crc & 0x80 != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Build a 4-byte write frame `[sync, addr, reg|0x80, data BE..., crc]`.
pub fn encode_write_frame(address: u8, reg: u8, value: u32) -> Result<[u8; 8], Error<()>> {
    if address > 3 {
        return Err(Error::InvalidAddress(address));
    }
    let data = value.to_be_bytes();
    let mut frame = [
        SYNC_BYTE,
        address,
        reg | WRITE_BIT,
        data[0],
        data[1],
        data[2],
        data[3],
        0,
    ];
    frame[7] = crc8_atm(&frame[..7]);
    Ok(frame)
}

/// Build a 4-byte read request frame `[sync, addr, reg, 0,0,0,0, crc]`.
pub fn encode_read_frame(address: u8, reg: u8) -> Result<[u8; 8], Error<()>> {
    encode_write_frame(address, reg & !WRITE_BIT, 0)
}

/// Decode an 8-byte read reply `[sync, addr, reg, data BE..., crc]`.
pub fn decode_reply_frame(frame: &[u8; 8]) -> Result<(u8, u8, u32), Error<()>> {
    if frame[0] != SYNC_BYTE || frame[2] & WRITE_BIT != 0 {
        return Err(Error::InvalidFrame);
    }
    let expected = crc8_atm(&frame[..7]);
    if expected != frame[7] {
        return Err(Error::CrcMismatch {
            expected,
            actual: frame[7],
        });
    }
    let value = u32::from_be_bytes([frame[3], frame[4], frame[5], frame[6]]);
    Ok((frame[1], frame[2], value))
}

/// TMC2209 UART driver generic over an `embedded-io` read/write stream.
pub struct Tmc2209<U> {
    uart: U,
    address: u8,
}

impl<U> Tmc2209<U> {
    pub fn new(uart: U, address: u8) -> Result<Self, Error<U::Error>>
    where
        U: Read + Write,
    {
        if address > 3 {
            return Err(Error::InvalidAddress(address));
        }
        Ok(Self { uart, address })
    }

    pub fn release(self) -> U {
        self.uart
    }

    pub fn write_register(&mut self, reg: u8, value: u32) -> Result<(), Error<U::Error>>
    where
        U: Read + Write,
    {
        let frame =
            encode_write_frame(self.address, reg, value).map_err(|_| Error::InvalidFrame)?;
        self.uart.write_all(&frame).map_err(Error::Bus)?;
        self.uart.flush().map_err(Error::Bus)
    }

    pub fn read_register(&mut self, reg: u8) -> Result<u32, Error<U::Error>>
    where
        U: Read + Write,
    {
        let request = encode_read_frame(self.address, reg).map_err(|_| Error::InvalidFrame)?;
        self.uart.write_all(&request).map_err(Error::Bus)?;
        self.uart.flush().map_err(Error::Bus)?;
        let mut reply = [0u8; 8];
        let mut filled = 0usize;
        while filled < reply.len() {
            let n = self.uart.read(&mut reply[filled..]).map_err(Error::Bus)?;
            if n == 0 {
                return Err(Error::InvalidFrame);
            }
            filled += n;
        }
        let (addr, reply_reg, value) = decode_reply_frame(&reply).map_err(|e| match e {
            Error::CrcMismatch { expected, actual } => Error::CrcMismatch { expected, actual },
            _ => Error::InvalidFrame,
        })?;
        if addr != self.address || reply_reg != (reg & !WRITE_BIT) {
            return Err(Error::InvalidFrame);
        }
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_io::{ErrorKind, ErrorType};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct MockErr;

    impl core::fmt::Display for MockErr {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.write_str("mock UART error")
        }
    }

    impl std::error::Error for MockErr {}

    impl embedded_io::Error for MockErr {
        fn kind(&self) -> ErrorKind {
            ErrorKind::Other
        }
    }

    struct MockUart {
        tx: Vec<u8>,
        rx: Vec<u8>,
        rx_pos: usize,
    }

    impl MockUart {
        fn with_reply(reply: &[u8]) -> Self {
            Self {
                tx: Vec::new(),
                rx: reply.to_vec(),
                rx_pos: 0,
            }
        }
    }

    impl ErrorType for MockUart {
        type Error = MockErr;
    }

    impl Write for MockUart {
        fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
            self.tx.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> Result<(), Self::Error> {
            Ok(())
        }
    }

    impl Read for MockUart {
        fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
            let remaining = self.rx.len() - self.rx_pos;
            let n = remaining.min(buf.len());
            buf[..n].copy_from_slice(&self.rx[self.rx_pos..self.rx_pos + n]);
            self.rx_pos += n;
            Ok(n)
        }
    }

    #[test]
    fn crc_known_and_frame_roundtrip() {
        // CRC-8-ATM of "123456789" is 0xF4.
        assert_eq!(crc8_atm(b"123456789"), 0xF4);
        let frame = encode_write_frame(1, registers::IHOLD_IRUN, 0x0008_1F0A).unwrap();
        assert_eq!(frame[0], 0x05);
        assert_eq!(frame[1], 1);
        assert_eq!(frame[2], 0x10 | 0x80);
        assert_eq!(&frame[3..7], &[0x00, 0x08, 0x1F, 0x0A]);
        assert_eq!(frame[7], crc8_atm(&frame[..7]));
        assert!(encode_write_frame(4, 0, 0).is_err());
    }

    #[test]
    fn write_register_emits_expected_frame() {
        let mut d = Tmc2209::new(MockUart::with_reply(&[]), 2).unwrap();
        d.write_register(registers::VACTUAL, 200_000).unwrap();
        let uart = d.release();
        assert_eq!(
            uart.tx,
            encode_write_frame(2, registers::VACTUAL, 200_000).unwrap()
        );
    }

    #[test]
    fn read_register_decodes_reply_and_checks_errors() {
        let value = 0x1234_5678u32;
        let mut frame = encode_write_frame(1, registers::DRV_STATUS, value).unwrap();
        frame[2] &= !WRITE_BIT; // reply has read bit cleared
        frame[7] = crc8_atm(&frame[..7]);
        let mut d = Tmc2209::new(MockUart::with_reply(&frame), 1).unwrap();
        assert_eq!(d.read_register(registers::DRV_STATUS).unwrap(), value);
        let tx = d.release().tx;
        assert_eq!(tx, encode_read_frame(1, registers::DRV_STATUS).unwrap());

        // Corrupt CRC -> error.
        let mut bad = frame;
        bad[7] ^= 0xFF;
        let mut d = Tmc2209::new(MockUart::with_reply(&bad), 1).unwrap();
        assert!(matches!(
            d.read_register(registers::DRV_STATUS),
            Err(Error::CrcMismatch { .. })
        ));

        // Wrong address in reply -> invalid frame.
        let mut wrong_addr = frame;
        wrong_addr[1] = 2;
        wrong_addr[7] = crc8_atm(&wrong_addr[..7]);
        let mut d = Tmc2209::new(MockUart::with_reply(&wrong_addr), 1).unwrap();
        assert!(matches!(
            d.read_register(registers::DRV_STATUS),
            Err(Error::InvalidFrame)
        ));

        // Empty UART -> invalid frame.
        let mut d = Tmc2209::new(MockUart::with_reply(&[]), 0).unwrap();
        assert!(matches!(
            d.read_register(registers::GSTAT),
            Err(Error::InvalidFrame)
        ));
    }
}
