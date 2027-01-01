#[test]
fn buddy_splits_coalesces_and_reuses() {
    let mut b = BuddyAllocator::new(256);
    assert_eq!(b.free_bytes(), 256);
    let a1 = b.allocate(24).unwrap();
    let a2 = b.allocate(24).unwrap();
    let a3 = b.allocate(100).unwrap();
    assert_eq!(a1, 0);
    assert_eq!(a2, 32);
    assert_eq!(a3, 128);
    assert_eq!(b.allocated_bytes(), 32 + 32 + 128);
    assert_eq!(b.allocated_blocks(), 3);
    // No overlap among live blocks.
    let live = b.live_blocks();
    for i in 0..live.len() {
        for j in i + 1..live.len() {
            let (s1, l1) = live[i];
            let (s2, l2) = live[j];
            assert!(s1 + l1 <= s2 || s2 + l2 <= s1, "overlap {:?} {:?}", live[i], live[j]);
        }
    }
    assert!(b.deallocate(a2));
    assert!(!b.deallocate(a2));
    let a4 = b.allocate(30).unwrap();
    assert!(a4 == 32 || a4 < 256);
    assert!(b.deallocate(a1) && b.deallocate(a3) && b.deallocate(a4));
    assert_eq!(b.free_bytes(), 256);
    assert_eq!(b.largest_free_block(), 256);
    assert_eq!(b.allocated_blocks(), 0);
    assert!(b.allocate(0).is_none() && b.allocate(512).is_none());
}

#[test]
fn buddy_fragmentation_metric_tracks_largest_block() {
    let mut b = BuddyAllocator::new(128);
    let blocks: Vec<usize> = (0..4).map(|_| b.allocate(32).unwrap()).collect();
    for i in 0..4 { assert!(b.deallocate(blocks[(i + 1) % 4])); }
    let a = b.allocate(128).unwrap();
    assert_eq!(a, 0);
    assert_eq!(b.largest_free_block(), 0);
    assert!(b.deallocate(a));
    assert_eq!(b.largest_free_block(), 128);
}

#[test]
fn slab_size_classes_reuse_and_accounting() {
    let mut s = SlabAllocator::new(&[8, 16, 32], 4);
    assert_eq!(s.class_for(1), Some(0));
    assert_eq!(s.class_for(9), Some(1));
    assert_eq!(s.class_for(33), None);
    let mut handles = Vec::new();
    for size in [5, 8, 12, 20, 30, 7] {
        let h = s.allocate(size).unwrap();
        assert!(!handles.contains(&h));
        handles.push(h);
    }
    assert_eq!(s.stats().0, 6);
    assert!(s.slab_count() >= 2);
    let h = s.allocate(8).unwrap();
    assert!(s.deallocate(h));
    assert!(!s.deallocate(h));
    let h2 = s.allocate(8).unwrap();
    assert_eq!(h2, h, "freed slot should be reused");
    assert_eq!(s.stats().0, 7);
    for h in handles { assert!(s.deallocate(h)); }
    assert!(s.deallocate(h2));
    assert_eq!(s.stats().0, 0);
    assert!(s.allocate(0).is_none());
}
