//! MPU6050 6-axis IMU (accelerometer + gyroscope) I2C driver.
//!
//! Register subset (datasheet):
//! - `WHO_AM_I` 0x75 (default 0x68; some MPU6500-compatible parts read 0x70)
//! - `PWR_MGMT_1` 0x6B (sleep bit 6; write 0x00 to wake)
//! - `CONFIG` 0x1A (DLPF config)
//! - `GYRO_CONFIG` 0x1B / `ACCEL_CONFIG` 0x1C (full-scale bits)
//! - `ACCEL_XOUT_H` 0x3B: 14-byte burst = accel X/Y/Z, temp, gyro X/Y/Z (big-endian i16)
//!
//! Default full-scale here: accel ±2 g (16384 LSB/g), gyro ±250 °/s (131 LSB/(°/s)),
//! temperature `raw / 340.0 + 36.53` °C (datasheet formula). Check clone/module
//! quirks (some MPU6050 modules need a wake delay after init).

use embedded_hal::i2c::I2c;

pub const ADDRESS_DEFAULT: u8 = 0x68;
const EXPECTED_IDS: [u8; 2] = [0x68, 0x70];

const REG_CONFIG: u8 = 0x1A;
const REG_GYRO_CONFIG: u8 = 0x1B;
const REG_ACCEL_CONFIG: u8 = 0x1C;
const REG_ACCEL_XOUT_H: u8 = 0x3B;
const REG_PWR_MGMT_1: u8 = 0x6B;
const REG_WHO_AM_I: u8 = 0x75;

/// Raw 6-axis sample plus temperature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RawImu {
    pub accel: [i16; 3],
    pub temperature_raw: i16,
    pub gyro: [i16; 3],
}

/// Scaled measurement in g, °/s, and °C for the default ranges.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScaledImu {
    pub accel_g: [f32; 3],
    pub gyro_dps: [f32; 3],
    pub temperature_c: f32,
}

/// Driver errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    Bus(E),
    InvalidChipId(u8),
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Bus(e) => write!(f, "MPU6050 I2C bus error: {e:?}"),
            Error::InvalidChipId(id) => write!(f, "MPU6050 invalid WHO_AM_I: {id:#04x}"),
        }
    }
}

