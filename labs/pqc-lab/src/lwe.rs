//! Toy Regev-style Learning With Errors encryption over q = 97, n = 8.

pub const N: usize = 8;
pub const Q: i64 = 97;

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

fn sample_noise(seed: u64) -> i64 {
    ((mix(seed) % 5) as i64) - 2
}

pub struct PublicKey { pub a: Vec<Vec<i64>>, pub b: Vec<i64> }

pub fn keygen(seed: u64) -> (Vec<i64>, PublicKey) {
    let mut a = vec![vec![0i64; N]; N];
    for i in 0..N {
        for j in 0..N {
            a[i][j] = (mix(seed.wrapping_add((i * N + j) as u64)) % Q as u64) as i64;
        }
    }
    let secret: Vec<i64> = (0..N).map(|i| ((mix(seed ^ (0x100 + i as u64)) % 3) as i64) - 1).collect();
    let b: Vec<i64> = (0..N).map(|i| {
        let mut v = 0i64;
        for j in 0..N { v += a[i][j] * secret[j]; }
        (v + sample_noise(seed ^ (0x200 + i as u64))).rem_euclid(Q)
    }).collect();
    (secret, PublicKey { a, b })
}

pub fn encrypt(pk: &PublicKey, bit: u8, seed: u64) -> (Vec<i64>, i64) {
    assert!(bit <= 1);
    let r: Vec<i64> = (0..N).map(|i| (mix(seed ^ (i as u64 + 0x300)) % 2) as i64).collect();
    let mut u = vec![0i64; N];
    for j in 0..N {
        let mut s = 0i64;
        for i in 0..N { s += pk.a[i][j] * r[i]; }
        u[j] = s.rem_euclid(Q);
    }
    let mut v = 0i64;
    for i in 0..N { v += pk.b[i] * r[i]; }
    v = (v + bit as i64 * (Q / 2)).rem_euclid(Q);
    (u, v)
}

pub fn decrypt(secret: &[i64], u: &[i64], v: i64) -> u8 {
    let mut d = 0i64;
    for j in 0..N { d += secret[j] * u[j]; }
    let centered = (v - d).rem_euclid(Q);
    if centered > Q / 4 && centered < 3 * Q / 4 { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypts_bits_with_noise_tolerance() {
        let (secret, pk) = keygen(7);
        for bit in [0, 1] {
            for s in 0..10u64 {
                let (u, v) = encrypt(&pk, bit, s + bit as u64 * 100);
                assert_eq!(decrypt(&secret, &u, v), bit);
            }
        }
    }

    #[test]
    fn wrong_secret_does_not_decrypt_reliably() {
        let (_, pk) = keygen(11);
        let wrong = vec![0i64; N];
        let mut successes = 0;
        for seed in 0..20u64 {
            let (u, v) = encrypt(&pk, 1, seed);
            if decrypt(&wrong, &u, v) == 1 { successes += 1; }
        }
        assert!(successes < 20, "wrong key should not decrypt every ciphertext");
    }
}
