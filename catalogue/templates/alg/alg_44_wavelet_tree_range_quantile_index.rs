//! Starter for Wavelet Matrix range quantile index.

#[derive(Debug, Clone)]
pub struct WaveletMatrix {
    n: usize,
    bits: u32,
    prefix_zeros: Vec<Vec<u32>>,
    mids: Vec<usize>,
}

impl WaveletMatrix {
    pub fn build(values: &[u32]) -> Self { todo!() }
    pub fn len(&self) -> usize { todo!() }
    pub fn is_empty(&self) -> bool { todo!() }
    pub fn bit_width(&self) -> u32 { todo!() }
    pub fn rank(&self, l: usize, r: usize, value: u32) -> usize { todo!() }
    pub fn kth(&self, l: usize, r: usize, k: usize) -> u32 { todo!() }
    pub fn count_less(&self, l: usize, r: usize, x: u32) -> usize { todo!() }
}
