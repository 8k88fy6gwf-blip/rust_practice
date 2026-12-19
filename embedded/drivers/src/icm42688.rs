//! ICM-42688-P 6-axis IMU SPI driver (burst reads + basic register helpers).
//!
//! Register and data notes (verify full configuration bits against the TDK
//! datasheet for your variant/board; this driver focuses on safe burst reads):
//! - `WHO_AM_I` 0x75 = 0x47
//! - `PWR_MGMT0` 0x4E, `GYRO_CONFIG0` 0x4F, `ACCEL_CONFIG0` 0x50
//! - Data burst from `ACCEL_DATA_X1` 0x1F: accel X/Y/Z then gyro X/Y/Z,
//!   each 16-bit big-endian two's complement (12 bytes total).
//! - Default range conversion helpers use ±16 g (2048 LSB/g) and
//!   ±2000 °/s (16.4 LSB/(°/s)) per datasheet sensitivity typical values.
//!
//! SPI read bit is `0x80` on the register address; writes clear it. Use
//! `embedded-hal::spi::SpiDevice` so chip-select is handled per transaction.

use embedded_hal::spi::{Operation, SpiDevice};

pub const CHIP_ID: u8 = 0x47;
const REG_BANK_SEL: u8 = 0x76;
const REG_ACCEL_DATA_X1: u8 = 0x1F;
const REG_PWR_MGMT0: u8 = 0x4E;
const REG_GYRO_CONFIG0: u8 = 0x4F;
const REG_ACCEL_CONFIG0: u8 = 0x50;
const REG_WHO_AM_I: u8 = 0x75;
const SPI_READ: u8 = 0x80;

/// Raw 6-axis sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RawImu {
    pub accel: [i16; 3],
    pub gyro: [i16; 3],
}

/// Scaled sample (g and °/s) for ±16 g / ±2000 °/s ranges.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScaledImu {
    pub accel_g: [f32; 3],
    pub gyro_dps: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    Bus(E),
    InvalidChipId(u8),
}

impl<E: core::fmt::Debug> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::Bus(e) => write!(f, "ICM-42688 SPI bus error: {e:?}"),
            Error::InvalidChipId(id) => write!(f, "ICM-42688 invalid WHO_AM_I: {id:#04x}"),
        }
    }
}

/// ICM-42688-P driver generic over an `embedded-hal` `SpiDevice<u8>`.
#[derive(Debug)]
pub struct Icm42688<SPI> {
    spi: SPI,
}

impl<SPI> Icm42688<SPI> {
    pub fn new(spi: SPI) -> Self {
        Self { spi }
    }

    pub fn release(self) -> SPI {
        self.spi
    }
}

