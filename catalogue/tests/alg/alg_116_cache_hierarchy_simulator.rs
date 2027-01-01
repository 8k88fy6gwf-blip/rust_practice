use super::*;

fn cfg(sets: usize, ways: usize, line: usize, hit: u64, miss: u64) -> CacheConfig {
    CacheConfig { sets, ways, line_size: line, hit_latency: hit, miss_latency: miss }
}

#[test]
fn associativity_and_block_reuse() {
    let mut direct = CacheLevel::new(cfg(1, 1, 64, 1, 10));
    let mut twoway = CacheLevel::new(cfg(1, 2, 64, 1, 10));
    for &a in &[0u64, 64, 0, 64] { direct.access(a); twoway.access(a); }
    assert_eq!(direct.misses, 4);
    assert_eq!(twoway.misses, 2);
    assert_eq!(twoway.hits, 2);
    let mut aligned = CacheLevel::new(cfg(4, 1, 64, 1, 5));
    assert!(!aligned.access(1000));
    assert!(aligned.access(1001));
    assert!(aligned.access(1023));
    assert!(!aligned.access(1063));
    assert!((aligned.hit_rate() - 0.5).abs() < 1e-12);
    aligned.invalidate();
    assert!(!aligned.access(1000));
}

#[test]
fn two_level_cache_captures_l1_conflicts_and_amat() {
    let mut h = CacheHierarchy::new(cfg(1, 1, 64, 1, 10), cfg(4, 4, 64, 10, 100));
    assert!(!h.access(0));
    assert!(!h.access(64));
    assert!(!h.access(0));
    assert_eq!(h.l1_hits, 0);
    assert_eq!(h.l1.misses, 3);
    assert_eq!(h.l2_hits, 1);
    assert_eq!(h.l2.misses, 2);
    assert_eq!(h.dram_accesses, 2);
    assert_eq!(h.cycles, 110 + 110 + 20);
    assert!((h.amat() - 80.0).abs() < 1e-9);
    assert_eq!(h.l1_hit_rate(), 0.0);
    assert!((h.l2_hit_rate() - 1.0 / 3.0).abs() < 1e-12);
}

#[test]
fn working_set_fits_and_counts() {
    let mut h = CacheHierarchy::new(cfg(8, 2, 32, 1, 12), cfg(16, 4, 32, 8, 100));
    let addrs: Vec<u64> = (0..12).map(|i| i * 32).collect();
    h.access_many(&addrs);
    let hits = h.access_many(&addrs);
    assert!(hits >= 10, "second pass should hit L1: {hits}");
    assert_eq!(h.total_accesses, 24);
    assert!(h.amat() > 0.0 && h.amat() < 100.0);
    let empty = CacheHierarchy::new(cfg(2, 1, 16, 1, 5), cfg(2, 1, 16, 5, 50));
    assert_eq!(empty.amat(), 0.0);
}