/// MPU6050 driver generic over any blocking `embedded-hal` I2C bus.
#[derive(Debug)]
pub struct Mpu6050<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C> Mpu6050<I2C> {
    pub fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            address: ADDRESS_DEFAULT,
        }
    }

    pub fn with_address(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    pub fn release(self) -> I2C {
        self.i2c
    }

    /// Read `WHO_AM_I`.
    pub fn read_chip_id(&mut self) -> Result<u8, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let mut buf = [0u8; 1];
        self.i2c
            .write_read(self.address, &[REG_WHO_AM_I], &mut buf)
            .map_err(Error::Bus)?;
        Ok(buf[0])
    }

    /// Wake the device with default ±2 g / ±250 °/s ranges and DLPF setting
    /// (`CONFIG = 0x03`, ~44 Hz accel / 42 Hz gyro bandwidth), verifying chip ID.
    pub fn init(&mut self) -> Result<(), Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let id = self.read_chip_id()?;
        if !EXPECTED_IDS.contains(&id) {
            return Err(Error::InvalidChipId(id));
        }
        self.i2c
            .write(self.address, &[REG_PWR_MGMT_1, 0x00])
            .map_err(Error::Bus)?;
        self.i2c
            .write(self.address, &[REG_CONFIG, 0x03])
            .map_err(Error::Bus)?;
        self.i2c
            .write(self.address, &[REG_GYRO_CONFIG, 0x00])
            .map_err(Error::Bus)?;
        self.i2c
            .write(self.address, &[REG_ACCEL_CONFIG, 0x00])
            .map_err(Error::Bus)?;
        Ok(())
    }

    /// Burst-read accel, temperature, and gyro (14 bytes, big-endian signed i16).
    pub fn read_raw(&mut self) -> Result<RawImu, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let mut buf = [0u8; 14];
        self.i2c
            .write_read(self.address, &[REG_ACCEL_XOUT_H], &mut buf)
            .map_err(Error::Bus)?;
        let be = |i: usize| i16::from_be_bytes([buf[i], buf[i + 1]]);
        Ok(RawImu {
            accel: [be(0), be(2), be(4)],
            temperature_raw: be(6),
            gyro: [be(8), be(10), be(12)],
        })
    }

    /// Read and scale for default ranges: ±2 g, ±250 °/s, datasheet temp formula.
    pub fn read_scaled(&mut self) -> Result<ScaledImu, Error<I2C::Error>>
    where
        I2C: I2c,
    {
        let raw = self.read_raw()?;
        Ok(Self::scale(&raw))
    }

    /// Convert raw counts using the default ±2 g / ±250 °/s sensitivities.
    pub fn scale(raw: &RawImu) -> ScaledImu {
        ScaledImu {
            accel_g: [
                f32::from(raw.accel[0]) / 16384.0,
                f32::from(raw.accel[1]) / 16384.0,
                f32::from(raw.accel[2]) / 16384.0,
            ],
            gyro_dps: [
                f32::from(raw.gyro[0]) / 131.0,
                f32::from(raw.gyro[1]) / 131.0,
                f32::from(raw.gyro[2]) / 131.0,
            ],
            temperature_c: f32::from(raw.temperature_raw) / 340.0 + 36.53,
        }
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

    struct MockI2c {
        regs: [u8; 128],
        writes: Vec<(u8, Vec<u8>)>,
        fail: bool,
    }

    impl MockI2c {
        fn new() -> Self {
            let mut regs = [0u8; 128];
            regs[REG_WHO_AM_I as usize] = 0x68;
            Self {
                regs,
                writes: Vec::new(),
                fail: false,
            }
        }
    }

    impl ErrorType for MockI2c {
        type Error = MockError;
    }

    impl I2c for MockI2c {
        fn read(&mut self, _address: u8, read: &mut [u8]) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            read.fill(0);
            Ok(())
        }

        fn write(&mut self, address: u8, write: &[u8]) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            self.writes.push((address, write.to_vec()));
            if write.len() >= 2 {
                self.regs[write[0] as usize] = write[1];
            }
            Ok(())
        }

        fn write_read(
            &mut self,
            _address: u8,
            write: &[u8],
            read: &mut [u8],
        ) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            let reg = *write.first().ok_or(MockError)? as usize;
            for (i, slot) in read.iter_mut().enumerate() {
                *slot = self.regs[(reg + i) & 0x7F];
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

    #[test]
    fn chip_id_and_init_sequence() {
        let mut d = Mpu6050::new(MockI2c::new());
        assert_eq!(d.read_chip_id().unwrap(), 0x68);
        d.init().unwrap();
        let mock = d.release();
        let wrote: Vec<Vec<u8>> = mock.writes.into_iter().map(|(_, w)| w).collect();
        assert_eq!(
            wrote,
            vec![
                vec![REG_PWR_MGMT_1, 0x00],
                vec![REG_CONFIG, 0x03],
                vec![REG_GYRO_CONFIG, 0x00],
                vec![REG_ACCEL_CONFIG, 0x00],
            ]
        );
    }

    #[test]
    fn rejects_bad_chip_id() {
        let mut mock = MockI2c::new();
        mock.regs[REG_WHO_AM_I as usize] = 0x00;
        let mut d = Mpu6050::new(mock);
        assert_eq!(d.init(), Err(Error::InvalidChipId(0x00)));
        assert!(d.release().writes.is_empty());
    }

    #[test]
    fn burst_parse_signed_big_endian_and_scale() {
        let mut mock = MockI2c::new();
        // accel = [16384 (1g), -16384 (-1g), 8192 (0.5g)]
        let accel = [0x40, 0x00, 0xC0, 0x00, 0x20, 0x00];
        let temp = [0x00, 0x00]; // 0 raw -> 36.53 C
                                 // gyro = [131 (1 dps), -262 (-2 dps), 0]
        let gyro = [0x00, 0x83, 0xFE, 0xFA, 0x00, 0x00];
        mock.regs[0x3B..0x3B + 6].copy_from_slice(&accel);
        mock.regs[0x3B + 6..0x3B + 8].copy_from_slice(&temp);
        mock.regs[0x3B + 8..0x3B + 14].copy_from_slice(&gyro);

        let mut d = Mpu6050::new(mock);
        let raw = d.read_raw().unwrap();
        assert_eq!(raw.accel, [16384, -16384, 8192]);
        assert_eq!(raw.temperature_raw, 0);
        assert_eq!(raw.gyro, [131, -262, 0]);

        let scaled = Mpu6050::<MockI2c>::scale(&raw);
        assert!((scaled.accel_g[0] - 1.0).abs() < 1e-5);
        assert!((scaled.accel_g[1] + 1.0).abs() < 1e-5);
        assert!((scaled.accel_g[2] - 0.5).abs() < 1e-5);
        assert!((scaled.gyro_dps[0] - 1.0).abs() < 1e-4);
        assert!((scaled.gyro_dps[1] + 2.0).abs() < 1e-4);
        assert!((scaled.temperature_c - 36.53).abs() < 1e-4);
    }

    #[test]
    fn temperature_formula() {
        let raw = RawImu {
            temperature_raw: 3400,
            ..RawImu::default()
        };
        let s = Mpu6050::<MockI2c>::scale(&raw);
        assert!((s.temperature_c - 46.53).abs() < 1e-4);
        let raw = RawImu {
            temperature_raw: -3400,
            ..RawImu::default()
        };
        let s = Mpu6050::<MockI2c>::scale(&raw);
        assert!((s.temperature_c - 26.53).abs() < 1e-4);
    }

    #[test]
    fn bus_errors_propagate_and_custom_address_used() {
        let mut mock = MockI2c::new();
        mock.fail = true;
        let mut d = Mpu6050::new(mock);
        assert!(matches!(d.read_chip_id(), Err(Error::Bus(MockError))));
        assert!(matches!(d.read_raw(), Err(Error::Bus(MockError))));

        let mut d = Mpu6050::with_address(MockI2c::new(), 0x69);
        d.init().unwrap();
        let mock = d.release();
        assert!(mock.writes.iter().all(|(addr, _)| *addr == 0x69));
    }
}
