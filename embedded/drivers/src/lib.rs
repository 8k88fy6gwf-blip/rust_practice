//! Generic, `no_std` sensor drivers built on `embedded-hal` traits.
//!
//! Drivers are generic over the bus trait (e.g., `I2c`) so they work on any
//! MCU HAL (STM32, RP2040, ESP32, nRF, …) and can be unit-tested on host with
//! mock buses.
//!
//! Included drivers:
//! - [`as5600`] — AS5600 magnetic rotary encoder (I2C, 12-bit angle + status).
//! - [`mpu6050`] — MPU6050 accelerometer + gyroscope (I2C, burst read + scaling).
//! - [`icm42688`] — ICM-42688-P accelerometer + gyroscope (SPI, burst read + scaling).
//! - [`vl53l0x`] — VL53L0X ToF ranging sensor (I2C register helper + model-ID check).
//! - [`tmc2209`] — TMC2209 stepper driver UART register interface (CRC8 frames).

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod as5600;
pub mod icm42688;
pub mod mpu6050;
pub mod tmc2209;
pub mod vl53l0x;
