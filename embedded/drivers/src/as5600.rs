//! AS5600 magnetic rotary position sensor (I2C) driver.
//!
//! Datasheet summary (relevant subset):
//! - 7-bit I2C address `0x36` (fixed when DIR/other pins are grounded; some modules use `0x36` only).
//! - `STATUS` (`0x0B`): bit 5 `MH` magnet too strong, bit 4 `ML` magnet too weak,
//!   bit 3 `MD` magnet detected.
//! - `RAW_ANGLE` (`0x0C..0x0D`): 12-bit raw angle, big-endian, upper 4 bits zero.
//! - `ANGLE` (`0x0E..0x0F`): 12-bit scaled angle after ZPOS/MPOS programming.
//! - `ZPOS` (`0x01..0x02`), `MPOS` (`0x03..0x04`): zero/position programming registers (12-bit big-endian).
//!
//! Note: some AS5600 clones require a delay after power-up and may clock-stretch;
//! check the HAL/version-specific requirements and add a `DelayNs` if needed.

use core::f32::consts::TAU;
use embedded_hal::i2c::I2c;

/// Fixed 7-bit I2C address of the AS5600.
pub const ADDRESS: u8 = 0x36;

const REG_ZPOS_HI: u8 = 0x01;
const REG_MPOS_HI: u8 = 0x03;
const REG_STATUS: u8 = 0x0B;
const REG_RAW_ANGLE_HI: u8 = 0x0C;
const REG_ANGLE_HI: u8 = 0x0E;

/// Decoded magnet status from the `STATUS` register.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MagnetStatus {
    pub magnet_too_strong: bool,
    pub magnet_too_weak: bool,
    pub magnet_detected: bool,
    pub raw: u8,
}

/// Driver errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    /// Underlying I2C bus error.
    Bus(E),
    /// No magnet detected (status `MD = 0`).
    NoMagnet(MagnetStatus),
    /// Magnet air gap out of range (too strong/too weak) if checked explicitly.
    MagnetOutOfRange(MagnetStatus),
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Bus(e) => write!(f, "AS5600 I2C bus error: {e:?}"),
            Error::NoMagnet(s) => write!(f, "AS5600: no magnet detected (status={:#04x})", s.raw),
            Error::MagnetOutOfRange(s) => {
                write!(f, "AS5600: magnet out of range (status={:#04x})", s.raw)
            }
        }
    }
}

/// AS5600 driver generic over any blocking `embedded-hal` I2C bus.
#[derive(Debug)]
pub struct As5600<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C> As5600<I2C> {
    /// Create a driver using the default address (`0x36`).
    pub fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            address: ADDRESS,
        }
    }

    /// Create a driver with a custom address (useful for muxes/level shifters/clones).
    pub fn with_address(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// Consume the driver and return the underlying bus.
    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Read the raw `STATUS` register.
    pub fn read_status(&mut self) -> Result<MagnetStatus, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let mut buf = [0u8; 1];
        self.i2c
            .write_read(self.address, &[REG_STATUS], &mut buf)
            .map_err(Error::Bus)?;
        Ok(decode_status(buf[0]))
    }

    /// Read the 12-bit raw angle register (`RAW_ANGLE`, 0..4095).
    pub fn read_raw_angle(&mut self) -> Result<u16, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let mut buf = [0u8; 2];
        self.i2c
            .write_read(self.address, &[REG_RAW_ANGLE_HI], &mut buf)
            .map_err(Error::Bus)?;
        Ok(((u16::from(buf[0] & 0x0F)) << 8) | u16::from(buf[1]))
    }

    /// Read the 12-bit scaled `ANGLE` register (0..4095).
    pub fn read_angle_raw(&mut self) -> Result<u16, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let mut buf = [0u8; 2];
        self.i2c
            .write_read(self.address, &[REG_ANGLE_HI], &mut buf)
            .map_err(Error::Bus)?;
        Ok(((u16::from(buf[0] & 0x0F)) << 8) | u16::from(buf[1]))
    }

    /// Convert a 12-bit raw reading to radians in `[0, 2π)`.
    pub fn raw_to_radians(raw: u16) -> f32 {
        let value = f32::from(raw & 0x0FFF);
        value * (TAU / 4096.0)
    }

    /// Read `RAW_ANGLE` and convert to radians.
    pub fn read_angle_radians(&mut self) -> Result<f32, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let raw = self.read_raw_angle()?;
        Ok(Self::raw_to_radians(raw))
    }

    /// Read status and angle, failing if no magnet is detected or the field is
    /// out of range. Use this for safety-relevant position feedback.
    pub fn read_angle_checked(&mut self) -> Result<f32, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let status = self.read_status()?;
        if !status.magnet_detected {
            return Err(Error::NoMagnet(status));
        }
        if status.magnet_too_strong || status.magnet_too_weak {
            return Err(Error::MagnetOutOfRange(status));
        }
        self.read_angle_radians()
    }

    /// Program the zero position (`ZPOS`) register with a 12-bit value.
    /// Most modules require writing ZPOS and MPOS or using the programming
    /// sequence documented in the datasheet (burn commands) for permanent zeroing.
    pub fn write_zero_position(&mut self, raw: u16) -> Result<(), Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let raw = raw & 0x0FFF;
        let hi = (raw >> 8) as u8;
        let lo = (raw & 0xFF) as u8;
        self.i2c
            .write(self.address, &[REG_ZPOS_HI, hi, lo])
            .map_err(Error::Bus)
    }

    /// Program the maximum position (`MPOS`) register with a 12-bit value.
    pub fn write_max_position(&mut self, raw: u16) -> Result<(), Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let raw = raw & 0x0FFF;
        let hi = (raw >> 8) as u8;
        let lo = (raw & 0xFF) as u8;
        self.i2c
            .write(self.address, &[REG_MPOS_HI, hi, lo])
            .map_err(Error::Bus)
    }
}

