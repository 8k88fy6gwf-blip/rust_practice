#[test]
fn lru_and_lru2_eviction_behavior() {
    let mut lru = LruKCache::new(2, 1);
    lru.put(1, 10); lru.put(2, 20);
    assert_eq!(lru.get(1), Some(10));
    lru.put(3, 30);
    assert_eq!(lru.get(2), None);
    assert_eq!(lru.get(1), Some(10));
    assert_eq!(lru.evictions, 1);

    let mut lru2 = LruKCache::new(2, 2);
    lru2.put(1, 10); lru2.get(1); // two accesses to 1
    lru2.put(2, 20); lru2.get(2); // two accesses to 2
    lru2.get(1); lru2.get(1); // refreshes 1's second-most-recent access past 2's
    lru2.put(3, 30); // evicts 2 (older 2nd access), keeps 1 and new 3
    assert_eq!(lru2.get(2), None);
    assert_eq!(lru2.get(1), Some(10));
    assert_eq!(lru2.kth_access(3), None);
    assert_eq!(lru2.get(3), Some(30));
    assert!(lru2.kth_access(1).is_some());
    lru2.put(1, 11);
    assert_eq!(lru2.get(1), Some(11));
}

#[test]
fn clock_second_chance_gives_referenced_pages_another_life() {
    let mut clock = ClockCache::new(3);
    clock.put(1, 10); clock.put(2, 20); clock.put(3, 30);
    clock.put(4, 40); // full pass clears reference bits, evicts victim
    assert_eq!(clock.len(), 3);
    assert_eq!(clock.get(3), Some(30)); // touched page gets second chance
    clock.put(5, 50);
    assert!(clock.contains(3), "referenced page 3 should survive");
    assert!(!clock.contains(2), "untouched page 2 should be evicted");
    assert_eq!(clock.len(), 3);
    assert!(clock.evictions >= 2);
    assert!(clock.get(99).is_none());
    clock.put(3, 31);
    assert_eq!(clock.get(3), Some(31));
}

#[test]
fn arc_capacity_adapts_through_ghosts() {
    let mut arc = ArcCache::new(3);
    for k in 1..=3u64 { arc.put(k, k * 10); assert_eq!(arc.len(), k as usize); }
    assert_eq!(arc.get(1), Some(10));
    arc.put(4, 40);
    assert_eq!(arc.len(), 3);
    assert_eq!(arc.get(2), None); // 2 evicted to B1 ghost
    assert_eq!(arc.ghost_sizes().0, 1);
    arc.put(2, 22); // ghost hit in B1, adapts target p
    assert_eq!(arc.len(), 3);
    assert!(arc.p > 0, "ARC should adapt p on ghost hit");
    assert_eq!(arc.get(2), Some(22));
    arc.put(5, 50);
    assert_eq!(arc.len(), 3);
    assert!(arc.hits >= 2 && arc.misses >= 1);
    let mut scan = ArcCache::new(2);
    for k in 0..20u64 { scan.put(k, k); assert_eq!(scan.len(), ((k + 1).min(2)) as usize); }
    assert_eq!(scan.len(), 2);
}
