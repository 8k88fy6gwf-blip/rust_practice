//! Static-model arithmetic coder (bit-renormalizing interval coder) and
//! order-0 range Asymmetric Numeral Systems (rANS) with 12-bit frequencies.

const SCALE_BITS: u32 = 12;
const SCALE: u32 = 1 << SCALE_BITS;
const RANS_L: u32 = 1 << 23;

#[derive(Debug, Clone)]
pub struct Model {
    freqs: [u32; 256],
    cum: [u32; 257],
    total: u32,
}

impl Model {
    pub fn from_data(data: &[u8]) -> Self {
        let mut counts = [0u32; 256];
        for &b in data { counts[b as usize] += 1; }
        let present: Vec<usize> = (0..256).filter(|&i| counts[i] > 0).collect();
        let mut freqs = [0u32; 256];
        if present.is_empty() {
            return Self { freqs, cum: [0; 257], total: 0 };
        }
        let sum_counts: u64 = counts.iter().map(|&c| c as u64).sum();
        let remaining = SCALE - present.len() as u32;
        let mut assigned = 0u32;
        for &i in &present {
            let f = 1 + (counts[i] as u64 * remaining as u64 / sum_counts) as u32;
            freqs[i] = f;
            assigned += f;
        }
        let mut leftover = SCALE.saturating_sub(assigned);
        let mut idx = 0;
        while leftover > 0 {
            let i = present[idx % present.len()];
            freqs[i] += 1;
            leftover -= 1;
            idx += 1;
        }
        let mut cum = [0u32; 257];
        for i in 0..256 { cum[i + 1] = cum[i] + freqs[i]; }
        Self { freqs, cum, total: cum[256] }
    }
    pub fn total(&self) -> u32 { self.total }
    pub fn freq(&self, sym: u8) -> u32 { self.freqs[sym as usize] }
    pub fn cum(&self, sym: u8) -> u32 { self.cum[sym as usize] }
    pub fn symbol_for(&self, slot: u32) -> u8 {
        let mut lo = 0usize;
        let mut hi = 256usize;
        while lo + 1 < hi {
            let mid = (lo + hi) / 2;
            if self.cum[mid] <= slot { lo = mid; } else { hi = mid; }
        }
        lo as u8
    }
}

struct BitWriter { out: Vec<u8>, cur: u8, nbits: u8 }
impl BitWriter {
    fn new() -> Self { Self { out: Vec::new(), cur: 0, nbits: 0 } }
    fn bit(&mut self, b: u8) {
        self.cur = (self.cur << 1) | (b & 1);
        self.nbits += 1;
        if self.nbits == 8 { self.out.push(self.cur); self.cur = 0; self.nbits = 0; }
    }
    fn finish(mut self) -> Vec<u8> {
        if self.nbits > 0 { self.out.push(self.cur << (8 - self.nbits)); }
        self.out
    }
}

