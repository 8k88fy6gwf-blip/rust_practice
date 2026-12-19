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

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod as5600;
pub mod icm42688;
pub mod mpu6050;
