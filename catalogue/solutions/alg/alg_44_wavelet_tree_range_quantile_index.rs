//! Wavelet matrix supporting subarray rank, k-th smallest, count <= x, and
//! range quantile queries in O(log sigma).

#[derive(Debug, Clone)]
pub struct WaveletMatrix {
    n: usize,
    bits: u32,
    prefix_zeros: Vec<Vec<u32>>,
    mids: Vec<usize>,
}

impl WaveletMatrix {
    pub fn build(values: &[u32]) -> Self {
        let bits = values.iter().copied().max().map_or(1, |m| 32 - m.leading_zeros());
        let n = values.len();
        let mut cur = values.to_vec();
        let mut prefix_zeros = Vec::with_capacity(bits as usize);
        let mut mids = Vec::with_capacity(bits as usize);
        for level in 0..bits {
            let shift = bits - 1 - level;
            let mut pref = vec![0u32; n + 1];
            let mut zeros = Vec::new();
            let mut ones = Vec::new();
            for (i, &v) in cur.iter().enumerate() {
                let is_zero = (v >> shift) & 1 == 0;
                pref[i + 1] = pref[i] + is_zero as u32;
                if is_zero { zeros.push(v); } else { ones.push(v); }
            }
            mids.push(zeros.len());
            prefix_zeros.push(pref);
            cur = zeros;
            cur.extend(ones);
        }
        Self { n, bits, prefix_zeros, mids }
    }

    pub fn len(&self) -> usize { self.n }
    pub fn is_empty(&self) -> bool { self.n == 0 }
    pub fn bit_width(&self) -> u32 { self.bits }

    fn rank_zero(&self, level: usize, pos: usize) -> usize {
        self.prefix_zeros[level][pos] as usize
    }

    pub fn rank(&self, l: usize, r: usize, value: u32) -> usize {
        let (mut l, mut r) = (l, r);
        for level in 0..self.bits as usize {
            let shift = self.bits as usize - 1 - level;
            let bit = (value >> shift) & 1;
            let zl = self.rank_zero(level, l);
            let zr = self.rank_zero(level, r);
            if bit == 0 { l = zl; r = zr; }
            else {
                l = self.mids[level] + (l - zl);
                r = self.mids[level] + (r - zr);
            }
        }
        r - l
    }

    pub fn kth(&self, l: usize, r: usize, k: usize) -> u32 {
        assert!(l < r && k < r - l, "invalid range/k");
        let (mut l, mut r, mut k, mut out) = (l, r, k, 0u32);
        for level in 0..self.bits as usize {
            let zl = self.rank_zero(level, l);
            let zr = self.rank_zero(level, r);
            let zeros = zr - zl;
            let shift = self.bits as usize - 1 - level;
            if k < zeros {
                l = zl; r = zr;
            } else {
                out |= 1 << shift;
                k -= zeros;
                l = self.mids[level] + (l - zl);
                r = self.mids[level] + (r - zr);
            }
        }
        out
    }

    pub fn count_less(&self, l: usize, r: usize, x: u32) -> usize {
        if x == 0 { return 0; }
        if x >= (1u64 << self.bits) as u32 && self.bits < 32 { return r - l; }
        let (mut l, mut r, mut count) = (l, r, 0usize);
        for level in 0..self.bits as usize {
            let shift = self.bits as usize - 1 - level;
            let bit = (x >> shift) & 1;
            let zl = self.rank_zero(level, l);
            let zr = self.rank_zero(level, r);
            let zeros = zr - zl;
            if bit == 1 {
                count += zeros;
                l = self.mids[level] + (l - zl);
                r = self.mids[level] + (r - zr);
            } else {
                l = zl; r = zr;
            }
        }
        count
    }
}
