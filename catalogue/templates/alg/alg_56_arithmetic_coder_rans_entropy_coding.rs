//! Starter for arithmetic coding and rANS entropy coding.

#[derive(Debug, Clone)]
pub struct Model {
    freqs: [u32; 256],
    cum: [u32; 257],
    total: u32,
}
impl Model {
    pub fn from_data(data: &[u8]) -> Self { todo!() }
    pub fn total(&self) -> u32 { todo!() }
    pub fn freq(&self, sym: u8) -> u32 { todo!() }
    pub fn cum(&self, sym: u8) -> u32 { todo!() }
    pub fn symbol_for(&self, slot: u32) -> u8 { todo!() }
}

pub fn arithmetic_encode(data: &[u8], model: &Model) -> Vec<u8> { todo!() }
pub fn arithmetic_decode(data: &[u8], model: &Model, n_symbols: usize) -> Vec<u8> { todo!() }
pub fn rans_encode(data: &[u8], model: &Model) -> Vec<u8> { todo!() }
pub fn rans_decode(data: &[u8], model: &Model, n_symbols: usize) -> Vec<u8> { todo!() }
