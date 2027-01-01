//! Luby-Transform fountain codes with a deterministic robust-soliton degree
//! distribution and belief-propagation peeling decoder.

use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { Self { state: seed.wrapping_mul(0x9e3779b97f4a7c15).wrapping_add(1) } }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn next_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64 }
}

pub fn sample_degree(k: usize, rng: &mut Lcg, c: f64, delta: f64) -> usize {
    assert!(k >= 1);
    if k == 1 { return 1; }
    let kf = k as f64;
    let r = (c * (kf / delta).ln() * kf.sqrt()).max(1.0).min(kf);
    let spike = (kf / r).ceil().max(1.0) as usize;
    let mut weights = vec![0.0f64; k + 1];
    weights[1] += 1.0 / kf;
    for d in 2..=k { weights[d] += 1.0 / (d as f64 * (d as f64 - 1.0)); }
    for d in 1..spike.min(k) { weights[d] += r / (d as f64 * kf); }
    if spike <= k {
        weights[spike] += r * (r / delta).ln() / kf;
    }
    let total: f64 = weights.iter().sum();
    let mut target = rng.next_f64() * total;
    for d in 1..=k {
        target -= weights[d];
        if target <= 0.0 { return d; }
    }
    k
}

pub fn source_indices(seed: u64, k: usize) -> Vec<usize> {
    let mut rng = Lcg::new(seed);
    let degree = sample_degree(k, &mut rng, 0.05, 0.05).min(k);
    let mut chosen = BTreeSet::new();
    while chosen.len() < degree {
        chosen.insert((rng.next_u64() as usize) % k);
    }
    chosen.into_iter().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedSymbol { pub seed: u64, pub data: Vec<u8> }

pub fn lt_encode(data: &[u8], block_len: usize, n_encoded: usize, seed: u64) -> (Vec<EncodedSymbol>, usize) {
    assert!(block_len > 0 && !data.is_empty());
    let k = (data.len() + block_len - 1) / block_len;
    let mut blocks = vec![vec![0u8; block_len]; k];
    for (i, chunk) in data.chunks(block_len).enumerate() {
        blocks[i][..chunk.len()].copy_from_slice(chunk);
    }
    let mut out = Vec::with_capacity(n_encoded);
    for e in 0..n_encoded {
        let sym_seed = seed.wrapping_add(e as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ 0x5a5a;
        let indices = source_indices(sym_seed, k);
        let mut payload = vec![0u8; block_len];
        for idx in indices {
            for (dst, src) in payload.iter_mut().zip(&blocks[idx]) { *dst ^= *src; }
        }
        out.push(EncodedSymbol { seed: sym_seed, data: payload });
    }
    (out, k)
}

pub fn lt_decode(symbols: &[EncodedSymbol], k: usize, block_len: usize) -> Option<Vec<u8>> {
    let mut equations: Vec<(BTreeSet<usize>, Vec<u8>)> = symbols.iter().map(|s| {
        (source_indices(s.seed, k).into_iter().collect(), s.data.clone())
    }).collect();
    let mut decoded: Vec<Option<Vec<u8>>> = vec![None; k];
    let mut solved = 0usize;
    loop {
        let mut progress = false;
        let mut idx_to_solve = None;
        for (set, _) in &equations {
            if set.len() == 1 {
                idx_to_solve = Some(*set.iter().next().unwrap());
                break;
            }
        }
        let Some(idx) = idx_to_solve else { break };
        let mut value = None;
        for (set, data) in &equations {
            if set.len() == 1 && set.contains(&idx) { value = Some(data.clone()); break; }
        }
        let val = value?;
        if decoded[idx].is_none() {
            decoded[idx] = Some(val.clone());
            solved += 1;
            progress = true;
        }
        equations.retain_mut(|(set, data)| {
            if set.contains(&idx) {
                if set.len() == 1 && *set.iter().next().unwrap() == idx {
                    return false;
                }
                let mut new_set = set.clone();
                new_set.remove(&idx);
                for (d, v) in data.iter_mut().zip(&val) { *d ^= *v; }
                *set = new_set;
                if set.is_empty() { false } else { true }
            } else {
                true
            }
        });
        if solved == k { break; }
        if !progress { break; }
    }
    let mut out = Vec::with_capacity(k * block_len);
    for block in decoded { out.extend_from_slice(&block?); }
    Some(out)
}

pub fn decode_overhead(data: &[u8], block_len: usize, seed: u64, max_encoded: usize) -> Option<usize> {
    let mul = 8usize;
    let (symbols, k) = lt_encode(data, block_len, max_encoded, seed);
    for n in k..=max_encoded {
        if lt_decode(&symbols[..n], k, block_len).as_deref() == Some(data) { return Some(n - k); }
    }
    let _ = mul;
    None
}
