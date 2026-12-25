//! Project 41: C FFI Safe Wrapper & Polyglot Native Extension

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::panic::{catch_unwind, AssertUnwindSafe, UnwindSafe};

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
    catch_unwind(f).unwrap_or(CStatus::Panic)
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
    guard_ffi(AssertUnwindSafe(|| {
        if a.is_null() || b.is_null() || out.is_null() {
            return CStatus::NullPtr;
        }
        let pa = *a;
        let pb = *b;
        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        *out = (dx * dx + dy * dy).sqrt();
        CStatus::Ok
    }))
}

/// Validates a NUL-terminated UTF-8 C string and writes its byte length to `out_len`.
///
/// # Safety
/// Non-null `name` must be a valid NUL-terminated C string; non-null `out_len` must be writable.
#[no_mangle]
pub unsafe extern "C" fn c_greeting_len(name: *const c_char, out_len: *mut usize) -> CStatus {
    guard_ffi(AssertUnwindSafe(|| {
        if name.is_null() || out_len.is_null() {
            return CStatus::NullPtr;
        }
        match CStr::from_ptr(name).to_str() {
            Ok(s) => {
                *out_len = s.len();
                CStatus::Ok
            }
            Err(_) => CStatus::InvalidUtf8,
        }
    }))
}

/// Safe Rust wrapper around `c_point_distance`.
pub fn point_distance(a: CPoint, b: CPoint) -> f64 {
    let mut out = 0.0_f64;
    let status = unsafe { c_point_distance(&a, &b, &mut out) };
    assert_eq!(status, CStatus::Ok);
    out
}

/// Safe Rust wrapper around `c_greeting_len`.
pub fn greeting_len(name: &str) -> Result<usize, CStatus> {
    let cstr = CString::new(name).map_err(|_| CStatus::InvalidUtf8)?;
    let mut len = 0_usize;
    let status = unsafe { c_greeting_len(cstr.as_ptr(), &mut len) };
    if status == CStatus::Ok {
        Ok(len)
    } else {
        Err(status)
    }
}
