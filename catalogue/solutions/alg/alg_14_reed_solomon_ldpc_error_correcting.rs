//! ALG-14: GF(2^8) Arithmetic & Reed-Solomon Parity Encoding — Reference Solution.

const PRIM_POLY: u16 = 0x11d;

pub fn gf_add(a: u8, b: u8) -> u8 {
    a ^ b
}

pub fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut prod = 0u8;
    while b > 0 {
        if b & 1 != 0 {
            prod ^= a;
        }
        let carry = a & 0x80 != 0;
        a <<= 1;
        if carry {
            a ^= (PRIM_POLY & 0xFF) as u8;
        }
        b >>= 1;
    }
    prod
}

pub fn gf_pow(mut a: u8, mut exp: usize) -> u8 {
    let mut result = 1u8;
    while exp > 0 {
        if exp & 1 != 0 {
            result = gf_mul(result, a);
        }
        a = gf_mul(a, a);
        exp >>= 1;
    }
    result
}

pub fn gf_inv(a: u8) -> Option<u8> {
    if a == 0 {
        return None;
    }
    // In GF(2^8)^*, a^255 == 1 so a^-1 == a^254.
    Some(gf_pow(a, 254))
}

pub fn poly_eval(coeffs: &[u8], x: u8) -> u8 {
    let mut acc = 0u8;
    for &c in coeffs {
        acc = gf_add(gf_mul(acc, x), c);
    }
    acc
}

fn poly_mul(p: &[u8], q: &[u8]) -> Vec<u8> {
    let mut res = vec![0u8; p.len() + q.len() - 1];
    for (i, &pi) in p.iter().enumerate() {
        for (j, &qj) in q.iter().enumerate() {
            res[i + j] ^= gf_mul(pi, qj);
        }
    }
    res
}

fn generator_poly(nsym: usize) -> Vec<u8> {
    let mut g = vec![1u8];
    for i in 0..nsym {
        let root = gf_pow(2, i);
        g = poly_mul(&g, &[1, root]);
    }
    g
}

pub fn rs_encode(data: &[u8], nsym: usize) -> Vec<u8> {
    if nsym == 0 {
        return data.to_vec();
    }
    let gen = generator_poly(nsym);
    let mut buf = vec![0u8; data.len() + nsym];
    buf[..data.len()].copy_from_slice(data);

    // Polynomial long division by monic generator poly `gen`.
    for i in 0..data.len() {
        let coef = buf[i];
        if coef != 0 {
            for j in 1..gen.len() {
                buf[i + j] ^= gf_mul(gen[j], coef);
            }
        }
    }

    // Systematic codeword: original data followed by remainder parity bytes.
    buf[..data.len()].copy_from_slice(data);
    buf
}

pub fn rs_syndromes(msg: &[u8], nsym: usize) -> Vec<u8> {
    (0..nsym).map(|i| poly_eval(msg, gf_pow(2, i))).collect()
}
