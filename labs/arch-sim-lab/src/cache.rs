//! Set-associative cache simulator with true LRU replacement and counters.

#[derive(Debug, Clone)]
struct Line { valid: bool, tag: u64, last_used: u64 }

#[derive(Debug, Clone)]
pub struct Cache {
    pub sets: usize,
    pub ways: usize,
    pub block_bytes: usize,
    lines: Vec<Vec<Line>>,
    clock: u64,
    pub hits: u64,
    pub misses: u64,
}

impl Cache {
    pub fn new(sets: usize, ways: usize, block_bytes: usize) -> Self {
        assert!(sets > 0 && sets.is_power_of_two() && ways > 0 && block_bytes > 0);
        Self {
            sets, ways, block_bytes,
            lines: vec![vec![Line { valid: false, tag: 0, last_used: 0 }; ways]; sets],
            clock: 0, hits: 0, misses: 0,
        }
    }
    pub fn access(&mut self, addr: u64) -> bool {
        self.clock += 1;
        let block = addr / self.block_bytes as u64;
        let set = (block as usize) % self.sets;
        let tag = block / self.sets as u64;
        let current = self.clock;
        let lines = &mut self.lines[set];
        if let Some(line) = lines.iter_mut().find(|l| l.valid && l.tag == tag) {
            line.last_used = current;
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
        victim.last_used = current;
        self.misses += 1;
        false
    }
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 { 0.0 } else { self.hits as f64 / total as f64 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_alignment_reuses_line() {
        let mut c = Cache::new(4, 2, 64);
        assert!(!c.access(0));
        assert!(c.access(16));
        assert!(c.access(63));
        assert!(!c.access(64));
        assert_eq!(c.misses, 2);
        assert_eq!(c.hits, 2);
    }

    #[test]
    fn associativity_reduces_conflict_misses() {
        let mut direct = Cache::new(1, 1, 64);
        let mut two_way = Cache::new(1, 2, 64);
        let addrs = [0u64, 64, 0, 64];
        for &a in &addrs { direct.access(a); }
        for &a in &addrs { two_way.access(a); }
        assert_eq!(direct.misses, 4);
        assert_eq!(two_way.misses, 2, "2-way should retain both conflicting blocks");
        let mut lru = Cache::new(1, 2, 64);
        lru.access(0); // block 0
        lru.access(64); // block 1
        lru.access(0); // hit, block 1 LRU
        lru.access(128); // evicts block 1
        assert_eq!(lru.hits, 1);
        assert_eq!(lru.misses, 3);
        assert!((0.0..=1.0).contains(&lru.hit_rate()));
    }
}