fn decode_status(raw: u8) -> MagnetStatus {
    MagnetStatus {
        magnet_too_strong: raw & (1 << 5) != 0,
        magnet_too_weak: raw & (1 << 4) != 0,
        magnet_detected: raw & (1 << 3) != 0,
        raw,
    }
}

#[cfg(feature = "async")]
impl<I2C> As5600<I2C>
where
    I2C: embedded_hal_async::i2c::I2c,
{
    /// Async variant of [`Self::read_status`] using `embedded-hal-async`.
    pub async fn read_status_async(&mut self) -> Result<MagnetStatus, Error<I2C::Error>> {
        let mut buf = [0u8; 1];
        self.i2c
            .write_read(self.address, &[REG_STATUS], &mut buf)
            .await
            .map_err(Error::Bus)?;
        Ok(decode_status(buf[0]))
    }

    /// Async variant of [`Self::read_raw_angle`].
    pub async fn read_raw_angle_async(&mut self) -> Result<u16, Error<I2C::Error>> {
        let mut buf = [0u8; 2];
        self.i2c
            .write_read(self.address, &[REG_RAW_ANGLE_HI], &mut buf)
            .await
            .map_err(Error::Bus)?;
        Ok(((u16::from(buf[0] & 0x0F)) << 8) | u16::from(buf[1]))
    }

    /// Async checked angle read (status check + raw angle + radians conversion).
    pub async fn read_angle_checked_async(&mut self) -> Result<f32, Error<I2C::Error>> {
        let status = self.read_status_async().await?;
        if !status.magnet_detected {
            return Err(Error::NoMagnet(status));
        }
        if status.magnet_too_strong || status.magnet_too_weak {
            return Err(Error::MagnetOutOfRange(status));
        }
        let raw = self.read_raw_angle_async().await?;
        Ok(Self::raw_to_radians(raw))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal::i2c::{ErrorKind, ErrorType, Operation};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct MockError;

    impl embedded_hal::i2c::Error for MockError {
        fn kind(&self) -> ErrorKind {
            ErrorKind::Other
        }
    }

    /// Tiny register bank mock implementing blocking `I2c`.
    struct MockI2c {
        registers: [u8; 16],
        fail: bool,
        last_write: Option<(u8, Vec<u8>)>,
        last_address: Option<u8>,
    }

    impl MockI2c {
        fn with_regs(regs: &[(u8, u8)]) -> Self {
            let mut registers = [0u8; 16];
            for &(addr, val) in regs {
                registers[(addr as usize) % registers.len()] = val;
            }
            Self {
                registers,
                fail: false,
                last_write: None,
                last_address: None,
            }
        }
    }

    impl ErrorType for MockI2c {
        type Error = MockError;
    }

    impl I2c for MockI2c {
        fn read(&mut self, address: u8, read: &mut [u8]) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            self.last_address = Some(address);
            read.fill(0);
            Ok(())
        }

        fn write(&mut self, address: u8, write: &[u8]) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            self.last_address = Some(address);
            self.last_write = Some((address, write.to_vec()));
            if write.len() >= 3 {
                let reg = (write[0] as usize) % self.registers.len();
                self.registers[reg] = write[1];
                self.registers[(reg + 1) % self.registers.len()] = write[2];
            }
            Ok(())
        }

        fn write_read(
            &mut self,
            address: u8,
            write: &[u8],
            read: &mut [u8],
        ) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            self.last_address = Some(address);
            let reg = *write.first().ok_or(MockError)? as usize % self.registers.len();
            for (i, slot) in read.iter_mut().enumerate() {
                *slot = self.registers[(reg + i) % self.registers.len()];
            }
            Ok(())
        }

        fn transaction(
            &mut self,
            address: u8,
            operations: &mut [Operation<'_>],
        ) -> Result<(), Self::Error> {
            for op in operations {
                match op {
                    Operation::Read(buf) => self.read(address, buf)?,
                    Operation::Write(buf) => self.write(address, buf)?,
                }
            }
            Ok(())
        }
    }

    fn driver(regs: &[(u8, u8)]) -> As5600<MockI2c> {
        As5600::new(MockI2c::with_regs(regs))
    }

    #[test]
    fn decodes_raw_angle_big_endian_12_bit() {
        let mut d = driver(&[(REG_RAW_ANGLE_HI, 0x0A), (REG_RAW_ANGLE_HI + 1, 0xBC)]);
        assert_eq!(d.read_raw_angle().unwrap(), 0x0ABC);
        let rad = d.read_angle_radians().unwrap();
        assert!((rad - 0x0ABC as f32 * TAU / 4096.0).abs() < 1e-6);
    }

    #[test]
    fn masks_upper_nibble_of_high_byte() {
        let mut d = driver(&[(REG_RAW_ANGLE_HI, 0xFF), (REG_RAW_ANGLE_HI + 1, 0x01)]);
        assert_eq!(d.read_raw_angle().unwrap(), 0x0F01);
    }

    #[test]
    fn raw_to_radians_boundaries() {
        assert!((As5600::<()>::raw_to_radians(0) - 0.0).abs() < 1e-6);
        assert!((As5600::<()>::raw_to_radians(2048) - core::f32::consts::PI).abs() < 1e-5);
        assert!((As5600::<()>::raw_to_radians(4095) - 4095.0 * TAU / 4096.0).abs() < 1e-5);
        // Upper bits ignored.
        assert_eq!(
            As5600::<()>::raw_to_radians(0xF000 | 123),
            As5600::<()>::raw_to_radians(123)
        );
    }

    #[test]
    fn status_decoding() {
        let mut d = driver(&[(REG_STATUS, 0b0010_1000)]);
        let s = d.read_status().unwrap();
        assert!(s.magnet_detected && s.magnet_too_strong && !s.magnet_too_weak);

        let mut d = driver(&[(REG_STATUS, 0b0001_0000)]);
        let s = d.read_status().unwrap();
        assert!(!s.magnet_detected && !s.magnet_too_strong && s.magnet_too_weak);

        let mut d = driver(&[(REG_STATUS, 0b0000_1000)]);
        let s = d.read_status().unwrap();
        assert!(s.magnet_detected && !s.magnet_too_strong && !s.magnet_too_weak);
    }

    #[test]
    fn checked_angle_errors_on_no_magnet_or_out_of_range() {
        let mut d = driver(&[(REG_STATUS, 0x00)]);
        assert!(matches!(d.read_angle_checked(), Err(Error::NoMagnet(_))));

        let mut d = driver(&[(REG_STATUS, 0b0010_1000)]);
        assert!(matches!(
            d.read_angle_checked(),
            Err(Error::MagnetOutOfRange(_))
        ));

        let mut d = driver(&[
            (REG_STATUS, 0b0000_1000),
            (REG_RAW_ANGLE_HI, 0x04),
            (REG_RAW_ANGLE_HI + 1, 0x00),
        ]);
        let a = d.read_angle_checked().unwrap();
        assert!((a - core::f32::consts::FRAC_PI_2).abs() < 1e-5, "a={a}");
    }

    #[test]
    fn write_zero_and_max_position_emit_expected_bytes() {
        let mut d = driver(&[]);
        d.write_zero_position(0x0ABC).unwrap();
        let (addr, bytes) = d.release().last_write.unwrap();
        assert_eq!(addr, ADDRESS);
        assert_eq!(bytes, vec![REG_ZPOS_HI, 0x0A, 0xBC]);

        let mut d = driver(&[]);
        d.write_max_position(0x0123).unwrap();
        let (addr, bytes) = d.release().last_write.unwrap();
        assert_eq!(addr, ADDRESS);
        assert_eq!(bytes, vec![REG_MPOS_HI, 0x01, 0x23]);
    }

    #[test]
    fn custom_address_is_used() {
        let mut d = As5600::with_address(MockI2c::with_regs(&[(REG_RAW_ANGLE_HI, 0x00)]), 0x40);
        d.read_raw_angle().unwrap();
        let mock = d.release();
        assert_eq!(mock.last_address, Some(0x40));
    }

    #[test]
    fn bus_errors_propagate() {
        let mut mock = MockI2c::with_regs(&[]);
        mock.fail = true;
        let mut d = As5600::new(mock);
        assert!(matches!(d.read_raw_angle(), Err(Error::Bus(MockError))));
        assert!(matches!(d.read_status(), Err(Error::Bus(MockError))));
        assert!(matches!(
            d.write_zero_position(0),
            Err(Error::Bus(MockError))
        ));
    }
}

