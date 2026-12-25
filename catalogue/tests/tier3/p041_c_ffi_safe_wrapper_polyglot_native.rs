#[test]
fn point_distance_computes_euclidean_norm() {
    let a = CPoint { x: 1.0, y: 2.0 };
    let b = CPoint { x: 4.0, y: 6.0 };
    let d = point_distance(a, b);
    assert!((d - 5.0).abs() < 1e-12);
}

#[test]
fn c_abi_rejects_null_pointers() {
    let p = CPoint { x: 0.0, y: 0.0 };
    let mut out = 0.0;
    unsafe {
        assert_eq!(c_point_distance(std::ptr::null(), &p, &mut out), CStatus::NullPtr);
        assert_eq!(c_point_distance(&p, std::ptr::null(), &mut out), CStatus::NullPtr);
        assert_eq!(c_point_distance(&p, &p, std::ptr::null_mut()), CStatus::NullPtr);
        assert_eq!(c_greeting_len(std::ptr::null(), &mut 0), CStatus::NullPtr);
    }
}

#[test]
fn greeting_len_validates_utf8_and_nul() {
    assert_eq!(greeting_len("hello"), Ok(5));
    assert_eq!(greeting_len("héllo"), Ok(6));
    assert_eq!(greeting_len("a\0b"), Err(CStatus::InvalidUtf8));

    let bad = [0xFF_u8 as std::os::raw::c_char, 0];
    let mut len = 0;
    let status = unsafe { c_greeting_len(bad.as_ptr(), &mut len) };
    assert_eq!(status, CStatus::InvalidUtf8);
}

#[test]
fn guard_ffi_catches_panics() {
    let status = guard_ffi(|| {
        panic!("boom inside ffi");
    });
    assert_eq!(status, CStatus::Panic);
    assert_eq!(guard_ffi(|| CStatus::Ok), CStatus::Ok);
}
