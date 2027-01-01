//! Bimodal and gshare branch predictors with accuracy accounting.

#[derive(Debug, Clone)]
pub struct BimodalPredictor {
    table: Vec<u8>, mask: usize, pub correct: u64, pub total: u64,
}
impl BimodalPredictor {
    pub fn new(entries: usize) -> Self {
        assert!(entries.is_power_of_two() && entries > 0);
        Self { table: vec![1; entries], mask: entries - 1, correct: 0, total: 0 }
    }
    fn index(&self, pc: u64) -> usize { ((pc >> 2) as usize) & self.mask }
    pub fn predict(&self, pc: u64) -> bool { self.table[self.index(pc)] >= 2 }
    pub fn update(&mut self, pc: u64, taken: bool) {
        let i = self.index(pc);
        self.table[i] = if taken { (self.table[i] + 1).min(3) } else { self.table[i].saturating_sub(1) };
    }
    pub fn record(&mut self, pc: u64, taken: bool) -> bool {
        let p = self.predict(pc);
        self.total += 1;
        if p == taken { self.correct += 1; }
        self.update(pc, taken);
        p
    }
    pub fn accuracy(&self) -> f64 { if self.total == 0 { 0.0 } else { self.correct as f64 / self.total as f64 } }
}

#[derive(Debug, Clone)]
pub struct GSharePredictor {
    table: Vec<u8>, mask: usize, history: usize, history_mask: usize,
    pub correct: u64, pub total: u64,
}
impl GSharePredictor {
    pub fn new(entries: usize, history_bits: usize) -> Self {
        assert!(entries.is_power_of_two() && entries > 0 && history_bits > 0 && history_bits <= 20);
        Self { table: vec![1; entries], mask: entries - 1, history: 0, history_mask: (1usize << history_bits) - 1, correct: 0, total: 0 }
    }
    fn index(&self, pc: u64) -> usize { (((pc >> 2) as usize) ^ self.history) & self.mask }
    pub fn predict(&self, pc: u64) -> bool { self.table[self.index(pc)] >= 2 }
    pub fn update(&mut self, pc: u64, taken: bool) {
        let i = self.index(pc);
        self.table[i] = if taken { (self.table[i] + 1).min(3) } else { self.table[i].saturating_sub(1) };
        self.history = ((self.history << 1) | (taken as usize)) & self.history_mask;
    }
    pub fn record(&mut self, pc: u64, taken: bool) -> bool {
        let p = self.predict(pc);
        self.total += 1;
        if p == taken { self.correct += 1; }
        self.update(pc, taken);
        p
    }
    pub fn accuracy(&self) -> f64 { if self.total == 0 { 0.0 } else { self.correct as f64 / self.total as f64 } }
    pub fn history(&self) -> usize { self.history }
}

pub fn compare_predictors(trace: &[(u64, bool)], entries: usize, history_bits: usize) -> (f64, f64) {
    let mut bim = BimodalPredictor::new(entries);
    let mut gsh = GSharePredictor::new(entries, history_bits);
    for &(pc, taken) in trace { bim.record(pc, taken); gsh.record(pc, taken); }
    (bim.accuracy(), gsh.accuracy())
}
