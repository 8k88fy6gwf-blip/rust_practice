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
//! - [`arm`] — 2-link analytic FK/IK/Jacobian and 3-link damped least-squares IK.
//! - [`noise`] — deterministic RNG, Gaussian noise, noisy encoder and IMU models.
//! - [`ekf`] — 3-state `[x, y, theta]` pose EKF.
//! - [`math`] — `std`/`libm` float shim for `no_std` builds.
//! - Host modules (`std` feature): [`robot`] (closed-loop diff-drive simulation),
//!   [`planning`] (grid A* + RRT), [`particle_filter`] (MCL with range landmarks).

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

pub mod arm;
pub mod ekf;
pub mod filters;
pub mod kinematics;
pub mod math;
pub mod noise;
pub mod odometry;
pub mod pid;
pub mod profile;
pub mod pure_pursuit;
pub mod transform;

// Host-side modules use dynamic vectors for trajectories/particles/grids.
#[cfg(feature = "std")]
pub mod particle_filter;
#[cfg(feature = "std")]
pub mod planning;
#[cfg(feature = "std")]
pub mod robot;