impl<SPI, E> Icm42688<SPI>
where
    SPI: SpiDevice<u8, Error = E>,
{
    fn read_reg(&mut self, reg: u8) -> Result<u8, Error<E>> {
        let mut buf = [0u8; 1];
        self.spi
            .transaction(&mut [
                Operation::Write(&[reg | SPI_READ]),
                Operation::Read(&mut buf),
            ])
            .map_err(Error::Bus)?;
        Ok(buf[0])
    }

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), Error<E>> {
        self.spi
            .transaction(&mut [Operation::Write(&[reg & !SPI_READ, value])])
            .map_err(Error::Bus)
    }

    /// Read `WHO_AM_I`.
    pub fn read_chip_id(&mut self) -> Result<u8, Error<E>> {
        self.read_reg(REG_WHO_AM_I)
    }

    /// Verify chip ID and select register bank 0.
    pub fn init(&mut self) -> Result<(), Error<E>> {
        let id = self.read_chip_id()?;
        if id != CHIP_ID {
            return Err(Error::InvalidChipId(id));
        }
        self.write_reg(REG_BANK_SEL, 0x00)?;
        Ok(())
    }

    /// Write `PWR_MGMT0` (e.g., `0x0F` for accel+gyro low-noise mode; check datasheet).
    pub fn set_power_mode(&mut self, value: u8) -> Result<(), Error<E>> {
        self.write_reg(REG_PWR_MGMT0, value)
    }

    /// Write `ACCEL_CONFIG0` / `GYRO_CONFIG0` raw register values.
    pub fn set_config(&mut self, accel_config0: u8, gyro_config0: u8) -> Result<(), Error<E>> {
        self.write_reg(REG_ACCEL_CONFIG0, accel_config0)?;
        self.write_reg(REG_GYRO_CONFIG0, gyro_config0)
    }

    /// Burst-read accel and gyro in one transaction (12 bytes from `0x1F`).
    pub fn read_raw(&mut self) -> Result<RawImu, Error<E>> {
        let mut buf = [0u8; 12];
        self.spi
            .transaction(&mut [
                Operation::Write(&[REG_ACCEL_DATA_X1 | SPI_READ]),
                Operation::Read(&mut buf),
            ])
            .map_err(Error::Bus)?;
        let be = |i: usize| i16::from_be_bytes([buf[i], buf[i + 1]]);
        Ok(RawImu {
            accel: [be(0), be(2), be(4)],
            gyro: [be(6), be(8), be(10)],
        })
    }

    /// Read and scale using ±16 g / ±2000 °/s sensitivity constants.
    pub fn read_scaled(&mut self) -> Result<ScaledImu, Error<E>> {
        let raw = self.read_raw()?;
        Ok(Self::scale(&raw))
    }

    pub fn scale(raw: &RawImu) -> ScaledImu {
        ScaledImu {
            accel_g: [
                f32::from(raw.accel[0]) / 2048.0,
                f32::from(raw.accel[1]) / 2048.0,
                f32::from(raw.accel[2]) / 2048.0,
            ],
            gyro_dps: [
                f32::from(raw.gyro[0]) / 16.4,
                f32::from(raw.gyro[1]) / 16.4,
                f32::from(raw.gyro[2]) / 16.4,
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal::spi::{ErrorKind, ErrorType};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    struct MockError;

    impl embedded_hal::spi::Error for MockError {
        fn kind(&self) -> ErrorKind {
            ErrorKind::Other
        }
    }

    struct MockSpi {
        regs: [u8; 128],
        writes: Vec<(u8, u8)>,
        address: u8,
        fail: bool,
    }

    impl MockSpi {
        fn new() -> Self {
            let mut regs = [0u8; 128];
            regs[REG_WHO_AM_I as usize] = CHIP_ID;
            Self {
                regs,
                writes: Vec::new(),
                address: 0,
                fail: false,
            }
        }
    }

    impl ErrorType for MockSpi {
        type Error = MockError;
    }

    impl SpiDevice<u8> for MockSpi {
        fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Self::Error> {
            if self.fail {
                return Err(MockError);
            }
            for op in operations {
                match op {
                    Operation::Write(bytes) => {
                        if let Some(&b0) = bytes.first() {
                            if bytes.len() == 1 {
                                // Register address phase: remember read/write target.
                                self.address = b0 & !SPI_READ;
                            } else if bytes.len() >= 2 {
                                self.address = b0 & !SPI_READ;
                                self.writes.push((self.address, bytes[1]));
                                self.regs[self.address as usize] = bytes[1];
                            }
                        }
                    }
                    Operation::Read(buf) => {
                        for (i, slot) in buf.iter_mut().enumerate() {
                            *slot = self.regs[(self.address as usize + i) & 0x7F];
                        }
                    }
                    _ => {}
                }
            }
            Ok(())
        }
    }

    #[test]
    fn chip_id_and_init_write_bank() {
        let mut d = Icm42688::new(MockSpi::new());
        assert_eq!(d.read_chip_id().unwrap(), CHIP_ID);
        d.init().unwrap();
        let mock = d.release();
        assert_eq!(mock.writes, vec![(REG_BANK_SEL, 0x00)]);
    }

    #[test]
    fn rejects_bad_chip_id() {
        let mut mock = MockSpi::new();
        mock.regs[REG_WHO_AM_I as usize] = 0x12;
        let mut d = Icm42688::new(mock);
        assert_eq!(d.init(), Err(Error::InvalidChipId(0x12)));
        assert!(d.release().writes.is_empty());
    }

    #[test]
    fn burst_parse_and_scale() {
        let mut mock = MockSpi::new();
        // accel = [2048 (1g), -2048 (-1g), 1024 (0.5g)]
        let accel = [0x08, 0x00, 0xF8, 0x00, 0x04, 0x00];
        // gyro: use 164 = 10 dps, -328 = -20 dps, 0
        let gyro = [0x00, 0xA4, 0xFE, 0xB8, 0x00, 0x00];
        mock.regs[REG_ACCEL_DATA_X1 as usize..REG_ACCEL_DATA_X1 as usize + 6]
            .copy_from_slice(&accel);
        mock.regs[REG_ACCEL_DATA_X1 as usize + 6..REG_ACCEL_DATA_X1 as usize + 12]
            .copy_from_slice(&gyro);

        let mut d = Icm42688::new(mock);
        let raw = d.read_raw().unwrap();
        assert_eq!(raw.accel, [2048, -2048, 1024]);
        assert_eq!(raw.gyro, [164, -328, 0]);
        let s = Icm42688::<MockSpi>::scale(&raw);
        assert!((s.accel_g[0] - 1.0).abs() < 1e-5);
        assert!((s.accel_g[1] + 1.0).abs() < 1e-5);
        assert!((s.accel_g[2] - 0.5).abs() < 1e-5);
        assert!((s.gyro_dps[0] - 10.0).abs() < 1e-3);
        assert!((s.gyro_dps[1] + 20.0).abs() < 1e-3);
    }

    #[test]
    fn config_writes_and_bus_errors() {
        let mut d = Icm42688::new(MockSpi::new());
        d.init().unwrap();
        d.set_power_mode(0x0F).unwrap();
        d.set_config(0x66, 0x06).unwrap();
        let mock = d.release();
        assert_eq!(
            mock.writes,
            vec![
                (REG_BANK_SEL, 0x00),
                (REG_PWR_MGMT0, 0x0F),
                (REG_ACCEL_CONFIG0, 0x66),
                (REG_GYRO_CONFIG0, 0x06),
            ]
        );

        let mut mock = MockSpi::new();
        mock.fail = true;
        let mut d = Icm42688::new(mock);
        assert!(matches!(d.read_chip_id(), Err(Error::Bus(MockError))));
        assert!(matches!(d.read_raw(), Err(Error::Bus(MockError))));
    }
}