struct BitReader<'a> { data: &'a [u8], pos: usize }
impl<'a> BitReader<'a> {
    fn new(data: &'a [u8]) -> Self { Self { data, pos: 0 } }
    fn bit(&mut self) -> u32 {
        if self.pos / 8 >= self.data.len() { self.pos += 1; return 0; }
        let b = (self.data[self.pos / 8] >> (7 - (self.pos % 8))) & 1;
        self.pos += 1;
        b as u32
    }
}

pub fn arithmetic_encode(data: &[u8], model: &Model) -> Vec<u8> {
    if data.is_empty() { return Vec::new(); }
    const HALF: u32 = 0x8000_0000;
    const Q1: u32 = 0x4000_0000;
    const Q3: u32 = 0xC000_0000;
    let total = model.total() as u64;
    let mut low = 0u32;
    let mut high = u32::MAX;
    let mut pending = 0u32;
    let mut w = BitWriter::new();
    for &sym in data {
        let range = high as u64 - low as u64 + 1;
        let c = model.cum(sym) as u64;
        let f = model.freq(sym) as u64;
        assert!(f > 0, "symbol {sym} absent from model");
        high = (low as u64 + range * (c + f) / total - 1) as u32;
        low = (low as u64 + range * c / total) as u32;
        loop {
            if high < HALF {
                w.bit(0);
                for _ in 0..pending { w.bit(1); }
                pending = 0;
            } else if low >= HALF {
                w.bit(1);
                for _ in 0..pending { w.bit(0); }
                pending = 0;
                low -= HALF; high -= HALF;
            } else if low >= Q1 && high < Q3 {
                pending += 1;
                low -= Q1; high -= Q1;
            } else { break; }
            low <<= 1;
            high = (high << 1) | 1;
        }
    }
    pending += 1;
    if low < Q1 {
        w.bit(0);
        for _ in 0..pending { w.bit(1); }
    } else {
        w.bit(1);
        for _ in 0..pending { w.bit(0); }
    }
    w.finish()
}

pub fn arithmetic_decode(data: &[u8], model: &Model, n_symbols: usize) -> Vec<u8> {
    if n_symbols == 0 { return Vec::new(); }
    const HALF: u32 = 0x8000_0000;
    const Q1: u32 = 0x4000_0000;
    const Q3: u32 = 0xC000_0000;
    let total = model.total() as u64;
    let mut r = BitReader::new(data);
    let mut code = 0u32;
    for _ in 0..32 { code = (code << 1) | r.bit(); }
    let mut low = 0u32;
    let mut high = u32::MAX;
    let mut out = Vec::with_capacity(n_symbols);
    for _ in 0..n_symbols {
        let range = high as u64 - low as u64 + 1;
        let value = (((code as u64 - low as u64 + 1) * total - 1) / range) as u32;
        let sym = model.symbol_for(value);
        out.push(sym);
        let c = model.cum(sym) as u64;
        let f = model.freq(sym) as u64;
        let new_low = low as u64 + range * c / total;
        let new_high = low as u64 + range * (c + f) / total - 1;
        low = new_low as u32;
        high = new_high as u32;
        loop {
            if high < HALF {
            } else if low >= HALF {
                low -= HALF; high -= HALF; code -= HALF;
            } else if low >= Q1 && high < Q3 {
                low -= Q1; high -= Q1; code -= Q1;
            } else { break; }
            low <<= 1;
            high = (high << 1) | 1;
            code = (code << 1) | r.bit();
        }
    }
    out
}

pub fn rans_encode(data: &[u8], model: &Model) -> Vec<u8> {
    if data.is_empty() { return Vec::new(); }
    assert_eq!(model.total(), SCALE, "rANS model must total 4096");
    let mut state: u32 = RANS_L;
    let mut emitted = Vec::new();
    for &sym in data.iter().rev() {
        let f = model.freq(sym);
        assert!(f > 0, "symbol {sym} absent from model");
        let c = model.cum(sym);
        let x_max = ((RANS_L >> SCALE_BITS) << 8).saturating_mul(f);
        while state >= x_max {
            emitted.push((state & 0xFF) as u8);
            state >>= 8;
        }
        state = ((state / f) << SCALE_BITS) + (state % f) + c;
    }
    let mut out = state.to_le_bytes().to_vec();
    out.extend_from_slice(&emitted);
    out
}

pub fn rans_decode(data: &[u8], model: &Model, n_symbols: usize) -> Vec<u8> {
    if n_symbols == 0 { return Vec::new(); }
    let mut state = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let mut pos = data.len();
    let mut out = Vec::with_capacity(n_symbols);
    for _ in 0..n_symbols {
        let slot = state & (SCALE - 1);
        let sym = model.symbol_for(slot);
        let f = model.freq(sym);
        let c = model.cum(sym);
        state = f * (state >> SCALE_BITS) + slot - c;
        while state < RANS_L {
            if pos > 4 {
                pos -= 1;
                state = (state << 8) | data[pos] as u32;
            } else { break; }
        }
        out.push(sym);
    }
    out
}
