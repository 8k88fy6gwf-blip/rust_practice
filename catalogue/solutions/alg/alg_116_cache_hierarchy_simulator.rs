//! Set-associative cache simulator and two-level cache hierarchy with AMAT.

#[derive(Debug, Clone, Copy)]
pub struct CacheConfig { pub sets: usize, pub ways: usize, pub line_size: usize, pub hit_latency: u64, pub miss_latency: u64 }

#[derive(Debug, Clone, Copy)]
struct CacheLine { valid: bool, tag: u64, last_used: u64 }

#[derive(Debug, Clone)]
pub struct CacheLevel {
    pub config: CacheConfig,
    lines: Vec<Vec<CacheLine>>,
    clock: u64,
    pub hits: u64,
    pub misses: u64,
}

impl CacheLevel {
    pub fn new(config: CacheConfig) -> Self {
        assert!(config.sets > 0 && config.sets.is_power_of_two() && config.ways > 0 && config.line_size > 0);
        Self { config, lines: vec![vec![CacheLine { valid: false, tag: 0, last_used: 0 }; config.ways]; config.sets], clock: 0, hits: 0, misses: 0 }
    }
    pub fn access(&mut self, addr: u64) -> bool {
        self.clock += 1;
        let block = addr / self.config.line_size as u64;
        let set = (block as usize) % self.config.sets;
        let tag = block / self.config.sets as u64;
        let now = self.clock;
        let lines = &mut self.lines[set];
        if let Some(line) = lines.iter_mut().find(|l| l.valid && l.tag == tag) {
            line.last_used = now;
            self.hits += 1;
            return true;
        }
        let victim = if let Some(line) = lines.iter_mut().find(|l| !l.valid) {
            line
        } else {
            let idx = lines.iter().enumerate().min_by_key(|(_, l)| l.last_used).map(|(i, _)| i).unwrap();
            &mut lines[idx]
        };
        victim.valid = true;
        victim.tag = tag;
        victim.last_used = now;
        self.misses += 1;
        false
    }
    pub fn invalidate(&mut self) {
        for set in &mut self.lines { for line in set { line.valid = false; } }
    }
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 { 0.0 } else { self.hits as f64 / total as f64 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheHierarchy {
    pub l1: CacheLevel,
    pub l2: CacheLevel,
    pub total_accesses: u64,
    pub l1_hits: u64,
    pub l2_hits: u64,
    pub dram_accesses: u64,
    pub cycles: u64,
}

impl CacheHierarchy {
    pub fn new(l1: CacheConfig, l2: CacheConfig) -> Self {
        Self { l1: CacheLevel::new(l1), l2: CacheLevel::new(l2), total_accesses: 0, l1_hits: 0, l2_hits: 0, dram_accesses: 0, cycles: 0 }
    }
    /// Returns true if L1 hit; updates latency/cycle model.
    pub fn access(&mut self, addr: u64) -> bool {
        self.total_accesses += 1;
        if self.l1.access(addr) {
            self.l1_hits += 1;
            self.cycles += self.l1.config.hit_latency;
            return true;
        }
        self.cycles += self.l1.config.miss_latency;
        if self.l2.access(addr) {
            self.l2_hits += 1;
            self.cycles += self.l2.config.hit_latency;
        } else {
            self.dram_accesses += 1;
            self.cycles += self.l2.config.miss_latency;
        }
        false
    }
    pub fn amat(&self) -> f64 {
        if self.total_accesses == 0 { 0.0 } else { self.cycles as f64 / self.total_accesses as f64 }
    }
    pub fn l1_hit_rate(&self) -> f64 { self.l1.hit_rate() }
    pub fn l2_hit_rate(&self) -> f64 { self.l2.hit_rate() }
    pub fn access_many(&mut self, addrs: &[u64]) -> u64 {
        let mut hits = 0;
        for &a in addrs { if self.access(a) { hits += 1; } }
        hits
    }
}