#[cfg(all(test, feature = "async"))]
mod async_tests {
    use super::*;
    use core::future::Future;
    use core::task::{Context, Poll};

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = std::boxed::Box::pin(future);
        let waker = std::task::Waker::noop();
        let mut cx = Context::from_waker(waker);
        loop {
            match future.as_mut().poll(&mut cx) {
                Poll::Ready(v) => return v,
                Poll::Pending => std::thread::yield_now(),
            }
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct AsyncErr;

    impl embedded_hal_async::i2c::Error for AsyncErr {
        fn kind(&self) -> embedded_hal_async::i2c::ErrorKind {
            embedded_hal_async::i2c::ErrorKind::Other
        }
    }

    struct AsyncMock {
        regs: [u8; 16],
    }

    impl embedded_hal_async::i2c::ErrorType for AsyncMock {
        type Error = AsyncErr;
    }

    impl embedded_hal_async::i2c::I2c for AsyncMock {
        async fn transaction(
            &mut self,
            _address: u8,
            operations: &mut [embedded_hal_async::i2c::Operation<'_>],
        ) -> Result<(), Self::Error> {
            let mut reg = 0usize;
            for op in operations {
                match op {
                    embedded_hal_async::i2c::Operation::Write(bytes) => {
                        if let Some(&r) = bytes.first() {
                            reg = usize::from(r) % self.regs.len();
                        }
                    }
                    embedded_hal_async::i2c::Operation::Read(buf) => {
                        for (i, slot) in buf.iter_mut().enumerate() {
                            *slot = self.regs[(reg + i) % self.regs.len()];
                        }
                    }
                }
            }
            Ok(())
        }
    }

    #[test]
    fn async_angle_and_status_paths() {
        let mut regs = [0u8; 16];
        regs[REG_STATUS as usize] = 0b0000_1000;
        regs[REG_RAW_ANGLE_HI as usize] = 0x04;
        regs[REG_RAW_ANGLE_HI as usize + 1] = 0x00;
        let mut driver = As5600::new(AsyncMock { regs });
        let status = block_on(driver.read_status_async()).unwrap();
        assert!(status.magnet_detected);
        assert_eq!(block_on(driver.read_raw_angle_async()).unwrap(), 0x0400);
        let angle = block_on(driver.read_angle_checked_async()).unwrap();
        assert!((angle - core::f32::consts::FRAC_PI_2).abs() < 1e-5);

        let mut bad = As5600::new(AsyncMock { regs: [0u8; 16] });
        assert!(matches!(
            block_on(bad.read_angle_checked_async()),
            Err(Error::NoMagnet(_))
        ));
    }
}
