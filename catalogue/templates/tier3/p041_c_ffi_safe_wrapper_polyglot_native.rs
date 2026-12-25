//! Project 41: C FFI Safe Wrapper & Polyglot Native Extension
//!
//! Expose `#[repr(C)]` types, panic-guarded `extern "C"` entry points with
//! `CStr` validation, and idiomatic safe Rust wrappers.

use std::ffi::CStr;
use std::os::raw::c_char;
use std::panic::UnwindSafe;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CStatus {
    Ok = 0,
    NullPtr = 1,
    InvalidUtf8 = 2,
    Panic = 3,
}

/// Runs `f` across an FFI boundary, converting any panic into `CStatus::Panic`.
pub fn guard_ffi<F: FnOnce() -> CStatus + UnwindSafe>(f: F) -> CStatus {
    let _ = f;
    todo!("implement panic guard using std::panic::catch_unwind")
}

/// Computes Euclidean distance between two C points and writes the result to `out`.
///
/// # Safety
/// Non-null `a`, `b`, and `out` must point to valid, aligned memory.
#[no_mangle]
pub unsafe extern "C" fn c_point_distance(
    a: *const CPoint,
    b: *const CPoint,
    out: *mut f64,
) -> CStatus {
    let _ = (a, b, out);
    todo!("validate pointers and compute distance under guard_ffi")
}

/// Validates a NUL-terminated UTF-8 C string and writes its byte length to `out_len`.
///
/// # Safety
/// Non-null `name` must be a valid NUL-terminated C string; non-null `out_len` must be writable.
#[no_mangle]
pub unsafe extern "C" fn c_greeting_len(name: *const c_char, out_len: *mut usize) -> CStatus {
    let _ = (name, out_len);
    let _ = CStr::from_bytes_with_nul;
    todo!("validate CStr as UTF-8 and write length under guard_ffi")
}

/// Safe Rust wrapper around `c_point_distance`.
pub fn point_distance(a: CPoint, b: CPoint) -> f64 {
    let _ = (a, b);
    todo!("call c_point_distance safely")
}

/// Safe Rust wrapper around `c_greeting_len`.
pub fn greeting_len(name: &str) -> Result<usize, CStatus> {
    let _ = name;
    todo!("convert &str to CString and call c_greeting_len safely")
}
