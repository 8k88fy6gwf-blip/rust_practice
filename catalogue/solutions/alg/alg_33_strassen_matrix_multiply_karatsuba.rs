//! ALG-33: Strassen Matrix Multiply & Karatsuba BigInt.
//!
//! Pure-`std` Karatsuba divide-and-conquer multiplication over base-10^9
//! little-endian limb vectors, plus exact schoolbook fallback below threshold.

/// Base for each big-integer limb (`1_000_000_000`).
pub const BASE: u64 = 1_000_000_000;

fn trim(mut v: Vec<u64>) -> Vec<u64> {
    while v.last() == Some(&0) {
        v.pop();
    }
    v
}

fn add_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len + 1);
    let mut carry = 0u64;
    for i in 0..len {
        let sum = a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0) + carry;
        if sum >= BASE {
            out.push(sum - BASE);
            carry = 1;
        } else {
            out.push(sum);
            carry = 0;
        }
    }
    if carry > 0 {
        out.push(carry);
    }
    out
}

/// Compute `a - b` assuming `a >= b`.
fn sub_limbs(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i64;
    for i in 0..a.len() {
        let diff = a[i] as i64 - b.get(i).copied().unwrap_or(0) as i64 - borrow;
        if diff < 0 {
            out.push((diff + BASE as i64) as u64);
            borrow = 1;
        } else {
            out.push(diff as u64);
            borrow = 0;
        }
    }
    trim(out)
}

fn schoolbook_mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let mut out = vec![0u64; a.len() + b.len()];
    for (i, &ai) in a.iter().enumerate() {
        let mut carry = 0u128;
        for (j, &bj) in b.iter().enumerate() {
            let cur = out[i + j] as u128 + ai as u128 * bj as u128 + carry;
            out[i + j] = (cur % BASE as u128) as u64;
            carry = cur / BASE as u128;
        }
        let mut k = i + b.len();
        while carry > 0 {
            let cur = out[k] as u128 + carry;
            out[k] = (cur % BASE as u128) as u64;
            carry = cur / BASE as u128;
            k += 1;
        }
    }
    trim(out)
}

/// Multiply two non-negative big integers represented as little-endian base-`BASE`
/// limb slices using Karatsuba's `O(n^1.585)` recursive algorithm.
pub fn karatsuba_mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    if a.len().min(b.len()) <= 8 {
        return schoolbook_mul(a, b);
    }

    let m = a.len().max(b.len()) / 2;
    let a_lo = &a[..m.min(a.len())];
    let a_hi = if a.len() > m { &a[m..] } else { &[] };
    let b_lo = &b[..m.min(b.len())];
    let b_hi = if b.len() > m { &b[m..] } else { &[] };

    let z0 = karatsuba_mul(a_lo, b_lo);
    let z2 = karatsuba_mul(a_hi, b_hi);
    let a_sum = add_limbs(a_lo, a_hi);
    let b_sum = add_limbs(b_lo, b_hi);
    let z1_raw = karatsuba_mul(&a_sum, &b_sum);
    let z0_plus_z2 = add_limbs(&z0, &z2);
    let z1 = sub_limbs(&z1_raw, &z0_plus_z2);

    // Combine z0 + z1 * BASE^m + z2 * BASE^(2m)
    let total_len = z0.len().max(z1.len() + m).max(z2.len() + 2 * m) + 2;
    let mut out = vec![0u64; total_len];
    for (i, &v) in z0.iter().enumerate() {
        out[i] += v;
    }
    for (i, &v) in z1.iter().enumerate() {
        out[i + m] += v;
    }
    for (i, &v) in z2.iter().enumerate() {
        out[i + 2 * m] += v;
    }

    let mut carry = 0u64;
    for slot in &mut out {
        let cur = *slot + carry;
        *slot = cur % BASE;
        carry = cur / BASE;
    }
    if carry > 0 {
        out.push(carry);
    }
    trim(out)
}

/// Parse a non-negative decimal string into little-endian base-`BASE` limbs.
pub fn parse_decimal(s: &str) -> Vec<u64> {
    let digits = s.trim().trim_start_matches('0');
    if digits.is_empty() {
        return Vec::new();
    }
    let mut limbs = Vec::new();
    let bytes = digits.as_bytes();
    let mut end = bytes.len();
    while end > 0 {
        let start = end.saturating_sub(9);
        let chunk = std::str::from_utf8(&bytes[start..end]).expect("ascii digits");
        limbs.push(chunk.parse::<u64>().expect("valid decimal digits"));
        end = start;
    }
    trim(limbs)
}

/// Format little-endian base-`BASE` limbs as a canonical decimal string.
pub fn format_decimal(limbs: &[u64]) -> String {
    let mut end = limbs.len();
    while end > 0 && limbs[end - 1] == 0 {
        end -= 1;
    }
    if end == 0 {
        return "0".to_string();
    }
    let mut out = limbs[end - 1].to_string();
    for &limb in limbs[..end - 1].iter().rev() {
        out.push_str(&format!("{limb:09}"));
    }
    out
}

/// Convenience helper multiplying two arbitrarily large decimal strings.
pub fn mul_decimal_str(a: &str, b: &str) -> String {
    let la = parse_decimal(a);
    let lb = parse_decimal(b);
    format_decimal(&karatsuba_mul(&la, &lb))
}
