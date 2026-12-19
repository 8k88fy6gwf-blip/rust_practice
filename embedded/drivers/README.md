# `robot_drivers` — Generic no_std Drivers

A small `no_std` driver crate built on `embedded-hal` 1.0 traits. Drivers are generic over the bus (I2C/SPI) so they work on any HAL and are unit-tested on host with mock buses.

## Included drivers

### `as5600` — AS5600 magnetic rotary encoder (I2C)

```rust
use robot_drivers::as5600::As5600;

let mut enc = As5600::new(i2c);                    // address 0x36
let status = enc.read_status()?;                    // magnet detected/too strong/weak
let raw = enc.read_raw_angle()?;                    // 0..4095 (12-bit)
let angle_rad = enc.read_angle_checked()?;          // errors if no magnet / bad air gap
enc.write_zero_position(0x0000)?;                   // program ZPOS register
```

Features:
- Fixed 12-bit big-endian parsing (`RAW_ANGLE`, `ANGLE`), masking the upper nibble.
- `MagnetStatus` decoding (`MH` too strong, `ML` too weak, `MD` detected).
- `read_angle_checked` for safety-relevant feedback (rejects no-magnet/out-of-range).
- `write_zero_position` / `write_max_position` register writes.
- No allocation, `#![forbid(unsafe_code)]`, typed `Error<E>` preserving bus errors.

Check the exact AS5600 variant/module wiring (pull-ups, magnet air gap, optional clock stretching) and the datasheet for permanent programming (burn) commands — writing ZPOS/MPOS registers is volatile unless burned per datasheet.

### `mpu6050` — MPU6050 accelerometer + gyroscope (I2C)

```rust
use robot_drivers::mpu6050::Mpu6050;

let mut imu = Mpu6050::new(i2c);
imu.init()?;                          // checks WHO_AM_I, wakes, sets DLPF/±2g/±250dps
let raw = imu.read_raw()?;            // 14-byte accel/temp/gyro burst
let scaled = imu.read_scaled()?;      // g, °/s, °C (datasheet sensitivities)
```

### `icm42688` — ICM-42688-P accelerometer + gyroscope (SPI)

```rust
use robot_drivers::icm42688::Icm42688;

let mut imu = Icm42688::new(spi_device);
imu.init()?;                          // WHO_AM_I = 0x47, select bank 0
imu.set_power_mode(0x0F)?;            // accel+gyro low-noise (check datasheet)
let scaled = imu.read_scaled()?;      // 12-byte burst; ±16g / ±2000dps scaling
```

Always verify configuration bitfields and sensitivity values against the exact sensor variant/datasheet revision; burst data is big-endian two's-complement.

## Commands

```bash
cd embedded/drivers
cargo test
cargo clippy --all-targets -- -D warnings
cargo check --target thumbv7em-none-eabihf
```

## Writing your own driver in this crate

1. Define register constants/enums and a `Error<E>` enum (`Bus(E)`, protocol-specific errors).
2. Make the driver generic over `I2c` or `SpiDevice` (+ `DelayNs` if init needs delays).
3. Use fixed arrays for reads/writes; decode endianness/sign/status; validate chip ID.
4. Write mock-bus tests for valid data, bad chip ID, bus errors, malformed values, and boundary conversions (see `src/as5600.rs` tests).
5. Add docs with wiring table, register references, units, calibration and timing caveats.
