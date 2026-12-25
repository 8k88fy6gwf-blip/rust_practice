#[test]
fn karatsuba_matches_u128_and_zero_cases() {
    assert_eq!(mul_decimal_str("0", "123456789012345678901234567890"), "0");
    let a = 123_456_789_012_345_678u128;
    let b = 987_654_321_098_765_432u128;
    assert_eq!(mul_decimal_str(&a.to_string(), &b.to_string()), (a * b).to_string());
}

#[test]
fn karatsuba_large_recursive_case_powers_of_ten() {
    // 10^100 * 10^100 = 10^200 (forces multiple Karatsuba recursion levels)
    let a = format!("1{}", "0".repeat(100));
    let expected = format!("1{}", "0".repeat(200));
    assert_eq!(mul_decimal_str(&a, &a), expected);
}

#[test]
fn karatsuba_repunit_identity() {
    // (10^100 - 1) * (10^100 + 1) = 10^200 - 1
    let a = "9".repeat(100);
    let b = format!("1{}1", "0".repeat(99));
    let expected = "9".repeat(200);
    assert_eq!(mul_decimal_str(&a, &b), expected);
}
