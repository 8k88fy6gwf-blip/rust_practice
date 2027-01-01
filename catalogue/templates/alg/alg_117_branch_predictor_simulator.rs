//! Starter for branch predictors: bimodal and gshare.

#[derive(Debug, Clone)]
pub struct BimodalPredictor { table: Vec<u8>, mask: usize, pub correct: u64, pub total: u64 }
impl BimodalPredictor {
    pub fn new(entries: usize) -> Self { todo!() }
    pub fn predict(&self, pc: u64) -> bool { todo!() }
    pub fn update(&mut self, pc: u64, taken: bool) { todo!() }
    pub fn record(&mut self, pc: u64, taken: bool) -> bool { todo!() }
    pub fn accuracy(&self) -> f64 { todo!() }
}
#[derive(Debug, Clone)]
pub struct GSharePredictor { table: Vec<u8>, mask: usize, history: usize, history_mask: usize, pub correct: u64, pub total: u64 }
impl GSharePredictor {
    pub fn new(entries: usize, history_bits: usize) -> Self { todo!() }
    pub fn predict(&self, pc: u64) -> bool { todo!() }
    pub fn update(&mut self, pc: u64, taken: bool) { todo!() }
    pub fn record(&mut self, pc: u64, taken: bool) -> bool { todo!() }
    pub fn accuracy(&self) -> f64 { todo!() }
    pub fn history(&self) -> usize { todo!() }
}
pub fn compare_predictors(trace: &[(u64, bool)], entries: usize, history_bits: usize) -> (f64, f64) { todo!() }
