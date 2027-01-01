//! Starter for LT fountain codes and peeling decoder.

#[derive(Debug, Clone)]
pub struct Lcg { state: u64 }
impl Lcg {
    pub fn new(seed: u64) -> Self { todo!() }
    pub fn next_u64(&mut self) -> u64 { todo!() }
    pub fn next_f64(&mut self) -> f64 { todo!() }
}

pub fn sample_degree(k: usize, rng: &mut Lcg, c: f64, delta: f64) -> usize { todo!() }
pub fn source_indices(seed: u64, k: usize) -> Vec<usize> { todo!() }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedSymbol { pub seed: u64, pub data: Vec<u8> }

pub fn lt_encode(data: &[u8], block_len: usize, n_encoded: usize, seed: u64) -> (Vec<EncodedSymbol>, usize) { todo!() }
pub fn lt_decode(symbols: &[EncodedSymbol], k: usize, block_len: usize) -> Option<Vec<u8>> { todo!() }
pub fn decode_overhead(data: &[u8], block_len: usize, seed: u64, max_encoded: usize) -> Option<usize> { todo!() }
