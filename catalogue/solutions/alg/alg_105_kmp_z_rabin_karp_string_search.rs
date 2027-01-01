//! KMP prefix-function search, Z-algorithm, and Rabin-Karp rolling-hash matching.

pub fn kmp_prefix(pattern: &[u8]) -> Vec<usize> {
    let mut pi = vec![0usize; pattern.len()];
    for i in 1..pattern.len() {
        let mut j = pi[i - 1];
        while j > 0 && pattern[i] != pattern[j] { j = pi[j - 1]; }
        if pattern[i] == pattern[j] { j += 1; }
        pi[i] = j;
    }
    pi
}

pub fn kmp_search(text: &str, pattern: &str) -> Vec<usize> {
    let (t, p) = (text.as_bytes(), pattern.as_bytes());
    if p.is_empty() { return (0..=t.len()).collect(); }
    if p.len() > t.len() { return Vec::new(); }
    let pi = kmp_prefix(p);
    let mut out = Vec::new();
    let mut j = 0usize;
    for (i, &b) in t.iter().enumerate() {
        while j > 0 && b != p[j] { j = pi[j - 1]; }
        if b == p[j] { j += 1; }
        if j == p.len() {
            out.push(i + 1 - j);
            j = pi[j - 1];
        }
    }
    out
}

pub fn z_function(s: &[u8]) -> Vec<usize> {
    let n = s.len();
    let mut z = vec![0usize; n];
    let mut l = 0usize;
    let mut r = 0usize;
    for i in 1..n {
        if i < r {
            z[i] = z[i - l].min(r - i);
        }
        while i + z[i] < n && s[z[i]] == s[i + z[i]] { z[i] += 1; }
        if i + z[i] > r { l = i; r = i + z[i]; }
    }
    if n > 0 { z[0] = n; }
    z
}

pub fn rabin_karp_search(text: &str, pattern: &str) -> Vec<usize> {
    let (t, p) = (text.as_bytes(), pattern.as_bytes());
    if p.is_empty() { return (0..=t.len()).collect(); }
    if p.len() > t.len() { return Vec::new(); }
    const BASE: u64 = 257;
    let m = p.len();
    let mut pow = 1u64;
    for _ in 1..m { pow = pow.wrapping_mul(BASE); }
    let mut ph = 0u64;
    let mut th = 0u64;
    for i in 0..m {
        ph = ph.wrapping_mul(BASE).wrapping_add(p[i] as u64);
        th = th.wrapping_mul(BASE).wrapping_add(t[i] as u64);
    }
    let mut out = Vec::new();
    for start in 0..=t.len() - m {
        if th == ph && &t[start..start + m] == p { out.push(start); }
        if start + m < t.len() {
            th = th.wrapping_sub((t[start] as u64).wrapping_mul(pow));
            th = th.wrapping_mul(BASE).wrapping_add(t[start + m] as u64);
        }
    }
    out
}
