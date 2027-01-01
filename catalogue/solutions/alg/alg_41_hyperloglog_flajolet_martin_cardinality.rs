//! HyperLogLog cardinality sketch (Flajolet et al., 2007) with FNV-1a hashing,
//! linear-counting small-range correction and deterministic merges.

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    // Avalanche the FNV state so the leading bits used by HLL are uniform.
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51afd7ed558ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ceb9fe1a85ec53);
    h ^ (h >> 33)
}

#[derive(Debug, Clone)]
pub struct HyperLogLog {
    p: u32,
    m: usize,
    registers: Vec<u8>,
    hash: fn(&[u8]) -> u64,
}

impl HyperLogLog {
    pub fn new(p: u32) -> Self {
        assert!((4..=16).contains(&p), "precision p must be in 4..=16");
        let m = 1usize << p;
        Self { p, m, registers: vec![0; m], hash: fnv1a }
    }

    pub fn precision(&self) -> u32 { self.p }
    pub fn register_count(&self) -> usize { self.m }

    pub fn add_hash(&mut self, h: u64) {
        let idx = (h & ((self.m as u64) - 1)) as usize;
        let rest = h >> self.p;
        let rho = if rest == 0 {
            (64 - self.p + 1) as u8
        } else {
            (rest.leading_zeros() - self.p) as u8 + 1
        };
        if rho > self.registers[idx] {
            self.registers[idx] = rho;
        }
    }

    pub fn add(&mut self, bytes: &[u8]) {
        let h = (self.hash)(bytes);
        self.add_hash(h);
    }

    pub fn merge(&mut self, other: &HyperLogLog) {
        assert_eq!(self.p, other.p, "sketches must share precision");
        for (a, b) in self.registers.iter_mut().zip(&other.registers) {
            if *b > *a { *a = *b; }
        }
    }

    pub fn estimate(&self) -> f64 {
        let m = self.m as f64;
        let alpha = match self.m {
            16 => 0.673,
            32 => 0.697,
            64 => 0.709,
            _ => 0.7213 / (1.0 + 1.079 / m),
        };
        let mut sum = 0.0;
        let mut zeros = 0usize;
        for &r in &self.registers {
            sum += 2f64.powi(-(r as i32));
            if r == 0 { zeros += 1; }
        }
        let raw = alpha * m * m / sum;
        if raw <= 2.5 * m && zeros > 0 {
            m * (m / zeros as f64).ln()
        } else {
            raw
        }
    }

    pub fn clear(&mut self) {
        self.registers.fill(0);
    }
}
