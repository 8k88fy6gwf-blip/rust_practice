//! ALG-06: Finite State Entropy / rANS Entropy Coding — Reference Solution.

const SCALE_BITS: u32 = 12;
const SCALE: u32 = 1 << SCALE_BITS; // 4096
const RANS_L: u32 = 1 << 23;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RansEncoded {
    pub freqs: Vec<(u8, u16)>,
    pub state: u32,
    pub bytes: Vec<u8>,
    pub len: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RansError {
    InvalidFrequencyTable,
    UnexpectedEndOfStream,
}

fn normalize_freqs(input: &[u8]) -> Vec<(u8, u16)> {
    let mut counts = [0u64; 256];
    for &b in input {
        counts[b as usize] += 1;
    }
    let total = input.len() as u64;
    let mut freqs = [0u16; 256];
    let mut assigned = 0u32;

    for (s, &c) in counts.iter().enumerate() {
        if c > 0 {
            let scaled = ((c * SCALE as u64 + total / 2) / total).max(1) as u16;
            freqs[s] = scaled;
            assigned += scaled as u32;
        }
    }

    // Adjust the largest-frequency symbol(s) so the sum is strictly SCALE.
    while assigned > SCALE {
        let mut best_idx = 0usize;
        let mut best_val = 0u16;
        for (s, &f) in freqs.iter().enumerate() {
            if f > 1 && f > best_val {
                best_val = f;
                best_idx = s;
            }
        }
        freqs[best_idx] -= 1;
        assigned -= 1;
    }
    while assigned < SCALE {
        let mut best_idx = 0usize;
        let mut best_val = 0u64;
        for (s, &c) in counts.iter().enumerate() {
            if c > best_val {
                best_val = c;
                best_idx = s;
            }
        }
        freqs[best_idx] += 1;
        assigned += 1;
    }

    freqs
        .iter()
        .enumerate()
        .filter(|&(_, &f)| f > 0)
        .map(|(s, &f)| (s as u8, f))
        .collect()
}

pub fn rans_encode(input: &[u8]) -> RansEncoded {
    if input.is_empty() {
        return RansEncoded {
            freqs: Vec::new(),
            state: RANS_L,
            bytes: Vec::new(),
            len: 0,
        };
    }

    let freqs_sparse = normalize_freqs(input);
    let mut freq = [0u32; 256];
    let mut start = [0u32; 256];
    let mut cum = 0u32;
    for &(sym, f) in &freqs_sparse {
        freq[sym as usize] = f as u32;
        start[sym as usize] = cum;
        cum += f as u32;
    }

    let mut x = RANS_L;
    let mut bytes = Vec::new();
    let x_max_base = (RANS_L >> SCALE_BITS) << 8;

    // Encode in reverse so decoder reads forward.
    for &sym in input.iter().rev() {
        let f = freq[sym as usize];
        let s = start[sym as usize];
        let x_max = (x_max_base as u64) * (f as u64);
        while (x as u64) >= x_max {
            bytes.push((x & 0xFF) as u8);
            x >>= 8;
        }
        x = ((x / f) << SCALE_BITS) + (x % f) + s;
    }

    RansEncoded {
        freqs: freqs_sparse,
        state: x,
        bytes,
        len: input.len(),
    }
}

pub fn rans_decode(encoded: &RansEncoded) -> Result<Vec<u8>, RansError> {
    if encoded.len == 0 {
        return Ok(Vec::new());
    }

    let mut freq = [0u32; 256];
    let mut start = [0u32; 256];
    let mut slot_to_sym = vec![0u8; SCALE as usize];
    let mut cum = 0u32;

    for &(sym, f) in &encoded.freqs {
        if f == 0 || cum + (f as u32) > SCALE {
            return Err(RansError::InvalidFrequencyTable);
        }
        freq[sym as usize] = f as u32;
        start[sym as usize] = cum;
        for slot in cum..(cum + f as u32) {
            slot_to_sym[slot as usize] = sym;
        }
        cum += f as u32;
    }
    if cum != SCALE {
        return Err(RansError::InvalidFrequencyTable);
    }

    let mut x = encoded.state;
    let mut cursor = encoded.bytes.len();
    let mut out = Vec::with_capacity(encoded.len);
    let mask = SCALE - 1;

    for _ in 0..encoded.len {
        let slot = x & mask;
        let sym = slot_to_sym[slot as usize];
        let f = freq[sym as usize];
        let s = start[sym as usize];
        out.push(sym);
        x = f * (x >> SCALE_BITS) + slot - s;
        while x < RANS_L {
            if cursor == 0 {
                return Err(RansError::UnexpectedEndOfStream);
            }
            cursor -= 1;
            x = (x << 8) | (encoded.bytes[cursor] as u32);
        }
    }

    Ok(out)
}
