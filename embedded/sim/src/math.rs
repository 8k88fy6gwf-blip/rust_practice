//! Float math shim: uses `std`/`core` float methods with the default `std`
//! feature, or the `libm` crate for `no_std` targets when the `libm` feature is
//! enabled.
//!
//! Firmware targets should enable `default-features = false, features = ["libm"]`.

#![allow(clippy::excessive_precision)]
use core::f32::consts::PI;

#[cfg(feature = "std")]
mod imp {
    pub fn sin(x: f32) -> f32 {
        x.sin()
    }
    pub fn cos(x: f32) -> f32 {
        x.cos()
    }
    pub fn tan(x: f32) -> f32 {
        x.tan()
    }
    pub fn sqrt(x: f32) -> f32 {
        x.sqrt()
    }
    pub fn atan2(y: f32, x: f32) -> f32 {
        y.atan2(x)
    }
    pub fn asin(x: f32) -> f32 {
        x.asin()
    }
    pub fn atan(x: f32) -> f32 {
        x.atan()
    }
    pub fn acos(x: f32) -> f32 {
        x.acos()
    }
    pub fn exp(x: f32) -> f32 {
        x.exp()
    }
    pub fn ln(x: f32) -> f32 {
        x.ln()
    }
    pub fn sin_cos(x: f32) -> (f32, f32) {
        x.sin_cos()
    }
}

#[cfg(all(not(feature = "std"), feature = "libm"))]
mod imp {
    pub fn sin(x: f32) -> f32 {
        libm::sinf(x)
    }
    pub fn cos(x: f32) -> f32 {
        libm::cosf(x)
    }
    pub fn tan(x: f32) -> f32 {
        libm::tanf(x)
    }
    pub fn sqrt(x: f32) -> f32 {
        libm::sqrtf(x)
    }
    pub fn atan2(y: f32, x: f32) -> f32 {
        libm::atan2f(y, x)
    }
    pub fn asin(x: f32) -> f32 {
        libm::asinf(x)
    }
    pub fn atan(x: f32) -> f32 {
        libm::atanf(x)
    }
    pub fn acos(x: f32) -> f32 {
        libm::acosf(x)
    }
    pub fn exp(x: f32) -> f32 {
        libm::expf(x)
    }
    pub fn ln(x: f32) -> f32 {
        libm::logf(x)
    }
    pub fn sin_cos(x: f32) -> (f32, f32) {
        (libm::sinf(x), libm::cosf(x))
    }
}

#[cfg(not(any(feature = "std", feature = "libm")))]
compile_error!("embedded_sim needs either the `std` (default) or `libm` feature");

pub use imp::*;

/// 2π constant.
pub const TAU: f32 = 2.0 * PI;
