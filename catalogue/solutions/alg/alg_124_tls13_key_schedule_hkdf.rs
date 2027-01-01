//! TLS 1.3 key schedule over HKDF-SHA256 with record traffic key/IV derivation.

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
    if key.len() > 64 { let kh = sha256(key); block[..32].copy_from_slice(&kh); }
    else { block[..key.len()].copy_from_slice(key); }
    let mut inner = Vec::with_capacity(64 + message.len());
    let mut outer = Vec::with_capacity(64 + 32);
    for &b in &block { inner.push(b ^ 0x36); }
    inner.extend_from_slice(message);
    let ih = sha256(&inner);
    for &b in &block { outer.push(b ^ 0x5c); }
    outer.extend_from_slice(&ih);
    sha256(&outer)
}

pub fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    if salt.is_empty() { hmac_sha256(&[0u8; 32], ikm) }
    else { hmac_sha256(salt, ikm) }
}

pub fn hkdf_expand(prk: &[u8; 32], info: &[u8], length: usize) -> Vec<u8> {
    assert!(length <= 255 * 32);
    let mut out = Vec::with_capacity(length);
    let mut t: Vec<u8> = Vec::new();
    let mut counter = 1u8;
    while out.len() < length {
        let mut input = t.clone();
        input.extend_from_slice(info);
        input.push(counter);
        let block = hmac_sha256(prk, &input);
        t = block.to_vec();
        out.extend_from_slice(&block);
        counter = counter.wrapping_add(1);
    }
    out.truncate(length);
    out
}

pub fn hkdf_expand_label(secret: &[u8; 32], label: &str, context: &[u8], length: usize) -> Vec<u8> {
    let full_label = format!("tls13 {label}");
    assert!(full_label.len() <= 255 && context.len() <= 255 && length <= 65535);
    let mut info = Vec::with_capacity(2 + 1 + full_label.len() + 1 + context.len());
    info.extend_from_slice(&(length as u16).to_be_bytes());
    info.push(full_label.len() as u8);
    info.extend_from_slice(full_label.as_bytes());
    info.push(context.len() as u8);
    info.extend_from_slice(context);
    hkdf_expand(secret, &info, length)
}

pub fn derive_secret(secret: &[u8; 32], label: &str, transcript_hash: &[u8]) -> [u8; 32] {
    let bytes = hkdf_expand_label(secret, label, transcript_hash, 32);
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    out
}

fn array16(bytes: Vec<u8>) -> [u8; 16] { let mut a = [0u8; 16]; a.copy_from_slice(&bytes); a }
fn array12(bytes: Vec<u8>) -> [u8; 12] { let mut a = [0u8; 12]; a.copy_from_slice(&bytes); a }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tls13KeySchedule {
    pub early_secret: [u8; 32],
    pub handshake_secret: [u8; 32],
    pub client_handshake_traffic_secret: [u8; 32],
    pub server_handshake_traffic_secret: [u8; 32],
    pub master_secret: [u8; 32],
    pub client_application_traffic_secret_0: [u8; 32],
    pub server_application_traffic_secret_0: [u8; 32],
    pub exporter_master_secret: [u8; 32],
    pub resumption_master_secret: [u8; 32],
}

impl Tls13KeySchedule {
    pub fn derive(shared_secret: &[u8], transcript_hash: &[u8]) -> Self {
        let empty_hash = sha256(b"");
        let zeros = [0u8; 32];
        let early_secret = hkdf_extract(&zeros, &zeros);
        let derived = derive_secret(&early_secret, "derived", &empty_hash);
        let handshake_secret = hkdf_extract(&derived, shared_secret);
        let client_handshake_traffic_secret = derive_secret(&handshake_secret, "c hs traffic", transcript_hash);
        let server_handshake_traffic_secret = derive_secret(&handshake_secret, "s hs traffic", transcript_hash);
        let derived2 = derive_secret(&handshake_secret, "derived", &empty_hash);
        let master_secret = hkdf_extract(&derived2, &zeros);
        let client_application_traffic_secret_0 = derive_secret(&master_secret, "c ap traffic", transcript_hash);
        let server_application_traffic_secret_0 = derive_secret(&master_secret, "s ap traffic", transcript_hash);
        let exporter_master_secret = derive_secret(&master_secret, "exp master", transcript_hash);
        let resumption_master_secret = derive_secret(&master_secret, "res master", transcript_hash);
        Self { early_secret, handshake_secret, client_handshake_traffic_secret, server_handshake_traffic_secret,
               master_secret, client_application_traffic_secret_0, server_application_traffic_secret_0,
               exporter_master_secret, resumption_master_secret }
    }
    pub fn traffic_key_and_iv(secret: &[u8; 32]) -> ([u8; 16], [u8; 12]) {
        (array16(hkdf_expand_label(secret, "key", b"", 16)),
         array12(hkdf_expand_label(secret, "iv", b"", 12)))
    }
    pub fn update_traffic_secret(secret: &[u8; 32]) -> [u8; 32] {
        let bytes = hkdf_expand_label(secret, "traffic upd", b"", 32);
        let mut out = [0u8; 32]; out.copy_from_slice(&bytes); out
    }
}
