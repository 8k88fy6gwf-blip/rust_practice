//! Host-side Rust bridge tutorial project for a ROS 2 / micro-ROS / Zenoh robot.
//!
//! This crate implements the host half of the architecture described in
//! `embedded/05_robotics_in_rust.md` without requiring ROS 2 installed:
//!
//! - [`bridge`] — `HostBridge`: converts ROS-style `/cmd_vel` commands into
//!   framed firmware setpoints (clamped, scaled), consumes telemetry frames into
//!   odometry/fault state, and monitors link liveness.
//! - [`fake`] — `FakeFirmware`: simulated MCU running the real
//!   [`robot_firmware`] protocol/app state machine plus the `embedded_sim`
//!   closed-loop differential-drive robot. Tests exercise the full loop over
//!   in-memory byte streams.
//! - [`transport`] — `UdpLink`: real UDP socket transport for the same byte
//!   frames (swap for serial/CAN/Zenoh in deployment).
//!
//! To connect a real robot, replace the in-memory byte transfer with a serial,
//! CAN, UDP, Zenoh, or micro-ROS transport; the framing/messages and safety
//! logic stay the same. See `README.md` for ROS 2 mapping and node skeletons.

#![forbid(unsafe_code)]

pub mod bridge;
pub mod fake;
pub mod isotp;
pub mod transport;
