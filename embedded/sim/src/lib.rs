//! Host-side simulation and algorithm lab for the embedded Rust & robotics section.
//!
//! Everything here is safe, allocation-free in the core math (except test code),
//! and written so modules can be ported to `#![no_std]` firmware with minimal
//! changes (see `embedded/05_robotics_in_rust.md`).
//!
//! Modules:
//! - [`pid`] — discrete PID with anti-windup, derivative filtering, output clamping.
//! - [`kinematics`] — differential-drive / Ackermann kinematics, encoder conversion, pose integration.
//! - [`odometry`] — incremental wheel-tick odometry.
//! - [`filters`] — low-pass, moving average, complementary and 1-D Kalman filters.
//! - [`transform`] — `Vec3`, unit quaternions, Euler conversion, slerp, angle wrapping.
//! - [`profile`] — trapezoidal/triangular velocity profiles.
//! - [`pure_pursuit`] — lookahead path selection and curvature command.
//! - [`robot`] — closed-loop differential-drive simulation with wheel PIDs and path following.

#![forbid(unsafe_code)]

pub mod filters;
pub mod kinematics;
pub mod odometry;
pub mod pid;
pub mod profile;
pub mod pure_pursuit;
pub mod robot;
pub mod transform;
