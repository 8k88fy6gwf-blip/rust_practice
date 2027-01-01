//! SHA-256, HMAC-SHA256, PBKDF2-HMAC-SHA256 and scrypt (RFC 7914).

const K: [u32; 64] = [
    0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
    0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
    0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
    0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
    0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
    0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
    0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
    0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
];

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 { msg.push(0); }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i*4], chunk[i*4+1], chunk[i*4+2], chunk[i*4+3]]);
        }
        for i in 16..64 {
            let s0 = w[i-15].rotate_right(7) ^ w[i-15].rotate_right(18) ^ (w[i-15] >> 3);
            let s1 = w[i-2].rotate_right(17) ^ w[i-2].rotate_right(19) ^ (w[i-2] >> 10);
            w[i] = w[i-16].wrapping_add(s0).wrapping_add(w[i-7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() { out[i*4..i*4+4].copy_from_slice(&word.to_be_bytes()); }
    out
}


pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        let kh = sha256(key);
        block[..32].copy_from_slice(&kh);
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Vec::with_capacity(64 + message.len());
    let mut outer = Vec::with_capacity(64 + 32);
    for &b in &block { inner.push(b ^ 0x36); }
    inner.extend_from_slice(message);
    let ih = sha256(&inner);
    for &b in &block { outer.push(b ^ 0x5c); }
    outer.extend_from_slice(&ih);
    sha256(&outer)
}

pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32, dk_len: usize) -> Vec<u8> {
    assert!(iterations > 0 && dk_len > 0);
    let mut out = Vec::with_capacity(dk_len);
    let mut block_index = 1u32;
    while out.len() < dk_len {
        let mut input = salt.to_vec();
        input.extend_from_slice(&block_index.to_be_bytes());
        let mut u = hmac_sha256(password, &input);
        let mut t = u;
        for _ in 1..iterations {
            u = hmac_sha256(password, &u);
            for i in 0..32 { t[i] ^= u[i]; }
        }
        let take = (dk_len - out.len()).min(32);
        out.extend_from_slice(&t[..take]);
        block_index += 1;
    }
    out
}

fn salsa20_8_core(block: &mut [u8; 64]) {
    let mut x = [0u32; 16];
    for i in 0..16 {
        x[i] = u32::from_le_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
    }
    let mut z = x;
    fn quarter(z: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        z[b] ^= z[a].wrapping_add(z[d]).rotate_left(7);
        z[c] ^= z[b].wrapping_add(z[a]).rotate_left(9);
        z[d] ^= z[c].wrapping_add(z[b]).rotate_left(13);
        z[a] ^= z[d].wrapping_add(z[c]).rotate_left(18);
    }
    for _ in 0..4 {
        quarter(&mut z, 0, 4, 8, 12);
        quarter(&mut z, 5, 9, 13, 1);
        quarter(&mut z, 10, 14, 2, 6);
        quarter(&mut z, 15, 3, 7, 11);
        quarter(&mut z, 0, 1, 2, 3);
        quarter(&mut z, 5, 6, 7, 4);
        quarter(&mut z, 10, 11, 8, 9);
        quarter(&mut z, 15, 12, 13, 14);
    }
    for i in 0..16 {
        let v = z[i].wrapping_add(x[i]);
        block[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
}

fn block_mix(b: &[u8], r: usize) -> Vec<u8> {
    let mut x = [0u8; 64];
    let n_blocks = 2 * r;
    x.copy_from_slice(&b[(n_blocks - 1) * 64..n_blocks * 64]);
    let mut y = vec![0u8; n_blocks * 64];
    for i in 0..n_blocks {
        for k in 0..64 { x[k] ^= b[i * 64 + k]; }
        salsa20_8_core(&mut x);
        y[i * 64..i * 64 + 64].copy_from_slice(&x);
    }
    let mut out = Vec::with_capacity(n_blocks * 64);
    for i in (0..n_blocks).step_by(2) { out.extend_from_slice(&y[i * 64..i * 64 + 64]); }
    for i in (1..n_blocks).step_by(2) { out.extend_from_slice(&y[i * 64..i * 64 + 64]); }
    out
}

fn integerify(x: &[u8], r: usize) -> u64 {
    let off = (2 * r - 1) * 64;
    u64::from_le_bytes([x[off], x[off + 1], x[off + 2], x[off + 3], x[off + 4], x[off + 5], x[off + 6], x[off + 7]])
}

fn romix(b: &[u8], n: usize, r: usize) -> Vec<u8> {
    let block_len = 128 * r;
    let mut x = b.to_vec();
    let mut v = vec![vec![0u8; block_len]; n];
    for i in 0..n {
        v[i].copy_from_slice(&x);
        x = block_mix(&x, r);
    }
    for _ in 0..n {
        let j = (integerify(&x, r) as usize) % n;
        for k in 0..block_len { x[k] ^= v[j][k]; }
        x = block_mix(&x, r);
    }
    x
}

pub fn scrypt(password: &[u8], salt: &[u8], n: usize, r: usize, p: usize, dk_len: usize) -> Vec<u8> {
    assert!(n.is_power_of_two() && n > 1 && r > 0 && p > 0);
    let block_len = 128 * r;
    let mut b = pbkdf2_hmac_sha256(password, salt, 1, p * block_len);
    for i in 0..p {
        let chunk = &b[i * block_len..(i + 1) * block_len];
        let mixed = romix(chunk, n, r);
        b[i * block_len..(i + 1) * block_len].copy_from_slice(&mixed);
    }
    pbkdf2_hmac_sha256(password, &b, 1, dk_len)
}
