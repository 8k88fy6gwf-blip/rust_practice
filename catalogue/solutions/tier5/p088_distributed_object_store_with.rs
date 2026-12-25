//! Project 88: Distributed Object Store with Erasure Coding
//!
//! Pure-`std` Galois Field GF(2^8) arithmetic (polynomial `0x11d`) and
//! two-parity (RAID-6 style P/Q) erasure coding capable of recovering any 2 lost shards.

const GF_POLY: u16 = 0x11d;

/// Addition in GF(2^8) (bitwise XOR).
pub fn gf_add(a: u8, b: u8) -> u8 {
    a ^ b
}

/// Multiplication in GF(2^8) modulo irreducible polynomial `0x11d`.
pub fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut prod: u8 = 0;
    for _ in 0..8 {
        if (b & 1) != 0 {
            prod ^= a;
        }
        let carry = (a & 0x80) != 0;
        a <<= 1;
        if carry {
            a ^= (GF_POLY & 0xff) as u8;
        }
        b >>= 1;
    }
    prod
}

fn gf_pow(mut base: u8, mut exp: u32) -> u8 {
    let mut res = 1u8;
    while exp > 0 {
        if (exp & 1) != 0 {
            res = gf_mul(res, base);
        }
        base = gf_mul(base, base);
        exp >>= 1;
    }
    res
}

/// Multiplicative inverse in GF(2^8) using exponentiation (`a^254`).
/// Returns `None` for `0`.
pub fn gf_inv(a: u8) -> Option<u8> {
    if a == 0 {
        None
    } else {
        Some(gf_pow(a, 254))
    }
}

/// Computes RAID-6 style parity shards `(P, Q)` over `data` shards of equal length.
/// `P[i] = xor_j data[j][i]`, `Q[i] = xor_j gf_mul(gf_pow2(j), data[j][i])`.
pub fn compute_parity(data: &[Vec<u8>]) -> (Vec<u8>, Vec<u8>) {
    if data.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let len = data[0].len();
    let mut p = vec![0u8; len];
    let mut q = vec![0u8; len];
    for (j, shard) in data.iter().enumerate() {
        assert_eq!(shard.len(), len, "all shards must have equal length");
        let coeff = gf_pow(2, j as u32);
        for i in 0..len {
            p[i] ^= shard[i];
            q[i] ^= gf_mul(coeff, shard[i]);
        }
    }
    (p, q)
}

/// Reconstructs up to two missing data shards (marked `None`) using `p` and `q` parity shards.
pub fn recover_data_shards(
    shards: &mut [Option<Vec<u8>>],
    p: &[u8],
    q: &[u8],
) -> Result<(), &'static str> {
    let missing: Vec<usize> = shards
        .iter()
        .enumerate()
        .filter_map(|(idx, s)| if s.is_none() { Some(idx) } else { None })
        .collect();
    let len = p.len();
    if q.len() != len {
        return Err("parity length mismatch");
    }

    match missing.as_slice() {
        [] => Ok(()),
        &[x] => {
            let mut rec = p.to_vec();
            for (j, s) in shards.iter().enumerate() {
                if j != x {
                    let bytes = s.as_ref().ok_or("unexpected missing shard")?;
                    for i in 0..len {
                        rec[i] ^= bytes[i];
                    }
                }
            }
            shards[x] = Some(rec);
            Ok(())
        }
        &[x, y] => {
            let gx = gf_pow(2, x as u32);
            let gy = gf_pow(2, y as u32);
            let denom = gf_inv(gx ^ gy).ok_or("singular erasure matrix")?;
            let mut p_xy = p.to_vec();
            let mut q_xy = q.to_vec();
            for (j, s) in shards.iter().enumerate() {
                if j != x && j != y {
                    let bytes = s.as_ref().ok_or("unexpected missing shard")?;
                    let coeff = gf_pow(2, j as u32);
                    for i in 0..len {
                        p_xy[i] ^= bytes[i];
                        q_xy[i] ^= gf_mul(coeff, bytes[i]);
                    }
                }
            }
            let mut dx = vec![0u8; len];
            let mut dy = vec![0u8; len];
            for i in 0..len {
                // dx ^ dy = p_xy, gx*dx ^ gy*dy = q_xy
                // => (gx ^ gy)*dx = q_xy ^ gy*p_xy
                let rhs = q_xy[i] ^ gf_mul(gy, p_xy[i]);
                dx[i] = gf_mul(rhs, denom);
                dy[i] = p_xy[i] ^ dx[i];
            }
            shards[x] = Some(dx);
            shards[y] = Some(dy);
            Ok(())
        }
        _ => Err("more than two missing shards"),
    }
}
