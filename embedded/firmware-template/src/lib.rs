//! `no_std` robot firmware core template.
//!
//! This crate keeps the safety-critical, hardware-independent parts of a rover
//! firmware in a `no_std` library that can be unit-tested on host and linked
//! into a real firmware binary (Embassy/RTIC/HAL) on Cortex-M/RISC-V:
//!
//! - [`protocol`] — COBS + CRC16 binary framing with streaming parser, fixed
//!   buffers, messages for setpoint/heartbeat/odometry/fault/arm/disarm.
//! - [`app`] — armed/disarmed/fault state machine, command lease timeout,
//!   clamping, acceleration slew limiting, e-stop latch, safe zero command.
//! - [`board`] — generic PWM/motor abstraction over `embedded-hal::pwm::SetDutyCycle`.
//! - [`control`] — fixed-size wheel controller using the `no_std` `embedded_sim`
//!   kinematics/PID core (body twist -> wheel targets -> duty + odometry integration).
//!
//! Real board wiring (`#![no_std] #![no_main]`, clocks, pins, HAL, timers) lives
//! outside this library; see `README.md` for a complete Embassy-style main and
//! target-check instructions.

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod app;
pub mod board;
pub mod control;
pub mod protocol;
