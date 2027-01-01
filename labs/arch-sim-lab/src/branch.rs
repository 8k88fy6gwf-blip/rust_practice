//! Bimodal 2-bit saturating-counter branch predictor simulation.

#[derive(Debug, Clone)]
pub struct BimodalPredictor {
    table: Vec<u8>,
    mask: usize,
    pub correct: u64,
    pub total: u64,
}

impl BimodalPredictor {
    pub fn new(entries: usize) -> Self {
        assert!(entries.is_power_of_two());
        Self { table: vec![1; entries], mask: entries - 1, correct: 0, total: 0 }
    }
    fn index(&self, pc: u64) -> usize { ((pc >> 2) as usize) & self.mask }
    pub fn predict(&self, pc: u64) -> bool { self.table[self.index(pc)] >= 2 }
    pub fn update(&mut self, pc: u64, taken: bool) {
        let idx = self.index(pc);
        let counter = self.table[idx];
        self.table[idx] = if taken { (counter + 1).min(3) } else { counter.saturating_sub(1) };
    }
    pub fn record(&mut self, pc: u64, taken: bool) {
        let pred = self.predict(pc);
        self.total += 1;
        if pred == taken { self.correct += 1; }
        self.update(pc, taken);
    }
    pub fn accuracy(&self) -> f64 {
        if self.total == 0 { 0.0 } else { self.correct as f64 / self.total as f64 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_branch_is_predicted_after_training() {
        let mut p = BimodalPredictor::new(64);
        let pc = 0x1000;
        for _ in 0..20 {
            for _ in 0..99 { p.record(pc, true); }
            p.record(pc, false);
        }
        assert!(p.accuracy() > 0.98, "accuracy {}", p.accuracy());
    }

    #[test]
    fn two_bit_counter_hysteresis() {
        let mut p = BimodalPredictor::new(8);
        assert!(!p.predict(0));
        p.update(0, true);
        assert!(p.predict(0), "weak not-taken -> weak taken");
        p.update(0, true);
        assert!(p.predict(0), "weak taken -> strong taken");
        p.update(0, false);
        assert!(p.predict(0), "single miss should not flip strong taken immediately");
        p.update(0, false);
        assert!(!p.predict(0));
    }
}
