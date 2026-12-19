//! Generic, `no_std` sensor drivers built on `embedded-hal` traits.
//!
//! Drivers are generic over the bus trait (e.g., `I2c`) so they work on any
//! MCU HAL (STM32, RP2040, ESP32, nRF, …) and can be unit-tested on host with
//! mock buses.
//!
//! Included drivers:
//! - [`as5600`] — AS5600 magnetic rotary encoder (I2C, 12-bit angle + status).

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod as5600;
